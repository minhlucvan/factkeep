//! Somebody tries to learn of a closed page or a closed view through the doors of views.
//!
//! **Two spaces that differ only in what is closed for the reader give the same answer,** with its errors, its counts, its
//! order and its words. Each test builds both and compares all of it. Whoever wrote these did not write views.

use std::collections::BTreeSet;
use std::fmt::Debug;

use factkeep_contract::Version;
use factkeep_store_memory::MemoryStore;
use factkeep_team::shapes::{AskViewGuide, Made, SwitchView, TryView};
use serde_json::Value;

use super::common::in_memory;
use super::*;

type Space = World<MemoryStore>;

/// All seeds in most of the looks.
const SEEDS: &str = r#"view = 1
title = "Seeds"

[read.all]
kind = "seed"
fields = ["title", "Stock", "Grower", "Grower.Load", "page"]

[work.sum]
of = "all"
how = "sum"
field = "Stock"

[work.of_each]
of = "all"
how = "count"
by = "Grower"

[[show]]
look = "number"
value = "{sum}"

[[show]]
look = "bars"
rows = "of_each"

[[show]]
look = "board"
rows = "all"
by = "Grower"

[[show]]
look = "table"
rows = "all"
"#;

const ON_TOP: &str = r#"view = 1
title = "The closed one"
top_of = "seed"

[read.all]
kind = "seed"
fields = ["title", "Stock"]

[[show]]
look = "table"
rows = "all"
"#;

const RARE: &str = r#"view = 1
title = "Rare"

[read.all]
kind = "rare"
only = [{ property = "Price", test = "over", value = 3 }]
fields = ["title", "Price"]

[work.count]
of = "all"
how = "count"

[[show]]
look = "number"
value = "{count}"

[[show]]
look = "table"
rows = "all"
"#;

/// Ben, who may say yes. Everything that is closed is closed for Ben alone.
fn boss() -> Who {
    who("people/ben", Role::Approve, "page")
}

