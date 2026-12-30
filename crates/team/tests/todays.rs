//! The page behind the Today of a person: only they write it, and nobody takes its place.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, block_on, key, made, nothing, who};
use factkeep_contract::{
    Act, Artifact, Author, Body, Expected, Fact, Key, Kind, Status, Store, Version, Write, is_today, today_of,
};
use factkeep_team::shapes::{Judge, Push, Role, Who};
use factkeep_team::{Error, own_today};

over_both! {
    the_first_change_makes_the_first_version
    nobody_else_writes_there_in_any_way
    whoever_was_faster_is_not_overwritten
    only_a_text_stands_there
    a_team_asks_nobody_about_it
}

const ANA: &str = "sys/today/people/ana";

fn today(text: &str) -> Artifact {
    let body = Body::Markdown(text.into());
    Artifact { title: "Today".into(), body, cites: Vec::new(), from_file: None, trashed: false, asks: None }
}

fn write<S: Store>(
    world: &World<S>,
    who: &Who,
    saw: Option<u64>,
    text: &str,
) -> Result<Option<Version>, Error> {
    block_on(world.team.write_today(who, saw.map(Version), &today(text)))
}

/// Scenario: today-page: The first change
fn the_first_change_makes_the_first_version<S: Store>(world: World<S>) {
    assert_eq!(world.get(ANA), None);
    assert_eq!(write(&world, &ana(), None, "---\ncover: sea\n---\n").unwrap(), Some(Version(1)));
    let stands = world.get(ANA).unwrap();
    assert_eq!(stands.by.person.as_deref(), Some("people/ana"));
    assert_eq!(Artifact::read(&stands.fact).unwrap().unwrap(), today("---\ncover: sea\n---\n"));
    assert_eq!(write(&world, &ana(), Some(1), "words").unwrap(), Some(Version(2)));
    assert_eq!(world.get("people/ana/today"), None, "an address of the tree is something else");
}

/// Scenario: today-page: Somebody else tries
fn nobody_else_writes_there_in_any_way<S: Store>(world: World<S>) {
    let boss = who("people/ben", Role::Manage, "ben-1");
    let robot = Who { role: Role::Manage, ..agent("agents/writer") };
    // An agent has no Today, and whoever only reads writes nothing, also not for themselves.
    assert!(matches!(write(&world, &robot, None, "mine"), Err(Error::Forbidden { .. })));
    let reader = who("people/cai", Role::Read, "cai-1");
    assert!(matches!(write(&world, &reader, None, "mine"), Err(Error::Forbidden { .. })));
    assert!(own_today(&ana(), &key(ANA)));
    for (other, place) in [(&boss, ANA), (&robot, ANA), (&robot, "sys/today/agents/writer")] {
        assert!(!own_today(other, &key(place)), "{place}");
    }
    for beside in ["sys/today/people/ana/plan", "sys/today/people/ana/collection.views", "people/ana"] {
        assert!(!own_today(&ana(), &key(beside)), "{beside}");
    }
    let tried = |stands: Option<Version>| {
        for other in [&boss, &robot, &ana()] {
            let fact = Fact::new(today("theirs").to_value(), Kind::Derived, Status::Proposed);
            let (writes, expected) =
                (vec![Write::new(key(ANA), fact)], vec![Expected { key: key(ANA), version: stands }]);
            assert!(block_on(world.team.write(other, writes.clone(), expected.clone())).is_err());
            let by = Author { person: Some("people/ben".into()), ..Author::default() };
            assert!(
                block_on(world.team.write_sealed(other, writes, expected, by)).is_err(),
                "{}: sealed",
                other.name
            );
            let artifacts = vec![made(ANA, stands.map(|version| version.0), "theirs")];
            assert!(world.push(other, &Push { artifacts, ..nothing(None) }).is_err());
            let judge = Judge {
                key: key(ANA),
                saw: stands.unwrap_or(Version(1)),
                act: Act::Comment,
                text: "words".into(),
                at: None,
                unmoved: Vec::new(),
                place: None,
                leave: false,
            };
            assert!(block_on(world.team.review(other, &judge)).is_err(), "{}: a comment", other.name);
        }
        assert_eq!(world.get(ANA).map(|record| record.version), stands);
    };
    tried(None);
    assert_eq!(write(&world, &ana(), None, "mine").unwrap(), Some(Version(1)));
    tried(Some(Version(1)));
    // What Ben writes on his own changes nothing on hers.
    assert_eq!(write(&world, &boss, None, "of ben").unwrap(), Some(Version(1)));
    assert_eq!(world.get("sys/today/people/ben").unwrap().by.person.as_deref(), Some("people/ben"));
    assert_eq!(world.get(ANA).unwrap().version, Version(1));
}

/// Scenario: today-page: Two windows at once
fn whoever_was_faster_is_not_overwritten<S: Store>(world: World<S>) {
    assert_eq!(write(&world, &ana(), None, "one").unwrap(), Some(Version(1)));
    assert_eq!(write(&world, &ana(), None, "two").unwrap(), None, "the other window was faster");
    assert_eq!(write(&world, &ana(), Some(1), "two").unwrap(), Some(Version(2)));
    assert_eq!(write(&world, &ana(), Some(1), "three").unwrap(), None);
    assert_eq!(world.get(ANA).unwrap().version, Version(2));
}

/// Scenario: today-page: Somebody else tries
fn only_a_text_stands_there<S: Store>(world: World<S>) {
    let data = Artifact { body: Body::Json(serde_json::json!({"format": 2})), ..today("") };
    let gone = Artifact { trashed: true, ..today("") };
    for wrong in [data, gone] {
        assert!(matches!(block_on(world.team.write_today(&ana(), None, &wrong)), Err(Error::Invalid(_))));
    }
    assert_eq!(world.get(ANA), None);
    let place = |name: &str| today_of(&key(name)).map(|key: Key| key.to_string());
    assert_eq!(place("people/ana").as_deref(), Some(ANA));
    assert_eq!(place("agents/writer"), None);
    assert_eq!(place("agents"), None);
    assert!(is_today(&key(ANA)));
}

/// Scenario: today-page: The first change
fn a_team_asks_nobody_about_it<S: Store>(world: World<S>) {
    let boss = who("people/ben", Role::Manage, "ben-1");
    let told = || {
        let team = &world.team;
        let journal =
            |who| block_on(team.journal(who, &factkeep_team::shapes::JournalAsk::default())).unwrap().entries;
        let changed = block_on(team.changed(&boss, factkeep_contract::CommitId(0), 100)).unwrap();
        (
            changed.changed,
            block_on(team.waits_for_people()).unwrap(),
            [&ana(), &boss].map(|who| {
                let today = block_on(team.today(who, &Default::default())).unwrap();
                (block_on(team.outbox(who)).unwrap(), today.yes, today.own, today.news, journal(who))
            }),
        )
    };
    let before = told();
    for saw in [None, Some(1)] {
        write(&world, &ana(), saw, &format!("after {saw:?}")).unwrap();
        assert_eq!(told(), before, "nothing waits, and nothing is news");
    }
}
