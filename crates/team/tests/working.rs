//! Asking for tasks, giving back what was made, and seeing where the work stands.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::collections::BTreeSet;
use std::sync::Arc;

use common::{World, after, agent, ana, at, block_on, done, in_a_file, key, made, new, nothing, who};
use factkeep_app::Facts;
use factkeep_contract::{CommitId, Fact, Input, Key, Kind, State, Status, Store, Version};
use factkeep_store_sqlite::SqliteStore;
use factkeep_team::shapes::{Answer, BoardAsk, GiveUp, Held, NewTask, Push, Role, Stage};
use factkeep_team::{Error, Team};
use serde_json::json;

over_both! {
    a_sequence
    a_fan_out
    many_requests_at_once
    a_circle
    a_dropped_task_before
    one_reason
    tasks_make_tasks
    a_hidden_parent
    two_artifacts_moved
    work_leads_back
    edited_together
    all_in_one_commit
    missing_bytes
    a_false_role
    a_reader
    an_accepted_fact
    the_same_again
    below_sys
    inbox_and_outbox
    the_approved_agent
    the_whole_chain
    board_in_pages
    watching
}

fn person_says(value: i64) -> Fact {
    Fact::new(value, Kind::Asserted, Status::Supported)
}

fn input(name: &str) -> Input {
    Input { key: key(name), version: None, newest: false }
}

/// Scenario: agent-tasks: A sequence
fn a_sequence<S: Store>(world: World<S>) {
    let tasks = world.assign(vec![after("second", &["first"]), new("first")]);
    let me = agent("writer");
    let first = world.claim(&me).unwrap();
    assert_eq!(first.held.task, tasks[1]);
    assert!(world.claim(&me).is_none());
    let refused = world.claim_named(&me, &tasks[0]).unwrap_err().to_string();
    assert!(refused.contains(tasks[1].as_str()), "{refused}");

    // A part first, then a better version of it, and only the last one counts.
    let part = Push { artifacts: vec![made("notes/a", None, "half")], ..nothing(Some(&first.held)) };
    let held = world.push(&me, &part).unwrap().held.unwrap();
    assert!(world.claim(&me).is_none(), "a part does not finish a task");
    let whole = Push { artifacts: vec![made("notes/a", Some(1), "whole")], ..done(&held) };
    let pushed = world.push(&me, &whole).unwrap();
    assert_eq!((pushed.written, pushed.held), (vec![at("notes/a", 2)], None));

    let second = world.claim(&me).unwrap();
    assert_eq!(second.held.task, tasks[0]);
    let inputs: Vec<_> = second.task.inputs.iter().map(|input| (input.key.as_str(), input.version)).collect();
    assert_eq!(inputs, [("notes/a", Some(Version(2)))]);

    // A task can also come after one that was asked for long ago.
    let third = world.assign(vec![after("third", &[tasks[0].as_str()])]).remove(0);
    assert!(matches!(world.claim_named(&me, &third), Err(Error::NotReady { .. })));
}

/// Scenario: agent-tasks: A fan-out
fn a_fan_out<S: Store>(world: World<S>) {
    let names: Vec<String> = (0..199).map(|n| format!("part-{n}")).collect();
    let mut tasks = vec![after("all", &names.iter().map(String::as_str).collect::<Vec<_>>())];
    tasks.extend(names.iter().map(|name| new(name)));
    let before = world.last();
    let keys = world.assign(tasks);
    assert_eq!(world.last(), CommitId(before.0 + 1), "all of them in one commit");
    let me = agent("writer");
    for n in 0..199 {
        let claimed = world.claim(&me).unwrap();
        assert_ne!(claimed.held.task, keys[0], "after {n} of 199");
        let artifact = made(&format!("parts/{n}"), None, "part");
        world.push(&me, &Push { artifacts: vec![artifact], ..done(&claimed.held) }).unwrap();
    }
    let last = world.claim(&me).unwrap();
    assert_eq!(last.held.task, keys[0]);
    let inputs: BTreeSet<_> = last.task.inputs.iter().map(|input| (&input.key, input.version)).collect();
    assert_eq!(inputs.len(), 199);
    assert!(inputs.iter().all(|(_, version)| *version == Some(Version(1))));
}

