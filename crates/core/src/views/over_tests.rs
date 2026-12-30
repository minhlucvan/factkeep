//! How pages went, case by case as the design lists them.

use std::cell::RefCell;

use factkeep_contract::{Author, CommitId, Dependency, FieldKind, type_at};
use serde_json::{Value, json};

use super::*;
use crate::Approval;
use crate::testing::{decision, id, record};
use crate::views::{RowsRead, ViewCell, ViewReader, ViewRows, ViewSource, ViewWorld, view_faults};
use crate::views::{view_follows, view_results, view_rows};

/// Noon of a day in 2026.
fn noon(day: &str) -> Timestamp {
    format!("2026-{day}T12:00:00Z").parse().unwrap()
}

fn stock(unit: &str) -> Property {
    Property {
        id: "s".into(),
        name: Some("Stock".into()),
        field: "stock".into(),
        kind: Some(FieldKind::Number),
        unit: Some(unit.into()),
        ..Property::default()
    }
}

/// All versions of an invented seed shop, written one after the other.
#[derive(Default)]
struct Shop {
    records: RefCell<Vec<Record>>,
}

impl Shop {
    fn put(&self, name: &str, day: &str, mut one: Record) -> u64 {
        let mut all = self.records.borrow_mut();
        let commit = all.len() as u64 + 1;
        let key = Key::parse(name).unwrap();
        let before: Vec<&Record> = all.iter().filter(|one| one.key == key).collect();
        let version = before.len() as u64 + 1;
        one.id = Some(before.first().map_or_else(|| id(commit), |first| first.id.clone().unwrap()));
        (one.key, one.version, one.commit) = (key, Version(version), CommitId(commit));
        one.recorded_at = noon(day);
        all.push(one);
        version
    }

    /// A new version of a page, with this below its title.
    fn page(&self, name: &str, day: &str, front: &str, status: Status) -> u64 {
        self.written(name, day, front, status, false)
    }

    fn written(&self, name: &str, day: &str, front: &str, status: Status, trashed: bool) -> u64 {
        let title = name.rsplit('/').next().unwrap();
        let body = json!({ "markdown": format!("---\n{front}\n---\n") });
        let mut one = record(name, 1, &[]);
        one.fact.value = json!({ "_artifact": { "title": title, "body": body, "trashed": trashed } });
        one.fact.status = status;
        self.put(name, day, one)
    }

    fn stock(&self, name: &str, day: &str, held: &str) -> u64 {
        self.page(name, day, &format!("type: variety\nstock: {held}"), Status::Supported)
    }

    /// The same as an agent proposes it.
    fn proposed(&self, name: &str, day: &str, held: &str) -> u64 {
        self.page(name, day, &format!("type: variety\nstock: {held}"), Status::Proposed)
    }

    fn says(&self, name: &str, day: &str, act: Act, about: u64) {
        let mut one = decision(name, 1, act, about);
        let of = Key::parse(name).unwrap();
        one.fact.rests_on = vec![Dependency::new(of.clone(), Version(about))];
        one.by = Author { person: Some("Mai".into()), ..Author::default() };
        self.put(Review::decision_key(&of).as_str(), day, one);
    }

    /// The kind says in which unit the stock is.
    fn unit(&self, day: &str, unit: &str) {
        let place = views_of(type_at("variety").as_ref());
        let mut one = record(place.as_str(), 1, &[]);
        let says = json!({ "format": 3, "properties": [stock(unit)] });
        one.fact.value = json!({ "_artifact": { "title": "Views", "body": { "json": says } } });
        self.put(place.as_str(), day, one);
    }
}

/// Who looks, and on which day.
struct Eyes<'a> {
    day: &'a str,
    is_public: bool,
    may_open: &'a dyn Fn(&Key, &Record) -> bool,
    was_trashed: &'a dyn Fn(&Key, Timestamp) -> bool,
}

const ALL: Eyes<'_> =
    Eyes { day: "06-15", is_public: false, may_open: &|_, _| true, was_trashed: &|_, _| false };

/// The pages as they are on that day: those that are there, and those in the trash.
fn pages(shop: &Shop, day: &str) -> (Vec<ViewThing>, Vec<ViewThing>) {
    let mut newest: BTreeMap<Key, Record> = BTreeMap::new();
    for one in shop.records.borrow().iter().filter(|one| one.recorded_at <= noon(day)) {
        if one.key.as_str().starts_with("seeds/") && !one.key.as_str().contains("decision") {
            newest.insert(one.key.clone(), one.clone());
        }
    }
    let all = newest.into_values().filter(|one| {
        Artifact::read(&one.fact).is_some() && !matches!(one.fact.status, Status::Wrong | Status::Superseded)
    });
    let thing = |one: &Record| {
        let (title, own) = says(one);
        let fixed = [("title", title), ("page", one.key.to_string())];
        ViewThing {
            key: one.key.clone(),
            kind: Some("variety".into()),
            fixed: fixed
                .map(|(name, held)| Field { name: name.into(), held: FieldValue::One(held) })
                .to_vec(),
            fields: own,
            worked: BTreeMap::new(),
            then: ViewThen::default(),
        }
    };
    let (gone, here): (Vec<Record>, Vec<Record>) = all.partition(|one| Artifact::is_trashed(&one.fact));
    (here.iter().map(thing).collect(), gone.iter().map(thing).collect())
}

