//! What a view works out, and what it says of the rest.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Choice, FieldKind, Key, Pointer, type_at};
use serde_json::{Value, json};

use super::*;
use crate::fields::fields;
use crate::{Field, FieldValue, Lack, LeftOut, Worked};

fn property(id: &str, name: &str, kind: FieldKind) -> Property {
    Property {
        id: id.into(),
        name: Some(name.into()),
        field: name.to_lowercase(),
        kind: Some(kind),
        ..Property::default()
    }
}

/// An invoice of the invented Larkmoor Seeds. What is open is worked out.
fn invoice() -> Vec<Property> {
    let choice = |word: &str| Choice { id: word.into(), word: word.into(), ..Choice::default() };
    let euro = |one: Property| Property { unit: Some("EUR".into()), ..one };
    let person =
        |one: Property| Property { to: type_at("person").map(|key| Pointer { id: None, key }), ..one };
    vec![
        euro(property("i1", "Amount", FieldKind::Number)),
        Property {
            choices: ["Sent", "Late", "Paid"].map(choice).into(),
            ..property("i2", "State", FieldKind::Status)
        },
        property("i3", "Due", FieldKind::Date),
        person(property("i4", "Who", FieldKind::Who)),
        property("i5", "Tags", FieldKind::Many),
        Property { formula: Some("{i1} - 1".into()), ..euro(property("i6", "Open", FieldKind::Number)) },
    ]
}

fn page(key: &str, kind: &str, front: &str) -> ViewThing {
    ViewThing {
        key: Key::parse(key).unwrap(),
        kind: Some(kind.into()),
        fixed: vec![Field { name: "title".into(), held: FieldValue::One(key.into()) }],
        fields: fields(&format!("---\n{front}\n---\n")),
        worked: BTreeMap::new(),
        then: ViewThen::default(),
    }
}

fn open(value: Result<usize, Lack>, partly: Option<(&str, usize)>, page: ViewThing) -> ViewThing {
    let number = |number: usize| {
        let front = fields(&format!("---\nopen: {number}\n---\n"));
        crate::written(&property("i6", "Open", FieldKind::Number), &front).value
    };
    let partly = partly.map(|(name, empty)| (name.to_owned(), LeftOut { empty, unread: 0 }));
    let worked = Worked {
        value: value.map_err(|lack| BTreeSet::from([lack])).and_then(number),
        partly: partly.into_iter().collect(),
        rounded: false,
    };
    ViewThing { worked: BTreeMap::from([("i6".into(), worked)]), ..page }
}

fn invoices() -> Vec<ViewThing> {
    vec![
        page("people/ana", "person", "load: 20"),
        page("people/ben", "person", "load: 40"),
        page(
            "bills/a",
            "invoice",
            "amount: 0.1\nstate: Late\ndue: 2026-12-28\nwho: people/ana\ntags: [seed, tool]",
        ),
        page(
            "bills/b",
            "invoice",
            "amount: 0.2\nstate: Sent\ndue: 2026-12-31\nwho: \"[[people/ana|Ana]]\"\ntags: [seed]",
        ),
        page("bills/c", "invoice", "amount: 0.3\nstate: Sent\ndue: 2027-01-03\nwho: \"[[people/anna]]\""),
        page("bills/d", "invoice", "state: Paid\nwho: people/ben"),
        page("bills/e", "invoice", "amount: soon\ndue: 2026-02-01"),
    ]
}

fn results(pages: &[ViewThing], only: Value, work: Value) -> BTreeMap<String, ViewResult> {
    results_on(None, pages, only, work)
}

