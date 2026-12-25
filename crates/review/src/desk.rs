//! What every request needs: the store, the seal and the open frames.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use factkeep_contract::{
    At, Expected, Key, Page, Record, Review, Status, Store, StoreError, Timestamp, Version,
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
        Self::new(500, error.to_string())
    }
}

pub struct Desk<S> {
    pub store: Arc<S>,
    pub seal: Seal,
    pub by: String,
    pub files: Option<PathBuf>,
    pub tickets: Mutex<VecDeque<(String, Key, Version)>>,
}

/// How many facts to read at once.
pub const PAGE: usize = 500;
/// How many frames stay open. The oldest closes first.
const TICKETS: usize = 64;

/// Every version of a fact, and every version of its decision.
pub struct Reviewed {
    pub versions: Vec<Record>,
    pub decisions: Vec<Record>,
}

impl<S: Store> Desk<S> {
    pub async fn latest(&self, keys: &[Key]) -> Result<Vec<Record>, StoreError> {
        let mut found = Vec::new();
        for keys in keys.chunks(PAGE) {
            found.extend(self.store.get_many(keys, At::Latest).await?.into_iter().flatten());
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
    pub async fn underneath(&self, records: &[Record]) -> Result<Vec<Record>, StoreError> {
        let mut seen: BTreeSet<Key> = records.iter().map(|record| record.key.clone()).collect();
        let mut found: Vec<Record> = Vec::new();
        let mut next = sources(records, &mut seen);
        while !next.is_empty() {
            let level = self.latest(&next).await?;
            next = sources(&level, &mut seen);
            found.extend(level);
        }
        Ok(found)
    }

    pub async fn reviewed(&self, keys: &[Key]) -> Result<Vec<Reviewed>, StoreError> {
        let decisions: Vec<Key> = keys.iter().map(Review::decision_key).collect();
        let mut versions = Vec::new();
        for keys in keys.chunks(PAGE) {
            versions.extend(self.store.history(keys, At::Latest).await?);
        }
        let mut decided = Vec::new();
        for keys in decisions.chunks(PAGE) {
            decided.extend(self.store.history(keys, At::Latest).await?);
        }
        let both = versions.into_iter().zip(decided);
        Ok(both.map(|(versions, decisions)| Reviewed { versions, decisions }).collect())
    }

    /// Every comment on a fact, each with its history, in the order they were made.
    pub async fn comments(&self, of: &Key) -> Result<Vec<Vec<Record>>, StoreError> {
        let mut keys: Vec<_> = self
            .keys(Some(&Review::scope(of)))
            .await?
            .into_iter()
            .filter_map(|key| Some((comment(of, &key)?, key)))
            .collect();
        keys.sort();
        let keys: Vec<Key> = keys.into_iter().map(|(_, key)| key).collect();
        let mut found = Vec::new();
        for keys in keys.chunks(PAGE) {
            found.extend(self.store.history(keys, At::Latest).await?);
        }
        Ok(found)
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
    pub async fn mark(&self, of: &Key) -> Result<u64, StoreError> {
        let mut all = self.latest(std::slice::from_ref(of)).await?;
        all.extend(self.underneath(&all).await?);
        all.extend(self.latest(&self.keys(Some(&Review::scope(of))).await?).await?);
        Ok(mark(&all))
    }

    /// Changes when anything in the store has changed.
    pub async fn pulse(&self) -> Result<u64, StoreError> {
        Ok(mark(&self.latest(&self.keys(None).await?).await?))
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

pub fn mark(records: &[Record]) -> u64 {
    records.iter().map(|record| record.commit.0).max().unwrap_or_default()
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
