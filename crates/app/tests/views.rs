//! What a view reads for whom, and on which day.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

#[path = "views/attacks.rs"]
mod attacks;

use std::collections::BTreeMap;
use std::sync::Arc;

use common::{World, block_on, key};
use factkeep_app::{Facts, ViewAnswer, ViewOpened, ViewSight};
use factkeep_contract::{Key, Record, ViewNames};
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
    json!({"value": {"_artifact": {"title": title, "body": {"markdown": text}}}, "kind": "derived", "status": "supported"})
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
        Err(ViewLack::OtherUnit) => "another unit".into(),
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

/// The invented varieties of Larkmoor Seeds with what their batches hold. Ben may not read what stands below `secret`.
fn batches(has_secrets: bool) -> World {
    let world = World::new();
    world.on("01-01");
    world.add("types/variety", page("Variety", "about: seeds"));
    world.add("types/batch", page("Batch", "about: bags"));
    let variety = json!({"id": "v", "name": "Variety", "field": "variety", "type": "page", "to": {"key": "types/variety"}});
    let weight = json!({"id": "w", "name": "Weight", "field": "weight", "type": "number", "unit": "g"});
    world.add("types/batch/collection.views", beside(&json!({"format": 4, "properties": [variety, weight]})));
    let kept = json!({"id": "k", "name": "Kept", "field": "kept", "type": "number", "unit": "g", "from":
        {"kind": {"key": "types/batch"}, "through": "v", "how": "sum", "field": "w"}});
    let twice = json!({"id": "d", "name": "Twice", "field": "twice", "type": "number", "unit": "g", "formula": "{k} * 2"});
    world.add("types/variety/collection.views", beside(&json!({"format": 4, "properties": [kept, twice]})));
    world.add("seeds/kale", page("Curly Kale", "type: variety"));
    world.add("batches/one", page("One", "type: batch\nvariety: \"[[seeds/kale]]\"\nweight: 100"));
    // This one names the page by its title.
    world.add("batches/two", page("Two", "type: batch\nvariety: \"[[Curly Kale]]\"\nweight: 20"));
    world.add("batches/bare", page("Bare", "type: batch\nvariety: \"[[seeds/kale]]\""));
    if has_secrets {
        world.add("secret/big", page("Big", "type: batch\nvariety: \"[[seeds/kale]]\"\nweight: 300"));
        world.add("secret/bare", page("Bare too", "type: batch\nvariety: \"[[seeds/kale]]\""));
    }
    world
}

const KEPT: &str = r#"view = 1
title = "What we have"

[read.all]
kind = "variety"
fields = ["title", "Kept", "Twice"]

[read.plenty]
read = "all"
only = [{ property = "Kept", test = "over", value = 200 }]
fields = ["title"]

[read.batches]
kind = "batch"
fields = ["Variety", "Weight", "Variety.Kept"]

[work.sum]
of = "all"
how = "sum"
field = "Kept"

[work.by_variety]
of = "batches"
how = "count"
by = "Variety"

[[show]]
look = "table"
rows = "plenty"

[[show]]
look = "bars"
rows = "by_variety"

[[show]]
look = "number"
value = "{sum}"
"#;

fn kept(facts: &Facts<Arc<MemoryStore>>, may_read: impl Fn(&Record) -> bool) -> ViewAnswer {
    let ground = block_on(facts.view_ground(may_read, 0)).unwrap();
    let view = factkeep_app::from_toml(KEPT).unwrap();
    let opened = ViewOpened { me: None, this: None, set: &BTreeMap::new() };
    ground.read(&view, &ViewNames::default(), &opened).unwrap()
}

/// Kept and what is worked out from it, and how many batches have no weight.
fn kept_of_kale(answer: &ViewAnswer) -> (Vec<String>, usize) {
    let cells = &answer.rows["all"].rows[0].cells;
    let ViewCell::WorkedOut(sum) = &cells[1] else { panic!("{cells:?}") };
    let words = cells[1..].iter().flat_map(|cell| cell.words().unwrap()).collect();
    (words, sum.partly.values().map(|left| left.empty + left.unread).sum())
}

