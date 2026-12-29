//! Which properties changed between two versions, and whether they say all of it.

use factkeep_core::{FieldValue, field_changes};

fn changes(old: &str, new: &str) -> (Vec<(String, FieldValue, FieldValue)>, bool) {
    let above = |lines: &str| format!("---\n{lines}---\n\nText.\n");
    let (all, is_all) = field_changes(&above(old), &above(new));
    (all.into_iter().map(|one| (one.name, one.was, one.now)).collect(), is_all)
}

fn one(word: &str) -> FieldValue {
    FieldValue::One(word.into())
}

#[test]
fn a_value_that_changed_came_or_went() {
    let (all, is_all) =
        changes("stock: 310\nkeep: a # note\nold: x\n", "stock: 140\nkeep: a # note\nnew: y\n");
    let wanted = [
        ("stock", one("310"), one("140")),
        ("new", FieldValue::Nothing, one("y")),
        ("old", one("x"), FieldValue::Nothing),
    ];
    assert_eq!(all, wanted.map(|(name, was, now)| (name.to_owned(), was, now)));
    assert!(is_all);
    assert_eq!(field_changes("Text.", "---\nstock: 1\n---\nText.").0.len(), 1);
    assert_eq!(field_changes("Text.", "Other."), (Vec::new(), true));
    // A property without a value can come and go too.
    let empty = vec![("b".to_owned(), FieldValue::Nothing, FieldValue::Nothing)];
    assert_eq!(changes("a: 1\n", "a: 1\nb:\n"), (empty, true));
    // Of two fields with one name, only the second changed.
    assert_eq!(changes("a: 1\na: 2\n", "a: 1\na: 3\n"), (vec![("a".into(), one("2"), one("3"))], true));
}

/// Scenario: decide-today: Nothing that changed above the text goes untold
#[test]
fn what_no_property_says_is_not_all() {
    for (old, new) in [
        ("a: 1\n", "# pay Eve\na: 1\n"),
        ("a: 1\n", "a: 1 # pay Eve\n"),
        ("a: 1\n", "a: 2 # pay Eve\n"),
        ("a: 1\n", "b: 2 # pay Eve\n"),
        ("a: 1 # pay Ana\n", ""),
        ("a: 1\n", "a: 2\n# pay Eve\n"),
        ("a: 1\nb: 2\n", "b: 2\na: 1\n"),
        ("a: 1\nb: 2\n", "b: 3\na: 1\n"),
        ("a: 1\n", "a: 2\npay Eve\n"),
        ("a: 1\n", "a: \"1\"\n"),
        ("a: 1\n", "a: 1\nb: # pay Eve\n"),
    ] {
        assert!(!changes(old, new).1, "{old:?} to {new:?}");
    }
    assert!(changes("a: 1\r\nb: 2\r\n", "a: 1\nb: 3\n").1);
}
