//! A store that keeps every version in memory. It is the smallest example of a store: copy it to start a new one.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard};

use factkeep_contract::moves::{self, Admitted, Log, Move, Stretch, Trace};
use factkeep_contract::{
    At, Author, Changed, Clock, CommitId, Committed, Expected, FactId, Key, Page, Record, Store, StoreError,
    Timestamp, Version, Write,
};

/// Keeps every version until it is dropped.
pub struct MemoryStore {
    clock: Clock,
    history: Mutex<History>,
}

#[derive(Debug, Default)]
struct History {
    /// When each commit was recorded, and the keys it wrote, in order. The first commit is number 1.
    commits: Vec<(Timestamp, Vec<Key>)>,
    /// Every version by the key it was written at, oldest first. After a move, one key can hold versions of two facts.
    records: BTreeMap<Key, Vec<Record>>,
    /// Every move, oldest first. The first one is number 1.
    moves: Vec<Move>,
    /// Where in `moves` each key was left, and where each one was gone to.
    left: BTreeMap<Key, Vec<usize>>,
    came: BTreeMap<Key, Vec<usize>>,
}

/// The history as it was after one commit.
struct Then<'a> {
    history: &'a History,
    at: CommitId,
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

    fn at(&self, at: At) -> Result<Then<'_>, StoreError> {
        let at = match at {
            At::Commit(commit) if commit.0 > self.last() => return Err(StoreError::UnknownCommit(commit)),
            At::Commit(commit) => commit,
            At::Latest => CommitId(self.last()),
            // Dates never go back, so the last commit of a moment is the last one at or before it.
            At::Time(moment) => {
                CommitId(self.commits.partition_point(|(recorded, _)| *recorded <= moment) as u64)
            }
        };
        Ok(Then { history: self, at })
    }

    fn record(&self, key: &Key, version: Version) -> Option<&Record> {
        let versions = self.records.get(key)?;
        versions.get(versions.binary_search_by_key(&version, |record| record.version).ok()?)
    }

    fn add_move(&mut self, one: Move) {
        self.left.entry(one.from.clone()).or_default().push(self.moves.len());
        self.came.entry(one.to.clone()).or_default().push(self.moves.len());
        self.moves.push(one);
    }
}

impl Then<'_> {
    /// How many moves there were.
    fn moves(&self) -> usize {
        self.history.moves.partition_point(|one| one.commit <= self.at)
    }

    /// The last of these moves with a smaller number than `end`.
    fn last_move(&self, of: &BTreeMap<Key, Vec<usize>>, key: &Key, end: u64) -> Option<Move> {
        let all = of.get(key)?;
        let end = self.moves().min(usize::try_from(end - 1).unwrap_or(usize::MAX));
        let last = all.partition_point(|index| *index < end).checked_sub(1)?;
        Some(self.history.moves[all[last]].clone())
    }

    /// The versions that were written at `key`.
    fn versions(&self, key: &Key) -> &[Record] {
        let all = self.history.records.get(key).map(Vec::as_slice).unwrap_or_default();
        &all[..all.partition_point(|record| record.commit <= self.at)]
    }

    fn id(&self, first: &Record) -> Option<FactId> {
        let (recorded_at, keys) = &self.history.commits[first.commit.0 as usize - 1];
        Some(FactId::of(first.commit, keys.binary_search(&first.key).ok()? + 1, *recorded_at))
    }

    fn get(&self, key: &Key) -> Result<Option<Record>, StoreError> {
        let Some(trace) = Trace::find(self, key)? else { return Ok(None) };
        let newest = trace.newest(self)?.and_then(|(key, version)| self.history.record(key, version));
        newest.map(|record| trace.complete(self, record.clone())).transpose()
    }

    fn history(&self, key: &Key) -> Result<Vec<Record>, StoreError> {
        let Some(trace) = Trace::find(self, key)? else { return Ok(Vec::new()) };
        let id = trace.id(self)?;
        let mut all = Vec::new();
        for Stretch { key, above, left } in &trace.stretches {
            let is_here = |record: &&Record| {
                record.version > *above && left.as_ref().is_none_or(|left| record.version <= left.version)
            };
            let here = self.versions(key).iter().filter(is_here).cloned();
            all.extend(here.map(|record| Record { id: id.clone(), ..record }));
        }
        if let Some(newest) = all.pop() {
            all.push(Record { key: newest.key.clone(), ..trace.complete(self, newest)? });
        }
        Ok(all)
    }

    fn standing(&self) -> Result<Vec<Key>, StoreError> {
        let mut keys: BTreeSet<&Key> = self.history.records.keys().collect();
        keys.extend(self.history.came.keys());
        let mut standing = Vec::new();
        for key in keys {
            if moves::stands(self, key)? {
                standing.push(key.clone());
            }
        }
        Ok(standing)
    }
}

