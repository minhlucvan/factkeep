//! Views and closed places. Only here can a place be closed for somebody.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

#[path = "views/attacks.rs"]
mod attacks;

use std::sync::Arc;

use common::{World, agent, ana, block_on, in_a_file, key, made, nothing, who};
use factkeep_contract::{Expected, Fact, FactId, Kind, Status, Store, Timestamp, Write};
use factkeep_team::shapes::{
    ApproveView, AskView, Push, Role, SaveView, ShownView, SwitchView, TryView, Who,
};
use factkeep_team::{Error, Team};
use serde_json::json;

over_both! {
    a_page_that_now_stands_in_a_closed_place_is_in_no_past_view
    a_page_is_not_closed_because_a_closed_one_stood_there
    a_closed_view_is_none_at_each_door
    a_closed_view_inside_a_view_is_none
    a_closed_view_does_not_stand_before_one_that_left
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
    // Only a write that says so can take an address that a page left.
    let another = json!({"_artifact": {"title": "shop/launch", "body": {"markdown": "Another one"}}});
    let write = Write::new(key("shop/launch"), Fact::new(another, Kind::Asserted, Status::Supported)).anew();
    let expected = vec![Expected { key: key("shop/launch"), version: None }];
    block_on(world.team.write(&ana(), vec![write], expected)).unwrap();
    let team = closed_for_ben(&world, "board/launch");
    let both = ("2".into(), vec!["shop/launch".into(), "shop/plan".into()]);
    assert_eq!(seen(&team, &ben(), &json!({})), both);
    // Then the closed one stood there, so the open one of now does not open it.
    assert_eq!(seen(&team, &ben(), &json!({"as_of": then})), ("1".into(), vec!["shop/plan".into()]));
}

/// Stores a view, and Ana says yes to it.
fn approved<S: Store>(world: &World<S>, view: &str, file: &str) {
    let save = SaveView { view: key(view), saw: None, file: file.into(), words: None, held: None };
    let saved = block_on(world.team.save_view(&agent("writer"), &save)).unwrap();
    let yes = ApproveView { view: saved.view, version: saved.version };
    block_on(world.team.approve_view(&ana(), &yes)).unwrap();
}

fn asked(view: &str) -> AskView {
    serde_json::from_value(json!({"view": view})).unwrap()
}

/// Scenario: view-reading: A page that Ben may not read now
///
/// Ben may approve others, so nothing here is refused for the role.
fn a_closed_view_is_none_at_each_door<S: Store>(world: World<S>) {
    shop(&world);
    let version = world.get("views/notes").unwrap().version;
    let team = closed_for_ben(&world, "views/notes");
    let ben = who("people/ben", Role::Approve, "page");
    let same = |door: &str, answer: &dyn Fn(&str) -> Result<(), Error>| {
        let (closed, never) = (answer("views/notes").unwrap_err(), answer("views/never").unwrap_err());
        assert!(matches!(closed, Error::NotFound(_)), "{door}: {closed}");
        assert_eq!(closed.to_string().replace("views/notes", "views/never"), never.to_string(), "{door}");
    };
    same("answer", &|view| block_on(team.view_answer(&ben, &asked(view))).map(drop));
    same("the draft", &|view| {
        block_on(team.view_answer(&ben, &AskView { draft: true, ..asked(view) })).map(drop)
    });
    same("approve", &|view| {
        block_on(team.approve_view(&ben, &ApproveView { view: key(view), version })).map(drop)
    });
    same("switch", &|view| {
        let off = SwitchView { view: key(view), on: false, why: String::new() };
        block_on(team.switch_view(&ben, &off)).map(drop)
    });
    // Its address is taken, so it cannot be stored there. That it moved, or its version, is not told.
    for saw in [None, Some(version)] {
        let file = FILE.replace("Notes", "Mine");
        let save = SaveView { view: key("views/notes"), saw, file, words: None, held: None };
        let says = block_on(team.save_view(&ben, &save)).unwrap_err();
        assert!(matches!(says, Error::NotFound(_)), "{says}");
    }
    assert_eq!(world.get("views/notes").unwrap().version, version);
    assert_eq!(block_on(team.views(&ben)).unwrap().views, []);
    assert_eq!(block_on(team.views(&ana())).unwrap().views.len(), 1);
}

