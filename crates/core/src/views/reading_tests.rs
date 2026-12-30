//! What a view reads, for whom, and what it says of the rest.

use std::collections::BTreeMap;

use factkeep_contract::{FieldKind, Key, Pointer, type_at};
use serde_json::{Value, json};

use super::*;
use crate::fields::fields;
use crate::{Field, FieldValue};

fn property(id: &str, name: &str, kind: FieldKind) -> Property {
    Property {
        id: id.into(),
        name: Some(name.into()),
        field: name.to_lowercase(),
        kind: Some(kind),
        ..Property::default()
    }
}

fn to(kind: &str, property: Property) -> Property {
    Property { to: type_at(kind).map(|key| Pointer { id: None, key }), ..property }
}

fn job() -> Vec<Property> {
    vec![
        to("person", property("j1", "Who", FieldKind::Who)),
        property("j2", "Hours", FieldKind::Number),
        property("j3", "Until", FieldKind::Date),
        to("variety", property("j4", "About", FieldKind::Page)),
    ]
}

fn page(key: &str, kind: &str, front: &str) -> ViewThing {
    let title = key.rsplit('/').next().unwrap().to_owned();
    ViewThing {
        key: Key::parse(key).unwrap(),
        kind: Some(kind.into()),
        fixed: vec![Field { name: "title".into(), held: FieldValue::One(title) }],
        fields: fields(&format!("---\n{front}\n---\n")),
        worked: BTreeMap::new(),
        then: ViewThen::default(),
    }
}

/// The invented office of Larkmoor Seeds.
fn office() -> Vec<ViewThing> {
    vec![
        page("people/ana", "person", "load: 20"),
        page("people/ben", "person", "load: 40"),
        page("seeds/tomato", "variety", "stock: 80"),
        page(
            "jobs/a-sow",
            "job",
            "who: \"[[people/ana]]\"\nhours: 5\nuntil: 2026-12-30\nabout: \"[[seeds/tomato]]\"",
        ),
        page("jobs/b-pack", "job", "who: people/ben\nhours: 9\nuntil: 2027-02-01"),
        page("jobs/c-call", "job", "who: \"[[people/ben|Ben]]\"\nuntil: 2026-12-28"),
        page("jobs/d-tidy", "job", "hours: 2"),
    ]
}

struct Look<'a> {
    pages: &'a [ViewThing],
    me: Option<&'a str>,
    this: Option<&'a str>,
    set: &'a [(&'a str, &'a str)],
}

const ANA: Look<'_> = Look { pages: &[], me: Some("people/ana"), this: None, set: &[] };

fn read(data: Value, look: &Look<'_>) -> Result<BTreeMap<String, ViewRows>, String> {
    let (jobs, people) = (job(), [property("j2", "Load", FieldKind::Number)]);
    let varieties = [property("v1", "Stock", FieldKind::Number)];
    let kinds = [
        ViewSource { word: "job", called: "Job", properties: &jobs },
        ViewSource { word: "person", called: "Person", properties: &people },
        ViewSource { word: "variety", called: "Variety", properties: &varieties },
    ];
    let world = ViewWorld { kinds: &kinds, places: &[], view: &|_| None };
    let old = Key::parse("people/benjamin").unwrap();
    let now = |key: &Key| (*key == old).then(|| Key::parse("people/ben").unwrap());
    // As the app reads a link, and here also by one title.
    let leads = |_: &Key, word: &str| {
        let inside = word.trim_matches(['[', ']']).split('|').next()?;
        let key = Key::parse(if inside == "Our Tomato" { "seeds/tomato" } else { inside }).ok()?;
        Some(now(&key).unwrap_or(key))
    };
    let land = ViewLand {
        pages: look.pages,
        tasks: &[],
        journal: &[],
        facts: &[],
        now: &now,
        leads: &leads,
        gone: &[],
        over: &BTreeMap::new(),
    };
    let this = look.this.map(|this| Key::parse(this).unwrap());
    let set = look.set.iter().map(|(name, words)| ((*name).to_owned(), (*words).to_owned())).collect();
    let reader = ViewReader { me: look.me, today: "2026-12-29", this: this.as_ref(), set: &set };
    let mut data = data;
    data["view"] = json!(1);
    data["title"] = json!("Mine");
    data["show"] = json!([]);
    view_rows(&serde_json::from_value(data).unwrap(), &world, &land, &reader)
}

