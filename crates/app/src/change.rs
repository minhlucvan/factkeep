use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Artifact, At, Body, Dependency, Drafted, Expected, Fact, FactId, Key, Kind, Meant, Period, Recipe,
    Record, Ruling, Status, Store, StoreError, Version, Write, belongs_to_tasks,
};

use factkeep_core::{canvas_sources, no_key_in_a_recipe};

use crate::kinds::fits_their_kinds;
use crate::locks::unlocked;
use crate::scopes::{held_here, in_scope};
use crate::{AnyStore, Built, Change, Error, Facts, Fields, Source, View, Written, WrittenFact};

/// How often a write is tried again because a lock changed at the same moment.
const TRIES: usize = 10;

/// With `dry_run`, every change here makes the same checks and writes nothing.
impl<S: Store> Facts<S> {
    /// Adds a fact under a key that has none.
    pub async fn add(&self, key: Key, fields: Fields, dry_run: bool) -> Result<Written, Error> {
        self.apply(&[Change { key, saw: None, anew: false, set: fields, made: None }], dry_run).await
    }

    /// Changes the given fields of the version its author saw.
    pub async fn set(&self, key: Key, saw: Version, fields: Fields, dry_run: bool) -> Result<Written, Error> {
        self.apply(&[Change { key, saw: Some(saw), anew: false, set: fields, made: None }], dry_run).await
    }

    /// Makes a fact rest on a source too. If it already does, the version is brought up to date.
    pub async fn link(&self, key: &Key, source: Source, dry_run: bool) -> Result<Written, Error> {
        self.writable()?;
        let mut names = Names::default();
        names.learn(&*self.store, &[key.clone(), source.key.clone()], &[]).await?;
        let record = names.at(key).ok_or_else(|| Error::NotFound(key.clone()))?.clone();
        names.learn(&*self.store, &[], &record.fact.rests_on).await?;
        let stands = names.address(&source.key, source.version);
        let mut sources: Vec<Source> = Vec::new();
        let mut is_new = true;
        for link in &record.fact.rests_on {
            let is_same = names.address(&link.key, Some(link.version)) == stands;
            is_new &= !is_same;
            sources.push(if is_same {
                source.clone()
            } else {
                Source { key: link.key.clone(), version: Some(link.version) }
            });
        }
        if is_new {
            sources.push(source);
        }
        let set = Fields { rests_on: Some(sources), ..Fields::default() };
        let change = Change { key: key.clone(), saw: Some(record.version), anew: false, set, made: None };
        self.apply(&[change], dry_run).await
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
        let Plan { writes, expected, facts, .. } = self.plan(changes, as_proposals).await?;
        allowed(&writes, |key| belongs_to_tasks(key) && Drafted::task(key).is_none())?;
        Ok(Prepared { writes, expected, facts })
    }

    pub(crate) fn writable(&self) -> Result<(), Error> {
        if self.view == View::Latest { Ok(()) } else { Err(Error::PastView) }
    }

