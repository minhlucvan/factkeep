//! Moves facts to other addresses, with all that belongs to them.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Act, Artifact, At, Expected, Folder, FromFile, Key, Mandate, Record, Review, Store, StoreError,
    Unreadable, Version, Write, check_move, place_of_views,
};
use factkeep_core::{Sources, has_power, rule_that_counts, takes_its_file_along};

use crate::change::Plan;
use crate::load::{Loaded, Wanted};
use crate::{Error, Facts, Moved, Seen, Went, WrittenFact};

impl<S: Store> Facts<S> {
    /// Moves a fact to a new address with its comments, its decisions and its views, in one commit. With `whole`, all that is
    /// below the address moves too.
    ///
    /// No fact gets a new version by it, and no other fact is written: a link to a version stays right for ever.
    pub async fn rename(&self, from: &Key, to: &Key, whole: bool, dry_run: bool) -> Result<Moved, Error> {
        self.writable()?;
        check_move(from, to)?;
        let scope = Folder::SCOPE;
        if from.as_str().strip_prefix(scope).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')) {
            return Err(Error::Invalid(format!(
                "`{from}` is the rule of a folder, and the pages of the folder name it: leave it where it is"
            )));
        }
        if Mandate::is_place(from) || from.as_str() == Mandate::SCOPE {
            return Err(Error::Invalid(format!(
                "`{from}` belongs to the mandates, and all that one accepted names it: leave it where it is"
            )));
        }
        let loaded = self.load(Wanted::Scope(None), false, 0).await?;
        let pages = pages(&loaded, from, whole)?;
        if whole && from != to && to.is_within(from) {
            return Err(Error::Invalid(format!("`{from}` cannot move into itself: choose another address")));
        }
        let mut went = Vec::with_capacity(pages.len());
        for page in &pages {
            went.push(Went { from: page.record.key.clone(), to: moved(&page.record.key, from, to)? });
        }
        for one in &went {
            is_free(&loaded, one)?;
        }
        self.may_move(&pages, &went).await?;
        let files = self.files_along(&pages, &went).await?;

        let of: BTreeMap<&Key, &Key> = went.iter().map(|one| (&one.from, &one.to)).collect();
        let along = along(&loaded, &of)?;
        let mut plan = Plan::default();
        for (page, Went { from, to }) in pages.iter().zip(&went) {
            let version = page.record.version;
            plan.go(&page.record, to.clone());
            plan.facts.push(WrittenFact { key: to.clone(), version, changed: false });
            plan.watched.extend([from.clone(), to.clone()]);
        }
        for (record, to) in &along {
            plan.go(record, to.clone());
        }

        let approved = |page: &Seen| page.decision.as_ref().is_some_and(|said| said.act == Act::Approve);
        let still_stale = still_stale(&loaded, &pages);
        let written = self.finish(plan, dry_run).await?;
        let needs_yes = pages.iter().zip(&written.facts);
        let needs_yes = needs_yes.filter(|(page, now)| {
            let has_power = has_power(&now.key);
            approved(page) && (now.changed || has_power) || page.accepted.is_some() && has_power
        });
        let needs_yes = needs_yes.map(|(_, now)| now.key.clone()).collect();
        Ok(Moved { along: along.len(), needs_yes, still_stale, files, written, went })
    }

    /// The files outside that go along. Refuses a move that one of them could not follow.
    async fn files_along(&self, pages: &[&Seen], went: &[Went]) -> Result<Vec<String>, Error> {
        let mut rules: BTreeMap<Key, Option<Folder>> = BTreeMap::new();
        let mut files = Vec::new();
        for (page, Went { from, to }) in pages.iter().zip(went) {
            let page = Artifact::read(&page.record.fact).and_then(Result::ok);
            let Some(FromFile { folder, path, .. }) = page.and_then(|page| page.from_file) else { continue };
            if !rules.contains_key(&folder) {
                let both = [folder.clone(), Review::decision_key(&folder)];
                let said = self.store.history(&both, At::Latest).await?;
                let rule =
                    said.first().zip(said.get(1)).and_then(|(rule, said)| rule_that_counts(rule, said));
                rules.insert(folder.clone(), rule);
            }
            let Some(rule) = &rules[&folder] else { continue };
            let goes = takes_its_file_along(rule, &path, to);
            if goes.map_err(|why| Error::Invalid(format!("`{from}` does not move to `{to}`: {why}")))? {
                files.push(path);
            }
        }
        Ok(files)
    }

    /// An agent moves nothing that a person approved, and nothing out of or into a place that agents work by. Else it could
    /// take a rule away, or make one, and nobody would have said yes to it.
    async fn may_move(&self, pages: &[&Seen], went: &[Went]) -> Result<(), Error> {
        if self.by.agent.is_none() {
            return Ok(());
        }
        let refuse = |one: &Went, why: &str| {
            let Went { from, to } = one;
            Err(StoreError::NotAllowed(format!(
                "`{from}` {why}, so an agent does not move it. Nothing moved. Say in words what should go where, and \
                 ask a person to run `factkeep mv {from} {to}`"
            ))
            .into())
        };
        if let Some(one) = went.iter().find(|one| has_power(&one.from) || has_power(&one.to)) {
            let place = if has_power(&one.from) { &one.from } else { &one.to };
            return refuse(one, &format!("would leave or enter `{place}`, a place that agents work by"));
        }
        // Also an older version that a person approved: it is the one that others still get.
        let decisions: Vec<Key> = pages.iter().map(|page| Review::decision_key(&page.record.key)).collect();
        let said = self.store.history(&decisions, At::Latest).await?;
        let is_yes = |record: &Record| matches!(Review::read(&record.fact), Some(Ok(review)) if review.act == Act::Approve);
        match went.iter().zip(said).find(|(_, said)| said.iter().any(is_yes)) {
            Some((one, _)) => refuse(one, "has the yes of a person"),
            None => Ok(()),
        }
    }
}

