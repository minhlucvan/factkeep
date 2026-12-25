//! What a team remembers of its store, so that a question does not read every task.
//!
//! It only suggests. Whatever is written names the versions it was built on, so an old index never does harm.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use factkeep_contract::{
    Author, Changed, CommitId, Dependency, Key, Lock, Record, State, Status, Task, Timestamp, Version,
};
use factkeep_core::{Turn, turn};

use crate::shapes::{Line, Stage};

/// How many tasks a chain shows in each direction.
const MOST_IN_CHAIN: usize = 500;

/// A task without its words, which can be long.
struct Entry {
    version: Version,
    title: String,
    agent: Option<Key>,
    asked_by: String,
    asked_at: Timestamp,
    parent: Option<Key>,
    after: Vec<Key>,
    locks: Vec<Key>,
    tries: u32,
    state: State,
    changed_at: Timestamp,
}

#[derive(Default)]
pub(crate) struct Index {
    pub upto: CommitId,
    tasks: HashMap<Key, Entry>,
    /// Every task, the oldest first.
    by_age: BTreeSet<(Timestamp, Key)>,
    /// The tasks that are not over, the oldest first.
    live: BTreeSet<(Timestamp, Key)>,
    /// The tasks that come after a task, or that its work asked for.
    below: HashMap<Key, BTreeSet<Key>>,
    asked_by: HashMap<String, BTreeSet<(Timestamp, Key)>>,
    locks: HashMap<Key, (Version, Lock)>,
    /// The newest version of each artifact, who wrote it, and whether it is only proposed.
    artifacts: BTreeMap<Key, (Version, Option<String>, bool)>,
}

impl Index {
    /// Takes in what changed. Two callers may bring the same news, or bring them in another order.
    pub fn follow(&mut self, news: Changed) {
        for record in news.records {
            if let Some(task) = is_below(&record.key, Task::SCOPE).then(|| Task::read(&record.fact)).flatten()
            {
                self.take_task(record, task);
            } else if is_below(&record.key, Lock::SCOPE) {
                let known =
                    self.locks.get(&record.key).is_some_and(|(version, _)| *version >= record.version);
                if let Some(lock) = Lock::read(&record.fact).filter(|_| !known) {
                    self.locks.insert(record.key, (record.version, lock));
                }
            } else if record.fact.value.get("_artifact").is_some() {
                let known = self.artifacts.get(&record.key).is_some_and(|(v, ..)| *v >= record.version);
                if !known {
                    let proposed = record.fact.status == Status::Proposed;
                    self.artifacts.insert(record.key, (record.version, name(record.by), proposed));
                }
            }
        }
        self.upto = self.upto.max(news.upto);
    }

    fn take_task(&mut self, record: Record, task: Task) {
        let Record { key, version, recorded_at, .. } = record;
        if self.tasks.get(&key).is_some_and(|known| known.version >= version) {
            return;
        }
        let age = (task.asked_at, key.clone());
        if matches!(task.state, State::Done | State::Dropped(_)) {
            self.live.remove(&age);
        } else {
            self.live.insert(age.clone());
        }
        for above in task.after.iter().chain(&task.parent) {
            self.below.entry(above.clone()).or_default().insert(key.clone());
        }
        self.asked_by.entry(task.asked_by.clone()).or_default().insert(age.clone());
        self.by_age.insert(age);
        let entry = Entry {
            version,
            title: task.title,
            agent: task.agent,
            asked_by: task.asked_by,
            asked_at: task.asked_at,
            parent: task.parent,
            after: task.after,
            locks: task.locks,
            tries: task.tries,
            state: task.state,
            changed_at: recorded_at,
        };
        self.tasks.insert(key, entry);
    }

    fn turn(&self, key: &Key, entry: &Entry, now: Timestamp) -> Turn {
        let before = entry.after.iter().map(|key| (key, self.tasks.get(key).map(|task| &task.state)));
        let locks = entry.locks.iter().map(|key| self.locks.get(&lock_key(key)).map(|(_, lock)| lock));
        turn(key, &entry.state, entry.tries, before, locks, now)
    }

    pub fn line(&self, key: &Key, now: Timestamp) -> Option<(Stage, Line)> {
        let entry = self.tasks.get(key)?;
        let (stage, state, blocked_by) = match self.turn(key, entry, now) {
            Turn::Ready => (Stage::Ready, State::Open, Vec::new()),
            Turn::Blocked(first) => (Stage::Blocked, State::Open, first),
            Turn::Held => (Stage::Claimed, entry.state.clone(), Vec::new()),
            Turn::Person(why) => (Stage::Waiting, State::Waiting(why), Vec::new()),
            Turn::Over => (over(&entry.state), entry.state.clone(), Vec::new()),
        };
        let line = Line {
            key: key.clone(),
            version: entry.version,
            title: entry.title.clone(),
            agent: entry.agent.clone(),
            asked_by: entry.asked_by.clone(),
            state,
            blocked_by,
            changed_at: entry.changed_at,
        };
        Some((stage, line))
    }