/// The same on this page. The read `few` takes its rows from `all`.
fn results_on(
    this: Option<&str>,
    pages: &[ViewThing],
    only: Value,
    work: Value,
) -> BTreeMap<String, ViewResult> {
    let (invoices, people) = (invoice(), [property("p1", "Load", FieldKind::Number)]);
    let kinds = [
        ViewSource { word: "invoice", called: "Invoice", properties: &invoices },
        ViewSource { word: "person", called: "Person", properties: &people },
    ];
    let world = ViewWorld { kinds: &kinds, places: &[], view: &|_| None };
    let old = Key::parse("people/anna").unwrap();
    let now = |key: &Key| (*key == old).then(|| Key::parse("people/ana").unwrap());
    let leads = |_: &Key, word: &str| {
        let key = Key::parse(word.trim_matches(['[', ']']).split('|').next()?).ok()?;
        Some(now(&key).unwrap_or(key))
    };
    let land = ViewLand {
        pages,
        tasks: &[],
        journal: &[],
        facts: &[],
        now: &now,
        leads: &leads,
        gone: &[],
        over: &BTreeMap::new(),
    };
    let this = this.map(|this| Key::parse(this).unwrap());
    let reader = ViewReader { me: None, today: "2026-12-29", this: this.as_ref(), set: &BTreeMap::new() };
    let fields = ["title", "Amount", "State", "Due", "Who", "Tags", "Open", "Who.Load"];
    let view = json!({
        "view": 1, "title": "Bills", "on": "invoice", "show": [], "work": work,
        "read": {
            "all": { "kind": "invoice", "only": only, "fields": fields },
            "few": { "read": "all", "fields": ["title"] },
        },
    });
    let view = serde_json::from_value(view).unwrap();
    let rows = view_rows(&view, &world, &land, &reader).unwrap();
    view_results(&view, &world, &rows).unwrap()
}

/// One thing worked out of all invoices.
fn one(pages: &[ViewThing], work: Value) -> ViewResult {
    results(pages, json!([]), json!({ "it": work })).remove("it").unwrap()
}

fn said(added: &ViewAdded) -> String {
    match &added.worked.value {
        Ok(got) => got.to_string(),
        Err(lacks) => lacks.iter().map(ToString::to_string).collect::<Vec<_>>().join(", "),
    }
}

/// A group in words, with its value.
type Told = (Result<String, ViewLack>, String);

fn some(all: &[(Result<&str, ViewLack>, &str)]) -> Vec<Told> {
    all.iter().map(|(of, value)| (of.map(str::to_owned), (*value).to_owned())).collect()
}

fn groups(result: &ViewResult) -> (Vec<Told>, usize) {
    let Ok(ViewGives::Groups { groups, in_several }) = &result.gives else { panic!("{result:?}") };
    (groups.iter().map(|one| (one.of.clone(), said(&one.added))).collect(), *in_several)
}

/// The groups, where each row has one at most.
fn grouped(pages: &[ViewThing], work: Value) -> Vec<Told> {
    let (all, in_several) = groups(&one(pages, work));
    assert_eq!(in_several, 0);
    all
}

/// Scenario: view-reading: Nothing there
#[test]
fn a_sum_is_exact_and_says_what_it_left_out() {
    let sum = one(&invoices(), json!({ "of": "all", "how": "sum", "field": "Amount" }));
    let Ok(ViewGives::One(added)) = &sum.gives else { panic!("{sum:?}") };
    assert_eq!((said(added).as_str(), sum.unit.as_deref()), ("0.6", Some("EUR")));
    assert_eq!(added.rows, 5);
    assert_eq!(added.without, BTreeMap::from([(ViewLack::Empty, 1), (ViewLack::Unclear, 1)]));
    let count = one(&invoices(), json!({ "of": "all", "how": "count" }));
    let Ok(ViewGives::One(added)) = &count.gives else { panic!("{count:?}") };
    assert_eq!((said(added).as_str(), &count.unit, added.without.len()), ("5", &None, 0));
    // The first and the last day.
    for (how, day) in [("smallest", "2026-02-01"), ("largest", "2027-01-03")] {
        let day_of = one(&invoices(), json!({ "of": "all", "how": how, "field": "Due" }));
        let Ok(ViewGives::One(added)) = &day_of.gives else { panic!("{day_of:?}") };
        assert_eq!(said(added), day);
    }
}

