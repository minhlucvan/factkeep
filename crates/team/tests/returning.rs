//! A person brings an agent back: a new window takes the place of a running copy.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::{Arc, Barrier};

use common::{World, agent, block_on, done, key, made, new, nothing, who};
use factkeep_contract::{Fact, Kind, State, Status, Store, Write};
use factkeep_team::shapes::{Ask, GiveUp, NewTask, Push, Role, TookOver, Who};
use factkeep_team::{Error, Team};

over_both! {
    the_agent_of_yesterday
    the_old_one_finished_first
    two_at_work
    the_old_one_wakes_up
    half_of_the_work
    a_task_that_waits_for_a_person
    both_at_once
    a_lock_goes_along
}

const WHY: &str = "people/ana brought this agent back in another window";

fn copy(instance: &str) -> Who {
    who("agents/writer", Role::Work, instance)
}

fn take<S: Store>(world: &World<S>, new: &str, old: &str) -> TookOver {
    block_on(world.team.take_over(&copy(new), old, &[])).unwrap()
}

/// From now on the copy `old` is refused.
fn replace<S: Store>(world: &mut World<S>) {
    let team = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    world.team = team.with_replaced(|who| Ok((who.instance == "old").then(|| WHY.to_owned())));
}

/// Scenario: agent-return: The agent of yesterday
fn the_agent_of_yesterday<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("report")]).remove(0);
    let held = world.claim(&copy("old")).unwrap().held;
    // Its claim ended by itself, and nobody took the task since.
    world.later(60);
    let holds = block_on(world.team.copies_hold(&key("agents/writer"))).unwrap();
    assert_eq!((holds.len(), &holds[0].task, holds[0].instance.as_str()), (1, &task, "old"));

    let took = take(&world, "back", "old");
    assert_eq!((took.took.len(), took.left.len()), (1, 0));
    assert_eq!((&took.took[0].task, took.took[0].instance.as_str()), (&task, "back"));
    let now = world.task(&task);
    assert_eq!(now.tries, 1, "it is no new try");
    let State::Claimed(claim) = &now.state else { panic!("{:?}", now.state) };
    assert_eq!(claim.instance, "back");
    assert_eq!(took.took[0].until, claim.until);
    // Nobody else gets it now, and the number in the folder of the task still counts.
    assert!(matches!(world.claim_named(&agent("reader"), &task), Err(Error::Taken { .. })));
    assert!(matches!(world.push(&copy("old"), &done(&held)), Err(Error::Lost { .. })));
    world.push(&copy("back"), &done(&held)).unwrap();
    assert_eq!(world.state(&task), State::Done);
}

/// Scenario: agent-return: The old copy finished first
fn the_old_one_finished_first<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("report")]).remove(0);
    let held = world.claim(&copy("old")).unwrap().held;
    world.push(&copy("old"), &done(&held)).unwrap();
    let before = world.get(task.as_str()).unwrap().version;
    assert_eq!(take(&world, "back", "old"), TookOver::default());
    let took = block_on(world.team.take_over(&copy("back"), "old", std::slice::from_ref(&task))).unwrap();
    assert_eq!((took.took.len(), &took.left[0].task), (0, &task));
    assert!(took.left[0].why.contains("finished"), "{}", took.left[0].why);
    assert_eq!(world.get(task.as_str()).unwrap().version, before);
}

/// Scenario: agent-return: Two copies at work
fn two_at_work<S: Store>(world: World<S>) {
    world.assign(vec![new("one"), new("two")]);
    let one = world.claim(&copy("old")).unwrap().held;
    let two = world.claim(&copy("other")).unwrap().held;
    let took = take(&world, "back", "old");
    assert_eq!(took.took.iter().map(|one| &one.task).collect::<Vec<_>>(), [&one.task]);
    world.push(&copy("other"), &done(&two)).unwrap();
    world.push(&copy("back"), &done(&one)).unwrap();
    // The copy of another agent can have the same name, and nothing of it goes along.
    let theirs = NewTask { agent: Some(key("agents/reader")), ..new("theirs") };
    world.assign(vec![theirs]);
    world.claim(&who("agents/reader", Role::Work, "old")).unwrap();
    assert_eq!(take(&world, "back", "old"), TookOver::default());
}

