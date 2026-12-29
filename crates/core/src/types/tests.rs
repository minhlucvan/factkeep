use factkeep_contract::{Condition, Layout, Order, SavedView};
use serde_json::json;

use super::*;
use crate::collections::{PageRow, answered, seen};
use crate::fields::{Field, fields};
use crate::testing::{id, key};

fn a_type(name: &str) -> Type {
    Type { at: type_at(name).unwrap(), id: None }
}

/// `product` and `event` stand, `old` is in the trash, `item` got the name `product`.
fn means(at: &Key) -> Means {
    match type_name(at) {
        "product" | "event" => Means::Type(Type { at: at.clone(), id: None }),
        "item" => Means::Type(a_type("product")),
        "old" => Means::Trashed(a_type("old")),
        _ => Means::Nobody,
    }
}

fn type_name(at: &Key) -> &str {
    factkeep_contract::type_name(at).unwrap()
}

fn ground<'a>(folders: &[(&str, Gives)], gates: &[&str]) -> Ground<'a> {
    let place = |name: &str| Some(name).filter(|name| !name.is_empty()).map(key);
    Ground {
        folders: Cow::Owned(folders.iter().map(|(name, gives)| (place(name), gives.clone())).collect()),
        gates: gates.iter().map(|name| place(name)).collect(),
        means: &means,
    }
}

fn product() -> Gives {
    Gives::Type(a_type("product"))
}

fn one(word: &str) -> FieldValue {
    FieldValue::One(word.into())
}

/// Scenario: types: A page has a type of its own
/// Scenario: types: The word was there before
#[test]
fn the_first_line_that_fits_counts() {
    let shop = ground(&[("shop", product())], &[]);
    let of = |page: &str, word: Option<FieldValue>| type_of(&key(page), word.as_ref(), &shop);
    let by_folder = TypeOf::Is(a_type("product"), SaidBy::Folder(Some(key("shop"))));

    assert_eq!(of("shop/a", Some(one("event"))), TypeOf::Is(a_type("event"), SaidBy::Page));
    assert_eq!(of("notes/a", Some(one("event"))), TypeOf::Is(a_type("event"), SaidBy::Page));
    assert_eq!(of("notes/a", Some(one("item"))), TypeOf::Is(a_type("product"), SaidBy::Page), "its new name");
    for empty in [FieldValue::Nothing, one(""), one("null")] {
        assert_eq!(of("shop/a", Some(empty)), TypeOf::OnPurpose);
    }
    // Nobody knows such a type, so the word is a field like any other.
    let several = FieldValue::Many(vec!["event".into(), "product".into()]);
    for word in [None, Some(one("decision")), Some(one("Event")), Some(one("a/b")), Some(several)] {
        assert_eq!(of("shop/a", word.clone()), by_folder, "{word:?}");
        assert_eq!(of("shop/deep/below/a", word.clone()), by_folder, "{word:?}");
        assert_eq!(of("notes/a", word), TypeOf::Nothing);
    }
}

/// Scenario: types: A type goes to the trash and comes back
#[test]
fn a_type_in_the_trash_hands_its_pages_to_nobody() {
    let all = ground(&[("", product()), ("shop", Gives::Trashed(a_type("old")))], &[]);
    let of = |page: &str, word: Option<FieldValue>| type_of(&key(page), word.as_ref(), &all);
    assert_eq!(of("notes/a", Some(one("old"))), TypeOf::InTrash(a_type("old"), SaidBy::Page));
    assert_eq!(of("notes/a", None).is(), Some(&a_type("product")));
    let by_folder = of("shop/a", None);
    assert_eq!(by_folder, TypeOf::InTrash(a_type("old"), SaidBy::Folder(Some(key("shop")))));
    assert_eq!(by_folder.is(), None);
}

