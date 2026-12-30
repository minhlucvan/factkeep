//! Views and closed places. Only here can a place be closed for somebody.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

#[path = "views/attacks.rs"]
mod attacks;

use std::sync::Arc;

use common::{World, agent, ana, block_on, in_a_file, key, made, nothing, who};
use factkeep_contract::{Expected, Fact, FactId, Kind, Status, Store, Timestamp, Version, Write};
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
    a_view_only_for_me_is_seen_by_its_owner_alone
    what_is_mine_never_follows_by_itself
    mine_never_stands_in_for_the_one_for_all
    mine_is_off_when_the_view_for_all_is_off
    a_view_only_for_me_is_at_no_other_door
    suggesting_mine_to_all_makes_a_draft_that_needs_a_yes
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
        only_for_me: false,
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
    let save = SaveView {
        view: key(view),
        saw: None,
        file: file.into(),
        words: None,
        held: None,
        only_for_me: false,
    };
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
        let save =
            SaveView { view: key("views/notes"), saw, file, words: None, held: None, only_for_me: false };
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

/// Stores a view only for whoever asks, and gives its version.
fn only<S: Store>(world: &World<S>, who: &Who, view: &str, saw: Option<Version>, file: &str) -> Version {
    let save = SaveView {
        view: key(view),
        saw,
        file: file.into(),
        words: Some(format!("# {view}\n")),
        held: None,
        only_for_me: true,
    };
    block_on(world.team.save_view(who, &save)).unwrap().version
}

/// What a reader sees of a view, with `more` added to the question.
fn shown_as<S: Store>(team: &Team<S>, who: &Who, view: &str, more: serde_json::Value) -> ShownView {
    let mut ask = json!({"view": view});
    ask.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    let ask: AskView = serde_json::from_value(ask).unwrap();
    block_on(team.view_answer(who, &ask)).unwrap()
}

/// Stores a new version of the view for all, as an agent, and Ana says yes to it.
fn change_all<S: Store>(world: &World<S>, file: &str, title: &str) -> Version {
    let before = world.get("views/notes").unwrap();
    let save = SaveView {
        view: key("views/notes"),
        saw: Some(before.version),
        file: file.into(),
        words: Some(format!("# {title}\n")),
        held: None,
        only_for_me: false,
    };
    let saved = block_on(world.team.save_view(&agent("writer"), &save)).unwrap();
    let yes = ApproveView { view: saved.view, version: saved.version };
    block_on(world.team.approve_view(&ana(), &yes)).unwrap();
    saved.version
}

/// Scenario: views: A view only for me
fn a_view_only_for_me_is_seen_by_its_owner_alone<S: Store>(world: World<S>) {
    shop(&world);
    let mine = FILE.replace("title = \"Notes\"", "title = \"My notes\"");
    let saved = only(&world, &ana(), "views/notes", None, &mine);
    assert_eq!(saved, Version(1));
    let title_of = |view: &str| {
        let one: AskView = serde_json::from_value(json!({"view": view})).unwrap();
        block_on(world.team.view_answer(&ana(), &one)).unwrap().title
    };
    assert_eq!(title_of("views/notes"), "My notes");
    let hers = shown_as(&world.team, &ana(), "views/notes", json!({}));
    assert_eq!((hers.title.as_str(), hers.yours), ("My notes", true));
    let his = shown_as(&world.team, &ben(), "views/notes", json!({}));
    assert_eq!((his.title.as_str(), his.yours), ("Notes", false));
    let lines = |who: &Who| block_on(world.team.views(who)).unwrap().views;
    let hers: Vec<_> = lines(&ana()).into_iter().map(|line| (line.view, line.yours)).collect();
    assert_eq!(hers, [(key("views/notes"), true)]);
    let his: Vec<_> = lines(&ben()).into_iter().map(|line| (line.view, line.yours)).collect();
    assert_eq!(his, [(key("views/notes"), false)]);
    // One that is only hers stands in her list, and in nobody else's.
    only(&world, &ana(), "views/mine", None, &FILE.replace("Notes", "Mine"));
    assert_eq!(lines(&ana()).len(), 2);
    assert!(lines(&ben()).iter().all(|line| line.view != key("views/mine")));
}

