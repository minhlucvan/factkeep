//! What a team remembers of its store, so that a question does not read every task.
//!
//! It only suggests. Whatever is written names the versions it was built on, so an old index never does harm.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use factkeep_contract::{
    Act, Artifact, Author, Changed, CommitId, Dependency, Key, Lock, Record, Review, State, Status, Task,
    Timestamp, Unreadable, Version,
};
use factkeep_core::{Approval, Turn, holds, turn};

use crate::shapes::{BoardLine, Line, Stage};

/// How many tasks a chain shows in each direction.
const MOST_IN_CHAIN: usize = 500;
const REVIEWS: &str = "sys/reviews/";
/// For so long does a task that an agent asks for count as following from the last one it worked on.
const FOLLOWS: i64 = 24 * 3_600_000;

/// When a task was asked for, and its place in the request. The first is the oldest.
type Age = (Timestamp, u32, Key);
/// The same with the newest request first. Inside a request the first task is still the first.
type Newest = (Reverse<Timestamp>, u32, Key);

/// A task without its words, which can be long.
pub(crate) struct Entry {
    version: Version,
    title: String,
    pub agent: Option<Key>,
    pub asked_by: String,
    asked_at: Timestamp,
    number: u32,
    parent: Option<Key>,
    depth: u32,
    after: Vec<Key>,
    inputs: Vec<Key>,
    locks: Vec<Key>,
    tries: u32,
    state: State,
    changed_at: Timestamp,
    changed_in: CommitId,
    /// Who works on it now, or finished it.
    worker: Option<String>,
}

/// The newest decision about a fact.
struct Decision {
    version: Version,
    commit: CommitId,
    /// The version it is about, if a person made it.
    about: Option<Version>,
}

/// The newest version of a fact or an artifact that a person has yet to accept.
struct Draft {
    version: Version,
    commit: CommitId,
    by: Option<String>,
    artifact: bool,
}

#[derive(Default)]
pub(crate) struct Index {
    pub upto: CommitId,
    tasks: HashMap<Key, Entry>,
    /// Every task, the newest request first.
    all: BTreeSet<Newest>,
    /// The tasks that are not over, the oldest first.
    live: BTreeSet<Age>,
    /// The tasks that come after a task, or that its work asked for.
    below: HashMap<Key, BTreeSet<Age>>,
    asked_by: HashMap<String, BTreeSet<Newest>>,
    /// What each name works on or finished, in the order of the commits: many can have the same time.
    worked: HashMap<String, BTreeSet<(CommitId, Key)>>,
    locks: HashMap<Key, Lock>,
    drafts: HashMap<Key, Draft>,
    drafts_by_age: BTreeSet<(CommitId, Key)>,
    /// The newest decision about each fact. An older one can be about another version.
    decided: HashMap<Key, Decision>,
    /// What the older decisions say about a draft, for the versions of the draft and of the decision at that time.
    settled: HashMap<Key, (Version, Version, bool)>,
    /// The newest version of each agent.
    agents: HashMap<Key, Version>,
    /// What was found out about an agent when it and its newest decision had these versions.
    approved: HashMap<Key, (Seen, Approval)>,
    unreadable: HashMap<Key, String>,
}

/// The newest version of an agent, and of the decision about it.
pub(crate) type Seen = (Option<Version>, Option<Version>);

impl Index {
    /// Takes in what changed after `from`. News for another moment than this one are left alone.
    pub fn follow(&mut self, from: CommitId, news: Changed) {
        if from != self.upto {
            return;
        }
        for record in news.records {
            self.forget(&record.key);
            if is_below(&record.key, Task::SCOPE) {
                if let Some(task) = Task::read(&record.fact) {
                    self.take_task(record, task);
                }
            } else if is_below(&record.key, Lock::SCOPE) {
                if let Some(lock) = Lock::read(&record.fact) {
                    self.locks.insert(record.key, lock);
                }
            } else if Review::is_review_key(&record.key) {
                self.take_decision(&record);
            } else {
                self.take_fact(record);
            }
        }
        for bad in &news.unreadable {
            self.forget(&bad.key);
        }
        self.damaged(&news.unreadable);
        self.upto = news.upto;
    }

