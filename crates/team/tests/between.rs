//! Someone else acts just before a call to the store: the first call, then the second, and so on to the last. So
//! each moment in which two callers can meet is tried, and none is left to luck.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use common::{World, agent, block_on, done, in_memory, key, made, new, nothing, who};
use factkeep_app::{Facts, Fields};
use factkeep_contract::{
    Act as Judged, At, Author, Changed, Commit, CommitId, Committed, Dependency, Expected, Fact, FactId, Key,
    Kind, Page, Record, Review, Ruling, Stands, State, Status, Store, StoreError, Version, Write, views_of,
};
use factkeep_store_memory::MemoryStore;
use factkeep_team::shapes::{
    Around, Assign, ClaimAsk, DecideSteps, Decided, Edit, EditedPage, Follow, Followed, Held, Judge, Made,
    NewTask, PlaceResult, Push, Query, ReadSteps, Role, RunIs, SendBack, SetMember, Sign, Signed, Skip,
    Start, Started, Stop, Verdict, Who,
};
use factkeep_team::{Error, Someone, Team};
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

    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        self.call();
        self.store.apply(commit).await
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
        first(&with_files(&between, &world), &prepared);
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

/// Scenario: artifacts: Someone changed the page meanwhile
#[test]
fn an_edit_never_goes_over_a_newer_version() {
    let edit = |old: &str, new: &str| {
        let edits = vec![Edit { old: old.into(), new: new.into() }.into()];
        Push { edits: vec![EditedPage { key: key("report"), saw: Version(1), edits }], ..nothing(None) }
    };
    at_every_call(
        |world| {
            let whole = Push { artifacts: vec![made("report", None, "one two")], ..nothing(None) };
            drop(world.push(&agent("writer"), &whole).unwrap());
        },
        move |team, ()| {
            let pushed = block_on(team.push(&agent("writer"), &edit("two", "2")));
            assert!(matches!(pushed, Ok(_) | Err(Error::Conflict(_))), "{pushed:?}");
        },
        move |world, ()| drop(world.push(&two(), &edit("one", "1"))),
        |world, ()| {
            let record = world.get("report").unwrap();
            let words = &record.fact.value["_artifact"]["body"]["markdown"];
            assert_eq!(record.version, Version(2), "only one of both can have read the newest");
            assert!(*words == json!("1 two") || *words == json!("one 2"), "{words}");
        },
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
            let all =
                block_on(world.store.scan(Some(&key("sys/tasks")), Page::first(9), At::Latest)).unwrap();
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
        (vec![Write::new(key("book"), fact)], vec![Expected { key: key("book"), version: None }])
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

/// Scenario: tips: Another agent works in the same scope
#[test]
fn a_person_refuses_a_tip_while_the_agent_claims() {
    const HERE: &str = "tips/look-twice";
    at_every_call(
        |world| {
            let parts =
                json!({"title": "Look", "when": "Always", "do": "Twice", "why": "So", "ends_if": "Never"});
            let book = Made { key: key(HERE), saw: None, artifact: json!({"_tip": parts}) };
            world.push(&two(), &Push { artifacts: vec![book], ..nothing(None) }).unwrap();
            world.judge(HERE, 1, factkeep_contract::Act::Approve);
            world.assign(vec![new("only")]).remove(0)
        },
        |team, _| drop(block_on(team.claim(&agent("reader"), &ClaimAsk::default())).unwrap().unwrap()),
        |world, _| world.judge(HERE, 1, factkeep_contract::Act::Refuse),
        |world, task| {
            let claimed = world.get(task.as_str()).unwrap().commit;
            let refused = world.get(&format!("sys/reviews/{HERE}/decision")).unwrap().commit;
            let given = world.task(task).tips.given.len();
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

    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        self.store.apply(commit).await
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        let news = self.store.changed(after, limit.min(2)).await;
        let reading = self.readings.fetch_add(1, Ordering::SeqCst);
        assert!(reading < 1_000, "it reads without an end");
        let notes = [0, 1].map(|n| key(&format!("notes/{reading}/{n}")));
        for key in notes {
            let fact = Fact::new(json!(1), Kind::Asserted, Status::Supported);
            let expected = vec![Expected { key: key.clone(), version: None }];
            self.store.commit(vec![Write::new(key, fact)], expected, Author::default()).await.unwrap();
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
    (vec![Write::new(key(name), fact)], vec![Expected { key: key(name), version: None }])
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

const BOOK: &str = r#"
title = "Write a text"
when = "Always"
owner = "people/ana"
[works_on]
offer = "The text"
[[steps]]
name = "write"
title = "Write"
done_when = "It is there"
gives = ["offer"]
needs_yes = true
[[steps]]
name = "send"
title = "Send"
done_when = "They have it"
after = ["write"]
[[steps]]
name = "judge"
title = "Judge"
done_when = "It was read"
not_by = ["write"]
"#;

/// A run of the playbook above, and the claim of the step `write`, which gave version 1 and has not ended.
#[derive(Clone)]
struct Begun {
    run: Started,
    held: Held,
}

impl Begun {
    fn state(&self, world: &World<MemoryStore>, step: &str) -> State {
        world.state(&self.run.tasks[step])
    }

    fn end(&self) -> Push {
        done(&self.held)
    }
}

const SALES: &str = r#"
name = "sales"
version = "0.1.0"
protocol = 1
[tools.lines]
about = "The sales of a month"
run = ["python3", "lines.py"]
"#;

/// The same team with two files: `aa…` is the playbook, and `bb…` the bundle.
fn with_files<S: Store>(store: &Arc<S>, world: &World<MemoryStore>) -> Team<S> {
    let book = |sha256: &str| if sha256.starts_with('a') { BOOK } else { SALES }.as_bytes().to_vec();
    let read = move |sha256: &str| common::kept(sha256).or_else(|_| Ok(book(sha256)));
    let keep = |bytes: &[u8]| {
        common::folder("", &[("a", std::str::from_utf8(bytes).unwrap())]);
        Ok(())
    };
    Team::new(Arc::clone(store), Arc::clone(&world.clock)).with_reader(read).with_keeper(keep)
}

fn started(world: &World<MemoryStore>) -> Started {
    proposed(world);
    world.judge("playbooks/write", 1, Judged::Approve);
    start(&with_files(&world.store, world)).unwrap()
}

fn start(team: &Team<impl Store>) -> Result<Started, Error> {
    let works_on = BTreeMap::from([("offer".into(), key("shop/offer"))]);
    let start = Start { playbook: key("write"), scope: key("shop"), works_on, why: String::new() };
    block_on(team.start(&common::ana(), &start))
}

fn proposed(world: &World<MemoryStore>) {
    let team = with_files(&world.store, world);
    let file = json!({"playbook.toml": {"sha256": "a".repeat(64), "size": BOOK.len()}});
    let artifact = json!({"_artifact": {"title": "Write", "body": {"folder": file}}});
    let book = Made { key: key("playbooks/write"), saw: None, artifact };
    block_on(team.push(&two(), &Push { artifacts: vec![book], ..nothing(None) })).unwrap();
}

fn begun(world: &World<MemoryStore>) -> Begun {
    let run = started(world);
    let held = world.claim_named(&two(), &run.tasks["write"]).unwrap().held;
    let push = Push { artifacts: vec![made("shop/offer", None, "Tea")], ..nothing(Some(&held)) };
    let held = world.push(&two(), &push).unwrap().held.unwrap();
    Begun { run, held }
}

/// The same after the step ended and a person said yes.
fn passed(world: &World<MemoryStore>) -> Begun {
    let begun = begun(world);
    world.push(&two(), &begun.end()).unwrap();
    world.judge("shop/offer", 1, Judged::Approve);
    begun
}

fn no(team: &Team<impl Store>) {
    says(team, &common::at("shop/offer", 1), Judged::Refuse, None).unwrap();
}

fn says(
    team: &Team<impl Store>,
    about: &Dependency,
    act: Judged,
    place: Option<&str>,
) -> Result<Decided, Error> {
    let judge = Judge {
        key: about.key.clone(),
        saw: about.version,
        act,
        text: if act == Judged::Refuse { "Too short".into() } else { String::new() },
        at: None,
        unmoved: Vec::new(),
        place: place.map(key),
        leave: false,
    };
    block_on(team.review(&common::ana(), &judge))
}

fn stop(team: &Team<impl Store>, begun: &Begun) {
    let stop = Stop { run: begun.run.run.clone(), why: "Enough".into() };
    block_on(team.stop(&common::ana(), &stop)).unwrap();
}

fn claims(team: &Team<impl Store>, who: &Who, task: &Key) {
    let claimed = block_on(team.claim(who, &ClaimAsk { task: Some(task.clone()), ..ClaimAsk::default() }));
    assert!(matches!(claimed, Ok(Some(_)) | Err(Error::NotReady { .. })), "{claimed:?}");
}

fn ends(team: &Team<impl Store>, begun: &Begun) {
    let pushed = block_on(team.push(&two(), &begun.end()));
    assert!(matches!(pushed, Ok(_) | Err(Error::Invalid(_) | Error::Lost { .. })), "{pushed:?}");
}

/// A person decides about the value while an agent writes it again. Whoever comes first, no mandate accepts what they
/// decided about before it.
#[test]
fn a_decision_and_a_mandate_never_cross() {
    const TEA: &str = "shop/market/tea";
    let write = |world: &World<MemoryStore>, name: &str, value: serde_json::Value| {
        let fact = Fact::new(value, Kind::Asserted, Status::Proposed);
        let expected = vec![Expected { key: key(name), version: None }];
        block_on(world.team.write(&agent("writer"), vec![Write::new(key(name), fact)], expected)).unwrap();
    };
    let terms = |checks: serde_json::Value| {
        common::mandate(&json!({
            "covers": {"scope": "shop/market", "from": ["agents"]}, "until": "2026-03-20", "check": checks,
        }))
    };
    let agrees = json!([{"rule": "agrees-with", "scope": "shop/supplier", "percent": 2}]);
    let cases = [
        (TEA, Judged::Refuse, json!([])),
        (TEA, Judged::Approve, json!([])),
        // The fact that it is compared with.
        ("shop/supplier/tea", Judged::Refuse, agrees),
    ];
    for (about, act, checks) in cases {
        at_every_call(
            |world| {
                write(world, "mandates/tea", terms(checks.clone()));
                world.judge("mandates/tea", 1, Judged::Approve);
                let fact = Fact::new(json!(4), Kind::Asserted, Status::Proposed);
                let of_another = vec![Expected { key: key("shop/supplier/tea"), version: None }];
                let supplier = vec![Write::new(key("shop/supplier/tea"), fact)];
                block_on(world.team.write(&agent("reader"), supplier, of_another)).unwrap();
                write(world, TEA, json!(4));
            },
            |team, ()| {
                let mut again = Fact::new(json!(4), Kind::Asserted, Status::Proposed);
                again.text = "I still think so".into();
                let expected = vec![Expected { key: key(TEA), version: Some(Version(1)) }];
                block_on(team.write(&agent("writer"), vec![Write::new(key(TEA), again)], expected)).unwrap();
            },
            move |world, ()| {
                // Too late, the version that they saw is not the newest any more.
                drop(says(&world.team, &Dependency::new(key(about), Version(1)), act, None));
            },
            |world, ()| {
                let ruling = world.get(&format!("sys/reviews/{TEA}/ruling")).unwrap();
                assert_eq!(
                    ruling.fact.rests_on[0].version,
                    Version(2),
                    "a mandate was asked about the new one"
                );
                let decided = world.get(&format!("sys/reviews/{about}/decision"));
                let is_before = decided.is_some_and(|decided| decided.commit < ruling.commit);
                let accepted = Ruling::read(&ruling.fact).unwrap().accepted;
                assert_eq!(accepted, !is_before, "{about} {act:?}: {:?}", ruling.fact.value);
            },
        );
    }
}

/// A person says yes to an inner mandate while an agent writes what it would hold. Whoever comes first, the outer one does
/// not decide alone after that yes.
#[test]
fn a_yes_to_an_inner_mandate_is_not_missed() {
    let write = |world: &World<MemoryStore>, name: &str, terms: &serde_json::Value| {
        let fact = Fact::new(common::mandate(terms), Kind::Asserted, Status::Proposed);
        let expected = vec![Expected { key: key(name), version: None }];
        block_on(world.team.write(&agent("writer"), vec![Write::new(key(name), fact)], expected)).unwrap();
    };
    at_every_call(
        |world| {
            let covers = json!({"scope": "shop", "from": ["agents"]});
            write(world, "mandates/all", &json!({"covers": covers, "until": "2026-03-20"}));
            world.judge("mandates/all", 1, Judged::Approve);
            let only_five = json!([{"rule": "one-of", "values": [5]}]);
            let inner = json!({"covers": covers, "until": "2026-03-20", "check": only_five});
            write(world, "mandates/all/tea", &inner);
        },
        |team, ()| {
            let fact = Fact::new(json!(4), Kind::Asserted, Status::Proposed);
            let expected = vec![Expected { key: key("shop/tea"), version: None }];
            block_on(team.write(&agent("writer"), vec![Write::new(key("shop/tea"), fact)], expected))
                .unwrap();
        },
        |world, ()| world.judge("mandates/all/tea", 1, Judged::Approve),
        |world, ()| {
            let ruling = world.get("sys/reviews/shop/tea/ruling").unwrap();
            let yes = world.get("sys/reviews/mandates/all/tea/decision").unwrap();
            let accepted = Ruling::read(&ruling.fact).unwrap().accepted;
            assert_eq!(accepted, ruling.commit < yes.commit, "{:?}", ruling.fact.value);
        },
    );
}

/// A person says no to a version while somebody changes a limit on it. Whoever comes first, nothing is made of a version
/// after its no.
#[test]
fn a_change_and_a_no_never_cross() {
    const ONE: &str = "mandates/tea";
    let put = |world: &World<MemoryStore>, saw: Option<u64>, per_day: u32| {
        let terms = json!({"covers": {"from": ["agents"]}, "until": "2026-03-20", "per_day": per_day});
        let fact = Fact::new(common::mandate(&terms), Kind::Asserted, Status::Proposed);
        let expected = vec![Expected { key: key(ONE), version: saw.map(Version) }];
        block_on(world.team.write(&agent("writer"), vec![Write::new(key(ONE), fact)], expected)).unwrap();
    };
    // The no to one that waits, and to the approved one, after which nothing stands.
    for saw in [2, 1] {
        at_every_call(
            |world| {
                put(world, None, 5);
                world.judge(ONE, 1, Judged::Approve);
                if saw == 2 {
                    put(world, Some(1), 50);
                }
            },
            |team, ()| {
                let ask = json!({"mandate": ONE, "saw": saw, "sample": 7});
                let changed =
                    block_on(team.change_mandate(&common::ana(), &serde_json::from_value(ask).unwrap()));
                if let Err(refused) = changed {
                    assert_eq!(refused.report().code, "conflict", "{refused}");
                }
            },
            move |world, ()| {
                // Too late, the version that they saw is not the newest any more.
                drop(says(&world.team, &common::at(ONE, saw), Judged::Refuse, None));
            },
            move |world, ()| {
                let newest = world.get(ONE).unwrap();
                let said = world.get(&format!("sys/reviews/{ONE}/decision")).unwrap();
                let is_refused = said.fact.rests_on[0].version == Version(saw)
                    && factkeep_contract::Review::read(&said.fact).unwrap().unwrap().act == Judged::Refuse;
                assert!(newest.version.0 == saw || !is_refused || newest.commit < said.commit, "{saw}");
                assert!(newest.version.0 > saw || is_refused, "one of both came through");
            },
        );
    }
}

/// Scenario: runs: The no comes late
#[test]
fn a_no_and_the_next_claim_never_cross() {
    let check = |world: &World<MemoryStore>, begun: &Begun| {
        let opened = begun.state(world, "write") != State::Done;
        let next = matches!(begun.state(world, "send"), State::Claimed(_));
        assert!(opened != next, "either the step is open again, or the next one has begun");
    };
    at_every_call(
        passed,
        |team, _| no(team),
        |world, begun| claims(&world.team, &agent("sender"), &begun.run.tasks["send"]),
        check,
    );
    at_every_call(
        passed,
        |team, begun| claims(team, &agent("sender"), &begun.run.tasks["send"]),
        |world, _| no(&world.team),
        check,
    );
}

/// Scenario: runs: A person says no
#[test]
fn a_step_never_ends_with_a_no() {
    let check = |world: &World<MemoryStore>, begun: &Begun| {
        assert_ne!(begun.state(world, "write"), State::Done, "nobody would work on it again");
    };
    at_every_call(begun, |team, _| no(team), |world, begun| ends(&world.team, begun), check);
    at_every_call(begun, ends, |world, _| no(&world.team), check);
}

/// Scenario: runs: A run is stopped
#[test]
fn nothing_goes_on_in_a_stopped_run() {
    let check = |world: &World<MemoryStore>, begun: &Begun| {
        for step in ["write", "send", "judge"] {
            let state = begun.state(world, step);
            assert!(matches!(state, State::Done | State::Dropped(_)), "{step}: {state:?}");
        }
    };
    let claim = |begun: &Begun| (agent("sender"), begun.run.tasks["send"].clone());
    at_every_call(
        passed,
        stop,
        move |world, begun| claims(&world.team, &claim(begun).0, &claim(begun).1),
        check,
    );
    at_every_call(
        passed,
        move |team, begun| claims(team, &claim(begun).0, &claim(begun).1),
        |world, begun| stop(&world.team, begun),
        check,
    );
    at_every_call(passed, |team, _| no(team), |world, begun| stop(&world.team, begun), check);
    at_every_call(passed, stop, |world, _| no(&world.team), check);
    at_every_call(begun, stop, |world, begun| ends(&world.team, begun), check);
    let all = |world: &World<MemoryStore>, begun: &Begun| {
        let page = Page::first(99);
        let all = block_on(world.store.scan(Some(&key("sys/tasks")), page, At::Latest)).unwrap();
        for task in all {
            assert!(matches!(world.state(&task), State::Done | State::Dropped(_)), "{task} goes on");
            let ended = world.get(task.as_str()).unwrap().commit;
            assert_eq!(ended, world.get(begun.run.run.as_str()).unwrap().commit, "all in one commit");
        }
    };
    let split = |team: &Team<MemoryStore>, begun: &Begun| {
        let ask = Assign { tasks: vec![new("part")], from: Some(begun.held.clone()) };
        drop(block_on(team.assign(&two(), &ask)));
    };
    at_every_call(begun, stop, move |world, begun| split(&world.team, begun), all);
    let asks = |world: &World<MemoryStore>, _: &Begun| {
        let team = with_files(&world.store, world);
        let ask = Query { tool: key("shop/plugins/sales/lines"), question: "May".into(), event: None };
        block_on(team.query(&two(), &ask)).unwrap();
    };
    let and_a_tool = |world: &World<MemoryStore>| {
        let team = with_files(&world.store, world);
        let file = |digit: &str, size| json!({"sha256": digit.repeat(64), "size": size});
        let folder = json!({"plugin.toml": file("b", SALES.len()), "lines.py": file("c", 1)});
        let artifact = json!({"_artifact": {"title": "Sales", "body": {"folder": folder}}});
        let bundle = Made { key: key("shop/plugins/sales"), saw: None, artifact };
        block_on(team.push(&two(), &Push { artifacts: vec![bundle], ..nothing(None) })).unwrap();
        world.judge("shop/plugins/sales", 1, Judged::Approve);
        begun(world)
    };
    // After the stop the question belongs to no run, so only what came before it must have ended.
    let none_left = |world: &World<MemoryStore>, begun: &Begun| {
        let page = Page::first(99);
        let all = block_on(world.store.scan(Some(&key("sys/tasks")), page, At::Latest)).unwrap();
        for key in all {
            let task = world.task(&key);
            let of_run = task.step.is_some_and(|step| step.run == begun.run.run);
            assert!(!of_run || matches!(task.state, State::Done | State::Dropped(_)), "{key} goes on");
        }
    };
    at_every_call(and_a_tool, stop, asks, none_left);
    at_every_call(
        and_a_tool,
        |team, _| {
            let ask = Query { tool: key("shop/plugins/sales/lines"), question: "May".into(), event: None };
            block_on(team.query(&two(), &ask)).unwrap();
        },
        |world, begun| stop(&world.team, begun),
        none_left,
    );
}

/// Scenario: runs: The writer wants to look back
#[test]
fn nobody_writes_and_judges_at_one_moment() {
    let check = |world: &World<MemoryStore>, run: &Started| {
        let at = |step: &str| {
            let task = &run.tasks[step];
            let claimed = matches!(world.state(task), State::Claimed(_));
            claimed.then(|| world.get(task.as_str()).unwrap().commit)
        };
        let (Some(write), Some(judge)) = (at("write"), at("judge")) else { return };
        assert!(judge < write, "whoever wrote got the step that they must not do");
    };
    at_every_call(
        started,
        |team, run| claims(team, &agent("writer"), &run.tasks["judge"]),
        |world, run| claims(&world.team, &two(), &run.tasks["write"]),
        check,
    );
}

/// Scenario: runs: No person has approved it
#[test]
fn a_playbook_is_refused_while_it_starts() {
    at_every_call(
        |world| {
            proposed(world);
            world.judge("playbooks/write", 1, Judged::Approve);
        },
        |team, ()| drop(start(team)),
        |world, ()| world.judge("playbooks/write", 1, Judged::Refuse),
        |world, ()| {
            let page = Page::first(9);
            let runs = block_on(world.store.scan(Some(&key("sys/runs")), page, At::Latest)).unwrap();
            let refused = world.get("sys/reviews/playbooks/write/decision").unwrap().commit;
            for run in runs {
                assert!(world.get(run.as_str()).unwrap().commit < refused, "it started after the no");
            }
        },
    );
}

/// Scenario: runs: A step is skipped
#[test]
fn a_no_opens_no_skipped_step() {
    let skip = |team: &Team<MemoryStore>, begun: &Begun| {
        let skip = Skip { run: begun.run.run.clone(), step: "write".into(), why: "Not now".into() };
        block_on(team.skip(&common::ana(), &skip)).unwrap();
    };
    at_every_call(
        |world| {
            let begun = begun(world);
            world.push(&two(), &begun.end()).unwrap();
            begun
        },
        |team, _| no(team),
        move |world, begun| skip(&world.team, begun),
        |world, begun| {
            let state = begun.state(world, "write");
            assert!(matches!(state, State::Done | State::Dropped(_)), "{state:?}");
        },
    );
}

/// Scenario: runs: The next step was given back
#[test]
fn a_late_end_and_a_no_never_cross() {
    let late = |world: &World<MemoryStore>| {
        let begun = passed(world);
        let held = world.claim_named(&agent("sender"), &begun.run.tasks["send"]).unwrap().held;
        world.later(31);
        (begun, held)
    };
    let end = |team: &Team<MemoryStore>, held: &Held| {
        let pushed = block_on(team.push(&agent("sender"), &done(held)));
        assert!(matches!(pushed, Ok(_) | Err(Error::Lost { .. })), "{pushed:?}");
    };
    let check = |world: &World<MemoryStore>, (begun, _): &(Begun, Held)| {
        let opened = begun.state(world, "write") != State::Done;
        assert!(opened != (begun.state(world, "send") == State::Done), "it was sent, or it is written again");
    };
    at_every_call(late, |team, _| no(team), move |world, (_, held)| end(&world.team, held), check);
    at_every_call(
        late,
        |team, (_, held)| {
            let pushed = block_on(team.push(&agent("sender"), &done(held)));
            assert!(matches!(pushed, Ok(_) | Err(Error::Lost { .. })), "{pushed:?}");
        },
        |world, _| no(&world.team),
        check,
    );
}

/// A plain task that needs a yes, and one after it. The first one gave a draft, and has ended with a yes if `is_over`.
fn given(world: &World<MemoryStore>, is_over: bool) -> (Vec<Key>, Held, Dependency) {
    let first = NewTask { needs_yes: true, ..new("write") };
    let tasks = world.assign(vec![first, common::after("send", &["write"])]);
    let claimed = world.claim_named(&two(), &tasks[0]).unwrap();
    let push = Push { artifacts: vec![made("shop/offer", None, "Buy")], ..nothing(Some(&claimed.held)) };
    let mut pushed = world.push(&two(), &push).unwrap();
    let (held, draft) = (pushed.held.unwrap(), pushed.written.remove(0));
    if is_over {
        world.push(&two(), &done(&held)).unwrap();
        says(&world.team, &draft, Judged::Approve, None).unwrap();
    }
    (tasks, held, draft)
}

/// Scenario: page-questions: Something stands there already
#[test]
fn a_draft_goes_to_one_place_and_replaces_nothing() {
    let waits = |world: &World<MemoryStore>| {
        let (tasks, held, draft) = given(world, false);
        world.push(&two(), &done(&held)).unwrap();
        (tasks, draft)
    };
    fn yes(team: &Team<impl Store>, draft: &Dependency, place: Option<&str>) {
        let said = says(team, draft, Judged::Approve, place);
        assert!(matches!(said, Ok(_) | Err(Error::Invalid(_) | Error::PlaceTaken(_))), "{said:?}");
    }
    let stands = |world: &World<MemoryStore>, name: &str| world.get(name).is_some();
    // Someone writes a page at the place.
    at_every_call(
        waits,
        |team, (_, draft)| yes(team, draft, None),
        |world, _| {
            let mine = Push { artifacts: vec![made("shop/offer", None, "Mine")], ..nothing(None) };
            world.push(&common::ana(), &mine).unwrap();
        },
        |world, (tasks, draft)| {
            let page = world.get("shop/offer").unwrap();
            assert_eq!(
                (page.version, page.fact.value),
                (Version(1), made("shop/offer", None, "Mine").artifact)
            );
            assert_eq!(
                world.task(&tasks[0]).outputs,
                std::slice::from_ref(draft),
                "nothing of the yes was written"
            );
            assert!(world.get(&format!("sys/reviews/{}/decision", draft.key)).is_none());
        },
    );
    // Another person chose another place.
    at_every_call(
        waits,
        |team, (_, draft)| yes(team, draft, None),
        |world, (_, draft)| yes(&world.team, draft, Some("shop/other")),
        move |world, _| assert!(stands(world, "shop/offer") != stands(world, "shop/other"), "it stands once"),
    );
    // Another person said no.
    at_every_call(
        waits,
        |team, (_, draft)| yes(team, draft, None),
        |world, (_, draft)| drop(says(&world.team, draft, Judged::Refuse, None)),
        move |world, (tasks, _)| {
            assert!(
                stands(world, "shop/offer") != (world.state(&tasks[0]) == State::Open),
                "one of both counts"
            );
        },
    );
}

/// Scenario: page-questions: An agent on trial makes a page
#[test]
fn a_trial_and_a_first_page_never_cross() {
    at_every_call(
        |world| {
            let task = world.assign(vec![new("write")]).remove(0);
            world.claim_named(&two(), &task).unwrap().held
        },
        |team, held| {
            let push = Push { artifacts: vec![made("shop/offer", None, "Buy")], ..nothing(Some(held)) };
            block_on(team.push(&two(), &push)).unwrap();
        },
        |world, _| {
            let trial =
                SetMember { agent: two().name, stands: Some(Stands::Trial { results: 5 }), undo: None };
            block_on(world.team.set_member(&common::ana(), &trial)).unwrap();
        },
        |world, held| {
            // The trial was there before the page, in each round.
            assert!(world.get("shop/offer").is_none(), "a page of an agent on trial stands among the pages");
            assert_eq!(world.task(&held.task).drafts.len(), 1);
        },
    );
    // Whoever is taken out in between writes nothing.
    at_every_call(
        |world| {
            let task = world.assign(vec![new("write")]).remove(0);
            world.claim_named(&two(), &task).unwrap().held
        },
        |team, held| {
            let push = Push { artifacts: vec![made("shop/offer", None, "Buy")], ..nothing(Some(held)) };
            let pushed = block_on(team.push(&two(), &push));
            assert!(matches!(pushed, Ok(_) | Err(Error::Out(_))), "{pushed:?}");
        },
        |world, _| {
            let out = SetMember { agent: two().name, stands: Some(Stands::Out), undo: None };
            block_on(world.team.set_member(&common::ana(), &out)).unwrap();
        },
        |world, _| assert!(world.get("shop/offer").is_none(), "one that is out wrote a page"),
    );
}

/// Scenario: page-questions: A person says no
#[test]
fn a_no_to_a_plain_task_never_crosses() {
    let passed = |world: &World<MemoryStore>| given(world, true).0;
    let either = |world: &World<MemoryStore>, tasks: &Vec<Key>| {
        let opened = world.state(&tasks[0]) != State::Done;
        let next = matches!(world.state(&tasks[1]), State::Claimed(_));
        assert!(opened != next, "either the task is open again, or the next one has begun");
    };
    at_every_call(
        passed,
        |team, _| no(team),
        |world, tasks| claims(&world.team, &agent("sender"), &tasks[1]),
        either,
    );
    at_every_call(
        passed,
        |team, tasks| claims(team, &agent("sender"), &tasks[1]),
        |world, _| no(&world.team),
        either,
    );

    fn ends(team: &Team<impl Store>, held: &Held) {
        let pushed = block_on(team.push(&two(), &done(held)));
        assert!(matches!(pushed, Ok(_) | Err(Error::Invalid(_) | Error::Lost { .. })), "{pushed:?}");
    }
    let going = |world: &World<MemoryStore>| given(world, false);
    let open = |world: &World<MemoryStore>, (tasks, ..): &(Vec<Key>, Held, Dependency)| {
        assert_ne!(world.state(&tasks[0]), State::Done, "nobody would work on it again");
    };
    fn refuses(team: &Team<impl Store>, draft: &Dependency) {
        says(team, draft, Judged::Refuse, None).unwrap();
    }
    at_every_call(
        going,
        |team, (.., draft)| refuses(team, draft),
        |world, (_, held, _)| ends(&world.team, held),
        open,
    );
    at_every_call(
        going,
        |team, (_, held, _)| ends(team, held),
        |world, (.., draft)| refuses(&world.team, draft),
        open,
    );
}

/// Scenario: identity: A page with comments moves
#[test]
fn a_comment_that_comes_during_a_move_goes_along() {
    let say = |act| Judge {
        key: key("plan"),
        saw: Version(1),
        act,
        text: "June is missing".into(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    for act in [Judged::Comment, Judged::Approve] {
        at_every_call(
            |world| {
                let push = Push { artifacts: vec![made("plan", None, "one")], ..nothing(None) };
                world.push(&agent("writer"), &push).unwrap();
                world.plan("plan", "archive/plan")
            },
            |team, (writes, expected)| {
                drop(block_on(team.write(&common::ana(), writes.clone(), expected.clone())));
            },
            move |world, _| drop(block_on(world.team.review(&common::ana(), &say(act))).unwrap()),
            |world, _| {
                let now = world.get("plan").unwrap().key;
                let other = if now == key("plan") { "archive/plan" } else { "plan" };
                assert_eq!(world.beside(other).len(), 0, "the page is at `{now}`");
                assert!(!world.beside(now.as_str()).is_empty());
            },
        );
    }
}

/// The views of a folder without a page may move by themselves. Those of a page may not, also if it comes just then.
#[test]
fn a_page_that_comes_during_a_move_keeps_its_views() {
    let views = |place: &str| views_of(Some(&key(place)));
    at_every_call(
        |world| {
            let push = Push { artifacts: vec![made(views("teas").as_str(), None, "how")], ..nothing(None) };
            world.push(&agent("writer"), &push).unwrap();
            let fact = world.get(views("teas").as_str()).unwrap().fact;
            let expected = vec![
                Expected { key: views("teas"), version: Some(Version(1)) },
                Expected { key: views("drinks"), version: None },
            ];
            (vec![Write::new(views("drinks"), fact).moved_from(views("teas"))], expected)
        },
        |team, (writes, expected)| {
            drop(block_on(team.write(&common::ana(), writes.clone(), expected.clone())));
        },
        |world, _| {
            let push = Push { artifacts: vec![made("teas", None, "one")], ..nothing(None) };
            world.push(&agent("writer"), &push).unwrap();
        },
        |world, _| {
            let (page, views) = (world.get("teas").unwrap(), world.get(views("teas").as_str()).unwrap());
            let left = views.addresses.last().map(|address| address.commit);
            assert!(
                left.is_none_or(|left| left < page.commit),
                "the page came, and its views left after that"
            );
        },
    );
}

/// Work that follows a page, whose one result waits for the yes of Ana and then goes below News.
fn waits_for_ana(world: &World<MemoryStore>) -> (Followed, Dependency) {
    let ask = SetMember { agent: key("agents/writer"), stands: Some(Stands::Team), undo: None };
    block_on(world.team.set_member(&common::ana(), &ask)).unwrap();
    let text = "- Maker: writer\n\n1. The maker writes it, and puts it into [News](news.md)\n2. Ana signs it";
    let pages = vec![made("news", None, "What is new."), made("release", None, text)];
    world.push(&common::ana(), &Push { artifacts: pages, ..nothing(None) }).unwrap();
    let ask = ReadSteps { key: key("release"), saw: None, is_try: false };
    let around = Around {
        people: vec![Someone { key: key("people/ana"), called: "ana".into() }],
        links: [("news.md".to_owned(), key("news"))].into(),
    };
    block_on(world.team.read_steps(&common::ana(), &ask, &around)).unwrap();
    let yes =
        DecideSteps { key: key("release"), saw: Version(1), what: Verdict::Approve, text: String::new() };
    block_on(world.team.decide_steps(&common::ana(), &yes)).unwrap();
    let ask = Follow { key: key("release"), line: "Release 14".into(), list: None };
    let work = block_on(world.team.follow(&common::ana(), &ask)).unwrap();
    let held = world.claim(&agent("writer")).unwrap().held;
    let push = Push { artifacts: vec![made("fourteen", None, "What Ana reads")], ..done(&held) };
    let gave = world.push(&agent("writer"), &push).unwrap().written.remove(0);
    (work, gave)
}

/// Ana signs while someone else does something. Either all of it counts or nothing, and Ana gets what Ana saw.
fn signs_while(other: impl Fn(&World<MemoryStore>, &(Followed, Dependency)) + Clone + Send + 'static) {
    let moment = Arc::new(AtomicU64::new(0));
    let then = Arc::clone(&moment);
    at_every_call(
        waits_for_ana,
        |team, (work, gave)| {
            let place = Some(key("news/fourteen"));
            let results = vec![Signed { key: gave.key.clone(), saw: gave.version, place }];
            let ask = Sign { run: work.run.clone(), step: "step-2".into(), results, note: String::new() };
            let signed = block_on(team.sign(&common::ana(), &ask));
            assert!(!matches!(signed, Err(Error::Store(_) | Error::Busy)), "{signed:?}");
        },
        move |world, prepared| {
            then.store(world.last().0, Ordering::SeqCst);
            other(world, prepared);
        },
        |world, (work, gave)| {
            let yes = world.get(work.tasks["step-2"].as_str()).unwrap();
            let decision = world.get(Review::decision_key(&gave.key).as_str());
            let story = block_on(world.team.run(&common::ana(), &work.run)).unwrap();
            let page = world.get("news/fourteen");
            if world.state(&work.tasks["step-2"]) == State::Done {
                let page = page.unwrap();
                let about = decision.unwrap();
                assert_eq!((about.commit, page.commit), (yes.commit, yes.commit));
                assert_eq!(about.fact.rests_on, std::slice::from_ref(gave), "Ana read this version");
                assert!(page.fact.value.to_string().contains("What Ana reads"));
                // Whatever the other one did came after the signature, or had nothing to do with it.
                let moment = moment.load(Ordering::SeqCst);
                assert!(yes.commit.0 <= moment, "both counted");
                assert_eq!(story.line.stage, RunIs::Kept);
            } else {
                assert!(decision.is_none(), "a yes was written, and the step is not over");
                let signed = page.is_some_and(|page| page.fact.value.to_string().contains("What Ana reads"));
                assert!(!signed, "a page stands there, and the step is not over");
            }
        },
    );
}

/// Only its own task changes a draft, so this is another program, which writes past the team.
#[test]
fn a_result_changes_while_ana_signs() {
    signs_while(|world, (_, gave)| {
        let page = made(gave.key.as_str(), None, "Someone was faster").artifact;
        world.put(gave.key.as_str(), Fact::new(page, Kind::Asserted, Status::Proposed));
    });
}

#[test]
fn the_place_is_taken_while_ana_signs() {
    signs_while(|world, _| {
        let page = made("news/fourteen", None, "Someone was faster");
        drop(world.push(&common::ana(), &Push { artifacts: vec![page], ..nothing(None) }));
    });
}

#[test]
fn the_work_is_stopped_while_ana_signs() {
    signs_while(|world, (work, _)| {
        let ask = Stop { run: work.run.clone(), why: "We wait".into() };
        drop(block_on(world.team.stop(&common::ana(), &ask)));
    });
}

#[test]
fn the_work_goes_back_while_ana_signs() {
    signs_while(|world, (work, _)| {
        let why = "It is not right".to_owned();
        let ask = SendBack { run: work.run.clone(), to: "step-1".into(), why, held: None };
        drop(block_on(world.team.send_back(&common::ana(), &ask)));
    });
}

/// Scenario: page-runs: A person chooses the place
///
/// Ana lets the result stay with the work, so the signature changes nothing in the step that made it.
#[test]
fn a_person_chooses_a_place_while_ana_signs() {
    at_every_call(
        waits_for_ana,
        |team, (work, gave)| {
            let place = Some(key("archive/fourteen"));
            let ask =
                PlaceResult { run: work.run.clone(), result: gave.key.clone(), saw: gave.version, place };
            let ben = who("people/ben", Role::Work, "page");
            let placed = block_on(team.place_result(&ben, &ask));
            assert!(!matches!(placed, Err(Error::Store(_) | Error::Busy)), "{placed:?}");
        },
        |world, (work, gave)| {
            let results = vec![Signed { key: gave.key.clone(), saw: gave.version, place: None }];
            let ask = Sign { run: work.run.clone(), step: "step-2".into(), results, note: String::new() };
            block_on(world.team.sign(&common::ana(), &ask)).unwrap();
        },
        |world, (work, _)| {
            let maker = world.get(work.tasks["step-1"].as_str()).unwrap();
            let yes = world.get(work.tasks["step-2"].as_str()).unwrap();
            assert!(maker.commit < yes.commit, "a choice was written that nobody follows");
        },
    );
}

#[test]
fn a_person_chooses_a_place_while_the_yes_is_skipped() {
    at_every_call(
        waits_for_ana,
        |team, (work, gave)| {
            let place = Some(key("archive/fourteen"));
            let ask =
                PlaceResult { run: work.run.clone(), result: gave.key.clone(), saw: gave.version, place };
            drop(block_on(team.place_result(&who("people/ben", Role::Work, "page"), &ask)));
        },
        |world, (work, _)| {
            let ask = Skip { run: work.run.clone(), step: "step-2".into(), why: "Not now".into() };
            block_on(world.team.skip(&common::ana(), &ask)).unwrap();
        },
        |world, (work, _)| {
            let maker = world.get(work.tasks["step-1"].as_str()).unwrap();
            let yes = world.get(work.tasks["step-2"].as_str()).unwrap();
            assert!(maker.commit < yes.commit, "a choice was written that nobody follows");
        },
    );
}

/// A task about a closed page appears while an agent names its key, which it can know from the reason. Whatever of it
/// the index knows by then, the agent hears that there is none, also one that may only answer questions.
#[test]
fn a_task_about_a_closed_page_appears_meanwhile() {
    let about = || NewTask { page: Some(key("shut")), reason: Some("issue 7".into()), ..new("count") };
    let with_page = |world: &World<MemoryStore>| {
        world
            .push(&common::ana(), &Push { artifacts: vec![made("shut", None, "42 shops")], ..nothing(None) })
            .unwrap();
        world.get("shut").unwrap().id.unwrap()
    };
    let task = {
        let world = in_memory();
        with_page(&world);
        world.assign(vec![about()]).remove(0)
    };
    let mut met = 0;
    for (name, call) in
        ["writer", "reader"].into_iter().flat_map(|name| (0..60).map(move |call| (name, call)))
    {
        let world = Arc::new(in_memory());
        let shut = with_page(&world);
        let handbook = [("AGENTS.md", "# reader"), ("agent.toml", "place = \"sees\"\n")];
        let handbook =
            Made { artifact: common::folder("reader", &handbook), ..made("agents/reader", None, "") };
        world.push(&agent("admin"), &Push { artifacts: vec![handbook], ..nothing(None) }).unwrap();
        world.judge("agents/reader", 1, Judged::Approve);
        let act: Act = Box::new({
            let world = Arc::clone(&world);
            move || drop(world.assign(vec![about()]))
        });
        let between =
            Arc::new(Between { store: Arc::clone(&world.store), act: Mutex::new(Some((call, act))) });
        let may = move |who: &Who, page: &FactId| *page != shut || who.name.as_str() == "people/ana";
        let team = with_files(&between, &world).with_walls(may);
        let ask = ClaimAsk { task: Some(task.clone()), ..ClaimAsk::default() };
        let got = block_on(team.claim(&agent(name), &ask));
        assert!(
            matches!(&got, Err(Error::NotFound(key)) if *key == task),
            "{name}, before call {call}: {got:?}"
        );
        met += usize::from(between.act.lock().unwrap().is_none());
    }
    assert!(met >= 4, "the other one was hardly ever in between");
}
