//! What every request needs: the store, the seal and the open frames.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use factkeep_contract::{
    At, Expected, Key, Page, Record, Review, Status, Store, StoreError, Timestamp, Unreadable, Version,
};
use factkeep_core::{Finding, Reason, Stand, review, standing};

use crate::seal::{Seal, secret};

/// A request that cannot be answered, in words for the person.
#[derive(Debug)]
pub struct Refusal {
    pub status: u16,
    pub problem: String,
}

impl Refusal {
    pub fn new(status: u16, problem: impl Into<String>) -> Self {
        Self { status, problem: problem.into() }
    }
}

impl From<StoreError> for Refusal {
    fn from(error: StoreError) -> Self {
        let status = if matches!(error, StoreError::Unreadable(_)) { 409 } else { 500 };
        Self::new(status, error.to_string())
    }
}

pub struct Desk<S> {
    pub store: Arc<S>,
    pub seal: Seal,
    pub by: String,
    /// In minutes. The page shows every date in it, so that a day is the same day everywhere.
    pub utc_offset: i32,
    pub files: Option<PathBuf>,
    pub tickets: Mutex<VecDeque<(String, Key, Version)>>,
}

/// How many facts to read at once.
pub const PAGE: usize = 500;
/// How many frames stay open. The oldest closes first.
const TICKETS: usize = 64;

/// The facts that the store holds and cannot read, each with what is wrong and what to do. Whoever reads around them
/// must say so.
pub type Bad = BTreeMap<Key, String>;

/// Every version of a fact, and every version of its decision.
pub struct Reviewed {
    pub versions: Vec<Record>,
    pub decisions: Vec<Record>,
}

impl<S: Store> Desk<S> {
    pub async fn latest(&self, keys: &[Key], bad: &mut Bad) -> Result<Vec<Record>, StoreError> {
        Ok(self.read(keys, false, bad).await?.into_iter().flatten().collect())
    }

    /// Every version of each fact, in the order asked.
    pub async fn histories(&self, keys: &[Key], bad: &mut Bad) -> Result<Vec<Vec<Record>>, StoreError> {
        self.read(keys, true, bad).await
    }

    /// Reads around the facts that cannot be read: they have no records here, and are added to `bad`.
    async fn read(&self, keys: &[Key], all: bool, bad: &mut Bad) -> Result<Vec<Vec<Record>>, StoreError> {
        let mut found = Vec::new();
        for keys in keys.chunks(PAGE) {
            loop {
                let good: Vec<Key> = keys.iter().filter(|key| !bad.contains_key(key)).cloned().collect();
                let read = if all {
                    self.store.history(&good, At::Latest).await
                } else {
                    let read = self.store.get_many(&good, At::Latest).await;
                    read.map(|read| read.into_iter().map(|one| one.into_iter().collect()).collect())
                };
                match read {
                    Ok(read) => {
                        let mut read = read.into_iter();
                        let each = keys.iter().map(|key| {
                            if bad.contains_key(key) { Vec::new() } else { read.next().unwrap_or_default() }
                        });
                        found.extend(each);
                        break;
                    }
                    // Each turn takes away at least one key, so this ends.
                    Err(StoreError::Unreadable(more)) if more.iter().any(|one| good.contains(&one.key)) => {
                        bad.extend(more.into_iter().map(|one| (one.key, one.problem)));
                    }
                    Err(error) => return Err(error),
                }
            }
        }
        Ok(found)
    }

    pub async fn keys(&self, scope: Option<&Key>) -> Result<Vec<Key>, StoreError> {
        let mut found: Vec<Key> = Vec::new();
        loop {
            let page = Page { after: found.last().cloned(), limit: PAGE };
            let keys = self.store.scan(scope, page, At::Latest).await?;
            let last = keys.len() < PAGE;
            found.extend(keys);
            if last {
                return Ok(found);
            }
        }
    }