/// Scenario: computed-values: Two readers with different rights
/// Scenario: computed-values: The pages that a sum left out
/// Scenario: computed-values: The same answer without the hidden pages
#[test]
fn a_sum_in_a_view_counts_only_what_its_reader_may_read() {
    let (with, without) = (batches(true), batches(false));
    let of_all = (vec!["420".to_owned(), "840".to_owned()], 2);
    let of_ben = (vec!["120".to_owned(), "240".to_owned()], 1);
    // In both orders, so nothing is kept of the answer before.
    assert_eq!(kept_of_kale(&kept(&with.facts, everybody)), of_all);
    assert_eq!(kept_of_kale(&kept(&with.facts, ben)), of_ben);
    assert_eq!(kept_of_kale(&kept(&with.facts, everybody)), of_all);
    // A row is judged by the sum that its reader sees.
    assert_eq!(kept(&with.facts, everybody).rows["plenty"].rows.len(), 1);
    assert_eq!(kept(&with.facts, ben).rows["plenty"].rows.len(), 0);
    // The whole answer: rows, sums, groups, counts and reasons.
    assert_eq!(kept(&with.facts, ben), kept(&without.facts, ben));
}

/// Scenario: computed-values: A right is taken away
#[test]
fn a_sum_is_without_a_page_from_the_moment_the_right_is_gone() {
    let world = batches(true);
    let may = std::cell::Cell::new(true);
    let reads = |record: &Record| may.get() || ben(record);
    assert_eq!(kept_of_kale(&kept(&world.facts, reads)).0[0], "420");
    may.set(false);
    assert_eq!(kept_of_kale(&kept(&world.facts, reads)).0[0], "120");
}

/// Scenario: view-reading: As of a day
#[test]
fn a_sum_in_a_past_view_is_that_of_the_day() {
    let world = batches(false);
    world
        .on("03-01")
        .add("batches/three", page("Three", "type: batch\nvariety: \"[[seeds/kale]]\"\nweight: 5"));
    world.on("04-01").set(
        "batches/one",
        1,
        page("One", "type: batch\nvariety: \"[[seeds/kale]]\"\nweight: 1"),
    );
    let sum = |facts: &Facts<Arc<MemoryStore>>| kept_of_kale(&kept(facts, everybody)).0.remove(0);
    assert_eq!(sum(&world.facts), "26");
    assert_eq!(sum(&world.as_of("02-01")), "120");
    assert_eq!(sum(&world.as_of("03-02")), "125");
    // Nobody gave a public date, so the recorded one counts.
    assert_eq!(sum(&world.public_by("03-02")), "125");
}

#[test]
fn a_link_leads_to_one_page_however_it_is_written() {
    let answer = kept(&batches(false).facts, everybody);
    let Ok(ViewGives::Groups { groups, .. }) = &answer.results["by_variety"].gives else {
        panic!("no groups")
    };
    let of: Vec<_> = groups.iter().map(|group| (group.of.clone(), group.added.rows)).collect();
    assert_eq!(of, [(Ok("seeds/kale".to_owned()), 3)]);
    for row in &answer.rows["batches"].rows {
        assert_eq!(row.cells[2].words().unwrap(), ["120"], "{}", row.from);
    }
}

