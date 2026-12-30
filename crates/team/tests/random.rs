//! Many callers do random things over four teams, while the store fails now and then: before a commit, after it, or
//! when it is read. Then the whole history is checked. A failure names the number that repeats it.
#![allow(clippy::unwrap_used, clippy::panic, reason = "a failure should stop the test")]

mod common;

use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};

use common::{after, ana, block_on, done, key, made, new, nothing, who};
use factkeep_contract::{
    Act, At, Changed, Clock, Commit, CommitId, Committed, Expected, Fact, Key, Kind, Page, Record, State,
    Status, Store, StoreError, Task, Timestamp, Version, Write,
};
use factkeep_store_memory::MemoryStore;
use factkeep_store_sqlite::SqliteStore;
use factkeep_team::shapes::{
    Answer, Ask, Assign, BoardAsk, ClaimAsk, GiveUp, Held, Judge, Push, Role, Stage, Who,
};
use factkeep_team::{Error, Team};

const THREADS: usize = 4;
const STEPS: usize = 250;
/// What a person approves here: an agent and two pages.
const JUDGED: [&str; 3] = ["agents/writer", "how-we-work", "out/how-we-work"];

struct Faulty<S> {
    inner: Arc<S>,
    random: AtomicU64,
    on: AtomicBool,
}

impl<S: Store> Faulty<S> {
    fn may_fail(&self, one_in: u64) -> Result<(), StoreError> {
        let mut mixed = self.random.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::SeqCst);
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^= mixed >> 31;
        let fails = self.on.load(Ordering::SeqCst) && mixed.is_multiple_of(one_in);
        if fails { Err(StoreError::Backend("the test wants this".into())) } else { Ok(()) }
    }
}

impl<S: Store> Store for Faulty<S> {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.may_fail(40)?;
        self.inner.get_many(keys, at).await
    }
    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.may_fail(40)?;
        self.inner.history(keys, at).await
    }
    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.may_fail(40)?;
        self.inner.scan(scope, page, at).await
    }
    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        self.may_fail(15)?;
        let done = self.inner.apply(commit).await;
        self.may_fail(15)?;
        done
    }
    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        self.may_fail(15)?;
        self.inner.changed(after, limit).await
    }
}

struct Random(u64);

impl Random {
    fn below(&mut self, most: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % most
    }

    fn keys(&mut self) -> Vec<Key> {
        (0..self.below(3)).map(|_| self.key()).collect()
    }

    fn scope(&mut self) -> Option<Key> {
        [None, Some("out"), Some("k0")][usize::try_from(self.below(3)).unwrap()].map(key)
    }

    /// The agent itself, or a page that says how work is done.
    fn judged(&mut self) -> Key {
        key(JUDGED[usize::try_from(self.below(3)).unwrap()])
    }

    fn key(&mut self) -> Key {
        key(&format!("k{}", self.below(3)))
    }
}

/// One caller, who remembers every claim they ever got, also those that ended.
struct Caller<'a, S> {
    teams: &'a [Team<Faulty<S>>],
    time: &'a AtomicI64,
    number: usize,
    random: Random,
    held: Vec<(Who, Held)>,
}

