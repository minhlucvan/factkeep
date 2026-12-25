//! Reads everything an answer needs, all from one moment.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{At, Key, Page, Record, Store, StoreError};
use factkeep_core::{public_by, review};

use crate::{Error, Facts, Reason, Seen, View};

const PAGE: usize = 1_000;
const READINGS: usize = 10;

/// Which facts to start from. Everything they rest on is loaded too.
#[derive(Clone, Copy)]
pub(crate) enum Wanted<'a> {
    Keys(&'a [Key]),
    Scope(Option<&'a Key>),
}

/// The versions that were read of each fact, oldest first.
type Versions = BTreeMap<Key, Vec<Record>>;

pub(crate) struct Loaded {
    /// Every fact the view shows, among those asked for and those below them.
    pub facts: BTreeMap<Key, Seen>,
    /// Every version that was read. Without `history`, a view that needs no older ones reads only the newest.
    pub versions: Versions,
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
            let versions = self.read(wanted, history).await?;
            if versions == before {
                return self.judge(versions, within_days);
            }
            before = versions;
        }
        Err(Error::Busy)
    }

    async fn read(&self, wanted: Wanted<'_>, history: bool) -> Result<Versions, StoreError> {
        let (at, history) = match self.view {
            View::Latest => (At::Latest, history),
            View::AsOf(date) => (At::Time(date), history),
            // The rule must see every version, whenever it was recorded.
            View::PublicBy(_) => (At::Latest, true),
        };
        let mut next: BTreeSet<Key> = match wanted {
            Wanted::Keys(keys) => keys.iter().cloned().collect(),
            Wanted::Scope(scope) => self.scan(scope, at).await?.into_iter().collect(),
        };
        let mut versions = Versions::new();
        while !next.is_empty() {
            let keys: Vec<Key> = std::mem::take(&mut next).into_iter().collect();
            let found: Vec<Vec<Record>> = if history {
                self.store.history(&keys, at).await?
            } else {
                self.store
                    .get_many(&keys, at)
                    .await?
                    .into_iter()
                    .map(|one| one.into_iter().collect())
                    .collect()
            };
            versions.extend(keys.into_iter().zip(found));
            let sources = versions.values().flatten().flat_map(|record| &record.fact.rests_on);
            next = sources.map(|s| &s.key).filter(|key| !versions.contains_key(*key)).cloned().collect();
        }
        Ok(versions)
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

    fn judge(&self, versions: Versions, within_days: u32) -> Result<Loaded, Error> {
        let shown: Vec<Record> = match self.view {
            View::PublicBy(date) => public_by(&flat(&versions), date),
            _ => versions.values().filter_map(|all| all.last().cloned()).collect(),
        };
        let mut reasons: BTreeMap<Key, Vec<Reason>> = review(&shown, self.horizon(within_days)?)
            .into_iter()
            .map(|finding| (finding.key, finding.reasons.into_iter().map(Reason::from).collect()))
            .collect();
        let seen = |record: Record| {
            let reasons = reasons.remove(&record.key).unwrap_or_default();
            (record.key.clone(), Seen { record, reasons })
        };
        Ok(Loaded { facts: shown.into_iter().map(seen).collect(), versions })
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
