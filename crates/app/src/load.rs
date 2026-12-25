//! Reads everything an answer needs, all from one moment.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{At, Key, Page, Record, Review, Status, Store, StoreError, Unreadable, is_kept};
use factkeep_core::{public_by, review};

use crate::{Error, Facts, Finding, Reason, Seen, View};

const PAGE: usize = 1_000;
const READINGS: usize = 10;

/// Which facts to start from. Everything they rest on is loaded too.
#[derive(Clone, Copy)]
pub(crate) enum Wanted<'a> {
    Keys(&'a [Key]),
    Scope(Option<&'a Key>),
    /// Every fact but those that Factkeep keeps for itself.
    Theirs,
}

impl<'a> Wanted<'a> {
    /// What an answer about a scope is about. Factkeep's own facts are in it only if the scope names them.
    pub fn about(scope: Option<&'a Key>) -> Self {
        scope.map_or(Self::Theirs, |scope| Self::Scope(Some(scope)))
    }
}

/// The versions that were read of each fact, oldest first.
type Versions = BTreeMap<Key, Vec<Record>>;

/// One reading of the store.
#[derive(PartialEq)]
struct Read {
    versions: Versions,
    unreadable: BTreeMap<Key, String>,
    /// What people decided about the proposals among them. It only helps to judge, and is no part of an answer.
    decisions: Versions,
}

pub(crate) struct Loaded {
    /// Every fact the view shows, among those asked for, those below them, and the decisions about them.
    pub facts: BTreeMap<Key, Seen>,
    /// Every version that was read. Without `history`, a view that needs no older ones reads only the newest.
    pub versions: Versions,
    /// The facts that cannot be read, and why. None of them was asked for by its key.
    pub unreadable: BTreeMap<Key, String>,
}

impl Loaded {
    /// The facts in a scope that cannot be read, as findings.
    pub fn unreadable(&self, scope: Option<&Key>) -> Vec<Finding> {
        let inside = self.unreadable.iter().filter(|(key, _)| scope.is_none_or(|scope| key.is_within(scope)));
        let finding = |(key, problem): (&Key, &String)| Finding {
            key: key.clone(),
            reasons: vec![Reason::Unreadable { problem: problem.clone() }],
        };
        inside.map(finding).collect()
    }

    /// Refuses if anything cannot be read.
    pub fn whole(self) -> Result<Self, StoreError> {
        if self.unreadable.is_empty() {
            return Ok(self);
        }
        let unreadable = self.unreadable.into_iter().map(|(key, problem)| Unreadable { key, problem });
        Err(StoreError::Unreadable(unreadable.collect()))
    }
}

impl<S: Store> Facts<S> {
    /// Loads facts with their reasons, judged `within_days` from now.
    ///
    /// The store may change between two reads. Versions only grow, so if two readings in a row are equal, all of
    /// it was in the store together at the moment between them.
    pub(crate) async fn load(
        &self,
        wanted: Wanted<'_>,
        history: bool,
        within_days: u32,
    ) -> Result<Loaded, Error> {
        let mut before = self.read(wanted, history).await?;
        for _ in 1..READINGS {
            let now = self.read(wanted, history).await?;
            if now == before {
                return self.judge(now, within_days);
            }
            before = now;
        }
        Err(Error::Busy)
    }

    async fn read(&self, wanted: Wanted<'_>, history: bool) -> Result<Read, Error> {
        let (at, history) = match self.view {
            View::Latest => (At::Latest, history),
            View::AsOf(date) => (At::Time(date), history),
            // The rule must see every version, whenever it was recorded.
            View::PublicBy(_) => (At::Latest, true),
        };
        let mut next: BTreeSet<Key> = match wanted {
            Wanted::Keys(keys) => keys.iter().cloned().collect(),
            Wanted::Scope(scope) => self.scan(scope, at).await?.into_iter().collect(),
            Wanted::Theirs => self.scan(None, at).await?.into_iter().filter(|key| !is_kept(key)).collect(),
        };
        let mut versions = Versions::new();
        let mut unreadable = BTreeMap::new();
        let asked = |bad: &Unreadable| matches!(wanted, Wanted::Keys(keys) if keys.contains(&bad.key));
        while !next.is_empty() {
            let keys: Vec<Key> = std::mem::take(&mut next).into_iter().collect();
            match self.versions(&keys, at, history).await {
                Ok(found) => versions.extend(keys.into_iter().zip(found)),
                // The date of a bad fact is unknown, so naming it could show it too early.
                Err(StoreError::Unreadable(_)) if matches!(self.view, View::PublicBy(_)) => {
                    let problem = "a fact cannot be read, so nobody can tell what was public: \
                                   run `factkeep check` without a past date to see which";
                    return Err(Error::Invalid(problem.into()));
                }
                Err(StoreError::Unreadable(bad)) if !bad.is_empty() && !bad.iter().any(asked) => {
                    unreadable.extend(bad.into_iter().map(|bad| (bad.key, bad.problem)));
                    next = keys.into_iter().filter(|key| !unreadable.contains_key(key)).collect();
                    continue;
                }
                Err(error) => return Err(error.into()),
            }
            let sources = versions.values().flatten().flat_map(|record| &record.fact.rests_on);
            let unseen = |key: &&Key| !versions.contains_key(*key) && !unreadable.contains_key(*key);
            next = sources.map(|source| &source.key).filter(unseen).cloned().collect();
        }
        let decisions = self.decisions(&versions, at, history).await?;
        Ok(Read { versions, unreadable, decisions })
    }

    /// The decisions about every proposal. One that cannot be read decides nothing.
    async fn decisions(&self, about: &Versions, at: At, history: bool) -> Result<Versions, Error> {
        let proposed = |record: &Record| record.fact.status == Status::Proposed;
        let open = about.iter().filter(|(key, all)| !is_kept(key) && all.iter().any(proposed));
        let mut keys: Vec<Key> =
            open.map(|(key, _)| Review::decision_key(key)).filter(|key| !about.contains_key(key)).collect();
        while !keys.is_empty() {
            match self.versions(&keys, at, history).await {
                Ok(found) => return Ok(keys.into_iter().zip(found).collect()),
                Err(StoreError::Unreadable(bad)) if bad.iter().any(|bad| keys.contains(&bad.key)) => {
                    keys.retain(|key| !bad.iter().any(|bad| bad.key == *key));
                }
                Err(error) => return Err(error.into()),
            }
        }
        Ok(Versions::new())
    }

    /// Every version of each fact, or only the newest.
    async fn versions(&self, keys: &[Key], at: At, history: bool) -> Result<Vec<Vec<Record>>, StoreError> {
        if history {
            return self.store.history(keys, at).await;
        }
        let found = self.store.get_many(keys, at).await?;
        Ok(found.into_iter().map(|one| one.into_iter().collect()).collect())
    }

    async fn scan(&self, scope: Option<&Key>, at: At) -> Result<Vec<Key>, StoreError> {
        let mut keys: Vec<Key> = Vec::new();
        loop {
            let page = Page { after: keys.last().cloned(), limit: PAGE };
            let found = self.store.scan(scope, page, at).await?;
            if found.is_empty() {
                return Ok(keys);
            }
            keys.extend(found);
        }
    }

    fn judge(&self, read: Read, within_days: u32) -> Result<Loaded, Error> {
        let Read { versions, unreadable, decisions } = read;
        let all = || versions.values().chain(decisions.values());
        let shown: Vec<Record> = match self.view {
            View::PublicBy(date) => public_by(&all().flatten().cloned().collect::<Vec<_>>(), date),
            _ => all().filter_map(|all| all.last().cloned()).collect(),
        };
        let mut reasons: BTreeMap<Key, Vec<Reason>> = review(&shown, self.horizon(within_days)?)
            .into_iter()
            .map(|finding| (finding.key, finding.reasons.into_iter().map(Reason::from).collect()))
            .collect();
        let seen = |record: Record| {
            let reasons = reasons.remove(&record.key).unwrap_or_default();
            (record.key.clone(), Seen { record, reasons })
        };
        Ok(Loaded { facts: shown.into_iter().map(seen).collect(), versions, unreadable })
    }

    fn horizon(&self, days: u32) -> Result<factkeep_contract::Timestamp, Error> {
        let millis = self.now().as_millis().saturating_add(i64::from(days) * 86_400_000);
        factkeep_contract::Timestamp::from_millis(millis)
            .map_err(|_| Error::Invalid(format!("{days} days from now is too far: ask for fewer")))
    }
}

pub(crate) fn flat(versions: &Versions) -> Vec<Record> {
    versions.values().flatten().cloned().collect()
}
