//! What a person puts aside, and a day that is over.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;

use common::{World, agent, ana, at, block_on, key, made, new, nothing, who};
use factkeep_contract::{Act, Dependency, Expected, Fact, FactId, Key, Kind, Status, Store, Version, Write};
use factkeep_team::shapes::{
    DayAsk, Did, Judge, Judged, MoveTask, NewTask, PastDay, Push, PutAside, Role, SeenBy, TakeBack, TaskIs,
    Today, WasPutAside, Who,
};
use factkeep_team::{Error, Team};
use serde_json::json;

over_both! {
    something_is_put_aside
    it_comes_back
    something_that_does_not_wait
    what_moves_stays_aside
    the_day_before
    the_morning_far_from_utc
    something_changed_since
    a_day_that_is_not_over
    a_closed_page_is_not_in_the_day
}

const DAY: i64 = 24 * 60;

fn tom() -> Who {
    who("people/tom", Role::Approve, "page")
}

fn page<S: Store>(world: &World<S>, who: &Who, name: &str, saw: Option<u64>, text: &str) {
    world.push(who, &Push { artifacts: vec![made(name, saw, text)], ..nothing(None) }).unwrap();
}

/// A page that a person approved and an agent changed, so that it waits in version 2.
fn waiting<S: Store>(world: &World<S>, name: &str) {
    page(world, &ana(), name, None, "One");
    world.judge(name, 1, Act::Approve);
    page(world, &agent("writer"), name, Some(1), "Two");
}

fn today<S: Store>(world: &World<S>, who: &Who, seen: &SeenBy) -> Today {
    block_on(world.team.today(who, seen)).unwrap()
}

fn yes(day: &Today) -> Vec<Dependency> {
    assert_eq!((day.yes.len(), day.aside.len()), (day.yes_total, day.aside_total));
    day.yes.iter().map(|one| one.what.clone()).collect()
}

/// Puts it aside, and keeps that as a server does.
fn aside<S: Store>(
    world: &World<S>,
    who: &Who,
    seen: &mut SeenBy,
    ask: &PutAside,
) -> Result<WasPutAside, Error> {
    let last = world.last();
    let (name, was) = block_on(world.team.put_aside(who, seen, ask))?;
    assert_eq!(world.last(), last, "it is no fact");
    if was.now.until.is_some() {
        seen.aside.insert(name, was.now.clone());
    } else {
        seen.aside.remove(&name);
    }
    Ok(was)
}

fn until(name: &str, version: u64, until: &str) -> PutAside {
    PutAside { key: key(name), version: Version(version), until: Some(until.into()), offset: None }
}

/// Scenario: decide-today: Something is put aside
fn something_is_put_aside<S: Store>(world: World<S>) {
    for name in ["shop/launch", "shop/plan"] {
        waiting(&world, name);
    }
    let mut seen = SeenBy::default();
    let was = aside(&world, &ana(), &mut seen, &until("shop/launch", 2, "2026-03-05")).unwrap();
    assert_eq!(was.undo.until, None);
    let day = today(&world, &ana(), &seen);
    assert_eq!(yes(&day), [at("shop/plan", 2)]);
    assert_eq!((&day.aside[0].what, day.aside[0].until.as_str()), (&at("shop/launch", 2), "2026-03-05"));
    // Another day, with the way back to the first.
    let again = aside(&world, &ana(), &mut seen, &until("shop/launch", 2, "2026-03-09")).unwrap();
    assert_eq!(again.undo.until.as_deref(), Some("2026-03-05"));
    // It waits for everyone else as before.
    assert_eq!(yes(&today(&world, &tom(), &SeenBy::default())).len(), 2);
}

/// Scenario: decide-today: It comes back
fn it_comes_back<S: Store>(world: World<S>) {
    waiting(&world, "shop/launch");
    let mut seen = SeenBy::default();
    let ask = until("shop/launch", 2, "2026-03-03");
    let undo = aside(&world, &ana(), &mut seen, &ask).unwrap().undo;
    aside(&world, &ana(), &mut seen, &undo).unwrap();
    assert_eq!(yes(&today(&world, &ana(), &seen)), [at("shop/launch", 2)], "it was taken back");
    aside(&world, &ana(), &mut seen, &ask).unwrap();
    world.later(DAY);
    assert_eq!(yes(&today(&world, &ana(), &seen)), [], "the day before");
    world.later(DAY);
    assert_eq!(yes(&today(&world, &ana(), &seen)), [at("shop/launch", 2)], "that day");
    aside(&world, &ana(), &mut seen, &until("shop/launch", 2, "2026-04-01")).unwrap();
    page(&world, &agent("writer"), "shop/launch", Some(2), "Three");
    assert_eq!(yes(&today(&world, &ana(), &seen)), [at("shop/launch", 3)], "there is a new version");
}

