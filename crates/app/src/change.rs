use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    At, Dependency, Drafted, Expected, Fact, Key, Period, Record, Status, Store, StoreError, Version, Write,
    belongs_to_tasks, check_move,
};

use crate::load::Wanted;
use crate::locks::unlocked;
use crate::scopes::{held_here, in_scope};
use crate::{AnyStore, Built, Change, Error, Facts, Fields, Moved, Source, View, Written, WrittenFact};

/// How often a write is tried again because a lock changed at the same moment.
const TRIES: usize = 10;

/// With `dry_run`, every change here makes the same checks and writes nothing.
impl<S: Store> Facts<S> {
    /// Adds a fact under a key that has none.
    pub async fn add(&self, key: Key, fields: Fields, dry_run: bool) -> Result<Written, Error> {
        self.apply(&[Change { key, saw: None, set: fields }], dry_run).await
    }

    /// Changes the given fields of the version its author saw.
    pub async fn set(&self, key: Key, saw: Version, fields: Fields, dry_run: bool) -> Result<Written, Error> {
        self.apply(&[Change { key, saw: Some(saw), set: fields }], dry_run).await
    }

    /// Makes a fact rest on a source too. If it already does, the version is brought up to date.
    pub async fn link(&self, key: &Key, source: Source, dry_run: bool) -> Result<Written, Error> {
        self.writable()?;
        let current = self.current(std::slice::from_ref(key)).await?;
        let record = current.get(key).ok_or_else(|| Error::NotFound(key.clone()))?;
        let mut sources: Vec<Source> = record
            .fact
            .rests_on
            .iter()
            .map(|link| Source { key: link.key.clone(), version: Some(link.version) })
            .collect();
        match sources.iter_mut().find(|link| link.key == source.key) {
            Some(link) => *link = source,
            None => sources.push(source),
        }
        let set = Fields { rests_on: Some(sources), ..Fields::default() };
        self.apply(&[Change { key: key.clone(), saw: Some(record.version), set }], dry_run).await
    }

    /// Writes a batch as one commit. Facts in it may rest on each other.
    pub async fn apply(&self, changes: &[Change], dry_run: bool) -> Result<Written, Error> {
        self.writable()?;
        let plan = self.plan(changes, false).await?;
        self.finish(plan, dry_run).await
    }

    /// Plans a batch without writing it, for a commit that holds more than facts. With `as_proposals`, every fact
    /// that would change is proposed, whatever the batch says.
    ///
    /// Only here may a batch hold a draft of a task. Whoever writes the commit must see that it is its own task's.
    pub async fn prepare(&self, changes: &[Change], as_proposals: bool) -> Result<Prepared, Error> {
        self.writable()?;
        let Plan { writes, expected, facts } = self.plan(changes, as_proposals).await?;
        allowed(&writes, |key| belongs_to_tasks(key) && Drafted::task(key).is_none())?;
        Ok(Prepared { writes, expected, facts })
    }

    /// Moves a fact to a new key, and every link that pointed at its current version.
    ///
    /// A fact that gets a new link gets a new version, so the links to that fact move on too, up the whole chain.
    pub async fn rename(&self, from: &Key, to: &Key, dry_run: bool) -> Result<Moved, Error> {
        self.writable()?;
        check_move(from, to)?;
        let facts = self.load(Wanted::Scope(None), false, 0).await?.whole()?.facts;
        let old = &facts.get(from).ok_or_else(|| Error::NotFound(from.clone()))?.record;
        if let Some(taken) = facts.get(to) {
            return Err(Error::Exists(Box::new(taken.record.clone())));
        }

        // The new version of every fact that a current link leads to, however far up.
        let mut users: BTreeMap<&Key, Vec<&Record>> = BTreeMap::new();
        for record in facts.values().map(|seen| &seen.record) {
            for link in &record.fact.rests_on {
                if facts.get(&link.key).is_some_and(|source| source.record.version == link.version) {
                    users.entry(&link.key).or_default().push(record);
                }
            }
        }
        let mut next = BTreeMap::from([(from.clone(), (to.clone(), Version(1)))]);
        let mut repointed = Vec::new();
        let mut open = vec![from];
        while let Some(source) = open.pop() {
            for user in users.get(source).into_iter().flatten() {
                if !next.contains_key(&user.key) {
                    next.insert(user.key.clone(), (user.key.clone(), Version(user.version.0 + 1)));
                    repointed.push(*user);
                    open.push(&user.key);
                }
            }
        }
        let relinked = |fact: &Fact| {
            let mut fact = fact.clone();
            for link in &mut fact.rests_on {
                let current = facts.get(&link.key).map(|source| source.record.version);
                if let Some((key, version)) = next.get(&link.key).filter(|_| current == Some(link.version)) {
                    *link = Dependency { key: key.clone(), version: *version };
                }
            }
            fact
        };

        let mut retired = old.fact.clone();
        retired.status = Status::Superseded;
        retired.text = format!("Moved to `{to}`.");
        let mut plan = Plan::default();
        plan.push(to.clone(), None, relinked(&old.fact));
        plan.push(from.clone(), Some(old), retired);
        for user in &repointed {
            plan.push(user.key.clone(), Some(user), relinked(&user.fact));
        }
        let still_stale = facts
            .values()
            .map(|seen| &seen.record)
            .filter(|record| record.key != *from)
            .filter(|record| {
                record.fact.rests_on.iter().any(|link| link.key == *from && link.version != old.version)
            })
            .map(|record| record.key.clone())
            .collect();
        Ok(Moved { written: self.finish(plan, dry_run).await?, still_stale })
    }