impl<S: Store> Caller<'_, S> {
    fn step(&mut self, step: usize) -> Result<(), Error> {
        let random = &mut self.random;
        let team = &self.teams[usize::try_from(random.below(4)).unwrap()];
        let me = who("agents/writer", Role::Work, &format!("i{}-{}", self.number, random.below(3)));
        let any = random.below(self.held.len().max(1) as u64);
        let held = self.held.get(usize::try_from(any).unwrap()).cloned();
        match (random.below(16), held) {
            (0 | 1, _) => {
                let mut tasks = vec![new("a"), after("b", &["a"])];
                for task in &mut tasks {
                    (task.locks, task.scope) = (random.keys(), random.scope());
                }
                block_on(team.assign(&ana(), &Assign { tasks, from: None })).map(drop)
            }
            (2..=4, _) => {
                let minutes = Some(1 + u32::try_from(random.below(20)).unwrap());
                let claimed = block_on(team.claim(&me, &ClaimAsk { minutes, ..ClaimAsk::default() }))?;
                self.held.extend(claimed.map(|claimed| (me, claimed.held)));
                Ok(())
            }
            (5 | 6, Some((me, held))) => {
                let mut push = done(&held);
                if random.below(2) == 0 {
                    push.artifacts =
                        vec![made(&format!("out/{}-{step}", self.number), None, held.task.as_str())];
                }
                block_on(team.push(&me, &push)).map(drop)
            }
            (7, Some((me, held))) => {
                let claimed = block_on(team.renew(&me, &held, Some(5)))?;
                self.held.push((me, claimed.held));
                Ok(())
            }
            (8, Some((me, held))) => {
                let drop_it = random.below(5) == 0;
                block_on(team.give_up(&me, &GiveUp { held, note: "No".into(), drop: drop_it })).map(drop)
            }
            (9, Some((me, held))) => {
                block_on(team.ask(&me, &Ask { held, question: "Which?".into(), questions: Vec::new() }))
                    .map(drop)
            }
            (10, _) => {
                let stage = Some(if random.below(4) == 0 { Stage::Claimed } else { Stage::Waiting });
                let board = block_on(team.board(&ana(), &BoardAsk { stage, ..BoardAsk::default() }))?;
                let Some(first) = board.lines.first() else { return Ok(()) };
                let (task, saw) = (first.line.key.clone(), first.line.version);
                let answer = Answer {
                    task,
                    saw,
                    text: "Yes".into(),
                    drop: first.stage == Stage::Claimed,
                    answers: Vec::new(),
                };
                block_on(team.answer(&ana(), &answer)).map(drop)
            }
            // Someone writes to a key that a task may lock: in a push, or without one.
            (11, held) => {
                let key = random.key();
                let (saw, held) = (Some(random.below(20)).filter(|saw| *saw > 0), held.map(|(_, held)| held));
                let push =
                    Push { artifacts: vec![made(key.as_str(), saw, "words")], ..nothing(held.as_ref()) };
                block_on(team.push(&me, &push)).map(|pushed| {
                    self.held.extend(pushed.held.map(|held| (me, held)));
                })
            }
            (12, _) => {
                let key = random.key();
                let saw = Some(random.below(20)).filter(|saw| *saw > 0).map(Version);
                let fact = Fact::new(step as u64, Kind::Observed, Status::Proposed);
                let expected = vec![Expected { key: key.clone(), version: saw }];
                block_on(team.write(&me, vec![Write::new(key, fact)], expected)).map(drop)
            }
            // The agent changes itself or a page, and a person decides about any version.
            (13, _) => {
                let saw = Some(random.below(9)).filter(|saw| *saw > 0);
                let push = Push {
                    artifacts: vec![made(random.judged().as_str(), saw, &step.to_string())],
                    ..nothing(None)
                };
                let who = if random.below(3) == 0 { ana() } else { me };
                block_on(team.push(&who, &push)).map(drop)
            }
            (14, _) => {
                let act = if random.below(3) == 0 { Act::Refuse } else { Act::Approve };
                let saw = Version(1 + random.below(6));
                let judge = Judge {
                    key: random.judged(),
                    saw,
                    act,
                    text: "Because".into(),
                    at: None,
                    unmoved: Vec::new(),
                    place: None,
                    leave: false,
                };
                block_on(team.review(&ana(), &judge)).map(drop)
            }
            _ => {
                let minutes = i64::try_from(random.below(4)).unwrap();
                self.time.fetch_add(minutes * 60_000, Ordering::SeqCst);
                Ok(())
            }
        }
    }
}

