//! How many things stand at once, who said so, and which work gave them.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, block_on, done, key, made, mandate, new, nothing, who};
use factkeep_contract::{Act, Expected, Fact, Kind, Status, Store, Version, Write};
use factkeep_team::shapes::{NewTask, Push, Role, Stands, StandsAs, Who};
use serde_json::json;

over_both! {
    a_person_decided
    a_newer_version_waits
    a_mandate_said_something
    a_mandate_that_moved_is_named_where_it_stands
    a_yes_from_before_it_came_to_power_does_not_count
    a_decision_about_an_older_version_changes_nothing
    the_task_is_named
    what_moved_stands_as_before
    what_nobody_knows_is_left_out
}

fn stands<S: Store>(world: &World<S>, names: &[&str]) -> Stands {
    let reader = who("people/ben", Role::Read, "page");
    let keys: Vec<_> = names.iter().map(|name| key(name)).collect();
    block_on(world.team.how_things_stand(&reader, &keys)).unwrap()
}

/// How one stands, who said so, and which version counts if it is an older one.
fn one<S: Store>(world: &World<S>, name: &str) -> (StandsAs, Option<String>, Option<u64>) {
    let all = stands(world, &[name]);
    let one = all.things.get(&key(name)).unwrap_or_else(|| panic!("`{name}` is missing")).clone();
    assert_eq!(one.version, world.get(name).unwrap().version);
    (one.stands, one.by, one.counts.map(|version| version.0))
}

fn page<S: Store>(world: &World<S>, name: &str, text: &str) {
    let saw = world.get(name).map(|record| record.version.0);
    let push = Push { artifacts: vec![made(name, saw, text)], ..nothing(None) };
    world.push(&agent("writer"), &push).unwrap();
}

fn value<S: Store>(world: &World<S>, who: &Who, name: &str, value: u64) {
    let saw = world.get(name).map(|record| record.version);
    let write = Write::new(key(name), Fact::new(value, Kind::Asserted, Status::Proposed));
    block_on(world.team.write(who, vec![write], vec![Expected { key: key(name), version: saw }])).unwrap();
}

/// A mandate for all values below `shop` that pass this check.
fn give<S: Store>(world: &World<S>, check: &serde_json::Value) {
    let terms = json!({
        "covers": {"scope": "shop", "from": ["agents"]}, "until": "2026-06-30", "sample": 0, "over_people": true,
        "check": [check],
    });
    let saw = Expected { key: key("mandates/tea"), version: None };
    let fact = Fact::new(mandate(&terms), Kind::Asserted, Status::Proposed);
    let write = Write::new(key("mandates/tea"), fact);
    block_on(world.team.write(&agent("writer"), vec![write], vec![saw])).unwrap();
    world.judge("mandates/tea", 1, Act::Approve);
}

fn by(name: &str) -> Option<String> {
    Some(name.to_owned())
}

fn a_person_decided<S: Store>(world: World<S>) {
    for name in ["open", "good", "bad"] {
        page(&world, name, "Words.");
    }
    world.judge("good", 1, Act::Approve);
    world.judge("bad", 1, Act::Refuse);
    assert_eq!(one(&world, "open"), (StandsAs::Nobody, None, None));
    assert_eq!(one(&world, "good"), (StandsAs::Approved, by("people/ana"), None));
    assert_eq!(one(&world, "bad"), (StandsAs::Refused, None, None));
    // A comment is no decision.
    world.judge("open", 1, Act::Comment);
    world.judge("good", 1, Act::Comment);
    assert_eq!(one(&world, "open"), (StandsAs::Nobody, None, None));
    assert_eq!(one(&world, "good"), (StandsAs::Approved, by("people/ana"), None));
}

fn a_newer_version_waits<S: Store>(world: World<S>) {
    page(&world, "plan", "One.");
    world.judge("plan", 1, Act::Approve);
    page(&world, "plan", "Two.");
    value(&world, &agent("writer"), "price", 1);
    world.judge("price", 1, Act::Approve);
    value(&world, &agent("writer"), "price", 2);
    for name in ["plan", "price"] {
        assert_eq!(one(&world, name), (StandsAs::Waits, None, Some(1)), "{name}");
        world.judge(name, 2, Act::Refuse);
        assert_eq!(one(&world, name), (StandsAs::Refused, None, Some(1)), "{name}");
        world.judge(name, 2, Act::Approve);
        assert_eq!(one(&world, name), (StandsAs::Approved, by("people/ana"), None), "{name}");
    }
}