/// One instance can ask for the same thing many times within one tick of the clock.
fn many_requests_at_once<S: Store>(world: World<S>) {
    let keys: BTreeSet<Key> = (0..150).flat_map(|_| world.assign(vec![new("same")])).collect();
    assert_eq!(keys.len(), 150);
}

/// Scenario: agent-tasks: Tasks wait for each other
fn a_circle<S: Store>(world: World<S>) {
    let before = world.last();
    let circle = vec![new("free"), after("a", &["c"]), after("b", &["a"]), after("c", &["b", "free"])];
    let refused = world.try_assign(&ana(), circle, None).unwrap_err();
    let text = refused.to_string();
    assert!(matches!(refused, Error::Invalid(_)));
    assert!(["`a`", "`b`", "`c`"].iter().all(|name| text.contains(name)) && !text.contains("free"), "{text}");
    for wrong in [
        vec![after("me", &["me"])],
        vec![after("a", &["nobody"])],
        vec![after("a", &["sys/tasks/nobody"])],
        vec![new("a"), new("a")],
        vec![new("Not A Name")],
        vec![new("a"), NewTask { title: " ".into(), ..new("b") }],
        vec![NewTask { inputs: vec![input("nothing/here")], ..new("a") }],
        vec![NewTask { locks: vec![key("sys/tasks")], ..new("a") }],
        vec![NewTask { agent: Some(key("reports/a")), ..new("a") }],
        (0..201).map(|n| new(&format!("t{n}"))).collect(),
    ] {
        let refused = world.try_assign(&ana(), wrong.clone(), None);
        assert!(matches!(refused, Err(Error::Invalid(_))), "{refused:?} for {:?}", wrong[0]);
    }
    assert_eq!(world.last(), before, "something was written");
}

/// Scenario: agent-tasks: A task before it was dropped
fn a_dropped_task_before<S: Store>(world: World<S>) {
    let tasks = world.assign(vec![new("a"), new("b"), after("both", &["a", "b"])]);
    let me = agent("writer");
    let claimed = world.claim_named(&me, &tasks[0]).unwrap();
    let drop = GiveUp { held: claimed.held, note: "No data".into(), drop: true };
    block_on(world.team.give_up(&me, &drop)).unwrap();
    let story = block_on(world.team.task(&me, &tasks[2])).unwrap();
    assert_eq!(story.line.stage, Stage::Waiting);
    assert!(matches!(&story.line.line.state, State::Waiting(why) if why.contains(tasks[0].as_str())));

    let go = Answer {
        task: tasks[2].clone(),
        saw: Version(1),
        text: "Without it".into(),
        drop: false,
        answers: Vec::new(),
    };
    let line = block_on(world.team.answer(&ana(), &go)).unwrap();
    assert_eq!((line.state, line.blocked_by), (State::Open, vec![tasks[1].clone()]));
    world.finish(&me, &tasks[1]);
    world.finish(&me, &tasks[2]);
    let after_dropped = world.try_assign(&ana(), vec![after("late", &[tasks[0].as_str()])], None);
    assert!(matches!(after_dropped, Err(Error::Invalid(_))));
}

