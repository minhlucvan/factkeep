//! Which version of its page each file follows, and who wrote what stands in it.

use std::collections::BTreeSet;

use factkeep_contract::{At, Key, Record, Review, Ruling, Store, StoreError};
use factkeep_core::{Approval, Past, artifacts};

use crate::Error;
use crate::index::{Follows, Known, Last};
use crate::page::{Content, Files, is_gone, path_of, says_of};
use crate::round::Side;
use crate::send::PAGES;

/// The decision about a page and the word of a mandate stand beside it.
fn beside(page: &Key) -> [Key; 2] {
    [Review::decision_key(page), Ruling::key(page)]
}

/// The page that a decision or the word of a mandate is about.
pub(crate) fn is_about(key: &Key) -> Option<Key> {
    Review::decides(key).or_else(|| Ruling::about(key))
}

impl<S: Store, F: Files> Side<'_, S, F> {
    /// Finds out which version the file of each page follows, wherever there was news. Gives the paths of which nobody can
    /// say it, because something about the page cannot be read. Nothing happens to them. `named` are those that this round
    /// said already.
    pub async fn judge(&mut self, named: &BTreeSet<String>) -> Result<BTreeSet<String>, Error> {
        let files = &self.kept.index.files;
        let is_open = |(path, known): &(&String, &Known)| {
            known.follows.is_none() && known.out.is_none() && !named.contains(*path)
        };
        let open = files.iter().filter(is_open);
        let open: Vec<(String, Key)> = open.map(|(path, known)| (path.clone(), known.key.clone())).collect();
        let (mut decided, mut unknown) = (Vec::new(), BTreeSet::new());
        for some in open.chunks(PAGES / 2) {
            let keys: Vec<Key> = some.iter().flat_map(|(_, key)| beside(key)).collect();
            match self.store.get_many(&keys, At::Latest).await {
                // Most pages of a folder of notes have neither, and then nothing else is read.
                Ok(found) => {
                    for (one, found) in some.iter().zip(found.chunks(2)) {
                        if found.iter().any(Option::is_some) {
                            decided.push(one.clone());
                        } else if let Some(known) = self.kept.index.files.get_mut(&one.0) {
                            known.follows = Some(Follows::Newest);
                        }
                    }
                }
                // One that is damaged leaves the others as they are.
                Err(StoreError::Unreadable(_)) => decided.extend(some.iter().cloned()),
                Err(error) => return Err(error.into()),
            }
        }
        for some in decided.chunks(PAGES / 3) {
            match self.pasts(some).await {
                Ok(pasts) => some.iter().zip(pasts).for_each(|((path, _), past)| self.learn(path, &past)),
                Err(StoreError::Unreadable(_)) => {
                    for one in some {
                        match self.pasts(std::slice::from_ref(one)).await {
                            Ok(pasts) => pasts.iter().for_each(|past| self.learn(&one.0, past)),
                            Err(StoreError::Unreadable(bad)) => {
                                let why = bad.first().map_or("", |bad| &bad.problem);
                                let why = format!(
                                    "nobody can tell which version of its page is approved, so neither was touched: {why}"
                                );
                                self.wait(&one.0, &why);
                                unknown.insert(one.0.clone());
                            }
                            Err(error) => return Err(error.into()),
                        }
                    }
                }
                Err(error) => return Err(error.into()),
            }
        }
        Ok(unknown)
    }

    /// All versions of each page, of the decisions about it, and of what mandates said.
    async fn pasts(&self, pages: &[(String, Key)]) -> Result<Vec<[Vec<Record>; 3]>, StoreError> {
        let keys = pages.iter().flat_map(|(_, key)| {
            let [decision, ruling] = beside(key);
            [key.clone(), decision, ruling]
        });
        let mut all = self.store.history(&keys.collect::<Vec<_>>(), At::Latest).await?.into_iter();
        let mut next = || all.next().unwrap_or_default();
        Ok(pages.iter().map(|_| [next(), next(), next()]).collect())
    }

    fn learn(&mut self, path: &str, [versions, decisions, rulings]: &[Vec<Record>; 3]) {
        // Of the same versions the page asks too.
        let pages = artifacts(versions);
        let follows = match (Past { versions: &pages, decisions, rulings }).approval() {
            Approval::Never => Follows::Newest,
            Approval::TakenBack => Follows::Nothing,
            Approval::Version(version) => {
                let record = pages.iter().find(|record| record.version == version);
                let content = record.map(|record| (Content::of(&record.fact), is_gone(&record.fact)));
                match content {
                    Some((Some(_), true)) => Follows::Approved { version, sha256: None },
                    Some((Some(content), false)) => {
                        Follows::Approved { version, sha256: Some(content.sha256()) }
                    }
                    // It was something else than a file then.
                    _ => Follows::Nothing,
                }
            }
        };
        let last = self.kept.index.files.get(path).and_then(|known| known.both.as_ref());
        let is_ours =
            last.filter(|last| last.is_ours.is_none()).map(|last| !self.is_from_a_folder(versions, last));
        let Some(known) = self.kept.index.files.get_mut(path) else { return };
        known.follows = Some(follows);
        if let (Some(last), Some(is_ours)) = (&mut known.both, is_ours) {
            last.is_ours = Some(is_ours);
        }
    }

    /// Whether the version that stands in a file came from a folder, here or on another computer. An older program did not
    /// write down who wrote it, so in doubt it did.
    fn is_from_a_folder(&self, versions: &[Record], last: &Last) -> bool {
        let Some(at) = versions.iter().position(|record| record.version == last.version) else { return true };
        let says = |record: &Record| {
            path_of(&self.rule_key, &record.fact).and_then(|path| Some((path, says_of(&record.fact)?)))
        };
        let (is, was) = (says(&versions[at]), at.checked_sub(1).and_then(|before| says(&versions[before])));
        let is_same = is.as_ref().is_some_and(|(_, sha256)| Some(sha256) == last.sha256.as_ref());
        versions[at].by.agent.as_deref() == Some(self.rule.kept_by.as_str())
            || is_same
            || (is.is_some() && is != was)
    }
}
