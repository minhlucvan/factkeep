//! A store that keeps every version in memory. It is the smallest example of a store: copy it to start a new one.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard};

use factkeep_contract::{
    At, Author, Changed, Clock, CommitId, Committed, Expected, Key, Page, Record, Store, StoreError,
    Timestamp, Version, Write,
};

/// Keeps every version until it is dropped.
pub struct MemoryStore {
    clock: Clock,
    history: Mutex<History>,
}

#[derive(Debug, Default)]
struct History {
    /// When each commit was recorded. The first commit is number 1.
    commits: Vec<Timestamp>,
    /// Every version of each key, oldest first.
    records: BTreeMap<Key, Vec<Record>>,
}

impl MemoryStore {
    /// An empty store that reads the time from `clock`.
    pub fn new(clock: Clock) -> Self {
        Self { clock, history: Mutex::default() }
    }

    fn lock(&self) -> Result<MutexGuard<'_, History>, StoreError> {
        self.history.lock().map_err(|_| StoreError::Backend("a writer stopped part way".into()))
    }
}

impl History {
    fn last(&self) -> u64 {
        self.commits.len() as u64
    }

    fn resolve(&self, at: At) -> Result<CommitId, StoreError> {
        match at {
            At::Commit(commit) if commit.0 > self.last() => Err(StoreError::UnknownCommit(commit)),
            At::Commit(commit) => Ok(commit),
            At::Latest => Ok(CommitId(self.last())),
            // Dates never go back, so the last commit of a moment is the last one at or before it.
            At::Time(moment) => {
                Ok(CommitId(self.commits.partition_point(|recorded| *recorded <= moment) as u64))
            }
        }
    }

    fn version(&self, key: &Key) -> Option<Version> {
        self.latest(key).map(|record| record.version)
    }

    fn latest(&self, key: &Key) -> Option<&Record> {
        self.records.get(key)?.last()
    }
}

fn as_of(versions: &[Record], at: CommitId) -> Option<&Record> {
    versions.iter().rev().find(|record| record.commit <= at)
}

impl Store for MemoryStore {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        let history = self.lock()?;
        let at = history.resolve(at)?;
        Ok(keys.iter().map(|key| as_of(history.records.get(key)?, at).cloned()).collect())
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        let history = self.lock()?;
        let at = history.resolve(at)?;
        let upto = |versions: &Vec<Record>| {
            versions.iter().take_while(|record| record.commit <= at).cloned().collect()
        };
        Ok(keys.iter().map(|key| history.records.get(key).map(upto).unwrap_or_default()).collect())
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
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

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        let history = self.lock()?;
        let last = CommitId(history.last());
        if last <= after {
            return Ok(Changed { records: Vec::new(), unreadable: Vec::new(), upto: after, last });
        }
        let newest = history.records.values().filter_map(|versions| versions.last());
        let mut found: Vec<&Record> = newest.filter(|record| record.commit > after).collect();
        found.sort_by_key(|record| record.commit);
        let end = limit.checked_sub(1).and_then(|index| found.get(index)).map(|record| record.commit);
        let fits = |record: &&&Record| end.is_none_or(|end| record.commit <= end);
        let records: Vec<Record> = found.iter().take_while(fits).copied().cloned().collect();
        let upto = if records.len() < found.len() { end.unwrap_or(last) } else { last };
        Ok(Changed { records, unreadable: Vec::new(), upto, last })
    }

    async fn commit(
        &self,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        by: Author,
    ) -> Result<Committed, StoreError> {
        by.check()?;
        let mut history = self.lock()?;
        let mut written = BTreeSet::new();
        for write in &writes {
            write.check()?;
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

        let last = history.commits.last().copied();
        let now = (self.clock)();
        let changes =
            |write: &Write| history.latest(&write.key).is_none_or(|record| record.fact != write.fact);
        if !writes.iter().any(changes) {
            let versions = writes.iter().filter_map(|write| history.version(&write.key)).collect();
            return Ok(Committed {
                commit: CommitId(history.last()),
                recorded_at: last.unwrap_or(now),
                versions,
            });
        }
        let recorded_at = last.map_or(now, |last| now.max(last));
        history.commits.push(recorded_at);
        let commit = CommitId(history.last());
        let versions = writes
            .into_iter()
            .map(|Write { key, fact, .. }| {
                let version = match history.latest(&key) {
                    Some(record) if record.fact == fact => return record.version,
                    Some(record) => Version(record.version.0 + 1),
                    None => Version(1),
                };
                let record = Record {
                    id: None,
                    made: None,
                    addresses: Vec::new(),
                    before: Vec::new(),
                    key: key.clone(),
                    version,
                    commit,
                    recorded_at,
                    by: by.clone(),
                    fact,
                };
                history.records.entry(key).or_default().push(record);
                version
            })
            .collect();
        Ok(Committed { commit, recorded_at, versions })
    }
}