/// Scenario: agent-tasks: The same reason comes twice
fn one_reason<S: Store>(world: World<S>) {
    let asked = |name: &str| NewTask { reason: Some("Issue #17: totals are wrong".into()), ..new(name) };
    let keys: BTreeSet<Key> = std::thread::scope(|scope| {
        let one = |n: usize| {
            let (world, asked) = (&world, &asked);
            scope.spawn(move || {
                let me = who("agents/watcher", Role::Work, &format!("i{n}"));
                world.try_assign(&me, vec![asked(&format!("t{n}")), new("extra")], None).unwrap().remove(0)
            })
        };
        let threads: Vec<_> = (0..20).map(one).collect();
        threads.into_iter().map(|thread| thread.join().unwrap()).collect()
    });
    assert_eq!(keys.len(), 1);
    let task = keys.into_iter().next().unwrap();
    assert_eq!(world.get(task.as_str()).unwrap().version, Version(1));
    world.finish(&agent("fixer"), &task);
    assert_eq!(world.assign(vec![asked("again")]), [task], "also when it is long done");
    assert!(matches!(world.try_assign(&ana(), vec![asked("a"), asked("b")], None), Err(Error::Invalid(_))));
}

/// Scenario: agent-tasks: Tasks make tasks
fn tasks_make_tasks<S: Store>(world: World<S>) {
    let me = agent("writer");
    let mut task = world.assign(vec![new("start")]).remove(0);
    for depth in 1..=10 {
        let claimed = world.claim_named(&me, &task).unwrap();
        let push = Push { next: vec![new("deeper")], ..done(&claimed.held) };
        let next = world.push(&me, &push).unwrap().tasks.remove(0);
        let made = world.task(&next);
        assert_eq!((made.depth, made.parent), (depth, Some(task)));
        task = next;
    }
    let deepest = world.claim_named(&me, &task).unwrap();
    let push = Push { next: vec![new("deeper")], ..done(&deepest.held) };
    let refused = world.push(&me, &push).unwrap_err().to_string();
    assert!(refused.contains("10") && refused.contains("person"), "{refused}");
    assert!(matches!(world.state(&task), State::Claimed(_)), "nothing was written");

    let wide = world.assign(vec![new("wide")]).remove(0);
    let claimed = world.claim_named(&me, &wide).unwrap();
    let many = |count: usize| (0..count).map(|n| new(&format!("t{n}"))).collect::<Vec<_>>();
    let first = Push { next: many(150), ..nothing(Some(&claimed.held)) };
    let held = world.push(&me, &first).unwrap().held.unwrap();
    let refused = world.try_assign(&me, many(51), Some(&held)).unwrap_err().to_string();
    assert!(refused.contains("200") && refused.contains("person"), "{refused}");
    world.try_assign(&me, many(50), Some(&held)).unwrap();
    assert_eq!(world.task(&wide).asked, 200);
}

/// Scenario: agent-tasks: An agent hides where a task comes from
fn a_hidden_parent<S: Store>(world: World<S>) {
    let me = agent("writer");
    world.assign(vec![new("start")]);
    let claimed = world.claim(&me).unwrap();
    assert!(matches!(world.try_assign(&me, vec![new("hidden")], None), Err(Error::Invalid(_))));
    let push = Push { next: vec![new("hidden")], ..nothing(None) };
    assert!(matches!(world.push(&me, &push), Err(Error::Invalid(_))));
    world.try_assign(&me, vec![new("open")], Some(&claimed.held)).unwrap();
}

/// Scenario: agent-tasks: Two artifacts moved
fn two_artifacts_moved<S: Store>(world: World<S>) {
    let me = agent("writer");
    let three = |saw: Option<u64>, text| ["a", "b", "c"].map(|name| made(name, saw, text)).to_vec();
    world.push(&me, &Push { artifacts: three(None, "one"), ..nothing(None) }).unwrap();
    let two = vec![made("a", Some(1), "theirs"), made("c", Some(1), "theirs")];
    world.push(&agent("other"), &Push { artifacts: two, ..nothing(None) }).unwrap();
    world.assign(vec![new("edit")]);
    let claimed = world.claim(&me).unwrap();
    let before = world.last();
    let mut artifacts = three(Some(1), "mine");
    artifacts.push(made("new", None, "mine"));
    let Err(Error::Conflict(moved)) = world.push(&me, &Push { artifacts, ..done(&claimed.held) }) else {
        panic!("a conflict was not seen")
    };
    let moved: Vec<_> = moved.iter().map(|one| (one.key.as_str(), one.saw, one.now)).collect();
    assert_eq!(moved, [("a", Some(Version(1)), Some(Version(2))), ("c", Some(Version(1)), Some(Version(2)))]);
    assert_eq!(world.last(), before);
    let known = Push { artifacts: vec![made("b", None, "new?")], ..done(&claimed.held) };
    assert!(matches!(world.push(&me, &known), Err(Error::Conflict(_))));
}