/// Everything that ever happened, one commit after the other. Counts the claims and the finished tasks, and says whether
/// the newest version of the agent waits for a person.
fn check<S: Store>(store: &S, seed: u64) -> (usize, usize, usize, bool) {
    let keys = block_on(store.scan(None, Page::first(100_000), At::Latest)).unwrap();
    let mut all: Vec<Record> =
        block_on(store.history(&keys, At::Latest)).unwrap().into_iter().flatten().collect();
    all.sort_by_key(|record| record.commit);
    let (mut now, mut verdicts) = (BTreeMap::<Key, Task>::new(), BTreeMap::<(Key, Version), Act>::new());
    let mut newest = BTreeMap::<Key, Version>::new();
    let (mut claims, mut finished, mut kept) = (0, 0, 0);
    for commit in all.chunk_by(|a, b| a.commit == b.commit) {
        let at = commit[0].recorded_at;
        let locked = |now: &BTreeMap<Key, Task>, key: &Key| -> Vec<Key> {
            let holds = |task: &Task| matches!(&task.state, State::Claimed(claim) if at < claim.until);
            let all = now.iter().filter(|(_, task)| holds(task) && task.locks.contains(key));
            all.map(|(key, _)| key.clone()).collect()
        };
        let mut news = Vec::new();
        let of_task: Vec<&Key> = commit
            .iter()
            .filter(|one| one.key.as_str().starts_with("sys/tasks/"))
            .map(|one| &one.key)
            .collect();
        kept += usize::from(stays_in_scope(commit, &now, seed));
        for record in commit {
            if let Some(task) = Task::read(&record.fact) {
                let old = now.get(&record.key);
                let over = old.is_some_and(|old| matches!(old.state, State::Done | State::Dropped(_)));
                assert!(!over, "{seed}: {} changed after its end", record.key);
                let tries = old.map_or(0, |old| old.tries);
                if let State::Claimed(claim) = &task.state
                    && task.tries != tries
                {
                    claims += 1;
                    assert_eq!(task.tries, tries + 1, "{seed}");
                    assert!(task.tries <= 3, "{seed}");
                    let approved = |name: &str| {
                        let of_it = verdicts.iter().rev().filter(|((key, _), _)| key.as_str() == name);
                        of_it
                            .filter(|(_, act)| **act == Act::Approve)
                            .map(|((_, version), _)| *version)
                            .next()
                    };
                    assert_eq!(
                        claim.agent.as_ref().map(|agent| agent.version),
                        approved("agents/writer"),
                        "{seed}: {}",
                        record.key
                    );
                    // The newest that nobody refused.
                    let open = |name: &str| {
                        let mut all = (1..=newest.get(&key(name))?.0).rev().map(Version);
                        all.find(|one| verdicts.get(&(key(name), *one)) != Some(&Act::Refuse))
                    };
                    let scope = task.scope.as_ref().map(Key::as_str);
                    let pages = JUDGED[1..].iter().filter(|page| match **page {
                        "how-we-work" => scope.is_some(),
                        _ => scope == Some("out"),
                    });
                    let applies: Vec<_> = pages
                        .filter_map(|page| Some((*page, approved(page), open(page)?)))
                        .map(|(page, approved, open)| (page, approved.unwrap_or(open), approved.is_some()))
                        .collect();
                    let given =
                        task.applies.iter().map(|page| (page.key.as_str(), page.version, page.approved));
                    assert_eq!(given.collect::<Vec<_>>(), applies, "{seed}: {}", record.key);
                }
                assert!(task.tries >= tries || record.by.person.is_some(), "{seed}: an agent began again");
                finished += usize::from(task.state == State::Done);
                news.push((record.key.clone(), task));
            } else if record.key.as_str().starts_with('k') {
                for holder in locked(&now, &record.key) {
                    assert!(of_task.contains(&&holder), "{seed}: {} was written past {holder}", record.key);
                }
            } else if let Some(Ok(review)) = factkeep_contract::Review::read(&record.fact) {
                let about = &record.fact.rests_on[0];
                if review.act != Act::Comment {
                    verdicts.insert((about.key.clone(), about.version), review.act);
                }
            } else {
                newest.insert(record.key.clone(), record.version);
            }
        }
        now.extend(news);
        for name in ["k0", "k1", "k2"] {
            let holders = locked(&now, &key(name));
            assert!(holders.len() <= 1, "{seed}: {name} is locked by {holders:?}");
        }
    }
    let agent = all.iter().rev().find(|record| record.key.as_str() == "agents/writer");
    let waits = agent.is_some_and(|agent| !verdicts.contains_key(&(agent.key.clone(), agent.version)));
    (claims, finished, kept, waits)
}

/// Whether this commit is one of an agent that had to stay in a scope. It must have.
fn stays_in_scope(commit: &[Record], now: &BTreeMap<Key, Task>, seed: u64) -> bool {
    let (at, by) = (commit[0].recorded_at, &commit[0].by);
    let holds = |task: &Task, more: i64| {
        matches!(&task.state, State::Claimed(claim) if at.as_millis() < claim.until.as_millis() + more
            && by.agent.as_deref() == Some(&*claim.by) && by.session.as_deref() == Some(&*claim.instance))
    };
    let written: Vec<&Key> =
        commit.iter().map(|one| &one.key).filter(|key| !key.as_str().starts_with("sys/")).collect();
    // A push for a task writes the task too.
    let named = commit.iter().find_map(|one| Task::read(&one.fact).map(|task| task.scope));
    let scopes: Vec<Option<Key>> = match named.clone() {
        Some(scope) => vec![scope],
        None => now.values().filter(|task| holds(task, 0)).map(|task| task.scope.clone()).collect(),
    };
    if written.is_empty() || by.person.is_some() || scopes.is_empty() || scopes.contains(&None) {
        return false;
    }
    // The time counts at which the write was checked. Here the clock jumps by minutes, so another claim can run out
    // between that and the commit.
    let just_over = now.values().filter(|task| holds(task, 15 * 60_000) && !holds(task, 0));
    let just_over: Vec<Option<Key>> = just_over.map(|task| task.scope.clone()).collect();
    for key in written {
        let allows = |scope: &Option<Key>| scope.as_ref().is_none_or(|scope| key.is_within(scope));
        let is_in = scopes.iter().any(allows);
        let was_in = named.is_none() && just_over.iter().any(allows);
        assert!(is_in || was_in, "{seed}: {key} was written from outside {scopes:?}, {just_over:?}");
    }
    true
}

