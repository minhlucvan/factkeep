//! The file of a view as text, before and after a property got another name.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use factkeep_app::{view_from_text, view_text_now};
use factkeep_contract::{Property, ViewNames};
use factkeep_core::{ViewSource, ViewWorld, view_names};
use serde_json::{Value, json};

const TO_ORDER: &str = r#"# What Ana looks at each morning.
view = 1
title = 'What to order'

[read.low]
kind = "variety"
only = [ { property = 'Stock', test = "under", value = 100 } ]
fields = ["title", "Stock"]   # the number that counts

[[show]]
look = "table"
rows = "low"
"#;

fn stock() -> Value {
    json!({"id": "s", "name": "Stock", "field": "stock", "type": "number", "unit": "g"})
}

/// Asks something in a world with one kind that has these.
fn asked<T>(properties: &[Value], ask: impl FnOnce(&ViewWorld<'_>) -> T) -> T {
    let read = |one: &Value| serde_json::from_value(one.clone()).unwrap();
    let properties: Vec<Property> = properties.iter().map(read).collect();
    let kinds = [ViewSource { word: "variety", called: "Variety", properties: &properties }];
    ask(&ViewWorld { kinds: &kinds, places: &[], view: &|_| None })
}

fn names() -> ViewNames {
    asked(&[stock()], |world| view_names(&view_from_text("to-order", TO_ORDER, world).unwrap(), world))
}

/// Scenario: space-code: A view after a rename
#[test]
fn a_new_name_stands_in_the_file_and_nothing_else_changes() {
    let same = asked(&[stock()], |world| view_text_now(TO_ORDER, &names(), world));
    assert_eq!((same.text.as_str(), same.faults.len()), (TO_ORDER, 0));

    let mut shelf = stock();
    shelf["name"] = json!("On the shelf");
    // Another property takes the free word. The view goes on with the first one.
    let other = json!({"id": "o", "name": "Stock", "field": "other", "type": "words"});
    let now = [shelf, other];
    let got = asked(&now, |world| view_text_now(TO_ORDER, &names(), world));
    assert_eq!(got.faults, Vec::<String>::new());
    assert_eq!(
        got.text,
        TO_ORDER.replace("'Stock'", "\"On the shelf\"").replace("\"Stock\"", "\"On the shelf\"")
    );
    asked(&now, |world| assert!(view_from_text("to-order", &got.text, world).is_ok()));
}

/// Scenario: space-code: A view that needs something that is gone
#[test]
fn a_word_whose_property_is_gone_stays_and_its_line_is_told() {
    let mut gone = stock();
    gone["removed"] = json!(true);
    let other = json!({"id": "o", "name": "Stock", "field": "other", "type": "number", "unit": "g"});
    let got = asked(&[gone, other], |world| view_text_now(TO_ORDER, &names(), world));
    assert_eq!(got.text, TO_ORDER);
    assert_eq!(got.faults.len(), 2, "{:?}", got.faults);
    assert!(got.faults[0].starts_with("line 7: ") && got.faults[0].contains("Stock"), "{:?}", got.faults);
    assert!(got.faults[1].starts_with("line 8: "), "{:?}", got.faults);
}

#[test]
fn a_file_that_cannot_be_read_is_given_as_it_is() {
    let broken = TO_ORDER.replace("view = 1", "view = = 1");
    let got = asked(&[stock()], |world| view_text_now(&broken, &names(), world));
    assert_eq!(got.text, broken);
    assert!(got.faults.len() == 1 && got.faults[0].starts_with("line 2: "), "{:?}", got.faults);
}

#[test]
fn a_view_with_a_wrong_word_says_its_line() {
    let wrong = TO_ORDER.replace("fields = [\"title\", \"Stock\"]", "fields = [\"title\", \"Stok\"]");
    let faults = asked(&[stock()], |world| view_from_text("to-order", &wrong, world)).unwrap_err();
    assert!(faults.len() == 1 && faults[0].starts_with("line 8: "), "{faults:?}");
}
