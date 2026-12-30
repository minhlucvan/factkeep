use serde_json::{Value, json};

use super::*;
use crate::{Choice, Kind, Status};

#[test]
fn views_are_no_page() {
    let key = |text: &str| Key::parse(text).unwrap();
    assert_eq!(views_of(Some(&key("teas/black"))), key("teas/black/collection.views"));
    assert_eq!(views_of(None), key("collection.views"));
    for place in [None, Some(key("teas"))] {
        let views = views_of(place.as_ref());
        assert!(is_views(&views));
        assert_eq!(place_of_views(&views), place);
    }
    for page in ["teas", "teas/collection.views/x", "teas/my-collection.views", "teas/collection"] {
        assert!(!is_views(&key(page)), "{page}");
    }
}

fn stored(data: Value) -> Fact {
    let artifact = Artifact {
        title: "The views of teas".into(),
        body: Body::Json(data),
        cites: Vec::new(),
        from_file: None,
        trashed: false,
        asks: None,
    };
    Fact::new(artifact.to_value(), Kind::Asserted, Status::Proposed)
}

fn read(data: Value) -> Collection {
    Collection::read(&stored(data)).unwrap().unwrap()
}

fn first_format() -> Value {
    json!({
        "kinds": {"left": "number"},
        "views": [
            {"name": "Low", "layout": "board", "by": "kind",
             "only": [{"field": "left", "test": "under", "value": "100"}, {"field": "note", "test": "filled"}],
             "sort": {"field": "left", "down": true}, "hide": ["note"]},
            {"name": "All", "layout": "table", "only": [{"field": "kind", "test": "is", "value": "green"}],
             "sort": {}},
        ],
    })
}

fn second_format() -> Value {
    json!({
        "format": 2,
        "properties": [
            {"id": "p-7k3m", "name": "Stock left", "field": "stock_g", "was": ["stock"], "type": "number"},
            {"id": "p-1", "field": "status", "type": "status", "choices": [
                {"id": "c-1", "word": "Open"}, {"id": "c-2", "word": "Finished", "was": ["Done"], "removed": true}]},
            {"id": "p-2", "field": "grower", "type": "page", "other_side": "Varieties", "removed": true},
        ],
        "views": [{
            "id": "v-1", "name": "For sale", "layout": "table", "by": "p-1",
            "only": {"all": [
                {"property": "p-1", "test": "is", "choice": "c-1"},
                {"any": [{"property": "p-7k3m", "test": "under", "value": "100"},
                         {"property": "p-7k3m", "test": "missing"}]},
                {"not": {"property": "p-2", "test": "is", "value": "[[people/ana]]"}},
            ]},
            "sort": [{"property": "p-2", "down": false}, {"down": true}], "hide": ["p-2"], "order": ["p-7k3m"],
        }],
    })
}

#[test]
fn the_second_format_comes_back_as_it_was_written() {
    let read = read(second_format());
    assert_eq!(json!(read), second_format());
    assert_eq!(read.properties[0].called(), "Stock left");
    assert_eq!(read.properties[1].called(), "status");
    assert!(read.properties[0].has("stock") && read.properties[0].has("stock_g"));
    assert!(!read.properties[0].has("Stock left"), "a name is no word in the pages");
    assert_eq!(read.properties[1].choice("Done").unwrap().word, "Finished");
    assert_eq!(read.properties[1].choice("done"), None);
}

/// Scenario: properties: An old collection is opened and changed
#[test]
fn an_earlier_program_refuses_the_second_format() {
    assert_eq!(Views::read(&stored(second_format())), None);
    assert!(Views::read(&stored(first_format())).is_some());
    // The program of today does the same with one that comes after it.
    for newer in [json!({"format": 6, "properties": [], "views": []}), json!({"format": 6, "new": 1})] {
        let refused = Collection::read(&stored(newer)).unwrap().unwrap_err().to_string();
        assert!(refused.contains("format 6") && refused.contains("update"), "{refused}");
    }
    for odd in [
        json!({"format": 0, "views": []}),
        json!({"format": "2", "views": []}),
        json!([1]),
        json!({"views": 1}),
    ] {
        assert!(Collection::read(&stored(odd.clone())).unwrap().is_err(), "{odd}");
    }
    assert!(Collection::read(&Fact::new(1, Kind::Asserted, Status::Proposed)).is_none());
}

