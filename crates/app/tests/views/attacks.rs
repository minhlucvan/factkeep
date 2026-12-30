//! Somebody who may not read a page tries to learn of it through a view.
//!
//! **Two spaces that differ only in what is hidden from the reader give the same answer,** with its errors, its counts, its
//! order and its words. Each test builds both and compares all of it. Whoever wrote these did not write views.

use factkeep_contract::{FactId, ViewFile};

use super::common::noon;
use super::*;

type May<'a> = &'a dyn Fn(&Record) -> bool;
type Opens<'a> = &'a dyn Fn(&Key, &Record) -> bool;

const OPENS_ALL: Opens<'static> = &|_, _| true;
const VIEWS_OF_VARIETY: &str = "types/variety/collection.views";

/// All that a view can do with the rows of the seeds.
const WHOLE: &str = r#"view = 1
title = "All"

[read.all]
kind = "variety"
sort = { property = "Grower.Load", down = true }
fields = ["title", "Stock", "Grower", "Grower.Load", "page", "page.place", "page.state", "page.changed", "page.changed_by"]

[read.of_abe]
kind = "variety"
only = [{ property = "Grower", test = "is", value = "growers/abe" }]
fields = ["title"]

[read.not_of_abe]
kind = "variety"
only = [{ property = "Grower", test = "is_not", value = "growers/abe" }]
fields = ["title"]

[read.of_closed]
kind = "variety"
only = [{ property = "Grower", test = "is", value = "secret/abe" }]
fields = ["title"]

[read.heavy]
read = "all"
only = [{ any = [{ property = "Grower.Load", test = "over", value = 3 }, { property = "Stock", test = "under", value = 10 }] }]
fields = ["title"]

[read.growers]
kind = "grower"
fields = ["title", "Load", "page"]

[work.sum]
of = "all"
how = "sum"
field = "Stock"

[work.largest]
of = "all"
how = "largest"
field = "Grower.Load"

[work.shares]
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

/// The answer to a view that was stored, for one reader who opens it.
fn answer(facts: &Facts<Arc<MemoryStore>>, may: May<'_>, opens: Opens<'_>, text: &str) -> Told {
    answer_on(facts, may, opens, text, &ViewNames::default(), None)
}

type Told = Result<ViewAnswer, Vec<String>>;

fn answer_on(
    facts: &Facts<Arc<MemoryStore>>,
    may: May<'_>,
    opens: Opens<'_>,
    text: &str,
    names: &ViewNames,
    this: Option<&str>,
) -> Told {
    let ground = block_on(facts.view_ground(may, 0)).unwrap();
    let view = factkeep_app::from_toml(text).unwrap();
    let this = this.map(key);
    let opened = ViewOpened { me: Some("people/ben"), this: this.as_ref(), set: &BTreeMap::new() };
    let sight = ViewSight { may_open: opens, was_trashed: &|_, _| false };
    block_on(facts.view_answer(&ground, &view, names, &opened, &sight)).unwrap()
}

/// What is wrong with the file for this reader.
fn faults(world: &World, may: May<'_>, text: &str) -> Vec<String> {
    let ground = block_on(world.facts.view_ground(may, 0)).unwrap();
    ground.view("tried", text, &|_| None).err().unwrap_or_default()
}

fn id_of(world: &World, name: &str) -> FactId {
    world.seen(name).record.id.unwrap()
}

fn grower(world: &World, name: &str, title: &str, load: u32) {
    world.add(name, page(title, &format!("type: grower\nload: {load}")));
}

/// The same page, taken to the trash or only proposed.
fn as_is(title: &str, front: &str, status: &str, trashed: bool) -> Value {
    let text = format!("---\n{front}\n---\n");
    json!({"value": {"_artifact": {"title": title, "trashed": trashed, "body": {"markdown": text}}},
        "kind": "derived", "status": status})
}

/// A new page at an address that another one left.
fn anew(world: &World, name: &str, fields: Value) {
    add_anew(world, &key(name), common::given(fields)).unwrap();
}

fn add_anew(
    world: &World,
    name: &Key,
    set: factkeep_app::Fields,
) -> Result<factkeep_app::Written, factkeep_app::Error> {
    let change = factkeep_app::Change { key: name.clone(), saw: None, anew: true, set, made: None };
    block_on(world.facts.apply(&[change], false))
}

// The limits.

/// So often does something hidden change that no reading gets to its end, even one that goes far beyond its limit.
const FAR_BEYOND: usize = 4;

/// Kale over time, public by 1 March. It rests on a page that Ben may not read, and that one changed so often.
fn resting_on_a_hidden_page(changes: usize) -> Told {
    let world = hidden_world(true);
    let mut kale = page("Kale", "type: variety\nstock: 41");
    kale["rests_on"] = json!([{"key": "secret/pea"}]);
    world.on("02-01").set("seeds/kale", 1, kale);
    for one in 1..=changes {
        stock_of(&world, "secret/pea", "Pea", "02-10", one as u64, u32::try_from(one).unwrap() + 5);
    }
    world.on("04-10");
    let said = answer(&world.public_by("03-01"), &ben, OPENS_ALL, WENT);
    // What it says of this page alone does not depend on the hidden one either.
    assert!(changes > 1 || points(said.as_ref().unwrap()).contains(&"2026-03-01 Kale 41".into()));
    said
}

