use factkeep_contract::{Choice, FieldKind, Key, Pointer, type_at};
use serde_json::{Value, json};

use super::*;

fn property(id: &str, name: &str, kind: FieldKind) -> Property {
    Property {
        id: id.into(),
        name: Some(name.into()),
        field: name.to_lowercase().replace(' ', "_"),
        kind: Some(kind),
        ..Property::default()
    }
}

fn unit(unit: &str, property: Property) -> Property {
    Property { unit: Some(unit.into()), ..property }
}

fn to(kind: &str, property: Property) -> Property {
    Property { to: type_at(kind).map(|key: Key| Pointer { id: None, key }), ..property }
}

fn variety() -> Vec<Property> {
    let choice = |word: &str| Choice { id: word.to_lowercase(), word: word.into(), ..Choice::default() };
    vec![
        unit("g", property("p1", "Stock", FieldKind::Number)),
        unit("%", property("p2", "Germination", FieldKind::Number)),
        property("p3", "Supplier", FieldKind::Page),
        property("p4", "Sown on", FieldKind::Date),
        Property {
            choices: vec![choice("Early"), choice("Late")],
            ..property("p5", "Season", FieldKind::Choice)
        },
        property("p6", "Notes", FieldKind::Words),
        Property { removed: true, ..property("p7", "Shelf", FieldKind::Words) },
        property("p8", "Grower", FieldKind::Who),
    ]
}

fn batch() -> Vec<Property> {
    vec![
        unit("g", property("b1", "Weight", FieldKind::Number)),
        to("variety", property("b2", "Variety", FieldKind::Page)),
        property("b3", "On", FieldKind::Date),
    ]
}

