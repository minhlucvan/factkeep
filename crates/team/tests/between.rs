//! Someone else acts just before a call to the store: the first call, then the second, and so on to the last. So
//! each moment in which two callers can meet is tried, and none is left to luck.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use common::{World, agent, block_on, done, in_memory, key, made, new, nothing, who};
use factkeep_app::{Facts, Fields};
use factkeep_contract::{
    At, Author, Changed, CommitId, Committed, Expected, Fact, Key, Kind, Page, Record, State, Status, Store,
    StoreError, Write,
};
use factkeep_store_memory::MemoryStore;
use factkeep_team::shapes::{Assign, ClaimAsk, Made, NewTask, Push, Role, Who};
use factkeep_team::{Error, Team};
use serde_json::json;

type Act = Box<dyn FnOnce() + Send>;

/// A store that lets someone else act before one of its calls.
struct Between {
    store: Arc<MemoryStore>,
    act: Mutex<Option<(usize, Act)>>,
}

impl Between {
    fn call(&self) {
        let mut act = self.act.lock().unwrap();
        match act.take() {
            Some((0, now)) => {
                drop(act);
                now();
            }
            Some((left, later)) => *act = Some((left - 1, later)),
            None => {}
        }
    }
}

impl Store for Between {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.call();
        self.store.get_many(keys, at).await
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.call();
        self.store.history(keys, at).await
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.call();
        self.store.scan(scope, page, at).await
    }

    async fn commit(
        &self,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        by: Author,
    ) -> Result<Committed, StoreError> {
        self.call();
        self.store.commit(writes, expected, by).await
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        self.call();
        self.store.changed(after, limit).await
    }
}

/// Prepares a world, lets the other act before each call of the first in turn, and checks how each round ended.
fn at_every_call<P>(
    prepare: impl Fn(&World<MemoryStore>) -> P,
    first: impl Fn(&Team<Between>, &P),
    other: impl Fn(&World<MemoryStore>, &P) + Clone + Send + 'static,
    check: impl Fn(&World<MemoryStore>, &P),
) where
    P: Clone + Send + 'static,
{
    for call in 0.. {
        let world = Arc::new(in_memory());
        let prepared = prepare(&world);
        let act: Act = Box::new({
            let (world, prepared, other) = (Arc::clone(&world), prepared.clone(), other.clone());
            move || other(&world, &prepared)
        });
        let between = Between { store: Arc::clone(&world.store), act: Mutex::new(Some((call, act))) };
        let between = Arc::new(between);
        first(&Team::new(Arc::clone(&between), Arc::clone(&world.clock)), &prepared);
        if between.act.lock().unwrap().is_some() {
            assert!(call >= 2, "the other one was hardly ever in between");
            return;
        }
        check(&world, &prepared);
    }
}

fn two() -> Who {
    who("agents/writer", Role::Work, "two")
}

fn locked(name: &str) -> NewTask {
    NewTask { locks: vec![key("book")], ..new(name) }
}

fn held(world: &World<MemoryStore>, tasks: &[Key]) -> usize {
    tasks.iter().filter(|task| matches!(world.state(task), State::Claimed(_))).count()
}

/// Scenario: agent-tasks: Two tasks lock one key
#[test]
fn both_want_the_lock() {
    at_every_call(
        |world| world.assign(vec![locked("a"), locked("b")]),
        |team, _| drop(block_on(team.claim(&agent("writer"), &ClaimAsk::default())).unwrap()),
        |world, tasks| drop(world.claim_named(&two(), &tasks[1])),
        |world, tasks| assert_eq!(held(world, tasks), 1),
    );
}

/// Scenario: agent-tasks: Someone else had the lock meanwhile
#[test]
fn a_late_push_meets_a_new_lock() {
    at_every_call(
        |world| {
            let tasks = world.assign(vec![locked("a"), locked("b")]);
            let held = world.claim_named(&agent("writer"), &tasks[0]).unwrap().held;
            world.later(31);
            (tasks, held)
        },
        |team, (_, held)| {
            let pushed = block_on(team.push(&agent("writer"), &done(held)));
            assert!(matches!(pushed, Ok(_) | Err(Error::Lost { .. })), "{pushed:?}");
        },
        |world, (tasks, _)| drop(world.claim_named(&two(), &tasks[1]).unwrap()),
        |world, (tasks, _)| assert_ne!(world.state(&tasks[0]), State::Done),
    );
}