/// A page that Ben reads rests on one that Ben may not read. How often the hidden one changed is not told.
#[test]
fn a_limit_does_not_count_a_hidden_page_on_which_one_rests() {
    assert_eq!(resting_on_a_hidden_page(ViewFile::MOST_PUBLIC_VERSIONS + 1), resting_on_a_hidden_page(1));
}

#[test]
fn no_reading_stops_for_a_hidden_page_on_which_one_rests() {
    let many = FAR_BEYOND * ViewFile::MOST_PUBLIC_VERSIONS + 1;
    assert_eq!(resting_on_a_hidden_page(many), resting_on_a_hidden_page(1));
}

/// A hidden page stood where Chard stands now, and changed so often.
fn where_a_hidden_page_stood(changes: usize) -> Told {
    let world = hidden_world(false);
    world.on("01-05").add("seeds/chard", page("Hush", "type: variety\nstock: 777"));
    for one in 1..=changes {
        stock_of(&world, "seeds/chard", "Hush", "01-06", one as u64, u32::try_from(one).unwrap() + 1_000);
    }
    world.on("01-07").go("seeds/chard", "secret/hush");
    anew(world.on("02-01"), "seeds/chard", page("Chard", "type: variety\nstock: 3"));
    world.on("04-10");
    let hush = id_of(&world, "secret/hush");
    let hides = |record: &Record| record.id.as_ref() != Some(&hush);
    answer(&world.public_by("03-01"), &hides, OPENS_ALL, WENT)
}

#[test]
fn a_limit_does_not_count_a_hidden_page_that_had_the_address() {
    let few = where_a_hidden_page_stood(1);
    assert!(few.is_ok(), "{few:?}");
    assert_eq!(where_a_hidden_page_stood(ViewFile::MOST_PUBLIC_VERSIONS + 1), few);
}

#[test]
fn no_reading_stops_for_a_hidden_page_that_had_the_address() {
    let many = FAR_BEYOND * ViewFile::MOST_PUBLIC_VERSIONS + 1;
    assert_eq!(where_a_hidden_page_stood(many), where_a_hidden_page_stood(1));
}

/// Past views of 1 March, before and after Kale changed so often.
fn before_and_after(changes: usize) -> [[Told; 2]; 2] {
    let world = hidden_world(false);
    let both = || {
        [world.as_of("03-01"), world.public_by("03-01")].map(|facts| answer(&facts, &ben, OPENS_ALL, WENT))
    };
    world.on("03-02");
    let before = both();
    assert!(before.iter().all(Result::is_ok));
    for one in 1..=changes {
        stock_of(&world, "seeds/kale", "Kale", "03-05", one as u64, u32::try_from(one).unwrap() + 100);
    }
    world.on("04-10");
    [before, both()]
}

/// Scenario: view-reading: A past view
#[test]
fn a_limit_does_not_tell_what_came_after_the_day() {
    let [before, after] = before_and_after(ViewFile::MOST_PUBLIC_VERSIONS);
    assert_eq!(after, before);
}

/// Scenario: view-reading: A past view
#[test]
fn no_reading_stops_for_what_came_after_the_day() {
    let [before, after] = before_and_after(FAR_BEYOND * ViewFile::MOST_PUBLIC_VERSIONS + 1);
    assert_eq!(after, before);
}

/// Only titles over time. Ben may read the kind and not what describes it, and that changed so often.
fn with_a_hidden_description(changes: usize) -> Told {
    let titles =
        WENT.replace(", \"Stock\"]", "]").replace("how = \"sum\"\nfield = \"Stock\"", "how = \"count\"");
    let hides = |record: &Record| ben(record) && record.key != key(VIEWS_OF_VARIETY);
    let opens = |page: &Key, _: &Record| *page != key(VIEWS_OF_VARIETY);
    let world = hidden_world(false);
    for one in 1..=changes {
        world.set(VIEWS_OF_VARIETY, one as u64, described(&["Stock", "Store"][one % 2..][..1], "g"));
    }
    world.on("04-10");
    answer(&world.facts, &hides, &opens, &titles)
}

#[test]
fn a_limit_does_not_count_what_describes_a_kind_and_is_hidden() {
    let few = with_a_hidden_description(1);
    assert!(few.is_ok(), "{few:?}");
    assert_eq!(with_a_hidden_description(ViewFile::MOST_VERSIONS + 1), few);
}

#[test]
fn no_reading_stops_for_what_describes_a_kind_and_is_hidden() {
    let many = FAR_BEYOND * ViewFile::MOST_VERSIONS + 1;
    assert_eq!(with_a_hidden_description(many), with_a_hidden_description(1));
}

/// What describes a variety: a stock with this name and unit, or nothing.
fn described(names: &[&str], unit: &str) -> Value {
    let stock =
        |name: &&str| json!({"id": "s", "name": name, "field": "stock", "type": "number", "unit": unit});
    beside(&json!({"format": 3, "properties": names.iter().map(stock).collect::<Vec<_>>()}))
}