/// Scenario: types: What gets no type from its folder
#[test]
fn a_folder_gives_nothing_to_these() {
    let all = ground(&[("shop", product()), ("shop/notes", Gives::Nothing)], &[]);
    let of = |page: &str, word: Option<FieldValue>| type_of(&key(page), word.as_ref(), &all);
    for page in [
        "shop",
        "shop/playbooks/order",
        "shop/how-we-work",
        "shop/collection.views",
        "shop/notes/a",
        "shopping/a",
    ] {
        assert_eq!(of(page, None), TypeOf::Nothing, "{page}");
    }
    assert!(
        of("shop/notes", None).is().is_some(),
        "it gives nothing to what is below it, and is a page here itself"
    );
    assert!(of("shop/notes/a", Some(one("event"))).is().is_some());
    let whole = ground(&[("", product())], &[]);
    assert_eq!(type_of(&key("types/event"), None, &whole), TypeOf::Nothing);
    assert_eq!(
        type_of(&key("types/event"), Some(&one("product")), &whole),
        TypeOf::Nothing,
        "a type has no type"
    );
}

/// Scenario: types: The old name is taken again
#[test]
fn an_old_page_means_the_type_of_its_time() {
    let others = [(CommitId(10), a_type("article")), (CommitId(20), a_type("ware"))];
    for (written, meant) in
        [(9, Some("article")), (10, Some("ware")), (19, Some("ware")), (20, None), (30, None)]
    {
        let found = meant_then(CommitId(written), &others);
        assert_eq!(found, meant.map(a_type).as_ref(), "{written}");
    }
}

/// Moves what stands at or below one place.
fn moved<'a>(from: &'a str, to: &'a str) -> impl Fn(&Key) -> Key + 'a {
    move |at| {
        let rest = at.as_str().strip_prefix(from).filter(|rest| rest.is_empty() || rest.starts_with('/'));
        rest.map_or_else(|| at.clone(), |rest| key(&format!("{to}{rest}")))
    }
}

/// Scenario: types: A product leaves its folder
#[test]
fn a_page_with_a_word_of_its_own_is_not_counted() {
    let all = ground(&[("shop", product()), ("shop/fairs", Gives::Type(a_type("event")))], &[]);
    let there = ground(&[("shop", product()), ("old/fairs", Gives::Type(a_type("event")))], &[]);
    let pages =
        ["shop/teas/a", "shop/teas/b", "shop/teas/c", "shop/teas/d", "shop/teas/e", "shop/teas/tips/f"]
            .map(key);
    let words = [None, None, None, Some(one("event")), Some(FieldValue::Nothing), None];
    let with = || pages.iter().zip(words.iter().map(Option::as_ref));
    let found = changes(with(), &moved("shop/teas", "old/teas"), &all, &all);
    assert_eq!(found.types, BTreeMap::from([((Some(key("types/product")), None), 3)]));
    // A folder that says itself what it gives takes that along.
    let fair = key("shop/fairs/spring");
    let along = changes([(&fair, None)], &moved("shop/fairs", "old/fairs"), &all, &there);
    assert_eq!(along, Changes::default());
    assert_eq!(changes(with(), &Key::clone, &all, &all), Changes::default());
    // The type goes into the trash, and only its own pages lose it.
    let gone = Ground { means: &|_| Means::Trashed(a_type("event")), ..ground(&[("shop", product())], &[]) };
    let gone = changes(with(), &Key::clone, &all, &gone);
    assert_eq!(gone.types, BTreeMap::from([((Some(key("types/event")), None), 1)]));
}

/// Scenario: types: A type gets another name
#[test]
fn another_name_is_no_other_type() {
    let at = |name: &str, number| Gives::Type(Type { id: Some(id(number)), ..a_type(name) });
    let before = ground(&[("shop", at("product", 1))], &["types/product"]);
    let page = key("shop/a");
    let after = |gives, gate: &str| {
        changes(
            [(&page, None)],
            &moved("types/product", "types/article"),
            &before,
            &ground(&[("shop", gives)], &[gate]),
        )
    };
    assert_eq!(after(at("article", 1), "types/article"), Changes::default());
    let other = after(at("article", 2), "types/article");
    assert_eq!(other.types.len(), 1, "another one that took the name");
    assert_eq!(
        after(at("article", 1), "shop").gates,
        BTreeMap::from([(Some(key("shop")), vec![page.clone()])])
    );
}

