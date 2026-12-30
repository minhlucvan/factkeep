#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use serde_json::{Value, json};

use super::*;
use crate::fields::fields;

/// Larkmoor Seeds: a grower has varieties, and a variety has batches.
fn kinds() -> Vec<(Key, Vec<Property>)> {
    let read = |name: &str, has: Value| (key(name), serde_json::from_value(has).unwrap());
    let from = |kind: &str, through: &str, how: &str, field: &str| json!({"kind": {"key": kind}, "through": through, "how": how, "field": field});
    let mut good = from("types/batch", "v", "sum", "w");
    good["only"] = json!({"property": "s", "test": "is", "value": "good"});
    vec![
        read(
            "types/batch",
            json!([
                {"id": "w", "name": "Weight", "field": "weight", "type": "number", "unit": "g"},
                {"id": "v", "name": "Variety", "field": "variety", "type": "page", "to": {"key": "types/variety"}},
                {"id": "s", "name": "State", "field": "state", "was": ["status"], "type": "words"},
                {"id": "t", "name": "Third", "field": "third", "type": "number", "unit": "g", "formula": "{w} / 3"},
            ]),
        ),
        read(
            "types/variety",
            json!([
                {"id": "k", "name": "Kept", "field": "kept", "type": "number", "unit": "g",
                 "from": from("types/batch", "v", "sum", "w")},
                {"id": "o", "name": "Good ones", "field": "good", "type": "number", "unit": "g", "from": good},
                {"id": "h", "name": "Thirds", "field": "thirds", "type": "number", "unit": "g",
                 "from": from("types/batch", "v", "sum", "t")},
                {"id": "n", "name": "Batches", "field": "batches", "type": "number",
                 "from": {"kind": {"key": "types/batch"}, "through": "v", "how": "count"}},
                {"id": "l", "name": "Left", "field": "left", "type": "number", "unit": "g", "formula": "{k} - 10"},
                {"id": "g", "name": "Grower", "field": "grower", "type": "page", "to": {"key": "types/grower"}},
            ]),
        ),
        read(
            "types/grower",
            json!([
                {"id": "a", "name": "All", "field": "all", "type": "number", "unit": "g",
                 "from": from("types/variety", "g", "sum", "l")},
            ]),
        ),
    ]
}

fn key(name: &str) -> Key {
    Key::parse(name).unwrap()
}

/// The pages of this space, and which of them Ben may not read.
fn space() -> Vec<(&'static str, &'static str, &'static str, bool)> {
    vec![
        ("growers/ito", "types/grower", "note: 1", false),
        ("seeds/kale", "types/variety", "grower: growers/ito\nkept: 5000", false),
        ("seeds/leek", "types/variety", "grower: growers/ito", false),
        ("batches/one", "types/batch", "variety: seeds/kale\nweight: 100\nstate: good", false),
        ("batches/two", "types/batch", "variety: seeds/kale\nweight: 50\nstate: bad", false),
        ("batches/three", "types/batch", "variety: seeds/kale", false),
        // With a weight, without one, one that nobody can read, one with a fraction without an end, and one of which nobody
        // knows whether it is a good one.
        ("secret/four", "types/batch", "variety: seeds/kale\nweight: 300\nstate: good", true),
        ("secret/five", "types/batch", "variety: seeds/kale", true),
        ("secret/six", "types/batch", "variety: seeds/leek\nweight: heavy", true),
        ("secret/seven", "types/batch", "variety: seeds/leek\nweight: 1\nstate: good\nstatus: bad", true),
        // Two sums below: its batch is hidden too.
        ("secret/pea", "types/variety", "grower: growers/ito", true),
        ("secret/eight", "types/batch", "variety: secret/pea\nweight: 7", true),
    ]
}

type Values = BTreeMap<Key, BTreeMap<String, Worked>>;

/// All values that this reader gets. `was` says whether the hidden pages are in the space at all.
fn read(may_read: &dyn Fn(bool) -> bool, was: bool) -> BTreeMap<Key, Values> {
    let kinds = kinds();
    let kinds: Vec<KindOf<'_>> =
        kinds.iter().map(|(key, properties)| KindOf { key, called: "It", properties, checks: &[] }).collect();
    let there = space().into_iter().filter(|(.., hidden)| (was || !hidden) && may_read(*hidden));
    let there: Vec<(Key, Key, Vec<Field>)> = there
        .map(|(at, kind, text, _)| (key(at), key(kind), fields(&format!("---\n{text}\n---\n"))))
        .collect();
    let pages: Vec<KindPage<'_>> =
        there.iter().map(|(key, kind, fields)| KindPage { key, kind, fields }).collect();
    let leads = |_: &Key, word: &str| there.iter().map(|(at, ..)| at).find(|at| at.as_str() == word).cloned();
    let of = |one: &KindOf<'_>| (one.key.clone(), worked_values(one.key, &kinds, &pages, &leads));
    kinds.iter().map(of).collect()
}

