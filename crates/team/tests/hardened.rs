//! What a reviewer broke once: bad tasks, writes past a lock, approvals, limits and ways around the brakes.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};

use common::{World, after, agent, ana, at, block_on, done, key, made, new, nothing, who};
use factkeep_app::{Facts, Fields};
use factkeep_contract::{
    Act, At, Author, Clock, Commit, Evidence, Expected, Fact, Input, Key, Kind, Lock, Review, Status, Store,
    Task, Timestamp, Version, Write,
};
use factkeep_store_memory::MemoryStore;
use factkeep_team::shapes::{
    Answer, Ask, Assign, BoardAsk, ClaimAsk, ForPerson, GiveUp, Held, Judge, Made, NewTask, Push, Role,
    Stage, Who,
};
use factkeep_team::{Error, Team};
use serde_json::json;
use sha2::{Digest, Sha256};

over_both! {
    something_else_in_the_place
    a_circle_of_full_keys
    past_a_lock
    a_plain_write
    an_id_leads_around_nothing
    dropped_while_working
    answered_while_late
    the_third_claim_ended
    a_wrong_clock
    taken_back
    never_approved
    only_a_person_decides
    who_decides
    a_known_reason
    finish_and_then_ask
    very_many_tasks
    too_large
    a_person_looks
    who_asked
    where_it_comes_from
    no_longer_an_artifact
    a_mark_beside_others
    an_older_decision_later
    drop_and_then_ask
    another_instance_asks
    a_new_instance_each_time
    a_clock_was_days_ahead
    a_push_without_a_claim
    just_started
    without_the_team
    a_guessed_lock
    too_many_changes
    only_a_kind
    twelve_months
    ends_with_nothing
    refuses_with_a_comment
    settles_a_comment
    a_source_moves
}

fn fact(value: serde_json::Value, status: Status) -> Fact {
    Fact::new(value, Kind::Asserted, status)
}

/// The author of what an agent writes past the team.
fn an_agent() -> Author {
    Author { agent: Some("agents/writer".into()), ..Author::default() }
}

fn other() -> Who {
    who("agents/other", Role::Work, "two")
}

fn one(name: &str, saw: Option<u64>, text: &str) -> Push {
    Push { artifacts: vec![made(name, saw, text)], ..nothing(None) }
}

fn stage<S: Store>(world: &World<S>, task: &Key) -> Stage {
    block_on(world.team.task(&ana(), task)).unwrap().line.stage
}

fn answer<S: Store>(world: &World<S>, task: &Key, drop: bool) -> Result<(), Error> {
    let saw = world.get(task.as_str()).unwrap().version;
    let answer =
        Answer { task: task.clone(), saw, text: "Because I say so".into(), drop, answers: Vec::new() };
    block_on(world.team.answer(&ana(), &answer)).map(drop_it)
}

fn drop_it<T>(_: T) {}

/// Scenario: agent-tasks: Something else is in the place of a task
fn something_else_in_the_place<S: Store>(world: World<S>) {
    let bad = world.assign(vec![new("bad")]).remove(0);
    world.later(1);
    let good = world.assign(vec![new("good")]).remove(0);
    let me = agent("writer");
    assert_eq!(block_on(world.team.inbox(&me)).unwrap().ready_total, 2);
    world.put(bad.as_str(), fact(json!({"_task": "oops"}), Status::Supported));
    let board = |team: &Team<S>| block_on(team.board(&me, &BoardAsk::default())).unwrap();
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    for team in [&world.team, &fresh] {
        let board = board(team);
        assert_eq!((board.total, &board.lines[0].line.key), (1, &good));
    }
    assert_eq!(world.claim(&me).unwrap().held.task, good);
    assert!(world.claim(&me).is_none());
    assert!(matches!(world.claim_named(&me, &bad), Err(Error::NotFound(_))));
}

fn from_reason(reason: &str) -> String {
    let hash = Sha256::digest(reason.as_bytes());
    let hash: String = hash.iter().take(6).map(|byte| format!("{byte:02x}")).collect();
    format!("sys/tasks/{reason}-{hash}")
}

/// Scenario: agent-tasks: Tasks wait for each other
fn a_circle_of_full_keys<S: Store>(world: World<S>) {
    let because = |name: &str, first: &str| NewTask {
        reason: Some(name.into()),
        ..after(name, &[&from_reason(first)])
    };
    let before = world.last();
    for circle in [vec![because("a", "b"), because("b", "a")], vec![because("self", "self")]] {
        let refused = world.try_assign(&ana(), circle, None).unwrap_err().to_string();
        assert!(refused.contains("circle"), "{refused}");
    }
    assert_eq!(world.last(), before);
}

/// Scenario: agent-tasks: Someone writes past a lock
fn past_a_lock<S: Store>(world: World<S>) {
    let locked = NewTask { locks: vec![key("report"), key("price")], ..new("locked") };
    let task = world.assign(vec![locked]).remove(0);
    world.assign(vec![new("other")]);
    let me = agent("writer");
    let mine = world.claim_named(&me, &task).unwrap().held;
    let theirs = world.claim(&other()).unwrap().held;
    let before = world.last();
    let price = json!({"key": "price", "set": {"value": 1, "kind": "observed"}});
    for push in [
        one("report", None, "past"),
        Push { held: Some(theirs), ..one("report", None, "past") },
        Push { facts: vec![price], ..nothing(None) },
    ] {
        for me in [&other(), &agent("writer")] {
            let refused = world.push(me, &push);
            if push.held.is_some() && me.instance == "one" {
                continue;
            }
            let Err(Error::Locked { task: by, .. }) = refused else { panic!("{refused:?}") };
            assert_eq!(by, task);
        }
        assert!(world.push(&ana(), &Push { held: None, ..push }).is_err(), "a person waits too");
    }
    assert_eq!(world.last(), before);
    world.push(&me, &Push { artifacts: vec![made("report", None, "mine")], ..done(&mine) }).unwrap();
    world.push(&other(), &one("report", Some(1), "after")).unwrap();
}

/// Scenario: agent-tasks: Someone writes without the team
fn a_plain_write<S: Store>(world: World<S>) {
    let locked = NewTask { locks: vec![key("report")], ..new("locked") };
    world.assign(vec![locked]);
    let write = |who: &Who, name: &str, fact: Fact| {
        let saw = world.get(name).map(|record| record.version);
        let expected = vec![Expected { key: key(name), version: saw }];
        block_on(world.team.write(who, vec![Write::new(key(name), fact)], expected))
    };
    let me = agent("writer");
    let before = world.last();
    let lock = Lock { task: None, until: (world.clock)() }.fact();
    for (name, wrong) in [
        ("a", fact(json!(1), Status::Supported)),
        ("sys/reviews/a/decision", fact(json!(1), Status::Proposed)),
        ("sys/locks/a", lock.clone()),
        ("sys/tasks/a", fact(json!({"_task": 1}), Status::Proposed)),
        ("sys/edge", fact(json!(1), Status::Proposed)),
        ("a", fact(json!({"_artifact": {"title": "no body"}}), Status::Proposed)),
        ("a", fact(json!({"_artifact": {}, "more": 1}), Status::Proposed)),
    ] {
        assert!(write(&me, name, wrong.clone()).is_err(), "{name} {wrong:?}");
    }
    let reader = Who { role: Role::Read, ..me.clone() };
    assert!(matches!(write(&reader, "a", fact(json!(1), Status::Proposed)), Err(Error::Forbidden { .. })));
    assert!(write(&ana(), "sys/locks/a", lock).is_err());
    let cover = json!({"_artifact": {"title": "Today", "body": {"markdown": "---\ncover: sea\n---\n"}}});
    for name in ["sys/today/people/ana", "sys/today/people/bo", "sys/today/people/ana/collection.views"] {
        let refused = write(&ana(), name, fact(cover.clone(), Status::Proposed)).unwrap_err().to_string();
        assert!(refused.contains("Today"), "{refused}");
    }
    let task = block_on(world.team.inbox(&me)).unwrap().ready[0].key.to_string();
    assert!(write(&ana(), &task, fact(json!(1), Status::Supported)).is_err(), "it would destroy a task");
    let boss = Who { role: Role::Manage, ..me.clone() };
    assert!(write(&boss, "a", fact(json!(1), Status::Supported)).is_err(), "an agent never accepts");
    assert_eq!(world.last(), before);

    write(&me, "a", fact(json!(1), Status::Proposed)).unwrap();
    let by = world.get("a").unwrap().by;
    assert_eq!((by.agent.as_deref(), by.person), (Some("agents/writer"), None));
    write(&ana(), "a", fact(json!(1), Status::Supported)).unwrap();
    world.claim(&me).unwrap();
    let report = fact(json!(1), Status::Supported);
    assert!(matches!(write(&ana(), "report", report), Err(Error::Locked { .. })));

    let strict = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock))
        .with_files(|_, _| Err("the file is missing".into()));
    let artifact = Write::new(key("b"), fact(made("b", None, "").artifact, Status::Proposed));
    let expected = vec![Expected { key: key("b"), version: None }];
    let refused = block_on(strict.write(&me, vec![artifact], expected));
    assert!(refused.unwrap_err().to_string().contains("the file is missing"));
}

