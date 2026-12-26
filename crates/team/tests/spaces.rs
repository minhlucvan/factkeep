//! What a team keeps about a folder outside and about its members.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, at, block_on, key, made, nothing};
use factkeep_contract::{
    Act, Expected, Fact, Folder, FromFile, Kind, LeftOut, Member, Part, Stands, Status, Store, Version, Write,
};
use factkeep_team::Error;
use factkeep_team::shapes::{Judge, Push, Who};

use serde_json::json;

const RULE: &str = "sys/folders/shop";

over_both! {
    a_person_approves_the_rule_of_a_folder
    nobody_writes_who_is_in_the_team
    a_page_stays_the_file_that_it_was
}

fn write<S: Store>(
    world: &World<S>,
    who: &Who,
    at: &str,
    value: serde_json::Value,
    status: Status,
) -> Result<(), Error> {
    let write = Write { key: key(at), fact: Fact::new(value, Kind::Asserted, status) };
    let expected = Expected { key: key(at), version: None };
    block_on(world.team.write(who, vec![write], vec![expected])).map(|_| ())
}

fn a_person_approves_the_rule_of_a_folder<S: Store>(world: World<S>) {
    let part = Part { path: "Notes/Weekly".into(), to: key("notes"), files: 41 };
    let out = LeftOut { path: "raw".into(), why: "raw data".into() };
    let rule = Folder { parts: vec![part], out: vec![out] }.to_value();
    let admin = agent("admin");
    let sure = write(&world, &admin, RULE, rule.clone(), Status::Supported);
    assert!(matches!(sure, Err(Error::Forbidden { .. })), "{sure:?}");
    write(&world, &admin, RULE, rule, Status::Proposed).unwrap();
    let waits = block_on(world.team.inbox(&ana())).unwrap().person.unwrap();
    assert_eq!(waits.facts, [at(RULE, 1)]);
    let judge = |act| Judge {
        key: key(RULE),
        saw: Version(1),
        act,
        text: String::new(),
        at: None,
        unmoved: Vec::new(),
    };
    let own = block_on(world.team.review(&admin, &judge(Act::Approve)));
    assert!(matches!(own, Err(Error::Forbidden { .. })), "{own:?}");
    block_on(world.team.review(&ana(), &judge(Act::Approve))).unwrap();
    assert_eq!(block_on(world.team.inbox(&ana())).unwrap().person.unwrap().facts, []);
}

fn nobody_writes_who_is_in_the_team<S: Store>(world: World<S>) {
    let member = Member { stands: Stands::Team, by: "people/ana".into(), at: (world.clock)() };
    for who in [ana(), agent("writer")] {
        let written = write(&world, &who, "sys/agents/writer", member.fact().value, Status::Proposed);
        assert!(matches!(written, Err(Error::Invalid(_))), "{written:?}");
    }
}

/// Else a folder outside would lose its page as soon as an agent changes it.
fn a_page_stays_the_file_that_it_was<S: Store>(world: World<S>) {
    let file = FromFile { folder: key(RULE), path: "Notes/Weekly plan.md".into(), sha256: "0f".repeat(32) };
    let mut first = made("notes/weekly", None, "Before");
    first.artifact["_artifact"]["from_file"] = json!(file);
    let push = |made| Push { artifacts: vec![made], ..nothing(None) };
    world.push(&agent("admin"), &push(first)).unwrap();
    world.push(&agent("writer"), &push(made("notes/weekly", Some(1), "After"))).unwrap();
    let page = world.get("notes/weekly").unwrap().fact;
    assert_eq!(page.value["_artifact"]["body"]["markdown"], "After");
    assert_eq!(page.value["_artifact"]["from_file"], json!(file));
}