/// Scenario: agent-tasks: Two artifacts moved
#[test]
fn an_unchanged_artifact_moves_meanwhile() {
    let report = |saw, text: &str| Push { artifacts: vec![made("report", saw, text)], ..nothing(None) };
    at_every_call(
        move |world| {
            world.assign(vec![new("only")]);
            let held = world.claim(&agent("writer")).unwrap().held;
            world
                .push(&agent("writer"), &Push { held: Some(held), ..report(None, "one") })
                .unwrap()
                .held
                .unwrap()
        },
        move |team, held| {
            let push = Push { held: Some(held.clone()), done: true, ..report(Some(1), "one") };
            let pushed = block_on(team.push(&agent("writer"), &push));
            assert!(matches!(pushed, Ok(_) | Err(Error::Conflict(_))), "{pushed:?}");
        },
        move |world, _| drop(world.push(&two(), &report(Some(1), "two")).unwrap()),
        |world, held| assert_ne!(world.state(&held.task), State::Done, "it would end with an old artifact"),
    );
}

/// Scenario: agent-tasks: Many instances want one task
#[test]
fn both_want_the_task() {
    at_every_call(
        |world| world.assign(vec![new("only")]),
        |team, _| drop(block_on(team.claim(&agent("writer"), &ClaimAsk::default())).unwrap()),
        |world, _| drop(world.claim(&two())),
        |world, tasks| {
            assert_eq!(held(world, tasks), 1);
            assert_eq!(world.task(&tasks[0]).tries, 1);
        },
    );
}

/// Scenario: agent-tasks: An instance stops in the middle
#[test]
fn a_late_push_meets_a_new_claim() {
    at_every_call(
        |world| {
            world.assign(vec![NewTask { locks: vec![key("book")], ..new("only") }]);
            let claimed = world.claim(&agent("writer")).unwrap();
            world.later(31);
            claimed
        },
        |team, claimed| {
            let push = Push { artifacts: vec![made("report", None, "late")], ..done(&claimed.held) };
            let pushed = block_on(team.push(&agent("writer"), &push));
            assert!(matches!(pushed, Ok(_) | Err(Error::Lost { .. })), "{pushed:?}");
        },
        |world, _| drop(world.claim(&two())),
        |world, claimed| {
            let finished = world.state(&claimed.held.task) == State::Done;
            assert_eq!(finished, world.get("report").is_some(), "all of the push, or nothing");
        },
    );
}

/// Scenario: agent-tasks: The same reason comes twice
#[test]
fn both_have_one_reason() {
    let because = |name: &str| NewTask { reason: Some("The price list is old".into()), ..new(name) };
    at_every_call(
        |_| (),
        move |team, ()| {
            let ask = Assign { tasks: vec![because("a")], from: None };
            block_on(team.assign(&agent("writer"), &ask)).unwrap();
        },
        move |world, ()| drop(world.assign(vec![because("b")])),
        |world, ()| {
            let all = block_on(world.store.scan(
                Some(&key("sys/tasks")),
                Page { after: None, limit: 9 },
                At::Latest,
            ))
            .unwrap();
            assert_eq!(all.len(), 1);
            assert_eq!(world.get(all[0].as_str()).unwrap().version.0, 1);
        },
    );
}

/// Scenario: agent-tasks: Two artifacts moved
#[test]
fn the_artifact_moves_meanwhile() {
    at_every_call(
        |world| {
            world
                .push(&two(), &Push { artifacts: vec![made("report", None, "one")], ..nothing(None) })
                .unwrap();
        },
        |team, ()| {
            let push = Push { artifacts: vec![made("report", Some(1), "mine")], ..nothing(None) };
            let pushed = block_on(team.push(&agent("writer"), &push));
            assert!(matches!(pushed, Ok(_) | Err(Error::Conflict(_))), "{pushed:?}");
        },
        |world, ()| {
            let push = Push { artifacts: vec![made("report", Some(1), "theirs")], ..nothing(None) };
            world.push(&two(), &push).unwrap();
        },
        |world, ()| {
            let now = world.get("report").unwrap();
            assert_eq!((now.version.0, &now.fact.value), (2, &made("report", None, "theirs").artifact));
        },
    );
}

/// Scenario: agent-tasks: Someone writes past a lock
#[test]
fn a_lock_comes_while_someone_writes() {
    let price = || {
        let fact = Fact::new(1, Kind::Observed, Status::Proposed);
        (vec![Write { key: key("book"), fact }], vec![Expected { key: key("book"), version: None }])
    };
    for plain in [true, false] {
        at_every_call(
            |world| world.assign(vec![locked("a")]).remove(0),
            move |team, _| {
                let me = agent("writer");
                let wrote = if plain {
                    let (writes, expected) = price();
                    block_on(team.write(&me, writes, expected)).map(drop)
                } else {
                    let push = Push { artifacts: vec![made("book", None, "past")], ..nothing(None) };
                    block_on(team.push(&me, &push)).map(drop)
                };
                assert!(matches!(wrote, Ok(()) | Err(Error::Locked { .. })), "{wrote:?}");
            },
            |world, _| drop(world.claim(&two()).unwrap()),
            |world, task| {
                let claimed = world.get(task.as_str()).unwrap().commit;
                let book = world.get("book").map(|record| record.commit);
                assert!(book.is_none_or(|book| book < claimed), "{book:?} was written after {claimed:?}");
            },
        );
    }
}

