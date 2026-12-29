//! Comparing two versions.

mod files;

use factkeep_office::{Difference, Reading, Value, change, compare, read};
use files::{document, sales, set};

/// The places that are not the same, and how many are.
fn differences(old: &Reading, new: &Reading) -> (usize, Vec<String>) {
    let mut same = 0;
    let mut others = Vec::new();
    for difference in compare(&old.text, &new.text) {
        match difference {
            Difference::Same { old, new } => {
                assert_eq!(old.content, new.content);
                same += 1;
            }
            Difference::Changed { old, new } => {
                others.push(format!("{} -> {}: {}", old.place, new.place, new.content))
            }
            Difference::Added(new) => others.push(format!("+ {}: {}", new.place, new.content)),
            Difference::Gone(old) => others.push(format!("- {}: {}", old.place, old.content)),
        }
    }
    (same, others)
}

fn text(paragraphs: &[&str]) -> Reading {
    let body: String =
        paragraphs.iter().map(|text| format!("<w:p><w:r><w:t>{text}</w:t></w:r></w:p>")).collect();
    read(&document(&body).pack()).expect("a document")
}

/// Scenario: office-files: One cell changed
#[test]
fn one_cell_changed() {
    let old = sales().replaced("xl/worksheets/sheet2.xml", "<f>\"Sum \"&amp;May!B12</f>", "");
    let new = change(&old.pack(), &[set("May", "B7", Value::Number(443.0))]).unwrap().bytes;
    let found = differences(&read(&old.pack()).unwrap(), &read(&new).unwrap());
    let expected = ["May!B7 -> May!B7: 443", "May!B12 -> May!B12: =SUM(B2:B11) → not calculated"];
    assert_eq!(found, (7, expected.map(String::from).to_vec()));
}

#[test]
fn cells_come_and_go() {
    let old = sales();
    let edits = [set("May", "B7", Value::Empty), set("May", "C1", Value::Number(5.0))];
    let new = change(&old.pack(), &edits).unwrap().bytes;
    let (_, found) = differences(&read(&old.pack()).unwrap(), &read(&new).unwrap());
    assert!(found.contains(&"- May!B7: 440".into()) && found.contains(&"+ May!C1: 5".into()), "{found:?}");
}

/// Scenario: office-files: A paragraph was put in
#[test]
fn a_paragraph_was_put_in() {
    let old = text(&["Plan", "Order 40 boxes of milk", "Thanks", "Thanks"]);
    let new = text(&["Hello all", "Plan", "Order 55 boxes of milk", "Thanks", "Thanks"]);
    let expected = ["+ paragraph 1: Hello all", "paragraph 2 -> paragraph 3: Order 55 boxes of milk"];
    assert_eq!(differences(&old, &new), (3, expected.map(String::from).to_vec()));
}

#[test]
fn a_paragraph_that_moved_is_the_same() {
    let (old, new) = (text(&["one", "two", "three"]), text(&["three", "one", "two"]));
    assert_eq!(differences(&old, &new), (3, vec![]));
}

/// Scenario: office-files: A sentence was replaced by another
#[test]
fn a_sentence_was_replaced() {
    let old = text(&["Plan", "Order 40 boxes of milk", "Thanks"]);
    let new = text(&["Plan", "Nobody works on Sunday", "Thanks"]);
    let expected = ["+ paragraph 2: Nobody works on Sunday", "- paragraph 2: Order 40 boxes of milk"];
    assert_eq!(differences(&old, &new), (2, expected.map(String::from).to_vec()));
}

/// Many changed paragraphs in one place must not take forever.
#[test]
fn a_long_text_that_is_all_new_is_quick() {
    let many = |word: &str| (0..20_000).map(|at| format!("{word} {at}")).collect::<Vec<_>>();
    let (old, new) = (many("old"), many("new"));
    let of = |all: &[String]| text(&all.iter().map(String::as_str).collect::<Vec<_>>());
    let (same, others) = differences(&of(&old), &of(&new));
    assert_eq!((same, others.len()), (0, 20_000));
}
