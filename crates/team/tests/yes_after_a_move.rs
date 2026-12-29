//! What becomes of a yes when the thing that has it gets another address: it goes along, or the people who may say yes are
//! told that it waits for a new one. Silence is wrong.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;

use common::{World, agent, ana, block_on, folder, kept, key, made, mandate, nothing, who};
use factkeep_contract::{Act, Fact, Folder, Key, Kind, Status, Store};
use factkeep_team::Team;
use factkeep_team::shapes::{Made, Push, Query, Role, Start, TriggerAsk};
use serde_json::{Value, json};

over_both! {
    an_ordinary_page
    a_page_of_the_handbook
    a_mandate
    a_playbook
    a_plugin
    a_trigger_of_a_plugin
    an_agent_with_its_handbook
    the_rule_of_a_folder
}

fn with_files<S: Store>(world: World<S>) -> World<S> {
    let team = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock))
        .with_files(|_, _| Ok(()))
        .with_reader(kept);
    World { team, ..world }
}

fn approved<S: Store>(world: &World<S>, name: &str, artifact: Value) {
    let push = Push { artifacts: vec![Made { key: key(name), saw: None, artifact }], ..nothing(None) };
    world.push(&agent("maker"), &push).unwrap();
    world.judge(name, 1, Act::Approve);
    assert_eq!(waits(world), [] as [Key; 0], "nothing waits before the move");
}

/// What the people who may approve are told.
fn waits<S: Store>(world: &World<S>) -> Vec<Key> {
    let all = block_on(world.team.waits_for_people()).unwrap();
    all.artifacts.into_iter().chain(all.facts).map(|one| one.key).collect()
}

fn an_ordinary_page<S: Store>(world: World<S>) {
    approved(&world, "teas/ash", made("x", None, "One.").artifact);
    world.move_page("teas/ash", "teas/elm");
    let stands = block_on(world.team.how_things_stand(&ana(), &[key("teas/elm")])).unwrap();
    let stands = format!("{:?}", stands.things[&key("teas/elm")].stands);
    assert_eq!((stands.as_str(), waits(&world)), ("Approved", vec![]));
}

fn a_page_of_the_handbook<S: Store>(world: World<S>) {
    approved(&world, "handbook/prices", made("x", None, "One.").artifact);
    world.move_page("handbook/prices", "handbook/money");
    let stands = block_on(world.team.how_things_stand(&ana(), &[key("handbook/money")])).unwrap();
    let stands = format!("{:?}", stands.things[&key("handbook/money")].stands);
    assert_eq!((stands.as_str(), waits(&world)), ("Waits", vec![key("handbook/money")]));
}

fn a_mandate<S: Store>(world: World<S>) {
    let terms = json!({"covers": {"from": ["agents"]}, "until": "2026-06-30", "sample": 0});
    approved(&world, "mandates/tea", mandate(&terms));
    let put = |name: &str| {
        let fact = Fact::new(4, Kind::Asserted, Status::Proposed);
        let writes = vec![factkeep_contract::Write::new(key(name), fact)];
        let expected = vec![factkeep_contract::Expected { key: key(name), version: None }];
        block_on(world.team.write(&agent("writer"), writes, expected)).unwrap();
        world.get(&format!("sys/reviews/{name}/ruling")).is_some()
    };
    assert!(put("shop/a"));
    world.move_page("mandates/tea", "mandates/leaves");
    let counts = put("shop/b");
    assert!(counts || waits(&world).contains(&key("mandates/leaves")));
}

const STEPS: &str = r#"
title = "Write a text"
when = "Always"
owner = "people/ana"

[works_on]
offer = "The text"

[[steps]]
name = "write"
title = "Write"
done_when = "It is there"
gives = ["offer"]
"#;

fn a_playbook<S: Store>(world: World<S>) {
    let world = with_files(world);
    approved(&world, "sales/playbooks/write", folder("Write", &[("playbook.toml", STEPS)]));
    let start = |name: &str, page: &str| {
        let works_on = [("offer".to_owned(), key(page))].into();
        let start = Start { playbook: key(name), scope: key("sales"), works_on, why: String::new() };
        block_on(world.team.start(&ana(), &start)).map(drop).map_err(|why| why.to_string())
    };
    start("write", "sales/one").unwrap();
    world.move_page("sales/playbooks/write", "sales/playbooks/text");
    let counts = start("text", "sales/two");
    assert!(counts.is_ok() || waits(&world).contains(&key("sales/playbooks/text")));
}

