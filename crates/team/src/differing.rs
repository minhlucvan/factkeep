//! What another one changed meanwhile, said to whoever was slower.

use std::fmt::Write as _;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use factkeep_app::{DocumentDiffers, what_differs};
use factkeep_contract::{Artifact, At, Bytes, Record, Store, Version};
use serde_json::Value;

use crate::shapes::{Push, Pushed, Who};
use crate::team::Team;
use crate::{Error, Moved};

/// Of how many pages one refusal says what changed. For each, two versions are read, and their files too.
const MOST_COMPARED: usize = 3;

impl<S: Store> Team<S> {
    /// [`Team::push`] for whoever reads the refusal: if somebody was faster, it says what they changed. It reads files of
    /// Office, so call it where a thread may wait.
    pub async fn push_told(&self, who: &Who, push: &Push) -> Result<Pushed, Error> {
        match self.push(who, push).await {
            Err(Error::Conflict(moved)) => {
                let changed = self.what_changed(who, &moved).await;
                Err(if changed.is_empty() {
                    Error::Conflict(moved)
                } else {
                    Error::ConflictWith { pages: moved, changed }
                })
            }
            done => done,
        }
    }

    /// In words, for each page of which this one may read both versions. What cannot be read is left out, because the
    /// refusal is true without it.
    async fn what_changed(&self, who: &Who, moved: &[Moved]) -> String {
        let mut said = String::new();
        let pages = moved.iter().filter_map(|one| Some((&one.key, one.saw?, one.now?)));
        for (key, saw, now) in pages.take(MOST_COMPARED) {
            let read = self.store().history(std::slice::from_ref(key), At::Latest).await;
            let Some(versions) = read.ok().and_then(|mut all| all.pop()) else { continue };
            let may_read =
                |record: &&Record| record.id.as_ref().is_some_and(|page| self.reads_page(who, page));
            let at = |version: Version| {
                let record = versions.iter().find(|record| record.version == version).filter(may_read)?;
                Artifact::read(&record.fact)?.ok()
            };
            let (Some(old), Some(new)) = (at(saw), at(now)) else { continue };
            let differs = what_differs(&old, &new, &mut |bytes| self.bring(bytes));
            let _ = write!(said, "\nWhat changed in `{key}` since {}:{}", saw.0, in_words(&differs));
        }
        said
    }

    /// The bytes of a file of a document, wherever they are kept.
    pub(crate) fn bring(&self, bytes: &Bytes) -> Result<Vec<u8>, String> {
        match bytes {
            Bytes::Base64(text) => BASE64_STANDARD.decode(text).map_err(|problem| problem.to_string()),
            Bytes::Outside { sha256, .. } => self.whole_file(sha256),
        }
    }
}

/// One line for each change. What stood on the page is quoted as in JSON, so that no page can write a line of its own.
fn in_words(differs: &DocumentDiffers) -> String {
    let DocumentDiffers { changes, more, notes } = differs;
    let place = |file: &Option<String>| file.as_ref().map(|file| format!("`{file}`, ")).unwrap_or_default();
    let quoted = |text: &str| Value::from(text).to_string();
    let mut said = String::new();
    for change in changes {
        let what = match (&change.old, &change.new) {
            (Some(old), Some(new)) => format!("{} is {} now", quoted(old), quoted(new)),
            (None, Some(new)) => format!("{} is new", quoted(new)),
            (Some(old), None) => format!("{} is gone", quoted(old)),
            (None, None) => "it is another now".into(),
        };
        let _ = write!(said, "\n- {}{}: {what}", place(&change.file), change.at);
    }
    for note in notes {
        let _ = write!(said, "\n- {}{}", place(&note.file), note.says);
    }
    if *more > 0 {
        let _ = write!(said, "\n- and {more} more");
    }
    said
}
