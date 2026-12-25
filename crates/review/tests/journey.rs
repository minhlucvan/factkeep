//! Journey 3 from start to finish: a report is made, refused with a comment, fixed at its source by an agent that
//! sees only the store, and shown as a new version. The browser run in `verification.md` does the same by hand.

mod support;

#[path = "../examples/demo/agent.rs"]
mod agent;
#[path = "../examples/demo/world.rs"]
#[allow(dead_code, reason = "the demo uses the rest")]
mod world;

use factkeep_store_memory::MemoryStore;
use serde_json::{Value, json};
use support::{clock, open};
use world::REPORT;

#[test]
fn a_refused_number_is_fixed_at_its_source() {
    let store = MemoryStore::new(clock());
    world::fill(&store);
    let desk = open(store);
    let first = desk.see(REPORT);
    assert_eq!((&first["standing"], &first["problems"]), (&json!("waiting"), &json!([])));
    assert_eq!(first["cites"].as_array().unwrap().len(), 8);
    let chart = |view: &Value| {
        let blocks = view["blocks"].as_array().unwrap().iter();
        blocks.clone().find(|block| block["shape"] == "chart").unwrap()["points"][0].clone()
    };
    assert_eq!(chart(&first), json!(["Search", 41_200.0]));
    assert_eq!(agent::repair(&*desk.store), Vec::<String>::new());

    let at = json!({"cell": {"row": "Search", "column": "Spend", "heading": "Spend by channel"}});
    let refusal =
        json!({"key": REPORT, "version": 1, "act": "refuse", "words": "Leave out the refunds.", "at": at});
    assert_eq!(desk.post("/api/decide", refusal).status, 200);
    let done = agent::repair(&*desk.store);
    let wrote = |name: &str| done.contains(&format!("wrote {name}, version 2"));
    assert!(
        wrote("spend/search") && wrote("spend/total") && wrote(REPORT) && wrote("pages/summer"),
        "{done:?}"
    );
    assert!(!wrote("data/limits"), "it does not rest on what changed");

    let second = desk.see(REPORT);
    assert_eq!(
        (&second["version"], &second["standing"], &second["before"]),
        (&json!(2), &json!("waiting"), &json!(1))
    );
    assert_eq!((&second["moved"], &second["problems"]), (&json!([]), &json!([])));
    assert_eq!(chart(&second), json!(["Search", 39_800.0]));
    let table = second["blocks"].as_array().unwrap().iter().find(|block| block["shape"] == "table").unwrap();
    assert_eq!(table["cells"], json!([[0, 1, "41,200"], [0, 3, "25.00"]]), "and what is worked out from it");
    let comment = &second["comments"][0];
    assert_eq!((&comment["then"], &comment["now"]), (&json!("41,200"), &json!("39,800")));
    assert_eq!(second["sources"]["spend/search"]["value"], "39800");
    assert_eq!(second["sources"]["spend/search"]["rests_on"][0]["key"], "refunds/search");

    assert_eq!(desk.decide(REPORT, 2, "approve", "").status, 200);
    assert_eq!(desk.see(REPORT)["standing"], "approved");
    assert_eq!(agent::repair(&*desk.store), Vec::<String>::new(), "nothing is left to do");
}