    /// The latest record of everything under these records, however deep. A fact that is missing is left out.
    pub async fn underneath(&self, records: &[Record], bad: &mut Bad) -> Result<Vec<Record>, StoreError> {
        let mut seen: BTreeSet<Key> = records.iter().map(|record| record.key.clone()).collect();
        let mut found: Vec<Record> = Vec::new();
        let mut next = sources(records, &mut seen);
        while !next.is_empty() {
            let level = self.latest(&next, bad).await?;
            next = sources(&level, &mut seen);
            found.extend(level);
        }
        Ok(found)
    }

    pub async fn reviewed(&self, keys: &[Key], bad: &mut Bad) -> Result<Vec<Reviewed>, StoreError> {
        let decisions: Vec<Key> = keys.iter().map(Review::decision_key).collect();
        let versions = self.histories(keys, bad).await?;
        let decided = self.histories(&decisions, bad).await?;
        let both = versions.into_iter().zip(decided);
        Ok(both.map(|(versions, decisions)| Reviewed { versions, decisions }).collect())
    }

    /// Refuses if someone removed the fact. Its history can still be read, so that is easy to miss.
    pub async fn present(&self, key: &Key) -> Result<(), Refusal> {
        let found = self.store.get_many(std::slice::from_ref(key), At::Latest).await?;
        if found.iter().any(Option::is_some) {
            return Ok(());
        }
        Err(Refusal::new(409, format!("`{key}` is no longer in the store, so nothing was saved")))
    }

    /// Every comment on a fact, each with its history, in the order they were made.
    pub async fn comments(&self, of: &Key, bad: &mut Bad) -> Result<Vec<Vec<Record>>, StoreError> {
        let mut keys: Vec<_> = self
            .keys(Some(&Review::scope(of)))
            .await?
            .into_iter()
            .filter_map(|key| Some((comment(of, &key)?, key)))
            .collect();
        keys.sort();
        let keys: Vec<Key> = keys.into_iter().map(|(_, key)| key).collect();
        self.histories(&keys, bad).await
    }

    /// Whether the app itself wrote a review, and what it is about has not been altered since.
    pub fn sealed(&self, stored: &Record, versions: &[Record]) -> bool {
        let about = versions.first().and_then(|first| {
            let version = Review::version_of(stored, &first.key)?;
            versions.iter().find(|record| record.version == version)
        });
        about.is_some_and(|about| self.seal.holds(stored, about))
    }

    /// Whether a comment still asks for something. Only the person can settle what the person asked.
    pub fn is_open(&self, history: &[Record], versions: &[Record]) -> bool {
        let settled = |record: &&Record| record.fact.status != Status::Proposed;
        if history.first().is_some_and(|first| self.sealed(first, versions)) {
            !history.iter().filter(settled).any(|record| self.sealed(record, versions))
        } else {
            !history.last().as_ref().is_some_and(settled)
        }
    }

    pub fn stand<'a>(&self, record: &Record, reviewed: &'a Reviewed) -> Stand<'a> {
        standing(record, &reviewed.decisions, |decision| self.sealed(decision, &reviewed.versions))
    }

    /// Changes when anything a person sees about this fact may have changed.
    pub async fn mark(&self, of: &Key) -> Result<String, StoreError> {
        let mut bad = Bad::new();
        let mut all = self.latest(std::slice::from_ref(of), &mut bad).await?;
        all.extend(self.underneath(&all, &mut bad).await?);
        all.extend(self.latest(&self.keys(Some(&Review::scope(of))).await?, &mut bad).await?);
        Ok(mark(&all, &bad))
    }

    /// Changes when anything in the store has changed.
    pub async fn pulse(&self) -> Result<String, StoreError> {
        let mut bad = Bad::new();
        let all = self.latest(&self.keys(None).await?, &mut bad).await?;
        Ok(mark(&all, &bad))
    }

    /// Makes an address for a frame. A frame cannot send the secret, so the address is random and opens one version.
    pub fn ticket(&self, key: Key, version: Version) -> io::Result<String> {
        let ticket = secret()?;
        let mut tickets = self.tickets.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if tickets.len() == TICKETS {
            tickets.pop_front();
        }
        tickets.push_back((ticket.clone(), key, version));
        Ok(ticket)
    }

    pub fn framed(&self, ticket: &str) -> Option<(Key, Version)> {
        let tickets = self.tickets.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        tickets.iter().find(|(open, ..)| open == ticket).map(|(_, key, version)| (key.clone(), *version))
    }
}

