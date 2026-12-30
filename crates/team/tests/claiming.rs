//! Who gets a task, for how long, and what a late instance may still do.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Barrier;

use common::{World, after, agent, ana, at, block_on, done, key, made, new, nothing, who};
use factkeep_contract::{Fact, Input, Kind, State, Status, Store, Version};
use factkeep_team::Error;
use factkeep_team::shapes::{Answer, Ask, Assign, ClaimAsk, GiveUp, Held, NewTask, Push, Role, Who};

over_both! {
    fifty_want_one
    twenty_share_a_hundred
    a_named_task_is_taken
    a_task_for_another_agent
    the_oldest_first
    a_late_instance_is_refused
    nobody_took_over
    a_claim_is_renewed
    a_lost_answer_is_asked_again
    a_moved_input
    one_lock
    the_lock_was_taken_meanwhile
    three_ended_claims
    a_question_for_a_person
    giving_up
    wrong_requests
}

fn instance(name: &str, number: usize) -> Who {
    who(&format!("agents/{name}"), Role::Work, &format!("i{number}"))
}

/// Runs one closure on many threads, all let go at the same moment.
fn together<T: Send>(many: usize, run: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let start = Barrier::new(many);
    std::thread::scope(|scope| {
        let one = |number| {
            let (start, run) = (&start, &run);
            scope.spawn(move || {
                start.wait();
                run(number)
            })
        };
        let threads: Vec<_> = (0..many).map(one).collect();
        threads.into_iter().map(|thread| thread.join().unwrap()).collect()
    })
}

/// Scenario: agent-tasks: Many instances want one task
fn fifty_want_one<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("only")]).remove(0);
    let got = together(50, |number| world.claim(&instance("any", number)));
    let winners: Vec<_> = got.into_iter().flatten().collect();
    assert_eq!(winners.len(), 1);
    assert_eq!((&winners[0].held.task, winners[0].held.claim), (&task, Version(2)));
    assert_eq!(world.get(task.as_str()).unwrap().version, Version(2), "nobody else wrote to it");

    let named = world.assign(vec![new("named")]).remove(0);
    let got = together(50, |number| world.claim_named(&instance("any", number), &named));
    assert_eq!(got.iter().filter(|claimed| claimed.is_ok()).count(), 1);
    assert!(got.iter().flat_map(|claimed| claimed.as_ref().err()).all(|e| matches!(e, Error::Taken { .. })));
}

/// Scenario: agent-tasks: Many instances share the work
fn twenty_share_a_hundred<S: Store>(world: World<S>) {
    let tasks = world.assign((0..100).map(|n| new(&format!("t{n}"))).collect());
    let finished = together(20, |number| {
        let me = instance("any", number);
        let mut mine = Vec::new();
        while let Some(claimed) = world.claim(&me) {
            world.push(&me, &done(&claimed.held)).unwrap();
            mine.push(claimed.held.task);
        }
        mine
    });
    let mut finished: Vec<_> = finished.into_iter().flatten().collect();
    assert_eq!(finished.len(), 100, "a task was done twice, or lost");
    finished.sort();
    let mut tasks = tasks;
    tasks.sort();
    assert_eq!(finished, tasks);
    assert!(tasks.iter().all(|task| world.get(task.as_str()).unwrap().version == Version(3)));
}

/// Scenario: agent-tasks: A named task is taken
fn a_named_task_is_taken<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("only")]).remove(0);
    world.claim_named(&instance("writer", 1), &task).unwrap();
    let refused = world.claim_named(&instance("writer", 2), &task).unwrap_err();
    assert!(matches!(&refused, Error::Taken { by, .. } if by == "agents/writer (i1)"), "{refused:?}");
    let text = refused.to_string();
    assert!(text.contains("agents/writer (i1)") && text.contains("2026-03-01T09:30:00Z"), "{text}");
}

/// Scenario: agent-tasks: A task is for another agent
fn a_task_for_another_agent<S: Store>(world: World<S>) {
    let theirs = NewTask { agent: Some(key("agents/writer")), ..new("theirs") };
    let first = world.assign(vec![theirs]).remove(0);
    world.later(1);
    let second = world.assign(vec![new("anyone")]).remove(0);
    let reader = agent("reader");
    assert!(matches!(world.claim_named(&reader, &first), Err(Error::NotReady { .. })));
    assert_eq!(world.claim(&reader).unwrap().held.task, second);
    assert!(world.claim(&reader).is_none());
    assert_eq!(world.claim(&agent("writer")).unwrap().held.task, first);
}

