//! How a page is shown is for people, on every way that an agent can write.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, at, block_on, key, made, nothing, who};
use factkeep_contract::{Expected, Fact, Kind, Status, Store, StoreError, Version, Write, views_of};
use factkeep_team::shapes::{LockedPage, Made, Push, Role, Who};
use factkeep_team::{Error, Team};
use serde_json::{Value, json};

over_both! {
    an_agent_changes_no_frame_in_any_way
    a_new_frame_does_not_come_along_with_a_move
    whoever_locked_it_stays_the_one
    an_agent_hears_of_a_lock_and_is_not_refused
}

const VIEWS: &str = "teas/ash/collection.views";

fn views(page: &Value) -> Value {
    json!({"_artifact": {"title": "Views", "body": {"json": {"format": 2, "page": page}}}})
}

fn fact(page: &Value) -> Fact {
    Fact::new(views(page), Kind::Derived, Status::Proposed)
}

fn write<S: Store>(world: &World<S>, who: &Who, name: &str, page: &Value) -> Result<Version, Error> {
    let version = world.get(name).filter(|record| record.key == key(name)).map(|record| record.version);
    let expected = vec![Expected { key: key(name), version }];
    let done = block_on(world.team.write(who, vec![Write::new(key(name), fact(page))], expected));
    done.map(|done| done.versions[0])
}

fn is_for_people<T: std::fmt::Debug>(refused: Result<T, Error>) {
    let refused = refused.unwrap_err();
    assert!(
        matches!(&refused, Error::Store(StoreError::NotAllowed(why)) if why.contains("only a person")),
        "{refused}"
    );
}

/// Scenario: page-look: An agent tries it
fn an_agent_changes_no_frame_in_any_way<S: Store>(world: World<S>) {
    let sorter = agent("sorter");
    let push = |saw: Option<u64>, page: &Value| {
        let made = Made { key: key(VIEWS), saw: saw.map(Version), artifact: views(page) };
        world.push(&sorter, &Push { artifacts: vec![made], ..nothing(None) })
    };
    // None is there yet.
    is_for_people(write(&world, &sorter, VIEWS, &json!({"wide": true})));
    is_for_people(push(None, &json!({"locked": true})));
    assert!(world.get(VIEWS).is_none());

    write(&world, &ana(), VIEWS, &json!({"locked": true, "font": "mono"})).unwrap();
    for other in [json!({}), json!({"locked": true}), json!({"locked": true, "font": "mono", "small": true})]
    {
        is_for_people(write(&world, &sorter, VIEWS, &other));
        is_for_people(push(Some(1), &other));
    }
    // With the frame as it is, the rest is free.
    let other = |title: &str| {
        let same = json!({"format": 2, "page": {"locked": true, "font": "mono"}});
        json!({"_artifact": {"title": title, "body": {"json": same}}})
    };
    let made = Made { key: key(VIEWS), saw: Some(Version(1)), artifact: other("Second") };
    let pushed = world.push(&sorter, &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
    assert_eq!(pushed.written, [at(VIEWS, 2)]);
    let third = Write::new(key(VIEWS), Fact::new(other("Third"), Kind::Derived, Status::Proposed));
    let expected = vec![Expected { key: key(VIEWS), version: Some(Version(2)) }];
    assert_eq!(block_on(world.team.write(&sorter, vec![third], expected)).unwrap().versions, [Version(3)]);
}

/// Scenario: page-look: An agent tries it
fn a_new_frame_does_not_come_along_with_a_move<S: Store>(world: World<S>) {
    let sorter = agent("sorter");
    world.push(&sorter, &Push { artifacts: vec![made("teas/ash", None, "one")], ..nothing(None) }).unwrap();
    write(&world, &sorter, VIEWS, &json!({})).unwrap();
    let (mut writes, expected) = world.plan("teas/ash", "teas/elm");
    let (as_it_is, unmoved) = (writes.clone(), expected.clone());
    let along = writes.iter_mut().find(|write| write.key == views_of(Some(&key("teas/elm")))).unwrap();
    along.fact = fact(&json!({"locked": true}));
    let refused = block_on(world.team.write(&sorter, writes, expected));
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(world.get("teas/ash").unwrap().key, key("teas/ash"));
    block_on(world.team.write(&sorter, as_it_is, unmoved)).unwrap();
    assert_eq!(world.get("teas/ash").unwrap().key, key("teas/elm"));
}

/// Scenario: page-look: A page is locked
fn whoever_locked_it_stays_the_one<S: Store>(world: World<S>) {
    let ben = who("people/ben", Role::Work, "b");
    let locked = || {
        let all =
            block_on(world.store.history(&[key(VIEWS)], factkeep_contract::At::Latest)).unwrap().remove(0);
        LockedPage::read(&key("teas/ash"), &all).map(|one| (one.by.person.unwrap(), one.at))
    };
    write(&world, &ana(), VIEWS, &json!({"wide": true})).unwrap();
    assert_eq!(locked(), None);
    world.later(1);
    write(&world, &ana(), VIEWS, &json!({"locked": true})).unwrap();
    let first = locked().unwrap();
    assert_eq!(first, (ana().name.to_string(), (world.clock)()));
    world.later(1);
    write(&world, &ben, VIEWS, &json!({"locked": true, "small": true})).unwrap();
    assert_eq!(locked().unwrap(), first);
    write(&world, &ana(), VIEWS, &json!({"small": true})).unwrap();
    assert_eq!(locked(), None);
    world.later(1);
    write(&world, &ben, VIEWS, &json!({"locked": true})).unwrap();
    assert_eq!(locked().unwrap(), ("people/ben".to_owned(), (world.clock)()));
}

/// Scenario: page-look: A page is locked
fn an_agent_hears_of_a_lock_and_is_not_refused<S: Store>(world: World<S>) {
    let push = |who: &Who, name: &str, saw: Option<u64>| {
        let words = format!("words after {saw:?}");
        let done = world.push(who, &Push { artifacts: vec![made(name, saw, &words)], ..nothing(None) });
        done.unwrap().locked
    };
    let sorter = agent("sorter");
    for name in ["teas/ash", "teas/elm"] {
        assert_eq!(push(&sorter, name, None), []);
    }
    write(&world, &ana(), VIEWS, &json!({"locked": true})).unwrap();
    let told = push(&sorter, "teas/ash", Some(1));
    assert_eq!(told.iter().map(|one| one.key.as_str()).collect::<Vec<_>>(), ["teas/ash"]);
    let words = LockedPage::told(&told).unwrap();
    assert!(words.contains("`teas/ash` was locked by") && words.contains(ana().name.as_str()), "{words}");
    assert_eq!(push(&sorter, "teas/elm", Some(1)), []);
    assert_eq!(push(&ana(), "teas/ash", Some(2)), [], "a person sees it in the app");
    assert_eq!(LockedPage::told(&[]), None);
    // A team that begins now says the same.
    let fresh = Team::new(std::sync::Arc::clone(&world.store), std::sync::Arc::clone(&world.clock));
    let again = Push { artifacts: vec![made("teas/ash", Some(3), "more")], ..nothing(None) };
    assert_eq!(block_on(fresh.push(&sorter, &again)).unwrap().locked, told);
}