/// The facts that move: the one at `from`, or all that is at and below it.
fn pages<'a>(loaded: &'a Loaded, from: &Key, whole: bool) -> Result<Vec<&'a Seen>, Error> {
    let is_one = |key: &Key| key == from || (whole && key.is_within(from));
    if let Some((key, problem)) = loaded.unreadable.iter().find(|(key, _)| is_one(key)) {
        let bad = Unreadable { key: key.clone(), problem: problem.clone() };
        return Err(StoreError::Unreadable(vec![bad]).into());
    }
    let found: Vec<&Seen> = loaded.facts.values().filter(|seen| is_one(&seen.record.key)).collect();
    if found.is_empty() {
        return Err(match loaded.find(from) {
            Some(seen) => StoreError::Moved { from: from.clone(), to: seen.record.key.clone() }.into(),
            None => Error::NotFound(from.clone()),
        });
    }
    // What stands beside a page and belongs to it is not one that a person moves, but goes with the page.
    let views = |seen: &&Seen| {
        let place = place_of_views(&seen.record.key);
        place.is_some_and(|place| found.iter().any(|page| page.record.key == place))
    };
    Ok(found.iter().copied().filter(|seen| !views(seen)).collect())
}

/// The key that a fact at or below `from` gets.
fn moved(key: &Key, from: &Key, to: &Key) -> Result<Key, Error> {
    let rest = key.as_str().strip_prefix(from.as_str()).unwrap_or_default();
    Key::parse(&format!("{to}{rest}")).map_err(|error| Error::Invalid(error.to_string()))
}

/// Says no before the store would, so that a dry run says it too.
fn is_free(loaded: &Loaded, one: &Went) -> Result<(), Error> {
    if let Some(problem) = loaded.unreadable.get(&one.to) {
        let bad = Unreadable { key: one.to.clone(), problem: problem.clone() };
        return Err(StoreError::Unreadable(vec![bad]).into());
    }
    match loaded.find(&one.to) {
        Some(there) if there.record.key == one.to => Err(Error::Exists(Box::new(there.record.clone()))),
        Some(left) if left.record.key != one.from => Err(StoreError::given_away(&one.to).into()),
        _ => Ok(()),
    }
}

/// What belongs to these pages: each comment and decision, and the views. Where each goes stands beside it.
fn along(loaded: &Loaded, of: &BTreeMap<&Key, &Key>) -> Result<Vec<(Record, Key)>, Error> {
    let place = |key: &Key| {
        if let Some(page) = place_of_views(key) {
            return Some((*of.get(&page)?, factkeep_contract::views_of(Some(of.get(&page)?))));
        }
        // Below the reviews of a page are those of the pages below it. Its own are one part longer than its key.
        let (page, name) =
            key.as_str().strip_prefix(Review::place().as_str())?.strip_prefix('/')?.rsplit_once('/')?;
        let to = *of.get(&Key::parse(page).ok()?)?;
        Some((to, Key::parse(&format!("{}/{name}", Review::scope(to))).ok()?))
    };
    let bad = loaded.unreadable.iter().filter(|(key, _)| place(key).is_some());
    let bad: Vec<_> =
        bad.map(|(key, problem)| Unreadable { key: key.clone(), problem: problem.clone() }).collect();
    if !bad.is_empty() {
        return Err(StoreError::Unreadable(bad).into());
    }
    let found = loaded.facts.values().filter(|seen| !of.contains_key(&seen.record.key));
    Ok(found.filter_map(|seen| Some((seen.record.clone(), place(&seen.record.key)?.1))).collect())
}

/// The facts that rest on an older version of one that moves, by their address after the move.
fn still_stale(loaded: &Loaded, pages: &[&Seen]) -> Vec<Key> {
    let records: Vec<&Record> = pages.iter().map(|page| &page.record).collect();
    let sources = Sources::new(records.clone());
    let going: BTreeSet<&Key> = records.iter().map(|record| &record.key).collect();
    let is_behind = |seen: &&Seen| {
        seen.record
            .fact
            .rests_on
            .iter()
            .any(|link| sources.nearest(link).is_some_and(|place| records[place].version != link.version))
    };
    let others = loaded.facts.values().filter(|seen| !going.contains(&seen.record.key));
    others.filter(is_behind).map(|seen| seen.record.key.clone()).collect()
}

impl Plan {
    /// The same fact at another address.
    fn go(&mut self, record: &Record, to: Key) {
        self.expected.push(Expected { key: record.key.clone(), version: Some(record.version) });
        self.expected.push(Expected { key: to.clone(), version: None::<Version> });
        self.writes.push(Write::new(to, record.fact.clone()).moved_from(record.key.clone()));
    }
}
