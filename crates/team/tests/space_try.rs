//! A folder of a space that is tried on a copy: what its rules would do, and that nothing of it is real.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, ana, block_on, key};
use factkeep_app::{SpaceNow, SpaceText};
use factkeep_contract::{CommitId, Fact, Key, Kind, Status, Store};
use factkeep_store_memory::MemoryStore;
use factkeep_team::shapes::ApproveRule;
use factkeep_team::{SpaceTried, TryAs, TrySpace, try_space};
use serde_json::{Value, json};

over_both! {
    a_new_rule_is_tried
    a_rule_that_waits_for_days
    a_page_of_a_new_kind
    what_counts_already_goes_on
    a_check_holds_in_the_copy
    a_page_that_moved_is_still_found
    a_mistake_is_said
}

const KIND: &str = "types/variety/kind.toml";
const RULES: &str = "types/variety/rules.toml";
const VIEWS: &str = "types/variety/collection.views";

const LOW: &str = r#"[[rule]]
says = "When Stock falls below 100, order again"
when = { property = "stock", becomes = "under", value = "100" }
then = { task = "Order again" }
"#;

fn fact(title: &str, body: &Value) -> Fact {
    Fact::new(json!({"_artifact": {"title": title, "body": body}}), Kind::Derived, Status::Proposed)
}

fn page(front: &str) -> Fact {
    fact("Krim", &json!({"markdown": format!("---\n{front}\n---\n\nIt grows.\n")}))
}

/// Varieties with a stock and with what rules and checks they have, and one page of them.
fn nursery<S: Store>(world: &World<S>, kind: &Value) {
    let all = json!({"format": 4, "properties": [
        {"id": "p-1", "name": "Stock", "field": "stock", "type": "number"}
    ], "kind": kind});
    world.put("types/variety", fact("Variety", &json!({"markdown": "What we grow.\n"})));
    world.put(VIEWS, fact("Views", &json!({"json": all})));
    world.put("varieties/krim", page("type: variety\nstock: 120"));
    world.later(60);
}

fn got<S: Store>(world: &World<S>) -> SpaceText {
    block_on(SpaceNow::read(&*world.store, |_| false)).unwrap().files(&SpaceText::new())
}

fn last<S: Store>(world: &World<S>) -> CommitId {
    block_on(world.store.changed(CommitId(0), 1)).unwrap().last
}

fn set(page: &str, word: &str, value: &str) -> TryAs {
    TryAs { page: key(page), word: word.into(), value: value.into() }
}

/// Tries it, and sees that the space is as it was.
fn tried<S: Store>(world: &World<S>, here: SpaceText, set: Vec<TryAs>, days: u32) -> SpaceTried {
    let before = last(world);
    let ask = TrySpace { got: got(world), here, set, days };
    let now = (world.clock)();
    let done = block_on(try_space(&*world.store, MemoryStore::new, now, &ask)).unwrap();
    assert_eq!(last(world), before, "nothing of it is in the space");
    done
}

/// Scenario: space-code: A rule in the copy
fn a_new_rule_is_tried<S: Store>(world: World<S>) {
    nursery(&world, &json!({}));
    let mut here = got(&world);
    here.insert(RULES.into(), LOW.into());
    let nothing = tried(&world, here.clone(), Vec::new(), 0);
    assert_eq!((nothing.would.len(), nothing.refused.len()), (0, 0));
    let done = tried(&world, here.clone(), vec![set("varieties/krim", "stock", "40")], 0);
    assert_eq!(done.would.len(), 1, "{done:?}");
    let would = &done.would[0];
    assert_eq!((would.title.as_str(), would.page.as_ref()), ("Order again", Some(&key("varieties/krim"))));
    assert_eq!((&would.agent, would.by_who_says_yes), (&None, false));
    // What does not fall below the limit sets off nothing.
    assert_eq!(tried(&world, here, vec![set("varieties/krim", "stock", "110")], 0).would, []);
}

/// Scenario: space-code: A rule in the copy
fn a_rule_that_waits_for_days<S: Store>(world: World<S>) {
    nursery(&world, &json!({}));
    let mut here = got(&world);
    let quiet = "[[rule]]\nsays = \"Look after what is quiet\"\nwhen = { quiet_days = 30 }\n\
                 then = { tell = \"Nobody looked\", for = \"people/ana\" }\n";
    here.insert(RULES.into(), quiet.into());
    // The page is ten days old already, and that counts in the copy too.
    world.later(10 * 24 * 60);
    assert_eq!(tried(&world, here.clone(), Vec::new(), 19).would, []);
    let done = tried(&world, here, Vec::new(), 21);
    assert_eq!(done.would.len(), 1, "{done:?}");
    assert_eq!(
        (done.would[0].title.as_str(), &done.would[0].agent),
        ("Nobody looked", &Some(key("people/ana")))
    );
}

