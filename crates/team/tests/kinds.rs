//! What a kind does not take, no team member can write, whichever way they take.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, block_on, done, key, made, new, nothing};
use factkeep_contract::{Act, Dependency, Expected, Fact, Kind, Status, Store, Version, Write};
use factkeep_team::shapes::{Decided, Edit, EditedPage, Judge, Made, NewTask, Push};
use factkeep_team::{Error, Team};
use serde_json::{Value, json};

over_both! {
    no_way_takes_a_value_that_does_not_fit
    a_draft_is_held_to_the_kind_of_its_place
    a_move_brings_no_value
    an_agent_cannot_switch_a_kind_off
    a_page_comes_back_from_the_trash_as_it_was
    a_draft_is_held_to_the_place_where_it_goes
    an_agent_adds_nothing_that_clashes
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
    let edit = |new: &str| Edit { old: "germination: 90".into(), new: new.into() }.into();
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

fn is_for_people<T: std::fmt::Debug>(done: Result<T, Error>, what: &str) {
    let report = done.expect_err(what).report();
    assert_eq!(report.code, "forbidden", "{what}: {}", report.message);
    assert!(report.message.contains("person"), "{what}: {}", report.message);
}

/// Scenario: page-kinds: An agent tries to switch a kind off
fn an_agent_cannot_switch_a_kind_off<S: Store>(world: World<S>) {
    with_seeds(&world);
    let sorter = agent("sorter");
    let push = |made: Made| world.push(&sorter, &Push { artifacts: vec![made], ..nothing(None) });
    let views = |place: &str, saw: Option<u64>, says: Value| Made {
        key: key(&format!("{place}/collection.views")),
        saw: saw.map(Version),
        artifact: beside(&says),
    };
    let write = |name: &str, saw: u64, artifact: Value| {
        let fact = Fact::new(artifact, Kind::Derived, Status::Proposed);
        let expected = vec![Expected { key: key(name), version: Some(Version(saw)) }];
        block_on(world.team.write(&sorter, vec![Write::new(key(name), fact)], expected))
    };
    let odd = json!({"format": 99});
    is_for_people(push(views("types/seed", Some(1), odd.clone())), "a format that nobody can read");
    is_for_people(write("types/seed/collection.views", 1, beside(&odd)), "the same as a fact");
    is_for_people(push(views("seeds", Some(1), odd)), "beside the folder");
    is_for_people(push(views("seeds", Some(1), json!({"format": 2}))), "the folder gives no kind any more");
    is_for_people(push(views("seeds", Some(1), json!({"format": 2, "gives": "nothing"}))), "it gives none");
    let mut trashed = made("types/seed", Some(1), "A seed.\n");
    trashed.artifact["_artifact"]["trashed"] = json!(true);
    is_for_people(push(trashed.clone()), "into the trash");
    is_for_people(write("types/seed", 1, trashed.artifact), "into the trash as a fact");
    is_for_people(write("types/seed", 1, json!("no page")), "something that is no page");
    let (writes, expected) = world.plan("types/seed", "notes/seed");
    is_for_people(block_on(world.team.write(&sorter, writes, expected)), "away from the kinds");

    let bad = || Push { artifacts: vec![made("seeds/krim", None, BAD)], ..nothing(None) };
    is_refused(world.push(&sorter, &bad()));
    // Its words it can change, and a person can do all of it.
    push(made("types/seed", Some(1), "A seed, dry.\n")).unwrap();
    let own = views("seeds", Some(1), json!({"format": 2}));
    world.push(&ana(), &Push { artifacts: vec![own], ..nothing(None) }).unwrap();
}

/// Scenario: kind-values: A page comes back from the trash
fn a_page_comes_back_from_the_trash_as_it_was<S: Store>(world: World<S>) {
    let page = |saw: Option<u64>, text: &str, trashed: bool| {
        let mut page = made("seeds/krim", saw, text);
        page.artifact["_artifact"]["trashed"] = json!(trashed);
        world.push(&ana(), &Push { artifacts: vec![page], ..nothing(None) })
    };
    page(None, BAD, false).unwrap();
    with_seeds(&world);
    page(Some(1), BAD, true).unwrap();
    is_refused(page(Some(2), &BAD.replace("120", "130"), false));
    page(Some(2), BAD, false).unwrap();
}

/// Scenario: kind-values: The same value on every way
fn a_draft_is_held_to_the_place_where_it_goes<S: Store>(world: World<S>) {
    with_seeds(&world);
    let task = world.assign(vec![NewTask { needs_yes: true, ..new("write") }]).remove(0);
    let held = world.claim_named(&agent("writer"), &task).unwrap().held;
    let bring = |made: Made| Push { artifacts: vec![made], ..nothing(Some(&held)) };
    let first = world.push(&agent("writer"), &bring(made("seeds/krim", None, GOOD))).unwrap();
    let draft = first.written[0].clone();
    let held = first.held.unwrap();
    // It names its draft by the key that it was given.
    let again = |text: &str| Push { artifacts: vec![made(draft.key.as_str(), Some(1), text)], ..done(&held) };
    is_refused(world.push(&agent("writer"), &again(BAD)));
    world.push(&agent("writer"), &again(&GOOD.replace("90", "95"))).unwrap();

    let other = world.assign(vec![NewTask { needs_yes: true, ..new("other") }]).remove(0);
    let held = world.claim_named(&agent("writer"), &other).unwrap().held;
    let untyped = "---\ngermination: 120\n---\n\nIt grows.\n";
    let notes = Push { artifacts: vec![made("notes/lake", None, untyped)], ..done(&held) };
    let draft = world.push(&agent("writer"), &notes).unwrap().written[0].clone();
    let yes = |place: Option<&str>| -> Result<Decided, Error> {
        let Dependency { key: of, version: saw, .. } = draft.clone();
        let (text, at, unmoved) = (String::new(), None, Vec::new());
        let place = place.map(key);
        let judge = Judge { key: of, saw, act: Act::Approve, text, at, unmoved, place, leave: false };
        block_on(world.team.review(&ana(), &judge))
    };
    is_refused(yes(Some("seeds/lake")));
    assert!(world.get("seeds/lake").is_none());
    yes(None).unwrap();
}

/// Scenario: page-kinds: An agent adds a thing
fn an_agent_adds_nothing_that_clashes<S: Store>(world: World<S>) {
    with_seeds(&world);
    let germination = json!({"id": "g", "name": "Germination", "field": "germination", "type": "number", "min": 0, "max": 100});
    let with = |more: Value| {
        let says = json!({"format": 2, "properties": [germination, more]});
        let views =
            Made { key: key("types/seed/collection.views"), saw: Some(Version(1)), artifact: beside(&says) };
        world.push(&agent("sorter"), &Push { artifacts: vec![views], ..nothing(None) })
    };
    for twice in [json!({"id": "g", "field": "other"}), json!({"id": "x", "field": "germination"})] {
        let report = with(twice).unwrap_err().report();
        assert_eq!(report.code, "invalid", "{}", report.message);
        assert!(report.message.contains("twice"), "{}", report.message);
    }
    with(json!({"id": "x", "field": "origin"})).unwrap();
}