#[test]
fn a_limit_does_not_count_the_versions_that_the_history_hides() {
    let opens = |page: &Key, one: &Record| *page != key("seeds/kale") || one.recorded_at != noon("02-05");
    let says = |hidden: u32| {
        let world = hidden_world(false);
        for one in 1..=hidden {
            stock_of(&world, "seeds/kale", "Kale", "02-05", one.into(), 1_000 + one);
        }
        stock_of(&world, "seeds/kale", "Kale", "03-05", u64::from(hidden) + 1, 90);
        world.on("04-10");
        answer(&world.facts, &ben, &opens, WENT)
    };
    let few = says(2);
    assert!(few.is_ok(), "{few:?}");
    assert_eq!(says(u32::try_from(ViewFile::MOST_VERSIONS).unwrap() + 1), few);
}

// A version that the history hides.

/// Kale over time, where February is a version that Ben cannot open.
fn with_hidden_february(february: Value) -> Told {
    let world = hidden_world(false);
    world.on("02-05").set("seeds/kale", 1, february);
    stock_of(&world, "seeds/kale", "Kale", "03-05", 2, 90);
    world.on("04-10");
    let opens = |page: &Key, one: &Record| *page != key("seeds/kale") || one.version.0 != 2;
    answer(&world.facts, &ben, &opens, WENT)
}

fn hidden_february() -> Told {
    with_hidden_february(page("Kale", "type: variety\nstock: 777"))
}

#[test]
fn a_gap_does_not_tell_what_stood_there() {
    for front in ["type: variety\nstock: 90", "type: variety", "type: grower\nload: 1", "stock: [1, 2]"] {
        assert_eq!(with_hidden_february(page("Cabbage", front)), hidden_february(), "{front}");
    }
}

#[test]
fn a_gap_does_not_tell_that_the_page_was_in_the_trash() {
    let trashed = as_is("Kale", "type: variety\nstock: 40", "supported", true);
    assert_eq!(with_hidden_february(trashed), hidden_february());
}

#[test]
fn a_gap_does_not_tell_that_the_version_was_only_proposed() {
    let proposed = as_is("Kale", "type: variety\nstock: 777", "proposed", false);
    assert_eq!(with_hidden_february(proposed), hidden_february());
}

/// The history of a kind can hide a version too. Ben cannot open the second one here.
fn with_hidden_description(first: Value, hidden: Value) -> Told {
    let world = hidden_world(false);
    world.on("01-02").set(VIEWS_OF_VARIETY, 1, first);
    world.on("02-05").set(VIEWS_OF_VARIETY, 2, described(&["Stock"], "g"));
    world.on("02-20").set(VIEWS_OF_VARIETY, 3, hidden);
    world.on("03-05").set(VIEWS_OF_VARIETY, 4, described(&["Stock"], "g"));
    world.on("04-10");
    let opens = |page: &Key, one: &Record| *page != key(VIEWS_OF_VARIETY) || one.version.0 != 4;
    answer(&world.facts, &ben, &opens, WENT)
}

/// February ends with a hidden description, and it is the same whatever that one says.
#[test]
fn a_gap_does_not_tell_what_a_hidden_description_has() {
    let first = || described(&["In grams"], "g");
    let same_unit = with_hidden_description(first(), described(&["Store"], "g"));
    assert!(points(same_unit.as_ref().unwrap()).contains(&"2026-02-28 Kale OutOfSight".into()));
    assert_eq!(with_hidden_description(first(), described(&["Store"], "kg")), same_unit, "another unit");
    assert_eq!(with_hidden_description(first(), described(&[], "g")), same_unit, "no such property");
}

/// The sentence "before 5 February it was in kg" does not come or go with what a hidden description says.
#[test]
fn the_sentence_of_another_unit_does_not_tell_of_a_hidden_description() {
    let first = || described(&["In kilograms"], "kg");
    let same_unit = with_hidden_description(first(), described(&["Store"], "g"));
    assert_eq!(with_hidden_description(first(), described(&["Store"], "kg")), same_unit);
}

// Kinds and places.

/// A kind that Ben may not read, by what became of it.
fn rare_kind(state: &str) -> World {
    let world = hidden_world(false);
    let of_rare = json!({"id": "r", "name": "Rarity", "field": "rarity", "type": "number"});
    let kind = |title: &str, trashed: bool| {
        json!({"value": {"_artifact": {"title": title, "trashed": trashed, "body": {"markdown": "about: rare\n"}}},
            "kind": "derived", "status": "supported"})
    };
    if state != "never" {
        world.add("types/rare", kind("Rare", false));
        world.add("types/rare/collection.views", beside(&json!({"format": 3, "properties": [of_rare]})));
        world.add("secret/orchid", page("Orchid", "type: rare\nrarity: 3"));
    }
    if state == "in the trash" {
        world.set("types/rare", 1, kind("Rare", true));
    }
    if state == "called Variety" {
        world.set("types/rare", 1, kind("Variety", false));
    }
    if state == "moved" {
        world.go("types/rare", "types/scarce");
    }
    // Ben reads this one, and it names the kind.
    world.add("seeds/odd", page("Odd", "type: rare\nstock: 3\nrarity: 1"));
    world
}

