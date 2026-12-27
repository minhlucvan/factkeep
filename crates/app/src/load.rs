//! Reads everything an answer needs, all from one moment.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Act, At, Dependency, Edge, Fact, Key, Kind, Page, Record, Review, Status, Store, StoreError, Unreadable,
    Value, Version, is_kept,
};
use factkeep_core::{Standing, review, standing, versions_public_by};

use crate::{Decision, Error, Facts, Finding, Reason, Seen, View};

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
    /// What people decided about them, and what they said with it.
    decisions: Versions,
    /// If this store is a copy, the scope that it has. It is looked up only if a source is missing.
    copied: Option<Key>,
}

pub(crate) struct Loaded {
    /// Every fact the view shows, among those asked for, those below them, and the decisions about them.
    pub facts: BTreeMap<Key, Seen>,
    /// Every version that was read. Without `history`, a view that needs no older ones reads only the newest.
    pub versions: Versions,
    /// The facts that cannot be read, and why. None of them was asked for by its key.
    pub unreadable: BTreeMap<Key, String>,
    copied: Option<Key>,
}

/// Whether a copy of this scope never has this key.
fn outside(copied: Option<&Key>, key: &Key) -> bool {
    copied.is_some_and(|scope| !key.is_within(scope) && !is_kept(key))
}

impl Loaded {
    /// Whether this store is a copy of one scope, and the key lies outside it.
    pub fn is_outside(&self, key: &Key) -> bool {
        outside(self.copied.as_ref(), key)
    }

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
        let named = if let Wanted::Keys(keys) = wanted { keys } else { &[] };
        let decisions = self.decisions(&versions, named, at, history).await?;
        let is_missing = versions.values().any(Vec::is_empty);
        let copied = if is_missing { self.edge().await?.map(|edge| edge.scope) } else { None };
        Ok(Read { versions, unreadable, decisions, copied })
    }

    /// What this store is a copy of, as far as the view shows it. `None` for a store that is no copy.
    pub(crate) async fn edge(&self) -> Result<Option<Edge>, Error> {
        let at = if let View::AsOf(date) = self.view { At::Time(date) } else { At::Latest };
        let found = match self.store.get_many(&[Edge::key()], at).await {
            // Someone wrote over it. The next copy says so, and the facts can still be read.
            Err(StoreError::Unreadable(_)) => None,
            found => found?.pop().flatten(),
        };
        Ok(found.and_then(|record| Edge::read(&record.fact)?.ok()))
    }

    /// The decisions about these facts. One that cannot be read decides nothing. The words of a refusal come with it.
    /// Those of an approval come only for the facts that were `named`, because a list may hold thousands that are
    /// approved, and each would be one more look into the store.
    async fn decisions(
        &self,
        about: &Versions,
        named: &[Key],
        at: At,
        history: bool,
    ) -> Result<Versions, Error> {
        // Most stores have none, and then no fact needs a second look.
        let first = Page { after: None, limit: 1 };
        if self.store.scan(Some(&Review::place()), first, at).await?.is_empty() {
            return Ok(Versions::new());
        }
        let theirs = about.keys().filter(|key| !is_kept(key));
        let mut keys: Vec<Key> =
            theirs.map(Review::decision_key).filter(|key| !about.contains_key(key)).collect();
        let mut decisions = self.readable(std::mem::take(&mut keys), at, history).await?;
        if !history {
            let hidden = hidden_decisions(about, &decisions);
            decisions.extend(self.readable(hidden, at, true).await?);
        }
        let has_words = |record: &&Record| match act(record) {
            Some(Act::Refuse) => true,
            Some(Act::Approve) => record.fact.rests_on.iter().any(|about| named.contains(&about.key)),
            _ => false,
        };
        let with_words = decisions.values().flatten().filter(has_words);
        let with_words: BTreeSet<Key> =
            with_words.flat_map(|record| &record.fact.rests_on).map(|about| about.key.clone()).collect();
        for key in with_words {
            keys.extend(self.scan(Some(&Review::scope(&key)), at).await?);
        }
        keys.retain(|key| !decisions.contains_key(key));
        decisions.extend(self.readable(keys, at, history).await?);
        Ok(decisions)
    }

    /// Those of these facts that can be read.
    async fn readable(&self, mut keys: Vec<Key>, at: At, history: bool) -> Result<Versions, Error> {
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
        let Read { versions, unreadable, decisions, copied } = read;
        let others = || decisions.iter().filter(|(key, _)| !versions.contains_key(*key)).map(|(_, all)| all);
        let all = || versions.values().chain(others());
        let public = if let View::PublicBy(date) = self.view {
            let every: Vec<Record> = all().flatten().cloned().collect();
            let mut public = Versions::new();
            for record in versions_public_by(&every, date) {
                public.entry(record.key.clone()).or_default().push(record);
            }
            Some(public)
        } else {
            None
        };
        let newest = |all: &Vec<Record>| all.last().cloned();
        let shown: Vec<Record> = match &public {
            Some(public) => public.values().filter_map(newest).collect(),
            None => all().filter_map(newest).collect(),
        };
        let mut decided = decided(&shown, |key| match &public {
            Some(public) => public.get(key),
            None => decisions.get(key).or_else(|| versions.get(key)),
        });
        let known = [&shown[..], &sources_outside(&shown, copied.as_ref())].concat();
        let mut reasons: BTreeMap<Key, Vec<Reason>> = review(&known, self.horizon(within_days)?)
            .into_iter()
            .map(|finding| (finding.key, finding.reasons.into_iter().map(Reason::from).collect()))
            .collect();
        let seen = |record: Record| {
            let mut reasons = reasons.remove(&record.key).unwrap_or_default();
            let decision = decided.remove(&record.key);
            if decision.is_some() {
                reasons.retain(|reason| *reason != Reason::Proposed);
            }
            let retired = matches!(record.fact.status, Status::Wrong | Status::Superseded);
            if let Some(Decision { act: Act::Refuse, by, why }) = decision.as_ref().filter(|_| !retired) {
                reasons.push(Reason::Refused { by: by.clone(), why: why.clone() });
            }
            let sources = record.fact.rests_on.iter();
            let not_here = sources.filter(|source| outside(copied.as_ref(), &source.key)).cloned().collect();
            (record.key.clone(), Seen { record, reasons, not_here, decision })
        };
        let facts = shown.into_iter().map(seen).collect();
        Ok(Loaded { facts, versions, unreadable, copied })
    }

    fn horizon(&self, days: u32) -> Result<factkeep_contract::Timestamp, Error> {
        let millis = self.now().as_millis().saturating_add(i64::from(days) * 86_400_000);
        factkeep_contract::Timestamp::from_millis(millis)
            .map_err(|_| Error::Invalid(format!("{days} days from now is too far: ask for fewer")))
    }
}