/// Scenario: agent-tasks: Work leads back to its sources
fn work_leads_back<S: Store>(world: World<S>) {
    world.put("price", person_says(1));
    let task = NewTask { inputs: vec![input("price")], ..new("report") };
    let task = world.assign(vec![task]).remove(0);
    let me = agent("writer");
    let claimed = world.claim(&me).unwrap();
    world.push(&me, &Push { artifacts: vec![made("report", None, "1")], ..done(&claimed.held) }).unwrap();
    let report = world.get("report").unwrap();
    assert_eq!(report.fact.rests_on, [at("price", 1)]);
    assert_eq!(report.fact.evidence[0].source, task.as_str());
    assert_eq!(report.fact.status, Status::Proposed);
    assert_eq!(
        (report.by.agent.as_deref(), report.by.session.as_deref()),
        (Some("agents/writer"), Some("one"))
    );

    let facts = Facts::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    let reasons = || block_on(facts.get(&[key("report")])).unwrap().remove(0).unwrap().reasons;
    assert_eq!(reasons(), [factkeep_app::Reason::Proposed]);
    world.put("price", person_says(2));
    assert!(reasons().contains(&factkeep_app::Reason::Stale { sources: vec![key("price")] }));
}

fn edited_together<S: Store>(world: World<S>) {
    let me = agent("writer");
    let both = |saw, text| vec![made("a", saw, text), made("b", saw, text)];
    world.push(&me, &Push { artifacts: both(None, "one"), ..nothing(None) }).unwrap();
    let task = NewTask { inputs: vec![input("a"), input("b"), input("price")], ..new("edit") };
    world.put("price", person_says(1));
    world.assign(vec![task]);
    let claimed = world.claim(&me).unwrap();
    world.push(&me, &Push { artifacts: both(Some(1), "two"), ..done(&claimed.held) }).unwrap();
    for name in ["a", "b"] {
        assert_eq!(world.get(name).unwrap().fact.rests_on, [at("price", 1)], "{name}");
    }
}

/// Scenario: agent-tasks: A push ends a task and asks for the next
fn all_in_one_commit<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("start")]).remove(0);
    let me = agent("writer");
    let claimed = world.claim(&me).unwrap();
    let before = world.last();
    let total = json!({"key": "total", "set": {"value": 5, "kind": "derived", "rests_on": ["report"]}});
    let push = Push {
        artifacts: vec![made("report", None, "five")],
        facts: vec![total],
        next: vec![new("check"), after("send", &["check", task.as_str()])],
        ..done(&claimed.held)
    };
    let pushed = world.push(&me, &push).unwrap();
    assert_eq!(world.last(), CommitId(before.0 + 1));
    assert_eq!(pushed.written, [at("report", 1), at("total", 1)]);
    assert_eq!(world.get("total").unwrap().fact.rests_on, [at("report", 1)]);
    let old = world.task(&task);
    assert_eq!(
        (old.state, old.outputs, old.asked, old.note.as_str()),
        (State::Done, pushed.written, 2, "Finished")
    );
    let next = world.task(&pushed.tasks[1]);
    assert_eq!((next.parent, next.after), (Some(task.clone()), vec![pushed.tasks[0].clone(), task]));
    assert_eq!(next.asked_by, "agents/writer");
}

