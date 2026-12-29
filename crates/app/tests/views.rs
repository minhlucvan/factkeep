//! What a view reads for whom, and on which day.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::collections::BTreeMap;
use std::sync::Arc;

use common::{World, block_on, key};
use factkeep_app::{Facts, ViewOpened};
use factkeep_contract::{Record, ViewNames};
use factkeep_core::{ViewCell, ViewGives, ViewLack};
use factkeep_store_memory::MemoryStore;
use serde_json::{Value, json};

const TO_ORDER: &str = r#"view = 1
title = "What to order"

[read.low]
kind = "variety"
only = [{ property = "Stock", test = "under", value = 100 }]
fields = ["title", "Stock", "Grower.Load"]

[work.count]
of = "low"
how = "count"

[[show]]
look = "number"
value = "{count}"

[[show]]
look = "table"
rows = "low"
"#;

fn page(title: &str, front: &str) -> Value {
    let text = format!("---\n{front}\n---\n");
    json!({"value": {"_artifact": {"title": title, "body": {"markdown": text}}}, "kind": "derived"})
}

fn beside(collection: &Value) -> Value {
    json!({"value": {"_artifact": {"title": "Views", "body": {"json": collection}}}, "kind": "derived"})
}

/// The invented Larkmoor Seeds: two varieties for all, and one below a place that Ben may not read.
fn world() -> World {
    hidden_world(true)
}

/// The same, with or without what Ben may not read.
fn hidden_world(has_secrets: bool) -> World {
    let world = World::new();
    world.on("01-01");
    world.add("types/variety", page("Variety", "about: seeds"));
    world.add("types/grower", page("Grower", "about: people"));
    let stock = json!({"id": "s", "name": "Stock", "field": "stock", "type": "number", "unit": "g"});
    let grower = json!({"id": "g", "name": "Grower", "field": "grower", "type": "page", "to": {"key": "types/grower"}});
    let load = json!({"id": "l", "name": "Load", "field": "load", "type": "number"});
    world.add("types/variety/collection.views", beside(&json!({"format": 3, "properties": [stock, grower]})));
    world.add("types/grower/collection.views", beside(&json!({"format": 3, "properties": [load]})));
    world.add("growers/ito", page("Ito", "type: grower\nload: 7"));
    if has_secrets {
        world.add("secret/abe", page("Abe", "type: grower\nload: 9"));
        world.add("secret/pea", page("Pea", "type: variety\nstock: 5"));
    }
    world.add("seeds/kale", page("Kale", "type: variety\nstock: 40\ngrower: \"[[growers/ito]]\""));
    world.add("seeds/leek", page("Leek", "type: variety\nstock: 60\ngrower: \"[[secret/abe]]\""));
    world
}

fn everybody(_: &Record) -> bool {
    true
}

/// Ben may not read what stands below `secret`.
fn ben(record: &Record) -> bool {
    !record.key.is_within(&key("secret"))
}

/// The rows for this reader: the title, the stock and the load of the grower.
fn rows(facts: &Facts<Arc<MemoryStore>>, may_read: impl Fn(&Record) -> bool) -> Vec<Vec<String>> {
    let ground = block_on(facts.view_ground(may_read, 0)).unwrap();
    let view = ground.view("to-order", TO_ORDER, &|_| None).unwrap();
    let opened = ViewOpened { me: None, this: None, set: &BTreeMap::new() };
    let mut all = ground.read(&view, &ViewNames::default(), &opened).unwrap();
    let word = |cell: ViewCell| match cell.words() {
        Ok(words) => words.join(", "),
        Err(ViewLack::OutOfSight) => "out of sight".into(),
        Err(ViewLack::Empty) => "empty".into(),
        Err(ViewLack::Unclear) => "unclear".into(),
    };
    let rows = all.rows.remove("low").unwrap().rows;
    rows.into_iter().map(|row| row.cells.into_iter().map(word).collect()).collect()
}

/// Scenario: view-reading: The other page is hidden
#[test]
fn each_reader_gets_only_what_they_may_read() {
    let world = world();
    let all = [["Kale", "40", "7"], ["Leek", "60", "9"], ["Pea", "5", "empty"]];
    let of_ben = [["Kale", "40", "7"], ["Leek", "60", "out of sight"]];
    assert_eq!(rows(&world.facts, everybody), all);
    // Right after the other one, so nothing is left of that answer.
    assert_eq!(rows(&world.facts, ben), of_ben);
    assert_eq!(rows(&world.facts, everybody), all);
}

#[test]
fn a_number_is_worked_out_of_what_its_reader_may_read() {
    let world = world();
    let count = |may_read: &dyn Fn(&Record) -> bool| {
        let ground = block_on(world.facts.view_ground(may_read, 0)).unwrap();
        let view = ground.view("to-order", TO_ORDER, &|_| None).unwrap();
        let opened = ViewOpened { me: None, this: None, set: &BTreeMap::new() };
        let mut all = ground.read(&view, &ViewNames::default(), &opened).unwrap();
        let count = all.results.remove("count").unwrap();
        // Nothing says that there would be more for somebody else.
        assert!(count.left_out.is_empty());
        let Ok(ViewGives::One(added)) = count.gives else { panic!("it is one number") };
        assert!(added.without.is_empty());
        added.worked.value.unwrap().to_string()
    };
    assert_eq!([count(&everybody), count(&ben), count(&everybody)], ["3", "2", "3"]);
}