/// Scenario: space-code: A rule in the copy
fn a_page_of_a_new_kind<S: Store>(world: World<S>) {
    nursery(&world, &json!({}));
    let mut here = got(&world);
    let kind = "title = \"Order\"\n\n[[property]]\nname = \"Amount\"\ntype = \"number\"\n";
    here.insert("types/order/kind.toml".into(), kind.into());
    here.insert("types/order/rules.toml".into(), LOW.replace("stock", "amount").replace("Stock", "Amount"));
    let new = vec![set("orders/first", "type", "order"), set("orders/first", "amount", "120")];
    assert_eq!(tried(&world, here.clone(), new.clone(), 0).would, []);
    let falls = [new, vec![set("varieties/krim", "stock", "1"), set("orders/first", "amount", "4")]].concat();
    let done = tried(&world, here, falls, 0);
    assert_eq!((done.refused.len(), done.would.len()), (0, 1), "{done:?}");
    assert_eq!(done.would[0].page, Some(key("orders/first")));
}

/// Scenario: space-code: A rule in the copy
fn what_counts_already_goes_on<S: Store>(world: World<S>) {
    let rule = json!({"id": "s-1", "words": "When Stock falls below 100, order again", "on": true, "rule": {
        "when": {"becomes": {"property": "p-1", "test": "under", "value": "100"}},
        "then": {"task": {"words": "Order again"}}}});
    nursery(&world, &json!({"does": [rule]}));
    let falls = vec![set("varieties/krim", "stock", "40")];
    assert_eq!(tried(&world, got(&world), falls.clone(), 0).would, [], "nobody said yes to it");
    // The version of a yes stands for the same words in the copy.
    let mut again = world.get(VIEWS).unwrap().fact;
    again.value["_artifact"]["title"] = json!("What varieties have");
    let saw = world.put(VIEWS, again);
    let ask = ApproveRule { key: key("types/variety"), saw, id: "s-1".into() };
    block_on(world.team.approve_rule(&ana(), &ask)).unwrap();
    world.later(1);
    let done = tried(&world, got(&world), falls, 0);
    assert_eq!(done.would.len(), 1, "{done:?}");
}

/// Scenario: space-code: A rule in the copy
fn a_check_holds_in_the_copy<S: Store>(world: World<S>) {
    nursery(&world, &json!({}));
    let mut here = got(&world);
    let check = "\n[[check]]\nsays = \"Stock is at most 500\"\nholds = \"Stock <= 500\"\n";
    here.insert(RULES.into(), format!("{LOW}{check}"));
    let done = tried(&world, here, vec![set("varieties/krim", "stock", "900")], 0);
    assert_eq!((done.would.len(), done.refused.len()), (0, 1), "{done:?}");
    assert_eq!(done.refused[0].page, key("varieties/krim"));
    assert!(done.refused[0].why.contains("Stock is at most 500"), "{done:?}");
}

/// Scenario: space-code: A rule in the copy
fn a_page_that_moved_is_still_found<S: Store>(world: World<S>) {
    nursery(&world, &json!({}));
    world.move_page("varieties/krim", "varieties/tatar");
    world.put("varieties/krim2", page("type: variety\nstock: 10"));
    let mut here = got(&world);
    here.insert(RULES.into(), LOW.into());
    let done = tried(&world, here, vec![set("varieties/krim", "stock", "40")], 0);
    let pages: Vec<Option<&Key>> = done.would.iter().map(|one| one.page.as_ref()).collect();
    assert_eq!((pages, done.left_out), (vec![Some(&key("varieties/tatar"))], 0));
}

/// Scenario: space-code: One part does not fit
fn a_mistake_is_said<S: Store>(world: World<S>) {
    nursery(&world, &json!({}));
    let mut here = got(&world);
    let text = here[KIND].replace("\"number\"", "\"numbers\"");
    here.insert(KIND.into(), text);
    let ask = TrySpace { got: got(&world), here, set: Vec::new(), days: 0 };
    let now = (world.clock)();
    let refused = block_on(try_space(&*world.store, MemoryStore::new, now, &ask)).unwrap_err();
    assert!(refused.to_string().contains("types/variety/kind.toml, line "), "{refused}");
}