/// Asks something with the kinds of an invented shop and these other views.
fn asked<T>(others: &[(&str, Value)], varieties: &[Property], ask: impl Fn(&ViewWorld<'_>) -> T) -> T {
    let batches = batch();
    let kinds = [
        ViewSource { word: "variety", called: "Variety", properties: varieties },
        ViewSource { word: "batch", called: "Batch", properties: &batches },
    ];
    let view = |name: &str| others.iter().find(|(other, _)| *other == name).map(|(_, data)| file(data));
    ask(&ViewWorld { kinds: &kinds, places: &[], view: &view })
}

fn file(data: &Value) -> ViewFile {
    serde_json::from_value(data.clone()).unwrap()
}

fn faults_among(others: &[(&str, Value)], data: &Value) -> Vec<(String, String)> {
    let all = asked(others, &variety(), |world| view_faults("mine", &file(data), world));
    all.into_iter().map(|one| (one.place(), one.says)).collect()
}

fn faults(data: &Value) -> Vec<(String, String)> {
    faults_among(&[], data)
}

/// There is this fault at this place, with each of these words, and no other fault.
#[track_caller]
fn only_fault(data: &Value, place: &str, words: &[&str]) {
    let all = faults(data);
    assert_eq!(all.len(), 1, "{all:#?}");
    assert_eq!(all[0].0, place, "{all:#?}");
    for word in words {
        assert!(all[0].1.contains(word), "no `{word}` in: {}", all[0].1);
    }
}

fn what_to_order() -> Value {
    json!({
        "view": 1,
        "title": "What to order",
        "can_set": { "below": { "type": "number", "unit": "g", "start": 100 } },
        "read": { "low": {
            "kind": "variety",
            "only": [{ "property": "Stock", "test": "under", "value": "{below}" }],
            "sort": { "property": "Stock" },
            "fields": ["title", "Stock", "Supplier"],
        } },
        "work": { "count": { "of": "low", "how": "count" } },
        "show": [
            { "look": "number", "value": "{count}", "label": "to order below {below}" },
            { "look": "table", "rows": "low" },
        ],
    })
}

fn at_a_glance() -> Value {
    json!({
        "view": 1,
        "title": "Variety at a glance",
        "top_of": "variety",
        "read": { "batches": {
            "kind": "batch",
            "only": [{ "property": "Variety", "test": "is", "value": "{this}" }],
            "fields": ["Weight"],
        } },
        "work": { "kept": { "of": "batches", "how": "sum", "field": "Weight" } },
        "show": [{ "look": "columns", "in": [
            { "look": "number", "value": "{this.Stock}" },
            { "look": "number", "value": "{this.Germination}" },
            { "look": "number", "value": "{kept}", "label": "from all batches" },
        ] }],
    })
}

/// The view with another value at one place. `Null` takes it out.
fn with(mut data: Value, place: &str, value: Value) -> Value {
    let (above, word) = place.rsplit_once('/').unwrap();
    match data.pointer_mut(above).unwrap() {
        Value::Object(all) if value.is_null() => drop(all.remove(word)),
        Value::Object(all) => drop(all.insert(word.into(), value)),
        Value::Array(all) if word == "-" => all.push(value),
        Value::Array(all) => all[word.parse::<usize>().unwrap()] = value,
        _ => panic!("nothing can stand at {place}"),
    }
    data
}

#[test]
fn the_views_of_the_design_have_no_fault() {
    assert_eq!(faults(&what_to_order()), []);
    assert_eq!(faults(&at_a_glance()), []);
}

/// Scenario: views: A file that cannot be
#[test]
fn a_fault_names_its_line_and_what_would_fit() {
    let wrong = with(what_to_order(), "/read/low/fields/1", json!("Stok"));
    let wrong = with(wrong, "/show/1/fields", json!(["title", "Supplier"]));
    let all = asked(&[], &variety(), |world| view_faults("mine", &file(&wrong), world));
    let word = |word: &str| ViewStep::Word(word.into());
    let place = [word("read"), word("low"), word("fields"), ViewStep::At(1)];
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!((all[0].at.as_slice(), all[0].place().as_str()), (&place[..], "read.low.fields[1]"));
    let said = all[0].in_words(|at| (at == place).then_some(9));
    assert!(said.starts_with("line 9: ") && said.contains("`Stok`") && said.contains("`Stock`"), "{said}");
    // What is missing has no line of its own, so it gets the one of what it is missing from.
    let above = all[0].in_words(|at| (at == &place[..2]).then_some(7));
    assert!(above.starts_with("line 7: "), "{above}");
    let nowhere = all[0].in_words(|_| None);
    assert!(nowhere.starts_with("`read.low.fields[1]`: "), "{nowhere}");
}

#[test]
fn what_is_not_there_is_refused_with_what_would_fit() {
    let order = what_to_order;
    only_fault(&with(order(), "/view", json!(2)), "view", &["2", "update Factkeep"]);
    only_fault(&with(order(), "/title", json!(" ")), "title", &["title"]);
    only_fault(&with(order(), "/show", json!([])), "show", &["nothing"]);
    only_fault(&with(order(), "/read/low/kind", json!("varietie")), "read.low.kind", &["`variety`"]);
    // What somebody may not read is not in the world, so it is refused in the same words.
    only_fault(&with(order(), "/read/low/kind", json!("salary")), "read.low.kind", &["no kind `salary`"]);
    only_fault(&with(order(), "/work/count/of", json!("lov")), "work.count.of", &["`lov`", "`low`"]);
    only_fault(&with(order(), "/show/1/rows", json!("lows")), "show[1].rows", &["`lows`", "`low`"]);
    only_fault(&with(order(), "/show/0/value", json!("{cuont}")), "show[0].value", &["`{count}`"]);
    only_fault(&with(at_a_glance(), "/top_of", json!("varity")), "top_of", &["`variety`"]);
    let sorted = with(order(), "/read/low/sort", json!({ "property": "Weight" }));
    only_fault(&sorted, "read.low.sort.property", &["`Weight`", "Variety", "`Stock`"]);
}

#[test]
fn what_was_taken_off_is_named_as_such() {
    let wrong = with(what_to_order(), "/read/low/fields/2", json!("Shelf"));
    only_fault(&wrong, "read.low.fields[2]", &["needs Shelf", "taken off Variety"]);
}

#[test]
fn a_read_takes_its_rows_from_one_thing() {
    let order = what_to_order;
    let nothing = with(order(), "/read/low/kind", Value::Null);
    assert_eq!(faults(&nothing)[0].0, "read.low");
    let two = with(order(), "/read/low/from", json!("tasks"));
    assert_eq!(faults(&two)[0].0, "read.low.from");
    let circle = with(order(), "/read/low/kind", Value::Null);
    let circle = with(circle, "/read/low/read", json!("more"));
    let circle = with(circle, "/read/more", json!({ "read": "low", "fields": ["title"] }));
    let all = faults(&circle);
    assert!(all.iter().any(|(_, says)| says.contains("circle") && says.contains("low")), "{all:?}");
    let facts = with(order(), "/read/f", json!({ "from": "facts", "fields": ["title", "value"] }));
    let facts = with(facts, "/show/-", json!({ "look": "table", "rows": "f" }));
    only_fault(&facts, "read.f", &["below"]);
    assert_eq!(faults(&with(facts, "/read/f/below", json!("prices"))), []);
    let up = with(order(), "/read/low/below", json!("../salaries"));
    only_fault(&up, "read.low.below", &["`../salaries`"]);
}

#[test]
fn tasks_pages_and_the_day_can_be_asked() {
    let morning = json!({
        "view": 1,
        "title": "Good morning",
        "can_set": { "days": { "type": "number", "start": 14 } },
        "read": {
            "mine": {
                "from": "tasks",
                "only": [
                    { "property": "who", "test": "is", "value": "{me}" },
                    { "property": "state", "test": "is_not", "value": "done" },
                    { "property": "until", "test": "under", "value": "{today+1}" },
                ],
                "fields": ["title", "until"],
            },
            "waits": {
                "below": "/",
                "only": [
                    { "property": "page.state", "test": "is", "value": "waits" },
                    { "any": [
                        { "property": "page.changed", "test": "under", "value": "{today-days}" },
                        { "property": "page.changed_by", "test": "is", "value": "{me}" },
                    ] },
                ],
                "fields": ["title", "page.changed"],
            },
            "news": { "from": "journal", "fields": ["when", "who", "what", "page"] },
        },
        "show": [
            { "look": "list", "rows": "mine", "most": 8 },
            { "look": "list", "rows": "waits" },
            { "look": "list", "rows": "news" },
        ],
    });
    assert_eq!(faults(&morning), []);
    let state = with(morning.clone(), "/read/mine/only/1/value", json!("finished"));
    only_fault(&state, "read.mine.only[1].value", &["state", "finished", "`done`"]);
    let deep = json!({ "any": [{ "any": [{ "property": "title", "test": "filled" }] }] });
    only_fault(
        &with(morning.clone(), "/read/news/only", json!([deep])),
        "read.news.only[0].any[0].any",
        &["any"],
    );
    let shift = with(morning, "/read/mine/only/2/value", json!("{today+much}"));
    only_fault(&shift, "read.mine.only[2].value", &["much"]);
}

#[test]
fn a_condition_compares_what_can_be_compared() {
    let asks = |property: &str, test: &str, value: Value| {
        with(
            what_to_order(),
            "/read/low/only/-",
            json!({ "property": property, "test": test, "value": value }),
        )
    };
    let fine = [
        ("Stock", "over", json!(5)),
        ("Stock", "is", json!("5.5")),
        ("Sown on", "over", json!("{today-30}")),
        ("Sown on", "is", json!("2026-03-01")),
        ("Season", "is", json!("Early")),
        ("Grower", "is", json!("{me}")),
        ("Notes", "has", json!("frost")),
    ];
    for (property, test, value) in fine {
        assert_eq!(faults(&asks(property, test, value)), [], "{property}");
    }
    let wrong = [
        ("Stock", "over", json!("much"), "much"),
        ("Stock", "is", json!("much"), "much"),
        ("Stock", "under", json!("{today}"), "a day"),
        ("Sown on", "is", json!("soon"), "soon"),
        ("Sown on", "under", json!("{below}"), "`{below}`"),
        ("Season", "is", json!("Winter"), "Early"),
        ("Notes", "over", json!(3), "Notes"),
        ("Supplier", "is", json!("{me}"), "person"),
        ("Stock", "under", json!("{count}"), "worked out"),
        ("Stock", "under", json!("about {below}"), "alone"),
        ("Supplier", "is", json!("{this}"), "top_of"),
    ];
    for (property, test, value, word) in wrong {
        only_fault(&asks(property, test, value), "read.low.only[1].value", &[word]);
    }
    only_fault(&asks("Stock", "over", Value::Null), "read.low.only[1]", &["Stock", "`value`"]);
    let other_unit = with(what_to_order(), "/can_set/below/unit", json!("pieces"));
    only_fault(&other_unit, "read.low.only[0].value", &["`pieces`", "`g`"]);
    // A batch leads to a Variety, so the open page must be one.
    let other_kind = with(at_a_glance(), "/top_of", json!("batch"));
    let all = faults(&other_kind);
    assert!(all.iter().any(|(place, _)| place == "read.batches.only[0].value"), "{all:?}");
}

#[test]
fn only_numbers_are_added_up() {
    let work = |value: Value| {
        let data = with(what_to_order(), "/work/more", value);
        with(data, "/show/-", json!({ "look": "text", "text": "In all {more}" }))
    };
    assert_eq!(faults(&work(json!({ "of": "low", "how": "sum", "field": "Stock" }))), []);
    let supplier = work(json!({ "of": "low", "how": "sum", "field": "Supplier" }));
    only_fault(&supplier, "work.more.field", &["Supplier", "count"]);
    // One mistake is told once, also where its result is shown.
    let shown = with(supplier, "/show/2", json!({ "look": "number", "value": "{more}" }));
    only_fault(&shown, "work.more.field", &["Supplier"]);
    only_fault(&work(json!({ "of": "low", "how": "average" })), "work.more", &["`field`"]);
    let not_read = work(json!({ "of": "low", "how": "sum", "field": "Germination" }));
    only_fault(&not_read, "work.more.field", &["`fields` of `low`"]);
    let count = work(json!({ "of": "low", "how": "count", "field": "Stock" }));
    only_fault(&count, "work.more.field", &["count"]);
    let each = work(json!({ "of": "low", "how": "sum", "field": "Stock", "each": "month" }));
    only_fault(&each, "work.more.each", &["`by`"]);
    let share = work(json!({ "of": "low", "how": "share" }));
    only_fault(&share, "work.more", &["`by`"]);
    let bars = |value: Value| {
        let data = with(what_to_order(), "/read/low/fields/-", json!("Sown on"));
        let data = with(data, "/work/more", value);
        with(data, "/show/-", json!({ "look": "bars", "rows": "more" }))
    };
    let month = json!({ "of": "low", "how": "sum", "field": "Stock", "by": "Sown on", "each": "month" });
    assert_eq!(faults(&bars(month)), []);
    let days = json!({ "of": "low", "how": "sum", "field": "Stock", "by": "Sown on" });
    only_fault(&bars(days), "work.more", &["`each`", "month"]);
}

/// Scenario: view-looks: A look that does not fit
#[test]
fn a_look_that_does_not_fit_is_refused_with_those_that_do() {
    let show = |value: Value| with(what_to_order(), "/show/-", value);
    let line = show(json!({ "look": "line", "rows": "low" }));
    only_fault(&line, "show[2]", &["line", "day", "`bars`", "`table`"]);
    let board = show(json!({ "look": "board", "rows": "low" }));
    only_fault(&board, "show[2]", &["`by`"]);
    let calendar = show(json!({ "look": "calendar", "rows": "low", "by": "Supplier" }));
    only_fault(&calendar, "show[2].by", &["Supplier", "day"]);
    only_fault(
        &show(json!({ "look": "table", "rows": "count" })),
        "show[2].rows",
        &["one number", "`number`"],
    );
    only_fault(&show(json!({ "look": "number", "value": "{low}" })), "show[2].value", &["rows"]);
    only_fault(&show(json!({ "look": "number", "value": "14" })), "show[2].value", &["`{count}`"]);
    only_fault(&show(json!({ "look": "number" })), "show[2]", &["`value`"]);
    only_fault(&show(json!({ "look": "text", "text": "Hello", "rows": "low" })), "show[2].rows", &["`text`"]);
    only_fault(&show(json!({ "look": "progress", "value": "{count}" })), "show[2]", &["`of`"]);
    assert_eq!(faults(&show(json!({ "look": "progress", "value": "{count}", "of": 20 }))), []);
    only_fault(&show(json!({ "look": "columns" })), "show[2]", &["`in`"]);
    only_fault(&show(json!({ "look": "table", "rows": "low", "most": 0 })), "show[2].most", &["1"]);
    let words = show(json!({ "look": "bars", "rows": "low", "fields": ["Supplier"] }));
    only_fault(&words, "show[2].fields[0]", &["Supplier", "number"]);
    let not_read = show(json!({ "look": "table", "rows": "low", "fields": ["Germination"] }));
    only_fault(&not_read, "show[2].fields[0]", &["`fields` of `low`"]);
}

#[test]
fn what_is_never_used_is_named() {
    let field = with(what_to_order(), "/show/1/fields", json!(["title", "Stock"]));
    only_fault(&field, "read.low.fields[2]", &["`Supplier`", "take it out"]);
    let read = with(what_to_order(), "/read/more", json!({ "kind": "batch", "fields": ["title"] }));
    only_fault(&read, "read.more", &["take it out"]);
    let work = with(what_to_order(), "/work/more", json!({ "of": "low", "how": "count" }));
    only_fault(&work, "work.more", &["take it out"]);
    let setting = with(what_to_order(), "/can_set/more", json!({ "type": "check" }));
    only_fault(&setting, "can_set.more", &["take it out"]);
}

#[test]
fn a_name_stands_for_one_thing() {
    let work = json!({ "of": "low", "how": "count" });
    let twice = with(what_to_order(), "/work/low", work.clone());
    assert!(faults(&twice).iter().any(|(at, says)| at == "work.low" && says.contains("read")));
    for name in ["today", "this", "me", "Two words", ""] {
        let data = with(what_to_order(), "/work", json!({ "count": work, name: work }));
        let all = faults(&data);
        assert!(
            all.iter().any(|(at, says)| at.starts_with("work.") && says.contains("name")),
            "{name}: {all:?}"
        );
    }
}

#[test]
fn a_view_has_its_limits() {
    let mut data = what_to_order();
    for number in 1..=8 {
        data = with(data, &format!("/read/r{number}"), json!({ "kind": "batch", "fields": ["title"] }));
        data = with(data, "/show/-", json!({ "look": "list", "rows": format!("r{number}") }));
    }
    only_fault(&data, "read", &["9", "8"]);
    let ask = json!({ "property": "Stock", "test": "filled" });
    let many = with(what_to_order(), "/read/low/only", json!([{ "any": vec![ask; 51] }]));
    assert!(faults(&many).iter().any(|(at, says)| at == "read.low.only" && says.contains("50")));
    let mut deep = json!({ "look": "table", "rows": "low" });
    for _ in 0..4 {
        deep = json!({ "look": "stack", "in": [deep] });
    }
    only_fault(&with(what_to_order(), "/show/1", deep), "show[1].in[0].in[0].in[0].in", &["4"]);
    let one = json!({ "look": "text", "text": "Hello" });
    let looks = with(what_to_order(), "/show/-", json!({ "look": "stack", "in": vec![one; 50] }));
    only_fault(&looks, "show", &["50"]);
}

fn holds(name: &str) -> Value {
    json!({ "view": 1, "title": "Others", "show": [{ "look": "view", "view": name }] })
}

/// Scenario: views: A view within itself
#[test]
fn a_view_never_shows_itself_and_stands_three_deep() {
    let nested = |others: &[(&str, Value)], view: &Value| {
        let all = faults_among(others, view);
        assert!(all.len() <= 1, "{all:?}");
        all.into_iter().next()
    };
    let flat = json!({ "view": 1, "title": "Flat", "show": [{ "look": "text", "text": "Hello" }] });
    let (at, says) = nested(&[], &holds("mine")).unwrap();
    assert_eq!(at, "show[0].view");
    assert!(says.contains("circle") && says.contains("`mine`"), "{says}");
    let (_, says) = nested(&[("other", holds("mine"))], &holds("other")).unwrap();
    assert!(says.contains("`mine` → `other` → `mine`"), "{says}");
    let around = [("a", holds("b")), ("b", holds("a"))];
    assert!(nested(&around, &holds("a")).unwrap().1.contains("`a` → `b` → `a`"));
    let three = [("a", holds("b")), ("b", flat.clone())];
    assert_eq!(nested(&three, &holds("a")), None);
    let four = [("a", holds("b")), ("b", holds("c")), ("c", flat)];
    let (_, says) = nested(&four, &holds("a")).unwrap();
    assert!(says.contains("3") && says.contains("`mine` → `a` → `b` → `c`"), "{says}");
    assert!(nested(&[], &holds("nothing")).unwrap().1.contains("no view `nothing`"));
}

#[test]
fn what_is_set_in_another_view_must_be_there_to_set() {
    let others = [("order", what_to_order()), ("glance", at_a_glance())];
    let set = |set: Value| with(holds("order"), "/show/0/set", set);
    assert_eq!(faults_among(&others, &set(json!({ "below": 600 }))), []);
    for (wrong, place, word) in [
        (json!({ "belov": 600 }), "show[0].set.belov", "`below`"),
        (json!({ "below": "much" }), "show[0].set.below", "much"),
    ] {
        let all = faults_among(&others, &set(wrong));
        assert!(all.len() == 1 && all[0].0 == place && all[0].1.contains(word), "{all:?}");
    }
    let all = faults_among(&others, &holds("glance"));
    assert!(all.len() == 1 && all[0].1.contains("top_of"), "{all:?}");
    assert_eq!(faults_among(&others, &with(holds("glance"), "/top_of", json!("variety"))), []);
}

/// Scenario: views: A property gets another name
#[test]
fn a_view_goes_on_when_a_property_gets_another_name() {
    let (order, glance) = (file(&what_to_order()), file(&at_a_glance()));
    let kept = asked(&[], &variety(), |world| view_names(&order, world));
    let as_data = serde_json::to_value(&kept).unwrap();
    assert_eq!(as_data, json!({ "variety": { "Stock": "p1", "Supplier": "p3" } }));
    let of_glance = asked(&[], &variety(), |world| view_names(&glance, world));
    assert_eq!(
        of_glance.0["variety"],
        [("Germination", "p2"), ("Stock", "p1")].map(|(a, b)| (a.into(), b.into())).into()
    );

    let mut now = variety();
    now[0].name = Some("On the shelf".into());
    // Somebody gives the free word to another property. The view still means the first one.
    now.push(property("p9", "Stock", FieldKind::Words));
    let (read, faults) = asked(&[], &now, |world| {
        let read = with_view_names(&order, &kept, world);
        let faults = view_faults("mine", &read.view, world);
        (read, faults)
    });
    assert_eq!(faults, []);
    assert_eq!(read.faults, []);
    assert_eq!(read.view.read["low"].fields, ["title", "On the shelf", "Supplier"]);
    assert_eq!(read.view.read["low"].sort.as_ref().unwrap().property, "On the shelf");
    let changed: Vec<_> = read
        .changed
        .into_iter()
        .map(|(at, word)| (ViewFault { at, says: String::new() }.place(), word))
        .collect();
    let shelf = |place: &str| (place.to_owned(), "On the shelf".to_owned());
    assert_eq!(
        changed,
        ["read.low.only[0].property", "read.low.sort.property", "read.low.fields[1]"].map(shelf)
    );
    let read = asked(&[], &now, |world| with_view_names(&glance, &of_glance, world));
    assert_eq!(read.view.show[0].inner[0].value.as_deref(), Some("{this.On the shelf}"));
    // Nothing changed, so the file stays as it is.
    let same = asked(&[], &variety(), |world| with_view_names(&order, &kept, world));
    assert_eq!((same.view, same.changed), (order, Vec::new()));
}

#[test]
fn a_word_never_moves_to_another_property_when_its_own_is_gone() {
    let order = file(&what_to_order());
    let kept = asked(&[], &variety(), |world| view_names(&order, world));
    let mut now = variety();
    now[0].removed = true;
    now.push(unit("g", property("p9", "Stock", FieldKind::Number)));
    let read = asked(&[], &now, |world| with_view_names(&order, &kept, world));
    assert_eq!(read.faults.len(), 3, "{:?}", read.faults);
    assert!(read.faults[0].says.contains("needs Stock, which was taken off Variety"), "{:?}", read.faults);
}

#[test]
fn two_properties_with_one_name_are_told_apart() {
    let mut now = variety();
    now[5].name = Some("Stock".into());
    let said = |data: &Value| asked(&[], &now, |world| view_faults("mine", &file(data), world));
    let all = said(&what_to_order());
    assert!(all[0].says.contains("`stock`") && all[0].says.contains("`notes`"), "{all:?}");
    let order = file(&what_to_order());
    let kept = asked(&[], &variety(), |world| view_names(&order, world));
    let read = asked(&[], &now, |world| with_view_names(&order, &kept, world));
    assert_eq!(read.view.read["low"].fields[1], "stock");
    assert_eq!(asked(&[], &now, |world| view_faults("mine", &read.view, world)), []);
}

/// Scenario: view-reading: Too many rows
#[test]
fn a_part_is_never_worked_out_as_the_whole() {
    let work = |how, by: Option<&str>| ViewWork {
        of: "low".into(),
        how,
        field: None,
        by: by.map(Into::into),
        each: None,
    };
    let most = ViewFile::MOST_ROWS;
    assert_eq!(RowsRead::found(most), RowsRead::All(most));
    let many = RowsRead::found(most + 1);
    assert_eq!(many, RowsRead::Part(Some(most + 1)));
    let all = [WorkHow::Sum, WorkHow::Average, WorkHow::Smallest, WorkHow::Largest, WorkHow::Share];
    for how in all {
        assert_eq!(part_problem(&work(how, None), RowsRead::All(3)), None);
        let said = part_problem(&work(how, None), many).unwrap();
        assert!(said.contains("10,001") && said.contains("10,000") && said.contains("only"), "{said}");
    }
    // How many there are is known, and not how many are in each group.
    assert_eq!(part_problem(&work(WorkHow::Count, None), many), None);
    assert!(part_problem(&work(WorkHow::Count, Some("Season")), many).is_some());
    // What was kept of a part is a part, however few they are.
    assert_eq!(many.kept(2), RowsRead::Part(None));
    assert!(part_problem(&work(WorkHow::Count, None), many.kept(2)).is_some());
    assert_eq!(RowsRead::All(9).kept(2), RowsRead::All(2));
}

/// Whatever a file says, the rule answers and never stops the program.
#[test]
fn odd_words_are_answered() {
    let odd = [
        "",
        "{",
        "}",
        "{}",
        "{{",
        "}}",
        "{this.}",
        "{today+}",
        "{today+99999999999}",
        "{today-}",
        "é{",
        "{ count }",
        "\u{202e}{x}",
    ];
    for word in odd {
        for place in [
            "/title",
            "/show/0/value",
            "/show/0/label",
            "/read/low/only/0/value",
            "/read/low/fields/1",
            "/read/low/below",
            "/work/count/of",
            "/show/1/rows",
        ] {
            let data = with(what_to_order(), place, json!(word));
            for (at, says) in faults(&data) {
                assert!(!at.is_empty() && !says.is_empty() && !says.contains('\u{202e}'), "{place}: {says}");
            }
            asked(&[], &variety(), |world| {
                let view = file(&data);
                with_view_names(&view, &view_names(&view, world), world)
            });
        }
    }
    let braces = with(what_to_order(), "/show/0/label", json!("{{count}} is {count}"));
    assert_eq!(faults(&braces), []);
}