/// Scenario: agent-tasks: Bytes are missing
fn missing_bytes<S: Store>(world: World<S>) {
    let missing = |key: &Key, _: &serde_json::Value| match key.as_str() {
        "bad" => Err("`logo.png` was not sent".to_owned()),
        _ => Ok(()),
    };
    let team = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock)).with_files(missing);
    let push = Push { artifacts: vec![made("good", None, ""), made("bad", None, "")], ..nothing(None) };
    let refused = block_on(team.push(&agent("writer"), &push)).unwrap_err();
    assert!(refused.to_string().contains("logo.png"), "{refused}");
    assert_eq!(world.last(), CommitId(0));
}

/// Scenario: agent-tasks: An agent claims to be more
fn a_false_role<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("only")]).remove(0);
    let answer = Answer { task, saw: Version(1), text: "Go".into(), drop: true, answers: Vec::new() };
    for role in [Role::Approve, Role::Manage] {
        let me = who("agents/writer", role, "one");
        let refused = block_on(world.team.answer(&me, &answer)).unwrap_err();
        assert!(matches!(refused, Error::Forbidden { has: Role::Work, .. }), "{refused:?}");
        world.push(&me, &Push { artifacts: vec![made("a", None, "mine")], ..nothing(None) }).ok();
        assert_eq!(world.get("a").unwrap().fact.status, Status::Proposed);
    }
    let unusable = who("agents/writer", Role::Work, "one\ntwo");
    assert!(world.push(&unusable, &nothing(None)).is_err());
}

/// Scenario: agent-tasks: A reader writes
fn a_reader<S: Store>(world: World<S>) {
    world.assign(vec![new("only")]);
    let me = who("people/guest", Role::Read, "one");
    let before = world.last();
    let refusals = [
        block_on(world.team.claim(&me, &Default::default())).map(|_| ()).unwrap_err(),
        world.try_assign(&me, vec![new("a")], None).map(|_| ()).unwrap_err(),
        world
            .push(&me, &Push { artifacts: vec![made("a", None, "")], ..nothing(None) })
            .map(|_| ())
            .unwrap_err(),
    ];
    assert!(refusals.iter().all(|refused| matches!(refused, Error::Forbidden { .. })), "{refusals:?}");
    assert_eq!(world.last(), before);
    assert_eq!(block_on(world.team.inbox(&me)).unwrap().ready_total, 0, "nothing that it could claim");
    block_on(world.team.board(&me, &BoardAsk::default())).unwrap();
}

/// Scenario: agent-tasks: An agent changes an accepted fact
fn an_accepted_fact<S: Store>(world: World<S>) {
    let change = |name: &str, set: serde_json::Value| json!({"key": name, "saw": 1, "set": set});
    let push = |facts| Push { facts, ..nothing(None) };
    for name in ["value", "status", "person"] {
        world.put(name, person_says(1));
    }
    let facts = vec![
        change("value", json!({"value": 2, "status": "supported"})),
        change("status", json!({"status": "wrong"})),
        json!({"key": "new", "set": {"value": 1, "kind": "observed", "status": "supported"}}),
    ];
    world.push(&agent("writer"), &push(facts)).unwrap();
    for (name, value) in [("value", 2), ("status", 1), ("new", 1)] {
        let fact = world.get(name).unwrap().fact;
        assert_eq!((fact.status, fact.value), (Status::Proposed, json!(value)), "{name}");
    }
    let old = block_on(world.store.history(&[key("value")], Default::default())).unwrap().remove(0);
    assert_eq!(old[0].fact, person_says(1));
    world.push(&ana(), &push(vec![change("person", json!({"value": 2}))])).unwrap();
    assert_eq!(world.get("person").unwrap().fact.status, Status::Supported);
}