/// Scenario: decide-today: Something that does not wait is put aside
fn something_that_does_not_wait<S: Store>(world: World<S>) {
    waiting(&world, "shop/launch");
    page(&world, &ana(), "shop/notes", None, "Nobody asks");
    let refused = |ask: &PutAside, words: &str| {
        let error = aside(&world, &ana(), &mut SeenBy::default(), ask).unwrap_err().to_string();
        assert!(error.contains(words), "{error}");
    };
    refused(&until("shop/notes", 1, "2026-03-05"), "does not wait for you");
    refused(&until("shop/none", 1, "2026-03-05"), "does not wait for you");
    refused(&until("shop/launch", 1, "2026-03-05"), "does not wait for you");
    for day in ["2026-03-01", "2025-12-31", "Friday", "2026-02-30"] {
        refused(&until("shop/launch", 2, day), "no day to come");
    }
    let mut seen = SeenBy::default();
    let ask = until("shop/launch", 2, "2026-03-05");
    // Whoever may not approve has nothing there to put aside, and an agent has no day.
    let worker = who("people/mai", Role::Work, "page");
    assert!(aside(&world, &worker, &mut seen, &ask).is_err());
    assert!(aside(&world, &agent("writer"), &mut seen, &ask).is_err());
}

fn what_moves_stays_aside<S: Store>(world: World<S>) {
    waiting(&world, "shop/launch");
    let mut seen = SeenBy::default();
    aside(&world, &ana(), &mut seen, &until("shop/launch", 2, "2026-03-05")).unwrap();
    world.move_page("shop/launch", "shop/start");
    let day = today(&world, &ana(), &seen);
    let version = world.get("shop/start").unwrap().version;
    // A move that writes a version asks again. One that does not leaves it aside.
    if version == Version(2) {
        assert_eq!((yes(&day), &day.aside[0].what.key), (vec![], &key("shop/start")));
    } else {
        assert_eq!(yes(&day), [at("shop/start", version.0)]);
    }
}