/// Scenario: view-reading: A hidden page changes no number
#[test]
fn a_folder_or_a_kind_that_is_hidden_says_nothing() {
    let made = |has_secrets: bool| {
        let world = hidden_world(true);
        world.add("loose/bean", page("Bean", "stock: 2"));
        if has_secrets {
            // The first one makes the bean a variety. The second is a word of somebody for what comes with Factkeep.
            world.add(
                "loose/collection.views",
                beside(&json!({"format": 2, "gives": {"type": {"key": "types/variety"}}})),
            );
            world.add("types/policy", page("House rule", "about: rules"));
        }
        world
    };
    let sees = |record: &Record| {
        ben(record)
            && record.key != key("loose/collection.views")
            && !record.key.is_within(&key("types/policy"))
    };
    let (with, without) = (made(true), made(false));
    assert_eq!(rows(&with.facts, everybody).len(), 4);
    assert_eq!(rows(&with.facts, sees), rows(&without.facts, sees));
    // Also what is said of a kind that is not there, with the kinds that there are.
    let says = |world: &World| {
        let ground = block_on(world.facts.view_ground(sees, 0)).unwrap();
        ground.view("to-order", &TO_ORDER.replace("\"variety\"", "\"zzz\""), &|_| None).unwrap_err()
    };
    assert_eq!(says(&with), says(&without));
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

const WENT: &str = r#"view = 1
title = "How our stock went"

[read.stock]
kind = "variety"
over = { every = "month", last = 4 }
fields = ["page.day", "title", "Stock"]

[work.all]
of = "stock"
how = "sum"
field = "Stock"
by = "page.day"

[[show]]
look = "line"
rows = "all"

[[show]]
look = "table"
rows = "stock"
"#;

/// Only the titles, which need no property.
const TITLES: &str = r#"view = 1
title = "Which there were"

[read.stock]
kind = "variety"
over = { every = "month", last = 2 }
fields = ["page.day", "title"]

[[show]]
look = "table"
rows = "stock"
"#;

/// Scenario: view-reading: Versions that do not count for the limit
#[test]
fn over_time_no_number_of_hidden_versions_changes_anything() {
    let most =
        factkeep_contract::ViewFile::MOST_PUBLIC_VERSIONS * factkeep_contract::ViewFile::READ_PER_VERSION;
    // A count that Ben may not read, on which a page rests that he may read.
    let source = |versions: usize| {
        let world = hidden_world(false);
        let count = |number: u64| json!({"value": number, "kind": "derived"});
        world.on("01-02").add("secret/count", count(0));
        for version in 1..versions as u64 {
            world.on("01-02").set("secret/count", version, count(version));
        }
        let mut kale = page("Kale", "type: variety\nstock: 90");
        kale["rests_on"] = json!([{"key": "secret/count"}]);
        world.on("02-05").set("seeds/kale", 1, kale);
        world.on("04-10");
        went(&world.public_by("04-01"), ben, &|_, _| true).unwrap()
    };
    assert_eq!(source(1), source(most + 1));
    // What describes the kind, hidden from Ben. Its page is not.
    let kind = |versions: usize| {
        let world = hidden_world(false);
        for version in 1..=versions as u64 {
            // The same words again would be no new version.
            let one =
                json!({"id": "p", "name": format!("Part {version}"), "field": "part", "type": "number"});
            let says = beside(&json!({"format": 3, "properties": [one]}));
            world.on("01-02").set("types/variety/collection.views", version, says);
        }
        world.on("04-10");
        let sees = |one: &Record| ben(one) && one.key != key("types/variety/collection.views");
        went_of(TITLES, &world.public_by("04-01"), sees, &|_, _| true).unwrap()
    };
    assert_eq!(kind(1), kind(most + 1));
}

/// Scenario: view-reading: Versions that do not count for the limit
#[test]
fn over_time_no_number_of_later_versions_changes_a_past_view() {
    let most =
        factkeep_contract::ViewFile::MOST_PUBLIC_VERSIONS * factkeep_contract::ViewFile::READ_PER_VERSION;
    let world = hidden_world(false);
    stock_of(&world, "seeds/kale", "Kale", "03-05", 1, 90);
    world.on("04-02");
    let before = went(&world.public_by("04-01"), ben, &|_, _| true).unwrap();
    // Two reads take from one budget, so a later version must cost the second one nothing either.
    let two = WENT.replace("[work.all]", "[read.again]\nkind = \"variety\"\nover = { every = \"month\", last = 2 }\nfields = [\"page.day\", \"Stock\"]\n\n[work.all]")
        + "\n[[show]]\nlook = \"table\"\nrows = \"again\"\n";
    let both = went_of(&two, &world.public_by("04-01"), ben, &|_, _| true).unwrap();
    for version in 2..=most as u64 + 2 {
        stock_of(&world, "seeds/kale", "Kale", "04-05", version, u32::try_from(version % 90).unwrap());
    }
    world.on("04-10");
    assert_eq!(went(&world.public_by("04-01"), ben, &|_, _| true).unwrap(), before);
    assert_eq!(went_of(&two, &world.public_by("04-01"), ben, &|_, _| true).unwrap(), both);
    // On a day that has them all, they do count.
    assert!(went(&world.public_by("04-06"), ben, &|_, _| true).is_err());
}

/// The answer over time, with what this reader may read and which versions they may open.
fn went(
    facts: &Facts<Arc<MemoryStore>>,
    may_read: impl Fn(&Record) -> bool,
    may_open: &dyn Fn(&Key, &Record) -> bool,
) -> Result<ViewAnswer, Vec<String>> {
    went_of(WENT, facts, may_read, may_open)
}

fn went_of(
    text: &str,
    facts: &Facts<Arc<MemoryStore>>,
    may_read: impl Fn(&Record) -> bool,
    may_open: &dyn Fn(&Key, &Record) -> bool,
) -> Result<ViewAnswer, Vec<String>> {
    let ground = block_on(facts.view_ground(may_read, 0)).unwrap();
    let view = ground.view("went", text, &|_| None).unwrap();
    let opened = ViewOpened { me: None, this: None, set: &BTreeMap::new() };
    let sight = ViewSight { may_open, was_trashed: &|_, _| false };
    block_on(facts.view_answer(&ground, &view, &ViewNames::default(), &opened, &sight)).unwrap()
}

/// The day, the title and the stock of each row.
fn points(answer: &ViewAnswer) -> Vec<String> {
    let word =
        |cell: &ViewCell| cell.words().map_or_else(|lack| format!("{lack:?}"), |words| words.join(", "));
    let row = |row: &factkeep_core::ViewRow| row.cells.iter().map(word).collect::<Vec<_>>().join(" ");
    answer.rows["stock"].rows.iter().map(row).collect()
}

fn stock_of(world: &World, name: &str, title: &str, day: &str, saw: u64, stock: u32) {
    world.on(day).set(name, saw, page(title, &format!("type: variety\nstock: {stock}")));
}

/// Scenario: view-reading: A page that Ben may not read now
#[test]
fn over_time_a_hidden_page_has_no_point_and_changes_no_sum() {
    let (with, without) = (hidden_world(true), hidden_world(false));
    for world in [&with, &without] {
        stock_of(world, "seeds/kale", "Kale", "03-05", 1, 90);
    }
    stock_of(&with, "secret/pea", "Pea", "03-06", 1, 7);
    for world in [&with, &without] {
        world.on("04-10");
    }
    let of_ben = went(&with.facts, ben, &|_, _| true).unwrap();
    assert_eq!(of_ben, went(&without.facts, ben, &|_, _| true).unwrap());
    assert_eq!(
        points(&of_ben),
        [
            "2026-01-31 Kale 40",
            "2026-01-31 Leek 60",
            "2026-02-28 Kale 40",
            "2026-02-28 Leek 60",
            "2026-03-31 Kale 90",
            "2026-03-31 Leek 60",
            "2026-04-10 Kale 90",
            "2026-04-10 Leek 60",
        ]
    );
    // Whoever may read it gets it, right after the other one.
    let of_all = points(&went(&with.facts, everybody, &|_, _| true).unwrap());
    assert!(of_all.contains(&"2026-02-28 Pea 5".into()) && of_all.contains(&"2026-03-31 Pea 7".into()));
}

/// Scenario: view-reading: A version that the history hides
#[test]
fn over_time_a_version_that_the_history_hides_is_a_gap() {
    let world = hidden_world(false);
    stock_of(&world, "seeds/kale", "Kale", "02-05", 1, 777);
    stock_of(&world, "seeds/kale", "Kale", "03-05", 2, 90);
    world.on("04-10");
    let hides = |page: &Key, one: &Record| *page != key("seeds/kale") || one.version.0 != 2;
    let answer = went(&world.facts, ben, &hides).unwrap();
    assert!(points(&answer).contains(&"2026-02-28 Kale OutOfSight".into()), "{answer:?}");
    assert!(!format!("{answer:?}").contains("777"));
}

/// Scenario: view-reading: A past view
#[test]
fn over_time_a_past_view_ends_on_its_day() {
    let world = hidden_world(false);
    world.on("03-02");
    let before = went(&world.as_of("03-01"), ben, &|_, _| true).unwrap();
    let public = went(&world.public_by("03-01"), ben, &|_, _| true).unwrap();
    stock_of(&world, "seeds/kale", "Kale", "03-05", 1, 90);
    world.on("04-10");
    assert_eq!(went(&world.as_of("03-01"), ben, &|_, _| true).unwrap(), before);
    assert_eq!(went(&world.public_by("03-01"), ben, &|_, _| true).unwrap(), public);
    assert_eq!(points(&before).last().unwrap(), "2026-03-01 Leek 60");
    assert_eq!(points(&before), points(&public));
}

#[test]
fn over_time_a_page_that_moved_or_went_to_the_trash_keeps_its_points() {
    let world = hidden_world(false);
    world.on("02-05").go("seeds/kale", "store/kale");
    let trashed = json!({"value": {"_artifact": {"title": "Leek", "trashed": true,
        "body": {"markdown": "---\ntype: variety\nstock: 60\n---\n"}}}, "kind": "derived", "status": "supported"});
    world.on("03-05").set("seeds/leek", 1, trashed);
    world.on("04-10");
    let points = points(&went(&world.facts, ben, &|_, _| true).unwrap());
    assert_eq!(points.iter().filter(|point| point.ends_with("Kale 40")).count(), 4);
    assert_eq!(
        points.iter().filter(|point| point.ends_with("Leek 60")).collect::<Vec<_>>(),
        ["2026-01-31 Leek 60", "2026-02-28 Leek 60"]
    );
}

/// Scenario: view-reading: More than it may read
#[test]
fn over_time_one_version_too_many_gives_a_sentence_and_no_part() {
    let world = hidden_world(false);
    let all = went(&world.facts, ben, &|_, _| true).unwrap();
    assert!(!points(&all).is_empty());
    // Two pages, and the versions that say what a Variety has.
    let facts = [key("seeds/kale"), key("seeds/leek"), key("types/variety/collection.views")];
    let there =
        block_on(factkeep_contract::Store::history(world.store(), &facts, factkeep_contract::At::Latest));
    let there: usize = there.unwrap().iter().map(Vec::len).sum();
    for version in there as u64..factkeep_contract::ViewFile::MOST_VERSIONS as u64 {
        let version = version - there as u64 + 1;
        stock_of(&world, "seeds/kale", "Kale", "02-05", version, u32::try_from(version % 90).unwrap());
    }
    assert!(went(&world.facts, ben, &|_, _| true).is_ok());
    let last = factkeep_contract::ViewFile::MOST_VERSIONS as u64 - there as u64 + 1;
    stock_of(&world, "seeds/kale", "Kale", "02-05", last, 1);
    let says = went(&world.facts, ben, &|_, _| true).unwrap_err();
    assert!(says.len() == 1 && says[0].contains("changed too often"), "{says:?}");
    // One of them is hidden from this reader, so for them there is not one too many, and nothing tells of it.
    let hides = |page: &Key, one: &Record| *page != key("seeds/kale") || one.version.0 != 2;
    assert!(went(&world.facts, ben, &hides).is_ok());
    // More than anybody reads, whatever they may open: the same words.
    assert_eq!(went(&world.public_by("04-01"), ben, &|_, _| false).unwrap_err(), says);
}