fn sources(records: &[Record], seen: &mut BTreeSet<Key>) -> Vec<Key> {
    let all = records.iter().flat_map(|record| &record.fact.rests_on).map(|source| source.key.clone());
    all.filter(|key| seen.insert(key.clone())).collect()
}

/// The number of a comment on `of`, or nothing if the key is something else, such as a comment on a fact below it.
pub fn comment(of: &Key, key: &Key) -> Option<u64> {
    let number = key.as_str().rsplit_once("/c")?.1.parse().ok()?;
    (Review::comment_key(of, number) == *key).then_some(number)
}

/// A person who mends a fact that could not be read must see it, so those count too.
pub fn mark(records: &[Record], bad: &Bad) -> String {
    let newest = records.iter().map(|record| record.commit.0).max().unwrap_or_default();
    let mut problems = DefaultHasher::new();
    bad.hash(&mut problems);
    // A removed fact leaves no newer commit behind, so the number of facts counts too.
    format!("{newest}-{}-{:x}", records.len(), problems.finish())
}

/// Refuses to go on around the facts that cannot be read.
pub fn whole(bad: Bad) -> Result<(), StoreError> {
    if bad.is_empty() {
        return Ok(());
    }
    Err(StoreError::Unreadable(bad.into_iter().map(|(key, problem)| Unreadable { key, problem }).collect()))
}

/// The facts that rest on one that cannot be read, however deep. Nobody can say whether they hold.
pub fn unchecked(records: &[Record], bad: &Bad) -> BTreeSet<Key> {
    let mut above: BTreeMap<&Key, Vec<&Key>> = BTreeMap::new();
    for record in records {
        for source in &record.fact.rests_on {
            above.entry(&source.key).or_default().push(&record.key);
        }
    }
    let mut found = BTreeSet::new();
    let mut next: Vec<&Key> = bad.keys().collect();
    while let Some(key) = next.pop() {
        for above in above.get(key).into_iter().flatten() {
            if found.insert((*above).clone()) {
                next.push(above);
            }
        }
    }
    found
}

pub fn now() -> Timestamp {
    let millis =
        SystemTime::now().duration_since(UNIX_EPOCH).map(|passed| passed.as_millis()).unwrap_or_default();
    let latest = || Timestamp::from_millis(0).unwrap_or_else(|_| unreachable!("1970 is a date"));
    i64::try_from(millis).ok().and_then(|millis| Timestamp::from_millis(millis).ok()).unwrap_or_else(latest)
}

/// What the core says is wrong underneath one fact.
#[derive(Default)]
pub struct Ground {
    /// Sources that moved, are missing or are stale themselves.
    pub moved: Vec<Key>,
    /// Sources marked wrong, superseded or disputed.
    pub weak: Vec<Key>,
    pub due: Option<Timestamp>,
}

impl Ground {
    pub fn of(finding: Option<&Finding>) -> Self {
        let mut ground = Self::default();
        for reason in finding.into_iter().flat_map(|finding| &finding.reasons) {
            match reason {
                Reason::Stale(keys) => ground.moved.clone_from(keys),
                Reason::WeakSource(keys) => ground.weak.clone_from(keys),
                Reason::Due(due) => ground.due = Some(*due),
                _ => {}
            }
        }
        ground
    }

    pub fn under(record: &Record, underneath: &[Record]) -> Self {
        let mut all = underneath.to_vec();
        all.push(record.clone());
        Self::of(review(&all, now()).iter().find(|finding| finding.key == record.key))
    }
}

/// What must not have moved for a decision to be about what the person saw.
pub fn unmoved(records: &[Record]) -> impl Iterator<Item = Expected> {
    let versions: BTreeMap<_, _> =
        records.iter().map(|record| (record.key.clone(), record.version)).collect();
    versions.into_iter().map(|(key, version)| Expected { key, version: Some(version) })
}