    fn writable(&self) -> Result<(), Error> {
        if self.view == View::Latest { Ok(()) } else { Err(Error::PastView) }
    }

    /// Reads the latest records in one call, so they fit together.
    async fn current(&self, keys: &[Key]) -> Result<BTreeMap<Key, Record>, StoreError> {
        let found = self.store.get_many(keys, At::Latest).await?;
        Ok(found.into_iter().flatten().map(|record| (record.key.clone(), record)).collect())
    }

    async fn plan(&self, changes: &[Change], as_proposals: bool) -> Result<Plan, Error> {
        if changes.is_empty() {
            return Err(Error::Invalid("the batch is empty: give at least one change".into()));
        }
        let mut waiting: BTreeMap<&Key, &Change> = BTreeMap::new();
        for change in changes {
            if waiting.insert(&change.key, change).is_some() {
                return Err(StoreError::DuplicateWrite(change.key.clone()).into());
            }
        }
        let sources = changes.iter().flat_map(|change| change.set.rests_on.iter().flatten());
        let keys: BTreeSet<Key> = changes
            .iter()
            .map(|change| &change.key)
            .chain(sources.map(|source| &source.key))
            .cloned()
            .collect();
        let current = self.current(&keys.into_iter().collect::<Vec<_>>()).await?;
        for change in changes {
            let now = current.get(&change.key);
            match (change.saw, now) {
                (None, Some(record)) => return Err(Error::Exists(Box::new(record.clone()))),
                (Some(_), None) => return Err(Error::NotFound(change.key.clone())),
                (Some(saw), Some(record)) if saw != record.version => {
                    let current = Some(Box::new(record.clone()));
                    return Err(Error::Conflict { key: change.key.clone(), saw: Some(saw), current });
                }
                _ => {}
            }
        }

        // A fact can be finished once the new version of each source in the same batch is known.
        let mut plan = Plan::default();
        while !waiting.is_empty() {
            let ready = |change: &&Change| {
                let sources = change.set.rests_on.iter().flatten();
                sources.into_iter().all(|source| {
                    source.key == change.key || source.version.is_some() || !waiting.contains_key(&source.key)
                })
            };
            let Some(change) = waiting.values().copied().find(ready) else {
                let circle: Vec<_> = waiting.keys().map(|key| format!("`{key}`")).collect();
                return Err(Error::Invalid(format!(
                    "{} rest on each other, so no version is known first: give the versions, such as \
                     `\"version\": 1` for a new fact",
                    circle.join(", ")
                )));
            };
            waiting.remove(&change.key);
            let links = match &change.set.rests_on {
                Some(sources) => Some(plan.links(&change.key, sources, &current, &waiting)?),
                None => None,
            };
            let now = current.get(&change.key);
            let mut fact = merged(change, now.map(|record| &record.fact), links)?;
            if as_proposals && now.is_none_or(|now| now.fact != fact) {
                fact.status = Status::Proposed;
            }
            plan.push(change.key.clone(), now, fact);
        }
        plan.check_versions()?;
        let place: BTreeMap<&Key, usize> = changes.iter().map(|change| &change.key).zip(0..).collect();
        plan.facts.sort_by_key(|fact| place.get(&fact.key));
        plan.writes.sort_by_key(|write| place.get(&write.key));
        Ok(plan)
    }