/// The id of a page is no way around the scope of a task or a lock. What a move may do stands in `moving.rs`.
fn an_id_leads_around_nothing<S: Store>(world: World<S>) {
    for name in ["rules/house", "report"] {
        let write = Write::new(key(name), fact(json!(1), Status::Proposed));
        let expected = vec![Expected { key: key(name), version: None }];
        block_on(world.team.write(&agent("writer"), vec![write], expected)).unwrap();
    }
    let locked = NewTask { scope: Some(key("desk")), locks: vec![key("report")], ..new("locked") };
    world.assign(vec![locked]);
    let me = agent("writer");
    world.claim(&me).unwrap();
    let before = world.last();
    for (who, name) in [(&me, "rules/house"), (&other(), "report"), (&ana(), "report")] {
        let id = world.get(name).unwrap().id.unwrap().address();
        for write in [
            Write::new(id.clone(), fact(json!(2), Status::Proposed)),
            Write::new(id.clone(), fact(json!(2), Status::Proposed)).anew(),
        ] {
            for version in [None, Some(Version(1))] {
                let expected = vec![Expected { key: id.clone(), version }];
                let refused = block_on(world.team.write(who, vec![write.clone()], expected));
                assert!(refused.is_err(), "{name}: {refused:?}");
            }
        }
    }
    assert_eq!(world.last(), before);
}

/// Scenario: agent-tasks: A person drops a task that someone works on
fn dropped_while_working<S: Store>(world: World<S>) {
    let locked = |name: &str| NewTask { locks: vec![key("book")], ..new(name) };
    let tasks = world.assign(vec![locked("a"), locked("b")]);
    let me = agent("writer");
    let held = world.claim_named(&me, &tasks[0]).unwrap().held;
    answer(&world, &tasks[0], true).unwrap();
    let late = Push { artifacts: vec![made("report", None, "late")], ..done(&held) };
    let refused = world.push(&me, &late).unwrap_err();
    assert!(matches!(&refused, Error::Lost { why, .. } if why.contains("Because I say so")), "{refused}");
    assert!(world.get("report").is_none());
    world.claim_named(&other(), &tasks[1]).unwrap();
}

fn answered_while_late<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("only")]).remove(0);
    let me = agent("writer");
    let first = world.claim(&me).unwrap().held;
    let ask = Ask { held: first.clone(), question: "Which one?".into(), questions: Vec::new() };
    block_on(world.team.ask(&me, &ask)).unwrap();
    for _ in 0..2 {
        assert!(matches!(world.push(&me, &done(&first)), Err(Error::Lost { .. })));
        if stage(&world, &task) == Stage::Waiting {
            answer(&world, &task, false).unwrap();
        }
    }
    assert_eq!(stage(&world, &task), Stage::Ready);
}

/// Scenario: agent-tasks: The third claim ended
fn the_third_claim_ended<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("only")]).remove(0);
    let me = agent("writer");
    for _ in 0..2 {
        world.claim(&me).unwrap();
        world.later(31);
    }
    let held = world.claim(&me).unwrap().held;
    let held = block_on(world.team.renew(&me, &held, None)).unwrap().held;
    world.later(31);
    assert_eq!(stage(&world, &task), Stage::Waiting);
    assert!(matches!(world.push(&me, &done(&held)), Err(Error::Lost { .. })));
    assert!(matches!(block_on(world.team.renew(&me, &held, None)), Err(Error::Lost { .. })));
    answer(&world, &task, false).unwrap();
    world.claim(&other()).unwrap();
}

/// Scenario: agent-tasks: The clock was wrong
fn a_wrong_clock<S: Store>(world: World<S>) {
    let task = NewTask { locks: vec![key("book")], ..new("only") };
    world.assign(vec![task]);
    let store = Arc::clone(&world.store);
    let right = Arc::clone(&world.clock);
    let wrong: Clock =
        Arc::new(move || Timestamp::from_millis(right().as_millis() + 365 * 24 * 3_600_000).unwrap());
    let ahead = Team::new(store, wrong);
    block_on(ahead.claim(&agent("writer"), &ClaimAsk::default())).unwrap().unwrap();
    world.claim(&other()).expect("the claim from the wrong clock has ended");
}

fn agent_of<S: Store>(world: &World<S>) -> Option<u64> {
    world.assign(vec![new("t")]);
    let claimed = world.claim(&agent("writer")).unwrap();
    let factkeep_contract::State::Claimed(claim) = claimed.task.state.clone() else { panic!("not claimed") };
    world.push(&agent("writer"), &done(&claimed.held)).unwrap();
    let shown = block_on(world.team.inbox(&agent("writer"))).unwrap().agent;
    assert_eq!(shown, claim.agent);
    claim.agent.map(|agent| agent.version.0)
}

/// Scenario: agent-tasks: A person takes an approval back
fn taken_back<S: Store>(world: World<S>) {
    let name = "agents/writer";
    let me = agent("writer");
    for (saw, text) in [(None, "one"), (Some(1), "two"), (Some(2), "three")] {
        world.push(&me, &one(name, saw, text)).unwrap();
    }
    world.judge(name, 1, Act::Approve);
    world.judge(name, 2, Act::Approve);
    world.judge(name, 3, Act::Comment);
    assert_eq!(agent_of(&world), Some(2));
    world.judge(name, 2, Act::Refuse);
    assert_eq!(agent_of(&world), Some(1));
    world.judge(name, 2, Act::Approve);
    assert_eq!(agent_of(&world), Some(2));
    let two = made(name, None, "two").artifact;
    world.put(name, fact(two.clone(), Status::Wrong));
    assert_eq!(agent_of(&world), Some(1), "the same content is wrong now");
    world.push(&me, &one(name, Some(4), "bad")).unwrap();
    assert_eq!(agent_of(&world), Some(1), "a proposal changes nothing");
    world.judge(name, 1, Act::Refuse);
    world.assign(vec![new("last")]);
    let ask = ClaimAsk::default();
    let refused = block_on(world.team.claim(&me, &ask)).unwrap_err();
    assert_eq!(refused, Error::Withdrawn(key(name)));
    assert_eq!(block_on(world.team.inbox(&me)).unwrap().agent, None);
    world.judge(name, 5, Act::Approve);
    assert_eq!(agent_of(&world), Some(5));
}