    async fn plan(&self, changes: &[Change], as_proposals: bool) -> Result<Plan, Error> {
        if changes.is_empty() {
            return Err(Error::Invalid("the batch is empty: give at least one change".into()));
        }
        // A canvas rests on the facts its cards pin. Its versions say which ones they name, so a card that leaves the
        // canvas leaves its source too; a card without a version pins nothing.
        let mut all = changes.to_vec();
        for change in &mut all {
            let Some(value) = &change.set.value else { continue };
            let fact = Fact::new(value.clone(), Kind::Derived, Status::Proposed);
            let Some(Ok(Artifact { body: Body::Canvas(canvas), .. })) = Artifact::read(&fact) else {
                continue;
            };
            let mut sources: Vec<Source> = change.set.rests_on.take().unwrap_or_default();
            for card in canvas_sources(&canvas) {
                if !sources.iter().any(|one| one.key == card.key) {
                    sources.push(Source { key: card.key, version: Some(card.version) });
                }
            }
            change.set.rests_on = Some(sources);
        }
        let changes: &[Change] = &all;
        let mut waiting: BTreeMap<&Key, &Change> = BTreeMap::new();
        for change in changes {
            if waiting.insert(&change.key, change).is_some() {
                return Err(StoreError::DuplicateWrite(change.key.clone()).into());
            }
        }
        let mut names = Names::default();
        let batch: BTreeSet<&Key> = waiting.keys().copied().collect();
        let sources = || changes.iter().flat_map(|change| change.set.rests_on.iter().flatten());
        let keys: Vec<Key> =
            batch.iter().copied().chain(sources().map(|source| &source.key)).cloned().collect();
        let links: Vec<Dependency> = sources().filter_map(link_of).collect();
        names.learn(&*self.store, &keys, &links).await?;
        let mut left = BTreeMap::new();
        for change in changes {
            let mut now = names.at(&change.key);
            if let Some(record) = now.filter(|record| record.key != change.key) {
                if !change.anew || change.saw.is_some() || FactId::at(&change.key).is_some() {
                    let (from, to) = (change.key.clone(), record.key.clone());
                    return Err(StoreError::Moved { from, to }.into());
                }
                // Its versions go on above the last one that stood there.
                let last = record.addresses.iter().rfind(|left| left.key == change.key);
                left.insert(change.key.clone(), last.map_or(Version(0), |left| left.version));
                now = None;
            }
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

        // A link is written with the address of now, whatever name was given.
        let mut resolved = Vec::with_capacity(changes.len());
        for change in changes {
            let mut change = change.clone();
            for source in change.set.rests_on.iter_mut().flatten() {
                *source = names.resolve(source, batch.contains(&source.key))?;
            }
            resolved.push(change);
        }
        let mut waiting: BTreeMap<&Key, &Change> =
            resolved.iter().map(|change| (&change.key, change)).collect();
        // The same link may stand in the fact with an address of before. Spelling it anew would say nothing new.
        let kept = resolved.iter().filter(|change| change.set.rests_on.is_some());
        let kept = kept.filter_map(|change| names.at(&change.key));
        let kept: Vec<Dependency> = kept.flat_map(|record| record.fact.rests_on.clone()).collect();
        names.learn(&*self.store, &[], &kept).await?;
        let current: BTreeMap<Key, Record> = names.records();

        // A fact can be finished once the new version of each source in the same batch is known.
        let mut plan = Plan { left, ..Plan::default() };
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
            // A canvas that this reader cannot read is not saved over: a newer format or a damaged one may hold what
            // this reader does not know, and a new version over it would silently replace it.
            if let Some(record) = now
                && change.set.value.is_some()
                && record.fact.value["_artifact"]["body"].get("canvas").is_some()
                && let Some(Err(problem)) = Artifact::read(&record.fact)
            {
                return Err(Error::Invalid(format!(
                    "`{}` is a canvas that this reader cannot read: {problem}. It was not changed, and nothing was saved over it",
                    change.key
                )));
            }
            let links = links.map(|links| match now {
                Some(now) => names.as_spelled(links, &now.fact.rests_on),
                None => links,
            });
            let mut fact = merged(change, now.map(|record| &record.fact), links)?;
            if as_proposals && now.is_none_or(|now| now.fact != fact) {
                fact.status = Status::Proposed;
            }
            plan.push(change.key.clone(), now, fact, change.made.clone());
        }
        plan.check_versions()?;
        let place: BTreeMap<&Key, usize> = changes.iter().map(|change| &change.key).zip(0..).collect();
        plan.facts.sort_by_key(|fact| place.get(&fact.key));
        plan.writes.sort_by_key(|write| place.get(&write.key));
        Ok(plan)
    }

    pub(crate) async fn finish(&self, plan: Plan, dry_run: bool) -> Result<Written, Error> {
        let Plan { writes, expected, mut facts, watched, .. } = plan;
        // The store checks this too, but a dry run never reaches the store.
        allowed(&writes, belongs_to_tasks)?;
        self.by.check()?;
        fits_their_kinds(&*self.store, &writes, Key::clone).await?;
        let mut keys = watched;
        keys.extend(writes.iter().filter(|write| write.from.is_none()).map(|write| write.key.clone()));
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
                    let now =
                        self.store.get_many(std::slice::from_ref(&key), At::Latest).await?.pop().flatten();
                    return Err(match now {
                        Some(now) if now.key != key => StoreError::Moved { from: key, to: now.key }.into(),
                        now => Error::Conflict { key, saw: expected, current: now.map(Box::new) },
                    });
                }
                done => break done?,
            }
        };
        for (fact, version) in facts.iter_mut().zip(done.versions) {
            fact.changed |= fact.version != version;
            fact.version = version;
        }
        let warnings = self.after_write().await;
        Ok(Written { commit: Some(done.commit), recorded_at: Some(done.recorded_at), facts, warnings })
    }
}