/// The rows of `jobs` with these conditions, and what was left out.
fn jobs(only: Value, look: &Look<'_>) -> (Vec<String>, Vec<(String, ViewLack, usize)>) {
    let view = json!({
        "can_set": { "days": { "type": "number", "start": 7 }, "whose": { "type": "who" } },
        "read": { "jobs": { "kind": "job", "only": only, "fields": ["title"] } },
    });
    let mut all = read(view, look).unwrap();
    let rows = all.remove("jobs").unwrap();
    let names =
        rows.rows.iter().map(|row| row.from.as_str().rsplit('/').next().unwrap().to_owned()).collect();
    (names, rows.left_out.into_iter().map(|((name, why), many)| (name, why, many)).collect())
}

fn ask(property: &str, test: &str, value: &str) -> Value {
    json!({ "property": property, "test": test, "value": value })
}

#[test]
fn conditions_know_who_looks_and_when() {
    let office = office();
    let ana = Look { pages: &office, ..ANA };
    let names = |only: Value, look: &Look<'_>| jobs(only, look).0;
    assert_eq!(names(json!([ask("Who", "is", "{me}")]), &ana), ["a-sow"]);
    // Three ways to write the same person, and an address that they left.
    let ben = Look { me: Some("people/ben"), pages: &office, ..ANA };
    assert_eq!(names(json!([ask("Who", "is", "{me}")]), &ben), ["b-pack", "c-call"]);
    assert_eq!(names(json!([ask("Who", "is", "people/benjamin")]), &ben), ["b-pack", "c-call"]);
    // Where nobody looks, nothing is theirs.
    let nobody = Look { me: None, pages: &office, ..ANA };
    assert_eq!(names(json!([ask("Who", "is", "{me}")]), &nobody), [""; 0]);
    assert_eq!(names(json!([ask("Until", "under", "{today}")]), &ana), ["c-call"]);
    assert_eq!(names(json!([ask("Until", "under", "{today+days}")]), &ana), ["a-sow", "c-call"]);
    let far = Look { set: &[("days", "60")], pages: &office, ..ANA };
    assert_eq!(names(json!([ask("Until", "under", "{today+days}")]), &far), ["a-sow", "b-pack", "c-call"]);
    assert_eq!(names(json!([ask("Until", "over", "{today-1}")]), &ana), ["a-sow", "b-pack"]);
    // Until somebody sets it, it does not count.
    assert_eq!(names(json!([ask("Who", "is", "{whose}")]), &ana).len(), 4);
    let set = Look { set: &[("whose", "people/ana")], pages: &office, ..ANA };
    assert_eq!(names(json!([ask("Who", "is", "{whose}")]), &set), ["a-sow"]);
}

#[test]
fn a_view_on_a_page_reads_what_leads_to_it() {
    let office = office();
    let on = Look { this: Some("seeds/tomato"), pages: &office, ..ANA };
    assert_eq!(jobs(json!([ask("About", "is", "{this}")]), &on).0, ["a-sow"]);
    let view = json!({ "read": { "jobs": { "kind": "job", "only": [ask("About", "is", "{this}")], "fields": ["title"] } } });
    // The same words, whether the page is hidden or was never there.
    let without: Vec<_> = office.iter().filter(|page| page.key.as_str() != "seeds/tomato").cloned().collect();
    let hidden = read(view.clone(), &Look { pages: &without, ..on }).unwrap_err();
    let never = read(view, &Look { this: Some("seeds/nothing"), pages: &office, ..ANA }).unwrap_err();
    assert_eq!(hidden, never);
}