fn put(space: &Space, name: &str, title: &str, body: &Value) {
    let saw = space.get(name).map(|record| record.version);
    let artifact = json!({"_artifact": {"title": title, "body": body}});
    let made = Made { key: key(name), saw, artifact };
    space.push(&ana(), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
}

fn text(space: &Space, name: &str, title: &str, front: &str) {
    put(space, name, title, &json!({"markdown": format!("---\n{front}\n---\n")}));
}

fn has(space: &Space, kind: &str, properties: &Value) {
    let name = format!("types/{kind}");
    if space.get(&name).is_none() {
        put(space, &name, kind, &json!({"markdown": "A kind.\n"}));
    }
    put(
        space,
        &format!("{name}/collection.views"),
        "Views",
        &json!({"json": {"format": 2, "properties": properties}}),
    );
}

/// Two seeds and a grower. A link of each seed leads nowhere that Ben knows.
fn space() -> Space {
    let space = in_memory();
    has(&space, "grower", &json!([{"id": "l", "name": "Load", "field": "load", "type": "number"}]));
    has(
        &space,
        "seed",
        &json!([
            {"id": "s", "name": "Stock", "field": "stock", "type": "number", "unit": "g"},
            {"id": "g", "name": "Grower", "field": "grower", "type": "page", "to": {"key": "types/grower"}},
        ]),
    );
    text(&space, "growers/abe", "Abe", "type: grower\nload: 2");
    text(&space, "seeds/bean", "Bean", "type: seed\nstock: 40\ngrower: \"[[growers/abe]]\"");
    text(&space, "seeds/kale", "Kale", "type: seed\nstock: 7\ngrower: \"[[secret/zoe]]\"");
    text(&space, "seeds/leek", "Leek", "type: seed\nstock: 9\ngrower: \"[[Zoe]]\"");
    space
}

fn rare(space: &Space, price: &str) {
    has(space, "rare", &json!([{"id": "p", "name": price, "field": "price", "type": "number"}]));
}

/// Stores a view as Ana and gives its version.
fn stored(space: &Space, view: &str, file: &str) -> Version {
    let saw = space.get(view).filter(|now| now.key == key(view)).map(|record| record.version);
    let save =
        SaveView { view: key(view), saw, file: file.into(), words: None, held: None, only_for_me: false };
    block_on(space.team.save_view(&ana(), &save)).unwrap().version
}

fn approved(space: &Space, view: &str, file: &str) {
    let version = stored(space, view, file);
    block_on(space.team.approve_view(&ana(), &ApproveView { view: key(view), version })).unwrap();
}

/// To the trash, as another program would do it.
fn trash(space: &Space, name: &str) {
    let mut fact = space.get(name).unwrap().fact;
    fact.value["_artifact"]["trashed"] = json!(true);
    space.put(name, fact);
}

/// The same facts, with these pages closed for Ben. What is not there is closed for nobody.
fn closed(space: &Space, pages: &[&str]) -> Team<MemoryStore> {
    let closed: BTreeSet<FactId> =
        pages.iter().filter_map(|page| space.get(page).filter(|now| now.key == key(page))?.id).collect();
    let may = move |who: &Who, page: &FactId| who.name.as_str() != "people/ben" || !closed.contains(page);
    Team::new(Arc::clone(&space.store), space.clock.clone())
        .with_reader(common::kept)
        .with_keeper(keep)
        .with_walls(may)
}

/// Keeps a small file where all tests read theirs.
fn keep(bytes: &[u8]) -> Result<(), String> {
    let text = std::str::from_utf8(bytes).map_err(|no| no.to_string())?;
    common::folder("Kept", &[("file", text)]);
    Ok(())
}

fn told(what: &impl Debug) -> String {
    format!("{what:#?}")
}

fn asked(team: &Team<MemoryStore>, who: &Who, view: &str, more: &Value) -> String {
    let mut ask = json!({"view": view});
    ask.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    let ask: AskView = serde_json::from_value(ask).unwrap();
    format!("{who:?} asks {more}: {}", told(&block_on(team.view_answer(who, &ask))))
}

/// Every way to ask for one view, by who may work and by who may say yes.
fn every_way(space: &Space, team: &Team<MemoryStore>, view: &str) -> Vec<String> {
    let now = (space.clock)();
    let ways = [
        json!({}),
        json!({"draft": true}),
        json!({"as_of": now}),
        json!({"public_by": now}),
        json!({"file": true, "whole": true}),
        json!({"set": {"nothing": 1}}),
        json!({"on": "seeds/kale"}),
        json!({"on": "secret/zoe"}),
    ];
    [ben(), boss()].iter().flat_map(|who| ways.iter().map(|way| asked(team, who, view, way))).collect()
}

/// What stands around the views: the list, the top of a kind, what is in need, and the guide.
fn around(team: &Team<MemoryStore>) -> Vec<String> {
    let of = |who: &Who| {
        vec![
            told(&block_on(team.views(who))),
            told(&block_on(team.view_on_top(who, &key("types/seed")))),
            told(&block_on(team.views_in_need(who))),
            told(&block_on(team.view_guide(who, &AskViewGuide::default()))),
        ]
    };
    [ben(), boss()].iter().flat_map(of).collect()
}

fn tried(team: &Team<MemoryStore>, file: &str) -> String {
    told(&block_on(team.try_view(&ben(), &TryView { file: file.into(), ..TryView::default() })))
}

fn with_another(inner: &str) -> String {
    format!("view = 1\ntitle = \"Around\"\n\n[[show]]\nlook = \"view\"\nview = \"{inner}\"\n")
}

/// Each of them alone, so that a failure shows where the two spaces differ.
fn are_the_same(one: &[String], other: &[String]) {
    assert_eq!(one.len(), other.len());
    for (one, other) in one.iter().zip(other) {
        assert_eq!(one, other);
    }
}

/// It stands on top of a kind, it needs a property that is gone, and a new version of it waits. Nobody hears of it.
#[test]
fn a_closed_view_is_one_that_never_was() {
    let of = |is_there: bool| {
        let space = space();
        if is_there {
            approved(&space, "views/closed", ON_TOP);
            stored(&space, "views/closed", &ON_TOP.replace("The closed one", "The next closed one"));
        }
        has(
            &space,
            "seed",
            &json!([
                {"id": "s", "name": "Stock", "field": "stock", "type": "number", "unit": "g", "removed": true},
            ]),
        );
        let team = closed(&space, &["views/closed"]);
        let mut all = every_way(&space, &team, "views/closed");
        all.extend(around(&team));
        for version in [Version(1), Version(2), Version(9)] {
            let ask = ApproveView { view: key("views/closed"), version };
            all.push(told(&block_on(team.approve_view(&boss(), &ask))));
        }
        for on in [true, false] {
            let ask = SwitchView { view: key("views/closed"), on, why: String::new() };
            all.push(told(&block_on(team.switch_view(&boss(), &ask))));
        }
        all.push(tried(&team, &with_another("closed")));
        let file = with_another("closed");
        let save = SaveView {
            view: key("views/around"),
            saw: None,
            file,
            words: None,
            held: None,
            only_for_me: false,
        };
        all.push(told(&block_on(team.save_view(&ben(), &save))));
        all
    };
    are_the_same(&of(true), &of(false));
}

/// A view in another one: closed, closed and switched off, closed with a new version, or gone.
#[test]
fn a_closed_view_within_another_is_one_that_is_gone() {
    let of = |what: &str| {
        let space = space();
        approved(&space, "views/inner", SEEDS);
        approved(&space, "views/around", &with_another("inner"));
        match what {
            "gone" => trash(&space, "views/inner"),
            "off" => {
                let ask = SwitchView { view: key("views/inner"), on: false, why: "It is old.".into() };
                block_on(space.team.switch_view(&ana(), &ask)).unwrap();
            }
            "waits" => {
                stored(&space, "views/inner", &SEEDS.replace("\"Seeds\"", "\"Other seeds\""));
            }
            _ => {}
        }
        let team = closed(&space, &["views/inner"]);
        let mut all = every_way(&space, &team, "views/around");
        all.push(tried(&team, &with_another("inner")));
        all.extend(around(&team));
        all
    };
    let gone = of("gone");
    assert!(gone[0].contains("There is no view `inner`"), "{}", gone[0]);
    for what in ["on", "off", "waits"] {
        are_the_same(&of(what), &gone);
    }
}

/// A view left its address. Then a closed one came there, or was there and left it too.
#[test]
fn a_closed_view_does_not_stand_before_one_that_left_the_address() {
    let of = |hidden: &str| {
        let space = space();
        approved(&space, "views/old", SEEDS);
        approved(&space, "views/around", &with_another("old"));
        space.move_page("views/old", "views/new");
        if hidden != "never" {
            approved(&space, "views/old", ON_TOP);
        }
        if hidden == "left" {
            space.move_page("views/old", "views/closed");
        }
        let team = closed(&space, &[if hidden == "left" { "views/closed" } else { "views/old" }]);
        let mut all = every_way(&space, &team, "views/old");
        all.extend(every_way(&space, &team, "views/around"));
        all
    };
    let never = of("never");
    assert!(never[0].contains("views/new"), "the old address still leads to it: {}", never[0]);
    for hidden in ["left", "stands"] {
        are_the_same(&of(hidden), &never);
    }
}

/// A closed seed, a closed grower to whom links lead by address and by title, and a closed page on which it is asked.
#[test]
fn what_a_view_draws_tells_nothing_of_closed_pages() {
    let of = |is_there: bool| {
        let space = space();
        approved(&space, "views/seeds", SEEDS);
        if is_there {
            text(&space, "secret/zoe", "Zoe", "type: grower\nload: 9\nicon: 🌱");
            text(&space, "secret/pea", "Pea", "type: seed\nstock: 5\ngrower: \"[[growers/abe]]\"");
        }
        let team = closed(&space, &["secret/zoe", "secret/pea"]);
        let mut all = every_way(&space, &team, "views/seeds");
        all.push(tried(&team, SEEDS));
        all.extend(around(&team));
        all
    };
    are_the_same(&of(true), &of(false));
}

/// A kind that is closed is in no guide, and a file with its name has the fault of a name that nobody gave.
#[test]
fn the_guide_and_a_try_do_not_know_a_closed_kind() {
    let of = |is_there: bool| {
        let space = space();
        if is_there {
            rare(&space, "Price");
        }
        let team = closed(&space, &["types/rare", "types/rare/collection.views"]);
        let mut all = around(&team);
        let one = AskViewGuide { kind: Some("rare".into()) };
        all.push(told(&block_on(team.view_guide(&ben(), &one))));
        for file in
            [RARE.to_owned(), RARE.replace("\"rare\"", "\"rar\""), SEEDS.replace("\"Stock\"", "\"Price\"")]
        {
            all.push(tried(&team, &file));
        }
        let save = SaveView {
            view: key("views/rare"),
            saw: None,
            file: RARE.into(),
            words: None,
            held: None,
            only_for_me: false,
        };
        all.push(told(&block_on(team.save_view(&ben(), &save))));
        all
    };
    are_the_same(&of(true), &of(false));
}

/// Ben may read the view and not the kind that it reads. The property got another name, or was taken off, or the whole kind
/// is gone: Ben hears the same, also as the one who says yes.
#[test]
fn a_view_of_a_closed_kind_says_the_same_whatever_became_of_it() {
    let of = |what: &str, is_approved: bool| {
        let space = space();
        rare(&space, "Price");
        if is_approved {
            approved(&space, "views/rare", RARE);
        }
        stored(&space, "views/rare", &RARE.replace("value = 3", "value = 4"));
        match what {
            "gone" => {
                ["types/rare/collection.views", "types/rare"].iter().for_each(|name| trash(&space, name))
            }
            "renamed" => rare(&space, "What it costs"),
            "removed" => has(
                &space,
                "rare",
                &json!([
                    {"id": "p", "name": "Price", "field": "price", "type": "number", "removed": true},
                ]),
            ),
            _ => {}
        }
        let team = closed(&space, &["types/rare", "types/rare/collection.views"]);
        let mut all = every_way(&space, &team, "views/rare");
        all.extend(around(&team));
        all.push(asked(&team, &boss(), "views/rare", &json!({"draft": true, "file": true})));
        all
    };
    for is_approved in [true, false] {
        let gone = of("gone", is_approved);
        for what in ["there", "renamed", "removed"] {
            are_the_same(&of(what, is_approved), &gone);
        }
    }
}

/// Ben guesses the text of a closed view and stores it. The answer is the same whether the guess was right.
#[test]
fn nobody_can_ask_whether_a_closed_view_has_this_text() {
    let of = |its_text: &str, saw: Option<Version>| {
        let space = space();
        approved(&space, "views/closed", its_text);
        let team = closed(&space, &["views/closed"]);
        let save = SaveView {
            view: key("views/closed"),
            saw,
            file: SEEDS.into(),
            words: None,
            held: None,
            only_for_me: false,
        };
        told(&block_on(team.save_view(&ben(), &save)))
    };
    for saw in [None, Some(Version(1)), Some(Version(7))] {
        assert_eq!(of(SEEDS, saw), of(ON_TOP, saw), "{saw:?}");
    }
}