fn decide<S: Store>(world: &World<S>, who: &Who, name: &str, version: u64, act: Act) -> u64 {
    let judge = Judge {
        key: key(name),
        saw: Version(version),
        act,
        text: if act == Act::Refuse { "June is missing".into() } else { String::new() },
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    block_on(world.team.review(who, &judge)).unwrap().at.version.0
}

fn day<S: Store>(world: &World<S>, who: &Who, day: &str) -> Result<PastDay, Error> {
    block_on(world.team.past_day(who, &DayAsk { day: day.into(), offset: None }))
}

fn price<S: Store>(world: &World<S>, name: &str, value: u64) {
    let saw = world.get(name).map(|record| record.version);
    let write = Write::new(key(name), Fact::new(value, Kind::Asserted, Status::Proposed));
    let expected = Expected { key: key(name), version: saw };
    block_on(world.team.write(&agent("writer"), vec![write], vec![expected])).unwrap();
}

/// A day of Ana: a yes, a no, a task, and two prices that a mandate accepted. Gives the decision of the yes.
fn a_day<S: Store>(world: &World<S>) -> u64 {
    let terms = common::mandate(&json!({
        "covers": {"scope": "shop/market", "from": ["agents"]}, "until": "2026-06-30", "sample": 0,
    }));
    let push = Push {
        artifacts: vec![factkeep_team::shapes::Made { key: key("mandates/tea"), saw: None, artifact: terms }],
        ..nothing(None)
    };
    world.push(&agent("writer"), &push).unwrap();
    world.judge("mandates/tea", 1, Act::Approve);
    waiting(world, "shop/launch");
    waiting(world, "shop/plan");
    waiting(world, "shop/other");
    let task = world.assign(vec![NewTask { agent: Some(key("people/ana")), ..new("call") }]).remove(0);
    world.later(DAY);
    let said = decide(world, &ana(), "shop/launch", 2, Act::Approve);
    world.later(1);
    decide(world, &ana(), "shop/plan", 2, Act::Refuse);
    decide(world, &tom(), "shop/other", 2, Act::Approve);
    let saw = world.get(task.as_str()).unwrap().version;
    let ask =
        MoveTask { task, saw, to: TaskIs::Done, note: String::new(), for_nobody: false, writing: false };
    block_on(world.team.move_task(&ana(), &ask)).unwrap();
    for name in ["shop/market/green", "shop/market/black"] {
        price(world, name, 4);
    }
    said
}

/// Scenario: decide-today: The day before
fn the_day_before<S: Store>(world: World<S>) {
    a_day(&world);
    world.later(DAY);
    price(&world, "shop/market/green", 5);
    let past = day(&world, &ana(), "2026-03-02").unwrap();
    let decided: Vec<_> = past.decided.iter().map(|one| (one.pages[0].clone(), one.judged)).collect();
    assert_eq!(
        decided,
        [(at("shop/plan", 2), Some(Judged::Refused)), (at("shop/launch", 2), Some(Judged::Approved))]
    );
    assert_eq!((past.decided_total, past.finished_total), (2, 1));
    assert_eq!((past.finished[0].act, past.finished[0].title.as_str()), (Did::Did, "Do call"));
    let [one] = past.without.as_slice() else { panic!("{:?}", past.without) };
    assert_eq!((&one.mandate, one.accepted, one.some.len()), (&key("mandates/tea"), 2, 2));
    // The day before that one, and one on which nothing was.
    assert!(day(&world, &ana(), "2026-03-01").unwrap().without.is_empty());
    let empty = PastDay { day: "2026-02-01".into(), ..PastDay::default() };
    assert_eq!(day(&world, &ana(), "2026-02-01").unwrap(), empty);
    // A server that has just started tells the same.
    let again = Team::new(Arc::clone(&world.store), world.clock.clone());
    assert_eq!(
        block_on(again.past_day(&ana(), &DayAsk { day: past.day.clone(), offset: None })).unwrap(),
        past
    );
}

/// Scenario: decide-today: The morning far from UTC
fn the_morning_far_from_utc<S: Store>(world: World<S>) {
    for name in ["shop/launch", "shop/plan"] {
        waiting(&world, name);
    }
    world.judge("shop/launch", 2, Act::Approve);
    // Six in the morning of the second, seven hours ahead of UTC, where it is still the first.
    world.later(14 * 60);
    world.judge("shop/plan", 2, Act::Refuse);
    let by = |day: &str, offset: Option<i32>| {
        block_on(world.team.past_day(&ana(), &DayAsk { day: day.into(), offset }))
    };
    let decided: Vec<_> = by("2026-03-01", Some(420)).unwrap().decided;
    assert!(decided.iter().any(|one| one.pages[0] == at("shop/launch", 2)));
    assert!(!decided.iter().any(|one| one.pages[0] == at("shop/plan", 2)), "that is of this morning");
    for (day, offset) in [("2026-03-01", None), ("2026-03-02", Some(420)), ("2026-02-28", Some(900))] {
        assert!(matches!(by(day, offset), Err(Error::Invalid(_))), "{day} {offset:?}");
    }
    // Until tomorrow by that clock, so it comes back at midnight there.
    waiting(&world, "shop/rent");
    let mut seen = SeenBy::default();
    let ask = |day: &str| PutAside { offset: Some(420), ..until("shop/rent", 2, day) };
    assert!(matches!(aside(&world, &ana(), &mut seen, &ask("2026-03-02")), Err(Error::Invalid(_))));
    aside(&world, &ana(), &mut seen, &ask("2026-03-03")).unwrap();
    let is_aside = |seen: &SeenBy| today(&world, &ana(), seen).aside_total == 1;
    world.later(17 * 60 + 59);
    assert!(is_aside(&seen), "a minute to midnight");
    world.later(1);
    assert!(!is_aside(&seen), "midnight there, five in the afternoon in UTC");
}

/// Scenario: decide-today: Something changed since
fn something_changed_since<S: Store>(world: World<S>) {
    let said = a_day(&world);
    world.later(DAY);
    let before = day(&world, &ana(), "2026-03-02").unwrap();
    let back = TakeBack { id: None, key: Some(key("shop/launch")), decision: Version(said) };
    block_on(world.team.take_back(&ana(), &back)).unwrap();
    let mut artifact = made("shop/plan", Some(2), "Three");
    artifact.artifact["_artifact"]["title"] = json!("Another title");
    world.push(&agent("writer"), &Push { artifacts: vec![artifact], ..nothing(None) }).unwrap();
    price(&world, "shop/market/green", 5);
    assert_eq!(day(&world, &ana(), "2026-03-02").unwrap(), before);
}

/// Scenario: decide-today: A day that is not over
fn a_day_that_is_not_over<S: Store>(world: World<S>) {
    for text in ["2026-03-01", "2026-03-02", "yesterday", "", "2026-02-30"] {
        let error = day(&world, &ana(), text).unwrap_err().to_string();
        assert!(error.contains("no day that is over"), "{error}");
    }
    assert!(day(&world, &agent("writer"), "2026-02-28").is_err(), "an agent has no day");
}

/// What closed since is not in it, and not counted.
fn a_closed_page_is_not_in_the_day<S: Store>(world: World<S>) {
    a_day(&world);
    world.later(DAY);
    // A fact below a closed page is closed with it.
    page(&world, &ana(), "shop/market/green", Some(1), "A page now");
    waiting(&world, "shop/more");
    let closed = ["shop/launch", "shop/market/green", "shop/more"];
    let closed = closed.map(|name| world.get(name).unwrap().id.unwrap());
    let may = move |who: &Who, page: &FactId| who.name.as_str() != "people/ana" || !closed.contains(page);
    let team = Team::new(Arc::clone(&world.store), world.clock.clone()).with_walls(may);
    let past = block_on(team.past_day(&ana(), &DayAsk { day: "2026-03-02".into(), offset: None })).unwrap();
    assert_eq!((past.decided_total, &past.decided[0].pages[0]), (1, &at("shop/plan", 2)));
    let some: Vec<&Key> = past.without[0].some.iter().map(|one| &one.key).collect();
    assert_eq!((past.without[0].accepted, some), (1, vec![&key("shop/market/black")]));
    // Nor is what waits there in the day of now.
    let waits = |who: &Who| yes(&block_on(team.today(who, &SeenBy::default())).unwrap()).len();
    assert_eq!((waits(&ana()), waits(&tom())), (0, 1));
}
