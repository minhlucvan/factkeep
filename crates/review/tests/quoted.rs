//! Values from other facts in a page: shown as they are now, and written only when a person says so.

use factkeep_contract::{Cite, Key, Place};
use factkeep_review::{New, from_editor, quoted, renew, to_editor, with_new};
use serde_json::{Value, json};

const PAGE: &str = "---\nkind: note\n---\n# Prices\n\n* _Milk_ costs **1.20** euros,\n  and bread 2.10\n\n<!-- mine -->\n\n| Name | Price |\n|:--|--:|\n| Milk | 1.20 |\n| Bread | 2.10 |\n\n```\n1.20\n```\n";

fn passage(quote: &str, before: &str, after: &str) -> Cite {
    let [quote, before, after] = [quote, before, after].map(str::to_owned);
    Cite { at: Place::Passage { quote, before, after }, key: Key::parse("prices/milk").expect("it is a key") }
}

fn cell(row: &str) -> Cite {
    let at = Place::Cell { row: row.into(), column: "Price".into(), heading: Some("Prices".into()) };
    Cite { at, key: Key::parse("prices/milk").expect("it is a key") }
}

fn cites() -> Vec<Cite> {
    vec![
        passage("1.20", "costs ", " euros"),
        cell("Milk"),
        passage("bread 2.10", "1.20 euros, and ", ""),
        passage("gone", "", ""),
    ]
}

fn new(cite: usize, at: std::ops::Range<usize>, now: &str) -> New {
    New { cite, now: Some((at, now.into())) }
}

/// All words with the mark, as `stored>shown`.
fn marked(node: &Value) -> Vec<String> {
    let own = node["marks"].as_array().into_iter().flatten().filter(|mark| mark["type"] == "value");
    let own = own.map(|mark| {
        format!(
            "{}>{}",
            mark["attrs"]["stored"].as_str().unwrap_or("?"),
            node["text"].as_str().unwrap_or("?")
        )
    });
    own.chain(node["content"].as_array().into_iter().flatten().flat_map(marked)).collect()
}

/// Scenario: page-editing: A price moves below an approved page
#[test]
fn a_new_value_is_shown_with_a_mark_and_not_written() {
    let words: Vec<_> = quoted(PAGE, &cites()).into_iter().map(|words| words.unwrap_or_default()).collect();
    assert_eq!(words, ["1.20", "1.20", "bread 2.10", ""]);
    let news =
        [new(0, 0..4, "1.50"), new(1, 0..4, "1.50"), New { cite: 2, now: None }, New { cite: 3, now: None }];
    let (doc, shown) = with_new(PAGE, &cites(), &news);
    assert_eq!(shown, [0, 1, 2]);
    assert_eq!(marked(&doc), ["1.20>1.50", "bread 2.10>bread 2.10", "1.20>1.50"]);
    // A page that is opened and saved writes nothing, also if each part comes back.
    let parts = doc["content"].as_array().unwrap().iter().enumerate();
    let left: Vec<Value> = parts.map(|(was, node)| json!({"was": was, "node": node})).collect();
    assert_eq!(from_editor(PAGE, &json!(left)).unwrap(), PAGE);
    assert_eq!(with_new(PAGE, &cites(), &[]).0, to_editor(PAGE));
}

/// The first line of a box has the title and the words below it. Both can hold a value.
#[test]
fn a_new_value_stands_in_a_box_too() {
    let page = "> [!tip]- Milk costs 1.20\n> and bread 2.10\n";
    let cites = [passage("1.20", "costs ", ""), passage("2.10", "bread ", "")];
    let (doc, shown) = with_new(page, &cites, &[new(0, 0..4, "1.50"), new(1, 0..4, "2.30")]);
    assert_eq!((shown, marked(&doc)), (vec![0, 1], vec!["1.20>1.50".to_owned(), "2.10>2.30".to_owned()]));
    assert_eq!(doc["content"][0]["type"], "toggle");
    let left = json!([{"was": 0, "node": doc["content"][0]}]);
    assert_eq!(from_editor(page, &left).unwrap(), page);
    let (text, _) = renew(page, &cites, &[new(0, 0..4, "1.50")]).unwrap();
    assert_eq!(text, "> [!tip]- Milk costs 1.50\n> and bread 2.10\n");
}

/// Scenario: page-editing: Still right
#[test]
fn a_confirmed_value_changes_only_its_own_part() {
    let news = [new(0, 0..4, "1.50"), new(1, 0..4, "12.50")];
    let (text, moved) = renew(PAGE, &cites(), &news).unwrap();
    // The editor writes the line anew in its own way, and nothing else.
    let expected = PAGE.replace("_Milk_ costs **1.20**", "*Milk* costs **1.50**");
    assert_eq!(text, expected.replace("| Milk | 1.20 |", "| Milk | 12.50 |"));
    let words: Vec<_> = quoted(&text, &moved).into_iter().map(|words| words.unwrap_or_default()).collect();
    assert_eq!(words, ["1.50", "12.50", "bread 2.10", ""], "also a place that only stands beside it");
    // The name of a row that changes goes with every cell of that row.
    let name =
        Cite { at: Place::Cell { row: "Milk".into(), column: "Name".into(), heading: None }, ..cell("Milk") };
    let (text, moved) = renew(PAGE, &[name, cell("Milk")], &[new(0, 0..4, "Oat milk")]).unwrap();
    assert_eq!(quoted(&text, &moved), [Some("Oat milk".into()), Some("1.20".into())]);
}

#[test]
fn what_cannot_be_written_surely_is_not_written() {
    let all = cites();
    assert!(renew(PAGE, &all, &[New { cite: 0, now: None }]).is_none(), "nobody knows the new words");
    assert!(renew(PAGE, &all, &[new(3, 0..4, "x")]).is_none(), "the place is gone");
    assert!(renew(PAGE, &all, &[new(9, 0..4, "x")]).is_none());
    // Words that look different are not made one.
    let over = [passage("costs 1.20 euros", "", "")];
    assert!(renew(PAGE, &over, &[new(0, 0..10, "x")]).is_none());
    // Two citations of one place that say different things.
    let twice = [all[0].clone(), all[0].clone()];
    assert!(renew(PAGE, &twice, &[new(0, 0..4, "1.50"), new(1, 0..4, "1.60")]).is_none());
    assert!(renew(PAGE, &twice, &[new(0, 0..4, "1.50"), new(1, 0..4, "1.50")]).is_some());
    // What looks like Markdown in a new value is still only words.
    let (text, moved) = renew(PAGE, &all, &[new(0, 0..4, "<b>|*x*")]).unwrap();
    assert_eq!(quoted(&text, &moved)[0].as_deref(), Some("<b>|*x*"));
}