fn ana(_: bool) -> bool {
    true
}

fn ben(is_hidden: bool) -> bool {
    !is_hidden
}

/// A value as people read it, with what it left out.
fn says(all: &BTreeMap<Key, Values>, kind: &str, page: &str, id: &str) -> String {
    let worked = &all[&key(kind)][&key(page)][id];
    let value = match &worked.value {
        Ok(got) => got.to_string(),
        Err(lacks) => lacks.iter().map(ToString::to_string).collect::<Vec<_>>().join(", "),
    };
    let left =
        worked.partly.iter().map(|(name, out)| format!(" without {name} {}+{}", out.empty, out.unread));
    format!("{value}{}{}", left.collect::<String>(), if worked.rounded { " rounded" } else { "" })
}

/// Scenario: computed-values: Over a relation
/// Scenario: computed-values: A sum of sums
/// Scenario: computed-values: The pages that a sum left out
#[test]
fn a_sum_counts_the_pages_that_lead_here() {
    let all = read(&ana, true);
    let kale = |id: &str| says(&all, "types/variety", "seeds/kale", id);
    assert_eq!(kale("k"), "450 without Weight 2+0", "what the page itself says of it does not count");
    assert_eq!(kale("l"), "440 without Weight 2+0");
    assert_eq!(kale("n"), "5");
    assert_eq!(kale("o"), "400");
    assert!(kale("h").ends_with("without Third 2+0 rounded"), "{}", kale("h"));
    let leek = |id: &str| says(&all, "types/variety", "seeds/leek", id);
    assert_eq!(leek("k"), "1 without Weight 0+1");
    assert_eq!(leek("o"), "0 without State 0+1", "nobody knows whether it is a good one");
    assert_eq!(says(&all, "types/variety", "secret/pea", "k"), "7");
    // 440 of Kale, -9 of Leek and -3 of the pea.
    assert_eq!(says(&all, "types/grower", "growers/ito", "a"), "428 without Weight 2+1");
}

/// Scenario: computed-values: Two readers with different rights
#[test]
fn two_readers_get_their_own_values_in_both_orders() {
    let of_ben = [
        ("types/variety", "seeds/kale", "k", "150 without Weight 1+0"),
        ("types/variety", "seeds/leek", "k", "0"),
        ("types/grower", "growers/ito", "a", "130 without Weight 1+0"),
    ];
    for order in [[true, false], [false, true]] {
        for is_ana in order {
            let all = if is_ana { read(&ana, true) } else { read(&ben, true) };
            for (kind, page, id, wanted) in of_ben {
                assert_eq!(says(&all, kind, page, id) == wanted, !is_ana, "{page} {id}");
            }
        }
    }
}

/// Scenario: computed-values: The same answer without the hidden pages
#[test]
fn nothing_differs_because_of_a_page_that_is_hidden() {
    let never_was = read(&ben, false);
    assert_eq!(read(&ben, true), never_was);
    drop(read(&ana, true));
    assert_eq!(read(&ben, true), never_was);
}

/// Scenario: computed-values: A right is taken away
#[test]
fn a_right_that_is_gone_counts_at_once() {
    let may = std::cell::Cell::new(true);
    let reads = |hidden: bool| may.get() || !hidden;
    let kept = || says(&read(&reads, true), "types/variety", "seeds/kale", "k");
    assert_eq!(kept(), "450 without Weight 2+0");
    may.set(false);
    assert_eq!(kept(), "150 without Weight 1+0");
}

/// Scenario: computed-values: A circle
#[test]
fn a_circle_through_two_kinds_ends() {
    let (one, two) = (key("types/one"), key("types/two"));
    let sum = |of: &Key| -> Vec<Property> {
        serde_json::from_value(json!([
            {"id": "to", "name": "To", "field": "to", "type": "page"},
            {"id": "x", "name": "Total", "field": "total", "type": "number",
             "from": {"kind": {"key": of}, "through": "to", "how": "sum", "field": "x"}},
        ]))
        .unwrap()
    };
    let (has_one, has_two) = (sum(&two), sum(&one));
    let kinds = [
        KindOf { key: &one, called: "One", properties: &has_one, checks: &[] },
        KindOf { key: &two, called: "Two", properties: &has_two, checks: &[] },
    ];
    let (a, b) = (key("a"), key("b"));
    let (to_b, to_a) = (fields("---\nto: b\n---\n"), fields("---\nto: a\n---\n"));
    let pages =
        [KindPage { key: &a, kind: &one, fields: &to_b }, KindPage { key: &b, kind: &two, fields: &to_a }];
    let all = worked_values(&one, &kinds, &pages, &|_, word| Key::parse(word).ok());
    assert!(all[&a]["x"].value.is_err(), "{all:?}");
}