    /// A new version can be something else, so nothing of the old one may stay.
    fn forget(&mut self, key: &Key) {
        self.unreadable.remove(key);
        self.locks.remove(key);
        if let Some(draft) = self.drafts.remove(key) {
            self.drafts_by_age.remove(&(draft.commit, key.clone()));
        }
        let Some(entry) = self.tasks.remove(key) else { return };
        let age = (entry.asked_at, entry.number, key.clone());
        let newest = (Reverse(entry.asked_at), entry.number, key.clone());
        self.live.remove(&age);
        self.all.remove(&newest);
        for above in entry.after.iter().chain(&entry.parent) {
            if let Some(below) = self.below.get_mut(above) {
                below.remove(&age);
            }
        }
        if let Some(asked) = self.asked_by.get_mut(&entry.asked_by) {
            asked.remove(&newest);
        }
        if let Some(worked) = entry.worker.and_then(|name| self.worked.get_mut(&name)) {
            worked.remove(&(entry.changed_in, age.2));
        }
    }

    fn take_task(&mut self, record: Record, task: Task) {
        let Record { key, version, commit, recorded_at, by, .. } = record;
        let age = (task.asked_at, task.number, key.clone());
        let newest = (Reverse(task.asked_at), task.number, key.clone());
        let over = matches!(task.state, State::Done | State::Dropped(_));
        if !over {
            self.live.insert(age.clone());
        }
        for above in task.after.iter().chain(&task.parent) {
            self.below.entry(above.clone()).or_default().insert(age.clone());
        }
        self.asked_by.entry(task.asked_by.clone()).or_default().insert(newest.clone());
        self.all.insert(newest);
        let worker = match &task.state {
            State::Claimed(claim) => Some(claim.by.clone()),
            State::Done => name(by),
            _ => None,
        };
        if let Some(name) = &worker {
            self.worked.entry(name.clone()).or_default().insert((commit, key.clone()));
        }
        let entry = Entry {
            version,
            title: task.title,
            agent: task.agent,
            asked_by: task.asked_by,
            asked_at: task.asked_at,
            number: task.number,
            parent: task.parent,
            depth: task.depth,
            after: task.after,
            // Only a task that can still start is held up by an input.
            inputs: if over { Vec::new() } else { task.inputs.into_iter().map(|input| input.key).collect() },
            locks: task.locks,
            tries: task.tries,
            state: task.state,
            changed_at: recorded_at,
            changed_in: commit,
            worker,
        };
        self.tasks.insert(key, entry);
    }

    fn take_decision(&mut self, record: &Record) {
        let of = record.key.as_str().strip_prefix(REVIEWS).and_then(|rest| rest.strip_suffix("/decision"));
        let Some(of) = of.and_then(|of| Key::parse(of).ok()) else { return };
        let review = Review::read(&record.fact).and_then(Result::ok);
        let counts = by_a_person(record) && review.is_some_and(|review| review.act != Act::Comment);
        let about = Review::version_of(record, &of).filter(|_| counts);
        self.decided.insert(of, Decision { version: record.version, commit: record.commit, about });
    }

    fn take_fact(&mut self, record: Record) {
        // A plain fact needs no more than its status.
        let artifact = Artifact::read(&record.fact).is_some();
        let open = artifact && !accepts(&record);
        let Record { key, version, commit, fact, by, .. } = record;
        if is_below(&key, "agents") {
            self.agents.insert(key.clone(), version);
        }
        if fact.status == Status::Proposed || (open && fact.status == Status::Supported) {
            self.drafts_by_age.insert((commit, key.clone()));
            self.drafts.insert(key, Draft { version, commit, by: name(by), artifact });
        }
    }

    /// Remembers what a reading found out, until a newer version comes.
    pub fn damaged(&mut self, bad: &[Unreadable]) {
        self.unreadable.extend(bad.iter().map(|one| (one.key.clone(), one.problem.clone())));
    }