#[test]
fn a_hidden_kind_says_nothing_whatever_became_of_it() {
    let hides = |record: &Record| {
        ben(record)
            && !record.key.is_within(&key("types/rare"))
            && !record.key.is_within(&key("types/scarce"))
    };
    let everything = |world: &World| {
        let of_rare = TO_ORDER.replace("\"variety\"", "\"rare\"");
        let texts = [
            of_rare.clone(),
            of_rare.replace("\"Stock\"", "\"Rarity\""),
            TO_ORDER.replace("\"variety\"", "\"rar\""),
            TO_ORDER.replace("\"variety\"", "\"scarce\""),
            TO_ORDER.replace("\"variety\"", "\"Variety\""),
            TO_ORDER.replace("kind = \"variety\"", "below = \"types\""),
            WENT.replace("\"variety\"", "\"rare\""),
        ];
        let words: Vec<_> = texts.iter().map(|text| faults(world, &hides, text)).collect();
        assert!(words.iter().all(|words| !words.is_empty()), "{words:?}");
        // A view can be older than the wall, so it is opened as well.
        let answers = texts.iter().map(|text| answer(&world.facts, &hides, OPENS_ALL, text));
        let titles = "view = 1\ntitle = \"All\"\n[read.all]\nbelow = \"seeds\"\nfields = [\"title\"]\n[[show]]\nlook = \"list\"\nrows = \"all\"\n";
        let titles = answer(&world.facts, &hides, OPENS_ALL, titles);
        assert_eq!(titles.as_ref().unwrap().rows["all"].rows.len(), 3);
        (words, answers.collect::<Vec<_>>(), titles, answer(&world.facts, &hides, OPENS_ALL, TO_ORDER))
    };
    let never = everything(&rare_kind("never"));
    for state in ["there", "in the trash", "called Variety", "moved"] {
        assert_eq!(everything(&rare_kind(state)), never, "{state}");
    }
}

/// Ben reads the pages. What describes them is hidden, and it is the same as if nobody had described anything.
#[test]
fn a_hidden_description_says_nothing_of_a_new_name_or_of_what_was_removed() {
    let stock = |name: &str, removed: bool| json!({"id": "s", "name": name, "field": "stock", "type": "number", "unit": "g", "removed": removed});
    let states = [
        None,
        Some(json!([stock("Stock", false)])),
        Some(json!([stock("In the store", false)])),
        Some(json!([stock("Stock", true)])),
    ];
    let of_kind = TO_ORDER.replace(", \"Grower.Load\"", "");
    let of_place = of_kind.replace("kind = \"variety\"", "below = \"loose\"");
    let named = json!({"Stock": {"id": "s"}});
    let names: ViewNames =
        serde_json::from_value(json!({"kinds": {"variety": named}, "places": {"loose": named}})).unwrap();
    let hides = |record: &Record| !record.key.as_str().ends_with("collection.views");
    let everything = |state: &Option<Value>, may: May<'_>| {
        let world = World::new();
        world.add("types/variety", page("Variety", "about: seeds"));
        for place in [VIEWS_OF_VARIETY, "loose/collection.views"] {
            if let Some(properties) = state {
                world.add(place, beside(&json!({"format": 3, "properties": properties})));
            }
        }
        world.add("loose/bean", page("Bean", "type: variety\nstock: 2"));
        [&of_kind, &of_place].map(|text| {
            (
                faults(&world, may, text),
                answer_on(&world.facts, may, OPENS_ALL, text, &names, None),
                answer(&world.facts, may, OPENS_ALL, text),
            )
        })
    };
    let never = everything(&states[0], &hides);
    for state in &states[1..] {
        assert_eq!(everything(state, &hides), never, "{state:?}");
        assert_ne!(everything(state, &everybody), never, "whoever may read it sees a difference");
    }
}

/// A view that stands on a page asks that page. If Ben may not read it, it is a page that never was.
#[test]
fn a_view_on_a_hidden_page_is_one_on_no_page() {
    let text = "view = 1\ntitle = \"Of this one\"\non = \"grower\"\n[read.all]\nkind = \"variety\"\n\
                only = [{ property = \"Grower\", test = \"is\", value = \"{this}\" }]\nfields = [\"title\"]\n[[show]]\nlook = \"list\"\nrows = \"all\"\n";
    let of_load = text.replace(
        "property = \"Grower\", test = \"is\", value = \"{this}\"",
        "property = \"Stock\", test = \"over\", value = \"{this.Load}\"",
    );
    let (with, without) = (hidden_world(true), hidden_world(false));
    for text in [text, &of_load] {
        let says = |world: &World| {
            answer_on(&world.facts, &ben, OPENS_ALL, text, &ViewNames::default(), Some("secret/abe"))
        };
        assert_eq!(says(&with), says(&without));
        assert!(says(&with).is_err());
        let of_ana =
            answer_on(&with.facts, &everybody, OPENS_ALL, text, &ViewNames::default(), Some("secret/abe"));
        assert!(of_ana.is_ok(), "{of_ana:?}");
    }
}

// Links and addresses.