/// Scenario: agent-tasks: An agent was never approved
fn never_approved<S: Store>(world: World<S>) {
    assert_eq!(agent_of(&world), None);
    world.push(&agent("writer"), &one("agents/writer", None, "mine")).unwrap();
    assert_eq!(agent_of(&world), None);
    let review = Review::new(Act::Approve, "people/ana");
    let mut forged = fact(review.to_value(), Status::Supported);
    forged.rests_on = vec![at("agents/writer", 1)];
    world.put_as(an_agent(), "sys/reviews/agents/writer/decision", forged);
    assert_eq!(agent_of(&world), None, "no person wrote this approval");
    world.push(&ana(), &one("agents/writer", Some(1), "from a person")).unwrap();
    assert_eq!(agent_of(&world), None);
    world.judge("agents/writer", 2, Act::Refuse);
    assert_eq!(agent_of(&world), None, "nothing was ever approved, so nothing was taken back");
    let shown = block_on(world.team.outbox(&agent("writer"))).unwrap().waits_for_approval;
    assert!(shown.is_empty(), "{shown:?}");
}

/// Whoever can write into the store can write something that looks like a decision.
fn only_a_person_decides<S: Store>(world: World<S>) {
    let decided = || {
        let price = world.get("price").unwrap();
        block_on(world.team.decisions(&agent("writer"), &[price])).unwrap().remove(0)
    };
    world.put("price", fact(json!(20), Status::Proposed));
    assert_eq!(decided(), None);
    let review = Review::new(Act::Approve, "people/ana");
    let mut forged = fact(review.to_value(), Status::Supported);
    forged.rests_on = vec![at("price", 1)];
    world.put_as(an_agent(), "sys/reviews/price/decision", forged);
    assert_eq!(decided(), None, "no person wrote this approval");
    // The same words again add no version, so they would stay the agent's.
    world.judge("price", 1, Act::Refuse);
    world.judge("price", 1, Act::Approve);
    let decision = decided().unwrap();
    assert_eq!((decision.act, decision.by.as_deref()), (Act::Approve, Some("people/ana")));
}

/// Scenario: agent-tasks: An agent drops its task and then asks
fn drop_and_then_ask<S: Store>(world: World<S>) {
    let me = agent("writer");
    // Again and again, for longer than a day.
    let renew = |mut held: Held| {
        for _ in 0..7 {
            world.later(239);
            held = block_on(world.team.renew(&me, &held, Some(240))).unwrap().held;
        }
        held
    };
    for (drop, long) in [(true, false), (false, false), (true, true)] {
        world.later(25 * 60);
        let mut task = world.assign(vec![new("start")]).remove(0);
        for depth in 1..=10 {
            let held = world.claim_named(&me, &task).unwrap().held;
            let held = if long { renew(held) } else { held };
            block_on(world.team.give_up(&me, &GiveUp { held, note: "Not me".into(), drop })).unwrap();
            world.later(1);
            task = world.try_assign(&me, vec![new("next")], None).unwrap().remove(0);
            assert_eq!(world.task(&task).depth, depth);
        }
        let held = world.claim_named(&me, &task).unwrap().held;
        // The claim ends without a word.
        world.later(if long {
            drop_it(renew(held));
            241
        } else {
            31
        });
        let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
        let ask = Assign { tasks: vec![new("n")], from: None };
        for team in [&world.team, &fresh] {
            let refused = block_on(team.assign(&me, &ask)).unwrap_err().to_string();
            assert!(refused.contains("person"), "{refused}");
        }
        // Not for ever.
        world.later(24 * 60);
        assert!(block_on(fresh.assign(&me, &ask)).is_ok());
    }
}

/// Scenario: agent-tasks: Another instance asks
fn another_instance_asks<S: Store>(world: World<S>) {
    let me = agent("writer");
    let mut task = world.assign(vec![new("start")]).remove(0);
    for _ in 0..10 {
        world.finish(&me, &task);
        task = world.try_assign(&me, vec![new("next")], None).unwrap().remove(0);
    }
    world.claim_named(&me, &task).unwrap();
    let two = who("agents/writer", Role::Work, "two");
    let own = world.try_assign(&two, vec![new("own")], None).unwrap().remove(0);
    assert_eq!((world.task(&own).depth, world.task(&own).parent), (0, None));
}

/// Scenario: agent-tasks: An agent gets a new instance each time
fn a_new_instance_each_time<S: Store>(world: World<S>) {
    let nameless = |run: &str| Who { chosen: false, ..who("agents/writer", Role::Work, run) };
    let mut task = world.assign(vec![new("start")]).remove(0);
    for depth in 1..=10 {
        world.finish(&nameless(&format!("claims-{depth}")), &task);
        world.later(1);
        task = world.try_assign(&nameless("asks"), vec![new("next")], None).unwrap().remove(0);
        assert_eq!((world.task(&task).depth, world.task(&task).parent), (depth, None));
    }
    world.finish(&nameless("last"), &task);
    let ask = Assign { tasks: vec![new("n")], from: None };
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    for team in [&world.team, &fresh] {
        let refused = block_on(team.assign(&nameless("asks"), &ask)).unwrap_err().to_string();
        assert!(refused.contains("person"), "{refused}");
        assert!(refused.contains("X-Factkeep-Instance"), "{refused}");
        // It is about this agent only, and not about an instance that has a name of its own.
        for free in [who("agents/writer", Role::Work, "own"), Who { chosen: false, ..agent("editor") }] {
            let made = block_on(team.assign(&free, &ask)).unwrap().tasks.remove(0);
            assert_eq!(world.task(&made).depth, 0);
        }
    }
    // Not for ever.
    world.later(24 * 60 + 1);
    assert!(block_on(fresh.assign(&nameless("asks"), &ask)).is_ok());
}

/// Scenario: agent-tasks: An agent finishes first and then asks
fn a_clock_was_days_ahead<S: Store>(world: World<S>) {
    let me = agent("writer");
    let tasks = world.assign(vec![new("then"), new("now")]);
    world.later(3 * 24 * 60);
    world.finish(&me, &tasks[0]);
    world.later(-3 * 24 * 60);
    world.finish(&me, &tasks[1]);
    let next = world.try_assign(&me, vec![new("next")], None).unwrap().remove(0);
    assert_eq!(world.task(&next).depth, 1);
}

/// Scenario: agent-tasks: A push asks for tasks without a claim
fn a_push_without_a_claim<S: Store>(world: World<S>) {
    let nameless = |run: &str| Who { chosen: false, ..who("agents/writer", Role::Work, run) };
    let next = || Push { next: vec![new("next")], ..nothing(None) };
    let mut task = world.assign(vec![new("start")]).remove(0);
    for depth in 1..=10 {
        world.finish(&nameless(&format!("claims-{depth}")), &task);
        world.later(1);
        task = world.push(&nameless("pushes"), &next()).unwrap().tasks.remove(0);
        assert_eq!(world.task(&task).depth, depth);
    }
    let held = world.claim_named(&nameless("last"), &task).unwrap().held;
    let refused = world.push(&nameless("pushes"), &next()).unwrap_err().to_string();
    assert!(refused.contains("X-Factkeep-Instance"), "{refused}");
    // Another name does not help one that names its claim, or that has a name already.
    let named = world.push(&nameless("last"), &Push { held: Some(held.clone()), ..next() }).unwrap_err();
    world.push(&nameless("last"), &done(&held)).unwrap();
    let chosen = world.push(&who("agents/writer", Role::Work, "last"), &next()).unwrap_err();
    for refused in [named, chosen].map(|error| error.to_string()) {
        assert!(refused.contains("person") && !refused.contains("X-Factkeep-Instance"), "{refused}");
    }
    // A program with work of its own goes on under a name, and writing needs none.
    let own = world.push(&who("agents/writer", Role::Work, "own"), &next()).unwrap().tasks.remove(0);
    assert_eq!(world.task(&own).depth, 0);
    world.push(&nameless("pushes"), &one("notes/day", None, "text")).unwrap();
}