#[test]
fn the_first_format_names_fields_by_their_words() {
    let read = read(first_format());
    assert_eq!(read.format, 2);
    assert_eq!(read.properties.len(), 1, "only the type that a person set needs an entry");
    assert_eq!(
        (read.properties[0].field.as_str(), read.properties[0].kind),
        ("left", Some(FieldKind::Number))
    );
    let [low, all] = &read.views[..] else { panic!("two views") };
    assert_eq!(low.by.as_deref(), Some("field:kind"));
    assert_eq!(low.hide, ["field:note"]);
    assert_eq!(low.sort, [Order { property: Some("field:left".into()), down: true }]);
    assert_eq!(
        json!(low.only),
        json!({"all": [{"property": "field:left", "test": "under", "value": "100"},
                       {"property": "field:note", "test": "filled"}]})
    );
    assert_eq!(json!(all.only), json!({"property": "field:kind", "test": "is", "value": "green"}));
    assert_eq!(all.sort, [Order { property: None, down: false }]);
    assert_eq!(Property::word_in("field:kind"), Some("kind"));
    assert_eq!(Property::by_word("kind").id, "field:kind");
}

/// Scenario: properties: An old collection is opened and changed
#[test]
fn the_first_change_gives_every_word_an_id() {
    let mut described = read(first_format());
    let mut ids = 0;
    let mut new_id = || {
        ids += 1;
        ids.to_string()
    };
    described.describe(&mut new_id);
    let all = json!(described).to_string();
    assert!(!all.contains("field:"), "{all}");
    let fields: Vec<(&str, &str)> =
        described.properties.iter().map(|one| (one.id.as_str(), one.field.as_str())).collect();
    assert_eq!(
        fields.iter().map(|one| one.1).collect::<Vec<_>>(),
        ["left", "kind", "note"],
        "each has one entry"
    );
    let id = |field: &str| fields.iter().find(|one| one.1 == field).unwrap().0.to_owned();
    assert_eq!(described.views[0].by, Some(id("kind")));
    assert_eq!(described.views[0].hide, [id("note")]);
    assert_eq!(described.views[0].sort[0].property, Some(id("left")));
    assert_eq!(json!(described.views[1].only)["property"], json!(id("kind")));
    assert!(described.views.iter().all(|view| !view.id.is_empty()));
    assert_eq!((described.problem(), described.clash()), (None, None));

    let before = described.clone();
    described.describe(|| panic!("nothing is new"));
    assert_eq!(described, before);
}

#[test]
fn a_word_that_is_described_gets_no_second_entry() {
    let mut collection = read(second_format());
    collection.views[0].by = Some("field:stock".into());
    collection.views[0].hide = vec!["field:colour".into()];
    collection.describe(|| "new".into());
    assert_eq!(collection.views[0].by.as_deref(), Some("p-7k3m"), "an older word is that property");
    assert_eq!(collection.views[0].hide, ["new"]);
    assert_eq!(collection.properties.len(), 4);
}

/// Scenario: collection-views: A question without end
#[test]
fn a_view_has_a_limit() {
    let one = || {
        Condition::One(Ask { property: "p-1".into(), test: Test::Filled, value: String::new(), choice: None })
    };
    let view = |only: Condition| {
        let mut collection = read(second_format());
        collection.views[0].only = Some(only);
        collection
    };
    let deep = |levels: usize| (0..levels).fold(one(), |inner, _| Condition::Any(vec![inner]));
    let many = |many: usize| Condition::All((0..many).map(|_| one()).collect());
    for good in [one(), many(50), deep(4), Condition::Not(Box::new(deep(3)))] {
        assert_eq!(view(good).problem(), None);
    }
    for (bad, limit) in [
        (many(51), "50"),
        (Condition::All(vec![many(25), many(26)]), "50"),
        (deep(5), "4"),
        (Condition::Not(Box::new(deep(4))), "4"),
    ] {
        let collection = view(bad);
        let problem = collection.problem().expect("it is too much");
        assert!(problem.contains(limit) && problem.contains("For sale"), "{problem}");
        assert!(Collection::read(&stored(json!(collection))).unwrap().is_err());
    }
    for empty in [Condition::All(Vec::new()), Condition::Not(Box::new(Condition::Any(Vec::new())))] {
        assert!(view(empty).problem().is_some(), "a group without a condition says nothing");
    }
}