fn random_work<S: Store>(seeds: RangeInclusive<u64>, open: impl Fn(Clock, &Path) -> S) {
    let (mut claims, mut finished, mut kept) = (0, 0, 0);
    let last = *seeds.end();
    let most = last + 3 * (last + 1 - seeds.start());
    // The threads meet each time in another way, so a few rounds can miss one kind of write. Then more rounds follow, and
    // each of them has to hold as well.
    for seed in *seeds.start()..=most {
        if seed > last && claims > 100 && finished > 20 && kept > 0 {
            break;
        }
        let folder = tempfile::tempdir().unwrap();
        let time = Arc::new(AtomicI64::new("2026-03-01T09:00:00Z".parse::<Timestamp>().unwrap().as_millis()));
        let read = Arc::clone(&time);
        let clock: Clock = Arc::new(move || Timestamp::from_millis(read.load(Ordering::SeqCst)).unwrap());
        let inner = Arc::new(open(Arc::clone(&clock), folder.path()));
        let faulty =
            Faulty { inner: Arc::clone(&inner), random: AtomicU64::new(seed), on: AtomicBool::new(true) };
        let store = Arc::new(faulty);
        let teams: Vec<_> = (0..4).map(|_| Team::new(Arc::clone(&store), Arc::clone(&clock))).collect();
        std::thread::scope(|scope| {
            for number in 0..THREADS {
                let random = Random(seed * 1_000 + number as u64 + 7);
                let mut caller = Caller { teams: &teams, time: &time, number, random, held: Vec::new() };
                scope.spawn(move || {
                    for step in 0..STEPS {
                        // A refusal is as good as a success here. Only the history counts.
                        if let Err(Error::Busy) = caller.step(step) {
                            panic!("{seed}: a caller never got on");
                        }
                    }
                });
            }
        });
        store.on.store(false, Ordering::SeqCst);
        let counts = check(&*inner, seed);
        claims += counts.0;
        finished += counts.1;
        kept += counts.2;
        // An index that followed all of it shows the same as one that reads it now.
        let ask = BoardAsk { limit: Some(200), names: true, ..BoardAsk::default() };
        let fresh = Team::new(Arc::clone(&store), Arc::clone(&clock));
        let shown = |team: &Team<Faulty<S>>| {
            let me = who("agents/writer", Role::Work, "i0-0");
            let (board, inbox) = (block_on(team.board(&ana(), &ask)), block_on(team.inbox(&ana())));
            (
                board.unwrap(),
                inbox.unwrap(),
                block_on(team.inbox(&me)).unwrap(),
                block_on(team.outbox(&me)).unwrap(),
            )
        };
        let truth = shown(&fresh);
        let person = truth.1.person.as_ref().unwrap();
        let waits = person.artifacts.iter().any(|artifact| artifact.key.as_str() == "agents/writer");
        assert!(waits == counts.3 || person.artifacts_total > person.artifacts.len(), "{seed}: {waits}");
        for team in &teams {
            assert_eq!(shown(team), truth, "{seed}");
        }
    }
    let happened = format!("{claims} claims, {finished} finished, {kept} writes in a scope");
    assert!(claims > 100 && finished > 20 && kept > 0, "too little happened: {happened}");
}

#[test]
fn over_a_store_in_memory() {
    random_work(1..=20, |clock, _| MemoryStore::new(clock));
}

#[test]
fn over_a_file() {
    random_work(100..=103, |clock, folder| SqliteStore::open(&folder.join("facts.db"), clock).unwrap());
}

#[test]
#[ignore = "the same with many more numbers, for a change to who holds what"]
fn for_longer() {
    random_work(1_000..=1_400, |clock, _| MemoryStore::new(clock));
}