fn the_oldest_first<S: Store>(world: World<S>) {
    let mut asked = Vec::new();
    for name in ["first", "second", "third"] {
        asked.extend(world.assign(vec![new(name)]));
        world.later(1);
    }
    let claimed: Vec<_> = (0..3).map(|_| world.claim(&agent("writer")).unwrap().held.task).collect();
    assert_eq!(claimed, asked);
}

/// Scenario: agent-tasks: An instance stops in the middle
fn a_late_instance_is_refused<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("only")]).remove(0);
    let (one, two) = (instance("writer", 1), instance("writer", 2));
    let old = world.claim(&one).unwrap();
    assert!(world.claim(&two).is_none());
    world.later(30);
    let new_claim = world.claim(&two).unwrap();
    assert_eq!(new_claim.held.task, task);

    let before = world.last();
    let late = Push { artifacts: vec![made("reports/late", None, "too late")], ..done(&old.held) };
    assert!(matches!(world.push(&one, &late), Err(Error::Lost { .. })));
    // The number of the new claim does not help either: it belongs to the other instance.
    let stolen = Push { held: Some(new_claim.held.clone()), ..late };
    assert!(matches!(world.push(&one, &stolen), Err(Error::Lost { .. })));
    assert_eq!(world.last(), before);
    assert_eq!(world.get("reports/late"), None);

    let good = Push { artifacts: vec![made("reports/good", None, "in time")], ..done(&new_claim.held) };
    world.push(&two, &good).unwrap();
    assert_eq!(world.state(&task), State::Done);
}

/// Scenario: agent-tasks: Nobody took over
fn nobody_took_over<S: Store>(world: World<S>) {
    let task = NewTask { locks: vec![key("reports/a")], ..new("only") };
    let task = world.assign(vec![task]).remove(0);
    let claimed = world.claim(&agent("writer")).unwrap();
    world.later(60);
    let push = Push { artifacts: vec![made("reports/a", None, "slow")], ..done(&claimed.held) };
    world.push(&agent("writer"), &push).unwrap();
    assert_eq!(world.task(&task).outputs, [at("reports/a", 1)]);
}

/// Scenario: agent-tasks: A claim is renewed
fn a_claim_is_renewed<S: Store>(world: World<S>) {
    let task = NewTask { locks: vec![key("reports/a")], ..new("only") };
    world.assign(vec![task, NewTask { locks: vec![key("reports/a")], ..new("other") }]);
    let me = agent("writer");
    let first = world.claim(&me).unwrap();
    world.later(20);
    let second = block_on(world.team.renew(&me, &first.held, Some(60))).unwrap();
    assert_ne!(first.held, second.held);
    world.later(20);
    assert!(world.claim(&agent("reader")).is_none(), "neither the task nor its lock is free");
    // The old number changes nothing. But the claim still stands, so the answer gives the new one and says nothing of
    // a loss, or an agent would throw its work away.
    let before = world.last();
    let Err(Error::Invalid(said)) = world.push(&me, &done(&first.held)) else {
        panic!("an old number counts")
    };
    assert!(said.contains(&format!("\"claim\": {}", second.held.claim.0)), "{said}");
    assert_eq!(world.last(), before);
    world.push(&me, &done(&second.held)).unwrap();
}

fn a_lost_answer_is_asked_again<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("only")]).remove(0);
    let first = world.claim_named(&agent("writer"), &task).unwrap();
    assert_eq!(world.claim_named(&agent("writer"), &task).unwrap(), first);
    assert_eq!(world.task(&task).tries, 1);
}