/// Scenario: views: What is mine never follows by itself
fn what_is_mine_never_follows_by_itself<S: Store>(world: World<S>) {
    shop(&world);
    let mine = FILE.replace("title = \"Notes\"", "title = \"My notes\"");
    let made = only(&world, &ana(), "views/notes", None, &mine);
    let first = shown_as(&world.team, &ana(), "views/notes", json!({"file": true}));
    assert_eq!((first.title.as_str(), first.yours, first.all_changed), ("My notes", true, None));
    assert_eq!(first.file.as_deref(), Some(mine.as_str()));
    assert_eq!(first.view.as_ref().unwrap().version, made);

    world.later(DAY);
    let two = FILE.replace("title = \"Notes\"", "title = \"Notes two\"");
    change_all(&world, &two, "Notes two");
    let at = world.get("views/notes").unwrap().recorded_at;
    let changed = shown_as(&world.team, &ana(), "views/notes", json!({"file": true}));
    assert_eq!((changed.title.as_str(), changed.yours, changed.all_changed), ("My notes", true, Some(at)));
    assert_eq!(changed.view.as_ref().unwrap().version, made, "it never follows by itself");
    let his = shown_as(&world.team, &ben(), "views/notes", json!({}));
    assert_eq!((his.title.as_str(), his.yours), ("Notes two", false));

    // Take it: the owner takes the one for all as their own.
    let all = shown_as(&world.team, &ana(), "views/notes", json!({"for_all": true, "file": true}));
    assert_eq!((all.title.as_str(), all.yours), ("Notes two", false));
    let taken = only(&world, &ana(), "views/notes", Some(made), all.file.as_deref().unwrap());
    let after_take = shown_as(&world.team, &ana(), "views/notes", json!({"file": true}));
    assert_eq!(
        (after_take.title.as_str(), after_take.yours, after_take.all_changed),
        ("Notes two", true, None)
    );
    assert_eq!(after_take.view.as_ref().unwrap().version, taken);

    // Keep mine: another change of the one for all, and the owner keeps theirs.
    world.later(DAY);
    change_all(&world, &FILE.replace("Notes", "Notes three"), "Notes three");
    let again = shown_as(&world.team, &ana(), "views/notes", json!({"file": true}));
    assert_eq!(again.title, "Notes two");
    assert!(again.all_changed.is_some());
    let kept = only(&world, &ana(), "views/notes", Some(taken), again.file.as_deref().unwrap());
    let after_keep = shown_as(&world.team, &ana(), "views/notes", json!({}));
    assert_eq!(
        (after_keep.title.as_str(), after_keep.yours, after_keep.all_changed),
        ("Notes two", true, None)
    );
    assert_eq!(after_keep.view.unwrap().version, kept);
    assert_eq!(shown_as(&world.team, &ben(), "views/notes", json!({})).title, "Notes three");
}

/// Scenario: views: Mine never stands in for the one for all
fn mine_never_stands_in_for_the_one_for_all<S: Store>(world: World<S>) {
    shop(&world);
    only(&world, &ana(), "views/notes", None, &FILE.replace("title = \"Notes\"", "title = \"My notes\""));
    let around = "view = 1\ntitle = \"Around\"\n\n[[show]]\nlook = \"view\"\nview = \"notes\"\n";
    approved(&world, "views/around", around);
    let inner = |who: &Who| {
        let shown = shown_as(&world.team, who, "views/around", json!({}));
        let inside = shown.show[0].view.as_ref().unwrap().clone();
        inside.title
    };
    assert_eq!(inner(&ana()), "Notes", "a view in another takes the one for all");
    assert_eq!(inner(&ben()), "Notes");
    // A try of a file with it in it takes the one for all too.
    let file = "view = 1\ntitle = \"Try\"\n\n[[show]]\nlook = \"view\"\nview = \"notes\"\n";
    for who in [&ana(), &ben()] {
        let ask: TryView = serde_json::from_value(json!({"file": file})).unwrap();
        assert_eq!(
            block_on(world.team.try_view(who, &ask)).unwrap().faults,
            Vec::<String>::new(),
            "{}",
            who.name
        );
    }
}

/// Scenario: views: Mine is off when the view for all is off
fn mine_is_off_when_the_view_for_all_is_off<S: Store>(world: World<S>) {
    shop(&world);
    only(&world, &ana(), "views/notes", None, &FILE.replace("title = \"Notes\"", "title = \"My notes\""));
    let switch = |on: bool| {
        let ask = SwitchView { view: key("views/notes"), on, why: "Old.".into() };
        block_on(world.team.switch_view(&ana(), &ask)).unwrap()
    };
    switch(false);
    let off = shown_as(&world.team, &ana(), "views/notes", json!({}));
    assert_eq!((off.title.as_str(), off.yours, off.is_off), ("My notes", true, true));
    assert!(off.show.is_empty() && off.can_set.is_empty(), "{off:?}");
    switch(true);
    let on = shown_as(&world.team, &ana(), "views/notes", json!({}));
    assert_eq!((on.title.as_str(), on.is_off), ("My notes", false));
    assert!(!on.show.is_empty());
}