#[test]
fn nothing_is_there_twice() {
    let good = read(second_format());
    assert_eq!(good.clash(), None);
    type Change = fn(&mut Collection);
    let changes: [(&str, Change); 6] = [
        ("p-1", |all| all.properties[0].id = "p-1".into()),
        ("stock", |all| all.properties[1].field = "stock".into()),
        ("status", |all| all.properties[0].was.push("status".into())),
        ("c-1", |all| all.properties[1].choices[1].id = "c-1".into()),
        ("Open", |all| {
            let choice = &mut all.properties[1].choices[1];
            *choice = Choice { was: vec!["Open".into()], removed: false, ..choice.clone() };
        }),
        ("v-1", |all| all.views.push(all.views[0].clone())),
    ];
    // What was removed gives its words free, and never its id.
    let mut again = good.clone();
    again.properties.push(Property { id: "p-9".into(), field: "grower".into(), ..Property::default() });
    assert_eq!(again.clash(), None);
    for (named, change) in changes {
        let mut collection = good.clone();
        change(&mut collection);
        let clash = collection.clash().unwrap_or_else(|| panic!("{named} is there twice"));
        assert!(clash.contains(&format!("`{named}`")), "{clash}");
        // Someone may have written it by hand, so it is still read.
        assert!(Collection::read(&stored(json!(collection))).unwrap().is_ok(), "{named}");
    }
}

/// A type with one property for each of these: its field, its kind and its meaning.
fn meaning(all: Value) -> Collection {
    let property = |(at, one): (usize, &Value)| json!({"id": format!("p-{at}"), "field": one[0], "type": one[1], "means": one[2]});
    let properties: Vec<Value> = all.as_array().unwrap().iter().enumerate().map(property).collect();
    read(json!({"format": 2, "properties": properties}))
}

/// Scenario: types: Two properties with one meaning
#[test]
fn a_meaning_is_there_once() {
    let mut two = meaning(json!([["next_delivery", "date", "when"], ["best_before", "date", "when"]]));
    let why = two.clash().unwrap();
    for word in ["`when`", "next_delivery", "best_before"] {
        assert!(why.contains(word), "{why}");
    }
    assert_eq!(two.meaning(Means::When), None, "nobody can say which one counts");
    two.properties[0].removed = true;
    assert_eq!(two.clash(), None);
    assert_eq!(two.meaning(Means::When).unwrap().field, "best_before");
    assert_eq!(two.meaning(Means::Until), None);
}

#[test]
fn a_meaning_needs_a_fitting_kind() {
    for (kind, means, fits) in [
        ("date", "when", true),
        ("date_time", "until", true),
        ("who", "who", true),
        ("status", "status", true),
        ("choice", "status", true),
        ("number", "amount", true),
        ("page", "part_of", true),
        ("number", "when", false),
        ("words", "amount", false),
        ("many", "status", false),
        ("page", "who", false),
    ] {
        let one = meaning(json!([["x", kind, means]]));
        assert_eq!(one.clash().is_none(), fits, "{kind} {means}: {:?}", one.clash());
        assert_eq!(one.meaning(one.properties[0].means.unwrap()).is_some(), fits, "{kind} {means}");
    }
    let mut bare = meaning(json!([["price", "number", "amount"]]));
    bare.properties[0].kind = None;
    assert!(bare.clash().unwrap().contains("`number`"), "it says what would fit: {:?}", bare.clash());
}

/// The file of today has none of the new words, and gets none by being read.
#[test]
fn a_file_of_today_stays_as_it_is() {
    for data in [second_format(), json!({"format": 2})] {
        let read = read(data.clone());
        assert_eq!(read.clash(), None);
        for property in &read.properties {
            assert_eq!((property.means, &property.unit, property.only_one), (None, &None, false));
        }
        let mut back = serde_json::to_value(&read).unwrap();
        for word in ["properties", "views"] {
            if data.get(word).is_none() {
                back.as_object_mut().unwrap().remove(word);
            }
        }
        assert_eq!(back, data);
    }
}

#[test]
fn limits_are_kept_as_written() {
    let data = json!({"format": 2, "properties": [
        {"id": "p-1", "field": "price", "type": "number", "means": "amount", "unit": "EUR", "min": 0, "max": 99.5, "only_one": true},
    ]});
    assert_eq!(serde_json::to_value(read(data.clone())).unwrap(), data);
}

