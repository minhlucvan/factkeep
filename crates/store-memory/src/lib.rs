//! A store that keeps every version in memory. It is the smallest example of a store: copy it to start a new one.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard};

use factkeep_contract::{
    CommitId, Committed, Expected, Key, Page, Record, Store, StoreError, Version, Write,
};

/// Keeps every version until it is dropped.
#[derive(Debug, Default)]
pub struct MemoryStore {
    history: Mutex<History>,
}

#[derive(Debug, Default)]
struct History {
    last: u64,
    /// Every version of each key, oldest first.
    records: BTreeMap<Key, Vec<Record>>,
}

impl MemoryStore {
    fn lock(&self) -> Result<MutexGuard<'_, History>, StoreError> {
        self.history.lock().map_err(|_| StoreError::Backend("a writer stopped part way".into()))
    }
}

impl History {
    fn resolve(&self, at: Option<CommitId>) -> Result<CommitId, StoreError> {
        match at {
            Some(commit) if commit.0 > self.last => Err(StoreError::UnknownCommit(commit)),
            Some(commit) => Ok(commit),
            None => Ok(CommitId(self.last)),
        }
    }

    fn version(&self, key: &Key) -> Option<Version> {
        self.records.get(key)?.last().map(|record| record.version)
    }
}

fn as_of(versions: &[Record], at: CommitId) -> Option<&Record> {
    versions.iter().rev().find(|record| record.commit <= at)
}

impl Store for MemoryStore {
    async fn get_many(&self, keys: &[Key], at: Option<CommitId>) -> Result<Vec<Option<Record>>, StoreError> {
        let history = self.lock()?;
        let at = history.resolve(at)?;
        Ok(keys.iter().map(|key| as_of(history.records.get(key)?, at).cloned()).collect())
    }

    async fn scan(
        &self,
        scope: Option<&Key>,
        page: Page,
        at: Option<CommitId>,
    ) -> Result<Vec<Key>, StoreError> {
        let history = self.lock()?;
        let at = history.resolve(at)?;
        Ok(history
            .records
            .iter()
            .filter(|(key, _)| scope.is_none_or(|scope| key.is_within(scope)))
            .filter(|(key, _)| page.after.as_ref().is_none_or(|after| *key > after))
            .filter(|(_, versions)| as_of(versions, at).is_some())
            .map(|(key, _)| key.clone())
            .take(page.limit)
            .collect())
    }

    async fn commit(&self, writes: Vec<Write>, expected: Vec<Expected>) -> Result<Committed, StoreError> {
        let mut history = self.lock()?;
        let mut written = BTreeSet::new();
        for write in &writes {
            if !written.insert(&write.key) {
                return Err(StoreError::DuplicateWrite(write.key.clone()));
            }
            if !expected.iter().any(|seen| seen.key == write.key) {
                return Err(StoreError::MissingExpectation(write.key.clone()));
            }
        }
        for Expected { key, version } in expected {
            let actual = history.version(&key);
            if actual != version {
                return Err(StoreError::Conflict { key, expected: version, actual });
            }
        }

        history.last += 1;
        let commit = CommitId(history.last);
        let versions = writes
            .into_iter()
            .map(|Write { key, fact }| {
                let version = Version(history.version(&key).map_or(1, |last| last.0 + 1));
                let record = Record { key: key.clone(), version, commit, fact };
                history.records.entry(key).or_default().push(record);
                version
            })
            .collect();
        Ok(Committed { commit, versions })
    }
}