fn a_mandate_said_something<S: Store>(world: World<S>) {
    value(&world, &agent("writer"), "shop/tea", 100);
    world.judge("shop/tea", 1, Act::Approve);
    give(&world, &json!({"rule": "moves-at-most", "percent": 10}));
    value(&world, &agent("writer"), "shop/tea", 105);
    assert_eq!(one(&world, "shop/tea"), (StandsAs::Approved, by("mandates/tea"), None));
    value(&world, &agent("writer"), "shop/tea", 200);
    assert_eq!(one(&world, "shop/tea"), (StandsAs::Waits, None, Some(2)));
    // One that it left to a person waits, also if nobody ever said yes.
    value(&world, &agent("writer"), "shop/salt", 1);
    assert_eq!(one(&world, "shop/salt"), (StandsAs::Waits, None, None));
    // A person has the last word.
    value(&world, &agent("writer"), "shop/tea", 104);
    assert_eq!(one(&world, "shop/tea"), (StandsAs::Approved, by("mandates/tea"), None));
    world.judge("shop/tea", 4, Act::Approve);
    assert_eq!(one(&world, "shop/tea"), (StandsAs::Approved, by("people/ana"), None));
    world.judge("shop/tea", 4, Act::Refuse);
    assert_eq!(one(&world, "shop/tea").0, StandsAs::Refused);
}

fn a_mandate_that_moved_is_named_where_it_stands<S: Store>(world: World<S>) {
    value(&world, &agent("writer"), "shop/tea", 100);
    value(&world, &agent("writer"), "shop/salt", 100);
    for name in ["shop/tea", "shop/salt"] {
        world.judge(name, 1, Act::Approve);
    }
    give(&world, &json!({"rule": "one-of", "values": [105]}));
    value(&world, &agent("writer"), "shop/oil", 105);
    value(&world, &agent("writer"), "shop/tea", 105);
    value(&world, &agent("writer"), "shop/salt", 105);
    // Here an older version is decided on last, so all that was said is read.
    world.judge("shop/salt", 1, Act::Refuse);
    world.move_page("mandates/tea", "mandates/drinks");
    for name in ["shop/tea", "shop/salt", "shop/oil"] {
        assert_eq!(one(&world, name), (StandsAs::Approved, by("mandates/drinks"), None), "{name}");
    }
}

fn a_decision_about_an_older_version_changes_nothing<S: Store>(world: World<S>) {
    page(&world, "plan", "One.");
    page(&world, "plan", "Two.");
    world.judge("plan", 2, Act::Approve);
    world.judge("plan", 1, Act::Refuse);
    assert_eq!(one(&world, "plan"), (StandsAs::Approved, by("people/ana"), None));
}

fn the_task_is_named<S: Store>(world: World<S>) {
    // A new page of such a task would be a draft first.
    page(&world, "report", "Nothing yet.");
    world.assign(vec![NewTask { needs_yes: true, ..new("write") }]);
    let held = world.claim(&agent("writer")).unwrap().held;
    let push = Push { artifacts: vec![made("report", Some(1), "Words.")], ..done(&held) };
    world.push(&agent("writer"), &push).unwrap();
    page(&world, "other", "Words.");
    let all = stands(&world, &["report", "other"]);
    let report = &all.things[&key("report")];
    assert_eq!((report.stands, report.task.as_ref()), (StandsAs::Waits, Some(&held.task)));
    assert_eq!(all.things[&key("other")].task, None);
    assert_eq!(all.tasks.len(), 1);
    let task = &all.tasks[&held.task];
    assert_eq!((task.title.as_str(), task.by.as_deref()), ("Do write", Some("agents/writer")));
    // Someone else wrote the next version, so it is no longer what the task gave.
    page(&world, "report", "Other words.");
    let all = stands(&world, &["report"]);
    assert_eq!((&all.things[&key("report")].task, all.tasks.len()), (&None, 0));
}

fn what_moved_stands_as_before<S: Store>(world: World<S>) {
    page(&world, "plan", "One.");
    world.judge("plan", 1, Act::Approve);
    world.move_page("plan", "plans/may");
    assert_eq!(one(&world, "plans/may"), (StandsAs::Approved, by("people/ana"), None));
    page(&world, "plans/may", "Two.");
    assert_eq!(one(&world, "plans/may"), (StandsAs::Waits, None, Some(1)));
}

fn a_yes_from_before_it_came_to_power_does_not_count<S: Store>(world: World<S>) {
    page(&world, "plan", "One.");
    world.judge("plan", 1, Act::Approve);
    world.move_page("plan", "handbook/plan");
    assert_eq!(one(&world, "handbook/plan"), (StandsAs::Waits, None, None));
    world.judge("handbook/plan", 1, Act::Approve);
    assert_eq!(one(&world, "handbook/plan"), (StandsAs::Approved, by("people/ana"), None));
}

fn what_nobody_knows_is_left_out<S: Store>(world: World<S>) {
    page(&world, "plan", "One.");
    let all = stands(&world, &["plan", "nothing/here"]);
    assert_eq!(all.things.keys().collect::<Vec<_>>(), [&key("plan")]);
    assert_eq!(all.things[&key("plan")].version, Version(1));
    let nobody = who("people", Role::Read, "page");
    assert!(block_on(world.team.how_things_stand(&nobody, &[key("plan")])).is_err());
}
