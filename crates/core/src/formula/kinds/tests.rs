use serde_json::{Value, json};

use super::*;

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn all(properties: Value) -> Vec<Property> {
    serde_json::from_value(properties).unwrap()
}

fn batches() -> Vec<Property> {
    all(json!([
        {"id": "b-1", "name": "Variety", "field": "variety", "type": "page", "to": {"key": "types/variety"}},
        {"id": "b-2", "name": "Weight", "field": "weight", "type": "number", "unit": "g"},
        {"id": "b-3", "name": "State", "field": "state", "type": "status", "choices": [{"id": "1", "word": "Sent"}]},
        {"id": "b-4", "name": "Made on", "field": "made", "type": "date"},
        {"id": "b-5", "name": "Other", "field": "other", "type": "page", "to": {"key": "types/grower"}},
    ]))
}

fn kept(more: Value) -> Value {
    let mut from = json!({"kind": {"key": "types/batch"}, "through": "b-1", "how": "sum", "field": "b-2"});
    for (word, value) in more.as_object().unwrap() {
        from[word] = value.clone();
    }
    from
}

fn varieties(more: &[Value]) -> Vec<Property> {
    let mut has = vec![
        json!({"id": "v-1", "name": "Stock", "field": "stock", "type": "number", "unit": "g"}),
        json!({"id": "v-2", "name": "Germination", "field": "germination", "type": "number", "unit": "%"}),
        json!({"id": "v-3", "name": "Next visit", "field": "visit", "type": "date"}),
    ];
    has.extend_from_slice(more);
    all(json!(has))
}

fn check(holds: &str) -> KindCheck {
    KindCheck { id: "c-1".into(), words: "It is right.".into(), holds: holds.into() }
}

/// What a Variety is with these properties and this check, beside the batches.
fn variety(more: &[Value], holds: &str, batches: &[Property]) -> Result<Settled, String> {
    let (variety, batch) = (key("types/variety"), key("types/batch"));
    let checks = [check(holds)];
    let kind = KindOf {
        key: &variety,
        called: "Variety",
        properties: &varieties(more),
        checks: if holds.is_empty() { &[] } else { &checks },
    };
    let batch = KindOf { key: &batch, called: "Batch", properties: batches, checks: &[] };
    settled(kind, &[batch])
}

/// Scenario: computed-values: A formula
#[test]
fn a_kind_is_stored_with_ids_kinds_and_units() {
    // The first one needs the second, and that one the third.
    let has = [
        json!({"id": "v-4", "name": "Rich", "field": "rich", "formula": "Good > 100"}),
        json!({"id": "v-5", "name": "Good", "field": "good", "formula": "(Stock + Kept) * Germination / 100"}),
        json!({"id": "v-6", "name": "Kept", "field": "kept", "from": kept(json!({}))}),
        json!({"id": "v-7", "name": "Last", "field": "last", "from": kept(json!({"how": "largest", "field": "b-4"}))}),
        json!({"id": "v-8", "name": "Sent", "field": "sent", "from":
            {"kind": {"key": "types/batch"}, "through": "b-1", "how": "count",
             "only": {"property": "b-3", "test": "is", "value": "Sent"}}}),
    ];
    let settled = variety(&has, "Stock >= 0 or Next visit > 2026-01-01", &batches()).unwrap();
    let said: Vec<_> = settled.properties[3..]
        .iter()
        .map(|one| (one.kind.unwrap().word(), one.unit.as_deref(), one.formula.as_deref()))
        .collect();
    assert_eq!(
        said,
        [
            ("check", None, Some("{v-5} > 100")),
            ("number", Some("g"), Some("({v-1} + {v-6}) * {v-2} / 100")),
            ("number", Some("g"), None),
            ("date", None, None),
            ("number", None, None),
        ]
    );
    assert_eq!(settled.checks[0].holds, "{v-1} >= 0 or {v-3} > 2026-01-01");
    // What was stored is stored the same again.
    let (variety, batch, batches) = (key("types/variety"), key("types/batch"), batches());
    let again =
        KindOf { key: &variety, called: "Variety", properties: &settled.properties, checks: &settled.checks };
    let batch = KindOf { key: &batch, called: "Batch", properties: &batches, checks: &[] };
    assert_eq!(super::settled(again, &[batch]).unwrap(), settled);
}

/// Scenario: computed-values: A formula that cannot be
#[test]
fn what_a_kind_cannot_have_says_which_and_why() {
    let formula = |text: &str| json!({"id": "v-4", "name": "Good", "field": "good", "formula": text});
    let from = |more: Value| json!({"id": "v-4", "name": "Kept", "field": "kept", "from": kept(more)});
    let in_kg = |mut one: Value| {
        one["unit"] = json!("kg");
        one
    };
    let ask = |ask: Value| from(json!({"only": ask}));
    for (has, says) in [
        (formula("Stok * 2"), ["Good", "“Stok”"]),
        (in_kg(formula("Stock * 2")), ["Good", "in g, and not in kg"]),
        (in_kg(formula("Next visit + 2")), ["Good", "only a number has a unit"]),
        (in_kg(from(json!({}))), ["Kept", "g, and not in kg"]),
        (from(json!({"kind": {"key": "types/nothing"}})), ["Kept", "types/nothing"]),
        (from(json!({"through": "b-9"})), ["Kept", "b-9"]),
        (from(json!({"through": "b-2"})), ["Weight", "leads to no page"]),
        (from(json!({"through": "b-5"})), ["Other", "another kind"]),
        (from(json!({"field": "b-9"})), ["Kept", "b-9"]),
        (from(json!({"field": "b-4"})), ["Made on", "no number"]),
        (from(json!({"field": "b-3", "how": "largest"})), ["State", "no number and no day"]),
        (ask(json!({"property": "b-9", "test": "filled"})), ["Kept", "b-9"]),
        (ask(json!({"property": "b-3", "test": "is", "value": "Lost"})), ["Kept", "“Lost”"]),
        (ask(json!({"all": [{"property": "b-2", "test": "over", "value": "much"}]})), ["Kept", "“much”"]),
    ] {
        let why = variety(&[has.clone()], "", &batches()).err().unwrap_or_else(|| panic!("{has} was taken"));
        assert!(says.iter().all(|word| why.contains(word)), "{has}: {why}");
    }
}