/// Scenario: schemas: An approved page comes into a place with a rule
#[test]
fn a_move_names_the_gates_that_are_new() {
    let before = ground(&[("shop", product())], &["shop", "shop/teas", "types/product", "in"]);
    let after = ground(&[("shop", product())], &["shop", "in/teas", "types/product", "in"]);
    let (page, item) = (key("shop/teas/a"), key("notes/b"));
    let found = changes([(&page, None)], &moved("shop/teas", "in/teas"), &before, &after);
    assert_eq!(
        found.gates,
        BTreeMap::from([(Some(key("in")), vec![page.clone()])]),
        "the one of teas goes along"
    );
    let found = changes([(&item, None)], &moved("notes", "shop/notes"), &before, &before);
    let gates: Vec<_> = found.gates.into_keys().collect();
    assert_eq!(gates, [Some(key("shop")), Some(key("types/product"))], "both ask");
    let place = type_of(&key("shop"), None, &before);
    assert_eq!(gates_of(&key("shop"), &place, &before), [], "the page of a folder is not in it");
}

fn read(all: serde_json::Value) -> Vec<Property> {
    serde_json::from_value(all).unwrap()
}

fn of_type() -> Vec<Property> {
    read(json!([
        {"id": "t-1", "name": "In stock", "field": "stock_g", "type": "number", "unit": "g"},
        {"id": "t-2", "field": "state", "type": "status", "choices": [
            {"id": "c-1", "word": "Open"}, {"id": "c-2", "word": "Finished", "was": ["Done"]}, {"id": "c-3", "word": "Late"}]},
        {"id": "t-3", "field": "price", "type": "number"},
    ]))
}

fn of_folder() -> Vec<Property> {
    read(json!([
        {"id": "f-1", "name": "Stock left", "field": "stock_g", "was": ["stock"], "type": "number"},
        {"id": "f-2", "field": "state", "type": "status", "choices": [
            {"id": "d-1", "word": "Done"}, {"id": "d-2", "word": "Open"}, {"id": "d-3", "word": "Lost"}]},
        {"id": "f-3", "field": "shelf"},
        {"id": "f-4", "field": "price", "removed": true},
    ]))
}

/// Scenario: types: A folder with properties gets a type
#[test]
fn a_view_of_the_folder_has_the_same_rows() {
    let pages: Vec<(Key, Vec<Field>)> = [
        "stock_g: 300\nstate: Done\nshelf: b",
        "stock: 20\nstate: Open",
        "stock_g: 7\nstate: Finished",
        "state: Lost\nstock_g: 1000",
        "stock: 5\nstate: Late\nprice: 3",
    ]
    .iter()
    .enumerate()
    .map(|(at, front)| (key(&format!("shop/{at}")), fields(&format!("---\n{front}\n---\n"))))
    .collect();
    let rows: Vec<PageRow<'_>> =
        pages.iter().map(|(key, fields)| PageRow { key, title: key.as_str(), fields }).collect();
    let view = |only: serde_json::Value| SavedView {
        id: "v".into(),
        name: "v".into(),
        layout: Layout::Table,
        by: None,
        only: serde_json::from_value::<Option<Condition>>(only).unwrap(),
        sort: vec![Order { property: Some("f-1".into()), down: false }],
        hide: Vec::new(),
        order: Vec::new(),
    };
    let shown = |properties: &[Property], only: serde_json::Value| -> Vec<String> {
        let all = seen(&rows, properties);
        let answer = answered(&rows, &view(only), &all, properties).unwrap();
        answer.groups.iter().flat_map(|group| &group.rows).map(|row| row.key.to_string()).collect()
    };
    let (before, after) = (of_folder(), properties_of_folder(&of_type(), &of_folder()));
    let is = |choice: &str| json!({"property": "f-2", "test": "is", "choice": choice});
    for only in [json!(null), is("d-1"), is("d-2"), is("d-3"), json!({"property": "f-3", "test": "filled"})] {
        let old = shown(&before, only.clone());
        assert!(!old.is_empty());
        if only == is("d-1") {
            // The type knows that these two words are one choice, and the folder did not.
            assert_eq!(shown(&after, only), ["shop/2", "shop/0"]);
        } else {
            assert_eq!(shown(&after, only.clone()), old, "{only}");
        }
    }
    let stock = after.iter().find(|one| one.id == "f-1").unwrap();
    assert_eq!((stock.called(), stock.unit.as_deref()), ("In stock", Some("g")));
    assert!(after.iter().any(|one| one.id == "t-3"), "a price that only the type knows has a column too");
    let named: Vec<_> =
        apart(&of_type(), &of_folder()).into_iter().map(|one| (one.folder, one.of_type)).collect();
    assert_eq!(named, [("Stock left".into(), "In stock".into()), ("state".into(), "state".into())]);
    assert_eq!(apart(&of_type(), &of_type()), []);
}