/// Scenario: agent-tasks: Nothing is said about the instance
#[test]
fn nobody_chose_an_instance_unless_it_says_so() {
    let said = serde_json::json!({"name": "agents/writer", "role": "work", "instance": "one"});
    assert!(!serde_json::from_value::<Who>(said).unwrap().chosen);
}

/// Scenario: agent-tasks: A program that has just started counts too
fn just_started<S: Store>(world: World<S>) {
    let me = agent("writer");
    world.assign(vec![new("start")]);
    let held = world.claim(&me).unwrap().held;
    for part in 0..5 {
        let two = who("agents/writer", Role::Work, "two");
        let tasks = (0..200).map(|n| new(&format!("t{part}-{n}"))).collect();
        world.try_assign(&two, tasks, None).unwrap();
    }
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    let refused = block_on(fresh.assign(&me, &Assign { tasks: vec![new("more")], from: Some(held) }));
    assert!(refused.unwrap_err().to_string().contains("1000"));
}

/// Scenario: agent-tasks: Someone changes a fact without the team
fn without_the_team<S: Store>(world: World<S>) {
    world.put("report", fact(json!(1), Status::Supported));
    let task = world.assign(vec![NewTask { locks: vec![key("report"), key("fresh")], ..new("t") }]).remove(0);
    let held = world.claim(&agent("writer")).unwrap().held;
    let facts = Facts::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    let two = || Fields { value: Some(json!(2)), kind: Some(Kind::Asserted), ..Fields::default() };
    let before = world.last();
    for dry_run in [true, false] {
        for refused in [
            block_on(facts.set(key("report"), Version(1), two(), dry_run)).map(drop_it),
            block_on(facts.add(key("fresh"), two(), dry_run)).map(drop_it),
            block_on(facts.rename(&key("report"), &key("moved"), false, dry_run)).map(drop_it),
        ] {
            let refused = refused.unwrap_err();
            assert_eq!(refused.report().code, "locked");
            assert!(refused.to_string().contains(task.as_str()), "{refused}");
        }
    }
    assert_eq!(world.last(), before);
    world.push(&agent("writer"), &done(&held)).unwrap();
    block_on(facts.set(key("report"), Version(1), two(), false)).unwrap();
}

/// Scenario: agent-tasks: Someone guesses the version of a lock
fn a_guessed_lock<S: Store>(world: World<S>) {
    let write = || vec![Write::new(key("free"), fact(json!(1), Status::Proposed))];
    let expected = |lock: &str| {
        ["free", lock].map(|name| Expected { key: key(name), version: None }).into_iter().collect::<Vec<_>>()
    };
    let refused = block_on(world.team.write(&other(), write(), expected("sys/locks/free")));
    assert!(matches!(refused, Err(Error::Invalid(_))), "{refused:?}");
    block_on(world.team.write(&other(), write(), expected("source"))).unwrap();
}

/// Scenario: agent-tasks: A push has too many changes
fn too_many_changes<S: Store>(world: World<S>) {
    let facts = |count: usize| {
        let one = |n| json!({"key": format!("f/{n}"), "set": {"value": 1, "kind": "asserted"}});
        (0..count).map(one).collect()
    };
    let push = Push { facts: facts(1_000), artifacts: vec![made("a", None, "one")], ..nothing(None) };
    let refused = world.push(&agent("writer"), &push).unwrap_err().to_string();
    assert!(refused.contains("1000"), "{refused}");
    assert_eq!(world.get("a"), None);
    let long = "a".repeat(501);
    for task in [
        NewTask { locks: vec![key(&long)], ..new("t") },
        NewTask { agent: Some(key(&format!("agents/{long}"))), ..new("t") },
        NewTask { after: vec!["A".repeat(100_000)], ..new("t") },
        NewTask { inputs: vec![Input { key: key(&long), version: None, newest: false }], ..new("t") },
    ] {
        let refused = world.try_assign(&ana(), vec![task], None).unwrap_err();
        assert!(matches!(refused, Error::Invalid(_)) && refused.to_string().len() < 1_000, "{refused}");
    }
}

/// Scenario: agent-tasks: A name says only what someone is
fn only_a_kind<S: Store>(world: World<S>) {
    for name in ["agents", "people"] {
        let refused = block_on(world.team.inbox(&who(name, Role::Read, "one"))).unwrap_err().to_string();
        assert!(refused.contains(&format!("`{name}/")), "{refused}");
    }
}

/// Scenario: agent-tasks: Twelve months in one request
fn twelve_months<S: Store>(world: World<S>) {
    let months = ["january", "february", "march", "april", "may", "june", "july", "august", "september"];
    let names = || months.into_iter().chain(["october", "november", "december"]);
    let root = world.assign(vec![new("before")]).remove(0);
    world.later(1);
    let tasks = world.assign(names().map(|month| after(month, &[root.as_str()])).collect());
    let below = block_on(world.team.task(&ana(), &root)).unwrap().below;
    world.finish(&agent("writer"), &root);
    let keys = |lines: Vec<factkeep_team::shapes::Line>| -> Vec<Key> {
        lines.into_iter().map(|line| line.key).collect()
    };
    let board = |after: Option<Key>, limit| {
        let ask = BoardAsk { limit: Some(limit), after, ..BoardAsk::default() };
        let board = block_on(world.team.board(&ana(), &ask)).unwrap();
        (keys(board.lines.into_iter().map(|line| line.line).collect()), board.next)
    };
    assert_eq!(keys(below), tasks);
    assert_eq!(keys(block_on(world.team.inbox(&agent("writer"))).unwrap().ready), tasks);
    let asked = [tasks.clone(), vec![root.clone()]].concat();
    assert_eq!(keys(block_on(world.team.outbox(&ana())).unwrap().asked), asked);
    let (first, next) = board(None, 5);
    let (second, end) = board(next, 20);
    assert_eq!(([first, second].concat(), end), (asked, None));
    let claimed: Vec<Key> = (0..12).map(|_| world.claim(&agent("writer")).unwrap().held.task).collect();
    assert_eq!(claimed, tasks);
}

/// Scenario: agent-tasks: A task ends with nothing
fn ends_with_nothing<S: Store>(world: World<S>) {
    let me = agent("writer");
    world.assign(vec![new("a"), new("b"), new("c")]);
    let end = |held: Option<Held>| Push { held, done: true, ..nothing(None) };
    let held = world.claim(&me).unwrap().held;
    let refused = world.push(&me, &end(Some(held.clone()))).unwrap_err().to_string();
    assert!(refused.contains("note"), "{refused}");
    world.push(&me, &done(&held)).unwrap();
    // What it gave or asked for in an earlier push counts.
    for push in [one("report", None, "whole"), Push { next: vec![new("next")], ..nothing(None) }] {
        let held = world.claim(&me).unwrap().held;
        let held = world.push(&me, &Push { held: Some(held), ..push }).unwrap().held;
        world.push(&me, &end(held)).unwrap();
    }
}