/// Scenario: agent-tasks: The input moves before the next claim
fn a_moved_input<S: Store>(world: World<S>) {
    let price = |value: i64| Fact::new(value, Kind::Asserted, Status::Supported);
    world.put("price", price(1));
    world.put("price", price(2));
    let input =
        |version: Option<u64>| Input { key: key("price"), version: version.map(Version), newest: false };
    let fixed = NewTask { inputs: vec![input(Some(1))], ..new("fixed") };
    let newest = NewTask { inputs: vec![input(None)], ..new("newest") };
    let tasks = world.assign(vec![fixed, newest]);
    let used = |who: &Who, task| world.claim_named(who, task).unwrap().task.inputs[0].version;
    assert_eq!(
        tasks.iter().map(|task| used(&agent("a"), task)).collect::<Vec<_>>(),
        [Some(Version(1)), Some(Version(2))]
    );
    world.put("price", price(3));
    world.later(60);
    assert_eq!(
        tasks.iter().map(|task| used(&agent("b"), task)).collect::<Vec<_>>(),
        [Some(Version(1)), Some(Version(3))]
    );
}

/// Scenario: agent-tasks: Two tasks lock one key
fn one_lock<S: Store>(world: World<S>) {
    let locked = |name: &str| NewTask { locks: vec![key("reports/a")], ..new(name) };
    world.assign(vec![locked("a"), locked("b"), locked("c")]);
    let got = together(20, |number| world.claim(&instance("any", number)).map(|claimed| (number, claimed)));
    let got: Vec<_> = got.into_iter().flatten().collect();
    assert_eq!(got.len(), 1, "two tasks hold one lock");
    let (number, first) = &got[0];
    let other = instance("other", 1);
    let blocked = block_on(world.team.inbox(&other)).unwrap();
    assert_eq!(blocked.ready_total, 0);
    world.push(&instance("any", *number), &done(&first.held)).unwrap();
    let second = world.claim(&other).expect("a finished task gives its lock back");
    assert!(world.claim(&instance("third", 1)).is_none());
    world.later(30);
    let third = world.claim(&instance("third", 1)).expect("an ended claim gives its lock back");
    assert_eq!(third.held.task, second.held.task, "the oldest comes first again");
}

/// Scenario: agent-tasks: Someone else had the lock meanwhile
fn the_lock_was_taken_meanwhile<S: Store>(world: World<S>) {
    let locked = |name: &str| NewTask { locks: vec![key("reports/a")], ..new(name) };
    let tasks = world.assign(vec![locked("a"), locked("b")]);
    let slow = world.claim_named(&agent("slow"), &tasks[0]).unwrap();
    world.later(30);
    world.finish(&agent("fast"), &tasks[1]);
    let push = Push { artifacts: vec![made("reports/a", None, "old idea")], ..done(&slow.held) };
    assert!(matches!(world.push(&agent("slow"), &push), Err(Error::Lost { .. })));
    assert_eq!(world.get("reports/a"), None);
}

/// Scenario: agent-tasks: A task fails three times
fn three_ended_claims<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("hard")]).remove(0);
    let me = agent("writer");
    for _ in 0..2 {
        world.claim(&me).unwrap();
        world.later(30);
    }
    let third = world.claim(&me).unwrap();
    let back = GiveUp { held: third.held, note: "It does not compile".into(), drop: false };
    let line = block_on(world.team.give_up(&me, &back)).unwrap();
    assert!(matches!(&line.state, State::Waiting(why) if why.contains('3')), "{line:?}");
    assert!(world.claim(&me).is_none());
    assert!(matches!(world.claim_named(&me, &task), Err(Error::NotReady { .. })));

    let answer = Answer {
        task: task.clone(),
        saw: line.version,
        text: "Use the old library".into(),
        drop: false,
        answers: Vec::new(),
    };
    block_on(world.team.answer(&ana(), &answer)).unwrap();
    let again = world.claim(&me).unwrap();
    assert_eq!(again.task.tries, 1);
    assert!(
        again.task.note.contains("It does not compile") && again.task.note.contains("Use the old library")
    );
}

