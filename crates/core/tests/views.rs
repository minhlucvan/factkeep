//! The app asks in the browser which parts of a view are gone. It must say the same as we do, so both read these cases.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use factkeep_contract::{Collection, Property, SavedView};
use factkeep_core::{Gone, gone, without};
use serde_json::{Map, Value, json};

const CASES: &str = include_str!("../../../web/views/cases.json");

fn told(gone: &Gone) -> Value {
    let named = |mut told: Value, name: &Option<String>| {
        if let Some(name) = name {
            told["name"] = json!(name);
        }
        told
    };
    match gone {
        Gone::Property { id, name } => named(json!({"is": "property", "id": id}), name),
        Gone::Choice { id, property, name } => {
            named(json!({"is": "choice", "id": id, "property": property}), name)
        }
        Gone::Double { id, names } => json!({"is": "double", "id": id, "names": names}),
    }
}

/// Scenario: web-client: A view asks for something that is gone
#[test]
fn the_browser_and_we_say_the_same_about_a_view() {
    let cases: Map<String, Value> = serde_json::from_str(CASES).unwrap();
    let properties: Vec<Property> = serde_json::from_value(cases["properties"].clone()).unwrap();
    for case in cases["views"].as_array().unwrap() {
        let view: SavedView = serde_json::from_value(case["view"].clone()).unwrap();
        let found = gone(&view, &properties);
        assert_eq!(json!(found.iter().map(told).collect::<Vec<_>>()), case["gone"], "{}", case["what"]);
        let left = case.get("without").unwrap_or(&case["view"]);
        let left: SavedView = serde_json::from_value(left.clone()).unwrap();
        assert_eq!(without(&view, &found), left, "{}", case["what"]);
        let all = Collection { views: vec![view], ..Collection::default() };
        assert_eq!(all.problem(), None, "{}", case["what"]);
    }
    assert_eq!((Collection::MOST_ASKED, Collection::MOST_LEVELS), (50, 4), "web/views/view.ts has them too");
}