#[test]
fn a_link_by_title_leads_to_the_same_page() {
    let mut office = office();
    office.push(page("jobs/e-dry", "job", "about: \"[[Our Tomato]]\""));
    let look = Look { pages: &office, ..ANA };
    let about = json!([ask("About", "is", "seeds/tomato")]);
    assert_eq!(jobs(about.clone(), &look).0, ["a-sow", "e-dry"]);
    let view =
        json!({ "read": { "jobs": { "kind": "job", "only": about, "fields": ["About", "About.Stock"] } } });
    let rows = read(view, &look).unwrap().remove("jobs").unwrap().rows;
    for row in rows {
        let words: Vec<_> = row.cells.iter().map(|cell| cell.words().unwrap()).collect();
        assert_eq!(words, [["seeds/tomato"], ["80"]], "{}", row.from);
    }
}

/// Scenario: view-reading: A row that nobody can judge
#[test]
fn what_nobody_can_judge_is_counted_and_never_dropped_in_silence() {
    let mut office = office();
    office.push(page("jobs/e-odd", "job", "hours: many"));
    let look = Look { pages: &office, ..ANA };
    let (names, left_out) = jobs(json!([ask("Hours", "under", "6")]), &look);
    assert_eq!(names, ["a-sow", "d-tidy"]);
    let hours = |why, many| ("Hours".to_owned(), why, many);
    assert_eq!(left_out, [hours(ViewLack::Empty, 1), hours(ViewLack::Unclear, 1)]);
    // What another condition rules out needs no value.
    let both = json!([ask("Hours", "under", "6"), ask("title", "is", "a-sow")]);
    assert_eq!(jobs(both, &look), (vec!["a-sow".into()], vec![]));
    // One of two is enough, and else it stays open.
    let any = json!([{ "any": [ask("Hours", "under", "6"), ask("title", "is", "c-call")] }]);
    assert_eq!(
        jobs(any, &look),
        (vec!["a-sow".into(), "c-call".into(), "d-tidy".into()], vec![hours(ViewLack::Unclear, 1)])
    );
    // To ask whether something is there can always be answered.
    let empty = json!([{ "property": "Hours", "test": "empty" }]);
    assert_eq!(jobs(empty, &look), (vec!["c-call".into()], vec![]));
}

/// Scenario: view-reading: A value of the page that it leads to
#[test]
fn a_row_has_the_value_of_the_page_that_it_leads_to() {
    let office = office();
    let view = json!({ "read": { "jobs": {
        "kind": "job", "sort": { "property": "Who.Load", "down": true }, "fields": ["title", "Who.Load", "Who.title"],
    } } });
    let all = read(view, &Look { pages: &office, ..ANA }).unwrap();
    let held = |words: [&str; 3]| words.map(|word| ViewCell::Held(vec![word.into()])).to_vec();
    let empty = ViewCell::Lacks(ViewLack::Empty);
    let rows: Vec<_> = all["jobs"].rows.iter().map(|row| row.cells.clone()).collect();
    let nobody = vec![ViewCell::Held(vec!["d-tidy".into()]), empty.clone(), empty];
    assert_eq!(
        rows,
        [held(["b-pack", "40", "ben"]), held(["c-call", "40", "ben"]), held(["a-sow", "20", "ana"]), nobody]
    );
}

/// Scenario: view-reading: The other page is hidden
#[test]
fn a_page_out_of_sight_is_named_as_such_and_not_as_empty() {
    let all = office();
    let without: Vec<_> = all.iter().filter(|page| page.key.as_str() != "people/ben").cloned().collect();
    let view = json!({ "read": { "jobs": { "kind": "job", "fields": ["Who.Load"] } } });
    let look = Look { pages: &without, ..ANA };
    let cells = read(view.clone(), &look).unwrap()["jobs"]
        .rows
        .iter()
        .map(|row| row.cells[0].clone())
        .collect::<Vec<_>>();
    let lacks = ViewCell::Lacks;
    let hidden = lacks(ViewLack::OutOfSight);
    assert_eq!(cells, [ViewCell::Held(vec!["20".into()]), hidden.clone(), hidden, lacks(ViewLack::Empty)]);
    let (names, left_out) = jobs(json!([ask("Who.Load", "over", "10")]), &look);
    assert_eq!(names, ["a-sow"]);
    let load = |why, many| ("Who.Load".to_owned(), why, many);
    assert_eq!(left_out, [load(ViewLack::Empty, 1), load(ViewLack::OutOfSight, 2)]);
    // A question that a hidden value decides would tell it.
    for test in ["filled", "empty", "missing"] {
        let (_, left_out) = jobs(json!([{ "property": "Who.Load", "test": test }]), &look);
        assert_eq!(left_out, [load(ViewLack::OutOfSight, 2)], "{test}");
    }
}