const PLUGIN: &str = r#"
name = "sales"
version = "0.1.0"
protocol = 1

[tools.lines]
about = "The sales of a month"
run = ["python3", "lines.py"]
"#;
const TRIGGER: &str = r#"
[triggers.price-moved]
on = "changed"
scope = "shop/prices"
ask = "lines"
question = "What does the new price mean?"
"#;

fn a_plugin<S: Store>(world: World<S>) {
    let world = with_files(world);
    approved(
        &world,
        "shop/plugins/sales",
        folder("Sales", &[("plugin.toml", PLUGIN), ("lines.py", "print()")]),
    );
    let ask = |at: &str| {
        let ask = Query { tool: key(&format!("{at}/lines")), question: "What?".into(), event: None };
        block_on(world.team.query(&ana(), &ask)).map(drop).map_err(|why| why.to_string())
    };
    ask("shop/plugins/sales").unwrap();
    world.move_page("shop/plugins/sales", "office/plugins/sales");
    let counts = ask("office/plugins/sales");
    assert!(counts.is_ok() || waits(&world).contains(&key("office/plugins/sales")));
}

fn a_trigger_of_a_plugin<S: Store>(world: World<S>) {
    let world = with_files(world);
    let toml = format!("{PLUGIN}{TRIGGER}");
    approved(
        &world,
        "shop/plugins/sales",
        folder("Sales", &[("plugin.toml", &toml), ("lines.py", "print()")]),
    );
    let fire = |at: &str| {
        let files = factkeep_team::folder_of(&world.get(at).unwrap().fact.value).unwrap();
        let ask = TriggerAsk { bundles: [(key(at), factkeep_team::fingerprint(&files))].into() };
        block_on(world.team.trigger(&agent("runner"), &ask)).unwrap()
    };
    let price =
        |value: u32| world.put("shop/prices/tea", Fact::new(value, Kind::Observed, Status::Supported));
    price(4);
    fire("shop/plugins/sales");
    price(5);
    assert_eq!(fire("shop/plugins/sales").asked.len(), 1);
    world.move_page("shop/plugins/sales", "plugins/sales");
    price(6);
    let silent = fire("plugins/sales");
    assert!(silent.asked.len() == 1 || !silent.quiet.is_empty() && !waits(&world).is_empty());
    // After the new yes it goes on, and says nothing about the time before.
    world.judge("plugins/sales", 1, Act::Approve);
    let after = fire("plugins/sales");
    price(7);
    let later = fire("plugins/sales");
    assert_eq!((after.asked.len(), later.asked.len()), (0, 1));
}

fn an_agent_with_its_handbook<S: Store>(world: World<S>) {
    approved(&world, "agents/reader", made("x", None, "# reader\n\n## Role\n\nReads.").artifact);
    let works_as = |name: &str| block_on(world.team.inbox(&agent(name))).unwrap().agent;
    assert_eq!(works_as("reader"), Some(common::at("agents/reader", 1)));
    world.move_page("agents/reader", "agents/teller");
    let now = works_as("teller");
    assert!(now.is_some() || waits(&world).contains(&key("agents/teller")));
}

/// It cannot move at all, and nothing of it is lost.
fn the_rule_of_a_folder<S: Store>(world: World<S>) {
    let from = format!("{}/notes", Folder::SCOPE);
    let rule = Fact::new(json!({"x": 1}), Kind::Asserted, Status::Supported);
    let to = format!("{}/other", Folder::SCOPE);
    let writes = vec![factkeep_contract::Write::new(key(&to), rule).moved_from(key(&from))];
    let refused = block_on(world.team.write(&who("people/ana", Role::Approve, "page"), writes, Vec::new()));
    assert!(refused.unwrap_err().to_string().contains("nothing moves from there"));
}
