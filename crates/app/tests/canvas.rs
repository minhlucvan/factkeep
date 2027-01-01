//! Canvas saves through the app's shared change path: one version per save, and an old save is refused by name.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, block_on, get, given, key};
use factkeep_app::{Error, Reason};
use factkeep_contract::{Dependency, Version};
use serde_json::{Value, json};

const CANVAS: &str = "canvases/launch";

fn artifact(title: &str, moves: &[(f64, f64)]) -> Value {
    let elements: Vec<Value> = moves
        .iter()
        .enumerate()
        .map(|(at, (x, y))| {
            json!({"id": format!("s{}", at + 1), "at": {"x": x, "y": y, "width": 220.0, "height": 120.0}, "kind": {"sticky": {"text": format!("Idea {}", at + 1)}}})
        })
        .collect();
    json!({"_artifact": {"title": title, "body": {"canvas": {"format": 1, "elements": elements}}}})
}

fn fields(artifact: Value) -> Value {
    json!({"value": artifact, "kind": "derived", "status": "supported"})
}

/// Scenario: canvas: A move keeps the ID
/// Scenario: canvas: A long move
/// Scenario: canvas: Someone else saved first
#[test]
fn a_canvas_draft_with_many_moves_saves_as_one_version() {
    let world = World::new();
    world.add(CANVAS, fields(artifact("Sketch", &[(0.0, 0.0)])));
    let before = world.seen(CANVAS).record.version;
    assert_eq!(before, Version(1));

    // Several moves and another title stay in memory until Save, and Save writes one new version.
    let draft = artifact("Sketch, moved", &[(10.0, 20.0), (100.0, 40.0), (300.0, 60.0)]);
    let saved = block_on(world.facts.set(key(CANVAS), before, given(fields(draft)), false)).unwrap();
    assert_eq!(saved.facts[0].version, Version(2), "one save is one version");
    let history = block_on(world.facts.history(&key(CANVAS))).unwrap();
    assert_eq!(history.len(), 2, "no commit per move");
    assert_eq!(history[1].fact.value["_artifact"]["title"], json!("Sketch, moved"));
    let elements = history[1].fact.value["_artifact"]["body"]["canvas"]["elements"].as_array().unwrap();
    assert_eq!(elements.len(), 3);
    assert_eq!(elements[2]["id"], json!("s3"));
}

/// Scenario: canvas: Someone else saved first
/// Scenario: canvas: A canvas is saved twice
#[test]
fn a_canvas_save_from_an_old_version_names_the_newer_version() {
    let world = World::new();
    world.add(CANVAS, fields(artifact("Sketch", &[(0.0, 0.0)])));
    let saved = world.set(CANVAS, 1, fields(artifact("Sketch", &[(80.0, 0.0)])));
    assert_eq!(saved.facts[0].version, Version(2));

    // A tab that still holds version 1 cannot save over version 2.
    let stale = artifact("Sketch", &[(400.0, 0.0)]);
    let refused =
        block_on(world.facts.set(key(CANVAS), Version(1), given(fields(stale)), false)).unwrap_err();
    let report = refused.report();
    assert_eq!(report.code, "conflict", "{report:?}");
    assert!(report.message.contains("`canvases/launch`"), "{}", report.message);
    assert!(report.message.contains("2") && report.message.contains("1"), "{}", report.message);
    assert_eq!(report.current.unwrap().version, Version(2));
    assert_eq!(block_on(world.facts.history(&key(CANVAS))).unwrap().len(), 2, "nothing was written");
    assert_eq!(world.seen(CANVAS).record.version, Version(2));

    // The save from the version that was read goes on as version 3.
    let saved = block_on(world.facts.set(
        key(CANVAS),
        Version(2),
        given(fields(artifact("Sketch", &[(90.0, 0.0)]))),
        false,
    ))
    .unwrap();
    assert_eq!(saved.facts[0].version, Version(3));
}

/// Scenario: canvas: A card follows its fact
#[test]
fn a_canvas_rests_on_the_facts_its_cards_pin_and_is_stale_when_one_moves() {
    let world = World::new();
    let note = |value: i64| json!({"value": value, "kind": "asserted", "status": "supported"});
    world.add("notes/brief", note(1));
    world.set("notes/brief", 1, note(2));
    let card = json!({
        "id": "c1",
        "at": {"x": 0.0, "y": 0.0, "width": 220.0, "height": 120.0},
        "kind": {"card": {"key": "notes/brief", "version": 2}}
    });
    let canvas =
        json!({"_artifact": {"title": "Sketch", "body": {"canvas": {"format": 1, "elements": [card]}}}});
    world.add(CANVAS, fields(canvas));

    let made = world.seen(CANVAS);
    assert_eq!(
        made.record.fact.rests_on,
        [Dependency::new(key("notes/brief"), Version(2))],
        "the canvas rests on the fact at the version that its card names"
    );
    assert_eq!(
        made.record.fact.value["_artifact"]["body"]["canvas"]["elements"][0]["kind"]["card"]["version"],
        json!(2),
        "the card keeps its own version"
    );

    // The fact moves to version 3. The card is not rewritten, and the canvas is stale because its source moved.
    world.set("notes/brief", 2, note(3));
    let now = get(&world.facts, CANVAS).unwrap();
    assert_eq!(now.record.version, Version(1), "the canvas did not change by itself");
    assert!(
        now.reasons
            .iter()
            .any(|reason| matches!(reason, Reason::Stale { sources } if sources == &[key("notes/brief")])),
        "{:?}",
        now.reasons
    );
    assert_eq!(
        now.record.fact.value["_artifact"]["body"]["canvas"]["elements"][0]["kind"]["card"],
        json!({"key": "notes/brief", "version": 2}),
        "the card still names the fact and version 2"
    );
}

/// Scenario: canvas: A canvas in a past view
#[test]
fn a_canvas_is_read_in_a_past_view_and_a_change_there_is_refused() {
    let world = World::new();
    world.on("01-01").add(CANVAS, fields(artifact("Sketch", &[(0.0, 0.0)])));
    world.on("02-01").set(CANVAS, 1, fields(artifact("Sketch", &[(80.0, 0.0)])));

    let before = world.as_of("01-15");
    let seen = get(&before, CANVAS).unwrap();
    assert_eq!(seen.record.version, Version(1), "the view shows the version of that day");
    assert_eq!(
        seen.record.fact.value["_artifact"]["body"]["canvas"]["elements"][0]["at"]["x"],
        json!(0.0),
        "the canvas shown is the one of that day"
    );
    let refused = block_on(before.set(
        key(CANVAS),
        Version(1),
        given(fields(artifact("Sketch", &[(90.0, 0.0)]))),
        false,
    ));
    assert_eq!(refused, Err(Error::PastView), "a write in a past view is refused");
    assert_eq!(world.seen(CANVAS).record.version, Version(2), "nothing was written");
}