fn asked<T>(
    shop: &Shop,
    read: &Value,
    work: &Value,
    eyes: &Eyes<'_>,
    set: &[(&str, &str)],
    ask: impl Fn(&ViewFile, &ViewWorld<'_>, BTreeMap<String, ViewRows>) -> T,
) -> Result<T, String> {
    asked_with(shop, read, work, eyes, set, |view, world, rows, _| ask(view, world, rows))
}

/// The same, with how the pages went.
fn asked_with<T>(
    shop: &Shop,
    read: &Value,
    work: &Value,
    eyes: &Eyes<'_>,
    set: &[(&str, &str)],
    ask: impl Fn(&ViewFile, &ViewWorld<'_>, BTreeMap<String, ViewRows>, &BTreeMap<String, ViewWent>) -> T,
) -> Result<T, String> {
    let has = [stock("g")];
    let kinds = [ViewSource { word: "variety", called: "Variety", properties: &has }];
    let world = ViewWorld { kinds: &kinds, places: &[], view: &|_| None };
    let view = json!({
        "view": 1, "title": "How our stock went", "read": read, "work": work, "show": [],
        "can_set": { "months": { "type": "number", "start": 5 } },
    });
    let view: ViewFile = serde_json::from_value(view).unwrap();
    let (here, gone) = pages(shop, eyes.day);
    let none = BTreeMap::new();
    let (now, leads) = (|_: &Key| None, |_: &Key, word: &str| Key::parse(word).ok());
    let mut land = ViewLand {
        pages: &here,
        tasks: &[],
        journal: &[],
        facts: &[],
        now: &now,
        leads: &leads,
        gone: &gone,
        over: &none,
    };
    let (today, set) = (
        format!("2026-{}", eyes.day),
        set.iter().map(|(name, held)| ((*name).to_owned(), (*held).to_owned())).collect(),
    );
    let reader = ViewReader { me: None, today: &today, this: None, set: &set };
    let records = shop.records.borrow();
    let history = ViewHistory {
        records: &records,
        closed: &BTreeSet::new(),
        is_public: eyes.is_public,
        until: noon(eyes.day),
        minutes_ahead: 0,
        may_open: eyes.may_open,
        was_trashed: eyes.was_trashed,
    };
    let mut over = BTreeMap::new();
    for (name, follow) in view_follows(&view, &world, &land, &reader)? {
        over.insert(name, view_went(&follow, &land, &history)?);
    }
    land.over = &over;
    let rows = view_rows(&view, &world, &land, &reader)?;
    Ok(ask(&view, &world, rows, &over))
}

/// How many versions count for the limit.
fn counted(shop: &Shop, eyes: &Eyes<'_>) -> usize {
    asked_with(shop, &by("month", 3), &json!({}), eyes, &[], |_, _, _, over| over["stock"].open).unwrap()
}

fn by(every: &str, last: usize) -> Value {
    json!({ "stock": {
        "kind": "variety",
        "over": { "every": every, "last": last },
        "fields": ["page.day", "title", "Stock"],
    } })
}

/// The day without its year, the title, the stock or why there is none, and since when it stands.
fn told(rows: &ViewRows) -> Vec<String> {
    let word = |cell: &ViewCell| match cell.words() {
        Ok(words) => words.join(", "),
        Err(lack) => format!("{lack:?}"),
    };
    let row = |row: &crate::views::ViewRow| {
        let since = row.since[2].as_deref().map(|day| format!(" since {}", &day[5..])).unwrap_or_default();
        format!("{} {} {}{since}", &word(&row.cells[0])[5..], word(&row.cells[1]), word(&row.cells[2]))
    };
    rows.rows.iter().map(row).collect()
}

fn went(shop: &Shop, every: &str, last: usize, eyes: &Eyes<'_>) -> (Vec<String>, ViewTold) {
    let read = by(every, last);
    let mut rows = asked(shop, &read, &json!({}), eyes, &[], |_, _, rows| rows).unwrap();
    let rows = rows.remove("stock").unwrap();
    (told(&rows), rows.told.unwrap())
}

/// The sum of each day, and how many pages had none.
fn sums(shop: &Shop, every: &str, last: usize) -> Vec<(String, Option<String>, usize)> {
    let work = json!({ "all": { "of": "stock", "how": "sum", "field": "Stock", "by": "page.day" } });
    let results = asked(shop, &by(every, last), &work, &ALL, &[], |view, world, rows| {
        view_results(view, world, &rows).unwrap()
    });
    let Ok(crate::views::ViewGives::Groups { groups, .. }) = &results.unwrap()["all"].gives else {
        panic!("one for each day")
    };
    let one = |group: &crate::views::ViewGroup| {
        let sum = group.added.worked.value.as_ref().ok().map(ToString::to_string);
        (group.of.clone().unwrap()[5..].to_owned(), sum, group.added.without.values().sum())
    };
    groups.iter().map(one).collect()
}

/// The days end where a week and a month do, and the last one is today.
#[test]
fn the_days_are_ends_of_days_weeks_and_months() {
    assert_eq!(
        over_days(Every::Month, 4, "2026-03-15"),
        ["2025-12-31", "2026-01-31", "2026-02-28", "2026-03-15"]
    );
    // 29 December 2026 is a Tuesday.
    assert_eq!(over_days(Every::Week, 3, "2026-12-29"), ["2026-12-20", "2026-12-27", "2026-12-29"]);
    assert_eq!(over_days(Every::Day, 3, "2026-03-01"), ["2026-02-27", "2026-02-28", "2026-03-01"]);
    // On the last day of a month, that day is there once.
    assert_eq!(over_days(Every::Month, 2, "2026-03-31"), ["2026-02-28", "2026-03-31"]);
    assert_eq!(over_days(Every::Week, 1, "2026-12-29"), ["2026-12-29"]);
}

/// Scenario: view-reading: Months without a new value
#[test]
fn a_value_goes_on_until_there_is_another_one() {
    let shop = Shop::default();
    shop.page("seeds/kale", "02-10", "type: variety", Status::Supported);
    shop.stock("seeds/kale", "03-05", "400");
    shop.stock("seeds/kale", "06-02", "250");
    let (rows, told) = went(&shop, "month", 6, &ALL);
    // In January there was no such page, and that is no gap.
    assert_eq!(
        rows,
        [
            "02-28 kale Empty",
            "03-31 kale 400 since 03-05",
            "04-30 kale 400 since 03-05",
            "05-31 kale 400 since 03-05",
            "06-15 kale 250 since 06-02",
        ]
    );
    assert_eq!((told.days.len(), told.waits), (6, 0));
}

#[test]
fn a_sum_of_a_day_says_how_many_pages_had_nothing() {
    let shop = Shop::default();
    shop.stock("seeds/kale", "03-05", "400");
    shop.page("seeds/leek", "03-06", "type: variety", Status::Supported);
    shop.stock("seeds/leek", "05-06", "50");
    shop.stock("seeds/leek", "06-06", "many");
    let day = |day: &str, sum: &str, without| (day.to_owned(), Some(sum.to_owned()), without);
    // Before March there was no page at all, so there is no zero either.
    assert_eq!(
        sums(&shop, "month", 5),
        [day("03-31", "400", 1), day("04-30", "400", 1), day("05-31", "450", 0), day("06-15", "400", 1)]
    );
}

/// Scenario: view-reading: A value that only waits
#[test]
fn what_only_waits_is_counted_and_never_told() {
    let shop = Shop::default();
    let first = shop.stock("seeds/kale", "03-05", "400");
    shop.says("seeds/kale", "03-06", Act::Approve, first);
    shop.proposed("seeds/kale", "05-05", "999");
    let (rows, told) = went(&shop, "month", 3, &ALL);
    assert_eq!(
        rows,
        ["04-30 kale 400 since 03-06", "05-31 kale 400 since 03-06", "06-15 kale 400 since 03-06"]
    );
    assert_eq!(told.waits, 1);
    // Whoever cannot open the newer version does not hear of it.
    let hides = |_: &Key, one: &Record| one.version != Version(2);
    assert_eq!(went(&shop, "month", 3, &Eyes { may_open: &hides, ..ALL }).1.waits, 0);
    // With a yes it counts from the day of the yes, and not from its own.
    shop.says("seeds/kale", "06-10", Act::Approve, 2);
    let (rows, told) = went(&shop, "month", 2, &ALL);
    assert_eq!(rows, ["05-31 kale 400 since 03-06", "06-15 kale 999 since 06-10"]);
    assert_eq!(told.waits, 0);
}

#[test]
fn a_page_that_was_only_ever_proposed_has_no_row_and_is_said_to_wait() {
    let shop = Shop::default();
    shop.proposed("seeds/kale", "03-05", "400");
    // An empty chart without a word would look as if there were nothing.
    let (rows, told) = went(&shop, "month", 3, &ALL);
    assert_eq!((rows, told.waits), (vec![], 1));
    let hides = |_: &Key, _: &Record| false;
    assert_eq!(went(&shop, "month", 3, &Eyes { may_open: &hides, ..ALL }).1.waits, 0);
}

/// The word of a mandate is a yes too, and it counts from its own day.
#[test]
fn what_a_mandate_accepted_counts_as_with_a_yes_of_a_person() {
    let shop = Shop::default();
    shop.stock("seeds/kale", "02-05", "400");
    shop.says("seeds/kale", "02-05", Act::Approve, 1);
    shop.proposed("seeds/kale", "03-05", "300");
    let of = Key::parse("seeds/kale").unwrap();
    let rule = |accepted: bool, day: &str| {
        let ruling = Ruling {
            mandate: Dependency::new(Key::parse("mandates/stock").unwrap(), Version(1)),
            around: Vec::new(),
            given_by: "people/mai".into(),
            accepted,
            stopped: None,
            checks: Vec::new(),
            sample: false,
            again: None,
            also: Vec::new(),
        };
        let fact = ruling.fact(Dependency::new(of.clone(), Version(2)));
        shop.put(Ruling::key(&of).as_str(), day, Record { fact, ..record("x", 1, &[]) });
    };
    // One that left it to a person is no yes.
    rule(false, "03-05");
    let (rows, told) = went(&shop, "month", 1, &ALL);
    assert_eq!((rows[0].as_str(), told.waits), ("06-15 kale 400 since 02-05", 1));
    rule(true, "04-02");
    let (rows, told) = went(&shop, "month", 4, &ALL);
    assert_eq!(rows[..2], ["03-31 kale 400 since 02-05", "04-30 kale 300 since 04-02"]);
    assert_eq!(told.waits, 0);
}

#[test]
fn a_yes_that_is_taken_back_and_a_refusal_bring_the_version_before_back() {
    let shop = Shop::default();
    shop.stock("seeds/kale", "02-05", "400");
    shop.says("seeds/kale", "02-05", Act::Approve, 1);
    shop.proposed("seeds/kale", "03-05", "300");
    shop.says("seeds/kale", "03-06", Act::Approve, 2);
    shop.says("seeds/kale", "05-06", Act::Refuse, 2);
    // What stood there in April stays.
    let (rows, told) = went(&shop, "month", 4, &ALL);
    assert_eq!(
        rows,
        [
            "03-31 kale 300 since 03-06",
            "04-30 kale 300 since 03-06",
            "05-31 kale 400 since 02-05",
            "06-15 kale 400 since 02-05",
        ]
    );
    // It is refused, so it waits for nobody.
    assert_eq!(told.waits, 0);
}

/// Scenario: view-reading: A version that the history hides
#[test]
fn what_the_history_hides_is_a_gap_without_its_day() {
    let shop = Shop::default();
    shop.stock("seeds/kale", "02-05", "400");
    shop.stock("seeds/kale", "03-05", "777");
    shop.stock("seeds/kale", "05-05", "250");
    let hides = |_: &Key, one: &Record| one.version != Version(2);
    let eyes = Eyes { may_open: &hides, ..ALL };
    let (rows, told) = went(&shop, "month", 5, &eyes);
    // The 400 does not go on in its place, because it did not stand then.
    assert_eq!(
        rows,
        [
            "02-28 kale 400 since 02-05",
            "03-31 kale OutOfSight",
            "04-30 kale OutOfSight",
            "05-31 kale 250 since 05-05",
            "06-15 kale 250 since 05-05",
        ]
    );
    let all = format!("{rows:?} {told:?}");
    assert!(!all.contains("777") && !all.contains("03-05"), "{all}");
    // "Since when" stops at what cannot be seen, also if the value before it was the same.
    shop.stock("seeds/leek", "02-05", "9");
    shop.stock("seeds/leek", "03-05", "9");
    shop.stock("seeds/leek", "05-05", "9");
    let (rows, _) = went(&shop, "month", 1, &eyes);
    assert_eq!(rows[1], "06-15 leek 9 since 05-05");
    assert_eq!(went(&shop, "month", 1, &ALL).0[1], "06-15 leek 9 since 02-05");
}

/// Scenario: view-reading: A version that the history hides
#[test]
fn a_gap_is_the_same_whatever_the_hidden_version_was() {
    let with = |hidden: &dyn Fn(&Shop)| {
        let shop = Shop::default();
        shop.stock("seeds/kale", "02-05", "400");
        shop.says("seeds/kale", "02-06", Act::Approve, 1);
        hidden(&shop);
        shop.stock("seeds/kale", "05-05", "250");
        shop.says("seeds/kale", "05-05", Act::Approve, 3);
        let hides = |_: &Key, one: &Record| one.version != Version(2);
        went(&shop, "month", 5, &Eyes { may_open: &hides, ..ALL })
    };
    let (rows, told) = with(&|shop| _ = shop.stock("seeds/kale", "03-05", "777"));
    assert_eq!(rows[1..3], ["03-31 kale OutOfSight", "04-30 kale OutOfSight"]);
    let front = "type: variety\nstock: 777";
    let others: [&dyn Fn(&Shop); 4] = [
        &|shop| _ = shop.proposed("seeds/kale", "03-05", "777"),
        &|shop| _ = shop.written("seeds/kale", "03-05", front, Status::Supported, true),
        &|shop| _ = shop.page("seeds/kale", "03-05", front, Status::Superseded),
        &|shop| {
            shop.proposed("seeds/kale", "03-05", "777");
            shop.says("seeds/kale", "03-06", Act::Approve, 2);
        },
    ];
    for other in others {
        assert_eq!(with(other), (rows.clone(), told.clone()));
    }
}

/// Scenario: view-reading: A version that the history hides
#[test]
fn a_hidden_version_of_a_kind_does_not_tell_its_unit() {
    let with = |hidden: &str| {
        let shop = Shop::default();
        shop.unit("01-05", "kg");
        shop.stock("seeds/kale", "01-05", "4");
        shop.unit("02-03", "g");
        shop.unit("04-03", hidden);
        shop.unit("05-03", "g");
        let place = views_of(type_at("variety").as_ref());
        let hides = |key: &Key, one: &Record| *key != place || one.version != Version(3);
        went(&shop, "month", 6, &Eyes { may_open: &hides, ..ALL })
    };
    let (rows, told) = with("g");
    assert_eq!((rows[0].as_str(), rows[3].as_str()), ("01-31 kale OtherUnit", "04-30 kale OutOfSight"));
    assert_eq!(told.other_units[0].until, "2026-02-03");
    assert_eq!(with("kg"), (rows, told));
}

/// Scenario: view-reading: A page that Ben may not read now
#[test]
fn a_page_of_which_nothing_can_be_opened_has_no_gap_either() {
    let shop = Shop::default();
    shop.stock("seeds/kale", "03-05", "777");
    let hides = |_: &Key, _: &Record| false;
    let (rows, told) = went(&shop, "month", 3, &Eyes { may_open: &hides, ..ALL });
    assert_eq!((rows, told.waits), (vec![], 0));
}

/// Scenario: view-reading: A version that the history hides
#[test]
fn a_condition_does_not_tell_a_value_that_the_history_hides() {
    let shop = Shop::default();
    shop.stock("seeds/kale", "02-05", "400");
    shop.stock("seeds/kale", "03-05", "777");
    let hides = |_: &Key, one: &Record| one.version != Version(2);
    let mut read = by("month", 1);
    for test in ["over", "under"] {
        read["stock"]["only"] = json!([{ "property": "Stock", "test": test, "value": 500 }]);
        let rows = asked(&shop, &read, &json!({}), &Eyes { may_open: &hides, ..ALL }, &[], |_, _, rows| rows);
        let rows = &rows.unwrap()["stock"];
        assert!(rows.rows.is_empty(), "{test}");
        assert_eq!(
            rows.left_out,
            BTreeMap::from([(("Stock".to_owned(), ViewLack::OutOfSight), 1)]),
            "{test}"
        );
    }
}

#[test]
fn a_page_in_the_trash_counts_until_that_day() {
    let shop = Shop::default();
    shop.stock("seeds/kale", "03-05", "400");
    shop.written("seeds/kale", "05-05", "type: variety\nstock: 400", Status::Supported, true);
    assert_eq!(went(&shop, "month", 4, &ALL).0, ["03-31 kale 400 since 03-05", "04-30 kale 400 since 03-05"]);
    // With a page above it, only somebody else knows.
    let shop = Shop::default();
    shop.stock("seeds/kale", "03-05", "400");
    let was_trashed = |_: &Key, moment: Timestamp| moment > noon("04-10") && moment < noon("05-10");
    let eyes = Eyes { was_trashed: &was_trashed, ..ALL };
    assert_eq!(
        went(&shop, "month", 4, &eyes).0,
        ["03-31 kale 400 since 03-05", "05-31 kale 400 since 03-05", "06-15 kale 400 since 03-05"]
    );
}

#[test]
fn values_in_another_unit_are_not_drawn_and_the_day_is_said() {
    let shop = Shop::default();
    shop.unit("01-05", "kg");
    shop.stock("seeds/kale", "02-05", "4");
    shop.unit("04-03", "g");
    shop.stock("seeds/kale", "04-03", "4000");
    let (rows, told) = went(&shop, "month", 4, &ALL);
    assert_eq!(
        rows,
        [
            "03-31 kale OtherUnit",
            "04-30 kale 4000 since 04-03",
            "05-31 kale 4000 since 04-03",
            "06-15 kale 4000 since 04-03",
        ]
    );
    let other =
        ViewOtherUnit { property: "Stock".into(), unit: Some("kg".into()), until: "2026-04-03".into() };
    assert_eq!(told.other_units, [other]);
    // Where that version of the kind is hidden, neither the unit nor the day is told.
    let place = views_of(type_at("variety").as_ref());
    let hides = |key: &Key, one: &Record| *key != place || one.version != Version(1);
    let (rows, told) = went(&shop, "month", 4, &Eyes { may_open: &hides, ..ALL });
    assert_eq!((rows[0].as_str(), told.other_units.len()), ("03-31 kale OutOfSight", 0));
}

/// Scenario: view-reading: A past view
#[test]
fn a_past_view_tells_nothing_of_what_came_after_it() {
    let shop = Shop::default();
    shop.stock("seeds/kale", "02-05", "400");
    let before =
        [false, true].map(|is_public| went(&shop, "month", 2, &Eyes { day: "03-01", is_public, ..ALL }));
    shop.stock("seeds/kale", "03-05", "250");
    shop.says("seeds/kale", "03-06", Act::Refuse, 1);
    shop.stock("seeds/leek", "03-05", "9");
    let after =
        [false, true].map(|is_public| went(&shop, "month", 2, &Eyes { day: "03-01", is_public, ..ALL }));
    assert_eq!(before, after);
    assert_eq!(after[0].0, ["02-28 kale 400 since 02-05", "03-01 kale 400 since 02-05"]);
    // By a public date, the day of recording is no answer to "since when".
    assert_eq!(after[1].0, ["02-28 kale 400", "03-01 kale 400"]);
}

#[test]
fn by_a_public_date_a_value_waits_for_what_it_rests_on() {
    let shop = Shop::default();
    shop.stock("seeds/kale", "01-05", "400");
    // Counted on 1 February, and it became public in April.
    shop.put("counts/spring", "02-01", record("x", 1, &[]));
    shop.records.borrow_mut()[1].fact.public_at = Some(noon("04-10"));
    shop.stock("seeds/kale", "02-02", "250");
    let source = Dependency::new(Key::parse("counts/spring").unwrap(), Version(1));
    let mut all = shop.records.borrow_mut();
    all[2].fact.rests_on = vec![source];
    // Its own date alone would show it in February.
    all[2].fact.public_at = Some(noon("02-02"));
    drop(all);
    let eyes = Eyes { is_public: true, ..ALL };
    assert_eq!(
        went(&shop, "month", 5, &eyes).0,
        ["02-28 kale 400", "03-31 kale 400", "04-30 kale 250", "05-31 kale 250", "06-15 kale 250"]
    );
}

/// The two questions of the design that look alike.
#[test]
fn what_was_low_then_and_how_the_low_ones_of_now_went() {
    let shop = Shop::default();
    shop.stock("seeds/kale", "03-05", "10");
    shop.stock("seeds/kale", "06-01", "900");
    shop.stock("seeds/leek", "03-05", "800");
    shop.stock("seeds/leek", "06-01", "20");
    let low = json!([{ "property": "Stock", "test": "under", "value": 100 }]);
    let mut then = by("month", 2);
    then["stock"]["only"] = low.clone();
    let rows = asked(&shop, &then, &json!({}), &ALL, &[], |_, _, rows| told(&rows["stock"])).unwrap();
    assert_eq!(rows, ["05-31 kale 10 since 03-05", "06-15 leek 20 since 06-01"]);
    let now = json!({
        "low": { "kind": "variety", "only": low, "fields": ["title"] },
        "stock": {
            "read": "low",
            "over": { "every": "month", "last": 2 },
            "fields": ["page.day", "title", "Stock"],
        },
    });
    let (rows, read) =
        asked(&shop, &now, &json!({}), &ALL, &[], |_, _, rows| (told(&rows["stock"]), rows["stock"].read))
            .unwrap();
    assert_eq!(rows, ["05-31 leek 800 since 03-05", "06-15 leek 20 since 06-01"]);
    // There are more rows than pages, and still none is missing.
    assert_eq!(read, RowsRead::All(2));
}

#[test]
fn today_in_a_condition_is_the_day_of_the_row() {
    let shop = Shop::default();
    shop.stock("seeds/kale", "03-05", "10");
    let mut read = by("month", 3);
    read["stock"]["only"] = json!([{ "property": "page.day", "test": "is", "value": "{today}" }]);
    let rows = asked(&shop, &read, &json!({}), &ALL, &[], |_, _, rows| rows["stock"].rows.len()).unwrap();
    assert_eq!(rows, 3);
    read["stock"]["only"] = json!([{ "property": "page", "test": "is", "value": "seeds/leek" }]);
    shop.stock("seeds/leek", "05-05", "1");
    let rows = asked(&shop, &read, &json!({}), &ALL, &[], |_, _, rows| told(&rows["stock"])).unwrap();
    assert_eq!(rows, ["05-31 leek 1 since 05-05", "06-15 leek 1 since 05-05"]);
}

#[test]
fn a_setting_says_how_many_days_and_a_wrong_one_is_told() {
    let shop = Shop::default();
    shop.stock("seeds/kale", "01-05", "10");
    let mut read = by("month", 1);
    read["stock"]["over"]["last"] = json!("{months}");
    let rows = |set: &[(&str, &str)]| {
        asked(&shop, &read, &json!({}), &ALL, set, |_, _, rows| rows["stock"].rows.len())
    };
    assert_eq!(rows(&[]), Ok(5));
    assert_eq!(rows(&[("months", "2")]), Ok(2));
    for wrong in ["0", "61", "1.5", "-3"] {
        let says = rows(&[("months", wrong)]).unwrap_err();
        assert!(says.contains("from 1 to 60") && says.contains(wrong), "{says}");
    }
}

/// Scenario: view-reading: More than it may read
#[test]
fn beyond_a_limit_there_is_a_sentence() {
    assert_eq!(too_many_followed(ViewFile::MOST_FOLLOWED), None);
    assert!(too_many_followed(ViewFile::MOST_FOLLOWED + 1).unwrap().contains("500 pages"));
    // A number of versions would tell of those that the reader may not open.
    assert!(!too_many_versions().contains(|one: char| one.is_ascii_digit()));
}

/// Scenario: view-reading: Versions that do not count for the limit
#[test]
fn only_versions_that_the_reader_may_open_are_counted() {
    let shop = Shop::default();
    for (day, held) in [("02-05", "400"), ("03-05", "777"), ("05-05", "250")] {
        shop.stock("seeds/kale", day, held);
    }
    // What was decided and what is on no such page is not counted.
    shop.says("seeds/kale", "05-06", Act::Approve, 3);
    shop.put("counts/spring", "02-01", record("x", 1, &[]));
    let hides = |_: &Key, one: &Record| one.version != Version(2);
    assert_eq!(counted(&shop, &ALL), 3);
    assert_eq!(counted(&shop, &Eyes { may_open: &hides, ..ALL }), 2);
    // Nothing after the day of a past view.
    assert_eq!(counted(&shop, &Eyes { day: "04-15", ..ALL }), 2);
}

/// Scenario: view-reading: Versions that do not count for the limit
#[test]
fn by_a_public_date_what_was_not_public_is_not_counted() {
    let shop = Shop::default();
    shop.stock("seeds/kale", "02-05", "400");
    shop.stock("seeds/kale", "03-05", "250");
    let eyes = Eyes { is_public: true, ..ALL };
    assert_eq!(counted(&shop, &eyes), 2);
    shop.records.borrow_mut()[1].fact.public_at = Some(noon("12-01"));
    assert_eq!(counted(&shop, &eyes), 1);
}

#[test]
fn a_page_whose_versions_are_not_there_is_told_and_not_left_out() {
    let shop = Shop::default();
    shop.stock("seeds/kale", "03-05", "10");
    let (here, _) = pages(&shop, "06-15");
    let none = BTreeMap::new();
    let land = ViewLand {
        pages: &here,
        tasks: &[],
        journal: &[],
        facts: &[],
        now: &|_| None,
        leads: &|_, _| None,
        gone: &[],
        over: &none,
    };
    let follow = ViewFollow {
        pages: here.iter().map(|page| page.key.clone()).collect(),
        days: vec!["2026-06-15".into()],
        described_at: None,
        properties: vec![stock("g")],
    };
    let history = ViewHistory {
        records: &[],
        closed: &BTreeSet::new(),
        is_public: false,
        until: noon("06-15"),
        minutes_ahead: 0,
        may_open: &|_, _| true,
        was_trashed: &|_, _| false,
    };
    assert!(view_went(&follow, &land, &history).unwrap_err().contains("seeds/kale"));
}

/// A number that looks thrown, and is the same in each run.
fn thrown(seed: &mut u64, below: u64) -> u64 {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    (*seed >> 33) % below
}

/// Stories of three pages over five months. With `decides`, somebody proposes, approves and refuses too.
fn story(seed: &mut u64, decides: bool) -> Shop {
    let shop = Shop::default();
    for month in 1..=5 {
        for day in [3, 9, 17, 28] {
            let (name, day) =
                (["seeds/a", "seeds/b", "seeds/c"][thrown(seed, 3) as usize], format!("{month:02}-{day:02}"));
            let held = thrown(seed, 50).to_string();
            let key = Key::parse(name).unwrap();
            let versions = shop.records.borrow().iter().filter(|one| one.key == key).count() as u64;
            match thrown(seed, if decides { 9 } else { 5 }) {
                0 => _ = shop.written(name, &day, &format!("stock: {held}"), Status::Supported, true),
                1 => _ = shop.page(name, &day, "type: variety", Status::Supported),
                2..=4 => _ = shop.stock(name, &day, &held),
                5 => _ = shop.proposed(name, &day, &held),
                act if versions > 0 => {
                    let act = [Act::Approve, Act::Approve, Act::Refuse][act as usize - 6];
                    shop.says(name, &day, act, 1 + thrown(seed, versions));
                }
                _ => {}
            }
        }
    }
    shop
}

/// Each point is what the same read shows in a view of that day. Nobody waits for a yes here, because a table shows what
/// waits and a chart does not.
#[test]
fn each_point_is_what_a_view_of_that_day_shows() {
    let mut seed = 7;
    for round in 0..200 {
        let shop = story(&mut seed, false);
        let (rows, _) = went(&shop, "month", 6, &ALL);
        // A page in the trash today was a page then, and a table of then has it.
        let mut then = Vec::new();
        for day in over_days(Every::Month, 6, "2026-06-15") {
            let read = json!({ "stock": { "kind": "variety", "fields": ["title", "title", "Stock"] } });
            let eyes = Eyes { day: &day[5..], ..ALL };
            let all = asked(&shop, &read, &json!({}), &eyes, &[], |_, _, rows| rows["stock"].rows.clone());
            for row in all.unwrap() {
                let word = |cell: &ViewCell| {
                    cell.words().map_or_else(|lack| format!("{lack:?}"), |all| all.join(", "))
                };
                then.push(format!("{} {} {}", &day[5..], word(&row.cells[0]), word(&row.cells[2])));
            }
        }
        let rows: Vec<&str> = rows.iter().map(|row| row.split(" since ").next().unwrap()).collect();
        assert_eq!(rows, then, "round {round}");
    }
}

/// Scenario: view-reading: A page that was hidden before
#[test]
fn no_value_stands_in_a_version_that_the_history_hides() {
    let mut seed = 11;
    let mut drawn = 0;
    for round in 0..200 {
        let shop = story(&mut seed, true);
        let hidden = thrown(&mut seed, 4) + 1;
        let hides = |_: &Key, one: &Record| one.version != Version(hidden);
        for may_open in [&hides as &dyn Fn(&Key, &Record) -> bool, &|_, _| true] {
            let read = by("week", 20);
            let eyes = Eyes { may_open, ..ALL };
            let rows =
                asked(&shop, &read, &json!({}), &eyes, &[], |_, _, mut rows| rows.remove("stock").unwrap());
            for row in rows.unwrap().rows {
                let Ok(words) = row.cells[2].words() else { continue };
                let day = row.cells[0].words().unwrap().remove(0);
                let end = Timestamp::end_of_day(&day, 0).unwrap();
                let records = shop.records.borrow();
                let mut stands = records.iter().filter(|one| one.key == row.from && one.recorded_at <= end);
                let says_it =
                    |one: &Record| held_now(&stock("g"), &says(one).1) == FieldValue::One(words[0].clone());
                assert!(stands.any(|one| may_open(&one.key, one) && says_it(one)), "round {round}: {row:?}");
                drawn += 1;
            }
        }
    }
    assert!(drawn > 1_000, "only {drawn} values were looked at");
}

/// Which version has a yes says `approval`, and this rule gives the same one.
#[test]
fn the_version_with_a_yes_is_the_one_that_a_page_names() {
    let mut seed = 13;
    let mut found = 0;
    for round in 0..200 {
        let shop = story(&mut seed, true);
        let records = shop.records.borrow();
        for name in ["seeds/a", "seeds/b", "seeds/c"] {
            let key = Key::parse(name).unwrap();
            let of = |key: &Key| records.iter().filter(|one| one.key == *key).cloned().collect::<Vec<_>>();
            let (versions, decisions) = (of(&key), of(&Review::decision_key(&key)));
            let past = Past { versions: &versions, decisions: &decisions, rulings: &[] };
            let Approval::Version(version) = past.approval() else { continue };
            let is_gone = |one: &Record| Artifact::is_trashed(&one.fact);
            let approved = versions.iter().find(|one| one.version == version).unwrap();
            if is_gone(approved) || versions.last().is_some_and(is_gone) {
                continue;
            }
            let (rows, _) = went(&shop_of(&records), "day", 1, &ALL);
            let row = rows.iter().find(|row| row.contains(&format!(" {} ", &name[6..]))).unwrap();
            let held = match held_now(&stock("g"), &says(approved).1) {
                FieldValue::One(held) => held,
                _ => "Empty".into(),
            };
            let row = row.split(" since ").next().unwrap();
            assert_eq!(row, format!("06-15 {} {held}", &name[6..]), "round {round}");
            found += 1;
        }
    }
    assert!(found > 50, "only {found} pages had a yes");
}

fn shop_of(records: &[Record]) -> Shop {
    Shop { records: RefCell::new(records.to_vec()) }
}

/// The view of the design, and what is refused.
#[test]
fn a_view_over_time_is_checked_before_it_is_shown() {
    let mut twice = stock("g");
    (twice.id, twice.name, twice.field) = ("t".into(), Some("Twice".into()), "twice".into());
    twice.formula = Some("{s} * 2".into());
    let has = [stock("g"), twice];
    let kinds = [ViewSource { word: "variety", called: "Variety", properties: &has }];
    let world = ViewWorld { kinds: &kinds, places: &[], view: &|_| None };
    let good = json!({
        "view": 1, "title": "How our stock went",
        "can_set": { "months": { "type": "number", "start": 12 } },
        "read": { "stock": {
            "kind": "variety",
            "over": { "every": "month", "last": "{months}" },
            "fields": ["page.day", "Stock"],
        } },
        "work": { "all": { "of": "stock", "how": "sum", "field": "Stock", "by": "page.day" } },
        "show": [{ "look": "line", "rows": "all" }],
    });
    let faults = |at: &str, value: Value| {
        let mut data = good.clone();
        if !at.is_empty() {
            let (place, last) = at.rsplit_once('/').unwrap();
            data.pointer_mut(place).unwrap()[last] = value;
        }
        let view = serde_json::from_value(data).unwrap();
        let all = view_faults("mine", &view, &world).into_iter();
        all.map(|one| format!("{}: {}", one.place(), one.says)).collect::<Vec<_>>()
    };
    assert_eq!(faults("", Value::Null), [""; 0]);
    for (at, value, place, says) in [
        ("/read/stock/over/last", json!(0), "read.stock.over.last", "from 1 to 60"),
        ("/read/stock/over/last", json!(61), "read.stock.over.last", "from 1 to 60"),
        ("/read/stock/over/last", json!("some"), "read.stock.over.last", "a number"),
        ("/can_set/months/start", json!(90), "can_set.months.start", "from 1 to 60"),
        ("/work/all/by", json!(null), "work.all", "page.day"),
        ("/work/all/how", json!("share"), "work.all", "no `share`"),
        ("/work/all/each", json!("month"), "work.all.each", "take `each` out"),
        ("/read/stock/fields", json!(["page.day", "Stock", "Twice"]), "read.stock.fields[2]", "worked out"),
        (
            "/read/stock/fields",
            json!(["page.day", "Stock", "page.changed"]),
            "read.stock.fields[2]",
            "page.changed",
        ),
    ] {
        let all = faults(at, value);
        assert!(
            all.iter().any(|one| one.starts_with(&format!("{place}: ")) && one.contains(says)),
            "{at}: {all:?}"
        );
    }
    // A chart of a chart, tasks, and more of them than a view may have.
    let over = json!({ "every": "day", "last": 3 });
    let of_it = json!({ "read": "stock", "over": over, "fields": ["title"] });
    assert!(faults("/read/again", of_it).iter().any(|one| one.contains("has `over` already")));
    let tasks = json!({ "from": "tasks", "over": over, "fields": ["title"] });
    assert!(faults("/read/tasks", tasks).iter().any(|one| one.contains("only pages are followed")));
    let one = json!({ "kind": "variety", "over": over, "fields": ["title"] });
    let three = json!({ "a": one, "b": one, "c": one });
    assert!(faults("/read", three).iter().any(|one| one.contains("at most 2")));
    // What every other read can ask is as before.
    let now = json!({ "kind": "variety", "fields": ["page.day"] });
    assert!(faults("/read/now", now).iter().any(|one| one.contains("page.day")));
}
