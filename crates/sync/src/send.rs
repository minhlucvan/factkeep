//! What goes from the folder into the space.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use factkeep_app::{Error as AppError, fits_their_kinds, unlocked};
use factkeep_contract::{At, Expected, Fact, FactId, FromFile, Key, Store, StoreError, Write};
use factkeep_core::{page_key, part_of};

use crate::Error;
use crate::disk::hash;
use crate::error::failed;
use crate::index::{Known, Last, Seen, Stood};
use crate::page::{Files, from_file, to_trash};
use crate::round::Side;

/// How many facts are read or written in one call.
pub(crate) const PAGES: usize = 100;
/// How many bytes of text one commit has at most, if it has more than one page.
const BYTES: usize = 1024 * 1024;

/// What becomes of a page.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Goes {
    /// It gets the text of its file.
    New,
    /// Its file is gone, so it goes to the trash.
    Away,
}

/// One new version. `bytes` is `None` for the trash.
pub(crate) struct Coming {
    pub path: String,
    pub key: Key,
    pub bytes: Option<Vec<u8>>,
    /// The hash of the file that is in it. After a join the page has more than the file.
    pub file: String,
}

impl<S: Store, F: Files> Side<'_, S, F> {
    /// Gives each new file a key that no other fact has.
    async fn keys(&self, paths: &[String]) -> Result<BTreeMap<String, Key>, Error> {
        let index = &self.kept.index;
        let new = paths.iter().filter(|path| !index.files.contains_key(*path));
        let new: Vec<&String> = new.collect();
        let mut taken: BTreeSet<Key> = index.files.values().map(|known| known.key.clone()).collect();
        let mut wanted = Vec::new();
        for path in &new {
            let Some(part) = part_of(&self.rule, path) else { continue };
            wanted.push((*path, page_key(part, path, false), page_key(part, path, true)));
        }
        for some in wanted.chunks(PAGES) {
            let keys: Vec<Key> = some.iter().map(|(_, key, _)| key.clone()).collect();
            let found = self.store.get_many(&keys, At::Latest).await?;
            // A key that a page left is taken too. A new page there would make every old link lead to one of two.
            taken.extend(keys.into_iter().zip(found).filter_map(|(key, found)| found.map(|_| key)));
        }
        let mut keys = BTreeMap::new();
        for (path, key, other) in wanted {
            let key = if taken.contains(&key) { other } else { key };
            taken.insert(key.clone());
            keys.insert(path.clone(), key);
        }
        Ok(keys)
    }

    pub(crate) async fn send(&mut self, paths: Vec<String>, goes: Goes) -> Result<(), Error> {
        let keys = self.keys(&paths).await?;
        let mut left: VecDeque<String> = paths.into();
        while !left.is_empty() {
            let mut batch: Vec<Coming> = Vec::new();
            let mut size = 0;
            while let Some(path) = left.front() {
                let there = self.disk.read(path).map_err(failed(path))?;
                // It may be another text than the one that was looked at, or a file that is there again.
                let bytes = match (goes, there) {
                    (Goes::New, Some(bytes))
                        if self.kept.index.looked.held(self.rule.office, path, &bytes).is_none() =>
                    {
                        Some(bytes)
                    }
                    (Goes::Away, None) => None,
                    _ => {
                        self.round.again.extend(left.pop_front());
                        continue;
                    }
                };
                let more = bytes.as_ref().map_or(0, Vec::len);
                if !batch.is_empty() && (batch.len() == PAGES || size + more > BYTES) {
                    break;
                }
                size += more;
                let known = self.kept.index.files.get(path).map(|known| &known.key);
                let key = known.or_else(|| keys.get(path)).cloned();
                if let (Some(path), Some(key)) = (left.pop_front(), key) {
                    let file = bytes.as_deref().map(hash).unwrap_or_default();
                    batch.push(Coming { path, key, bytes, file });
                }
            }
            if batch.is_empty() || self.commit(&batch).await? {
                continue;
            }
            // One of them moved. The others need not wait for it.
            let many = batch.len() > 1;
            for one in batch {
                if !many || !self.commit(std::slice::from_ref(&one)).await? {
                    self.round.again.push(one.path);
                }
            }
        }
        Ok(())
    }

    /// Writes new versions in one commit. Gives `false` if something moved meanwhile, or if one of many has to wait, and
    /// then nothing was written. One alone that has to wait says so in the round.
    pub(crate) async fn commit(&mut self, batch: &[Coming]) -> Result<bool, Error> {
        let keys: Vec<Key> = batch.iter().map(|one| one.key.clone()).collect();
        let now = self.store.get_many(&keys, At::Latest).await?;
        let mut expected = match unlocked(self.store, &keys, &BTreeSet::new(), self.how.now).await {
            Ok(expected) => expected,
            Err(_) if batch.len() > 1 => return Ok(false),
            Err(why) => {
                self.wait_for(&batch[0].path, Some(keys[0].clone()), &why.to_string());
                return Ok(true);
            }
        };
        let mut writes = Vec::new();
        let ids: Vec<Option<FactId>> =
            now.iter().map(|record| record.as_ref().and_then(|record| record.id.clone())).collect();
        for (one, record) in batch.iter().zip(now) {
            let known = self.kept.index.files.get(&one.path).and_then(|known| known.version);
            // The page must be at the version that was compared, or a change of somebody would be lost.
            let version = record.as_ref().map(|record| record.version);
            if version != known {
                return Ok(false);
            }
            let old: Option<&Fact> = record.as_ref().map(|record| &record.fact);
            let fact = match &one.bytes {
                Some(bytes) => {
                    let from = FromFile {
                        folder: self.rule_key.clone(),
                        path: one.path.clone(),
                        sha256: one.file.clone(),
                    };
                    from_file(bytes, from, old, self.files)?
                }
                None => match old.and_then(to_trash) {
                    Some(fact) => fact,
                    None => return Ok(false),
                },
            };
            expected.push(Expected { key: one.key.clone(), version });
            writes.push(Write::new(one.key.clone(), fact));
        }
        match fits_their_kinds(self.store, &writes, Key::clone).await {
            Ok(()) => {}
            Err(AppError::Store(why)) => return Err(why.into()),
            // Each of them alone, so that the others do not wait for one.
            Err(_) if batch.len() > 1 => return Ok(false),
            Err(why) => {
                self.wait_for(&batch[0].path, Some(keys[0].clone()), &why.to_string());
                return Ok(true);
            }
        }
        let done = match self.store.commit(writes, expected, self.by.clone()).await {
            // Someone changed or moved one of them at the same moment.
            Err(StoreError::Conflict { .. } | StoreError::Moved { .. }) => return Ok(false),
            done => done?,
        };
        // What this round writes can be lost too, and nobody reads it again.
        let mut new = ids.iter().zip(batch).zip(&done.versions).filter(|((_, one), version)| {
            self.kept.index.files.get(&one.path).and_then(|known| known.version).as_ref() != Some(version)
        });
        let stood = new.next().map(|((id, one), _)| {
            let id = id.clone().unwrap_or_else(|| FactId::begun(done.commit, done.recorded_at, &one.key));
            Stood { fact: id.address(), commit: done.commit, at: done.recorded_at }
        });
        self.stands_at(stood);
        for (one, version) in batch.iter().zip(done.versions) {
            let joining = self.kept.index.files.get_mut(&one.path).and_then(|known| known.joining.take());
            // Which version counts now, the round finds out after it has sent everything.
            let mut known = Known::new(one.key.clone(), Some(version));
            if let Some(bytes) = &one.bytes {
                known.page = Some(Seen { version, sha256: hash(bytes) });
                known.both = Some(Last::typed(version, Some(one.file.clone())));
                known.joining = joining;
                self.round.sent.push(one.path.clone());
            } else {
                known.both = Some(Last::typed(version, None));
                self.round.pages_away.push(one.path.clone());
            }
            self.kept.index.files.insert(one.path.clone(), known);
        }
        if done.commit.0 == self.kept.index.upto.0 + 1 {
            // Nobody else wrote in between, so there is nothing to read again.
            self.kept.index.upto = done.commit;
        }
        Ok(true)
    }
}