    /// What of an unfinished task nobody can read.
    fn broken(&self, entry: &Entry) -> Option<String> {
        if self.unreadable.is_empty() {
            return None;
        }
        let locks = entry.locks.iter().map(lock_key);
        let mut needed = entry.inputs.iter().chain(&entry.after).cloned().chain(locks);
        needed.find_map(|key| self.unreadable.get(&key).map(|problem| cannot_be_read(&key, problem)))
    }

    fn turn(&self, key: &Key, entry: &Entry, now: Timestamp) -> Turn {
        let before = entry.after.iter().map(|key| (key, self.tasks.get(key).map(|task| &task.state)));
        let locks = entry.locks.iter().map(|key| self.locks.get(&lock_key(key)));
        match turn(key, &entry.state, entry.tries, before, locks, now) {
            Turn::Ready | Turn::Blocked(_) if let Some(why) = self.broken(entry) => Turn::Person(why),
            turn => turn,
        }
    }

    pub fn line(&self, key: &Key, now: Timestamp) -> Option<BoardLine> {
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
        Some(BoardLine { stage, line })
    }

    /// The tasks that are not over, the oldest first.
    fn live(&self) -> impl Iterator<Item = (&Key, &Entry)> {
        self.live.iter().filter_map(|(.., key)| Some((key, self.tasks.get(key)?)))
    }

    /// The tasks that this name can claim now, the oldest first.
    pub fn ready<'a>(&'a self, name: &'a Key, now: Timestamp) -> impl Iterator<Item = &'a Key> {
        let fits = move |(key, entry): &(&Key, &Entry)| {
            entry.agent.as_ref().is_none_or(|agent| agent == name)
                && self.turn(key, entry, now) == Turn::Ready
        };
        self.live().filter(fits).map(|(key, _)| key)
    }

    /// The tasks that wait for a person, the oldest first.
    pub fn questions(&self, now: Timestamp) -> impl Iterator<Item = &Key> {
        let waits =
            move |(key, entry): &(&Key, &Entry)| matches!(self.turn(key, entry, now), Turn::Person(_));
        self.live().filter(waits).map(|(key, _)| key)
    }