#[test]
fn the_words_of_kinds_and_meanings_are_those_of_the_file() {
    use FieldKind::{Check, Choice, Date, DateTime, File, Many, Number, Page, Status, Who, Words};
    for kind in [Words, Number, Date, Check, Choice, Many, Page, Status, DateTime, Who, File] {
        assert_eq!(serde_json::to_value(kind).unwrap(), kind.word());
    }
    for means in [Means::When, Means::Until, Means::Who, Means::Status, Means::Amount, Means::PartOf] {
        assert_eq!(serde_json::to_value(means).unwrap(), means.word());
    }
}

/// Scenario: page-look: The list is wrong
#[test]
fn an_order_never_makes_the_views_unreadable() {
    let data = json!({"format": 2, "pages": ["F1-X", "no id at all", "", "F1-X"], "views": [{"id": "v", "name": "All", "layout": "table"}]});
    let read: Collection = Collection::from_data(data.clone()).unwrap();
    assert_eq!((read.views.len(), read.pages.len()), (1, 4));
    assert_eq!((serde_json::to_value(&read).unwrap(), read.clash()), (data, None));
    let long = Collection { pages: vec!["F1-X".into(); 1_001], ..Collection::default() };
    assert!(long.clash().unwrap().contains("at most 1000"));
    assert_eq!(long.problem(), None, "it is read all the same");
}

/// Scenario: types: What gets no type from its folder
/// Scenario: relations: A supplier that is a product
#[test]
fn a_folder_gives_a_type_and_a_property_leads_to_one() {
    let read = |gives: Value, to: Value, kind: &str| -> Option<String> {
        let property = json!({"id": "p-1", "field": "supplier", "type": kind, "to": to});
        let data = json!({"format": 2, "gives": gives, "properties": [property]});
        let read: Collection = Collection::from_data(data.clone()).unwrap();
        assert_eq!(serde_json::to_value(&read).unwrap(), data);
        read.clash()
    };
    let to = |key: &str| json!({"key": key});
    let given = |key: &str| json!({"type": {"key": key}});
    assert_eq!(read(json!("nothing"), to("types/firm"), "page"), None);
    assert_eq!(read(given("types/product"), to("types/firm"), "page"), None);
    let clash = |gives, link, kind| read(gives, link, kind).unwrap();
    assert!(clash(given("teas"), to("types/firm"), "page").contains("`teas` is no type"));
    assert!(clash(given("types/product"), to("firms/ito"), "page").contains("`firms/ito` is no type"));
    assert!(clash(given("types/product"), to("types/firm"), "number").contains("give it the type `page`"));
}

/// Scenario: page-look: A person makes a page wide
#[test]
fn what_nobody_chose_is_not_written() {
    let data = json!({"format": 2, "page": {"font": "mono", "locked": true}});
    let read: Collection = Collection::from_data(data.clone()).unwrap();
    assert_eq!(read.page, Frame { font: Some(Font::Mono), locked: true, ..Frame::default() });
    assert_eq!(serde_json::to_value(&read).unwrap(), data);
    let plain: Collection = Collection::from_data(json!({"format": 2, "page": {}})).unwrap();
    assert_eq!(serde_json::to_value(&plain).unwrap(), json!({"format": 2}));
    assert!(Collection::from_data(json!({"format": 2, "page": {"font": "url(x)"}})).is_err());
}

#[test]
fn everything_that_a_view_asks_is_found_and_can_be_replaced() {
    let ask = |value: &str| json!({"property": "made-of", "test": "is", "value": value});
    let only = |first: &str| json!({"all": [ask(first), {"any": [ask("[[elm]]"), {"not": {"all": [ask(first)]}}]}, {"not": ask("[[oak]]")}]});
    let view = |first: &str| json!({"id": "a", "name": "All", "layout": "table", "only": only(first)});
    let mut read: SavedView = serde_json::from_value(view("[[ash]]")).unwrap();
    let mut found = Vec::new();
    read.each_ask(|ask| {
        found.push(ask.value.clone());
        if ask.value == "[[ash]]" {
            ask.value = "hidden".into();
        }
    });
    assert_eq!(found, ["[[ash]]", "[[elm]]", "[[ash]]", "[[oak]]"]);
    assert_eq!(read, serde_json::from_value(view("hidden")).unwrap());
    let mut plain: SavedView =
        serde_json::from_value(json!({"id": "a", "name": "All", "layout": "table"})).unwrap();
    plain.each_ask(|_| panic!("it asks nothing"));
}

