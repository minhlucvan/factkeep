//! What a kind does not take, no team member can write, whichever way they take.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, block_on, done, key, made, new, nothing};
use factkeep_contract::{Expected, Fact, Kind, Status, Store, Version, Write};
use factkeep_team::shapes::{Edit, EditedPage, Made, NewTask, Push};
use factkeep_team::{Error, Team};
use serde_json::{Value, json};

over_both! {
    no_way_takes_a_value_that_does_not_fit
    a_draft_is_held_to_the_kind_of_its_place
    a_move_brings_no_value
}

const SAYS: &str = "Germination goes from 0 to 100";
const GOOD: &str = "---\ntype: seed\ngermination: 90\n---\n\nIt grows.\n";
const BAD: &str = "---\ntype: seed\ngermination: 120\n---\n\nIt grows.\n";

fn beside(collection: &Value) -> Value {
    json!({"_artifact": {"title": "Views", "body": {"json": collection}}})
}

/// A kind for seeds, and a folder that gives it.
fn with_seeds<S: Store>(world: &World<S>) {
    let properties = json!([{"id": "g", "name": "Germination", "field": "germination", "type": "number", "min": 0, "max": 100}]);
    let views = |place: &str, collection: &Value| Made {
        key: key(&format!("{place}/collection.views")),
        saw: None,
        artifact: beside(collection),
    };
    let all = vec![
        made("types/seed", None, "A seed.\n"),
        views("types/seed", &json!({"format": 2, "properties": properties})),
        views("seeds", &json!({"format": 2, "gives": {"type": {"key": "types/seed"}}})),
    ];
    world.push(&ana(), &Push { artifacts: all, ..nothing(None) }).unwrap();
}

fn is_refused<T: std::fmt::Debug>(done: Result<T, Error>) {
    let report = done.unwrap_err().report();
    assert_eq!(report.code, "does_not_fit", "{}", report.message);
    let said: Vec<_> = report.values.iter().map(|one| (one.name.as_str(), one.fits.as_str())).collect();
    assert_eq!(said, [("germination", SAYS)]);
}

fn write<S: Store>(team: &Team<S>, name: &str, saw: Option<u64>, text: &str) -> Result<Version, Error> {
    let fact = Fact::new(made(name, None, text).artifact, Kind::Derived, Status::Proposed);
    let expected = vec![Expected { key: key(name), version: saw.map(Version) }];
    let done = block_on(team.write(&agent("sorter"), vec![Write::new(key(name), fact)], expected));
    done.map(|done| done.versions[0])
}

/// Scenario: kind-values: The same value on every way
fn no_way_takes_a_value_that_does_not_fit<S: Store>(world: World<S>) {
    with_seeds(&world);
    let push = |saw, text| {
        world
            .push(&agent("sorter"), &Push { artifacts: vec![made("seeds/krim", saw, text)], ..nothing(None) })
    };
    is_refused(push(None, BAD));
    is_refused(write(&world.team, "seeds/krim", None, BAD));
    let task = world.assign(vec![new("look")]).remove(0);
    let held = world.claim_named(&agent("sorter"), &task).unwrap().held;
    let hand_in = Push { artifacts: vec![made("seeds/krim", None, BAD)], ..done(&held) };
    is_refused(world.push(&agent("sorter"), &hand_in));
    is_refused(world.push(&agent("sorter"), &Push { dry_run: true, ..hand_in }));
    assert!(world.get("seeds/krim").is_none());

    push(None, GOOD).unwrap();
    is_refused(push(Some(1), BAD));
    is_refused(write(&world.team, "seeds/krim", Some(1), BAD));
    // One word of the page is changed.
    let edit = |new: &str| Edit { old: "germination: 90".into(), new: new.into() };
    let edited = |new| EditedPage { key: key("seeds/krim"), saw: Version(1), edits: vec![edit(new)] };
    let small = |new| Push { edits: vec![edited(new)], ..nothing(None) };
    is_refused(world.push(&ana(), &small("germination: 120")));
    assert_eq!(world.get("seeds/krim").unwrap().version, Version(1));
    world.push(&ana(), &small("germination: 95")).unwrap();
}

/// Scenario: kind-values: The same value on every way
fn a_draft_is_held_to_the_kind_of_its_place<S: Store>(world: World<S>) {
    with_seeds(&world);
    let task = world.assign(vec![NewTask { needs_yes: true, ..new("write") }]).remove(0);
    let held = world.claim_named(&agent("writer"), &task).unwrap().held;
    let hand_in = |text| Push { artifacts: vec![made("seeds/krim", None, text)], ..done(&held) };
    is_refused(world.push(&agent("writer"), &hand_in("---\ngermination: 120\n---\n")));
    let pushed = world.push(&agent("writer"), &hand_in("---\ngermination: 90\n---\n")).unwrap();
    assert_eq!(pushed.drafts.len(), 1);
}

/// Scenario: kind-values: A rule comes later
fn a_move_brings_no_value<S: Store>(world: World<S>) {
    let bad = made("notes/krim", None, "---\ngermination: 120\n---\n");
    world.push(&ana(), &Push { artifacts: vec![bad], ..nothing(None) }).unwrap();
    with_seeds(&world);
    // There it is a seed, and its old value is marked and not refused.
    world.move_page("notes/krim", "seeds/krim");
}