/// Scenario: view-reading: A page that Ben may not read now
fn a_closed_view_inside_a_view_is_none<S: Store>(world: World<S>) {
    shop(&world);
    let around = "view = 1\ntitle = \"Morning\"\n\n[[show]]\nlook = \"view\"\nview = \"notes\"\n";
    approved(&world, "views/morning", around);
    let team = closed_for_ben(&world, "views/notes");
    let inner = |who: &Who| {
        let shown = block_on(team.view_answer(who, &asked("views/morning"))).unwrap();
        (**shown.show[0].view.as_ref().unwrap()).clone()
    };
    assert_eq!((inner(&ana()).title.as_str(), inner(&ana()).show.len()), ("Notes", 2));
    let closed = inner(&ben());
    // Only the word that stands in the view around it, which Ben can read.
    assert_eq!((closed.title.as_str(), &closed.view, closed.is_off), ("notes", &None, false));
    assert_eq!(closed.problems, ["There is no view `notes` that you can open."]);
    assert!(closed.show.is_empty() && closed.can_set.is_empty() && closed.waits.is_none(), "{closed:?}");
    // Whoever tries a file with it hears what they hear of a view that never was.
    let tried = |name: &str| {
        let ask = json!({"file": around.replace("\"notes\"", &format!("\"{name}\""))});
        let ask: TryView = serde_json::from_value(ask).unwrap();
        block_on(team.try_view(&ben(), &ask)).unwrap().faults.join(" ")
    };
    assert_ne!(tried("notes"), "");
    assert_eq!(tried("notes").replace("notes", "never"), tried("never"));
}

/// Scenario: view-reading: A page that Ben may not read now
///
/// A view left its address, and a closed one came there. The old address goes on leading to the first one.
fn a_closed_view_does_not_stand_before_one_that_left<S: Store>(world: World<S>) {
    shop(&world);
    world.move_page("views/notes", "views/shop-notes");
    approved(&world, "views/notes", &FILE.replace("Notes", "Secret"));
    let team = closed_for_ben(&world, "views/notes");
    let shown = block_on(team.view_answer(&ben(), &asked("views/notes"))).unwrap();
    assert_eq!(shown.view.unwrap().key, key("views/shop-notes"));
    let theirs = block_on(team.view_answer(&ana(), &asked("views/notes"))).unwrap();
    assert_eq!(theirs.title, "Secret");
    // It stands in the list once, and nothing tells of the other one.
    let all = block_on(team.views(&ben())).unwrap().views;
    assert_eq!(all.iter().map(|line| line.view.as_str()).collect::<Vec<_>>(), ["views/shop-notes"]);
}

/// What the views cost whoever opens a page with a kind, and whoever stores one. Run it with
/// `cargo test --release -p factkeep-team --test views what_many_views_cost -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn what_many_views_cost() {
    let folder = tempfile::tempdir().unwrap();
    let world = in_a_file(&folder);
    let middle = |what: &str, all: &mut dyn FnMut()| {
        let mut took: Vec<_> = (0..9)
            .map(|_| {
                let start = std::time::Instant::now();
                all();
                start.elapsed()
            })
            .collect();
        took.sort();
        println!("{what}: {:?}", took[4]);
    };
    page(&world, "shop/launch", "One");
    let mut there = 0;
    for many in [1, 20, 200] {
        for at in there..many {
            approved(&world, &format!("views/v{at}"), FILE);
        }
        there = many;
        middle(&format!("which view is on top, of {many}"), &mut || {
            block_on(world.team.view_on_top(&ben(), &key("types/variety"))).unwrap();
        });
        middle(&format!("the list of {many}"), &mut || drop(block_on(world.team.views(&ben())).unwrap()));
        middle(&format!("the line in Today, of {many}"), &mut || {
            drop(block_on(world.team.views_in_need(&ana())).unwrap());
        });
    }
}
