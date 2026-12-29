//! Changing a page with old words and new words. Each page becomes a whole one here, and then goes the way of every push.

use std::collections::BTreeSet;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use factkeep_app::{DocumentChange, DocumentError, DocumentNote, change_document};
use factkeep_contract::{Artifact, Body, Bytes, DocumentEdit, Drafted, File, Key, Store};

use crate::placing::is_draft;
use crate::shapes::{Changed, EditedPage, Made, Push, Who};
use crate::team::{Team, is_ours};
use crate::{Error, Moved};

/// How many edits one push holds.
const MOST_EDITS: usize = 200;

impl<S: Store> Team<S> {
    /// The same push with each edited page as a whole one, and what the edits did. The versions that were read are
    /// kept, so the push refuses if a page moves later. A refusal says what is on a page, so the caller must have
    /// checked that this one may work here.
    pub(crate) async fn edited(&self, who: &Who, push: &Push) -> Result<(Push, Vec<Done>), Error> {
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
        let mut pages = Vec::new();
        for page in &push.edits {
            let artifact = known.get(&real(&page.key)).and_then(|record| Artifact::read(&record.fact));
            pages.push(match artifact {
                Some(Ok(artifact)) => (page, artifact),
                Some(Err(problem)) => return Err(Error::Invalid(format!("`{}`: {problem}", page.key))),
                None => {
                    return Err(Error::Invalid(format!(
                        "`{}` is no page, so it has no words to edit: change it as a fact",
                        page.key
                    )));
                }
            });
        }
        not_too_much(pages.iter().map(|(page, artifact)| (*page, artifact)))?;
        for (page, artifact) in pages {
            let (artifact, done) = self.put_on(page, artifact)?;
            all.push(done);
            whole.artifacts.push(Made {
                key: page.key.clone(),
                saw: Some(page.saw),
                artifact: artifact.to_value(),
            });
        }
        Ok((whole, all))
    }
}

/// The most that the files of one push have together, if several of its pages are files.
const MOST_BYTES: u64 = 64_000_000;

fn not_too_much<'a>(pages: impl Iterator<Item = (&'a EditedPage, &'a Artifact)>) -> Result<(), Error> {
    let size = |(page, artifact): (&EditedPage, &Artifact)| match &artifact.body {
        Body::File(File { bytes: Bytes::Outside { size, .. }, .. }) => *size,
        Body::Folder(files) => {
            let named = page.edits.iter().filter_map(|edit| match edit {
                DocumentEdit::Words { file, .. } | DocumentEdit::Cell { file, .. } => file.as_ref(),
            });
            let named: BTreeSet<&String> = named.collect();
            named.into_iter().filter_map(|name| files.get(name)).map(|file| file.size).sum()
        }
        _ => 0,
    };
    let sizes: Vec<u64> = pages.map(size).filter(|size| *size > 0).collect();
    // One that is too large by itself hears of it with its own words.
    if sizes.len() > 1 && sizes.iter().sum::<u64>() > MOST_BYTES {
        return Err(Error::Invalid(format!(
            "the files that this push edits have more than {} MB together, and nothing was written: make several \
             pushes",
            MOST_BYTES / 1_000_000
        )));
    }
    Ok(())
}

impl<S: Store> Team<S> {
    /// Puts the edits on one page. A new file is kept at once, because a page can only name what is there. Until the page
    /// is written nothing names it, as with a file that somebody sent and then did not push.
    pub(crate) fn put_on(&self, page: &EditedPage, artifact: Artifact) -> Result<(Artifact, Done), Error> {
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
        let done = change_document(&artifact, edits, &mut |bytes| self.bring(bytes));
        let done = done.map_err(|refusal| match refusal {
            busy if busy.is_busy() => Error::Later(busy.to_string()),
            DocumentError::Edit { number, of, problem } => {
                wrong(format!("edit {number} of {of} of `{key}`: {problem}"))
            }
            plain @ (DocumentError::Edits(_) | DocumentError::Key(_) | DocumentError::KeyFile(_)) => {
                wrong(format!("`{key}`: {plain}"))
            }
            other => wrong(format!("`{key}`: {other}. Or {whole}")),
        })?;
        let mut artifact = done.artifact;
        for file in &done.files {
            // A small file stays in the store.
            if let (true, Body::File(kept)) = (was_kept_here, &mut artifact.body) {
                kept.bytes = Bytes::Base64(BASE64_STANDARD.encode(&file.bytes));
            } else {
                self.keep_file(&file.bytes)
                    .map_err(|problem| wrong(format!("`{key}`: its new file cannot be kept: {problem}")))?;
            }
        }
        let one = |did: DocumentChange| {
            let line = did.at.strip_prefix("line ").and_then(|line| line.parse().ok());
            Changed {
                line: line.unwrap_or_default(),
                file: did.file,
                at: line.is_none().then_some(did.at),
                old: did.old.unwrap_or_default(),
                new: did.new.unwrap_or_default(),
            }
        };
        let note = |note: DocumentNote| match note.file {
            Some(file) => format!("`{file}`: {}", note.says),
            None => note.says,
        };
        let changes = done.changes.into_iter().map(one).collect();
        Ok((artifact, Done { changes, notes: done.notes.into_iter().map(note).collect() }))
    }
}

/// What the edits of one page did.
#[derive(Debug, Default)]
pub(crate) struct Done {
    pub changes: Vec<Changed>,
    pub notes: Vec<String>,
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
