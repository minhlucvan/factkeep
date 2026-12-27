//! What a copy of one scope writes, in which order, so that pages which moved have the same versions and links as at the
//! ledger.
//!
//! A page counts from the commit that brings it into the scope. All that it was before is written then, one commit for each of
//! the ledger, because a version has one writer and no store takes two versions of a page at once.

use std::collections::BTreeMap;

use factkeep_contract::{
    Address, Author, CommitId, Edge, Expected, Fact, Key, Recipe, Record, Review, Timestamp, Version, Write,
};

use crate::Error;

/// One commit at the edge.
pub(crate) struct Step {
    /// The commit of the ledger that it brings, and its date there.
    pub commit: CommitId,
    pub recorded_at: Timestamp,
    /// How many more steps bring the same commit.
    pub left: u64,
    pub by: Author,
    pub writes: Vec<Write>,
    pub expected: Vec<Expected>,
    /// What the store must answer.
    pub versions: Vec<Version>,
}

/// All that the edge misses.
pub(crate) struct Plan {
    pub steps: Vec<Step>,
    /// How many pages of the scope are written, without the reviews.
    pub facts: usize,
    /// How many of them are not in the scope any more.
    pub left: usize,
}

/// One thing that happened to a page: a version, a move, or both at once.
struct Event {
    commit: CommitId,
    at: Timestamp,
    by: Author,
    /// Where the page stands after it.
    key: Key,
    fact: Fact,
    made: Option<Recipe>,
    version: Version,
}

/// Whether a key is in the scope or a review of something there.
pub(crate) fn is_inside(scope: &Key, key: &Key) -> bool {
    key.is_within(scope) || key.is_within(&Review::scope(scope))
}

/// What a page did, the oldest first. Takes all its versions.
fn events(versions: Vec<Record>) -> Vec<Event> {
    let addresses = versions.last().map(|newest| newest.addresses.clone()).unwrap_or_default();
    let mut events: Vec<Event> = versions
        .into_iter()
        .map(|Record { commit, recorded_at: at, by, key, fact, made, version, .. }| Event {
            commit,
            at,
            by,
            key,
            fact,
            made,
            version,
        })
        .collect();
    for left in addresses {
        // If the page changed in the same commit, its version already says where it went.
        let place = events.partition_point(|event| event.commit < left.commit);
        if events.get(place).is_some_and(|event| event.commit == left.commit) {
            continue;
        }
        if let Some(Event { fact, version, .. }) = place.checked_sub(1).map(|before| &events[before]) {
            // A move is no version, so it has no recipe.
            let (fact, made, version) = (fact.clone(), None, *version);
            let Address { commit, moved_at: at, by, to: key, .. } = left;
            events.insert(place, Event { commit, at, by, key, fact, made, version });
        }
    }
    events
}

/// How far one page is at the edge.
#[derive(Default)]
struct Copy {
    stands: Option<(Key, Version)>,
}

impl Copy {
    /// Brings the page to this address, with this content.
    fn write(&mut self, step: &mut Step, to: Key, event: &Event, version: Version) {
        let write = Write::new(to.clone(), event.fact.clone());
        let write = Write { made: event.made.clone(), ..write };
        let there = self.stands.replace((to.clone(), version));
        step.writes.push(match &there {
            Some((from, _)) if *from != to => write.moved_from(from.clone()),
            None if version > Version(1) => write.anew(),
            _ => write,
        });
        let is_new_there = there.as_ref().is_none_or(|(from, _)| *from != to);
        if let Some((key, version)) = there {
            step.expected.push(Expected { key, version: Some(version) });
        }
        if is_new_there {
            step.expected.push(Expected { key: to, version: None });
        }
        step.versions.push(version);
    }
}

/// Says what to write after this commit of the ledger, given every version of each page that changed or moved since.
pub(crate) fn plan(scope: &Key, pages: Vec<Vec<Record>>, after: CommitId) -> Result<Plan, Error> {
    let (mut steps, mut known) = (Steps::new(), Steps::new());
    let (mut facts, mut gone) = (0, 0);
    for versions in pages {
        let id = versions.last().and_then(|newest| newest.id.clone());
        let events = events(versions);
        let mut page = Copy::default();
        // What it did elsewhere, until it comes in.
        let mut waiting: Vec<&Event> = Vec::new();
        let (mut is_written, mut is_here) = (false, false);
        let mut before: Option<&Event> = None;
        for event in &events {
            // Those before are at the edge. They only say where the page is there.
            let is_new = event.commit > after;
            let steps = if is_new { &mut steps } else { &mut known };
            if is_inside(scope, &event.key) {
                for origin in waiting.drain(..).chain([event]) {
                    let begins = page.stands.is_none() && origin.version > Version(1);
                    if is_new && begins && !is_inside(scope, &origin.key) {
                        return Err(does_not_fit(origin, event));
                    }
                    page.write(Step::of(steps, event, origin), origin.key.clone(), origin, origin.version);
                }
                (is_here, is_written) = (true, is_written || is_new);
            } else {
                if let Some(last) = before.filter(|_| is_here) {
                    let id = id.as_ref().ok_or_else(no_id)?;
                    let place = Edge::moved_out(scope, &last.key, &last.fact, id);
                    page.write(Step::of(steps, event, event), place, last, last.version);
                    (is_here, is_written) = (false, is_written || is_new);
                }
                waiting.push(event);
            }
            before = Some(event);
        }
        let is_page = events.first().is_some_and(|event| !event.key.is_within(&Review::place()));
        facts += usize::from(is_written && is_page);
        gone += usize::from(is_written && is_page && !is_here);
    }
    let mut steps: Vec<Step> = steps.into_values().collect();
    let (mut commit, mut left) = (None, 0);
    for step in steps.iter_mut().rev() {
        left = if commit == Some(step.commit) { left + 1 } else { 0 };
        (commit, step.left) = (Some(step.commit), left);
    }
    Ok(Plan { steps, facts, left: gone })
}

/// By the commit of the ledger that each brings, and the one where it was first written.
type Steps = BTreeMap<(CommitId, CommitId), Step>;

impl Step {
    /// `event` brings the page into the scope, and `origin` is what is written of it.
    fn of<'a>(steps: &'a mut Steps, event: &Event, origin: &Event) -> &'a mut Self {
        steps.entry((event.commit, origin.commit)).or_insert_with(|| Self {
            commit: event.commit,
            recorded_at: event.at,
            left: 0,
            by: origin.by.clone(),
            writes: Vec::new(),
            expected: Vec::new(),
            versions: Vec::new(),
        })
    }
}

fn does_not_fit(first: &Event, now: &Event) -> Error {
    Error::Edge(format!(
        "`{}` came into the scope, and nothing was copied: it was new at `{}`, an address that another page had left, so \
         there it began with version {}. A copy cannot begin with that number without the other page. Begin a new \
         edge for a scope that holds both addresses",
        now.key, first.key, first.version.0
    ))
}

fn no_id() -> Error {
    Error::Edge(
        "a page left the scope, and the server gives it no id, so nothing was copied: update the server"
            .into(),
    )
}
