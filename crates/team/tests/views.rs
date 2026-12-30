//! Views and closed places. Only here can a place be closed for somebody.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;

use common::{World, agent, ana, block_on, key, made, nothing, who};
use factkeep_contract::{FactId, Store, Timestamp};
use factkeep_team::Team;
use factkeep_team::shapes::{ApproveView, AskView, Push, Role, SaveView, ShownView, Who};
use serde_json::json;

over_both! {
    a_page_that_now_stands_in_a_closed_place_is_in_no_past_view
    a_page_is_not_closed_because_a_closed_one_stood_there
}

const DAY: i64 = 24 * 60;
const FILE: &str = r#"view = 1
title = "Notes"

[read.notes]
below = "shop"
fields = ["title"]

[work.count]
of = "notes"
how = "count"

[[show]]
look = "number"
value = "{count}"

[[show]]
look = "list"
rows = "notes"
"#;

fn ben() -> Who {
    who("people/ben", Role::Work, "page")
}

fn page<S: Store>(world: &World<S>, name: &str, text: &str) {
    world.push(&ana(), &Push { artifacts: vec![made(name, None, text)], ..nothing(None) }).unwrap();
}

/// Two notes in the shop and a view of them that Ana approved, all from one day.
fn shop<S: Store>(world: &World<S>) -> Timestamp {
    page(world, "shop/launch", "One");
    page(world, "shop/plan", "Two");
    let save = SaveView {
        view: key("views/notes"),
        saw: None,
        file: FILE.into(),
        words: Some("# Notes\n".into()),
        held: None,
    };
    let saved = block_on(world.team.save_view(&agent("writer"), &save)).unwrap();
    let yes = ApproveView { view: saved.view, version: saved.version };
    block_on(world.team.approve_view(&ana(), &yes)).unwrap();
    let then = (world.clock)();
    world.later(DAY);
    then
}

/// The same facts, with this one page closed for Ben.
fn closed_for_ben<S: Store>(world: &World<S>, page: &str) -> Team<S> {
    let closed = world.get(page).unwrap().id.unwrap();
    let may = move |who: &Who, page: &FactId| who.name.as_str() != "people/ben" || *page != closed;
    Team::new(Arc::clone(&world.store), world.clock.clone()).with_reader(common::kept).with_walls(may)
}

/// The count, and the page of each row.
fn seen<S: Store>(team: &Team<S>, who: &Who, past: &serde_json::Value) -> (String, Vec<String>) {
    let mut ask = json!({"view": "views/notes"});
    ask.as_object_mut().unwrap().extend(past.as_object().unwrap().clone());
    let ask: AskView = serde_json::from_value(ask).unwrap();
    let shown: ShownView = block_on(team.view_answer(who, &ask)).unwrap();
    let count = shown.show[0].value.as_ref().unwrap().words[0].clone();
    let rows = shown.show[1].rows.iter().map(|row| row.cells[0].words[0].clone()).collect();
    (count, rows)
}

/// Scenario: view-reading: A page that Ben may not read now
///
/// In a past view a page has the address of that day. Rights go by what it is and where it stands now.
fn a_page_that_now_stands_in_a_closed_place_is_in_no_past_view<S: Store>(world: World<S>) {
    let then = shop(&world);
    world.move_page("shop/launch", "board/launch");
    let team = closed_for_ben(&world, "board/launch");
    for past in [json!({"as_of": then}), json!({"public_by": then})] {
        assert_eq!(seen(&team, &ana(), &past), ("2".into(), vec!["shop/launch".into(), "shop/plan".into()]));
        assert_eq!(seen(&team, &ben(), &past), ("1".into(), vec!["shop/plan".into()]), "{past}");
    }
}

/// The other way round: another page took the address of a closed one, and is open.
fn a_page_is_not_closed_because_a_closed_one_stood_there<S: Store>(world: World<S>) {
    let then = shop(&world);
    world.move_page("shop/launch", "board/launch");
    page(&world, "shop/launch", "Another one");
    let team = closed_for_ben(&world, "board/launch");
    let both = ("2".into(), vec!["shop/launch".into(), "shop/plan".into()]);
    assert_eq!(seen(&team, &ben(), &json!({})), both);
    // Then the closed one stood there, so the open one of now does not open it.
    assert_eq!(seen(&team, &ben(), &json!({"as_of": then})), ("1".into(), vec!["shop/plan".into()]));
}