/// Repeating what is accepted does not take the acceptance away.
fn the_same_again<S: Store>(world: World<S>) {
    let me = agent("writer");
    let same = |saw| Push { artifacts: vec![made("a", saw, "text")], ..nothing(None) };
    world.push(&ana(), &same(None)).unwrap();
    assert_eq!(world.get("a").unwrap().fact.status, Status::Supported);
    let again = world.push(&me, &same(Some(1))).unwrap();
    assert_eq!(again.written, [at("a", 1)]);
    assert_eq!(world.get("a").unwrap().version, Version(1));
    world.put("price", person_says(1));
    let facts = vec![json!({"key": "price", "saw": 1, "set": {"value": 1}})];
    world.push(&me, &Push { facts, ..nothing(None) }).unwrap();
    assert_eq!(world.get("price").unwrap().version, Version(1));
}

/// Scenario: agent-tasks: A push reaches for what is not its own
fn below_sys<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("only")]).remove(0);
    let me = agent("writer");
    let before = world.last();
    let mark = |value| json!({"key": "a", "set": {"value": value, "kind": "observed"}});
    let own = json!({"key": task, "saw": 1, "set": {"value": 1}});
    for wrong in [
        Push { artifacts: vec![made(task.as_str(), Some(1), "")], ..nothing(None) },
        Push { artifacts: vec![made("sys/new", None, "")], ..nothing(None) },
        Push { facts: vec![own], ..nothing(None) },
        Push { facts: vec![mark(json!({"_artifact": {}}))], ..nothing(None) },
        Push { facts: vec![mark(json!({"_task": {}}))], ..nothing(None) },
        Push { facts: vec![json!("no fact")], ..nothing(None) },
        Push { artifacts: vec![made("a", None, ""), made("a", None, "")], ..nothing(None) },
        Push { artifacts: vec![made("a", None, "")], facts: vec![mark(json!(1))], ..nothing(None) },
    ] {
        assert!(world.push(&me, &wrong).is_err(), "{wrong:?}");
        assert!(world.push(&ana(), &wrong).is_err(), "{wrong:?}");
    }
    let mut wrong = made("a", None, "");
    for value in [
        json!({"title": "a"}),
        json!({"_artifact": {}, "b": 1}),
        json!("text"),
        json!({"_artifact": {"title": "a"}}),
    ] {
        wrong.artifact = value;
        let push = Push { artifacts: vec![wrong.clone()], ..nothing(None) };
        assert!(matches!(world.push(&me, &push), Err(Error::Invalid(_))));
    }
    assert_eq!(world.last(), before);
}

/// Scenario: agent-tasks: An agent looks at its inbox and outbox
fn inbox_and_outbox<S: Store>(world: World<S>) {
    let me = agent("writer");
    let mine = NewTask { agent: Some(key("agents/writer")), ..new("mine") };
    let theirs = NewTask { agent: Some(key("agents/reader")), ..new("theirs") };
    let tasks = world.assign(vec![new("held"), mine, theirs, after("later", &["held"])]);
    world.claim_named(&me, &tasks[0]).unwrap();
    let held = world.claim_named(&me, &tasks[0]).unwrap().held;
    let asked = world.try_assign(&me, vec![new("asked")], Some(&held)).unwrap().remove(0);
    for (one, name) in [(&me, "draft"), (&agent("reader"), "other")] {
        world.push(one, &Push { artifacts: vec![made(name, None, "")], ..nothing(None) }).unwrap();
    }

    let inbox = block_on(world.team.inbox(&me)).unwrap();
    let keys = |lines: &[factkeep_team::shapes::Line]| -> BTreeSet<Key> {
        lines.iter().map(|line| line.key.clone()).collect()
    };
    assert_eq!((&inbox.you, inbox.agent), (&me, None));
    assert_eq!(keys(&inbox.holds), [tasks[0].clone()].into());
    assert_eq!(keys(&inbox.ready), [tasks[1].clone(), asked.clone()].into());
    assert_eq!(inbox.ready_total, 2);
    let outbox = block_on(world.team.outbox(&me)).unwrap();
    assert_eq!((keys(&outbox.asked), outbox.asked_total), ([asked].into(), 1));
    assert_eq!(outbox.waits_for_approval, [at("draft", 1)]);
    let elsewhere = who("agents/writer", Role::Work, "two");
    assert!(block_on(world.team.inbox(&elsewhere)).unwrap().holds.is_empty());
}