/// The sources that a copy cannot have, at the newest version that a fact here rests on. That one was there, so only
/// who rests on an older one is known to be behind.
fn sources_outside(shown: &[Record], copied: Option<&Key>) -> Vec<Record> {
    let mut newest: BTreeMap<&Key, Record> = BTreeMap::new();
    for record in shown {
        for source in record.fact.rests_on.iter().filter(|source| outside(copied, &source.key)) {
            if newest.get(&source.key).is_none_or(|known| known.version < source.version) {
                let fact = Fact::new(Value::Null, Kind::Asserted, Status::Supported);
                let stand_in = Record {
                    id: None,
                    key: source.key.clone(),
                    version: source.version,
                    addresses: Vec::new(),
                    before: Vec::new(),
                    fact,
                    ..record.clone()
                };
                newest.insert(&source.key, stand_in);
            }
        }
    }
    newest.into_values().collect()
}

fn act(record: &Record) -> Option<Act> {
    Review::read(&record.fact).and_then(Result::ok).map(|review| review.act)
}

/// The keys of decisions whose newest record says nothing about the newest version of their fact, though an earlier one
/// may. A decision is never older than its version, so most facts that changed after a decision need no second look.
fn hidden_decisions(about: &Versions, decisions: &Versions) -> Vec<Key> {
    let hidden = |(key, versions): (&Key, &Vec<Record>)| {
        let decision_key = Review::decision_key(key);
        let record = versions.last()?;
        let newest = decisions.get(&decision_key).or_else(|| about.get(&decision_key))?.last()?;
        let decides = matches!(act(newest), Some(Act::Approve | Act::Refuse))
            && Review::version_of(newest, key) == Some(record.version);
        (!decides && newest.version > Version(1) && newest.commit >= record.commit).then_some(decision_key)
    };
    about.iter().filter(|(key, _)| !is_kept(key)).filter_map(hidden).collect()
}

/// What was decided about the shown version of each fact, by its key, given the versions of a decision that the view
/// may show.
fn decided<'a>(
    shown: &[Record],
    decisions: impl Fn(&Key) -> Option<&'a Vec<Record>>,
) -> BTreeMap<Key, Decision> {
    let mut said: BTreeMap<&Dependency, Vec<&Record>> = BTreeMap::new();
    for review in shown.iter().filter(|record| Review::is_review_key(&record.key)) {
        if let (Some(Act::Comment), Some(about)) = (act(review), review.fact.rests_on.first()) {
            said.entry(about).or_default().push(review);
        }
    }
    let decided = |record: &Record| {
        // This shows what the writer said, whoever it was, so every decision is taken. Nothing is allowed by it.
        let stand = standing(record, &[], decisions(&Review::decision_key(&record.key))?, |_| true);
        let act = match stand.standing {
            Standing::Approved => Act::Approve,
            Standing::Refused => Act::Refuse,
            Standing::Waiting(_) => return None,
        };
        let about = Dependency { key: record.key.clone(), version: record.version };
        Some((act, stand.decision?, about))
    };
    let decision = |(act, review, about): (Act, &Record, Dependency)| {
        // The words of an approval are written together with it. A refusal rests on every open comment of that person:
        // who refuses again adds only words, because the decision stays the same.
        let with = |comment: &&&Record| match act {
            Act::Refuse => {
                comment.fact.status == Status::Proposed
                    && (&comment.by.person, &comment.by.agent) == (&review.by.person, &review.by.agent)
            }
            _ => comment.commit == review.commit,
        };
        let words = said.get(&about).into_iter().flatten().filter(with).max_by_key(|comment| comment.commit);
        let why = words.map(|comment| comment.fact.text.clone());
        let by = review.by.agent.clone().or_else(|| review.by.person.clone());
        (about.key, Decision { act, by, why })
    };
    shown.iter().filter_map(decided).map(decision).collect()
}

pub(crate) fn flat(versions: &Versions) -> Vec<Record> {
    versions.values().flatten().cloned().collect()
}