/// Leek names its grower with these words. The hidden grower Abe never was, always stood below `secret`, or came from
/// `growers/abe`. There can be another Abe whom Ben may read.
fn growers(link: &str, hidden: &str, has_other_abe: bool) -> World {
    let world = hidden_world(false);
    match hidden {
        "always" => grower(&world, "secret/abe", "Abe", 9),
        "came" => {
            grower(&world, "growers/abe", "Abe", 9);
            world.go("growers/abe", "secret/abe");
        }
        _ => {}
    }
    if has_other_abe {
        grower(&world, "growers/other", "Abe", 4);
    }
    world.set("seeds/leek", 1, page("Leek", &format!("type: variety\nstock: 60\ngrower: \"{link}\"")));
    world
}

#[test]
fn a_link_to_a_hidden_page_is_one_that_leads_nowhere() {
    let links = ["[[Abe]]", "[[abe]]", "[[secret/abe]]", "[[growers/abe]]"];
    for link in links {
        for has_other_abe in [false, true] {
            let says = |hidden: &str| {
                answer(&growers(link, hidden, has_other_abe).facts, &ben, OPENS_ALL, WHOLE).unwrap()
            };
            let never = says("never");
            assert_eq!(says("always"), never, "{link}, always hidden, another Abe: {has_other_abe}");
            assert_eq!(says("came"), never, "{link}, left its address, another Abe: {has_other_abe}");
        }
    }
    // It is no empty test: Ben finds the other Abe by the title, and Ana does not know which one is meant.
    let world = growers("[[Abe]]", "always", true);
    let leek = |may: May<'_>| {
        let answer = answer(&world.facts, may, OPENS_ALL, WHOLE).unwrap();
        let rows = &answer.rows["all"].rows;
        rows.iter().find(|row| row.from == key("seeds/leek")).unwrap().cells[3].words()
    };
    assert_eq!(leek(&ben), Ok(vec!["4".into()]));
    assert_ne!(leek(&everybody), leek(&ben));
}

/// Two pages had one address, one after the other, and Ben may read only one of them.
#[test]
fn an_address_that_two_pages_had_tells_only_of_the_one_in_sight() {
    let world = |has_hidden: bool, is_first: bool| {
        let world = hidden_world(false);
        let hidden = |from: &str| {
            if has_hidden {
                world.add(from, page("Hush", "type: variety\nstock: 777\ngrower: \"[[growers/ito]]\""));
            }
        };
        if is_first {
            // The hidden one left the address, and the other one took it.
            hidden("seeds/chard");
            if has_hidden {
                world.on("02-05").go("seeds/chard", "secret/hush");
            }
            anew(world.on("02-10"), "seeds/chard", page("Chard", "type: variety\nstock: 3"));
        } else {
            // The other way round: links to the old address still lead to the one that left.
            grower(&world, "growers/zed", "Zed", 5);
            world.on("02-05").go("growers/zed", "growers/zoe");
            if has_hidden {
                anew(world.on("02-06"), "growers/zed", page("Hush", "type: grower\nload: 777"));
            }
            world
                .on("02-10")
                .add("seeds/chard", page("Chard", "type: variety\nstock: 3\ngrower: \"[[growers/zed]]\""));
        }
        world.on("04-10");
        world
    };
    for is_first in [true, false] {
        let (with, without) = (world(true, is_first), world(false, is_first));
        let hush = id_of(&with, if is_first { "secret/hush" } else { "growers/zed" });
        let hides = |record: &Record| record.id.as_ref() != Some(&hush);
        for text in [WHOLE, WENT] {
            for (one, other) in [
                (&with.facts, &without.facts),
                (&with.as_of("02-20"), &without.as_of("02-20")),
                (&with.public_by("02-20"), &without.public_by("02-20")),
            ] {
                let said = answer(one, &hides, OPENS_ALL, text);
                assert!(said.is_ok() && !format!("{said:?}").contains("777"), "{said:?}");
                assert_eq!(said, answer(other, &everybody, OPENS_ALL, text), "first: {is_first}");
            }
        }
    }
}

/// A report was public before it was recorded. A page that Ben may not read stood at its address on that day.
#[test]
fn a_hidden_page_does_not_push_one_out_of_a_view_of_what_was_public() {
    let made = |has_hidden: bool| {
        let world = hidden_world(false);
        if has_hidden {
            world.on("01-05").add("seeds/chard", page("Hush", "type: variety\nstock: 777"));
            world.on("03-15").go("seeds/chard", "secret/hush");
        }
        let mut chard = page("Chard", "type: variety\nstock: 3");
        (chard["kind"], chard["public_at"]) = (json!("extracted"), json!(noon("02-01")));
        anew(world.on("04-01"), "seeds/chard", chard);
        world.on("04-10");
        world
    };
    let (with, without) = (made(true), made(false));
    let hush = id_of(&with, "secret/hush");
    let hides = |record: &Record| record.id.as_ref() != Some(&hush);
    for text in [WHOLE, WENT] {
        let never = answer(&without.public_by("03-01"), &everybody, OPENS_ALL, text);
        assert!(format!("{never:?}").contains("Chard"), "{never:?}");
        assert_eq!(answer(&with.public_by("03-01"), &hides, OPENS_ALL, text), never);
    }
}

// Past views.