/// Scenario: agent-tasks: An agent changes itself
fn the_approved_agent<S: Store>(world: World<S>) {
    let push = |saw, text| Push { artifacts: vec![made("agents/writer", saw, text)], ..nothing(None) };
    world.push(&ana(), &push(None, "one")).unwrap();
    world.judge("agents/writer", 1, factkeep_contract::Act::Approve);
    world.push(&agent("writer"), &push(Some(1), "two")).unwrap();
    world.assign(vec![new("only")]);
    let inbox = block_on(world.team.inbox(&agent("writer"))).unwrap();
    assert_eq!(inbox.agent, Some(at("agents/writer", 1)));
    let task = world.claim(&agent("writer")).unwrap().task;
    assert!(matches!(task.state, State::Claimed(claim) if claim.agent == Some(at("agents/writer", 1))));
}

/// Scenario: agent-tasks: Someone follows a task
fn the_whole_chain<S: Store>(world: World<S>) {
    let me = agent("writer");
    let tasks = world.assign(vec![new("a"), after("b", &["a"]), after("c", &["b"]), new("aside")]);
    world.finish(&me, &tasks[0]);
    let claimed = world.claim_named(&me, &tasks[1]).unwrap();
    let child = world.try_assign(&me, vec![new("child")], Some(&claimed.held)).unwrap().remove(0);
    let of = |task: &Key| {
        let story = block_on(world.team.task(&me, task)).unwrap();
        let keys = |lines: Vec<factkeep_team::shapes::Line>| -> BTreeSet<Key> {
            lines.into_iter().map(|line| line.key).collect()
        };
        (keys(story.above), keys(story.below), story.steps, story.line.stage)
    };
    let set = |keys: &[&Key]| keys.iter().map(|&key| key.clone()).collect::<BTreeSet<_>>();
    let (above, below, steps, stage) = of(&tasks[1]);
    assert_eq!((above, below), (set(&[&tasks[0]]), set(&[&tasks[2], &child])));
    assert_eq!(stage, Stage::Claimed);
    let by: Vec<_> =
        steps.iter().map(|step| step.by.agent.as_deref().or(step.by.person.as_deref())).collect();
    assert_eq!(by, [Some("people/ana"), Some("agents/writer"), Some("agents/writer")]);
    assert_eq!(steps[0].state, State::Open);
    assert_eq!(of(&child).0, set(&[&tasks[1], &tasks[0]]));
    assert_eq!(of(&tasks[0]).1, set(&[&tasks[1], &tasks[2], &child]));
    let missing = key("sys/tasks/none");
    assert_eq!(block_on(world.team.task(&me, &missing)).unwrap_err(), Error::NotFound(missing));
}