/// Scenario: agent-return: The old window wakes up
fn the_old_one_wakes_up<S: Store>(mut world: World<S>) {
    world.assign(vec![new("report"), new("next")]);
    let held = world.claim(&copy("old")).unwrap().held;
    replace(&mut world);
    let (old, team, last) = (copy("old"), &world.team, world.last());
    let fact = Fact::new("x", Kind::Asserted, Status::Proposed);
    let ask = Ask { held: held.clone(), question: "Which?".into(), questions: Vec::new() };
    let tried = [
        world.push(&old, &done(&held)).map(drop),
        block_on(team.claim(&old, &Default::default())).map(drop),
        block_on(team.renew(&old, &held, None)).map(drop),
        block_on(team.ask(&old, &ask)).map(drop),
        block_on(team.give_up(&old, &GiveUp { held: held.clone(), note: "No".into(), drop: false }))
            .map(drop),
        block_on(team.write(&old, vec![Write::new(key("a"), fact)], Vec::new())).map(drop),
        block_on(team.may_send(&old)),
    ];
    for (number, tried) in tried.into_iter().enumerate() {
        let refused = tried.unwrap_err();
        assert_eq!(refused, Error::Replaced(WHY.into()), "{number}");
        assert_eq!(refused.report().code, "replaced");
    }
    assert_eq!(world.last(), last, "nothing was written");
    block_on(team.inbox(&old)).unwrap();
    // The one that took its place can still take what it held.
    assert_eq!(take(&world, "back", "old").took.len(), 1);
}

/// Scenario: agent-return: Half of the work
fn half_of_the_work<S: Store>(world: World<S>) {
    world.assign(vec![new("report")]);
    let held = world.claim(&copy("old")).unwrap().held;
    let half = Push { artifacts: vec![made("drafts/one", None, "One")], ..nothing(Some(&held)) };
    world.push(&copy("old"), &half).unwrap();
    let took = take(&world, "back", "old");
    assert_eq!(took.took[0].given, [key("drafts/one")]);
}

/// What waits for an answer is with nobody, and stays so.
fn a_task_that_waits_for_a_person<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("report")]).remove(0);
    for _ in 0..3 {
        world.claim(&copy("old")).unwrap();
        world.later(31);
    }
    let took = take(&world, "back", "old");
    assert_eq!((took.took.len(), &took.left[0].task), (0, &task));
    assert!(took.left[0].why.contains("person"), "{}", took.left[0].why);
}

/// Scenario: agent-return: The old copy finished first
fn both_at_once<S: Store>(world: World<S>) {
    for round in 0..10 {
        let task = world.assign(vec![new(&format!("t{round}"))]).remove(0);
        let held = world.claim(&copy("old")).unwrap().held;
        let start = Barrier::new(2);
        let (pushed, took) = std::thread::scope(|scope| {
            let push = scope.spawn(|| {
                start.wait();
                world.push(&copy("old"), &done(&held))
            });
            let take = scope.spawn(|| {
                start.wait();
                take(&world, "back", "old")
            });
            (push.join().unwrap(), take.join().unwrap())
        });
        // Exactly one of them has it.
        assert_eq!(pushed.is_ok(), took.took.is_empty(), "{pushed:?} {took:?}");
        if pushed.is_err() {
            world.push(&copy("back"), &done(&held)).unwrap();
        }
        assert_eq!(world.state(&task), State::Done);
    }
}

/// A lock belongs to the task, so it holds as long as the claim that went over.
fn a_lock_goes_along<S: Store>(world: World<S>) {
    let locked = |name: &str| NewTask { locks: vec![key("prices")], ..new(name) };
    world.assign(vec![locked("one")]);
    world.claim(&copy("old")).unwrap();
    world.later(20);
    take(&world, "back", "old");
    let second = world.assign(vec![locked("two")]).remove(0);
    world.later(15);
    assert!(matches!(world.claim_named(&agent("reader"), &second), Err(Error::NotReady { .. })));
}
