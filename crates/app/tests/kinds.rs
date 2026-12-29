//! Which values a page of a kind takes, on every way that writes to a store.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, block_on, get, given, key};
use factkeep_app::{Change, Error, Written};
use factkeep_contract::{
    Author, Expected, Fact, Kind, Mark, Marks, RuleYes, Status, Store as _, Version, Write,
};
use serde_json::{Value, json};

fn page(text: &str) -> Value {
    json!({"value": {"_artifact": {"title": "A page", "body": {"markdown": text}}}, "kind": "derived"})
}

fn beside(collection: &Value) -> Value {
    let body = json!({"json": collection});
    json!({"value": {"_artifact": {"title": "Views", "body": body}}, "kind": "derived"})
}

/// Seeds with a germination from 0 to 100, growers, and folders that give both.
fn world() -> World {
    let world = World::new();
    world.add("types/seed", page("A seed.\n"));
    let mut grower = page("Who grows it.\n");
    grower["value"]["_artifact"]["title"] = json!("Grower");
    world.add("types/grower", grower);
    let properties = json!([
        {"id": "g", "name": "Germination", "field": "germination", "type": "number", "min": 0, "max": 100},
        {"id": "s", "name": "State", "field": "state", "type": "status", "needed": true,
         "choices": [{"id": "a", "word": "Ready", "was": ["Done"]}, {"id": "b", "word": "Growing"}]},
        {"id": "b", "name": "Grower", "field": "grower", "type": "page", "to": {"key": "types/grower"}},
    ]);
    world.add("types/seed/collection.views", beside(&json!({"format": 3, "properties": properties})));
    let gives = |kind: &str| beside(&json!({"format": 2, "gives": {"type": {"key": kind}}}));
    world.add("seeds/collection.views", gives("types/seed"));
    world.add("farms/collection.views", gives("types/grower"));
    world.add("farms/ito", page("---\nname: Ito\n---\n"));
    world
}

fn add(world: &World, name: &str, text: &str) -> Result<Written, Error> {
    block_on(world.facts.add(key(name), given(page(text)), false))
}

fn set(world: &World, name: &str, saw: u64, text: &str) -> Result<Written, Error> {
    block_on(world.facts.set(key(name), Version(saw), given(page(text)), false))
}

/// What the refusal says of each value.
fn refused(done: Result<Written, Error>) -> Vec<String> {
    let report = done.unwrap_err().report();
    assert_eq!(report.code, "does_not_fit", "{}", report.message);
    assert!(report.message.contains("Nothing was written"), "{}", report.message);
    report.values.into_iter().map(|one| format!("{}: {}", one.name, one.fits)).collect()
}

/// Scenario: kind-values: A number that is too large
#[test]
fn a_value_that_does_not_fit_is_not_taken() {
    let world = world();
    let says = "germination: Germination goes from 0 to 100";
    assert_eq!(refused(add(&world, "seeds/krim", "---\ngermination: 120\n---\n")), [says]);
    assert!(get(&world.facts, "seeds/krim").is_none());
    add(&world, "seeds/krim", "---\ngermination: 90\nstate: Done\n---\n").unwrap();
    let both = "---\ngermination: 120\n---\n";
    assert_eq!(refused(set(&world, "seeds/krim", 1, both)), [says, "state: State is needed"]);
    assert_eq!(world.seen("seeds/krim").record.version, Version(1));
    // The word of the page itself, and a dry run.
    let own = "---\ntype: seed\ngermination: 120\n---\n";
    assert_eq!(refused(add(&world, "notes/one", own)), [says]);
    let dry = block_on(world.facts.add(key("notes/one"), given(page(own)), true));
    assert_eq!(refused(dry), [says]);
    // Nobody says that these are seeds.
    add(&world, "notes/two", "---\ngermination: 120\n---\n").unwrap();
    add(&world, "seeds/three", "---\ntype:\ngermination: 120\n---\n").unwrap();
}

/// Scenario: kind-values: Each kind of value
#[test]
fn a_link_leads_to_a_page_of_its_kind() {
    let world = world();
    add(&world, "seeds/krim", "---\ngrower: \"[[farms/ito]]\"\n---\n").unwrap();
    add(&world, "seeds/two", "---\ngrower: \"[[farms/nobody-knows]]\"\n---\n").unwrap();
    let wrong = add(&world, "seeds/three", "---\ngrower: \"[[seeds/krim]]\"\n---\n");
    assert_eq!(refused(wrong), ["grower: Grower leads only to pages of the kind Grower"]);
}

/// Scenario: kind-values: A rule comes later
#[test]
fn what_stood_there_before_the_rule_stays() {
    let world = World::new();
    add(&world, "seeds/krim", "---\ntype: seed\ngermination: 120\n---\nOne\n").unwrap();
    world.add("types/seed", page("A seed.\n"));
    let properties = json!([{"id": "g", "name": "Germination", "field": "germination", "type": "number", "max": 100},
                            {"id": "l", "field": "left", "type": "number"}]);
    world.add("types/seed/collection.views", beside(&json!({"format": 2, "properties": properties})));
    set(&world, "seeds/krim", 1, "---\ntype: seed\ngermination: 120\nleft: 3\n---\nTwo\n").unwrap();
    let worse = set(&world, "seeds/krim", 2, "---\ntype: seed\ngermination: 130\n---\n");
    assert_eq!(refused(worse), ["germination: Germination is at most 100"]);
}