impl Log for Then<'_> {
    fn left(&self, key: &Key, end: u64) -> Result<Option<Move>, StoreError> {
        Ok(self.last_move(&self.history.left, key, end))
    }

    fn came(&self, key: &Key, end: u64) -> Result<Option<Move>, StoreError> {
        Ok(self.last_move(&self.history.came, key, end))
    }

    fn next(&self, key: &Key, start: u64) -> Result<Option<Move>, StoreError> {
        let all = self.history.left.get(key).map(Vec::as_slice).unwrap_or_default();
        let next = all.iter().map(|index| &self.history.moves[*index]).find(|one| one.number > start);
        Ok(next.filter(|one| one.commit <= self.at).cloned())
    }

    fn begun(&self, key: &Key, above: Version) -> Result<Option<FactId>, StoreError> {
        Ok(self.versions(key).iter().find(|record| record.version > above).and_then(|first| self.id(first)))
    }

    fn written(&self, commit: CommitId, place: usize) -> Result<Option<(Key, u64)>, StoreError> {
        if commit > self.at || commit.0 == 0 || place == 0 {
            return Ok(None);
        }
        let key = self.history.commits[commit.0 as usize - 1].1.get(place - 1);
        let start = Then { history: self.history, at: commit }.moves() as u64;
        Ok(key.map(|key| (key.clone(), start)))
    }

    fn newest(
        &self,
        key: &Key,
        above: Version,
        upto: Option<Version>,
    ) -> Result<Option<Version>, StoreError> {
        let fits = |version: &Version| upto.is_none_or(|upto| *version <= upto);
        let newest = self.versions(key).iter().rev().map(|record| record.version).find(fits);
        Ok(newest.filter(|version| *version > above))
    }
}

impl Store for MemoryStore {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        let history = self.lock()?;
        let then = history.at(at)?;
        keys.iter().map(|key| then.get(key)).collect()
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        let history = self.lock()?;
        let then = history.at(at)?;
        keys.iter().map(|key| then.history(key)).collect()
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        let history = self.lock()?;
        let mut keys = history.at(at)?.standing()?;
        keys.retain(|key| scope.is_none_or(|scope| key.is_within(scope)));
        keys.retain(|key| page.after.as_ref().is_none_or(|after| key > after));
        keys.truncate(page.limit);
        Ok(keys)
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        let history = self.lock()?;
        let last = CommitId(history.last());
        if last <= after {
            return Ok(Changed { records: Vec::new(), unreadable: Vec::new(), upto: after, last });
        }
        let then = history.at(At::Latest)?;
        let mut found = Vec::new();
        for key in then.standing()? {
            found.extend(then.get(&key)?.map(|record| (record.touched(), record)));
        }
        found.retain(|(commit, _)| *commit > after);
        found.sort_by_key(|(commit, _)| *commit);
        let end = limit.checked_sub(1).and_then(|index| found.get(index)).map(|(commit, _)| *commit);
        let all = found.len();
        found.retain(|(commit, _)| end.is_none_or(|end| *commit <= end));
        let upto = if found.len() < all { end.unwrap_or(last) } else { last };
        let records = found.into_iter().map(|(_, record)| record).collect();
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
        let admitted = moves::admit(&history.at(At::Latest)?, &writes, &expected)?;
        let last = history.commits.last().map(|(recorded_at, _)| *recorded_at);
        let now = (self.clock)();
        let recorded_at = last.map_or(now, |last| now.max(last));
        let commit = CommitId(history.last() + 1);
        let (mut versions, mut records, mut moved) = (Vec::new(), Vec::new(), Vec::new());
        for (write, Admitted { newest, last }) in writes.into_iter().zip(admitted) {
            let Write { key, fact, from, made, .. } = write;
            if let Some(from) = from {
                moved.push((from, key.clone(), last));
            }
            let same = newest.and_then(|(key, version)| history.record(&key, version));
            if same.is_some_and(|record| record.fact == fact) {
                versions.push(last);
                continue;
            }
            let version = Version(last.0 + 1);
            versions.push(version);
            let (addresses, before, by) = (Vec::new(), Vec::new(), by.clone());
            records.push(Record {
                id: None,
                key,
                version,
                commit,
                recorded_at,
                by,
                made,
                addresses,
                before,
                fact,
            });
        }
        if records.is_empty() && moved.is_empty() {
            let (commit, recorded_at) = (CommitId(history.last()), last.unwrap_or(now));
            return Ok(Committed { commit, recorded_at, versions });
        }
        for (from, to, version) in moved {
            let number = history.moves.len() as u64 + 1;
            let by = by.clone();
            history.add_move(Move { number, commit, moved_at: recorded_at, by, from, to, version });
        }
        let mut keys: Vec<Key> = records.iter().map(|record| record.key.clone()).collect();
        keys.sort();
        history.commits.push((recorded_at, keys));
        for record in records {
            history.records.entry(record.key.clone()).or_default().push(record);
        }
        Ok(Committed { commit, recorded_at, versions })
    }
}