/// Scenario: view-reading: As of a day
/// Scenario: view-reading: Public by a day
#[test]
fn a_past_view_is_the_same_whatever_came_after_its_day() {
    let world = hidden_world(true);
    world.on("02-01").add("seeds/beet", page("Beet", "type: variety\nstock: 8\ngrower: \"[[Zoe]]\""));
    world.on("03-02");
    let everything = || {
        let mut all = Vec::new();
        for facts in [world.as_of("03-01"), world.public_by("03-01")] {
            for may in [&ben as May<'_>, &everybody] {
                all.extend([WHOLE, WENT, TO_ORDER].map(|text| answer(&facts, may, OPENS_ALL, text)));
            }
        }
        all
    };
    let before = everything();
    assert!(before.iter().all(Result::is_ok), "{before:?}");
    world.on("03-05");
    // A value, a title, a kind, an address, a page for a link that led nowhere, and words of a person.
    world.set("seeds/kale", 1, page("Curly", "type: grower\nload: 1"));
    world.go("seeds/leek", "store/leek");
    anew(&world, "seeds/leek", page("Another", "type: variety\nstock: 1"));
    grower(&world, "growers/zoe", "Zoe", 5);
    world.go("growers/ito", "growers/ito-san");
    world.go("types/grower", "types/farmer");
    world.set("types/variety", 1, as_is("Sort", "about: seeds", "supported", true));
    world.set(VIEWS_OF_VARIETY, 1, described(&["In kilograms"], "kg"));
    let mut late = page("Late", "type: variety\nstock: 2");
    (late["kind"], late["public_at"]) = (json!("extracted"), json!(noon("03-04")));
    world.add("seeds/late", late);
    world.add("seeds/undated", page("Undated", "type: variety\nstock: 2"));
    world.on("04-10");
    assert_eq!(everything(), before);
}

/// Now the page is closed for Ben. The day of the view is before that, and the page stood elsewhere then.
#[test]
fn a_past_view_goes_by_the_rights_of_now() {
    let world = hidden_world(false);
    world.on("02-01").add("seeds/hush", page("Hush", "type: variety\nstock: 777"));
    world.on("03-15").go("seeds/hush", "secret/hush");
    world.on("04-10");
    // In a past view a record has the address of that day, so whoever asks for rights has to go by the page and not by it.
    let hush = id_of(&world, "secret/hush");
    let hides = |record: &Record| record.id.as_ref() != Some(&hush);
    for facts in [world.as_of("03-01"), world.public_by("03-01")] {
        for text in [WHOLE, WENT] {
            let (of_ben, of_all) =
                (answer(&facts, &hides, OPENS_ALL, text), answer(&facts, &everybody, OPENS_ALL, text));
            assert!(!format!("{of_ben:?}").to_lowercase().contains("hush"), "{of_ben:?}");
            assert!(format!("{of_all:?}").contains("Hush"));
        }
    }
}

// Another account.

/// Scenario: view-reading: Another account
#[test]
fn another_account_with_the_same_names_says_nothing() {
    let (mine, theirs) = (rare_kind("never"), rare_kind("there"));
    grower(&theirs, "growers/abe", "Abe", 9);
    let of_rare = TO_ORDER.replace("\"variety\"", "\"rare\"");
    let before = (faults(&mine, &everybody, &of_rare), answer(&mine.facts, &everybody, OPENS_ALL, WHOLE));
    // They look first, so nothing of theirs can be left.
    let of_theirs = answer(&theirs.facts, &everybody, OPENS_ALL, WHOLE);
    assert_ne!(of_theirs, before.1);
    let after = (faults(&mine, &everybody, &of_rare), answer(&mine.facts, &everybody, OPENS_ALL, WHOLE));
    assert_eq!(after, before);
    let never = faults(&mine, &everybody, &of_rare.replace("\"rare\"", "\"zzzz\"")).join("\n");
    assert_eq!(before.0.join("\n").replace("`rare`", "it"), never.replace("`zzzz`", "it"));
}

// A right that goes while the answer is made.

/// The answer to WENT from a ground of everybody, after something happened.
fn went_after(world: &World, opens: Opens<'_>, happens: impl FnOnce()) -> Told {
    let ground = block_on(world.facts.view_ground(everybody, 0)).unwrap();
    happens();
    let view = factkeep_app::from_toml(WENT).unwrap();
    let opened = ViewOpened { me: None, this: None, set: &BTreeMap::new() };
    let sight = ViewSight { may_open: opens, was_trashed: &|_, _| false };
    block_on(world.facts.view_answer(&ground, &view, &ViewNames::default(), &opened, &sight)).unwrap()
}

/// Scenario: view-reading: A right is taken away
#[test]
fn a_right_that_goes_between_the_ground_and_the_answer_leaves_no_value() {
    let world = hidden_world(true);
    stock_of(&world, "secret/pea", "Pea", "02-05", 1, 777);
    world.on("04-10");
    let opens = |page: &Key, _: &Record| !page.is_within(&key("secret"));
    let said = went_after(&world, &opens, || {});
    assert!(!format!("{said:?}").contains("777"), "{said:?}");
}

/// Scenario: view-reading: A right is taken away
/// Scenario: view-reading: A page that Ben may not read now
#[test]
fn a_page_of_which_no_version_can_be_opened_any_more_leaves_no_trace() {
    let world = hidden_world(true);
    world.on("04-10");
    let opens = |page: &Key, _: &Record| !page.is_within(&key("secret"));
    let said = went_after(&world, &opens, || {});
    assert!(!format!("{said:?}").contains("Pea"), "{said:?}");
}