/// Scenario: page-kinds: Two places with one kind
/// Scenario: page-kinds: A kind goes to the trash
#[test]
fn a_kind_counts_wherever_it_stands_and_not_in_the_trash() {
    let world = world();
    world.go("types/seed", "types/variety");
    let old = add(&world, "seeds/krim", "---\ntype: seed\ngermination: 120\n---\n");
    assert_eq!(refused(old).len(), 1);
    assert_eq!(refused(add(&world, "seeds/krim", "---\ngermination: 120\n---\n")).len(), 1);
    let mut trashed = page("A seed.\n");
    trashed["value"]["_artifact"]["trashed"] = json!(true);
    let version = world.seen("types/variety").record.version;
    block_on(world.facts.set(key("types/variety"), version, given(trashed), false)).unwrap();
    add(&world, "seeds/krim", "---\ngermination: 120\n---\n").unwrap();
}

/// Scenario: page-kinds: The kinds with Factkeep
#[test]
fn the_kinds_with_factkeep_count_without_a_page() {
    let world = World::new();
    let task = "---\ntype: task\ntask_state: Somewhere\n---\n";
    let says = "task_state: State is one of these: To do, In work, Waits for a yes, Done";
    assert_eq!(refused(add(&world, "notes/call", task)), [says]);
    add(&world, "notes/old", "---\ntype: decision\nabout: tea\nstatus: open\n---\n").unwrap();
}

#[test]
fn a_kind_and_its_pages_can_come_together() {
    let world = World::new();
    let properties =
        json!([{"id": "g", "name": "Germination", "field": "germination", "type": "number", "max": 100}]);
    let batch = json!([
        {"key": "types/seed", "set": page("A seed.\n")},
        {"key": "types/seed/collection.views",
         "set": beside(&json!({"format": 2, "properties": properties}))},
        {"key": "notes/krim", "set": page("---\ntype: seed\ngermination: 120\n---\n")},
    ]);
    let done = block_on(world.facts.apply(&Change::batch(&batch.to_string(), 0).unwrap(), false));
    assert_eq!(refused(done), ["germination: Germination is at most 100"]);
}

/// A damaged file somewhere else must not keep people from writing.
#[test]
fn a_kind_that_nobody_can_read_refuses_nothing() {
    let world = world();
    let broken = beside(&json!({"format": 99}));
    let version = world.seen("types/seed/collection.views").record.version;
    let set = given(broken);
    block_on(world.facts.set(key("types/seed/collection.views"), version, set, false)).unwrap();
    add(&world, "seeds/krim", "---\ngermination: 120\n---\n").unwrap();
}

/// Visits with a length that is worked out, and a check.
fn visits(format: u64) -> Value {
    json!({
        "format": format,
        "properties": [
            {"id": "f", "name": "Begins", "field": "begins", "type": "date_time"},
            {"id": "t", "name": "Ends", "field": "ends", "type": "date_time"},
            {"id": "l", "name": "Length", "field": "length", "type": "number", "unit": "min",
             "formula": "minutes({t} - {f})"},
        ],
        "kind": {"checks": [{"id": "c", "words": "A visit ends after it begins.", "holds": "{t} > {f}"}]},
    })
}

fn with_visits() -> World {
    let world = World::new();
    world.add("types/visit", page("A visit.\n"));
    world.add("types/visit/collection.views", beside(&visits(4)));
    world
}

/// Says yes to the check, as the team does.
fn approve_the_check(world: &World, version: u64) {
    let yes = RuleYes { by: key("people/ana"), at: common::noon("01-01") };
    let mark = Mark {
        upto: factkeep_contract::CommitId(0),
        time: None,
        day: "2026-01-01".into(),
        asked: 0,
        approval: Version(version),
        last: Vec::new(),
        yes: Some(yes),
    };
    let marks = Marks([(Mark::of_check("c"), mark)].into());
    world.put(Marks::key(&key("types/visit")).as_str(), marks.fact());
}

/// Scenario: computed-values: Written by hand
#[test]
fn nobody_writes_a_worked_out_value() {
    let world = with_visits();
    let done = add(&world, "notes/one", "---\ntype: visit\nlength: 45\n---\n");
    assert_eq!(refused(done), ["length: Length is worked out, so nobody writes it: minutes(Ends - Begins)"]);
}