/// Scenario: view-reading: One person written in several ways
#[test]
fn groups_stand_in_the_order_that_people_know() {
    let all = invoices();
    let count = |by: &str| grouped(&all, json!({ "of": "all", "how": "count", "by": by }));
    let nothing = Err(ViewLack::Empty);
    assert_eq!(
        count("State"),
        some(&[(Ok("Sent"), "2"), (Ok("Late"), "1"), (Ok("Paid"), "1"), (nothing, "1")])
    );
    // One person, written in three ways and once by an address that they left.
    assert_eq!(count("Who"), some(&[(Ok("people/ana"), "3"), (Ok("people/ben"), "1"), (nothing, "1")]));
    let each = |each: &str| {
        let work = json!({ "of": "all", "how": "sum", "field": "Amount", "by": "Due", "each": each });
        grouped(&all, work)
    };
    let unread = "Amount cannot be read on 1 page, and no other has it";
    let none = "no page has Amount";
    assert_eq!(
        each("month"),
        some(&[(Ok("2026-02"), unread), (Ok("2026-12"), "0.3"), (Ok("2027-01"), "0.3"), (nothing, none)])
    );
    // The last week of the year goes on in the next one.
    assert_eq!(each("week"), some(&[(Ok("2026-01-26"), unread), (Ok("2026-12-28"), "0.6"), (nothing, none)]));
}

#[test]
fn shares_are_of_the_whole() {
    let all = invoices();
    let shares = one(&all, json!({ "of": "all", "how": "share", "field": "Amount", "by": "State" }));
    assert_eq!(shares.unit.as_deref(), Some("%"));
    let (shares, _) = groups(&shares);
    let words: Vec<&str> = shares.iter().map(|(_, value)| value.as_str()).collect();
    assert_eq!(&words[..2], ["83.3333333333", "16.6666666667"]);
    let rows = grouped(&all, json!({ "of": "all", "how": "share", "by": "State" }));
    assert_eq!(rows.iter().map(|(_, value)| value.as_str()).collect::<Vec<_>>(), ["40", "20", "20", "20"]);
}

/// Scenario: view-reading: A row in two groups
#[test]
fn a_row_with_several_values_is_in_each_group_and_once_in_the_whole() {
    let all = invoices();
    let shares = one(&all, json!({ "of": "all", "how": "share", "field": "Amount", "by": "Tags" }));
    let (groups, in_several) = groups(&shares);
    assert_eq!(groups[..2], some(&[(Ok("seed"), "50"), (Ok("tool"), "16.6666666667")]));
    assert_eq!(in_several, 1);
    // The same word twice is one.
    let twice = [page("bills/z", "invoice", "amount: 2\ntags: [seed, seed]")];
    let sums = grouped(&twice, json!({ "of": "all", "how": "sum", "field": "Amount", "by": "Tags" }));
    assert_eq!(sums, some(&[(Ok("seed"), "2")]));
}

/// Scenario: view-reading: A sum over a relation
#[test]
fn what_is_worked_out_is_added_and_the_old_value_in_the_page_never_counts() {
    let all = [
        open(Ok(3), None, page("bills/a", "invoice", "amount: 4\nstate: Sent\nopen: 999")),
        open(Ok(5), Some(("Payments", 2)), page("bills/b", "invoice", "amount: 6\nstate: Late")),
        open(Err(Lack::Missing("Amount".into())), None, page("bills/c", "invoice", "state: Late")),
        // Whoever gave it forgot to work it out.
        page("bills/d", "invoice", "amount: 9\nopen: 999"),
    ];
    let sum = one(&all, json!({ "of": "all", "how": "sum", "field": "Open" }));
    let Ok(ViewGives::One(added)) = &sum.gives else { panic!("{sum:?}") };
    assert_eq!((said(added).as_str(), sum.unit.as_deref()), ("8", Some("EUR")));
    assert_eq!(added.without, BTreeMap::from([(ViewLack::Empty, 1), (ViewLack::Unclear, 1)]));
    // What a sum within it left out goes along.
    assert_eq!(added.worked.partly["Payments"], LeftOut { empty: 2, unread: 0 });
    // A condition and a group ask the same value.
    let over = json!([{ "property": "Open", "test": "over", "value": 4 }]);
    let asked = results(&all, over, json!({ "it": { "of": "all", "how": "count" } }));
    let Ok(ViewGives::One(added)) = &asked["it"].gives else { panic!("{asked:?}") };
    assert_eq!(said(added), "1");
    let open = |why| ("Open".to_owned(), why);
    assert_eq!(
        asked["it"].left_out,
        BTreeMap::from([(open(ViewLack::Empty), 1), (open(ViewLack::Unclear), 1)])
    );
}