fn judge(name: &str, saw: u64, act: Act, text: &str) -> Judge {
    Judge {
        key: key(name),
        saw: Version(saw),
        act,
        text: text.into(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    }
}

/// Scenario: agent-tasks: A person refuses with an open comment
fn refuses_with_a_comment<S: Store>(world: World<S>) {
    let me = agent("writer");
    world.push(&me, &one("report", None, "one")).unwrap();
    let say = |who: &Who, saw, act, text| block_on(world.team.review(who, &judge("report", saw, act, text)));
    let ben = who("people/ben", Role::Approve, "page");
    say(&me, 1, Act::Comment, "I am not sure").unwrap();
    say(&ben, 1, Act::Comment, "Nor am I").unwrap();
    let refuse = |saw| say(&ana(), saw, Act::Refuse, "");
    assert!(matches!(refuse(1), Err(Error::Invalid(_))), "the comments of others are not hers");
    let settled = say(&ana(), 1, Act::Comment, "Too short").unwrap();
    block_on(world.team.settle(&ana(), &settled.at.key)).unwrap();
    assert!(matches!(refuse(1), Err(Error::Invalid(_))), "it is settled");
    say(&ana(), 1, Act::Comment, "Still too short").unwrap();
    world.push(&me, &one("report", Some(1), "two")).unwrap();
    assert!(matches!(refuse(2), Err(Error::Invalid(_))), "it is about another version");
    let decision = refuse(1).unwrap();
    assert_eq!(world.get(decision.at.key.as_str()).unwrap().fact.status, Status::Disputed);
}

/// Scenario: agent-tasks: A person settles what was said
fn settles_a_comment<S: Store>(world: World<S>) {
    let me = agent("writer");
    world.push(&me, &one("report", None, "one")).unwrap();
    let say = |who: &Who, text| block_on(world.team.review(who, &judge("report", 1, Act::Comment, text)));
    for (by, words) in [(ana(), true), (me.clone(), false)] {
        let said = say(&by, "Too short").unwrap();
        assert!(matches!(block_on(world.team.settle(&me, &said.at.key)), Err(Error::Forbidden { .. })));
        let settled = block_on(world.team.settle(&ana(), &said.at.key)).unwrap();
        assert_eq!((&settled.key, settled.version), (&said.at.key, Version(2)));
        let record = world.get(said.at.key.as_str()).unwrap();
        assert_eq!(record.fact.status, Status::Superseded);
        assert_eq!(record.fact.rests_on, [at("report", 1)]);
        assert_eq!(record.by.person.as_deref(), Some("people/ana"));
        assert_eq!(record.fact.text == "Too short", words, "{}", record.fact.text);
        let again = block_on(world.team.settle(&ana(), &said.at.key)).unwrap();
        assert_eq!(again, settled, "it is settled already");
    }
    world.judge("report", 1, Act::Approve);
    for wrong in ["report", "sys/reviews/report/decision", "sys/reviews/report/c9", "nothing"] {
        assert!(block_on(world.team.settle(&ana(), &key(wrong))).is_err(), "{wrong}");
    }
}

/// Scenario: agent-tasks: A source moves before the decision
fn a_source_moves<S: Store>(world: World<S>) {
    world.put("source", fact(json!(1), Status::Supported));
    world.push(&agent("writer"), &one("report", None, "one")).unwrap();
    let approve =
        |version| Judge { unmoved: vec![at("source", version)], ..judge("report", 1, Act::Approve, "") };
    world.put("source", fact(json!(2), Status::Supported));
    let before = world.last();
    let Err(Error::Conflict(moved)) = block_on(world.team.review(&ana(), &approve(1))) else {
        panic!("not refused")
    };
    assert_eq!(
        (&moved[0].key, moved[0].saw, moved[0].now),
        (&key("source"), Some(Version(1)), Some(Version(2)))
    );
    assert_eq!(world.last(), before);
    block_on(world.team.review(&ana(), &approve(2))).unwrap();
}

/// Scenario: agent-tasks: A person decides about an older version later
fn an_older_decision_later<S: Store>(world: World<S>) {
    let (name, me) = ("agents/writer", agent("writer"));
    let waits = || {
        let person = block_on(world.team.inbox(&ana())).unwrap().person.unwrap().artifacts;
        // Another program, which has looked up nothing yet.
        let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
        assert_eq!(block_on(fresh.outbox(&me)).unwrap().waits_for_approval, person);
        person
    };
    for (saw, text) in [(None, "one"), (Some(1), "two")] {
        world.push(&me, &one(name, saw, text)).unwrap();
    }
    world.judge(name, 2, Act::Approve);
    world.judge(name, 1, Act::Refuse);
    assert_eq!((agent_of(&world), waits()), (Some(2), vec![]));
    // What was found out about version 2 says nothing about the next one.
    world.push(&me, &one(name, Some(2), "three")).unwrap();
    assert_eq!(waits(), [at(name, 3)]);
    world.judge(name, 1, Act::Approve);
    assert_eq!((agent_of(&world), waits()), (Some(2), vec![at(name, 3)]));
    world.judge(name, 3, Act::Refuse);
    world.judge(name, 1, Act::Refuse);
    assert_eq!((agent_of(&world), waits()), (Some(2), vec![]));
}

/// Scenario: agent-tasks: An agent decides
fn who_decides<S: Store>(world: World<S>) {
    let me = agent("writer");
    world.push(&me, &one("agents/writer", None, "mine")).unwrap();
    let judge = |act| Judge {
        key: key("agents/writer"),
        saw: Version(1),
        act,
        text: "Good".into(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    let boss = Who { role: Role::Manage, ..me.clone() };
    let worker = who("people/ben", Role::Work, "page");
    for who in [&me, &boss, &worker] {
        for act in [Act::Approve, Act::Refuse] {
            let refused = block_on(world.team.review(who, &judge(act)));
            assert!(matches!(refused, Err(Error::Forbidden { .. })), "{refused:?}");
        }
    }
    let said = block_on(world.team.review(&me, &judge(Act::Comment))).unwrap();
    let again = block_on(world.team.review(&worker, &judge(Act::Comment))).unwrap();
    assert_ne!(said.at.key, again.at.key);
    let comment = world.get(said.at.key.as_str()).unwrap();
    assert_eq!((comment.by.agent.as_deref(), comment.fact.text.as_str()), (Some("agents/writer"), "Good"));
    assert_eq!(comment.fact.rests_on, [at("agents/writer", 1)]);
    for wrong in [
        Judge { saw: Version(2), ..judge(Act::Approve) },
        Judge { saw: Version(0), ..judge(Act::Approve) },
        Judge { key: key("nothing"), ..judge(Act::Approve) },
        Judge { key: said.at.key.clone(), ..judge(Act::Approve) },
        Judge { text: " ".into(), ..judge(Act::Refuse) },
    ] {
        assert!(block_on(world.team.review(&ana(), &wrong)).is_err(), "{wrong:?}");
    }
    let decided = block_on(world.team.review(&ana(), &judge(Act::Approve))).unwrap();
    assert_eq!(decided.at, at("sys/reviews/agents/writer/decision", 1));
    assert_eq!(world.get("agents/writer").unwrap().version, Version(1), "an approval changes no artifact");
    assert_eq!(agent_of(&world), Some(1));
}

/// Scenario: agent-tasks: The reason is known
fn a_known_reason<S: Store>(world: World<S>) {
    let because = |name: &str| NewTask { reason: Some("issue 7".into()), ..new(name) };
    let ask = |tasks| block_on(world.team.assign(&ana(), &Assign { tasks, from: None }));
    let first = ask(vec![because("a")]).unwrap();
    assert!(first.existed.is_empty());
    let again = ask(vec![NewTask { title: "Something else".into(), ..because("b") }, new("c")]).unwrap();
    assert_eq!((&again.tasks[0], again.existed.len()), (&first.tasks[0], 1));
    let known = &again.existed[0];
    assert_eq!((known.stage, known.line.title.as_str()), (Stage::Ready, "Do a"));
    answer(&world, &first.tasks[0], true).unwrap();
    assert!(matches!(ask(vec![because("a"), after("d", &["a"])]), Err(Error::Invalid(_))));
    assert_eq!(ask(vec![because("a")]).unwrap().existed[0].stage, Stage::Dropped);
}

/// Scenario: agent-tasks: An agent finishes first and then asks
fn finish_and_then_ask<S: Store>(world: World<S>) {
    let me = agent("writer");
    let mut task = world.assign(vec![new("start")]).remove(0);
    for depth in 1..=10 {
        world.finish(&me, &task);
        let next = world.try_assign(&me, vec![new("next")], None).unwrap().remove(0);
        let made = world.task(&next);
        assert_eq!((made.depth, made.parent), (depth, None), "a parent would be a guess");
        task = next;
    }
    let held = world.claim_named(&me, &task).unwrap().held;
    world.push(&me, &done(&held)).unwrap();
    assert!(matches!(world.try_assign(&me, vec![new("n")], None), Err(Error::Invalid(_))));
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    let ask = Assign { tasks: vec![new("n")], from: None };
    assert!(block_on(fresh.assign(&me, &ask)).is_err(), "also after a restart");
    world.assign(vec![new("by-a-person")]);
    world.later(24 * 60 + 1);
    let next = world.try_assign(&me, vec![new("tomorrow")], None).unwrap().remove(0);
    assert_eq!(world.task(&next).depth, 0);
}

/// Scenario: agent-tasks: An agent asks for very many tasks
fn very_many_tasks<S: Store>(world: World<S>) {
    let me = agent("planner");
    let many = || (0..200).map(|n| new(&format!("t{n}"))).collect::<Vec<_>>();
    let first = world.try_assign(&me, many(), None).unwrap();
    for _ in 1..5 {
        world.try_assign(&me, many(), None).unwrap();
    }
    let refused = world.try_assign(&me, vec![new("one")], None).unwrap_err().to_string();
    assert!(refused.contains("1000") && refused.contains("person"), "{refused}");
    (0..5).for_each(|_| drop(world.assign(many())));
    world.finish(&agent("writer"), &first[0]);
    world.assign(vec![new("one")]);
    world.try_assign(&me, vec![new("one")], None).unwrap();
}

/// Scenario: agent-tasks: A request is too large
fn too_large<S: Store>(world: World<S>) {
    let me = agent("writer");
    let task = world.assign(vec![new("start")]).remove(0);
    let held = world.claim(&me).unwrap().held;
    let before = world.last();
    let keys = |count: usize| (0..count).map(|n| key(&format!("k/{n}"))).collect::<Vec<_>>();
    let input = |key| Input { key, version: None, newest: false };
    let long = "x".repeat(20_001);
    for (limit, wrong) in [
        ("200", NewTask { title: "x".repeat(201), ..new("a") }),
        ("20000", NewTask { goal: long.clone(), ..new("a") }),
        ("20000", NewTask { reason: Some(long.clone()), ..new("a") }),
        ("50", NewTask { locks: keys(51), ..new("a") }),
        ("100", NewTask { inputs: keys(101).into_iter().map(input).collect(), ..new("a") }),
        ("200", NewTask { after: keys(201).iter().map(Key::to_string).collect(), ..new("a") }),
    ] {
        let refused = world.try_assign(&ana(), vec![wrong], None).unwrap_err().to_string();
        assert!(refused.contains(limit), "{refused}");
    }
    let ask = Ask { held: held.clone(), question: long.clone(), questions: Vec::new() };
    assert!(block_on(world.team.ask(&me, &ask)).unwrap_err().to_string().contains("artifact"));
    let give_up = GiveUp { held: held.clone(), note: long.clone(), drop: false };
    assert!(matches!(block_on(world.team.give_up(&me, &give_up)), Err(Error::Invalid(_))));
    assert!(matches!(world.push(&me, &Push { note: long, ..done(&held) }), Err(Error::Invalid(_))));
    let many: Vec<_> = (0..20_000).map(|n| new(&format!("t{n}"))).collect();
    // The best of five, because a busy computer can hold up any one of them.
    let tries = (0..5).map(|_| {
        let many = many.clone();
        let start = Instant::now();
        let refused = world.try_assign(&me, many, Some(&held)).unwrap_err().to_string();
        let took = start.elapsed();
        assert!(refused.contains("200"), "{refused}");
        took
    });
    let best = tries.min().unwrap();
    assert!(best < Duration::from_millis(200), "{best:?}");
    assert_eq!(world.last(), before);
    let made: Vec<_> = (0..150).map(|n| new(&format!("t{n}"))).collect();
    let held = {
        let next = Push { next: made, ..nothing(Some(&held)) };
        world.push(&me, &next).unwrap().held.unwrap()
    };
    let refused = world.try_assign(&me, (0..51).map(|n| new(&format!("u{n}"))).collect(), Some(&held));
    assert!(refused.unwrap_err().to_string().contains("50 more"), "it says how many are left");
    assert_eq!(world.task(&task).asked, 150);
}

/// Scenario: agent-tasks: A person looks at the inbox
fn a_person_looks<S: Store>(world: World<S>) {
    let me = agent("writer");
    let task = world.assign(vec![new("only")]).remove(0);
    let held = world.claim(&me).unwrap().held;
    block_on(world.team.ask(&me, &Ask { held, question: "Which one?".into(), questions: Vec::new() }))
        .unwrap();
    let price = json!({"key": "price", "set": {"value": 1, "kind": "observed"}});
    world.push(&me, &Push { facts: vec![price], ..one("report", None, "draft") }).unwrap();
    world.put("known", fact(json!(1), Status::Supported));
    let shown = || block_on(world.team.inbox(&ana())).unwrap().person.unwrap();
    let ForPerson { questions, questions_total, artifacts, artifacts_total, facts, facts_total, .. } =
        shown();
    assert_eq!((&questions[0].key, questions_total), (&task, 1));
    assert_eq!((artifacts, artifacts_total), (vec![at("report", 1)], 1));
    assert_eq!((facts, facts_total), (vec![at("price", 1)], 1));
    for who in [&me, &Who { role: Role::Manage, ..me.clone() }, &who("people/ben", Role::Work, "page")] {
        assert_eq!(block_on(world.team.inbox(who)).unwrap().person, None);
    }
    world.judge("report", 1, Act::Refuse);
    world.judge("price", 1, Act::Approve);
    answer(&world, &task, false).unwrap();
    assert_eq!(shown(), ForPerson::default());
    world.push(&me, &one("report", Some(1), "better")).unwrap();
    assert_eq!(shown().artifacts, [at("report", 2)]);
}

/// Scenario: agent-tasks: The board shows who asked
fn who_asked<S: Store>(world: World<S>) {
    let me = agent("planner");
    let mine = NewTask { agent: Some(key("agents/writer")), ..new("mine") };
    let mine = world.try_assign(&me, vec![mine], None).unwrap();
    let theirs = world.assign(vec![new("a"), new("b"), new("c")]);
    world.finish(&agent("writer"), &theirs[0]);
    let board = |ask: &BoardAsk| block_on(world.team.board(&me, ask)).unwrap();
    let asked = board(&BoardAsk { asked_by: Some("agents/planner".into()), ..BoardAsk::default() });
    assert_eq!((asked.total, &asked.lines[0].line.key), (1, &mine[0]));
    assert_eq!((asked.counts[&Stage::Ready], asked.agents.len()), (3, 0));
    let all = board(&BoardAsk { names: true, ..BoardAsk::default() });
    assert_eq!(all.askers, [("agents/planner".into(), 1), ("people/ana".into(), 2)].into());
    assert_eq!(all.agents, [("agents/writer".into(), 1)].into());
    let news = block_on(world.team.changed(&me, all.upto, 10)).unwrap();
    assert!(news.changed.is_empty(), "the board holds all of it");
}

/// Scenario: agent-tasks: Someone asks where an artifact comes from
fn where_it_comes_from<S: Store>(world: World<S>) {
    let me = agent("writer");
    world.push(&me, &one("agents/writer", None, "I write")).unwrap();
    world.judge("agents/writer", 1, Act::Approve);
    world.put("price", fact(json!(1), Status::Supported));
    let input = Input { key: key("price"), version: None, newest: false };
    let tasks =
        world.assign(vec![NewTask { inputs: vec![input], ..new("first") }, after("second", &["first"])]);
    let first = world.claim(&me).unwrap().held;
    let half = Push { held: Some(first), ..one("report", None, "half") };
    let first = world.push(&me, &half).unwrap().held.unwrap();
    let mut forged = fact(made("forged", None, "").artifact, Status::Proposed);
    forged.evidence = vec![Evidence { source: tasks[0].to_string(), quote: None }];
    world.put("forged", forged);
    world.push(&me, &Push { held: Some(first), done: true, ..one("report", Some(1), "whole") }).unwrap();
    let second = world.claim(&other()).unwrap().held;
    world
        .push(&other(), &Push { held: Some(second), done: true, ..one("report", Some(2), "better") })
        .unwrap();
    world.push(&ana(), &one("report", Some(3), "by hand")).unwrap();

    let origins = block_on(world.team.made_by(&me, &key("report"))).unwrap();
    let short: Vec<_> = origins
        .iter()
        .map(|one| {
            (one.version.0, &one.task, one.by.as_str(), one.agent.as_ref().map(|agent| agent.version.0))
        })
        .collect();
    assert_eq!(
        short,
        [
            (3, &tasks[1], "agents/other", None),
            (2, &tasks[0], "agents/writer", Some(1)),
            (1, &tasks[0], "agents/writer", Some(1)),
        ]
    );
    let inputs = |n: usize| -> Vec<_> {
        origins[n].inputs.iter().map(|input| (input.key.as_str(), input.version.unwrap().0)).collect()
    };
    assert_eq!((inputs(0), inputs(1)), (vec![("report", 2)], vec![("price", 1)]));
    assert_eq!(origins[0].instance, "two");
    let forged = block_on(world.team.made_by(&me, &key("forged"))).unwrap();
    assert!(forged.is_empty(), "the task does not know it: {forged:?}");
    assert!(matches!(block_on(world.team.made_by(&me, &key("none"))), Err(Error::NotFound(_))));
}

fn no_longer_an_artifact<S: Store>(world: World<S>) {
    let me = agent("writer");
    world.push(&me, &one("report", None, "draft")).unwrap();
    let waits = |team: &Team<S>| block_on(team.outbox(&me)).unwrap().waits_for_approval;
    assert_eq!(waits(&world.team), [at("report", 1)]);
    world.put("report", fact(json!(5), Status::Supported));
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    for team in [&world.team, &fresh] {
        assert!(waits(team).is_empty());
    }
}

fn a_mark_beside_others<S: Store>(world: World<S>) {
    let sly = json!({"key": "agents/x", "set": {"value": {"_artifact": {}, "x": 1}, "kind": "asserted"}});
    let refused = world.push(&agent("writer"), &Push { facts: vec![sly], ..nothing(None) });
    assert!(matches!(refused, Err(Error::Invalid(_))), "{refused:?}");
}

/// A vault is the store where a person can break one file.
///
/// Scenario: agent-tasks: An input cannot be read
#[test]
fn an_input_that_nobody_can_read() {
    let folder = tempfile::tempdir().unwrap();
    let world = common::in_a_vault(&folder);
    world.put("notes/in", fact(json!(5), Status::Supported));
    let input = Input { key: key("notes/in"), version: None, newest: false };
    let bad = world.assign(vec![NewTask { inputs: vec![input], ..new("bad") }]).remove(0);
    world.later(1);
    let good = world.assign(vec![new("good")]).remove(0);
    let file = folder.path().join("notes/in.md");
    let whole = std::fs::read_to_string(&file).unwrap();
    let save = |text: &str| {
        std::fs::write(&file, text).unwrap();
        for args in [&["add", "-A"][..], &["commit", "-qm", "By hand"]] {
            let done =
                std::process::Command::new("git").arg("-C").arg(folder.path()).args(args).output().unwrap();
            assert!(done.status.success(), "{done:?}");
        }
    };
    save("---\nvalue: 5\nkind: nonsense\nstatus: supported\n---\n");
    let me = agent("writer");
    let line = |task: &Key| block_on(world.team.task(&me, task)).unwrap().line;
    let shown = line(&bad);
    assert_eq!(shown.stage, Stage::Waiting);
    assert!(format!("{:?}", shown.line.state).contains("notes/in"), "{shown:?}");
    assert_eq!(world.claim(&me).unwrap().held.task, good);
    assert!(world.claim(&me).is_none());
    assert!(matches!(world.claim_named(&me, &bad), Err(Error::NotReady { .. })));
    save(&whole.replace("5", "6"));
    assert_eq!(line(&bad).stage, Stage::Ready, "it goes on as soon as someone repairs the input");
    save("---\nvalue: 5\nkind: nonsense\nstatus: supported\n---\n");
    answer(&world, &bad, true).unwrap();
    assert_eq!(line(&bad).stage, Stage::Dropped);
}

/// A store from which one row was lost, as a damaged disk would do it.
#[test]
fn a_damaged_row_stops_nobody() {
    let folder = tempfile::tempdir().unwrap();
    let world = common::in_a_file(&folder);
    let task = world.assign(vec![new("only")]).remove(0);
    world.put("notes/unrelated", fact(json!(5), Status::Supported));
    damage(&folder.path().join("facts.db"), "notes/unrelated");
    let me = agent("writer");
    assert_eq!(world.claim(&me).unwrap().held.task, task);
    let news = block_on(world.team.changed(&me, factkeep_contract::CommitId(0), 10)).unwrap();
    assert_eq!(news.unreadable[0].key, key("notes/unrelated"));
}

/// A tip helps, but no task needs it. So a damaged one, or one whose approval nobody can read, is left out.
#[test]
fn a_damaged_tip_stops_nobody() {
    let folder = tempfile::tempdir().unwrap();
    let world = common::in_a_file(&folder);
    let books = ["tips/a", "tips/b", "tips/c"];
    for name in books {
        let parts = json!({"title": name, "when": "Always", "do": "It", "why": "So", "ends_if": "Never"});
        let book = Made { key: key(name), saw: None, artifact: json!({"_tip": parts}) };
        world.push(&agent("writer"), &Push { artifacts: vec![book], ..nothing(None) }).unwrap();
        world.judge(name, 1, Act::Approve);
    }
    world.assign(["t1", "t2"].map(new).to_vec());
    let given = |team: &Team<_>| -> Vec<String> {
        let claimed = block_on(team.claim(&agent("reader"), &ClaimAsk::default())).unwrap().unwrap();
        claimed.tips.iter().map(|one| one.key.to_string()).collect()
    };
    block_on(world.team.inbox(&ana())).unwrap();
    let file = folder.path().join("facts.db");
    damage(&file, books[0]);
    damage(&file, "sys/reviews/tips/b/decision");
    assert_eq!(given(&world.team), [books[2]], "for a program that ran before the damage");
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    assert_eq!(given(&fresh), [books[2]], "for one that starts after it");
}

/// Scenario: agent-tasks: A task before it cannot be read
#[test]
fn a_task_before_it_is_damaged() {
    let folder = tempfile::tempdir().unwrap();
    let world = common::in_a_file(&folder);
    let tasks = world.assign(vec![new("first"), after("second", &["first"])]);
    let file = folder.path().join("facts.db");
    let whole = set_row(&file, tasks[0].as_str(), "{bad");
    let refused = answer(&world, &tasks[1], false).unwrap_err().to_string();
    assert!(refused.contains(tasks[0].as_str()) && refused.contains("Repair"), "{refused}");
    assert_eq!(world.task(&tasks[1]).after, [tasks[0].clone()]);
    set_row(&file, tasks[0].as_str(), &whole);
    assert_eq!(stage(&world, &tasks[1]), Stage::Blocked);
    set_row(&file, tasks[0].as_str(), "{bad");
    answer(&world, &tasks[1], true).unwrap();
}

/// A copy of the database is put back after a damage. No commit says so.
/// Scenario: agent-tasks: An input cannot be read
#[test]
fn a_repaired_row_counts_again() {
    let folder = tempfile::tempdir().unwrap();
    let world = common::in_a_file(&folder);
    world.put("notes/in", fact(json!(5), Status::Supported));
    let inputs = vec![Input { key: key("notes/in"), version: None, newest: false }];
    let tasks = world.assign(vec![NewTask { inputs, ..new("one") }, new("two")]);
    let file = folder.path().join("facts.db");
    for name in ["notes/in", tasks[1].as_str()] {
        let whole = set_row(&file, name, "{bad");
        let team = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
        let ready = || block_on(team.inbox(&agent("writer"))).unwrap().ready_total;
        assert_eq!(ready(), 1, "{name} cannot be read");
        set_row(&file, name, &whole);
        assert_eq!(ready(), 2, "{name} can be read again");
    }
}

/// The exact old text comes back, so there is nothing new to tell.
/// Scenario: agent-tasks: An input cannot be read
#[test]
fn a_restored_file_counts_again() {
    let folder = tempfile::tempdir().unwrap();
    let world = common::in_a_vault(&folder);
    world.put("notes/in", fact(json!(5), Status::Supported));
    let inputs = vec![Input { key: key("notes/in"), version: None, newest: false }];
    let task = world.assign(vec![NewTask { inputs, ..new("one") }]).remove(0);
    let ready = || block_on(world.team.inbox(&agent("writer"))).unwrap().ready_total;
    assert_eq!(ready(), 1);
    for name in ["notes/in", task.as_str()] {
        let file = folder.path().join(format!("{name}.md"));
        let whole = std::fs::read_to_string(&file).unwrap();
        std::fs::write(&file, "---\nvalue: 5\nkind: nonsense\nstatus: supported\n---\n").unwrap();
        assert_eq!(ready(), 0, "{name} cannot be read");
        std::fs::write(&file, whole).unwrap();
        assert_eq!(ready(), 1, "{name} can be read again");
    }
}

fn damage(file: &std::path::Path, key: &str) {
    set_row(file, key, "{bad");
}

/// Changes what a row holds, and gives what it held.
fn set_row(file: &std::path::Path, key: &str, fact: &str) -> String {
    let store = rusqlite::Connection::open(file).unwrap();
    let mut names = store.prepare("SELECT name, sql FROM sqlite_master WHERE type = 'trigger'").unwrap();
    let triggers: Vec<(String, String)> =
        names.query_map([], |row| Ok((row.get(0)?, row.get(1)?))).unwrap().map(Result::unwrap).collect();
    for (name, _) in &triggers {
        store.execute_batch(&format!("DROP TRIGGER {name}")).unwrap();
    }
    let before =
        store.query_row("SELECT fact FROM versions WHERE key = ?1", [key], |row| row.get(0)).unwrap();
    assert_eq!(store.execute("UPDATE versions SET fact = ?2 WHERE key = ?1", [key, fact]).unwrap(), 1);
    for (_, sql) in &triggers {
        store.execute_batch(sql).unwrap();
    }
    before
}

/// A store that answers slowly and gives fewer changes at once than it was asked for, as one over a network may.
struct Few {
    store: MemoryStore,
    at_once: usize,
    wait: Duration,
    asked: AtomicUsize,
}

impl Few {
    fn new(clock: Clock, at_once: usize, wait: u64) -> Self {
        let store = MemoryStore::new(clock);
        Self { store, at_once, wait: Duration::from_millis(wait), asked: AtomicUsize::new(0) }
    }
}

impl Store for Few {
    async fn get_many(
        &self,
        keys: &[Key],
        at: At,
    ) -> Result<Vec<Option<factkeep_contract::Record>>, factkeep_contract::StoreError> {
        self.store.get_many(keys, at).await
    }
    async fn history(
        &self,
        keys: &[Key],
        at: At,
    ) -> Result<Vec<Vec<factkeep_contract::Record>>, factkeep_contract::StoreError> {
        self.store.history(keys, at).await
    }
    async fn scan(
        &self,
        scope: Option<&Key>,
        page: factkeep_contract::Page,
        at: At,
    ) -> Result<Vec<Key>, factkeep_contract::StoreError> {
        self.store.scan(scope, page, at).await
    }
    async fn apply(
        &self,
        commit: Commit,
    ) -> Result<factkeep_contract::Committed, factkeep_contract::StoreError> {
        self.store.apply(commit).await
    }
    async fn changed(
        &self,
        after: factkeep_contract::CommitId,
        limit: usize,
    ) -> Result<factkeep_contract::Changed, factkeep_contract::StoreError> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(self.wait);
        self.store.changed(after, limit.min(self.at_once)).await
    }
}

/// A page is saved however far the lists are, so a write may not take in all news first. Only a mandate asks for that,
/// and here is none that a person approved.
#[test]
fn a_write_without_a_mandate_reads_no_news() {
    let world = common::over(|clock| Few::new(clock, 2, 0));
    let write = |team: &Team<Few>, name: &str| {
        let fact = Fact::new(json!(4), Kind::Asserted, Status::Proposed);
        let expected = vec![Expected { key: key(name), version: None }];
        block_on(team.write(&common::ana(), vec![Write::new(key(name), fact)], expected)).unwrap();
    };
    for n in 0..7 {
        write(&world.team, &format!("teas/t{n}"));
    }
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    let before = world.store.asked.load(Ordering::SeqCst);
    write(&fresh, "teas/one-more");
    assert_eq!(
        world.store.asked.load(Ordering::SeqCst) - before,
        0,
        "it took in the news of the whole space"
    );
}

#[test]
fn a_store_may_give_a_few_at_a_time() {
    let world = common::over(|clock| Few::new(clock, 2, 0));
    let mut all: Vec<Key> = Vec::new();
    for n in 0..7 {
        all.extend(world.assign(vec![new(&format!("t{n}"))]));
        world.later(1);
    }
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    assert_eq!(block_on(fresh.inbox(&agent("writer"))).unwrap().ready_total, all.len());
}

#[test]
fn a_task_keeps_no_endless_notes() {
    let world = common::in_memory();
    let task = world.assign(vec![new("only")]).remove(0);
    let me = agent("writer");
    for _ in 0..5 {
        let held = world.claim(&me).unwrap().held;
        block_on(world.team.ask(&me, &Ask { held, question: "?".repeat(15_000), questions: Vec::new() }))
            .unwrap();
        answer(&world, &task, false).unwrap();
    }
    let note = Task::read(&world.get(task.as_str()).unwrap().fact).unwrap().note;
    assert!(note.len() < 45_000, "{}", note.len());
    assert!(note.contains("Because I say so"));
}

/// After a restart, everyone asks at once. Each reading of everything takes long, so they share one.
#[test]
fn many_start_together() {
    let world = common::over(|clock| Few::new(clock, 5_000, 30));
    world.assign((0..100).map(|n| new(&format!("t{n}"))).collect());
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    let before = world.store.asked.load(Ordering::SeqCst);
    let start = Barrier::new(50);
    std::thread::scope(|scope| {
        for n in 0..50 {
            let (fresh, start) = (&fresh, &start);
            scope.spawn(move || {
                let me = who("agents/writer", Role::Work, &format!("i{n}"));
                start.wait();
                assert_eq!(block_on(fresh.inbox(&me)).unwrap().ready_total, 100);
            });
        }
    });
    let asked = world.store.asked.load(Ordering::SeqCst) - before;
    assert!(asked <= 20, "the store was asked {asked} times");
}
