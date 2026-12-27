//! What a task must give, and what happens when it is forgotten.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, at, block_on, done, key, made, new, nothing, who};
use factkeep_contract::{State, Store, Timestamp, Wanted};
use factkeep_team::Error;
use factkeep_team::shapes::{ClaimAsk, Claimed, GiveUp, Held, Line, NewTask, Push, Role, Who};

over_both! {
    outside_of_the_scope
    wrong_requests
    none_is_named
    a_wrong_name
    it_cannot_be_given
    an_earlier_push
    an_earlier_claim
    a_draft_counts
    the_minutes_are_corrected
    someone_else_holds_it
}

const FORM: &str = "one line, `ANSWER: ` and then the number";

fn gives(name: &str, results: &[&str]) -> NewTask {
    let wanted = |result: &&str| Wanted { key: key(result), form: FORM.into() };
    NewTask { gives: results.iter().map(wanted).collect(), ..new(name) }
}

fn east<S: Store>(world: &World<S>) -> Held {
    world.assign(vec![gives("east", &["results/east"])]);
    world.claim(&agent("writer")).unwrap().held
}

fn ends(held: &Held, note: &str) -> Push {
    Push { done: true, note: note.into(), ..nothing(Some(held)) }
}

fn refused<T: std::fmt::Debug>(answer: Result<T, Error>, words: &[&str]) {
    let Err(Error::Invalid(said)) = answer else { panic!("{answer:?}") };
    for word in words {
        assert!(said.contains(word), "`{word}` is not in: {said}");
    }
}

fn outbox<S: Store>(world: &World<S>) -> Line {
    block_on(world.team.outbox(&ana())).unwrap().asked.remove(0)
}

/// Scenario: agent-workspace: A result outside of the scope
fn outside_of_the_scope<S: Store>(world: World<S>) {
    let before = world.last();
    let task = NewTask { scope: Some(key("prices")), ..gives("a", &["reports/may"]) };
    refused(world.try_assign(&ana(), vec![task], None), &["`prices`", "`reports/may`"]);
    assert_eq!(world.last(), before, "nothing was made");
    // The scope of the task it comes from counts too.
    world.assign(vec![NewTask { scope: Some(key("prices")), ..new("first") }]);
    let held = world.claim(&agent("writer")).unwrap().held;
    let task = gives("b", &["reports/may"]);
    refused(world.try_assign(&agent("writer"), vec![task], Some(&held)), &["`prices`", "`reports/may`"]);
    world.assign(vec![NewTask { scope: Some(key("prices")), ..gives("c", &["prices", "prices/may"]) }]);
}

fn wrong_requests<S: Store>(world: World<S>) {
    let ask = |results: &[&str]| world.try_assign(&ana(), vec![gives("a", results)], None);
    refused(ask(&["results/east", "results/east"]), &["`results/east`", "twice"]);
    refused(ask(&["sys/tasks/1"]), &["`sys/tasks/1`"]);
    let many: Vec<String> = (0..101).map(|number| format!("results/r{number}")).collect();
    refused(ask(&many.iter().map(String::as_str).collect::<Vec<_>>()), &["101", "100"]);
    let long = Wanted { key: key("results/east"), form: "x".repeat(100_000) };
    refused(world.try_assign(&ana(), vec![NewTask { gives: vec![long], ..new("a") }], None), &["form"]);
}

/// Scenario: agent-workspace: A task names no result
fn none_is_named<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("plain")]).remove(0);
    let held = world.claim(&agent("writer")).unwrap().held;
    let value = world.get(task.as_str()).unwrap().fact.value["_task"].clone();
    assert!(value.get("gives").is_none() && value.get("given").is_none(), "{value}");
    world.push(&agent("writer"), &done(&held)).unwrap();
    let line = outbox(&world);
    assert_eq!((line.state, line.missing, line.note.as_str()), (State::Done, vec![], ""));
}

/// Scenario: agent-workspace: A result has the wrong name
fn a_wrong_name<S: Store>(world: World<S>) {
    let held = east(&world);
    let before = world.last();
    // Words that do not name the result do not say why it is missing.
    for note in ["", "Wrote east"] {
        let artifacts = vec![made("east", None, "ANSWER: 5"), made("other", None, "x")];
        let push = Push { artifacts, ..ends(&held, note) };
        let answer = world.push(&agent("writer"), &push);
        let Err(Error::Invalid(said)) = &answer else { panic!("{answer:?}") };
        assert!(!said.contains("other"), "{said}");
        refused(answer, &["`results/east`", "`outputs/results/east.md`", "`outputs/east.md`"]);
    }
    assert_eq!(world.last(), before, "nothing was written");
}