/// Scenario: views: Nothing of mine at any other door
fn a_view_only_for_me_is_at_no_other_door<S: Store>(world: World<S>) {
    shop(&world);
    only(&world, &ana(), "views/mine", None, &FILE.replace("title = \"Notes\"", "title = \"Mine\""));
    let ben = who("people/ben", Role::Approve, "page");
    let never = |door: &str, go: &dyn Fn(&str) -> Result<(), Error>| {
        let (closed, none) = (go("views/mine").unwrap_err(), go("views/never").unwrap_err());
        assert!(matches!(closed, Error::NotFound(_)), "{door}: {closed}");
        assert_eq!(closed.to_string().replace("views/mine", "views/never"), none.to_string(), "{door}");
    };
    never("answer", &|view| block_on(world.team.view_answer(&ben, &asked(view))).map(drop));
    never("draft", &|view| {
        block_on(world.team.view_answer(&ben, &AskView { draft: true, ..asked(view) })).map(drop)
    });
    never("past", &|view| {
        let ask: AskView =
            serde_json::from_value(json!({"view": view, "as_of": "2026-12-01T00:00:00Z"})).unwrap();
        block_on(world.team.view_answer(&ben, &ask)).map(drop)
    });
    never("approve", &|view| {
        let ask = ApproveView { view: key(view), version: Version(1) };
        block_on(world.team.approve_view(&ben, &ask)).map(drop)
    });
    never("switch", &|view| {
        let ask = SwitchView { view: key(view), on: false, why: String::new() };
        block_on(world.team.switch_view(&ben, &ask)).map(drop)
    });
    let his = block_on(world.team.views(&ben)).unwrap().views;
    assert!(his.iter().all(|line| line.view != key("views/mine") && !line.yours), "{his:?}");
    // A try of a file that names it is the same as one that names a view that never was.
    let tried = |name: &str| {
        let file = format!("view = 1\ntitle = \"Try\"\n\n[[show]]\nlook = \"view\"\nview = \"{name}\"\n");
        let ask: TryView = serde_json::from_value(json!({"file": file})).unwrap();
        block_on(world.team.try_view(&ben, &ask)).unwrap().faults.join(" ")
    };
    assert_eq!(tried("mine").replace("mine", "never"), tried("never"));
    assert_eq!(shown_as(&world.team, &ana(), "views/mine", json!({})).yours, true);
    // An agent cannot keep one only for itself: it makes a draft for all.
    let save = SaveView {
        view: key("views/mine"),
        saw: None,
        file: FILE.into(),
        words: None,
        held: None,
        only_for_me: true,
    };
    let says = block_on(world.team.save_view(&agent("writer"), &save)).unwrap_err();
    assert!(matches!(says, Error::OnlyPeople { .. }), "{says}");
}

/// Scenario: views: Suggesting mine to all
fn suggesting_mine_to_all_makes_a_draft_that_needs_a_yes<S: Store>(world: World<S>) {
    shop(&world);
    only(&world, &ana(), "views/notes", None, &FILE.replace("title = \"Notes\"", "title = \"My notes\""));
    let mine = shown_as(&world.team, &ana(), "views/notes", json!({"file": true}));
    // Take the view that only Ana sees and suggest it to all: that is a draft, and it waits.
    let save = SaveView {
        view: key("views/notes"),
        saw: None,
        file: mine.file.clone().unwrap(),
        words: Some("# Notes\n".into()),
        held: None,
        only_for_me: false,
    };
    // There is already a view for all, so the draft comes after it.
    let before = world.get("views/notes").unwrap();
    let save = SaveView { saw: Some(before.version), ..save };
    let suggested = block_on(world.team.save_view(&ana(), &save)).unwrap();
    assert_eq!(suggested.version, Version(2));
    // Others still see the one for all that was there, not Ana's.
    assert_eq!(shown_as(&world.team, &ben(), "views/notes", json!({})).title, "Notes");
    let yes = ApproveView { view: suggested.view.clone(), version: suggested.version };
    block_on(world.team.approve_view(&ana(), &yes)).unwrap();
    let his = shown_as(&world.team, &ben(), "views/notes", json!({}));
    assert_eq!((his.title.as_str(), his.yours), ("My notes", false));
    // Ana still has hers, and the one for all is now hers too.
    let hers = shown_as(&world.team, &ana(), "views/notes", json!({}));
    assert_eq!((hers.title.as_str(), hers.yours), ("My notes", true));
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
