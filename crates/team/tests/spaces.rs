//! What a team keeps about a folder outside and about its members.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, at, block_on, key, made, nothing};
use factkeep_contract::{
    Act, Expected, Fact, Folder, FromFile, Kind, LeftOut, Member, Part, Stands, Status, Store, Version, Write,
};
use factkeep_team::Error;
use factkeep_team::shapes::{Judge, Made, Push, Who};

use serde_json::json;

const RULE: &str = "sys/folders/shop";

over_both! {
    a_person_approves_the_rule_of_a_folder
    nobody_writes_who_is_in_the_team
    a_page_stays_the_file_that_it_was
    a_page_that_is_a_file_stays_in_its_part
    only_the_keeper_says_which_file_a_page_is
    a_page_goes_to_another_folder_only_through_both_keepers
}

fn write<S: Store>(
    world: &World<S>,
    who: &Who,
    at: &str,
    value: serde_json::Value,
    status: Status,
) -> Result<(), Error> {
    let write = Write::new(key(at), Fact::new(value, Kind::Asserted, status));
    let expected = Expected { key: key(at), version: None };
    block_on(world.team.write(who, vec![write], vec![expected])).map(|_| ())
}

fn a_person_approves_the_rule_of_a_folder<S: Store>(world: World<S>) {
    let part = Part { path: "Notes/Weekly".into(), to: key("notes"), files: 41 };
    let out = LeftOut { path: "raw".into(), why: "raw data".into() };
    let rule =
        Folder { parts: vec![part], out: vec![out], held: None, office: false, kept_by: key("agents/admin") }
            .to_value();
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
        place: None,
        leave: false,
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

/// Approves a rule that names who keeps this folder in step.
fn keep<S: Store>(world: &World<S>, rule: &str, by: &str) {
    let part = Part { path: "Notes".into(), to: key("notes"), files: 1 };
    let value =
        Folder { parts: vec![part], out: Vec::new(), held: None, office: false, kept_by: key(by) }.to_value();
    let version = world.put(rule, Fact::new(value, Kind::Derived, Status::Proposed));
    world.judge(rule, version.0, Act::Approve);
}

/// A page that says which file it is.
fn of_file(name: &str, saw: Option<u64>, text: &str, folder: &str, path: &str) -> Made {
    let mut made = made(name, saw, text);
    let file = FromFile { folder: key(folder), path: path.into(), sha256: "0f".repeat(32) };
    made.artifact["_artifact"]["from_file"] = json!(file);
    made
}

/// Writes it in every way there is. All must agree, and with a refusal nothing was written.
fn refused_everywhere<S: Store>(world: &World<S>, who: &Who, made: &Made, says: &str) {
    let before = world.last();
    let write =
        Write::new(made.key.clone(), Fact::new(made.artifact.clone(), Kind::Derived, Status::Proposed));
    let saw = made.saw;
    let expected = vec![Expected { key: made.key.clone(), version: saw }];
    let written = block_on(world.team.write(who, vec![write.clone()], expected)).unwrap_err().to_string();
    assert!(written.contains(says), "{written}");
    let blind = block_on(world.team.write(who, vec![write], Vec::new())).unwrap_err().to_string();
    assert!(blind.contains("no expected version"), "{blind}");
    if made.artifact["_artifact"]["from_file"].is_object() {
        let push = Push { artifacts: vec![made.clone()], ..nothing(None) };
        let pushed = world.push(who, &push).unwrap_err().to_string();
        assert!(pushed.contains(says), "{pushed}");
    }
    assert_eq!(world.last(), before);
}

fn only_the_keeper_says_which_file_a_page_is<S: Store>(world: World<S>) {
    let (admin, writer) = (agent("admin"), agent("writer"));
    let page = |saw, path: &str| of_file("notes/weekly", saw, "Words", RULE, path);
    let push = |made: &Made| Push { artifacts: vec![made.clone()], ..nothing(None) };
    let says = "only the login that keeps `sys/folders/shop` in step";
    // Nobody approved who keeps it, also if the rule is there.
    refused_everywhere(&world, &admin, &page(None, "a.md"), says);
    let rule = Folder {
        parts: vec![Part { path: "Notes".into(), to: key("notes"), files: 1 }],
        out: Vec::new(),
        held: None,
        office: false,
        kept_by: key("agents/writer"),
    };
    write(&world, &writer, RULE, rule.to_value(), Status::Proposed).unwrap();
    refused_everywhere(&world, &writer, &page(None, "a.md"), says);

    keep(&world, "sys/folders/shop", "agents/admin");
    for who in [&writer, &ana()] {
        refused_everywhere(&world, who, &page(None, "a.md"), says);
    }
    world.push(&admin, &push(&page(None, "a.md"))).unwrap();
    // A page that only moves is still the same file.
    world.move_page("notes/weekly", "notes/old");
    world.move_page("notes/old", "notes/weekly");
    // Another path, another hash, and none at all.
    refused_everywhere(&world, &writer, &page(Some(1), "b.md"), says);
    let mut other = page(Some(1), "a.md");
    other.artifact["_artifact"]["from_file"]["sha256"] = json!("1e".repeat(32));
    refused_everywhere(&world, &writer, &other, says);
    refused_everywhere(&world, &writer, &made("notes/weekly", Some(1), "Words"), says);
    let number = write_over(&world, &writer, 1, json!(1));
    assert!(number.unwrap_err().to_string().contains(says));
    let fact = json!({"key": "notes/weekly", "saw": 1, "set": {"value": 1, "kind": "observed"}});
    let plain = Push { facts: vec![fact], ..nothing(None) };
    let plain = world.push(&writer, &plain).unwrap_err().to_string();
    assert!(plain.contains(says), "{plain}");

    // Whoever leaves it as it is may change the words.
    let mut same = page(Some(1), "a.md");
    same.artifact["_artifact"]["body"]["markdown"] = json!("Other words");
    world.push(&writer, &push(&same)).unwrap();
    write_over(&world, &writer, 2, page(None, "a.md").artifact).unwrap();
    // The keeper follows a file to its new name, and a person who may approve lets it go.
    world.push(&admin, &push(&page(Some(3), "b.md"))).unwrap();
    write_over(&world, &ana(), 4, made("notes/weekly", None, "Words").artifact).unwrap();
    assert_eq!(world.get("notes/weekly").unwrap().version, Version(5));
}

fn write_over<S: Store>(
    world: &World<S>,
    who: &Who,
    saw: u64,
    value: serde_json::Value,
) -> Result<(), Error> {
    let at = key("notes/weekly");
    let write = Write::new(at.clone(), Fact::new(value, Kind::Derived, Status::Proposed));
    let expected = Expected { key: at, version: Some(Version(saw)) };
    block_on(world.team.write(who, vec![write], vec![expected])).map(|_| ())
}

fn a_page_goes_to_another_folder_only_through_both_keepers<S: Store>(world: World<S>) {
    keep(&world, RULE, "agents/admin");
    keep(&world, "sys/folders/home", "agents/writer");
    let push = |made: Made| Push { artifacts: vec![made], ..nothing(None) };
    world.push(&agent("admin"), &push(of_file("notes/weekly", None, "Words", RULE, "a.md"))).unwrap();
    let stolen = of_file("notes/weekly", Some(1), "Words", "sys/folders/home", "a.md");
    refused_everywhere(&world, &agent("writer"), &stolen, "keeps `sys/folders/shop` in step");
    refused_everywhere(&world, &agent("admin"), &stolen, "keeps `sys/folders/home` in step");
    // Another keeper takes over with the yes of a person.
    keep(&world, RULE, "agents/writer");
    world.push(&agent("writer"), &push(stolen)).unwrap();
}

/// Else a folder outside would lose its page as soon as an agent changes it.
fn a_page_stays_the_file_that_it_was<S: Store>(world: World<S>) {
    let file = FromFile { folder: key(RULE), path: "Notes/Weekly plan.md".into(), sha256: "0f".repeat(32) };
    let mut first = made("notes/weekly", None, "Before");
    first.artifact["_artifact"]["from_file"] = json!(file);
    let push = |made| Push { artifacts: vec![made], ..nothing(None) };
    keep(&world, RULE, "agents/admin");
    world.push(&agent("admin"), &push(first)).unwrap();
    world.push(&agent("writer"), &push(made("notes/weekly", Some(1), "After"))).unwrap();
    let page = world.get("notes/weekly").unwrap().fact;
    assert_eq!(page.value["_artifact"]["body"]["markdown"], "After");
    assert_eq!(page.value["_artifact"]["from_file"], json!(file));
}

/// Scenario: folder-sync: The page would leave its part
fn a_page_that_is_a_file_stays_in_its_part<S: Store>(world: World<S>) {
    keep(&world, RULE, "agents/admin");
    let push = |name: &str, path: &str| {
        let made = of_file(name, None, "Words", RULE, path);
        world.push(&agent("admin"), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
    };
    push("notes/weekly", "Notes/Weekly.md");
    push("notes/agents", "Notes/AGENTS.md");
    let before = world.last();
    // Not even the login that keeps the folder, and no person.
    for who in [ana(), agent("admin"), agent("writer")] {
        for (from, to, says) in [
            ("notes/weekly", "other/weekly", "at or below `notes`"),
            ("notes/agents", "notes/old/agents", "an order"),
        ] {
            let (writes, expected) = world.plan(from, to);
            let refused = block_on(world.team.write(&who, writes, expected)).unwrap_err().to_string();
            assert!(refused.contains(says), "{refused}");
        }
        // Nor by saying in the same write that it is no file any more.
        let (mut writes, expected) = world.plan("notes/weekly", "other/weekly");
        writes[0].fact.value["_artifact"].as_object_mut().unwrap().remove("from_file");
        assert!(block_on(world.team.write(&who, writes, expected)).is_err());
    }
    assert_eq!(world.last(), before);
    world.move_page("notes/weekly", "notes/old/weekly");
    // A rule that no person approves any more moves no file.
    world.judge(RULE, 1, Act::Refuse);
    world.move_page("notes/old/weekly", "other/weekly");
}