#[test]
fn a_step_never_reads_another_kind_or_one_of_several() {
    let pages = [
        page("jobs/a", "job", "who: [\"[[people/ana]]\", \"[[people/ben]]\"]"),
        page("jobs/b", "job", "who: \"[[jobs/a]]\"\nhours: 3"),
        page("people/ana", "person", "load: 20"),
        page("people/ben", "person", "load: 40"),
    ];
    let view = json!({ "read": { "jobs": { "kind": "job", "fields": ["Who.Load"] } } });
    let all = read(view, &Look { pages: &pages, ..ANA }).unwrap();
    assert_eq!(all["jobs"].rows.len(), 2);
    assert!(all["jobs"].rows.iter().all(|row| row.cells == [ViewCell::Lacks(ViewLack::Unclear)]), "{all:?}");
}

#[test]
fn a_read_of_a_read_takes_over_what_was_left_out() {
    let office = office();
    let view = json!({ "read": {
        "a_less": { "read": "soon", "only": [ask("Hours", "over", "1")], "fields": ["title"] },
        "soon": { "kind": "job", "only": [ask("Until", "under", "2027-01-01")], "fields": ["title"] },
    } });
    let all = read(view, &Look { pages: &office, ..ANA }).unwrap();
    let names: Vec<&str> = all["a_less"].rows.iter().map(|row| row.from.as_str()).collect();
    assert_eq!(names, ["jobs/a-sow"]);
    let open = |name: &str| ((name.to_owned(), ViewLack::Empty), 1);
    assert_eq!(all["a_less"].left_out, BTreeMap::from([open("Until"), open("Hours")]));
    let circle = json!({ "read": {
        "a": { "read": "b", "fields": ["title"] }, "b": { "read": "a", "fields": ["title"] },
    } });
    assert!(read(circle, &Look { pages: &office, ..ANA }).is_err());
}

/// Scenario: view-reading: Too many rows
#[test]
fn more_rows_than_a_view_reads_are_a_part() {
    let pages: Vec<_> =
        (0..=ViewFile::MOST_ROWS).map(|one| page(&format!("jobs/n{one}"), "job", "hours: 1")).collect();
    let view = json!({ "read": {
        "all": { "kind": "job", "fields": ["Hours"] },
        "few": { "read": "all", "only": [ask("title", "is", "n5")], "fields": ["Hours"] },
    } });
    let all = read(view, &Look { pages: &pages, ..ANA }).unwrap();
    assert_eq!((all["all"].rows.len(), all["all"].read), (10_000, RowsRead::Part(Some(10_001))));
    assert_eq!((all["few"].rows.len(), all["few"].read), (1, RowsRead::Part(None)));
}

/// Scenario: view-reading: A field that is not named
#[test]
fn only_named_fields_and_known_kinds_are_read() {
    let mut office = office();
    office.push(page("secret/pay", "salary", "hours: 1"));
    let look = Look { pages: &office, ..ANA };
    let view = |kind: &str| json!({ "read": { "all": { "kind": kind, "fields": ["title"] } } });
    let jobs = read(view("job"), &look).unwrap();
    assert!(jobs["all"].rows.iter().all(|row| row.cells.len() == 1));
    let (hidden, never) =
        (read(view("salary"), &look).unwrap_err(), read(view("nothing"), &look).unwrap_err());
    assert_eq!(hidden, never);
    let wrong = Look { set: &[("days", "a lot")], ..look };
    assert!(read(view("job"), &wrong).is_err());
}
