//! Changing a page with old words and new words. Each page becomes a whole one here, and then goes the way of every push.

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use factkeep_app::{DocumentChange, DocumentError, change_document};
use factkeep_contract::{Artifact, Body, Bytes, DocumentEdit, Drafted, File, Key, Store};

use crate::artifact::ending;
use crate::placing::is_draft;
use crate::shapes::{Changed, Edit, EditedPage, Made, Push, Who};
use crate::team::{Team, is_ours};
use crate::{Error, Moved};

/// How many edits one push holds.
const MOST_EDITS: usize = 200;

impl<S: Store> Team<S> {
    /// The same push with each edited page as a whole one, and what the edits did. The versions that were read are
    /// kept, so the push refuses if a page moves later. A refusal says what is on a page, so the caller must have
    /// checked that this one may work here.
    pub(crate) async fn edited(&self, who: &Who, push: &Push) -> Result<(Push, Vec<Vec<Changed>>), Error> {
        let count: usize = push.edits.iter().map(|page| page.edits.len()).sum();
        if count > MOST_EDITS {
            return Err(Error::Invalid(format!(
                "a push has at most {MOST_EDITS} edits, and this one has {count}: make several, or hand in the whole \
                 page"
            )));
        }
        let drafts = match &push.held {
            Some(held) => self.held(who, held).await?.task.drafts,
            None => Vec::new(),
        };
        // The place of a draft stands for the draft, as for a whole page.
        let real = |key: &Key| {
            let open = |draft: &&Drafted| draft.stands.is_none() && draft.place == *key;
            let mut found: Vec<&Drafted> = drafts.iter().filter(open).collect();
            found.sort_by_key(|draft| draft.went_back);
            found.first().map_or_else(|| key.clone(), |draft| draft.key.clone())
        };
        for EditedPage { key, .. } in &push.edits {
            if is_ours(key) && !is_draft(key) {
                return Err(Error::Invalid(format!(
                    "`{key}` is below `sys/`, which changes only through tasks: use another key"
                )));
            }
        }
        let known = self.newest(push.edits.iter().map(|page| real(&page.key)).collect()).await?;
        let mut moved = Vec::new();
        for page in &push.edits {
            let key = real(&page.key);
            let now = known.get(&key).ok_or_else(|| Error::NotFound(page.key.clone()))?.version;
            if now != page.saw {
                moved.push(Moved { key, saw: Some(page.saw), now: Some(now) });
            }
        }
        if !moved.is_empty() {
            return Err(Error::Conflict(moved));
        }
        let mut whole = Push { edits: Vec::new(), ..push.clone() };
        let mut all = Vec::new();
        for page in &push.edits {
            let artifact = known.get(&real(&page.key)).and_then(|record| Artifact::read(&record.fact));
            let (artifact, changes) = match artifact {
                Some(Ok(artifact)) => put_on(page, artifact)?,
                Some(Err(problem)) => return Err(Error::Invalid(format!("`{}`: {problem}", page.key))),
                None => {
                    return Err(Error::Invalid(format!(
                        "`{}` is no page, so it has no words to edit: change it as a fact",
                        page.key
                    )));
                }
            };
            all.push(changes);
            whole.artifacts.push(Made {
                key: page.key.clone(),
                saw: Some(page.saw),
                artifact: artifact.to_value(),
            });
        }
        Ok((whole, all))
    }
}

/// Puts the edits on one page.
pub(crate) fn put_on(page: &EditedPage, mut artifact: Artifact) -> Result<(Artifact, Vec<Changed>), Error> {
    let EditedPage { key, saw, edits } = page;
    let whole = format!("hand in the whole page: factkeep artifact put {key} PATH --saw {}", saw.0);
    let wrong = |problem: String| Error::Invalid(problem);
    if edits.is_empty() {
        return Err(wrong(format!("`{key}` names no edit: give old words and new words")));
    }
    if artifact.trashed {
        return Err(wrong(format!("`{key}` is in the trash: to bring it back, {whole}")));
    }
    let was_kept_here = matches!(&artifact.body, Body::File(File { bytes: Bytes::Base64(_), .. }));
    if let Body::File(file) = &artifact.body
        && !(was_kept_here && is_text(&file.name))
    {
        return Err(wrong(format!("`{key}` is a file that cannot be edited by its words: {whole}")));
    }
    if matches!(artifact.body, Body::Json(_) | Body::Folder(_)) {
        return Err(wrong(format!(
            "`{key}` is no page in Markdown or HTML and no table, so its words cannot be edited: {whole}"
        )));
    }
    let edits: Vec<DocumentEdit> = edits
        .iter()
        .map(|Edit { old, new }| DocumentEdit::Words {
            file: None,
            slide: None,
            old: old.clone(),
            new: new.clone(),
        })
        .collect();
    let mut bring = |bytes: &Bytes| match bytes {
        Bytes::Base64(text) => BASE64_STANDARD.decode(text).map_err(|problem| problem.to_string()),
        Bytes::Outside { .. } => Err("it is kept outside the store".into()),
    };
    let done = change_document(&artifact, &edits, &mut bring).map_err(|refusal| {
        wrong(match refusal {
            DocumentError::Edit { number, of, problem } => {
                format!("edit {number} of {of} of `{key}`: {problem}")
            }
            DocumentError::NoTable => format!("`{key}`: {refusal}, or {whole}"),
            DocumentError::NoWords(_) | DocumentError::Bytes(_) => {
                format!("`{key}` is a file that cannot be edited by its words: {whole}")
            }
            other => format!("`{key}`: {other}"),
        })
    })?;
    artifact = done.artifact;
    // A small file stays in the store.
    if let (Body::File(file), Some(new)) = (&mut artifact.body, done.files.first()) {
        file.bytes = Bytes::Base64(BASE64_STANDARD.encode(&new.bytes));
    }
    let line = |at: &str| at.strip_prefix("line ").and_then(|line| line.parse().ok()).unwrap_or_default();
    let one = |did: DocumentChange| Changed {
        line: line(&did.at),
        old: did.old.unwrap_or_default(),
        new: did.new.unwrap_or_default(),
    };
    Ok((artifact, done.changes.into_iter().map(one).collect()))
}

fn is_text(name: &str) -> bool {
    matches!(&*ending(name).to_ascii_lowercase(), ".md" | ".markdown" | ".html" | ".htm" | ".csv")
}

#[cfg(test)]
mod tests {
    /// The largest page that can be stored, with the words that take longest to look for.
    #[test]
    fn a_large_page_takes_no_long_time() {
        let text = "a".repeat(2_000_000);
        let started = std::time::Instant::now();
        assert!(factkeep_core::WordEdits::on(&text, &[(&text[..900_000], "b")]).is_err());
        assert!(started.elapsed().as_secs() < 5, "{:?}", started.elapsed());
    }
}