/// Scenario: computed-values: The end before the beginning
/// Scenario: computed-values: Pages from before a check
/// Scenario: computed-values: A check that nobody approved
#[test]
fn a_check_counts_after_a_yes_and_for_what_is_new() {
    let world = with_visits();
    let text = |ends: &str, words: &str| {
        format!("---\ntype: visit\nbegins: 2026-02-06 09:00\nends: 2026-02-06 {ends}\n---\n{words}\n")
    };
    add(&world, "notes/old", &text("08:00", "One")).unwrap();
    approve_the_check(&world, 1);
    let says = |name: &str| format!("{name}: A visit ends after it begins.");
    assert_eq!(refused(add(&world, "notes/new", &text("08:00", "One"))), [says("begins"), says("ends")]);
    add(&world, "notes/new", &text("09:30", "One")).unwrap();
    set(&world, "notes/old", 1, &text("08:00", "Two")).unwrap();
    assert_eq!(refused(set(&world, "notes/old", 2, &text("08:30", "Two"))), [says("ends")]);

    // The words of the check change, so they wait for another yes, and the approved ones go on.
    let mut other = visits(4);
    other["kind"]["checks"][0]["words"] = json!("It ends later.");
    world.set("types/visit/collection.views", 1, beside(&other));
    assert_eq!(refused(add(&world, "notes/three", &text("08:00", "One"))), [says("begins"), says("ends")]);

    // Who may approve took it away. If it comes back with its id, that is no yes.
    other["kind"]["checks"] = json!([]);
    world.set("types/visit/collection.views", 2, beside(&other));
    add(&world, "notes/three", &text("08:00", "One")).unwrap();
    world.set("types/visit/collection.views", 3, beside(&visits(4)));
    add(&world, "notes/four", &text("08:00", "One")).unwrap();
}

/// Scenario: computed-values: A yes stays with its kind
#[test]
fn a_yes_belongs_to_the_kind_that_had_it() {
    let world = with_visits();
    approve_the_check(&world, 1);
    let wrong =
        |word: &str| format!("---\ntype: {word}\nbegins: 2026-02-06 09:00\nends: 2026-02-06 08:00\n---\n");
    assert!(add(&world, "notes/one", &wrong("visit")).is_err());

    // The kind goes away without a server, and its check goes on.
    world.go("types/visit", "types/trip");
    assert!(add(&world, "notes/two", &wrong("trip")).is_err());

    // Another kind takes the address, with the same id, the same words and the same version.
    let anew = |name: &str, fields: Value| {
        let fact = Fact::new(fields["value"].clone(), Kind::Derived, Status::Proposed);
        let write = Write::new(key(name), fact).anew();
        let expected = vec![Expected { key: key(name), version: None }];
        block_on(world.store().commit(vec![write], expected, Author::default())).unwrap();
    };
    anew("types/visit", page("Another one.\n"));
    anew("types/visit/collection.views", beside(&visits(4)));
    add(&world, "notes/three", &wrong("visit")).unwrap();
    assert!(add(&world, "notes/four", &wrong("trip")).is_err(), "the other one still has its yes");
}

/// Scenario: computed-values: A formula and the unit of its property
/// Scenario: computed-values: What others are added up from
/// Scenario: computed-values: A circle
#[test]
fn a_kind_is_stored_only_as_its_formulas_say() {
    let world = World::new();
    let write = |name: &str, saw: Option<u64>, properties: Value| {
        let what = given(beside(&json!({"format": 4, "properties": properties})));
        let at = key(&format!("types/{name}/collection.views"));
        let done = match saw {
            None => block_on(world.facts.add(at, what, false)),
            Some(saw) => block_on(world.facts.set(at, Version(saw), what, false)),
        };
        done.map(drop).map_err(|why| why.to_string())
    };
    world.add("types/variety", page("A variety.\n"));
    world.add("types/batch", page("A batch.\n"));
    let batch = |unit: &str| {
        json!([
            {"id": "v", "name": "Variety", "field": "variety", "type": "page", "to": {"key": "types/variety"}},
            {"id": "w", "name": "Weight", "field": "weight", "type": "number", "unit": unit},
        ])
    };
    write("batch", None, batch("g")).unwrap();
    let kept = json!({"id": "k", "name": "Kept", "field": "kept", "type": "number", "unit": "g", "from":
        {"kind": {"key": "types/batch"}, "through": "v", "how": "sum", "field": "w"}});
    let twice = |formula: &str| json!({"id": "d", "name": "Twice", "field": "twice", "type": "number", "unit": "g", "formula": formula});
    // What names other things than their ids is told how it is stored.
    let why = write("variety", None, json!([kept, twice("Kept * 2")])).unwrap_err();
    assert!(why.contains("{k} * 2"), "{why}");
    let why = write("variety", None, json!([kept, twice("{k} * {d}")])).unwrap_err();
    assert!(why.contains("circle"), "{why}");
    write("variety", None, json!([kept, twice("{k} * 2")])).unwrap();
    let why = write("batch", Some(1), batch("kg")).unwrap_err();
    assert!(why.contains("Kept") && why.contains("kg"), "{why}");
    write("batch", Some(1), json!([batch("g")[0], batch("g")[1], {"id": "n", "field": "note"}])).unwrap();

    // The kind gets another address, and goes on being added up.
    world.go("types/batch", "types/lot");
    write("variety", Some(1), json!([kept, twice("{k} * 3")])).unwrap();

    let old = given(beside(&visits(3)));
    let why =
        block_on(world.facts.add(key("types/visit/collection.views"), old, false)).unwrap_err().to_string();
    assert!(why.contains("format"), "{why}");
}