#[test]
fn for_a_page_the_type_wins() {
    let all = properties_of_page(&of_type(), &of_folder());
    let of = |word: &str| {
        all.iter().filter(|one| !one.removed && one.has(word)).map(|one| one.id.as_str()).collect::<Vec<_>>()
    };
    assert_eq!(of("stock_g"), ["t-1"]);
    assert_eq!(of("stock"), ["t-1"], "an older word of the folder means the same as before");
    assert_eq!((of("state"), of("price"), of("shelf")), (vec!["t-2"], vec!["t-3"], vec!["f-3"]));
    assert_eq!(properties_of_page(&[], &of_folder()), of_folder());
    assert_eq!(properties_of_page(&of_type(), &[]), of_type());
}

/// Scenario: relations: A type came from another space
#[test]
fn a_reference_means_what_it_is_and_then_where_it_stood() {
    let id = |text: &str| -> FactId { serde_json::from_value(serde_json::json!(text)).unwrap() };
    let here = |name: &str, number: &str| Type { at: type_at(name).unwrap(), id: Some(id(number)) };
    let (firm, trashed) = (here("company", "F1-V3H4V3H402"), here("event", "F2-V3H4V3H402"));
    let by_id = |asked: &FactId| match asked {
        one if Some(one) == firm.id.as_ref() => Means::Type(firm.clone()),
        one if Some(one) == trashed.id.as_ref() => Means::Trashed(trashed.clone()),
        _ => Means::Nobody,
    };
    let other = here("firm", "F3-V3H4V3H402");
    let at = |key: &Key| if *key == other.at { Means::Type(other.clone()) } else { Means::Nobody };
    let to = |number: Option<&str>, name: &str| Pointer { key: type_at(name).unwrap(), id: number.map(id) };
    let means = |to: &Pointer| Means::of(to, &by_id, &at);
    assert_eq!(
        means(&to(Some("F1-V3H4V3H402"), "firm")),
        Means::Type(firm.clone()),
        "it has another name now"
    );
    assert_eq!(
        means(&to(Some("F2-V3H4V3H402"), "firm")),
        Means::Trashed(trashed.clone()),
        "no other one steps in"
    );
    assert_eq!(
        means(&to(Some("F9-V3H4V3H402"), "firm")),
        Means::Type(other.clone()),
        "it came from another space"
    );
    assert_eq!(means(&to(None, "firm")), Means::Type(other.clone()));
    let gives = |given: GivenType| Gives::read(&given, means);
    assert_eq!(gives(GivenType::Type(to(None, "firm"))), Gives::Type(other.clone()));
    assert_eq!(gives(GivenType::Type(to(Some("F2-V3H4V3H402"), "event"))), Gives::Trashed(trashed.clone()));
    assert_eq!(gives(GivenType::Type(to(None, "nobody"))), Gives::Nothing);
    assert_eq!(gives(GivenType::Nothing), Gives::Nothing);
}