    async fn finish(&self, plan: Plan, dry_run: bool) -> Result<Written, Error> {
        let Plan { writes, expected, mut facts } = plan;
        // The store checks this too, but a dry run never reaches the store.
        allowed(&writes, belongs_to_tasks)?;
        self.by.check()?;
        let keys: Vec<Key> = writes.iter().map(|write| write.key.clone()).collect();
        let mut tries = 0;
        let done = loop {
            let mut all = expected.clone();
            if let Some(instance) = &self.instance {
                let held = held_here(&*self.store, &self.by, instance, (self.clock)()).await?;
                all.extend(in_scope(&keys, &held)?);
            }
            all.extend(unlocked(&*self.store, &keys, &BTreeSet::new(), (self.clock)()).await?);
            if dry_run {
                return Ok(Written { commit: None, recorded_at: None, facts, warnings: Vec::new() });
            }
            match self.store.commit(writes.clone(), all, self.by.clone()).await {
                // Someone locked or freed one of them at the same moment.
                Err(StoreError::Conflict { key, .. }) if belongs_to_tasks(&key) => {
                    tries += 1;
                    if tries == TRIES {
                        return Err(Error::Busy);
                    }
                }
                Err(StoreError::Conflict { key, expected, .. }) => {
                    let current = self.current(std::slice::from_ref(&key)).await?.remove(&key).map(Box::new);
                    return Err(Error::Conflict { key, saw: expected, current });
                }
                done => break done?,
            }
        };
        for (fact, version) in facts.iter_mut().zip(done.versions) {
            fact.version = version;
        }
        let warnings = self.after_write().await;
        Ok(Written { commit: Some(done.commit), recorded_at: Some(done.recorded_at), facts, warnings })
    }
}

/// Refuses what a store would refuse, and what only a team may change.
fn allowed(writes: &[Write], of_a_team: impl Fn(&Key) -> bool) -> Result<(), Error> {
    // The names stand here one by one, so that a new field does not compile before someone has decided about it.
    for Write { key, fact: _, from, anew, made } in writes {
        if of_a_team(key) {
            return Err(Error::Invalid(format!(
                "`{key}` belongs to the tasks of a team, and changes only when someone claims, pushes or answers"
            )));
        }
        if from.is_some() || *anew || made.is_some() {
            return Err(Error::Invalid(format!(
                "the write of `{key}` moves a fact, takes an address that was left, or brings a recipe, and no \
                 command does that yet"
            )));
        }
    }
    Ok(writes.iter().try_for_each(Write::check)?)
}

/// A batch that is ready to be written.
#[derive(Clone, Debug, PartialEq)]
pub struct Prepared {
    /// What to write, in the order given.
    pub writes: Vec<Write>,
    /// What must not have moved.
    pub expected: Vec<Expected>,
    /// The version that each fact will have.
    pub facts: Vec<WrittenFact>,
}

/// Everything a commit needs, and what it will do.
#[derive(Default)]
struct Plan {
    writes: Vec<Write>,
    expected: Vec<Expected>,
    facts: Vec<WrittenFact>,
}

impl Plan {
    fn push(&mut self, key: Key, now: Option<&Record>, fact: Fact) {
        let changed = now.is_none_or(|now| now.fact != fact);
        let version = Version(now.map_or(0, |now| now.version.0) + u64::from(changed));
        self.expect(key.clone(), now.map(|now| now.version));
        self.facts.push(WrittenFact { key: key.clone(), version, changed });
        self.writes.push(Write::new(key, fact));
    }

    fn expect(&mut self, key: Key, version: Option<Version>) {
        if !self.expected.iter().any(|expected| expected.key == key) {
            self.expected.push(Expected { key, version });
        }
    }

    /// A source that was still waiting may turn out to repeat itself and get no new version.
    fn check_versions(&self) -> Result<(), Error> {
        let planned: BTreeMap<&Key, Version> =
            self.facts.iter().map(|fact| (&fact.key, fact.version)).collect();
        let links = self.writes.iter().zip(&self.facts).filter(|(_, fact)| fact.changed);
        for link in links.flat_map(|(write, _)| &write.fact.rests_on) {
            if let Some(newest) = planned.get(&link.key).filter(|newest| link.version > **newest) {
                return Err(no_version(&link.key, link.version, *newest));
            }
        }
        Ok(())
    }