/// Scenario: agent-tasks: A person takes an approval back
#[test]
fn a_person_refuses_while_the_agent_claims() {
    at_every_call(
        |world| {
            for (saw, text) in [(None, "one"), (Some(1), "two")] {
                let push = Push { artifacts: vec![made("agents/writer", saw, text)], ..nothing(None) };
                world.push(&two(), &push).unwrap();
            }
            world.judge("agents/writer", 1, factkeep_contract::Act::Approve);
            world.judge("agents/writer", 2, factkeep_contract::Act::Approve);
            world.assign(vec![new("only")]).remove(0)
        },
        |team, _| drop(block_on(team.claim(&agent("writer"), &ClaimAsk::default())).unwrap().unwrap()),
        |world, _| world.judge("agents/writer", 2, factkeep_contract::Act::Refuse),
        |world, task| {
            let State::Claimed(claim) = world.state(task) else { panic!("not claimed") };
            let claimed = world.get(task.as_str()).unwrap().commit;
            let refused = world.get("sys/reviews/agents/writer/decision").unwrap().commit;
            let expected = if refused < claimed { 1 } else { 2 };
            assert_eq!(claim.agent.unwrap().version.0, expected);
        },
    );
}

/// Scenario: playbooks: Another agent works in the same scope
#[test]
fn a_person_refuses_a_playbook_while_the_agent_claims() {
    const HERE: &str = "playbooks/look-twice";
    at_every_call(
        |world| {
            let parts =
                json!({"title": "Look", "when": "Always", "do": "Twice", "why": "So", "ends_if": "Never"});
            let book = Made { key: key(HERE), saw: None, artifact: json!({"_playbook": parts}) };
            world.push(&two(), &Push { artifacts: vec![book], ..nothing(None) }).unwrap();
            world.judge(HERE, 1, factkeep_contract::Act::Approve);
            world.assign(vec![new("only")]).remove(0)
        },
        |team, _| drop(block_on(team.claim(&agent("reader"), &ClaimAsk::default())).unwrap().unwrap()),
        |world, _| world.judge(HERE, 1, factkeep_contract::Act::Refuse),
        |world, task| {
            let claimed = world.get(task.as_str()).unwrap().commit;
            let refused = world.get(&format!("sys/reviews/{HERE}/decision")).unwrap().commit;
            let given = world.task(task).playbooks.given.len();
            assert_eq!(given, usize::from(claimed < refused), "it was refused before the claim");
        },
    );
}

/// Scenario: agent-tasks: Someone changes a fact without the team
#[test]
fn a_lock_is_taken_while_someone_writes_without_the_team() {
    let locked = NewTask { locks: vec![key("book")], ..new("t") };
    for call in 0..20 {
        let world = Arc::new(in_memory());
        let task = world.assign(vec![locked.clone()]).remove(0);
        let other = Arc::clone(&world);
        let act: Act = Box::new(move || drop(other.claim(&two()).unwrap()));
        let between = Between { store: Arc::clone(&world.store), act: Mutex::new(Some((call, act))) };
        let facts = Facts::new(between, Arc::clone(&world.clock));
        let set = Fields { value: Some(json!(1)), kind: Some(Kind::Asserted), ..Fields::default() };
        let wrote = block_on(facts.add(key("book"), set, false));
        if let State::Claimed(_) = world.state(&task) {
            let claimed = world.get(task.as_str()).unwrap().commit;
            assert!(world.get("book").is_none_or(|book| book.commit < claimed), "call {call}");
            let refused = wrote.err().map(|error| error.report().code);
            assert_eq!(refused, world.get("book").is_none().then_some("locked"), "call {call}");
        } else {
            wrote.unwrap();
            assert!(call >= 2, "the lock was never looked at");
            return;
        }
    }
    panic!("it never ended");
}

/// Someone else writes during each reading, so the store is never still.
struct Busy {
    store: MemoryStore,
    readings: AtomicU64,
}

impl Store for Busy {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.store.get_many(keys, at).await
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.store.history(keys, at).await
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.store.scan(scope, page, at).await
    }

    async fn commit(
        &self,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        by: Author,
    ) -> Result<Committed, StoreError> {
        self.store.commit(writes, expected, by).await
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        let news = self.store.changed(after, limit.min(2)).await;
        let reading = self.readings.fetch_add(1, Ordering::SeqCst);
        assert!(reading < 1_000, "it reads without an end");
        let notes = [0, 1].map(|n| key(&format!("notes/{reading}/{n}")));
        for key in notes {
            let fact = Fact::new(json!(1), Kind::Asserted, Status::Supported);
            let expected = vec![Expected { key: key.clone(), version: None }];
            self.store.commit(vec![Write { key, fact }], expected, Author::default()).await.unwrap();
        }
        news
    }
}