    /// The tasks that this name can claim now, the oldest first.
    pub fn ready<'a>(&'a self, name: &'a Key, now: Timestamp) -> impl Iterator<Item = &'a Key> {
        self.live.iter().map(|(_, key)| key).filter(move |key| {
            self.tasks.get(*key).is_some_and(|entry| {
                entry.agent.as_ref().is_none_or(|agent| agent == name)
                    && self.turn(key, entry, now) == Turn::Ready
            })
        })
    }

    /// The tasks that this instance works on.
    pub fn held<'a>(
        &'a self,
        name: &'a Key,
        instance: &'a str,
        now: Timestamp,
    ) -> impl Iterator<Item = &'a Key> {
        self.live.iter().map(|(_, key)| key).filter(move |key| {
            let state = self.tasks.get(*key).map(|entry| &entry.state);
            matches!(state, Some(State::Claimed(claim))
                if claim.by == name.as_str() && claim.instance == instance && now < claim.until)
        })
    }

    /// The tasks that this name asked for, the newest first.
    pub fn asked(&self, name: &str) -> (usize, impl Iterator<Item = &Key>) {
        let asked = self.asked_by.get(name);
        (asked.map_or(0, BTreeSet::len), asked.into_iter().flatten().rev().map(|(_, key)| key))
    }

    /// The tasks that only a person can move on, the oldest first.
    pub fn waiting(&self, now: Timestamp) -> impl Iterator<Item = &Key> {
        self.live.iter().map(|(_, key)| key).filter(move |key| {
            self.tasks.get(*key).is_some_and(|entry| matches!(self.turn(key, entry, now), Turn::Person(_)))
        })
    }

    /// The artifacts that nobody has accepted, all of them or those of one name.
    pub fn proposed(&self, name: Option<&str>) -> Vec<Dependency> {
        let mine = |by: &Option<String>| name.is_none() || by.as_deref() == name;
        let mine = self.artifacts.iter().filter(|(_, (_, by, open))| *open && mine(by));
        mine.map(|(key, (version, ..))| Dependency { key: key.clone(), version: *version }).collect()
    }

    /// Goes through every task, the newest first, and says how far each is.
    pub fn stages(&self, now: Timestamp) -> impl Iterator<Item = (&Key, Option<&Key>, Stage)> {
        self.by_age.iter().rev().filter_map(move |(_, key)| {
            let entry = self.tasks.get(key)?;
            let stage = match self.turn(key, entry, now) {
                Turn::Ready => Stage::Ready,
                Turn::Blocked(_) => Stage::Blocked,
                Turn::Held => Stage::Claimed,
                Turn::Person(_) => Stage::Waiting,
                Turn::Over => over(&entry.state),
            };
            Some((key, entry.agent.as_ref(), stage))
        })
    }

    /// Where a task stands in [`Index::stages`]: a smaller place comes earlier.
    pub fn place(&self, key: &Key) -> Option<std::cmp::Reverse<(Timestamp, Key)>> {
        self.tasks.get(key).map(|entry| std::cmp::Reverse((entry.asked_at, key.clone())))
    }

    /// Every task that led to this one, nearest first, and whether some were left out.
    pub fn above(&self, key: &Key) -> (Vec<Key>, bool) {
        chain(key, |key| {
            let entry = self.tasks.get(key);
            entry.into_iter().flat_map(|entry| entry.after.iter().chain(&entry.parent)).collect()
        })
    }

    /// Every task that follows from this one, nearest first, and whether some were left out.
    pub fn below(&self, key: &Key) -> (Vec<Key>, bool) {
        chain(key, |key| self.below.get(key).into_iter().flatten().collect())
    }
}

fn chain<'a>(start: &'a Key, next: impl Fn(&Key) -> Vec<&'a Key>) -> (Vec<Key>, bool) {
    let mut seen = HashSet::from([start]);
    let mut found: Vec<&Key> = vec![start];
    let mut at = 0;
    while let Some(key) = found.get(at).copied() {
        at += 1;
        for other in next(key) {
            if seen.insert(other) {
                if found.len() > MOST_IN_CHAIN {
                    return (found.into_iter().skip(1).cloned().collect(), true);
                }
                found.push(other);
            }
        }
    }
    (found.into_iter().skip(1).cloned().collect(), false)
}

fn over(state: &State) -> Stage {
    if *state == State::Done { Stage::Done } else { Stage::Dropped }
}

/// The name on the key of whoever wrote.
fn name(by: Author) -> Option<String> {
    by.agent.or(by.person)
}

/// Where the lock of a key is kept.
pub(crate) fn lock_key(key: &Key) -> Key {
    below(Lock::SCOPE, key.as_str())
}

/// A key below a scope of ours. Both parts are checked before, so together they are a key.
pub(crate) fn below(scope: &str, rest: &str) -> Key {
    #[expect(clippy::expect_used, reason = "two keys joined by a slash are a key")]
    Key::parse(&format!("{scope}/{rest}")).expect("two keys joined by a slash are a key")
}

pub(crate) fn is_below(key: &Key, scope: &str) -> bool {
    key.as_str().strip_prefix(scope).is_some_and(|rest| rest.starts_with('/'))
}