/// Refuses what a store would refuse, and what only a team may change.
fn allowed(writes: &[Write], of_a_team: impl Fn(&Key) -> bool) -> Result<(), Error> {
    // The names stand here one by one, so that a new field does not compile before someone has decided about it.
    for Write { key, fact: _, from, anew: _, made: _ } in writes {
        if let Some(key) = from.iter().chain([key]).find(|key| of_a_team(key)) {
            return Err(Error::Invalid(format!(
                "`{key}` belongs to the tasks of a team, and changes only when someone claims, pushes or answers"
            )));
        }
        if from.is_none() && Ruling::about(key).is_some() {
            return Err(Error::Invalid(format!(
                "`{key}` says what a mandate said, and only the ledger writes that: write the fact itself, and a \
                 mandate that covers it answers, or a person approves it"
            )));
        }
    }
    // First of all, so that no other message can repeat what stands there.
    writes.iter().try_for_each(no_key_in_a_recipe)?;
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
pub(crate) struct Plan {
    pub writes: Vec<Write>,
    pub expected: Vec<Expected>,
    /// What the answer names, in the order of the first writes.
    pub facts: Vec<WrittenFact>,
    /// The addresses at both ends of a move. A lock or the scope of a task counts at each.
    pub watched: Vec<Key>,
    /// The addresses that a new fact takes from one that left, with the last version there.
    left: BTreeMap<Key, Version>,
}

impl Plan {
    fn push(&mut self, key: Key, now: Option<&Record>, fact: Fact, made: Option<Recipe>) {
        let changed = now.is_none_or(|now| now.fact != fact);
        let version = Version(self.last(&key, now.map(|now| now.version)).0 + u64::from(changed));
        self.expect(key.clone(), now.map(|now| now.version));
        self.facts.push(WrittenFact { key: key.clone(), version, changed });
        let is_anew = self.left.contains_key(&key);
        let write = Write { made, ..Write::new(key, fact) };
        self.writes.push(if is_anew { write.anew() } else { write });
    }

    /// The version that the next one at this key comes after.
    fn last(&self, key: &Key, stored: Option<Version>) -> Version {
        stored.or_else(|| self.left.get(key).copied()).unwrap_or(Version(0))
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
            let coming = waiting.contains_key(key).then(|| Version(self.last(key, stored).0 + 1));
            let newest = planned.or(coming).or(stored).ok_or_else(|| Error::NotFound(key.clone()))?;
            let used = version.unwrap_or(newest);
            if used.0 == 0 || used > newest {
                return Err(no_version(key, used, newest));
            }
            if planned.or(coming).is_none() && stored == Some(used) {
                self.expect(key.clone(), stored);
            }
            links.push(Dependency::new(key.clone(), used));
        }
        Ok(links)
    }
}

/// What names lead to now, as far as it was asked: an address, one that a fact left, or an id.
#[derive(Default)]
struct Names(BTreeMap<Key, Option<Record>>);

impl Names {
    /// Asks for these names, for the names in the links, and for the facts that the links mean if another one stands there now.
    async fn learn<S: Store>(
        &mut self,
        store: &S,
        names: &[Key],
        links: &[Dependency],
    ) -> Result<(), StoreError> {
        let first = names.iter().chain(links.iter().map(|link| &link.key)).cloned().collect();
        self.ask(store, first).await?;
        let others = links.iter().filter_map(|link| match self.at(&link.key)?.meant_by(link) {
            Meant::Other(id) => Some(id.address()),
            _ => None,
        });
        let others = others.collect();
        self.ask(store, others).await
    }

    async fn ask<S: Store>(&mut self, store: &S, mut names: BTreeSet<Key>) -> Result<(), StoreError> {
        names.retain(|name| !self.0.contains_key(name));
        if names.is_empty() {
            return Ok(());
        }
        let names: Vec<Key> = names.into_iter().collect();
        let found = store.get_many(&names, At::Latest).await?;
        self.0.extend(names.into_iter().zip(found));
        Ok(())
    }

    /// The fact that a name leads to.
    fn at(&self, name: &Key) -> Option<&Record> {
        self.0.get(name)?.as_ref()
    }

    /// Where the fact stands that had this version under this name.
    fn meant(&self, name: &Key, version: Version) -> Option<&Key> {
        let record = self.at(name)?;
        match record.meant_by(&Dependency::new(name.clone(), version)) {
            Meant::This => Some(&record.key),
            Meant::Other(id) => Some(&self.at(&id.address())?.key),
            Meant::Missing => None,
        }
    }

    /// Where a source stands now, or its name if that leads to nothing.
    fn address(&self, name: &Key, version: Option<Version>) -> Key {
        let now = match version {
            Some(version) => self.meant(name, version),
            None => self.at(name).map(|record| &record.key),
        };
        now.unwrap_or(name).clone()
    }

    /// The same source at its address of now. With `in_batch`, the batch writes a fact at this name.
    fn resolve(&self, source: &Source, in_batch: bool) -> Result<Source, Error> {
        let Source { key: name, version } = source;
        let stands = self.at(name).is_none_or(|record| record.key == *name) || in_batch;
        let key = match version {
            None if stands => name.clone(),
            None => self.address(name, None),
            Some(version) => match self.meant(name, *version) {
                Some(now) => now.clone(),
                None if stands => name.clone(),
                None => {
                    let left =
                        self.at(name).and_then(|now| now.addresses.iter().rfind(|left| left.key == *name));
                    return Err(no_version(name, *version, left.map_or(Version(0), |left| left.version)));
                }
            },
        };
        Ok(Source { key, version: *version })
    }

    /// Every fact that was found, by its address of now.
    fn records(&self) -> BTreeMap<Key, Record> {
        self.0.values().flatten().map(|record| (record.key.clone(), record.clone())).collect()
    }

    /// These links, each in the words of `before` if it means the same version of the same fact.
    fn as_spelled(&self, links: Vec<Dependency>, before: &[Dependency]) -> Vec<Dependency> {
        let is_same = |old: &Dependency, link: &Dependency| {
            old.version == link.version && self.meant(&old.key, old.version) == Some(&link.key)
        };
        let old = |link: Dependency| before.iter().find(|old| is_same(old, &link)).cloned().unwrap_or(link);
        links.into_iter().map(old).collect()
    }
}

/// The link that a source with a version is.
fn link_of(source: &Source) -> Option<Dependency> {
    Some(Dependency::new(source.key.clone(), source.version?))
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