/// Scenario: page-kinds: A program of before meets a kind
#[test]
fn only_what_a_kind_adds_needs_the_third_format() {
    let plain = read(second_format());
    assert_eq!(plain.needs(), 2, "a folder of 0.1 stays readable for 0.1");
    let mut needed = plain.clone();
    needed.properties[0].needed = true;
    assert_eq!(needed.needs(), 3);
    let does = json!({
        "format": 3,
        "properties": [{"id": "p-1", "field": "stock", "type": "number", "needed": true}],
        "kind": {
            "does": [{"id": "s-1", "words": "When Stock falls below 100, order again", "on": true, "rule": {
                "when": {"becomes": {"property": "p-1", "test": "under", "value": "100"}},
                "then": {"task": {"words": "Order again", "for": {"is": "agents/stock"}}}}}],
            "works": ["agents/stock"], "at": [290, 40], "set": "A shop"},
    });
    assert_eq!(json!(read(does.clone())), does);
    assert_eq!(read(does).needs(), 3);
}

/// Scenario: computed-values: A program of before meets a worked-out value
#[test]
fn what_is_worked_out_needs_the_fourth_format() {
    let all = json!({
        "format": 4,
        "properties": [
            {"id": "p-1", "field": "stock", "type": "number", "unit": "g"},
            {"id": "p-2", "field": "good", "type": "number", "unit": "g", "formula": "{p-1} / 2"},
            {"id": "p-3", "field": "kept", "type": "number", "from": {"kind": {"key": "types/batch"}, "through": "b-1",
                "how": "sum", "field": "b-2", "only": {"property": "b-3", "test": "is", "value": "Sent"}}},
        ],
        "kind": {"checks": [{"id": "c-1", "words": "There is some.", "holds": "{p-1} > 0"}]},
    });
    let read = read(all.clone());
    assert_eq!(json!(read), all);
    assert_eq!((read.needs(), read.clash(), read.kind.problem()), (4, None, None));
    let mut none = read.clone();
    none.properties.truncate(1);
    assert_eq!(none.needs(), 4, "an earlier program would not ask the check");
    none.kind.checks.clear();
    assert_eq!(none.needs(), 2);

    let clash = |change: &dyn Fn(&mut Collection)| {
        let mut all = read.clone();
        change(&mut all);
        all.clash().or_else(|| all.kind.problem()).unwrap_or_default()
    };
    for (says, change) in [
        (
            "choose one of them",
            &(|all: &mut Collection| all.properties[2].formula = Some("1".into()))
                as &dyn Fn(&mut Collection),
        ),
        ("write a check instead", &|all| all.properties[1].needed = true),
        ("write a check instead", &|all| all.properties[1].max = Some(3.into())),
        ("this is none", &|all| {
            all.properties[2].from.as_mut().unwrap().kind.key = Key::parse("batch").unwrap()
        }),
        ("for a count of the pages name none", &|all| all.properties[2].from.as_mut().unwrap().field = None),
        ("for a count of the pages name none", &|all| {
            all.properties[2].from.as_mut().unwrap().how = AddUp::Count
        }),
        ("empty group", &|all| {
            all.properties[2].from.as_mut().unwrap().only = Some(Condition::All(Vec::new()))
        }),
        ("there twice", &|all| all.kind.checks.push(all.kind.checks[0].clone())),
        ("has a formula", &|all| all.kind.checks[0].holds = " ".into()),
        ("has a formula", &|all| all.kind.checks[0].words = String::new()),
    ] {
        let found = clash(change);
        assert!(found.contains(says), "{says}: {found}");
    }
    let mut removed = read.clone();
    removed.properties[1] = Property { needed: true, removed: true, ..removed.properties[1].clone() };
    assert_eq!(removed.clash(), None);
}

/// Scenario: agents-as-pages: A person gives an agent an icon
#[test]
fn only_a_look_needs_the_newest_format() {
    let look = |format: u64| json!({"format": format, "page": {"look": {"icon": "book"}}});
    let mut read: Collection = Collection::from_data(look(5)).unwrap();
    assert_eq!((read.needs(), serde_json::to_value(&read).unwrap()), (Collection::LOOKS, look(5)));
    read.page.look = crate::Face::default();
    assert_eq!(read.needs(), Collection::FORMAT);
    assert!(Collection::from_data(json!({"format": 6})).unwrap_err().contains("update Factkeep"));
}