/// Scenario: agent-tasks: An agent asks a person
fn a_question_for_a_person<S: Store>(world: World<S>) {
    let task = NewTask { locks: vec![key("reports/a")], ..new("letter") };
    let task = world.assign(vec![task]).remove(0);
    let me = agent("writer");
    let claimed = world.claim(&me).unwrap();
    let ask =
        Ask { held: claimed.held.clone(), question: "In which language?".into(), questions: Vec::new() };
    let line = block_on(world.team.ask(&me, &ask)).unwrap();
    assert_eq!(line.state, State::Waiting("In which language?".into()));
    assert!(world.claim(&me).is_none());
    assert!(matches!(world.push(&me, &done(&claimed.held)), Err(Error::Lost { .. })));

    let answer = Answer {
        task: task.clone(),
        saw: line.version,
        text: "Vietnamese".into(),
        drop: false,
        answers: Vec::new(),
    };
    assert!(matches!(block_on(world.team.answer(&me, &answer)), Err(Error::Forbidden { .. })));
    let old = Answer { saw: Version(1), ..answer.clone() };
    assert!(matches!(block_on(world.team.answer(&ana(), &old)), Err(Error::Conflict(_))));
    let line = block_on(world.team.answer(&ana(), &answer)).unwrap();
    assert_eq!(line.state, State::Open);
    let twice = Answer { saw: line.version, ..answer };
    assert!(matches!(block_on(world.team.answer(&ana(), &twice)), Err(Error::Invalid(_))));
    let note = world.claim(&me).unwrap().task.note;
    assert!(note.contains("In which language?") && note.contains("Vietnamese"), "{note}");
    assert!(note.contains("people/ana"), "{note}");
}

/// Scenario: agent-tasks: An agent gives up
fn giving_up<S: Store>(world: World<S>) {
    let locked = |name: &str| NewTask { locks: vec![key("reports/a")], ..new(name) };
    let task = world.assign(vec![locked("half")]).remove(0);
    let first = world.claim(&agent("a")).unwrap();
    let back = GiveUp { held: first.held, note: "Half is done".into(), drop: false };
    block_on(world.team.give_up(&agent("a"), &back)).unwrap();
    let second = world.claim(&agent("b")).unwrap();
    assert_eq!((second.held.task.clone(), second.task.note.as_str()), (task.clone(), "Half is done"));
    let drop = GiveUp { held: second.held, note: "Nobody needs it".into(), drop: true };
    block_on(world.team.give_up(&agent("b"), &drop)).unwrap();
    assert_eq!(world.state(&task), State::Dropped("Nobody needs it".into()));
    assert!(world.claim(&agent("a")).is_none());

    // A person can drop what an agent holds, and that frees its lock.
    let held = world.assign(vec![locked("stop")]).remove(0);
    let claimed = world.claim(&agent("a")).unwrap();
    let stop = Answer {
        task: held.clone(),
        saw: claimed.held.claim,
        text: "Too costly".into(),
        drop: true,
        answers: Vec::new(),
    };
    block_on(world.team.answer(&ana(), &stop)).unwrap();
    assert!(matches!(world.push(&agent("a"), &done(&claimed.held)), Err(Error::Lost { .. })));
    world.assign(vec![locked("next")]);
    assert!(world.claim(&agent("a")).is_some());
    let gone = world.get(held.as_str()).unwrap().version;
    let again = Answer { saw: gone, ..stop };
    assert!(matches!(block_on(world.team.answer(&ana(), &again)), Err(Error::Invalid(_))));
}

fn wrong_requests<S: Store>(world: World<S>) {
    let me = agent("writer");
    world.assign(vec![after("a", &[])]);
    for minutes in [0, 241] {
        let ask = ClaimAsk { minutes: Some(minutes), ..ClaimAsk::default() };
        assert!(matches!(block_on(world.team.claim(&me, &ask)), Err(Error::Invalid(_))), "{minutes}");
    }
    let missing = key("sys/tasks/nothing");
    assert_eq!(world.claim_named(&me, &missing), Err(Error::NotFound(missing.clone())));
    let held = Held { task: missing.clone(), claim: Version(1) };
    assert_eq!(world.push(&me, &done(&held)).unwrap_err(), Error::NotFound(missing));
    let claimed = world.claim(&me).unwrap();
    assert!(matches!(world.push(&me, &nothing(Some(&claimed.held))), Err(Error::Invalid(_))));
    assert!(matches!(world.push(&me, &nothing(None)), Err(Error::Invalid(_))));
    let empty = Assign { tasks: Vec::new(), from: None };
    assert!(matches!(block_on(world.team.assign(&ana(), &empty)), Err(Error::Invalid(_))));
}