/// Scenario: agent-tasks: Another program works on the same store
#[test]
fn others_never_stop_writing() {
    let world = in_memory();
    let store = Busy { store: MemoryStore::new(Arc::clone(&world.clock)), readings: AtomicU64::new(0) };
    let team = Team::new(Arc::new(store), Arc::clone(&world.clock));
    let tasks = ["a", "b", "c"].map(new).to_vec();
    block_on(team.assign(&common::ana(), &Assign { tasks, from: None })).unwrap();
    assert_eq!(block_on(team.inbox(&agent("writer"))).unwrap().ready_total, 3);
}

fn plain(name: &str) -> (Vec<Write>, Vec<Expected>) {
    let fact = Fact::new(1, Kind::Observed, Status::Proposed);
    (vec![Write { key: key(name), fact }], vec![Expected { key: key(name), version: None }])
}

/// The claim that allows a write ends while the write is on its way: that of a task in the same scope, or of one
/// without a scope. It must not get in after that, whichever way it takes.
///
/// Scenario: agent-tasks: An agent leaves out its claim
#[test]
fn a_claim_ends_while_its_agent_writes() {
    let me = || agent("writer");
    for (scope, plain_write) in
        [(Some("reports"), true), (Some("reports"), false), (None, true), (None, false)]
    {
        at_every_call(
            move |world| {
                let of = |name: &str, scope: Option<&str>| NewTask { scope: scope.map(key), ..new(name) };
                let tasks = world.assign(vec![of("a", Some("prices")), of("b", scope)]);
                world.claim_named(&me(), &tasks[0]).unwrap();
                (tasks[1].clone(), world.claim_named(&me(), &tasks[1]).unwrap().held)
            },
            move |team, _| {
                let wrote = if plain_write {
                    let (writes, expected) = plain("reports/may");
                    block_on(team.write(&me(), writes, expected)).map(drop)
                } else {
                    let push = Push { artifacts: vec![made("reports/may", None, "May")], ..nothing(None) };
                    block_on(team.push(&me(), &push)).map(drop)
                };
                let refused = wrote.err().map(|error| error.report().code);
                assert!(refused.is_none_or(|code| code == "outside_scope"), "{refused:?}");
            },
            move |world, (_, held)| drop(world.push(&me(), &done(held)).unwrap()),
            |world, (task, _)| {
                let over = world.get(task.as_str()).unwrap().commit;
                let written = world.get("reports/may").map(|record| record.commit);
                assert!(written.is_none_or(|written| written < over), "{written:?} came after {over:?}");
            },
        );
    }
}

/// The same for a store without a server.
///
/// Scenario: agent-tasks: An agent leaves out its claim
#[test]
fn a_claim_ends_while_its_agent_writes_without_the_team() {
    for call in 0..20 {
        let world = Arc::new(in_memory());
        let of = |name: &str, scope: &str| NewTask { scope: Some(key(scope)), ..new(name) };
        let tasks = world.assign(vec![of("a", "prices"), of("b", "reports")]);
        let me = agent("writer");
        world.claim_named(&me, &tasks[0]).unwrap();
        let held = world.claim_named(&me, &tasks[1]).unwrap().held;
        let other = Arc::clone(&world);
        let who = me.clone();
        let act: Act = Box::new(move || drop(other.push(&who, &done(&held)).unwrap()));
        let between = Between { store: Arc::clone(&world.store), act: Mutex::new(Some((call, act))) };
        let by = Author { agent: Some("writer".into()), ..Author::default() };
        let facts = Facts::new(between, Arc::clone(&world.clock)).by(by).in_scope_of(me.instance.clone());
        let set = Fields { value: Some(json!(1)), kind: Some(Kind::Asserted), ..Fields::default() };
        let wrote = block_on(facts.add(key("reports/may"), set, false));
        let written = world.get("reports/may").map(|record| record.commit);
        if world.state(&tasks[1]) == State::Done {
            let over = world.get(tasks[1].as_str()).unwrap().commit;
            assert!(written.is_none_or(|written| written < over), "call {call}");
            let refused = wrote.err().map(|error| error.report().code);
            assert_eq!(refused, written.is_none().then_some("outside_scope"), "call {call}");
        } else {
            wrote.unwrap();
            assert!(call >= 2, "the claims were never looked at");
            return;
        }
    }
    panic!("the write never ended");
}