/// Scenario: agent-tasks: The board has many tasks
fn board_in_pages<S: Store>(world: World<S>) {
    let me = agent("writer");
    let mut all = Vec::new();
    for round in 0..5 {
        world.later(1);
        all.extend(world.assign((0..5).map(|n| new(&format!("t{round}-{n}"))).collect()));
    }
    world.finish(&me, &all[0]);
    world.claim_named(&me, &all[1]).unwrap();
    world.later(1);
    world.assign(vec![after("blocked", &[all[2].as_str()])]);
    let page = |ask: BoardAsk| block_on(world.team.board(&me, &ask)).unwrap();
    let mut ask = BoardAsk { limit: Some(4), ..BoardAsk::default() };
    let mut seen = Vec::new();
    loop {
        let board = page(ask.clone());
        assert_eq!(board.total, 26);
        let counts: Vec<_> = board.counts.into_iter().collect();
        assert_eq!(
            counts,
            [
                (Stage::Ready, 23),
                (Stage::Blocked, 1),
                (Stage::Claimed, 1),
                (Stage::Waiting, 0),
                (Stage::Done, 1),
                (Stage::Dropped, 0)
            ]
        );
        seen.extend(board.lines.into_iter().map(|line| line.line.key));
        let Some(next) = board.next else { break };
        ask.after = Some(next);
    }
    assert_eq!((seen.len(), seen.iter().collect::<BTreeSet<_>>().len()), (26, 26));
    assert!(seen[1..6].iter().all(|key| all[20..].contains(key)), "the newest come first");
    let done = page(BoardAsk { stage: Some(Stage::Done), ..BoardAsk::default() });
    assert_eq!((done.total, &done.lines[0].line.key), (1, &all[0]));
    for limit in [0, 201] {
        let wrong = BoardAsk { limit: Some(limit), ..BoardAsk::default() };
        assert!(matches!(block_on(world.team.board(&me, &wrong)), Err(Error::Invalid(_))));
    }
}

/// Scenario: agent-tasks: Someone watches
fn watching<S: Store>(world: World<S>) {
    let me = agent("writer");
    world.assign(vec![new("old")]);
    let start = block_on(world.team.changed(&me, CommitId(0), 100)).unwrap();
    let locked = NewTask { locks: vec![key("a")], ..new("new") };
    let task = world.assign(vec![locked]).remove(0);
    let claimed = world.claim_named(&me, &task).unwrap();
    world.push(&me, &Push { artifacts: vec![made("a", None, "")], ..done(&claimed.held) }).unwrap();
    let news = block_on(world.team.changed(&me, start.upto, 100)).unwrap();
    let keys: BTreeSet<_> = news.changed.iter().map(|one| (one.key.clone(), one.version)).collect();
    assert_eq!(keys, [(key("a"), Version(1)), (task, Version(3))].into(), "no locks, and each once");
    assert!(news.changed.iter().all(|one| one.by.agent.as_deref() == Some("agents/writer")));
    let none = block_on(world.team.changed(&me, news.upto, 100)).unwrap();
    assert_eq!((none.changed.len(), none.upto, none.more), (0, news.upto, false));
}

#[test]
fn a_vault_can_hold_a_team() {
    let folder = tempfile::tempdir().unwrap();
    a_sequence(common::in_a_vault(&folder));
}

/// Scenario: agent-tasks: Another program works on the same store
#[test]
fn two_programs_share_a_file() {
    let folder = tempfile::tempdir().unwrap();
    let here = in_a_file(&folder);
    let other =
        Arc::new(SqliteStore::open(&folder.path().join("facts.db"), Arc::clone(&here.clock)).unwrap());
    let there = Team::new(other, Arc::clone(&here.clock));
    let ready = || block_on(there.inbox(&agent("reader"))).unwrap().ready_total;
    assert_eq!(ready(), 0);
    let task = here.assign(vec![new("only")]).remove(0);
    assert_eq!(ready(), 1);
    let claimed = block_on(there.claim(&agent("reader"), &Default::default())).unwrap().unwrap();
    assert!(here.claim(&agent("writer")).is_none());
    block_on(there.push(&agent("reader"), &done(&claimed.held))).unwrap();
    assert_eq!(block_on(here.team.task(&ana(), &task)).unwrap().line.stage, Stage::Done);
}

/// The server moves its work between threads.
#[test]
fn the_answers_can_move_between_threads() {
    fn moves<T: Send>(_: T) {}
    let world = common::in_memory();
    let (me, held) = (agent("a"), Held { task: key("a"), claim: Version(1) });
    let push = nothing(Some(&held));
    moves(world.team.push(&me, &push));
    moves(world.team.claim(&me, &factkeep_team::shapes::ClaimAsk::default()));
}