/// Scenario: view-reading: A hidden page changes no number
#[test]
fn nothing_in_an_answer_differs_because_of_a_page_that_is_hidden() {
    let everything = r#"view = 1
title = "All"

[read.all]
kind = "variety"
sort = { property = "Grower.Load", down = true }
fields = ["title", "Stock", "Grower", "Grower.Load", "page.place", "page.changed"]

[read.heavy]
read = "all"
only = [{ property = "Grower.Load", test = "over", value = 1 }]
fields = ["title"]

[work.sum]
of = "all"
how = "sum"
field = "Stock"

[work.load]
of = "all"
how = "largest"
field = "Grower.Load"

[work.growers]
of = "all"
how = "share"
field = "Stock"
by = "Grower"

[work.heavy]
of = "heavy"
how = "count"

[[show]]
look = "table"
rows = "all"
"#;
    let answer = |world: &World| {
        let ground = block_on(world.facts.view_ground(ben, 0)).unwrap();
        let view = factkeep_app::from_toml(everything).unwrap();
        let opened = ViewOpened { me: None, this: None, set: &BTreeMap::new() };
        ground.read(&view, &ViewNames::default(), &opened).unwrap()
    };
    let (with, without) = (hidden_world(true), hidden_world(false));
    assert_eq!(answer(&with), answer(&without));
    // Leek leads to a page that Ben cannot open in the one world and that never was in the other.
    assert_eq!(answer(&with).rows["heavy"].left_out.values().sum::<usize>(), 1);
}

/// Scenario: view-reading: A right is taken away
#[test]
fn a_right_that_was_taken_away_counts_from_the_next_answer() {
    let world = world();
    let may = std::cell::Cell::new(true);
    let reads = |record: &Record| may.get() || ben(record);
    assert_eq!(rows(&world.facts, reads).len(), 3);
    may.set(false);
    assert_eq!(rows(&world.facts, reads).len(), 2);
}

#[test]
fn a_hidden_kind_and_one_that_never_was_get_the_same_words() {
    let world = world();
    let no_kinds = |record: &Record| !record.key.is_within(&key("types/variety"));
    let says = |may_read: &dyn Fn(&Record) -> bool, kind: &str| {
        let ground = block_on(world.facts.view_ground(may_read, 0)).unwrap();
        let text = TO_ORDER.replace("\"variety\"", &format!("\"{kind}\""));
        ground.view("to-order", &text, &|_| None).unwrap_err().join("\n").replace(kind, "it")
    };
    let hidden = says(&no_kinds, "variety");
    assert_eq!(hidden, says(&no_kinds, "nothing"));
    assert!(hidden.starts_with("line 5: "), "{hidden}");
}

/// Scenario: view-reading: As of a day
#[test]
fn a_past_view_reads_what_stood_there_then() {
    let world = world();
    world.on("03-01").set("seeds/kale", 1, page("Kale", "type: variety\nstock: 90"));
    world.on("04-01").add("seeds/chard", page("Chard", "type: variety\nstock: 1"));
    assert_eq!(rows(&world.facts, everybody)[0], ["Chard", "1", "empty"]);
    assert_eq!(rows(&world.as_of("02-01"), ben), [["Kale", "40", "7"], ["Leek", "60", "out of sight"]]);
    // Nobody gave a public date, so the recorded one counts.
    assert_eq!(rows(&world.public_by("03-02"), ben)[0], ["Kale", "90", "empty"]);
    // The kind of the pages of a folder is that of the day too.
    world.on("05-01").add(
        "loose/collection.views",
        beside(&json!({"format": 2, "gives": {"type": {"key": "types/variety"}}})),
    );
    world.add("loose/bean", page("Bean", "stock: 2"));
    assert_eq!(rows(&world.facts, everybody)[0][0], "Bean");
    assert_eq!(rows(&world.as_of("04-02"), everybody)[0][0], "Chard");
}

/// Scenario: views: A file that cannot be
#[test]
fn each_fault_has_its_line() {
    let world = world();
    let ground = block_on(world.facts.view_ground(everybody, 0)).unwrap();
    let says = |from: &str, to: &str| {
        assert!(TO_ORDER.contains(from), "{from}");
        ground.view("to-order", &TO_ORDER.replacen(from, to, 1), &|_| None).unwrap_err().remove(0)
    };
    assert!(says("property = \"Stock\"", "property = \"Stok\"").starts_with("line 6: "));
    assert!(says("rows = \"low\"", "rows = \"lov\"").starts_with("line 19: "));
    // What is missing has the line of what it is missing from.
    assert!(says("look = \"table\"\nrows = \"low\"", "look = \"table\"").starts_with("line 17: "));
    assert!(says("title = \"What", "titel = \"What").starts_with("line 2: "));
}

#[test]
fn what_views_cannot_read_yet_is_said_and_not_empty() {
    let world = world();
    let ground = block_on(world.facts.view_ground(everybody, 0)).unwrap();
    let text = "view = 1\ntitle = \"Mine\"\n[read.all]\nfrom = \"tasks\"\nfields = [\"title\"]\n[[show]]\nlook = \"list\"\nrows = \"all\"\n";
    let view = ground.view("mine", text, &|_| None).unwrap();
    let opened = ViewOpened { me: None, this: None, set: &BTreeMap::new() };
    let says = ground.read(&view, &ViewNames::default(), &opened).unwrap_err();
    assert!(says[0].contains("tasks") && says[0].contains("yet"), "{says:?}");
}