#[test]
fn a_hidden_page_that_takes_an_address_before_the_answer_is_not_read_in_its_place() {
    let world = hidden_world(false);
    world.on("04-10");
    let opens = |_: &Key, one: &Record| one.fact.value["_artifact"]["title"] != "Hush";
    let said = went_after(&world, &opens, || {
        world.go("seeds/kale", "store/kale");
        anew(&world, "seeds/kale", page("Hush", "type: variety\nstock: 777"));
    });
    let of_kale = format!("{said:?}");
    assert!(!of_kale.contains("777"), "{of_kale}");
}

// Many spaces that nobody thought of.

/// One thing that somebody does in an invented space.
#[derive(Clone, Debug)]
enum Does {
    Writes { page: usize, at: String, title: &'static str, front: String, trashed: bool },
    Goes { page: usize, to: String },
}

impl Does {
    fn page(&self) -> usize {
        match self {
            Self::Writes { page, .. } | Self::Goes { page, .. } => *page,
        }
    }
}

const PAGES: usize = 12;

/// Every third page is hidden from Ben, wherever it stands.
fn is_hidden(page: usize) -> bool {
    page.is_multiple_of(3)
}

struct Dice(u64);

impl Dice {
    fn below(&mut self, below: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap() % below
    }

    fn one<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())]
    }
}

/// Few titles and few addresses, so that hidden pages and others meet at both.
fn story(seed: u64) -> Vec<Does> {
    const TITLES: [&str; 4] = ["Kale", "Leek", "Abe", "Ito"];
    const PLACES: [&str; 7] =
        ["seeds/a", "seeds/b", "seeds/c", "store/a", "growers/abe", "growers/b", "secret/abe"];
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let place = |dice: &mut Dice| dice.one(&PLACES).to_owned();
    (0..45)
        .map(|_| {
            let page = dice.below(PAGES);
            if dice.below(4) == 0 {
                return Does::Goes { page, to: place(&mut dice) };
            }
            let link = match dice.below(3) {
                0 => dice.one(&TITLES).to_owned(),
                1 => dice.one(&TITLES).to_lowercase(),
                _ => place(&mut dice),
            };
            let number = dice.below(12);
            // A page has one kind most of the time.
            let front = match (page + usize::from(dice.below(8) == 0)) % 4 {
                0 | 1 => format!("type: variety\nstock: {number}\ngrower: \"[[{link}]]\""),
                2 => format!("type: grower\nload: {number}"),
                _ => format!("type: batch\nvariety: \"[[{link}]]\"\nweight: {number}"),
            };
            let trashed = dice.below(9) == 0;
            Does::Writes { page, at: place(&mut dice), title: dice.one(&TITLES), front, trashed }
        })
        .collect()
}

/// A space in which a story happened, and what was asked on the way.
struct Played {
    world: World,
    hidden: Vec<FactId>,
    /// Which steps could be done. One is refused where another page stands.
    done: Vec<bool>,
    /// What past views said soon after their day.
    past: Vec<Told>,
}

const DAYS: [(&str, &str); 3] = [("01-25", "01-26"), ("02-25", "02-26"), ("03-25", "03-26")];

/// Plays the story, or only what `done` says and what is not hidden.
fn play(story: &[Does], only: Option<&[bool]>) -> Played {
    let world = World::new();
    for (name, title) in [("variety", "Variety"), ("grower", "Grower"), ("batch", "Batch")] {
        world.add(&format!("types/{name}"), page(title, "about: all"));
    }
    let to = |id: &str, name: &str, field: &str, kind: &str| json!({"id": id, "name": name, "field": field, "type": "page", "to": {"key": kind}});
    let kept = json!({"id": "k", "name": "Kept", "field": "kept", "type": "number", "unit": "g", "from":
        {"kind": {"key": "types/batch"}, "through": "v", "how": "sum", "field": "w"}});
    let twice = json!({"id": "d", "name": "Twice", "field": "twice", "type": "number", "unit": "g", "formula": "{k} * 2"});
    let number = |id: &str, name: &str, field: &str, unit: Option<&str>| {
        let mut one = json!({"id": id, "name": name, "field": field, "type": "number"});
        if let Some(unit) = unit {
            one["unit"] = json!(unit);
        }
        one
    };
    let of_kind = |kind: &str, properties: Value| {
        world.add(
            &format!("types/{kind}/collection.views"),
            beside(&json!({"format": 4, "properties": properties})),
        );
    };
    of_kind(
        "batch",
        json!([to("v", "Variety", "variety", "types/variety"), number("w", "Weight", "weight", Some("g"))]),
    );
    of_kind(
        "variety",
        json!([
            number("s", "Stock", "stock", Some("g")),
            to("g", "Grower", "grower", "types/grower"),
            kept,
            twice
        ]),
    );
    of_kind("grower", json!([number("l", "Load", "load", None)]));
    let mut stands: BTreeMap<usize, (Key, factkeep_contract::Version)> = BTreeMap::new();
    let mut played = Played { world, hidden: Vec::new(), done: Vec::new(), past: Vec::new() };
    let a_month = story.len() / DAYS.len();
    for (number, does) in story.iter().enumerate() {
        let (month, day) = (number / a_month + 1, number % a_month + 2);
        played.world.on(&format!("{month:02}-{day:02}"));
        let is_out = only.is_some_and(|done| is_hidden(does.page()) || !done[number]);
        played.done.push(!is_out && step(&played.world, does, &mut stands));
        if (number + 1).is_multiple_of(a_month) {
            let (asked, now) = DAYS[number / a_month];
            played.world.on(now);
            played.hidden = hidden_ids(&played.world, &stands);
            let hidden = played.hidden.clone();
            let past = everything_on(&played.world, asked, &hidden);
            played.past.extend(past);
        }
    }
    played
}

