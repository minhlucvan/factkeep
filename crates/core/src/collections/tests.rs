use factkeep_contract::{Collection, Sort, Views};
use serde_json::json;

use super::*;
use crate::fields::fields;

const PAGES: [(&str, &str, &str); 6] = [
    (
        "teas/a",
        "Zhu",
        "kind: green\nleft: 90\ntested: 2026-02-06\ntags: [mild, fresh]\nsold: true\nfrom: \"[[farms/One]]\"",
    ),
    (
        "teas/b",
        "assam",
        "kind: black\nleft: 810\ntested: 2026-01-30\ntags: [mild]\nsold: false\nfrom: \"[[farms/Two]]\"",
    ),
    ("teas/c", "Keemun", "kind: black\nleft: 1200\ntested: 2025-12-01\nnote: long words here"),
    ("teas/d", "Oolong", "kind: green\nleft: 9.5\nnote: other words"),
    ("teas/e", "Bai", "kind:\nleft: -3\nnote: again others"),
    ("teas/f", "No fields", ""),
];

fn with<T>(look: impl FnOnce(&[PageRow<'_>]) -> T) -> T {
    let pages: Vec<(Key, &str, Vec<Field>)> = PAGES
        .iter()
        .map(|(key, title, front)| {
            (Key::parse(key).unwrap(), *title, fields(&format!("---\n{front}\n---\n")))
        })
        .collect();
    let rows: Vec<PageRow<'_>> =
        pages.iter().map(|(key, title, fields)| PageRow { key, title, fields }).collect();
    look(&rows)
}

fn view(layout: Layout) -> View {
    View { name: "All".into(), layout, by: None, only: Vec::new(), sort: None, hide: Vec::new() }
}

/// The last letters of the keys, with the groups.
fn seen(view: &View) -> String {
    with(|rows| {
        let groups = arranged(rows, view, &columns(rows, &BTreeMap::new()));
        let told = groups.iter().map(|group| {
            let rows: String = group.rows.iter().map(|row| &row.key.as_str()[5..]).collect();
            group.name.as_ref().map_or(rows.clone(), |name| format!("{name}:{rows}"))
        });
        told.collect::<Vec<_>>().join(" ")
    })
}

#[test]
fn the_kind_of_a_field_comes_from_its_values() {
    let found = with(|rows| columns(rows, &BTreeMap::new()));
    let kind = |name: &str| found.iter().find(|column| column.name == name).unwrap().kind;
    assert_eq!(kind("kind"), FieldKind::Choice);
    assert_eq!(kind("left"), FieldKind::Number);
    assert_eq!(kind("tested"), FieldKind::Date);
    assert_eq!(kind("tags"), FieldKind::Many);
    assert_eq!(kind("sold"), FieldKind::Check);
    assert_eq!(kind("from"), FieldKind::Page);
    assert_eq!(kind("note"), FieldKind::Words);
    assert_eq!(found[0].values, ["black", "green"]);
    assert_eq!((found[0].name.as_str(), found[1].name.as_str()), ("kind", "left"));
    let set = BTreeMap::from([("left".to_owned(), FieldKind::Words), ("gone".to_owned(), FieldKind::Date)]);
    let found = with(|rows| columns(rows, &set));
    assert_eq!(found[1].kind, FieldKind::Words, "a person decides");
    assert_eq!(found.len(), 7, "a kind makes no field");
}

#[test]
fn a_field_that_only_says_the_title_again_is_found() {
    let keys = ["a", "b"].map(|name| Key::parse(name).unwrap());
    let found = |one: &str, two: &str| {
        let fields = [one, two].map(crate::fields);
        let row = |at: usize, title| PageRow { key: &keys[at], title, fields: &fields[at] };
        repeats(&[row(0, "Ash"), row(1, "Birch")])
    };
    assert_eq!(found("---\nname: Ash\nkind: Ash\n---\n", "---\nname: Birch\nkind: tree\n---\n"), ["name"]);
    assert_eq!(
        found("---\nname: Ash\n---\n", "---\nname:\n---\n"),
        ["name"],
        "an empty one says nothing else"
    );
    assert!(found("---\nname: Ash\n---\n", "---\nname: [Birch]\n---\n").is_empty());
    assert!(found("---\nname:\n---\n", "x").is_empty(), "nobody says anything");
}

#[test]
fn each_condition_holds() {
    let cases = [
        ("kind", Test::Is, "black", "bc"),
        ("kind", Test::Is, "Black", "bc"),
        ("tags", Test::Is, "mild", "ab"),
        ("kind", Test::IsNot, "black", "adef"),
        ("note", Test::Has, "WORDS", "cd"),
        ("tags", Test::Has, "res", "a"),
        ("kind", Test::Filled, "", "abcd"),
        ("kind", Test::Empty, "", "ef"),
        ("left", Test::Over, "90", "bc"),
        ("left", Test::Under, "90", "de"),
        ("left", Test::Is, "90.0", "a"),
        ("tested", Test::Over, "2026-01-01", "ab"),
        ("tested", Test::Under, "2026-01-30", "c"),
        ("nowhere", Test::Is, "x", ""),
        ("nowhere", Test::IsNot, "x", "abcdef"),
    ];
    for (field, test, value, wanted) in cases {
        let mut view = view(Layout::Table);
        view.only = vec![Only { field: field.into(), test, value: value.into() }];
        assert_eq!(seen(&view), wanted, "{field} {test:?} {value}");
    }
    let mut both = view(Layout::Table);
    both.only = vec![
        Only { field: "kind".into(), test: Test::Is, value: "black".into() },
        Only { field: "left".into(), test: Test::Over, value: "1000".into() },
    ];
    assert_eq!(seen(&both), "c");
}

#[test]
fn the_order_follows_the_kind_and_nothing_comes_last() {
    for (field, down, wanted) in [
        (Some("left"), false, "edabcf"),
        (Some("left"), true, "cbadef"),
        (Some("tested"), true, "abcdef"),
        (Some("tested"), false, "cbadef"),
        (None, false, "becfda"),
        (Some("kind"), false, "bcadef"),
    ] {
        let mut view = view(Layout::List);
        view.sort = Some(Sort { field: field.map(str::to_owned), down });
        assert_eq!(seen(&view), wanted, "{field:?} {down}");
    }
    assert_eq!(seen(&view(Layout::Table)), "abcdef");
}

#[test]
fn groups_are_there_even_when_empty() {
    let mut board = view(Layout::Board);
    board.by = Some("kind".into());
    assert_eq!(seen(&board), "black:bc green:ad ef");
    board.only = vec![Only { field: "left".into(), test: Test::Over, value: "100".into() }];
    assert_eq!(seen(&board), "black:bc green: ", "a page can be moved to an empty group");
    let mut tags = view(Layout::Table);
    tags.by = Some("tags".into());
    assert_eq!(seen(&tags), "fresh:a mild:ab cdef", "it stands in each of its groups");
    let mut days = view(Layout::Calendar);
    days.by = Some("tested".into());
    assert_eq!(seen(&days), "2025-12-01:c 2026-01-30:b 2026-02-06:a def");
    days.by = Some("left".into());
    assert_eq!(seen(&days), "abcdef", "a calendar needs days");
}

/// The keys with the groups, and those that are unclear behind a `?`.
fn told(answer: &Answer<'_>) -> String {
    let keys = |rows: &[PageRow<'_>]| rows.iter().map(|row| row.key.as_str()).collect::<Vec<_>>().join(",");
    let groups = answer.groups.iter().map(|group| format!("{:?}:{}", group.name, keys(&group.rows)));
    format!("{} ?{}", groups.collect::<Vec<_>>().join(" "), keys(&answer.unclear))
}

/// Asks the pages, each with its front matter, and gives the last letters of the keys.
fn ask(pages: &[(&str, &str)], properties: &[Property], view: &SavedView) -> Result<String, Vec<Gone>> {
    let pages: Vec<(Key, Vec<Field>)> = pages
        .iter()
        .map(|(key, front)| (Key::parse(key).unwrap(), fields(&format!("---\n{front}\n---\n"))))
        .collect();
    let rows: Vec<PageRow<'_>> =
        pages.iter().map(|(key, fields)| PageRow { key, title: key.as_str(), fields }).collect();
    answered(&rows, view, &super::seen(&rows, properties), properties).map(|answer| told(&answer))
}

fn saved(only: serde_json::Value) -> SavedView {
    SavedView {
        id: "v".into(),
        name: "One".into(),
        layout: Layout::Table,
        by: None,
        only: serde_json::from_value(only).unwrap(),
        sort: Vec::new(),
        hide: Vec::new(),
        order: Vec::new(),
    }
}

fn described() -> Vec<Property> {
    serde_json::from_value(json!([
        {"id": "p-stock", "name": "Stock left", "field": "stock_g", "was": ["stock"], "type": "number"},
        {"id": "p-status", "field": "status", "type": "status", "choices": [
            {"id": "c-open", "word": "Open"}, {"id": "c-sale", "word": "For sale"},
            {"id": "c-done", "word": "Finished", "was": ["Done"]}, {"id": "c-old", "word": "Old", "removed": true}]},
        {"id": "p-grower", "field": "grower"},
        {"id": "p-gone", "name": "Shelf", "field": "shelf", "removed": true},
    ]))
    .unwrap()
}

/// Scenario: collection-views: A question has several parts
#[test]
fn a_question_has_several_parts() {
    let pages = [
        ("a", "status: For sale\nstock_g: 90\ngrower: Ben"),
        ("b", "status: For sale\nstock_g: 100\ngrower: Ben"),
        ("c", "status: For sale\ngrower: Ada"),
        ("d", "status: For sale\nstock: 7\ngrower: Ben"),
        ("e", "status: For sale\nstock: 7\ngrower: Carl"),
        ("f", "status: Open\nstock: 7\ngrower: Ada"),
        ("g", "status: For sale\nstock_g:\ngrower: Ada"),
    ];
    let mut view = saved(json!({"all": [
        {"property": "p-status", "test": "is", "choice": "c-sale"},
        {"any": [{"property": "p-stock", "test": "under", "value": "100"}, {"property": "p-stock", "test": "missing"}]},
        {"not": {"property": "p-grower", "test": "is", "value": "Carl"}},
    ]}));
    let sort = json!([{"property": "p-grower"}, {"property": "p-stock"}]);
    view.sort = serde_json::from_value(sort).unwrap();
    assert_eq!(ask(&pages, &described(), &view).unwrap(), "None:c,d,a ?");
}

/// Scenario: properties: Three pages without a value
#[test]
fn missing_and_empty_are_two_questions() {
    let pages = [
        ("a", "kind: x"),
        ("b", "stock:"),
        ("c", "stock_g: \"\""),
        ("d", "stock: about 5"),
        ("e", "stock: 0"),
    ];
    let asked = |test: &str, value: &str| {
        let view = saved(json!({"property": "p-stock", "test": test, "value": value}));
        ask(&pages, &described(), &view).unwrap()
    };
    assert_eq!(asked("missing", ""), "None:a ?");
    assert_eq!(asked("empty", ""), "None:a,b,c ?");
    assert_eq!(asked("filled", ""), "None:d,e ?");
    assert_eq!(asked("unfit", ""), "None:d ?");
    assert_eq!(asked("is", "0"), "None:e ?", "what does not fit is not zero");
    assert_eq!(asked("under", "9"), "None:e ?");
    assert_eq!(asked("over", "9"), "None: ?", "words are neither more nor less than a number");
}

/// Scenario: properties: A page has both words
#[test]
fn a_page_with_two_words_is_told_apart() {
    let pages =
        [("a", "stock: 5\nstock_g: 500"), ("b", "stock: 5"), ("c", "stock: 5\nstock_g: 5"), ("d", "x: y")];
    let asked = |only| ask(&pages, &described(), &saved(only)).unwrap();
    let low = json!({"property": "p-stock", "test": "under", "value": "100"});
    assert_eq!(asked(low.clone()), "None:b,c ?a");
    assert_eq!(asked(json!({"not": low})), "None:d ?a", "it is no answer to the opposite either");
    // Where the other condition decides alone, nothing is unclear.
    let other = json!({"property": "field:x", "test": "is", "value": "y"});
    assert_eq!(asked(json!({"all": [low, other]})), "None: ?");
    assert_eq!(asked(json!({"any": [low, {"property": "field:x", "test": "missing"}]})), "None:a,b,c ?");
    assert_eq!(asked(json!({"property": "p-stock", "test": "missing"})), "None:d ?");
    let mut groups = saved(json!(null));
    groups.by = Some("p-stock".into());
    assert_eq!(
        ask(&pages, &described(), &groups).unwrap(),
        "Some(\"5\"):a,b,c Some(\"500\"):a None:d ?",
        "it stands in both groups"
    );
}

/// Scenario: properties: A choice is renamed
#[test]
fn an_older_choice_stands_with_the_new_one() {
    let pages = [
        ("a", "status: Done"),
        ("b", "status: Finished"),
        ("c", "status: Open"),
        ("d", "status: Doen"),
        ("e", ""),
    ];
    let mut view = saved(json!(null));
    view.by = Some("p-status".into());
    assert_eq!(
        ask(&pages, &described(), &view).unwrap(),
        "Some(\"Open\"):c Some(\"For sale\"): Some(\"Finished\"):a,b Some(\"Doen\"):d None:e ?",
        "the choices stand in their order, and a removed one makes no group"
    );
    for one in [json!({"choice": "c-done"}), json!({"value": "Finished"}), json!({"value": "Done"})] {
        let mut only = one.clone();
        only["property"] = "p-status".into();
        only["test"] = "is".into();
        assert_eq!(ask(&pages, &described(), &saved(only)).unwrap(), "None:a,b ?", "{one}");
    }
    view.by = None;
    view.sort = serde_json::from_value(json!([{"property": "p-status", "down": true}])).unwrap();
    assert_eq!(ask(&pages, &described(), &view).unwrap(), "None:d,a,b,c,e ?");
}

/// Scenario: collection-views: A property was removed
#[test]
fn a_view_says_what_is_gone() {
    let pages = [("a", "shelf: 1\nstatus: Open"), ("b", "status: Old")];
    let shelf = json!({"property": "p-gone", "test": "is", "value": "1"});
    let open = json!({"property": "p-status", "test": "is", "choice": "c-open"});
    let removed = Gone::Property { id: "p-gone".into(), name: Some("Shelf".into()) };
    let view = saved(json!({"all": [shelf, open]}));
    assert_eq!(ask(&pages, &described(), &view), Err(vec![removed.clone()]));
    assert!(removed.to_string().contains("`Shelf`"), "{removed}");
    // After a press, the rest of the question still counts.
    assert_eq!(
        ask(&pages, &described(), &without(&view, std::slice::from_ref(&removed))).unwrap(),
        "None:a ?"
    );
    for whole in [json!({"not": shelf}), json!({"all": [{"any": [shelf]}]})] {
        assert_eq!(without(&saved(whole), std::slice::from_ref(&removed)).only, None);
    }
    let mut sorted = saved(json!(null));
    (sorted.by, sorted.sort) =
        (Some("p-gone".into()), serde_json::from_value(json!([{"property": "p-gone"}])).unwrap());
    assert_eq!(ask(&pages, &described(), &sorted), Err(vec![removed.clone()]), "it is told once");
    assert_eq!(ask(&pages, &described(), &without(&sorted, &[removed])).unwrap(), "None:a,b ?");

    let never = saved(json!({"property": "p-9", "test": "filled"}));
    assert_eq!(gone(&never, &described()), [Gone::Property { id: "p-9".into(), name: None }]);
    for (choice, name) in [("c-old", Some("Old".to_owned())), ("c-9", None)] {
        let view = saved(json!({"property": "p-status", "test": "is", "choice": choice}));
        let wanted = Gone::Choice { id: choice.into(), property: "p-status".into(), name };
        assert_eq!(gone(&view, &described()), std::slice::from_ref(&wanted));
        assert_eq!(without(&view, &[wanted]).only, None);
    }
    let nobody = saved(json!({"property": "field:nowhere", "test": "is", "value": "x"}));
    assert_eq!(
        ask(&pages, &described(), &nobody).unwrap(),
        "None: ?",
        "a field that no page has is not gone"
    );
}

/// Scenario: properties: Two properties have one id
#[test]
fn two_properties_with_one_id_are_both_named() {
    let mut properties = described();
    properties[2].id = "p-stock".into();
    let view = saved(json!({"property": "p-stock", "test": "filled"}));
    let double = Gone::Double { id: "p-stock".into(), names: vec!["Stock left".into(), "grower".into()] };
    assert_eq!(ask(&[("a", "stock: 1")], &properties, &view), Err(vec![double.clone()]));
    assert!(
        double.to_string().contains("`Stock left`") && double.to_string().contains("`grower`"),
        "{double}"
    );
    assert_eq!(ask(&[("a", "stock: 1")], &properties, &saved(json!(null))).unwrap(), "None:a ?");
}

/// Scenario: properties: Words become numbers
#[test]
fn a_property_says_how_many_values_do_not_fit() {
    let keys = ["a", "b", "c", "d"].map(|name| Key::parse(name).unwrap());
    let pages = ["stock: 12", "stock_g: about 5", "stock_g:", "kind: x\nshelf: 3"];
    let fields = pages.map(|front| fields(&format!("---\n{front}\n---\n")));
    let rows: Vec<PageRow<'_>> =
        keys.iter().zip(&fields).map(|(key, fields)| PageRow { key, title: "x", fields }).collect();
    let found = super::seen(&rows, &described());
    let one = |id: &str| found.iter().find(|one| one.property.id == id).unwrap();
    assert_eq!((one("p-stock").kind, one("p-stock").unfit), (FieldKind::Number, 1));
    assert_eq!(found[0].property.id, "p-stock", "most pages have it, by one word or the other");
    assert_eq!(one("field:kind").kind, FieldKind::Words);
    assert_eq!(one("p-status").values, ["Open", "For sale", "Finished"], "it is there without any page");
    assert!(!found.iter().any(|one| one.property.has("shelf")), "what was removed is shown no more");
}

/// Scenario: properties: An old collection is opened and changed
#[test]
fn views_of_the_first_format_show_what_they_showed() {
    let mut state = 7_u64;
    let mut below = |many: usize| {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (state ^ (state >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        usize::try_from((mixed ^ (mixed >> 31)) % u64::try_from(many).unwrap()).unwrap()
    };
    const NAMES: [&str; 5] = ["kind", "left", "tested", "tags", "from"];
    const VALUES: [&str; 14] = [
        "green",
        "Green",
        "black",
        "9",
        "90",
        "-3",
        "about 5",
        "2026-02-06",
        "2026-01-30",
        "true",
        "[mild, fresh]",
        "[mild]",
        "",
        "{a: b}",
    ];
    const KINDS: [FieldKind; 7] = [
        FieldKind::Words,
        FieldKind::Number,
        FieldKind::Date,
        FieldKind::Check,
        FieldKind::Choice,
        FieldKind::Many,
        FieldKind::Page,
    ];
    const TESTS: [Test; 7] =
        [Test::Is, Test::IsNot, Test::Has, Test::Filled, Test::Empty, Test::Over, Test::Under];
    const LAYOUTS: [Layout; 5] =
        [Layout::Table, Layout::Board, Layout::Gallery, Layout::List, Layout::Calendar];
    let mut with_rows = 0;
    for round in 0..3_000 {
        let pages: Vec<(Key, &str, Vec<Field>)> = (0..below(25))
            .map(|at| {
                let front: String = NAMES
                    .iter()
                    .map(|name| {
                        if below(3) > 0 { format!("{name}: {}\n", VALUES[below(14)]) } else { String::new() }
                    })
                    .collect();
                let title = ["Ash", "ash", "Birch", "Zhu", "bai"][below(5)];
                (Key::parse(&format!("p/{at}")).unwrap(), title, fields(&format!("---\n{front}---\n")))
            })
            .collect();
        let rows: Vec<PageRow<'_>> =
            pages.iter().map(|(key, title, fields)| PageRow { key, title, fields }).collect();
        let kinds: BTreeMap<String, FieldKind> =
            (0..below(3)).map(|_| (NAMES[below(5)].to_owned(), KINDS[below(7)])).collect();
        let mut view = view(LAYOUTS[below(5)]);
        view.by = (below(2) > 0).then(|| NAMES[below(5)].into());
        view.sort = (below(3) > 0)
            .then(|| Sort { field: (below(3) > 0).then(|| NAMES[below(5)].into()), down: below(2) > 0 });
        view.only = (0..below(3))
            .map(|_| Only {
                field: NAMES[below(5)].into(),
                test: TESTS[below(7)],
                value: VALUES[below(10)].into(),
            })
            .collect();
        let before = arranged(&rows, &view, &columns(&rows, &kinds));
        let before = told(&Answer { groups: before, unclear: Vec::new() });
        with_rows += usize::from(before.contains("p/"));
        let mut new = Collection::from(Views { kinds, views: vec![view.clone()] });
        // The same before the first change, and after it, when every word has an id.
        for change in ["read", "described"] {
            let seen = super::seen(&rows, &new.properties);
            let now = answered(&rows, &new.views[0], &seen, &new.properties).unwrap();
            assert_eq!(told(&now), before, "{round} {change} {view:?}");
            let mut ids = 0;
            new.describe(|| {
                ids += 1;
                format!("p-{ids}")
            });
        }
    }
    assert!(with_rows > 1_500, "only {with_rows} rounds had rows");
}
