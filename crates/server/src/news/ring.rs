//! The last changes of a space, which everyone who listens reads. So a thousand open lines ask the store once.
//!
//! What is told is only where something changed, never what.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;
use std::time::Instant;

use factkeep_contract::{Changed, CommitId, FactId, Key, Store};
use pollster::block_on;
use schemars::JsonSchema;
use serde::Serialize;

use crate::Server;
use crate::api::reads::lists::is_kept;
use crate::refused::Refused;
use crate::workspace::Workspace;

/// How many changes are kept. Whoever is further behind asks the store.
const KEPT: usize = 1_000;
/// How many facts are read at once.
const PART: usize = 500;
/// How many pages one message names. Beyond that it is quicker to read everything again.
pub(crate) const MOST: usize = 100;

/// Something that changed.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize)]
pub(crate) struct Named {
    /// What it is, wherever it stands. Missing if it cannot be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<FactId>,
    /// Where it stands now.
    key: Key,
}

/// What changed after a commit, each once, the latest change last.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum News {
    Pages(Vec<Named>),
    /// More than one message names.
    More,
}

/// Puts changes together, until there are too many.
#[derive(Default)]
struct Joined {
    /// When each came, by what it is.
    last: BTreeMap<String, usize>,
    named: BTreeMap<usize, Named>,
    count: usize,
}

impl Joined {
    fn add(&mut self, one: Named) {
        let what = one.id.as_ref().map_or_else(|| format!("at {}", one.key), |id| id.as_str().to_owned());
        self.count += 1;
        if let Some(before) = self.last.insert(what, self.count) {
            self.named.remove(&before);
        }
        self.named.insert(self.count, one);
    }

    fn is_full(&self) -> bool {
        self.named.len() > MOST
    }

    fn news(self) -> News {
        if self.is_full() { News::More } else { News::Pages(self.named.into_values().collect()) }
    }
}

/// What the store told, each with its place in the log. Locks and marks are for the server alone.
fn placed(news: &Changed, after: CommitId) -> impl Iterator<Item = (CommitId, Named)> {
    let read = news.records.iter().map(move |record| {
        // A move gives no new version, so the commit of the record can be older than what happened last.
        let moved = record.addresses.last().map_or(CommitId(0), |left| left.commit);
        let place = record.commit.max(moved);
        // The store told of it, so something happened after that commit. If nothing says when, then at the end: that may
        // tell of it twice, and never too seldom.
        let place = if place > after { place } else { news.upto };
        (place, Named { id: record.id.clone(), key: record.key.clone() })
    });
    let lost = news.unreadable.iter().map(|bad| (news.upto, Named { id: None, key: bad.key.clone() }));
    read.chain(lost).filter(|(_, one)| !is_kept(&one.key))
}

/// The last changes of one space.
pub(crate) struct Ring {
    /// It has everything after this commit.
    from: CommitId,
    upto: CommitId,
    changes: VecDeque<(CommitId, Named)>,
}

impl Ring {
    fn new(at: CommitId) -> Self {
        Self { from: at, upto: at, changes: VecDeque::new() }
    }

    /// Takes what the store told when it was asked for what is after `upto`.
    fn take(&mut self, news: &Changed) {
        self.changes.extend(placed(news, self.upto));
        self.upto = news.upto;
        while self.changes.len() > KEPT {
            if let Some((place, _)) = self.changes.pop_front() {
                self.from = self.from.max(place);
            }
        }
    }

    /// What changed after this commit. Nothing if the ring does not go back so far.
    fn since(&self, mark: CommitId) -> Option<News> {
        if mark < self.from {
            return None;
        }
        let mut joined = Joined::default();
        for (_, one) in self.changes.iter().filter(|(place, _)| *place > mark) {
            joined.add(one.clone());
            if joined.is_full() {
                break;
            }
        }
        Some(joined.news())
    }
}

/// The same from the store, and up to where it is.
fn from_store(store: &impl Store, mark: CommitId) -> Result<(News, CommitId), Refused> {
    let (mut joined, mut at) = (Joined::default(), mark);
    loop {
        let news = block_on(store.changed(at, PART))?;
        placed(&news, at).for_each(|(_, one)| joined.add(one));
        let stands = news.upto == at;
        at = news.upto;
        // If there are too many to name, the others need not be read.
        if stands || at >= news.last || joined.is_full() {
            return Ok((joined.news(), news.last));
        }
    }
}

/// What someone who listens is told, and up to which commit.
pub(crate) struct Told {
    pub(crate) news: News,
    pub(crate) upto: CommitId,
    /// When it was known. Whoever may hear it must have been looked at after this.
    pub(crate) known: Instant,
}

/// The ring of a space, filled by the first one who asks.
///
/// Whoever hears of a change finds it, because every read takes in what was saved before it. Once an index is saved, the
/// ring takes a change only after the index has it.
pub(crate) struct Feed(tokio::sync::Mutex<(Ring, Instant)>);

impl Feed {
    pub(crate) fn new(at: CommitId) -> Self {
        Self(tokio::sync::Mutex::new((Ring::new(at), Instant::now())))
    }

    /// What changed in this space after a commit.
    pub(crate) async fn since(
        &self,
        server: &Arc<Server>,
        space: &Arc<Workspace>,
        mark: CommitId,
    ) -> Result<Told, Refused> {
        let goal = space.store.last();
        {
            let mut held = self.0.lock().await;
            let (ring, known) = &mut *held;
            if goal.0.saturating_sub(ring.upto.0) > KEPT as u64 {
                // Nobody listened for long, and the ring would not keep most of it.
                *ring = Ring::new(goal);
                *known = Instant::now();
            }
            while ring.upto < goal {
                let (store, after) = (Arc::clone(&space.store), ring.upto);
                let read = move |_: &Server| Ok(block_on(store.changed(after, PART))?);
                let news = server.blocking(read).await?;
                let stands = news.upto == after;
                ring.take(&news);
                *known = Instant::now();
                if stands {
                    break;
                }
            }
            if let Some(news) = ring.since(mark) {
                return Ok(Told { news, upto: ring.upto, known: *known });
            }
        }
        let store = Arc::clone(&space.store);
        let (news, upto) = server.blocking(move |_| from_store(&*store, mark)).await?;
        Ok(Told { news, upto, known: Instant::now() })
    }
}

#[cfg(test)]
mod tests;