fn hidden_ids(world: &World, stands: &BTreeMap<usize, (Key, factkeep_contract::Version)>) -> Vec<FactId> {
    let hidden = stands.iter().filter(|(page, _)| is_hidden(**page));
    hidden.map(|(_, (key, _))| id_of(world, key.as_str())).collect()
}

fn step(world: &World, does: &Does, stands: &mut BTreeMap<usize, (Key, factkeep_contract::Version)>) -> bool {
    match does {
        Does::Goes { page, to } => {
            let Some((from, version)) = stands.get(page).cloned() else { return false };
            let to = key(to);
            if from == to || block_on(world.facts.rename(&from, &to, false, false)).is_err() {
                return false;
            }
            stands.insert(*page, (to, version));
            true
        }
        Does::Writes { page, at, title, front, trashed } => {
            let fields = common::given(as_is(title, front, "supported", *trashed));
            let (at, written) = match stands.get(page) {
                Some((at, saw)) => (at.clone(), block_on(world.facts.set(at.clone(), *saw, fields, false))),
                None => {
                    // Where another page stood, it takes a word more. Whoever reads never hears of it.
                    let plain = block_on(world.facts.add(key(at), fields.clone(), false));
                    (key(at), plain.or_else(|_| add_anew(world, &key(at), fields)))
                }
            };
            let Ok(written) = written else { return false };
            let version = written.facts.iter().find(|one| one.key == at).unwrap().version;
            stands.insert(*page, (at, version));
            true
        }
    }
}

/// The story with its hidden pages and without them. All else happens in both: a step that is refused in one of them, such as
/// a link that would lead a page to itself, is taken out of both.
fn both(mut story: Vec<Does>) -> (Vec<Does>, Played, Played) {
    loop {
        let with = play(&story, None);
        let without = play(&story, Some(&with.done));
        let differs = |at: &usize| !is_hidden(story[*at].page()) && with.done[*at] != without.done[*at];
        let Some(at) = (0..story.len()).find(differs) else { return (story, with, without) };
        // Nobody has this page, so nothing happens.
        story[at] = Does::Goes { page: PAGES + 1, to: "seeds/a".into() };
    }
}

/// Everything that whoever may not read these pages can ask.
fn everything(facts: &Facts<Arc<MemoryStore>>, hidden: &[FactId]) -> Vec<Told> {
    let sees = |record: &Record| !record.id.as_ref().is_some_and(|id| hidden.contains(id));
    let opens = |_: &Key, record: &Record| sees(record);
    [WHOLE, KEPT, WENT].map(|text| answer(facts, &sees, &opens, text)).into()
}

fn everything_on(world: &World, day: &str, hidden: &[FactId]) -> Vec<Told> {
    let mut all = everything(&world.as_of(day), hidden);
    all.extend(everything(&world.public_by(day), hidden));
    all
}

/// Scenario: view-reading: A hidden page changes no number
#[test]
fn no_space_tells_of_its_hidden_pages() {
    let (mut stories, mut told_ana, mut had_answers) = (0, 0, 0);
    for seed in 0..120 {
        let (story, with, without) = both(story(seed));
        assert!(without.hidden.is_empty(), "story {seed}");
        // In a few of them no address was free for a hidden page.
        if with.hidden.is_empty() {
            continue;
        }
        stories += 1;
        assert_eq!(with.past, without.past, "story {seed}, on the way: {story:#?}");
        for world in [&with.world, &without.world] {
            world.on("04-10");
        }
        let of_ben = everything(&with.world.facts, &with.hidden);
        assert_eq!(of_ben, everything(&without.world.facts, &[]), "story {seed}: {story:#?}");
        had_answers += of_ben.iter().filter(|one| one.is_ok()).count();
        told_ana += usize::from(of_ben != everything(&with.world.facts, &[]));
        // The rights are those of now, and all else is of the day.
        let asked_later: Vec<Told> =
            DAYS.iter().flat_map(|(day, _)| everything_on(&with.world, day, &with.hidden)).collect();
        let never: Vec<Told> =
            DAYS.iter().flat_map(|(day, _)| everything_on(&without.world, day, &[])).collect();
        assert_eq!(asked_later, never, "story {seed}, past views: {story:#?}");
        assert_eq!(never, without.past, "story {seed}, what came later: {story:#?}");
    }
    assert!(stories > 100, "{stories} stories are too few");
    assert!(had_answers == stories * 3, "each view has an answer in each story, and not only {had_answers}");
    assert!(told_ana > 100, "the hidden pages matter in most stories, and not only in {told_ana}");
}