/// Scenario: computed-values: A circle
#[test]
fn a_circle_is_found_also_through_other_pages() {
    let formula = |id: &str, name: &str, text: &str| json!({"id": id, "name": name, "field": name.to_lowercase(), "type": "number", "formula": text});
    let why =
        variety(&[formula("v-4", "Good", "Left + 1"), formula("v-5", "Left", "Good * 2")], "", &batches())
            .unwrap_err();
    assert!(why.contains("Good needs Left") && why.contains("Left needs Good"), "{why}");

    // A Total that adds up the Total of the pages below it.
    let project = key("types/project");
    let has = |field: &str| {
        all(json!([
            {"id": "a", "name": "Parent", "field": "parent", "type": "page", "to": {"key": "types/project"}},
            {"id": "b", "name": "Cost", "field": "cost", "type": "number"},
            {"id": "c", "name": "Total", "field": "total", "type": "number", "formula": "Cost + Parts"},
            {"id": "d", "name": "Parts", "field": "parts", "from":
                {"kind": {"key": "types/project"}, "through": "a", "how": "sum", "field": field}},
        ]))
    };
    let settle = |properties: &[Property]| {
        settled(KindOf { key: &project, called: "Project", properties, checks: &[] }, &[])
    };
    assert!(settle(&has("b")).is_ok(), "a sum of what stands on the pages below is no circle");
    for field in ["c", "d"] {
        let why = settle(&has(field)).unwrap_err();
        assert!(why.contains("Parts needs") && why.contains("circle"), "{why}");
    }

    // Through two kinds: a batch is worked out from a sum of the variety, and that sum from the batch.
    let mut batches = batches();
    batches.extend(all(json!([
        {"id": "b-6", "name": "Share", "field": "share", "type": "number", "unit": "g", "formula": "{b-2} + {b-7}"},
        {"id": "b-7", "name": "All kept", "field": "all_kept", "type": "number", "unit": "g", "from":
            {"kind": {"key": "types/variety"}, "through": "v-8", "how": "sum", "field": "v-6"}},
    ])));
    let has = [
        json!({"id": "v-6", "name": "Kept", "field": "kept", "from": kept(json!({"field": "b-6"}))}),
        json!({"id": "v-8", "name": "Batch", "field": "batch", "type": "page", "to": {"key": "types/batch"}}),
    ];
    let why = variety(&has, "", &batches).unwrap_err();
    assert!(why.contains("Share of Batch") && why.contains("circle"), "{why}");
}

/// Scenario: computed-values: What others are added up from
#[test]
fn what_another_kind_adds_up_stays_as_it_is_read_there() {
    let (batch, variety) = (key("types/batch"), key("types/variety"));
    let kept = json!({"id": "v-6", "name": "Kept", "field": "kept", "type": "number", "unit": "g", "from": kept(json!({}))});
    let varieties = varieties(&[kept]);
    let other = KindOf { key: &variety, called: "Variety", properties: &varieties, checks: &[] };
    let settle = |change: &dyn Fn(&mut Vec<Property>)| {
        let mut now = batches();
        change(&mut now);
        settled(KindOf { key: &batch, called: "Batch", properties: &now, checks: &[] }, &[other])
    };
    assert!(settle(&|_| {}).is_ok());
    assert!(settle(&|all| all[1].name = Some("How heavy".into())).is_ok());
    for (says, change) in [
        ("kg", &(|all: &mut Vec<Property>| all[1].unit = Some("kg".into())) as &dyn Fn(&mut Vec<Property>)),
        ("taken off", &|all| all[1].removed = true),
        ("taken off", &|all| all[0].removed = true),
        ("no number", &|all| all[1].kind = Some(factkeep_contract::FieldKind::Words)),
    ] {
        let why = settle(change).unwrap_err();
        assert!(why.contains("Kept of Variety") && why.contains(says), "{says}: {why}");
    }
}

/// Scenario: computed-values: A check over other pages
#[test]
fn a_check_asks_only_its_own_page() {
    let has = [
        json!({"id": "v-4", "name": "Good", "field": "good", "formula": "Stock * Germination / 100"}),
        json!({"id": "v-6", "name": "Kept", "field": "kept", "from": kept(json!({}))}),
        json!({"id": "v-7", "name": "Left", "field": "left", "formula": "Good - Kept"}),
    ];
    assert_eq!(variety(&has, "Good > 1", &batches()).unwrap().checks[0].holds, "{v-4} > 1");
    for (holds, says) in [
        ("Kept > 1", "Kept is added up from other pages"),
        ("Good > 1 and Left > 1", "Left is added up from other pages"),
        ("Stock * 2", "yes or no"),
        ("Stok > 2", "“Stok”"),
    ] {
        let why = variety(&has, holds, &batches()).unwrap_err();
        assert!(why.contains("“It is right.”") && why.contains(says), "{holds}: {why}");
    }
}