    /// Finds the version of each source, and makes the commit fail if a current one moves first.
    fn links(
        &mut self,
        owner: &Key,
        sources: &[Source],
        current: &BTreeMap<Key, Record>,
        waiting: &BTreeMap<&Key, &Change>,
    ) -> Result<Vec<Dependency>, Error> {
        let mut links: Vec<Dependency> = Vec::new();
        for Source { key, version } in sources {
            if key == owner {
                return Err(Error::Invalid(format!("`{key}` cannot rest on itself: name another source")));
            }
            if links.iter().any(|link| link.key == *key) {
                return Err(Error::Invalid(format!("`{key}` is named twice as a source: keep one version")));
            }
            let stored = current.get(key).map(|record| record.version);
            let planned = self.facts.iter().find(|fact| fact.key == *key).map(|fact| fact.version);
            // A change that is still waiting adds at most one version.
            let coming = waiting.contains_key(key).then(|| Version(stored.map_or(0, |now| now.0) + 1));
            let newest = planned.or(coming).or(stored).ok_or_else(|| Error::NotFound(key.clone()))?;
            let used = version.unwrap_or(newest);
            if used.0 == 0 || used > newest {
                return Err(no_version(key, used, newest));
            }
            if planned.or(coming).is_none() && stored == Some(used) {
                self.expect(key.clone(), stored);
            }
            links.push(Dependency { key: key.clone(), version: used });
        }
        Ok(links)
    }
}

fn no_version(key: &Key, version: Version, newest: Version) -> Error {
    Error::Invalid(format!("`{key}` has no version {}: its newest is {}", version.0, newest.0))
}

fn merged(change: &Change, now: Option<&Fact>, links: Option<Vec<Dependency>>) -> Result<Fact, Error> {
    let set = &change.set;
    let mut fact = match now {
        Some(fact) => fact.clone(),
        None => {
            let missing = |name| Error::Invalid(format!("the new fact `{}` needs a {name}", change.key));
            let value = set.value.clone().ok_or_else(|| missing("value"))?;
            let kind = set.kind.ok_or_else(|| missing("kind: observed, extracted, derived or asserted"))?;
            Fact::new(value, kind, Status::Proposed)
        }
    };
    if let Some(value) = &set.value {
        // A quote proves the value it was written with, and would go on to vouch for this one.
        let quoted = fact.evidence.iter().any(|evidence| evidence.quote.is_some());
        if quoted && set.evidence.is_none() && fact.value != *value {
            return Err(Error::Invalid(format!(
                "the quote kept with `{}` is for its old value: give the source and quote for the new one, \
                 or clear the source",
                change.key
            )));
        }
        if fact.value != *value {
            // Nobody has said when this one became public, and the date of the old one would show it too early.
            fact.public_at = None;
        }
        fact.value = value.clone();
    }
    if let Some(text) = &set.text {
        fact.text.clone_from(text);
    }
    fact.kind = set.kind.unwrap_or(fact.kind);
    fact.status = set.status.unwrap_or(fact.status);
    fact.rests_on = links.unwrap_or(fact.rests_on);
    if let Some(evidence) = &set.evidence {
        fact.evidence.clone_from(evidence);
    }
    fact.valid = match set.valid {
        None => fact.valid,
        Some(None) => None,
        Some(Some(ends)) => {
            let before = fact.valid.unwrap_or(Period { from: None, until: None });
            Some(Period { from: ends.from.or(before.from), until: ends.until.or(before.until) })
        }
    };
    if fact.valid.is_some_and(|valid| valid.from.zip(valid.until).is_some_and(|(from, until)| from > until)) {
        return Err(Error::Invalid(format!(
            "`{}` would be valid until before it starts: swap the dates",
            change.key
        )));
    }
    fact.public_at = set.public_at.unwrap_or(fact.public_at);
    fact.due = set.due.unwrap_or(fact.due);
    Ok(fact)
}

impl Facts<AnyStore> {
    /// Rewrites the generated lists inside the notes of a vault, and the files of every surface.
    pub async fn build(&self, dry_run: bool) -> Result<Built, Error> {
        self.writable()?;
        let lists = match &*self.store {
            AnyStore::Vault(vault) => vault.build_lists(dry_run)?,
            _ if self.has_surfaces()? => Vec::new(),
            _ => return Err(Error::NotAVault),
        };
        let made = self.make_files(dry_run).await?;
        Ok(Built { files: [lists, made.files].concat(), problems: made.problems })
    }
}