    /// The tasks that this instance works on.
    pub fn held<'a>(
        &'a self,
        name: &'a Key,
        instance: &'a str,
        now: Timestamp,
    ) -> impl Iterator<Item = &'a Key> {
        let mine = move |(_, entry): &(&Key, &Entry)| {
            matches!(&entry.state, State::Claimed(claim)
                if claim.by == name.as_str() && claim.instance == instance && holds(claim.until, now))
        };
        self.live().filter(mine).map(|(key, _)| key)
    }

    /// The tasks that this name asked for, the newest first.
    pub fn asked(&self, name: &str) -> (usize, impl Iterator<Item = &Key>) {
        let asked = self.asked_by.get(name);
        (asked.map_or(0, BTreeSet::len), asked.into_iter().flatten().map(|(.., key)| key))
    }

    /// How many tasks that this name asked for are not over.
    pub fn unfinished(&self, name: &str) -> usize {
        self.live().filter(|(_, entry)| entry.asked_by == name).count()
    }

    /// Everyone that tasks are for, and everyone who asked for some, with how many of theirs are not over.
    pub fn names(&self) -> (BTreeMap<String, usize>, BTreeMap<String, usize>) {
        let (mut agents, mut askers) = (BTreeMap::new(), BTreeMap::new());
        for entry in self.tasks.values() {
            let open = usize::from(!matches!(entry.state, State::Done | State::Dropped(_)));
            *askers.entry(entry.asked_by.clone()).or_default() += open;
            if let Some(agent) = &entry.agent {
                *agents.entry(agent.to_string()).or_default() += open;
            }
        }
        (agents, askers)
    }

    /// The last task that this name works on or finished, with its depth, unless that is long ago.
    pub fn last_work(&self, name: &str, now: Timestamp) -> Option<(Key, u32)> {
        let (_, key) = self.worked.get(name)?.last()?;
        let entry = self.tasks.get(key)?;
        let recent = now.as_millis().saturating_sub(entry.changed_at.as_millis()) <= FOLLOWS;
        recent.then(|| (key.clone(), entry.depth))
    }

    /// `None` if the newest decision does not tell, because an older one can be about this draft.
    fn is_decided(&self, key: &Key, draft: &Draft) -> Option<bool> {
        let Some(decision) = self.decided.get(key) else { return Some(false) };
        if decision.about == Some(draft.version) {
            return Some(true);
        }
        // Nobody can have decided about a version before there was one.
        if decision.commit <= draft.commit {
            return Some(false);
        }
        let known =
            self.settled.get(key).filter(|(of, by, _)| (*of, *by) == (draft.version, decision.version));
        known.map(|(.., decided)| *decided)
    }

    /// The drafts that only the older decisions can tell about, with the versions of the draft and the decision.
    pub fn unsettled(&self) -> Vec<(Key, Version, Version)> {
        let unsure = self.drafts.iter().filter(|(key, draft)| self.is_decided(key, draft).is_none());
        unsure
            .filter_map(|(key, draft)| Some((key.clone(), draft.version, self.decided.get(key)?.version)))
            .collect()
    }

    pub fn settle(&mut self, key: Key, draft: Version, decision: Version, decided: bool) {
        self.settled.insert(key, (draft, decision, decided));
    }

    /// What nobody has approved or refused, the oldest first: who wrote it, and whether it is an artifact.
    pub fn undecided(&self) -> impl Iterator<Item = (Dependency, Option<&str>, bool)> {
        self.drafts_by_age.iter().filter_map(|(_, key)| {
            let draft = self.drafts.get(key)?;
            let decided = self.is_decided(key, draft).unwrap_or(false);
            let at = Dependency { key: key.clone(), version: draft.version };
            (!decided).then_some((at, draft.by.as_deref(), draft.artifact))
        })
    }

    /// The newest versions of an agent and of the decision about it, and what is known about them.
    pub fn agent(&self, name: &Key) -> (Seen, Option<Approval>) {
        let seen = (self.agents.get(name).copied(), self.decided.get(name).map(|decision| decision.version));
        let known = match seen.0 {
            None => Some(Approval::Never),
            Some(_) => {
                self.approved.get(name).filter(|(then, _)| *then == seen).map(|(_, approval)| *approval)
            }
        };
        (seen, known)
    }

    pub fn learn(&mut self, name: Key, seen: Seen, approval: Approval) {
        self.approved.insert(name, (seen, approval));
    }

    /// Goes through every task, the newest first, and says how far each is.
    pub fn stages(&self, now: Timestamp) -> impl Iterator<Item = (&Key, &Entry, Stage)> {
        self.all.iter().filter_map(move |(.., key)| {
            let entry = self.tasks.get(key)?;
            let stage = match self.turn(key, entry, now) {
                Turn::Ready => Stage::Ready,
                Turn::Blocked(_) => Stage::Blocked,
                Turn::Held => Stage::Claimed,
                Turn::Person(_) => Stage::Waiting,
                Turn::Over => over(&entry.state),
            };
            Some((key, entry, stage))
        })
    }

    /// Where a task stands in [`Index::stages`]: a smaller place comes earlier.
    pub fn place(&self, key: &Key) -> Option<Newest> {
        self.tasks.get(key).map(|entry| (Reverse(entry.asked_at), entry.number, key.clone()))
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
        chain(key, |key| self.below.get(key).into_iter().flatten().map(|(.., key)| key).collect())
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

/// Whether a person made a decision. On a server the key proves the name, and the role lets nobody else decide.
pub(crate) fn by_a_person(record: &Record) -> bool {
    record.by.person.is_some() && record.by.agent.is_none()
}

/// Whether writing a version approved it: everything that a person with less than `approve` writes is proposed.
pub(crate) fn accepts(record: &Record) -> bool {
    record.fact.status == Status::Supported && by_a_person(record)
}

pub(crate) fn cannot_be_read(key: &Key, problem: &str) -> String {
    format!("`{key}` cannot be read: {problem}")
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
