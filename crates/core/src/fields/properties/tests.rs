use factkeep_contract::Choice;

use super::*;
use crate::fields;

fn stock() -> Property {
    Property {
        id: "p-7k3m".into(),
        name: Some("Stock left".into()),
        field: "stock_g".into(),
        was: vec!["stock".into()],
        ..Property::default()
    }
}

fn page(front: &str) -> Vec<Field> {
    fields(&format!("---\n{front}\n---\nText\n"))
}

/// Scenario: properties: The word in the files changes too
#[test]
fn an_older_word_is_the_same_property() {
    for front in ["stock_g: 5", "kind: green\nstock: 5"] {
        assert_eq!(said_of(&stock(), &page(front)), Said::Held(&FieldValue::One("5".into())), "{front}");
    }
    assert_eq!(said_of(&stock(), &page("Stock left: 5")), Said::Missing, "a name is no word in the pages");
}

/// Scenario: properties: Three pages without a value
#[test]
fn missing_is_not_empty() {
    assert_eq!(said_of(&stock(), &page("kind: green")), Said::Missing);
    assert_eq!(said_of(&stock(), &[]), Said::Missing);
    for empty in
        ["stock_g:", "stock_g: null", "stock_g: ~", "stock_g: \"\"", "stock_g: ' '", "stock_g: []", "stock:"]
    {
        assert_eq!(said_of(&stock(), &page(empty)), Said::Empty, "{empty}");
    }
    assert!(matches!(said_of(&stock(), &page("stock_g: 0")), Said::Held(_)), "nothing is not zero");
}

/// Scenario: properties: A page has both words
#[test]
fn two_words_that_differ_are_both_told() {
    let both = page("stock: 5\nkind: green\nstock_g: 7");
    let Said::Both(found) = said_of(&stock(), &both) else { panic!("both stand there") };
    assert_eq!(found.iter().map(|one| one.name.as_str()).collect::<Vec<_>>(), ["stock", "stock_g"]);
    assert!(
        matches!(said_of(&stock(), &page("stock:\nstock_g: 7")), Said::Both(_)),
        "empty on purpose is a word too"
    );
    assert_eq!(said_of(&stock(), &page("stock: 7\nstock_g: 7")), Said::Held(&FieldValue::One("7".into())));
    assert_eq!(said_of(&stock(), &page("stock:\nstock_g: \"\"")), Said::Empty);
}

/// Scenario: properties: Words become numbers
#[test]
fn a_value_fits_its_type_or_not() {
    let choice = |word: &str, was: &[&str], removed| Choice {
        id: word.to_lowercase(),
        word: word.into(),
        was: was.iter().map(|&was| was.into()).collect(),
        removed,
    };
    let choices =
        vec![choice("Open", &[], false), choice("Finished", &["Done"], false), choice("Old", &[], true)];
    let with_choices = Property { choices, ..stock() };
    let cases: [(FieldKind, &[&str], &[&str]); 11] = [
        (FieldKind::Words, &["about 5", "[a, b]"], &["{a: b}"]),
        (FieldKind::Number, &["12", "-0.5"], &["about 5", "[1, 2]", "1e5", "NaN"]),
        (FieldKind::Date, &["2026-02-06"], &["soon", "2026-13-01", "[2026-02-06]"]),
        (FieldKind::DateTime, &["2026-02-06 14:30", "2026-02-06"], &["14:30"]),
        (FieldKind::Check, &["true", "false"], &["yes", "1"]),
        (FieldKind::Choice, &["Open", "Finished", "Done"], &["Doen", "open", "Old", "[Open]"]),
        (FieldKind::Status, &["Open"], &["Doen"]),
        (FieldKind::Many, &["Open", "[Open, Done]"], &["[Open, Doen]"]),
        (FieldKind::Page, &["\"[[people/ana]]\"", "[\"[[a]]\", \"[[b]]\"]"], &["ana"]),
        (FieldKind::Who, &["people/ana", "\"[[agents/writer]]\""], &["Ana", "\"people/\""]),
        (FieldKind::File, &["bills/may.pdf"], &["{a: b}"]),
    ];
    for (kind, good, bad) in cases {
        for (value, wanted) in
            good.iter().map(|value| (value, true)).chain(bad.iter().map(|value| (value, false)))
        {
            let page = page(&format!("stock: {value}"));
            assert_eq!(fits(&with_choices, kind, &page[0].held), wanted, "{kind:?} {value}");
        }
    }
    assert!(
        fits(&stock(), FieldKind::Choice, &FieldValue::One("New".into())),
        "nobody said what there is to choose"
    );
    assert!(fits(&stock(), FieldKind::Number, &FieldValue::Nothing), "nothing is no wrong value");
}