/// Scenario: view-reading: A row that a partial sum judges
#[test]
fn it_is_said_once_that_partial_sums_judged_some_rows() {
    let partly = Some(("Payments", 2));
    let all = [
        open(Ok(3), partly, page("bills/a", "invoice", "amount: 4\nstate: Sent")),
        open(Ok(5), partly, page("bills/b", "invoice", "amount: 6\nstate: Late")),
        open(Ok(9), None, page("bills/c", "invoice", "amount: 10\nstate: Paid")),
    ];
    let ask = |property: &str, test: &str, value: &str| json!({ "property": property, "test": test, "value": value });
    let count = |only: Value| {
        let result =
            results(&all, only, json!({ "it": { "of": "all", "how": "count" } })).remove("it").unwrap();
        let Ok(ViewGives::One(added)) = &result.gives else { panic!("{result:?}") };
        (said(added), result.judged_partly.into_iter().collect::<Vec<_>>())
    };
    let open = || vec!["Open".to_owned()];
    // Two rows are judged by such a sum, and one name says it.
    assert_eq!(count(json!([ask("Open", "under", "9")])), ("2".into(), open()));
    // Also if it is the reason that they are not there.
    assert_eq!(count(json!([ask("Open", "over", "8")])), ("1".into(), open()));
    // Not if something else decides, whatever the order is.
    let (over, paid) = (ask("Open", "over", "1"), ask("State", "is", "Paid"));
    assert_eq!(count(json!([over, paid])), ("1".into(), vec![]));
    assert_eq!(count(json!([paid, over])), ("1".into(), vec![]));
    let not_paid = ask("State", "is_not", "Paid");
    assert_eq!(count(json!([{ "any": [over, not_paid] }])), ("3".into(), vec![]));
    assert_eq!(count(json!([{ "any": [over, paid] }])), ("3".into(), open()));
    // That there is a sum hangs on nothing that it left out.
    assert_eq!(count(json!([{ "property": "Open", "test": "filled" }])), ("3".into(), vec![]));
    // The sum can stand on the open page, and the rows can come by another read.
    for (this, says) in [("bills/a", open()), ("bills/c", vec![])] {
        let work = json!({ "it": { "of": "few", "how": "count" } });
        let result = results_on(Some(this), &all, json!([ask("Amount", "over", "{this.Open}")]), work);
        assert_eq!(result["it"].judged_partly.iter().cloned().collect::<Vec<_>>(), says, "{this}");
    }
}

/// Scenario: view-reading: The other page is hidden
#[test]
fn a_sum_says_that_a_page_is_out_of_sight() {
    let without: Vec<_> = invoices().into_iter().filter(|page| page.key.as_str() != "people/ben").collect();
    let sum = one(&without, json!({ "of": "all", "how": "largest", "field": "Who.Load" }));
    let Ok(ViewGives::One(added)) = &sum.gives else { panic!("{sum:?}") };
    assert_eq!(said(added), "20");
    assert_eq!(added.without, BTreeMap::from([(ViewLack::Empty, 1), (ViewLack::OutOfSight, 1)]));
    let count = grouped(&without, json!({ "of": "all", "how": "count", "by": "Who.Load" }));
    assert_eq!(count[1..], some(&[(Err(ViewLack::Empty), "1"), (Err(ViewLack::OutOfSight), "1")]));
}

/// Scenario: view-reading: Too many rows
#[test]
fn a_part_has_no_sum_and_its_count_is_that_of_all() {
    let all: Vec<_> =
        (0..=ViewFile::MOST_ROWS).map(|one| page(&format!("bills/n{one}"), "invoice", "amount: 1")).collect();
    let work = json!({
        "count": { "of": "all", "how": "count" },
        "sum": { "of": "all", "how": "sum", "field": "Amount" },
        "states": { "of": "all", "how": "count", "by": "State" },
    });
    let results = results(&all, json!([]), work);
    let Ok(ViewGives::One(added)) = &results["count"].gives else { panic!("{results:?}") };
    assert_eq!((said(added).as_str(), added.rows), ("10001", 10_001));
    for name in ["sum", "states"] {
        assert!(results[name].gives.as_ref().unwrap_err().contains("10,001 rows"), "{name}");
    }
}
