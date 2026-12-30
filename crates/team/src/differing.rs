//! What another one changed meanwhile, said to whoever was slower.

use std::fmt::Write as _;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use factkeep_app::{DocumentDiffers, DocumentNote, look_for_new_keys, unseen_files, what_differs};
use factkeep_contract::{Artifact, At, Bytes, Fact, Kind, Record, Status, Store, Version};
use factkeep_core::{visible, visible_json};
use serde_json::Value;

use crate::files::Unnamed;
use crate::shapes::{Made, Push, Pushed, Unseen, Who};
use crate::team::Team;
use crate::{Error, Moved};

/// Of how many pages one refusal says what changed. For each, two versions are read, and their files too.
const MOST_COMPARED: usize = 3;

impl<S: Store> Team<S> {
    /// [`Team::push`] for the doors where somebody hands in documents from outside. It takes none in which something new
    /// looks like a key or a password, it names what nobody can look into, and if somebody was faster it says what they
    /// changed. It reads files of Office, so call it where a thread may wait.
    pub async fn push_told(&self, who: &Who, push: &Push) -> Result<Pushed, Error> {
        self.may_work(who, "pushing").await?;
        let unseen = self.look_into(push, None).await?;
        match self.push(who, push).await {
            Ok(pushed) => Ok(Pushed { unseen, ..pushed }),
            Err(refused) => Err(self.told(who, refused).await),
        }
    }

    /// The same refusal. If somebody was faster, it says what they changed.
    pub(crate) async fn told(&self, who: &Who, refused: Error) -> Error {
        let Error::Conflict(moved) = refused else { return refused };
        let changed = self.what_changed(who, &moved).await;
        if changed.is_empty() {
            Error::Conflict(moved)
        } else {
            Error::ConflictWith { pages: moved, changed }
        }
    }

    /// Looks for keys in the whole documents of a push. Edits are looked at where they are made. A file that has no name
    /// yet is read where it waits.
    pub(crate) async fn look_into(
        &self,
        push: &Push,
        unnamed: Option<&Unnamed>,
    ) -> Result<Vec<Unseen>, Error> {
        let mut bring = |bytes: &Bytes| match (bytes, unnamed) {
            (Bytes::Outside { sha256, .. }, Some(file)) if *sha256 == file.kept().sha256.to_string() => {
                file.whole()
            }
            _ => self.bring(bytes),
        };
        let mut unseen = Vec::new();
        for Made { key, artifact: value, .. } in &push.artifacts {
            // What is no document is refused by the push itself, with better words.
            let fact = Fact::new(value.clone(), Kind::Asserted, Status::Proposed);
            let Some(Ok(new)) = Artifact::read(&fact) else { continue };
            let there = self.store().get_many(std::slice::from_ref(key), At::Latest).await?.pop().flatten();
            let old = there.and_then(|record| Artifact::read(&record.fact)?.ok());
            let notes = look_for_new_keys(old.as_ref(), &new, &mut bring);
            let notes = notes.map_err(|refusal| match refusal {
                busy if busy.is_busy() => Error::Later(busy.to_string()),
                other => Error::Invalid(format!("`{key}`: {other}")),
            })?;
            let named = |note: DocumentNote| Unseen { key: key.clone(), file: note.file, says: note.says };
            unseen.extend(notes.into_iter().map(named));
        }
        Ok(unseen)
    }

    /// The files of a stored version that nobody can look into for keys, for whoever decides about it. See
    /// [`unseen_files`]. It reads files of Office, so call it where a thread may wait.
    pub fn unseen_in(&self, record: &Record) -> Vec<String> {
        let artifact = Artifact::read(&record.fact).and_then(Result::ok);
        artifact.map(|artifact| unseen_files(&artifact, &mut |bytes| self.bring(bytes))).unwrap_or_default()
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

/// One line for each change. What stood on the page is quoted as in JSON, and names and places are written out, so that no
/// page can write a line of its own.
fn in_words(differs: &DocumentDiffers) -> String {
    let DocumentDiffers { changes, more, notes } = differs;
    let place = |file: &Option<String>| {
        file.as_ref().map(|file| format!("`{}`, ", visible(file))).unwrap_or_default()
    };
    let quoted = |text: &str| visible_json(&Value::from(text).to_string());
    let mut said = String::new();
    for change in changes {
        let what = match (&change.old, &change.new) {
            (Some(old), Some(new)) => format!("{} is {} now", quoted(old), quoted(new)),
            (None, Some(new)) => format!("{} is new", quoted(new)),
            (Some(old), None) => format!("{} is gone", quoted(old)),
            (None, None) => "it is another now".into(),
        };
        let _ = write!(said, "\n- {}{}: {what}", place(&change.file), visible(&change.at));
    }
    for note in notes {
        let _ = write!(said, "\n- {}{}", place(&note.file), visible(&note.says));
    }
    if *more > 0 {
        let _ = write!(said, "\n- and {more} more");
    }
    said
}
