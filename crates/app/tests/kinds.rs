//! Which values a page of a kind takes, on every way that writes to a store.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, block_on, get, given, key};
use factkeep_app::{Change, Error, Written};
use factkeep_contract::Version;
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
