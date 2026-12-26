//! A plain task whose result waits for the yes of a person. The rule is the one that steps of a run have.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, after, agent, ana, at, block_on, done, key, made, new, nothing};
use factkeep_contract::{Act, Key, State, Store, Version};
use factkeep_team::Error;
use factkeep_team::shapes::{Claimed, Decided, Judge, NewTask, Push};

over_both! {
    a_yes_lets_the_next_one_begin
    a_later_version_can_get_the_yes
    a_no_opens_it_again
    a_no_comes_after_the_next_one_began
    a_no_frees_a_claim_that_ran_out
    it_cannot_end_with_nothing_to_approve
    it_cannot_end_with_what_was_refused
    each_of_its_results_needs_a_yes
    a_no_past_the_team_opens_it_too
}

const PAGE: &str = "reports/may";

fn needs_yes(name: &str) -> NewTask {
    NewTask { needs_yes: true, ..new(name) }
}

fn give<S: Store>(world: &World<S>, claimed: &Claimed, saw: Option<u64>, text: &str) -> Result<(), Error> {
    let push = Push { artifacts: vec![made(PAGE, saw, text)], ..done(&claimed.held) };
    world.push(&agent("writer"), &push).map(|_| ())
}

fn judge<S: Store>(world: &World<S>, version: u64, act: Act, text: &str) -> Decided {
    let judge = Judge {
        key: key(PAGE),
        saw: Version(version),
        act,
        text: text.into(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    block_on(world.team.review(&ana(), &judge)).unwrap()
}

/// The page stands there already, so a task gives a new version of it. For a page that is new see `placing.rs`.
fn there_is_a_page<S: Store>(world: &World<S>) {
    let push = Push { artifacts: vec![made(PAGE, None, "Before")], ..nothing(None) };
    world.push(&ana(), &push).unwrap();
}

/// A task that needs a yes and gave a version, and one that comes after it.
fn given<S: Store>(world: &World<S>) -> (Key, Key) {
    there_is_a_page(world);
    let tasks = world.assign(vec![needs_yes("write"), after("send", &["write"])]);
    let claimed = world.claim_named(&agent("writer"), &tasks[0]).unwrap();
    give(world, &claimed, Some(1), "First").unwrap();
    (tasks[0].clone(), tasks[1].clone())
}

/// Scenario: page-questions: A person says yes
fn a_yes_lets_the_next_one_begin<S: Store>(world: World<S>) {
    let (write, send) = given(&world);
    let sender = agent("sender");
    assert!(world.claim(&sender).is_none(), "nobody has said yes");
    let refused = world.claim_named(&sender, &send).unwrap_err().to_string();
    assert!(refused.contains("a person must approve `reports/may@2`"), "{refused}");
    let line = block_on(world.team.task(&ana(), &write)).unwrap().line.line;
    assert_eq!(line.decide, [at(PAGE, 2)]);

    let own = Judge {
        key: key(PAGE),
        saw: Version(2),
        act: Act::Approve,
        text: String::new(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    assert!(matches!(block_on(world.team.review(&agent("writer"), &own)), Err(Error::Forbidden { .. })));
    judge(&world, 2, Act::Approve, "");
    let claimed = world.claim(&sender).unwrap();
    assert_eq!(claimed.held.task, send);
    assert_eq!((&claimed.task.inputs[0].key, claimed.task.inputs[0].version), (&key(PAGE), Some(Version(2))));
    assert_eq!(block_on(world.team.task(&ana(), &write)).unwrap().line.line.decide, []);
}

/// A person corrects a word and approves that.
fn a_later_version_can_get_the_yes<S: Store>(world: World<S>) {
    let (_, send) = given(&world);
    let push = Push { artifacts: vec![made(PAGE, Some(2), "Better")], ..nothing(None) };
    world.push(&ana(), &push).unwrap();
    judge(&world, 3, Act::Approve, "");
    let claimed = world.claim_named(&agent("sender"), &send).unwrap();
    assert_eq!(claimed.task.inputs[0].version, Some(Version(3)));
}

/// Scenario: page-questions: A person says no
fn a_no_opens_it_again<S: Store>(world: World<S>) {
    let (write, send) = given(&world);
    let said = judge(&world, 2, Act::Refuse, "June is missing");
    assert_eq!((said.opened_tasks, said.begun_tasks), (vec![write.clone()], Vec::new()));
    let (task, decision) =
        (world.get(write.as_str()).unwrap(), world.get("sys/reviews/reports/may/decision"));
    assert_eq!(task.commit, decision.unwrap().commit, "both or nothing");
    assert!(matches!(world.claim_named(&agent("sender"), &send), Err(Error::NotReady { .. })));

    let claimed = world.claim(&agent("other")).unwrap();
    assert_eq!(claimed.held.task, write);
    assert!(claimed.task.note.contains("June is missing"), "{}", claimed.task.note);
    // Whoever takes it changes the page that was refused, so it comes with the task.
    let input = &claimed.task.inputs[0];
    assert_eq!((&input.key, input.version), (&key(PAGE), Some(Version(2))));
    let push = Push { artifacts: vec![made(PAGE, Some(2), "With June")], ..done(&claimed.held) };
    world.push(&agent("other"), &push).unwrap();
    assert_eq!(world.get(PAGE).unwrap().fact.rests_on, []);
    judge(&world, 3, Act::Approve, "");
    assert_eq!(world.claim(&agent("sender")).unwrap().held.task, send);
}

fn a_no_comes_after_the_next_one_began<S: Store>(world: World<S>) {
    let (write, send) = given(&world);
    judge(&world, 2, Act::Approve, "");
    world.claim_named(&agent("sender"), &send).unwrap();
    let said = judge(&world, 2, Act::Refuse, "Too late");
    assert_eq!((said.opened_tasks, said.begun_tasks), (Vec::new(), vec![send]));
    assert_eq!(world.state(&write), State::Done);
}

fn a_no_frees_a_claim_that_ran_out<S: Store>(world: World<S>) {
    let (write, send) = given(&world);
    judge(&world, 2, Act::Approve, "");
    let sender = agent("sender");
    let late = world.claim_named(&sender, &send).unwrap();
    world.later(31);
    assert_eq!(judge(&world, 2, Act::Refuse, "No").opened_tasks, [write]);
    assert_eq!(world.state(&send), State::Open);
    assert!(matches!(world.push(&sender, &done(&late.held)), Err(Error::Lost { .. })));
}

fn it_cannot_end_with_nothing_to_approve<S: Store>(world: World<S>) {
    let task = world.assign(vec![needs_yes("write")]).remove(0);
    let claimed = world.claim(&agent("writer")).unwrap();
    let refused = world.push(&agent("writer"), &done(&claimed.held)).unwrap_err().to_string();
    assert!(refused.contains("yes of a person"), "{refused}");
    assert!(matches!(world.state(&task), State::Claimed(_)));
}

fn it_cannot_end_with_what_was_refused<S: Store>(world: World<S>) {
    there_is_a_page(&world);
    let task = world.assign(vec![needs_yes("write")]).remove(0);
    let writer = agent("writer");
    let claimed = world.claim(&writer).unwrap();
    let push = Push { artifacts: vec![made(PAGE, Some(1), "First")], ..nothing(Some(&claimed.held)) };
    let held = world.push(&writer, &push).unwrap().held.unwrap();
    judge(&world, 2, Act::Refuse, "No");
    let refused = world.push(&writer, &done(&held)).unwrap_err().to_string();
    assert!(refused.contains("a person refused `reports/may@2`"), "{refused}");
    assert!(matches!(world.state(&task), State::Claimed(_)));
}

fn each_of_its_results_needs_a_yes<S: Store>(world: World<S>) {
    there_is_a_page(&world);
    let june = Push { artifacts: vec![made("reports/june", None, "Before")], ..nothing(None) };
    world.push(&ana(), &june).unwrap();
    let tasks = world.assign(vec![needs_yes("write"), after("send", &["write"])]);
    let writer = agent("writer");
    let claimed = world.claim_named(&writer, &tasks[0]).unwrap();
    let artifacts = vec![made(PAGE, Some(1), "May"), made("reports/june", Some(1), "June")];
    world.push(&writer, &Push { artifacts, ..done(&claimed.held) }).unwrap();
    judge(&world, 2, Act::Approve, "");
    assert!(world.claim(&agent("sender")).is_none(), "one of two is not enough");
    world.judge("reports/june", 2, Act::Approve);
    assert!(world.claim(&agent("sender")).is_some());
}

/// The app on the computer of a person writes its decisions as facts.
fn a_no_past_the_team_opens_it_too<S: Store>(world: World<S>) {
    let (write, _) = given(&world);
    let value = factkeep_contract::Review { act: Act::Refuse, at: None, by: "people/ana".into(), seal: None };
    let mut fact = factkeep_contract::Fact::new(
        value.to_value(),
        factkeep_contract::Kind::Asserted,
        factkeep_contract::Status::Disputed,
    );
    fact.text = "No".into();
    fact.rests_on = vec![at(PAGE, 2)];
    let decision = key("sys/reviews/reports/may/decision");
    let expected = factkeep_contract::Expected { key: decision.clone(), version: None };
    let write_it = factkeep_contract::Write { key: decision, fact };
    block_on(world.team.write(&ana(), vec![write_it], vec![expected])).unwrap();
    assert_eq!(world.state(&write), State::Open);
}