/// Scenario: agent-workspace: A result cannot be given
fn it_cannot_be_given<S: Store>(world: World<S>) {
    let held = east(&world);
    let why = "The list has no line for results/east";
    world.push(&agent("writer"), &ends(&held, why)).unwrap();
    let line = outbox(&world);
    assert_eq!((line.state, line.missing, line.note.as_str()), (State::Done, vec![key("results/east")], why));
}

/// Scenario: agent-workspace: A result came with an earlier push
fn an_earlier_push<S: Store>(world: World<S>) {
    let held = east(&world);
    let me = agent("writer");
    let push = Push { artifacts: vec![made("results/east", None, "ANSWER: 5")], ..nothing(Some(&held)) };
    let held = world.push(&me, &push).unwrap().held.unwrap();
    world.push(&me, &ends(&held, "")).unwrap();
    let line = outbox(&world);
    assert_eq!((line.state, line.missing), (State::Done, vec![]));
}

/// What someone wrote before this claim may be half a result.
fn an_earlier_claim<S: Store>(world: World<S>) {
    let held = east(&world);
    let me = agent("writer");
    let artifacts = vec![made("results/east", None, "ANSWER: ?")];
    let held = world.push(&me, &Push { artifacts, ..nothing(Some(&held)) }).unwrap().held.unwrap();
    block_on(world.team.give_up(&me, &GiveUp { held, note: "Half".into(), drop: false })).unwrap();
    let held = world.claim(&agent("reader")).unwrap().held;
    refused(world.push(&agent("reader"), &ends(&held, "")), &["`outputs/results/east.md`"]);
    // The same words again are a result of this claim.
    let artifacts = vec![made("results/east", Some(1), "ANSWER: ?")];
    let pushed = world.push(&agent("reader"), &Push { artifacts, ..ends(&held, "") }).unwrap();
    assert_eq!(pushed.written, [at("results/east", 1)]);
}

/// A new page that needs a yes lies elsewhere until then. It is the named result all the same.
fn a_draft_counts<S: Store>(world: World<S>) {
    world.assign(vec![NewTask { needs_yes: true, ..gives("east", &["results/east"]) }]);
    let me = agent("writer");
    let held = world.claim(&me).unwrap().held;
    let artifacts = vec![made("results/east", None, "ANSWER: 5")];
    let pushed = world.push(&me, &Push { artifacts, ..nothing(Some(&held)) }).unwrap();
    assert_eq!(pushed.drafts[0].place, key("results/east"));
    world.push(&me, &ends(&pushed.held.unwrap(), "")).unwrap();
    assert!(outbox(&world).missing.is_empty());
}

fn until(claimed: &Claimed) -> Timestamp {
    let State::Claimed(claim) = &claimed.task.state else { panic!("{claimed:?}") };
    claim.until
}

fn with_minutes<S: Store>(world: &World<S>, who: &Who, held: &Held) -> Result<Option<Claimed>, Error> {
    let ask = ClaimAsk { task: Some(held.task.clone()), minutes: Some(5), ..ClaimAsk::default() };
    block_on(world.team.claim(who, &ask))
}

/// Scenario: agent-workspace: An agent forgot the minutes
fn the_minutes_are_corrected<S: Store>(world: World<S>) {
    let task = NewTask { locks: vec![key("reports/a")], ..new("only") };
    world.assign(vec![task, NewTask { locks: vec![key("reports/a")], ..new("other") }]);
    let first = world.claim(&agent("writer")).unwrap();
    world.later(1);
    let second = with_minutes(&world, &agent("writer"), &first.held).unwrap().unwrap();
    let in_five = (world.clock)().as_millis() + 5 * 60_000;
    assert_eq!(until(&second).as_millis(), in_five);
    assert!(until(&second) < until(&first), "it can end earlier too");
    let now = world.task(&first.held.task);
    assert_eq!((now.tries, &now.state), (1, &second.task.state));
    // The lock ends with the claim, and the new number is the one that counts.
    world.later(6);
    assert_eq!(world.claim(&agent("reader")).unwrap().task.title, "Do only");
}

/// Scenario: agent-workspace: Someone else holds it
fn someone_else_holds_it<S: Store>(world: World<S>) {
    world.assign(vec![new("only")]);
    let first = world.claim(&agent("writer")).unwrap();
    let before = world.last();
    for other in [agent("reader"), who("agents/writer", Role::Work, "two")] {
        let answer = with_minutes(&world, &other, &first.held);
        assert!(matches!(answer, Err(Error::Taken { .. })), "{answer:?}");
    }
    assert_eq!(world.last(), before);
    assert_eq!(world.task(&first.held.task).state, first.task.state);
}
