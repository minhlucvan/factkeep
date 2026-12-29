use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{AddUp, FieldKind, Property};
use serde_json::{Value, json};

use super::*;
use crate::editing::written::Dice;
use crate::fields::{Field, fields};

fn page(front: &str) -> Vec<Field> {
    fields(&format!("---\n{front}\n---\n\nText\n"))
}

fn all(properties: Value) -> Vec<Property> {
    serde_json::from_value(properties).unwrap()
}

fn seeds() -> Vec<Property> {
    all(json!([
        {"id": "p-1", "name": "Stock", "field": "stock", "was": ["left"], "type": "number", "unit": "g"},
        {"id": "p-2", "name": "Germination", "field": "germination", "type": "number", "unit": "%"},
        {"id": "p-3", "name": "Price", "field": "price", "type": "number", "unit": "EUR"},
        {"id": "p-4", "name": "Next visit", "field": "visit", "type": "date"},
        {"id": "p-5", "name": "State", "field": "state", "type": "status", "choices": [
            {"id": "1", "word": "Ready", "was": ["Done"]}, {"id": "2", "word": "Growing"}, {"id": "3", "word": "Lost", "removed": true}]},
        {"id": "p-6", "name": "Organic", "field": "organic", "type": "check"},
        {"id": "p-7", "name": "Grower", "field": "grower", "type": "page"},
        {"id": "p-8", "name": "Begins", "field": "begins", "type": "date_time"},
        {"id": "p-9", "name": "Ends", "field": "ends", "type": "date_time"},
        {"id": "p-10", "name": "Cost/h", "field": "cost", "type": "number", "unit": "EUR/h"},
        {"id": "p-11", "name": "Pieces", "field": "pieces", "type": "number"},
        {"id": "p-12", "name": "Asked by", "field": "asked", "type": "who"},
        {"id": "p-13", "name": "Approved by", "field": "approved", "type": "who"},
        {"id": "p-14", "name": "Note", "field": "note"},
        {"id": "p-15", "name": "Gone", "field": "gone", "type": "number", "removed": true},
        {"id": "p-16", "name": "Time", "field": "time", "type": "number", "unit": "h"},
    ]))
}

fn read(text: &str) -> Formula {
    Formula::read(text, &seeds()).unwrap_or_else(|why| panic!("{text}: {why}"))
}

/// What a formula gives for a page, or why it gives nothing.
fn gives(text: &str, front: &str) -> String {
    says(&read(text).work_out(&seeds(), &page(front), &BTreeMap::new()))
}

fn says(worked: &Worked) -> String {
    match &worked.value {
        Ok(got) => got.to_string(),
        Err(lacks) => lacks.iter().map(ToString::to_string).collect::<Vec<_>>().join(", "),
    }
}

/// Scenario: computed-values: A formula
#[test]
fn a_formula_is_worked_out() {
    let front =
        "stock: 200\ngermination: 90\nprice: 2.50\npieces: 3\nstate: Done\norganic: true\nvisit: 2026-02-27";
    for (text, wanted) in [
        ("Stock * Germination / 100", "180"),
        ("2 + 3 * 4", "14"),
        ("(2 + 3) * 4", "20"),
        ("10 - 4 - 3", "3"),
        ("24 / 4 / 2", "3"),
        ("-Pieces + 1", "-2"),
        ("2 - -Pieces", "5"),
        ("0.1 + 0.2", "0.3"),
        ("round(2.345, 2)", "2.35"),
        ("round(-2.5)", "-3"),
        ("min(4, Pieces, 9)", "3"),
        ("max(4, Pieces)", "4"),
        ("if Stock < 300 then \"Order\" else \"Fine\"", "Order"),
        ("if State = \"Ready\" and Organic then 1 else 2", "1"),
        ("if not Organic or Stock >= 200 then 1 else 2", "1"),
        ("Organic = no", "no"),
        ("Pieces != 3", "no"),
        ("Next visit + 7", "2026-03-06"),
        ("max(Next visit, 2026-03-01)", "2026-03-01"),
        ("2026-03-01 - Next visit", "2"),
        ("empty(Grower)", "yes"),
        ("empty(Stock)", "no"),
        ("[Stock]+{p-1}*0", "200"),
    ] {
        assert_eq!(gives(text, front), wanted, "{text}");
    }
    assert_eq!(gives("Stock + 1", "left: 5"), "6", "an older word is the same property");
}

/// Scenario: computed-values: Thirds
#[test]
fn numbers_are_exact() {
    for (text, wanted) in [
        ("1 / 3 * 3", "1"),
        ("1 / 3", "0.3333333333"),
        ("2 / 3", "0.6666666667"),
        ("1 / 3 + 1 / 3 + 1 / 3 = 1", "yes"),
        ("0.00000000001", "0"),
        ("0.99999999999", "1"),
        ("99999999999999999999.01 + 0.01", "99999999999999999999.02"),
        ("0.1 * 3 = 0.3", "yes"),
        ("1 / 3 < 0.3333333333333333333333333333", "no"),
        ("-1 / 3 < -0.3333333333333333333333333333", "yes"),
        ("round(1.005 * 100) / 100", "1.01"),
    ] {
        assert_eq!(gives(text, ""), wanted, "{text}");
    }
    let rounded = |text: &str| matches!(read(text).work_out(&[], &[], &BTreeMap::new()).value, Ok(Got::Number(one)) if one.is_rounded_when_shown());
    assert!(rounded("1 / 3") && rounded("0.00000000001") && !rounded("1 / 4"));
    let long = "9".repeat(38);
    assert_eq!(gives(&format!("{long} * {long}"), ""), "the number is too long to reckon with");
    assert_eq!(
        gives("Stock + 1", &format!("stock: \"{}\"", "9".repeat(60))),
        "the number is too long to reckon with"
    );
}

/// Scenario: computed-values: Something is missing
/// Scenario: computed-values: Divided by zero
#[test]
fn what_is_missing_is_never_zero() {
    for (text, front, wanted) in [
        ("Stock * Germination / 100", "stock: 200", "Germination is missing"),
        ("Stock * Germination / 100", "stock: 200\ngermination:", "Germination is missing"),
        ("Stock * Germination / 100", "", "Germination is missing, Stock is missing"),
        ("Stock * 0", "", "Stock is missing"),
        ("max(Stock, 0)", "", "Stock is missing"),
        ("Stock + 1", "stock: many", "Stock cannot be read"),
        ("Stock + 1", "stock: 1\nleft: 2", "Stock stands there twice, and not the same"),
        ("Next visit + 1", "visit: 2026-02-30", "Next visit cannot be read"),
        ("Stock / Pieces", "stock: 1\npieces: 0", "it would divide by zero"),
        ("if Pieces = 0 then 0 else 6 / Pieces", "pieces: 0", "0"),
        ("if Pieces > 0 then 1 else 2", "", "Pieces is missing"),
        ("if empty(Stock) then 80 else Stock", "", "80"),
        ("empty(Stock)", "stock: 1\nleft: 2", "no"),
        // Whatever the missing one is, the answer is the same.
        ("Pieces > 1 or 1 = 1", "", "yes"),
        ("Pieces > 1 and 1 = 2", "", "no"),
        ("Pieces > 1 and 1 = 1", "", "Pieces is missing"),
        ("not (Pieces > 1)", "", "Pieces is missing"),
        ("Next visit + 0.5", "visit: 2026-02-06", "a day moves by whole days"),
        ("Next visit + 99999999", "visit: 2026-02-06", "there is no such day"),
    ] {
        assert_eq!(gives(text, front), wanted, "{text} with {front}");
    }
}

/// Scenario: computed-values: Days
#[test]
fn days_and_times_are_reckoned_with() {
    let front = "begins: 2026-02-06 14:30\nends: 2026-02-06 15:15\nvisit: 2026-02-06";
    for (text, wanted) in [
        ("minutes(Ends - Begins)", "45"),
        ("hours(Ends - Begins)", "0.75"),
        ("Ends > Begins", "yes"),
        ("Ends + 1", "2026-02-07 15:15"),
        ("Ends - 0.5", "2026-02-06 03:15"),
        // Beside a day without a time, only the days count.
        ("Next visit = Begins", "yes"),
        ("Begins - Next visit", "0"),
        ("2028-03-01 - 2028-02-28", "2"),
    ] {
        assert_eq!(gives(text, front), wanted, "{text}");
    }
    assert_eq!(read("minutes(Ends - Begins)").unit().as_deref(), Some("min"));
    assert_eq!(read("Ends - Begins").unit().as_deref(), Some("days"));
}

/// Scenario: computed-values: Two units
/// Scenario: computed-values: A unit times a unit
#[test]
fn units_are_never_mixed() {
    for (text, unit) in [
        ("Stock * Germination / 100", Some("g")),
        ("Time * [Cost/h]", Some("EUR")),
        ("Price / Time", Some("EUR/h")),
        ("Price / Price * 100", None),
        ("Germination + 1", Some("%")),
        ("Stock * (100 + Germination) / 100", Some("g")),
        ("Stock * Stock", Some("g²")),
        ("1 / Time", Some("1/h")),
        ("if Organic then Price else 0", Some("EUR")),
        ("round(Price, 2)", Some("EUR")),
        ("Pieces * 2", None),
    ] {
        assert_eq!(read(text).unit().as_deref(), unit, "{text}");
    }
    for (text, two) in [
        ("Stock + Price", ["g", "EUR"]),
        ("Stock - Pieces", ["g", "no unit"]),
        ("Price > Stock", ["EUR", "g"]),
        ("max(1, Price, Stock)", ["EUR", "g"]),
        ("if Organic then Price else Stock", ["EUR", "g"]),
        ("Germination + Price", ["%", "EUR"]),
    ] {
        let why = Formula::read(text, &seeds()).unwrap_err();
        assert!(two.iter().all(|unit| why.contains(unit)), "{text}: {why}");
    }
}

/// Scenario: computed-values: A property gets another name
#[test]
fn a_formula_goes_on_after_a_new_name() {
    let mut now = seeds();
    let formula = read("round(Stock * [Germination]  / 100, 1) + Stock * 0");
    let stored = formula.stored();
    assert_eq!(stored, "round({p-1} * {p-2}  / 100, 1) + {p-1} * 0");
    now[0].name = Some("In store".into());
    now[1].name = Some("Good and bad".into());
    let again = Formula::read(&stored, &now).unwrap();
    assert_eq!(again.in_words(&now), "round(In store * [Good and bad]  / 100, 1) + In store * 0");
    assert_eq!(Formula::read(&again.in_words(&now), &now).unwrap().stored(), stored);
    assert_eq!(again.uses().into_iter().collect::<Vec<_>>(), ["p-1", "p-2"]);
    now[0].name = Some("a]b".into());
    assert!(again.in_words(&now).contains("{p-1}"));
    // An older word of a choice is the same choice.
    assert_eq!(gives("State = \"Done\"", "state: Ready"), "yes");
}

/// Scenario: computed-values: A formula that cannot be
#[test]
fn what_cannot_be_says_why() {
    for (text, named) in [
        ("", "empty"),
        ("Stok * 2", "“Stok”"),
        ("Gone + 1", "“Gone”"),
        ("{p-99} + 1", "p-99"),
        ("Note + 1", "say first what Note holds"),
        ("Grower + 1", "Grower"),
        ("Grower", "Grower"),
        ("Asked by", "Asked by"),
        ("Stock +", "ends"),
        ("(Stock", "bracket"),
        ("Stock)", "“)”"),
        ("Stock Price * 2", "“Stock Price”"),
        ("Stock 2", "“Stock 2”"),
        ("5% * Stock", "“%”"),
        ("Stock == 2", "“=”"),
        ("Stock ^ 2", "“^”"),
        ("0 < Stock < 5", "two at a time"),
        ("Stock and Organic", "yes or no"),
        ("if Stock then 1 else 2", "yes or no"),
        ("if Organic then 1", "else"),
        ("if Organic then 1 else \"no\"", "the same kind"),
        ("State = \"Broken\"", "no choice “Broken”"),
        ("State = \"Lost\"", "no choice “Lost”"),
        ("State > \"Ready\"", "larger"),
        ("State = 3", "words"),
        ("Asked by = \"Ana\"", "people"),
        ("Next visit + Next visit", "day"),
        ("Next visit * 2", "Next visit is a day"),
        ("2 / Next visit", "Next visit is a day"),
        ("round(Next visit)", "Next visit is a day"),
        ("-Next visit", "Next visit is a day"),
        ("Stock + Organic", "Organic is"),
        ("(Next visit + 1) * 2", "this is a day"),
        ("7 - Next visit", "day"),
        ("Next visit + Stock", "g"),
        ("hours(Stock)", "days"),
        ("empty(Stock + 1)", "empty"),
        ("round(Stock, Pieces)", "places"),
        ("round(Stock, 11)", "places"),
        ("round()", "round"),
        ("2026-02-30 + 1", "2026-02-30"),
        ("\"words", "quotation"),
        ("[Stock", "]"),
        ("2x", "“2x”"),
        ("Stock\n+ ; 1", "“;”"),
    ] {
        let why = Formula::read(text, &seeds()).err().unwrap_or_else(|| panic!("{text} was taken"));
        assert!(why.contains(named), "{text}: {why}");
    }
    assert!(Formula::read(&"1+".repeat(600), &[]).unwrap_err().contains("500"));
    assert!(Formula::read(&format!("{}1", "(".repeat(400)), &[]).unwrap_err().contains("deep"));
    assert!(Formula::read(&format!("{}1", "-".repeat(400)), &[]).unwrap_err().contains("deep"));
    assert!(Formula::read(&format!("{}Organic", "not ".repeat(200)), &seeds()).unwrap_err().contains("deep"));
}

/// Scenario: computed-values: A circle
#[test]
fn a_circle_is_refused_and_named() {
    let has = all(json!([
        {"id": "a", "name": "Good", "field": "good", "type": "number"},
        {"id": "b", "name": "Left", "field": "left", "type": "number"},
        {"id": "c", "name": "Sold", "field": "sold", "type": "number"},
        {"id": "d", "name": "Twice", "field": "twice", "type": "number"},
    ]));
    let of = |list: &[(&str, &str)]| -> BTreeMap<String, Formula> {
        list.iter().map(|(id, text)| ((*id).into(), Formula::read(text, &has).unwrap())).collect()
    };
    let line = of(&[("d", "Good * 2"), ("a", "Left + 1"), ("b", "10 - Sold")]);
    assert_eq!(formula_circle(&line, &has), None);
    let all = work_out(&line, &has, &page("sold: 4"), &BTreeMap::new());
    assert_eq!(["b", "a", "d"].map(|id| says(&all[id])), ["6", "7", "14"]);
    // The page never says such a value, whatever stands there.
    let all = work_out(&line, &has, &page("sold: 4\nleft: 100"), &BTreeMap::new());
    assert_eq!(says(&all["a"]), "7");

    let round = of(&[("a", "Left + 1"), ("b", "Good + Sold"), ("d", "Good * 2"), ("c", "3")]);
    let why = formula_circle(&round, &has).unwrap();
    assert!(why.contains("Good") && why.contains("Left") && !why.contains("Twice"), "{why}");
    assert!(formula_circle(&of(&[("a", "Good + 1")]), &has).unwrap().contains("Good"));
    // Also if one was stored somehow, it ends.
    let all = work_out(&round, &has, &[], &BTreeMap::new());
    assert_eq!(says(&all["c"]), "3");
    assert!(all["d"].value.is_err() && all["a"].value.is_err());
}

fn number(text: &str) -> Worked {
    let property = Property { kind: Some(FieldKind::Number), ..Property::by_word("weight") };
    written(&property, &page(&format!("weight: {text}")))
}

/// Scenario: computed-values: Over a relation
/// Scenario: computed-values: Some pages say nothing
#[test]
fn the_values_of_many_pages_become_one() {
    let rows = |all: &[&str]| all.iter().map(|text| (number(text), Some("g"))).collect::<Vec<_>>();
    let sum = |how, all: &[&str]| added(how, "Weight", rows(all));
    for (how, wanted) in [
        (AddUp::Count, "3"),
        (AddUp::Sum, "0.6"),
        (AddUp::Average, "0.2"),
        (AddUp::Smallest, "0.1"),
        (AddUp::Largest, "0.3"),
    ] {
        let one = sum(how, &["0.1", "0.2", "0.3"]);
        assert_eq!(
            (says(&one.worked).as_str(), one.pages, one.left_out),
            (wanted, 3, LeftOut::default()),
            "{how:?}"
        );
        assert!(one.worked.partly.is_empty());
    }
    let some = sum(AddUp::Average, &["1", "", "2", "many"]);
    assert_eq!(
        (says(&some.worked).as_str(), some.pages, some.left_out),
        ("1.5", 4, LeftOut { empty: 1, unread: 1 })
    );
    assert_eq!(some.worked.partly, BTreeMap::from([("Weight".to_owned(), LeftOut { empty: 1, unread: 1 })]));
    assert_eq!(says(&sum(AddUp::Count, &["", "1"]).worked), "2");
    assert!(sum(AddUp::Count, &["", "1"]).worked.partly.is_empty(), "each page was counted");
    // Nothing sold is 0, and nobody knows the smallest of nothing.
    assert_eq!(says(&sum(AddUp::Sum, &[]).worked), "0");
    assert_eq!(says(&sum(AddUp::Count, &[]).worked), "0");
    for how in [AddUp::Average, AddUp::Smallest, AddUp::Largest] {
        assert_eq!(says(&sum(how, &[]).worked), "no page has Weight");
    }
    assert_eq!(says(&sum(AddUp::Sum, &["", ""]).worked), "no page has Weight");
    let two = vec![(number("1"), Some("g")), (number("1"), Some("kg")), (number(""), Some("t"))];
    assert_eq!(says(&added(AddUp::Sum, "Weight", two.clone()).worked), "g and kg are two units");
    assert_eq!(says(&added(AddUp::Count, "Weight", two).worked), "3");

    // What is worked out from a sum of some pages says so too.
    let has = all(json!([
        {"id": "a", "name": "Kept", "field": "kept", "type": "number", "unit": "g"},
        {"id": "b", "name": "Sold", "field": "sold", "type": "number", "unit": "g"},
    ]));
    let formula = Formula::read("Kept - Sold", &has).unwrap();
    let sums = BTreeMap::from([("a".to_owned(), sum(AddUp::Sum, &["5", ""]).worked)]);
    let left = formula.work_out(&has, &page("sold: 2"), &sums);
    assert_eq!(says(&left), "3");
    assert_eq!(left.partly, BTreeMap::from([("Weight".to_owned(), LeftOut { empty: 1, unread: 0 })]));
}

#[test]
fn the_last_day_of_many_is_found_and_days_are_not_added() {
    let visit = &seeds()[7];
    let day = |text: &str| (written(visit, &page(&format!("begins: {text}"))), None);
    let days = || vec![day("2026-02-06 14:30"), day("2026-03-01"), day("2025-12-24")];
    assert_eq!(says(&added(AddUp::Largest, "Begins", days()).worked), "2026-03-01");
    assert_eq!(says(&added(AddUp::Smallest, "Begins", days()).worked), "2025-12-24");
    assert_eq!(says(&added(AddUp::Sum, "Begins", days()).worked), "only numbers can be added");
}

/// What a kind of page says in the five companies of the design.
struct Company {
    has: Value,
    /// The id of a property, and its formula.
    formulas: &'static [(&'static str, &'static str)],
    /// The id of a property, and what the pages that lead here give.
    sums: &'static [(&'static str, AddUp, &'static [&'static str])],
    page: &'static str,
    gives: &'static [(&'static str, &'static str)],
    /// A check, a page that holds it, and one that does not.
    checks: &'static [(&'static str, &'static str, &'static str)],
}

/// Scenario: computed-values: Five companies
#[test]
fn five_companies() {
    let companies = [
        // A tea shop: a Product.
        Company {
            has: json!([
                {"id": "sold", "name": "Sold", "field": "sold", "type": "number"},
                {"id": "in", "name": "Delivered", "field": "delivered", "type": "number"},
                {"id": "left", "name": "Left", "field": "left", "type": "number"},
                {"id": "price", "name": "Price", "field": "price", "type": "number", "unit": "EUR"},
                {"id": "cost", "name": "Cost", "field": "cost", "type": "number", "unit": "EUR"},
                {"id": "margin", "name": "Margin", "field": "margin", "type": "number", "unit": "%"}]),
            formulas: &[("left", "Delivered - Sold"), ("margin", "round((Price - Cost) / Price * 100, 1)")],
            sums: &[("sold", AddUp::Sum, &["3", "12", "5"])],
            page: "delivered: 100\nprice: 7.90\ncost: 5.20",
            gives: &[("left", "80"), ("margin", "34.2")],
            checks: &[("Price >= Cost", "price: 5\ncost: 5", "price: 4.99\ncost: 5")],
        },
        // An agency: Hours, a Project and an Invoice in one.
        Company {
            has: json!([
                {"id": "time", "name": "Time", "field": "time", "type": "number", "unit": "h"},
                {"id": "rate", "name": "Rate", "field": "rate", "type": "number", "unit": "EUR/h"},
                {"id": "amount", "name": "Amount", "field": "amount", "type": "number", "unit": "EUR"},
                {"id": "used", "name": "Used", "field": "used", "type": "number", "unit": "EUR"},
                {"id": "budget", "name": "Budget", "field": "budget", "type": "number", "unit": "EUR"},
                {"id": "left", "name": "Budget left", "field": "budget_left", "type": "number", "unit": "EUR"},
                {"id": "sent", "name": "Sent on", "field": "sent_on", "type": "date"},
                {"id": "due", "name": "Due", "field": "due", "type": "date"},
                {"id": "yes", "name": "Approved by", "field": "approved_by", "type": "who"},
                {"id": "who", "name": "Asked by", "field": "asked_by", "type": "who"}]),
            formulas: &[("amount", "Time * Rate"), ("left", "Budget - Used"), ("due", "Sent on + 30")],
            sums: &[("used", AddUp::Sum, &["187.50", "250"])],
            page: "time: 2.5\nrate: 75\nbudget: 1000\nsent_on: 2026-01-31",
            gives: &[("amount", "187.5"), ("left", "562.5"), ("due", "2026-03-02")],
            checks: &[(
                "Approved by != Asked by",
                "approved_by: people/ana\nasked_by: people/tom",
                "approved_by: people/ana\nasked_by: \"[[people/ana]]\"",
            )],
        },
        // A clinic desk: a Visit and a Patient in one.
        Company {
            has: json!([
                {"id": "from", "name": "Begins", "field": "begins", "type": "date_time"},
                {"id": "to", "name": "Ends", "field": "ends", "type": "date_time"},
                {"id": "length", "name": "Length", "field": "length", "type": "number", "unit": "min"},
                {"id": "state", "name": "State", "field": "state", "type": "status", "choices": [
                    {"id": "1", "word": "Planned"}, {"id": "2", "word": "Took place"}]},
                {"id": "doctor", "name": "Doctor", "field": "doctor", "type": "who"},
                {"id": "last", "name": "Last visit", "field": "last_visit", "type": "date"},
                {"id": "weeks", "name": "Weeks between", "field": "weeks", "type": "number"},
                {"id": "next", "name": "Next check", "field": "next_check", "type": "date"}]),
            formulas: &[("length", "minutes(Ends - Begins)"), ("next", "Last visit + Weeks between * 7")],
            sums: &[("last", AddUp::Largest, &["2026-01-05", "2025-11-20"])],
            page: "begins: 2026-01-05 09:40\nends: 2026-01-05 10:05\nweeks: 6",
            gives: &[("length", "25"), ("next", "2026-02-16")],
            checks: &[
                (
                    "Ends > Begins",
                    "begins: 2026-01-05 09:40\nends: 2026-01-05 10:05",
                    "begins: 2026-01-05 09:40\nends: 2026-01-05 09:05",
                ),
                (
                    "State != \"Took place\" or not empty(Doctor)",
                    "state: Took place\ndoctor: people/ruta",
                    "state: Took place",
                ),
            ],
        },
        // A workshop: a Part and an Order in one.
        Company {
            has: json!([
                {"id": "count", "name": "Count", "field": "count", "type": "number"},
                {"id": "price", "name": "Price", "field": "price", "type": "number", "unit": "EUR"},
                {"id": "cost", "name": "Cost", "field": "cost", "type": "number", "unit": "EUR"},
                {"id": "parts", "name": "Parts", "field": "parts", "type": "number", "unit": "EUR"},
                {"id": "work", "name": "Work", "field": "work", "type": "number", "unit": "h"},
                {"id": "rate", "name": "Rate", "field": "rate", "type": "number", "unit": "EUR/h"},
                {"id": "tax", "name": "Tax", "field": "tax", "type": "number", "unit": "%"},
                {"id": "total", "name": "Total", "field": "total", "type": "number", "unit": "EUR"},
                {"id": "on", "name": "Ordered", "field": "ordered", "type": "date"},
                {"id": "by", "name": "Delivery", "field": "delivery", "type": "date"}]),
            formulas: &[
                ("cost", "Count * Price"),
                ("total", "round((Parts + Work * Rate) * (100 + Tax) / 100, 2)"),
            ],
            sums: &[("parts", AddUp::Sum, &["13.60", "42.05"])],
            page: "count: 8\nprice: 1.70\nwork: 5.5\nrate: 48\ntax: 19",
            gives: &[("cost", "13.6"), ("total", "380.38")],
            checks: &[(
                "Delivery >= Ordered",
                "ordered: 2026-02-06\ndelivery: 2026-02-06",
                "ordered: 2026-02-06\ndelivery: 2026-02-05",
            )],
        },
        // A software team: an Outage, a Bug and a Service in one.
        Company {
            has: json!([
                {"id": "from", "name": "Began", "field": "began", "type": "date_time"},
                {"id": "to", "name": "Over", "field": "over", "type": "date_time"},
                {"id": "lasted", "name": "Lasted", "field": "lasted", "type": "number", "unit": "h"},
                {"id": "bugs", "name": "Open bugs", "field": "open_bugs", "type": "number"},
                {"id": "down", "name": "Down", "field": "down", "type": "number", "unit": "h"},
                {"id": "most", "name": "Promised", "field": "promised", "type": "number", "unit": "h"},
                {"id": "health", "name": "Health", "field": "health", "type": "words"},
                {"id": "state", "name": "State", "field": "state", "type": "status", "choices": [
                    {"id": "1", "word": "Open"}, {"id": "2", "word": "Done"}]},
                {"id": "release", "name": "Release", "field": "release", "type": "page"}]),
            formulas: &[
                ("lasted", "hours(Over - Began)"),
                ("health", "if Down > Promised or Open bugs > 10 then \"Look at it\" else \"Good\""),
            ],
            sums: &[("bugs", AddUp::Count, &["1", "1"]), ("down", AddUp::Sum, &["1.5", "3"])],
            page: "began: 2026-01-05 23:30\nover: 2026-01-06 01:00\npromised: 4",
            gives: &[("lasted", "1.5"), ("health", "Look at it")],
            checks: &[(
                "State != \"Done\" or not empty(Release)",
                "state: Done\nrelease: \"[[releases/1-4]]\"",
                "state: Done",
            )],
        },
    ];
    for company in companies {
        let has = all(company.has);
        let formula = |text: &str| Formula::read(text, &has).unwrap_or_else(|why| panic!("{text}: {why}"));
        let property = |id: &str| has.iter().find(|one| one.id == id).unwrap();
        let mut formulas = BTreeMap::new();
        for (id, text) in company.formulas {
            let read = formula(text);
            assert_eq!(read.unit_for(property(id).unit.as_deref()), Ok(property(id).unit.clone()), "{text}");
            assert_eq!(read.kind(), property(id).kind.unwrap(), "{text}");
            formulas.insert((*id).to_owned(), read);
        }
        assert_eq!(formula_circle(&formulas, &has), None);
        let sums = company.sums.iter().map(|(id, how, values)| {
            let property = property(id);
            let row = |value: &&str| {
                let worked = written(property, &page(&format!("{}: {value}", property.field)));
                (worked, property.unit.as_deref())
            };
            ((*id).to_owned(), added(*how, property.called(), values.iter().map(row)).worked)
        });
        let got = work_out(&formulas, &has, &page(company.page), &sums.collect());
        for (id, wanted) in company.gives {
            assert_eq!(says(&got[*id]), *wanted, "{id}");
        }
        for (text, good, bad) in company.checks {
            let check = formula(text);
            assert_eq!(check.kind(), FieldKind::Check);
            let on = |front: &str| says(&check.work_out(&has, &page(front), &BTreeMap::new()));
            assert_eq!([on(good), on(bad)], ["yes", "no"], "{text}");
            assert!(check.work_out(&has, &[], &BTreeMap::new()).value != Ok(Got::YesNo(false)), "{text}");
        }
    }
}

const PIECES: &[&str] = &[
    "Stock",
    "Price",
    "Pieces",
    "Next visit",
    "Begins",
    "Organic",
    "State",
    "[Cost/h]",
    "Grower",
    "{p-2}",
    "1",
    "0",
    "2.5",
    "99999999999999999999999999999999999999",
    "0.00000000000000000000001",
    "2026-02-06",
    "\"Ready\"",
    "yes",
    "+",
    "-",
    "*",
    "/",
    "(",
    ")",
    "<",
    ">=",
    "=",
    "!=",
    ",",
    "and",
    "or",
    "not",
    "if",
    "then",
    "else",
    "round(",
    "min(",
    "max(",
    "empty(",
    "hours(",
    "é",
    "[",
    "\"",
    "{",
    "=",
    " ",
];

/// Words by chance: most are no formula. None may stop the program, and what is read can be written and read again.
#[test]
fn any_words_end_in_an_answer() {
    let mut dice = Dice(0x5eed);
    let (seeds, mut read_well) = (seeds(), 0);
    let page = page("stock: 7\npieces: 0\nvisit: 2026-02-06\norganic: true\nstate: Growing\ncost: 3");
    for _ in 0..60_000 {
        let text: Vec<_> = (0..1 + dice.below(9)).map(|_| dice.of(PIECES)).collect();
        let text = text.join(" ");
        let Ok(formula) = Formula::read(&text, &seeds) else { continue };
        read_well += 1;
        let worked = formula.work_out(&seeds, &page, &BTreeMap::new());
        for text in [formula.stored(), formula.in_words(&seeds)] {
            let again = Formula::read(&text, &seeds).unwrap_or_else(|why| panic!("{text}: {why}"));
            assert_eq!(again.work_out(&seeds, &page, &BTreeMap::new()), worked, "{text}");
        }
    }
    assert!((1_000..20_000).contains(&read_well), "{read_well} were formulas");
}

/// A formula of numbers by chance, and what it gives when whole numbers of hundredths are reckoned by hand.
fn sum_by_chance(dice: &mut Dice, deep: usize) -> (String, i128, i128) {
    if deep == 0 || dice.below(4) == 0 {
        let part = i128::try_from(dice.below(1000)).unwrap();
        return (format!("{}.{:02}", part / 100, part % 100), part, 100);
    }
    let (one, a, b) = sum_by_chance(dice, deep - 1);
    let (two, c, d) = sum_by_chance(dice, deep - 1);
    match dice.below(4) {
        0 => (format!("({one} + {two})"), a * d + c * b, b * d),
        1 => (format!("({one} - {two})"), a * d - c * b, b * d),
        2 => (format!("({one} * {two})"), a * c, b * d),
        _ if c != 0 => (format!("({one} / {two})"), a * d * c.signum(), b * c.abs()),
        _ => (one, a, b),
    }
}

/// Scenario: computed-values: Thirds
#[test]
fn any_reckoning_is_exact() {
    let mut dice = Dice(0xfac7);
    let mut different = BTreeSet::new();
    for _ in 0..20_000 {
        let (text, whole, parts) = sum_by_chance(&mut dice, 3);
        let formula = Formula::read(&text, &[]).unwrap();
        let worked = formula.work_out(&[], &[], &BTreeMap::new());
        assert_eq!(worked.value, Ok(Got::Number(Exact::of(whole, parts).unwrap())), "{text}");
        different.insert(says(&worked));
    }
    assert!(different.len() > 5_000);
}

#[test]
fn the_longest_formulas_end() {
    let long = format!("1{}", "+1".repeat(499));
    assert_eq!(gives(&long, ""), "500");
    let deep = format!("{}1{}", "(".repeat(30), ")".repeat(30));
    assert_eq!(gives(&deep, ""), "1");
    let halves = format!("1{}", "/3".repeat(400));
    assert_eq!(gives(&halves, ""), "the number is too long to reckon with");
}

/// Scenario: computed-values: Several people
#[test]
fn whoever_asks_never_approves_for_themselves() {
    let is = |sign: &str, approved: &str, asked: &str| {
        gives(&format!("Approved by {sign} Asked by"), &format!("approved: {approved}\nasked: {asked}"))
    };
    for (approved, asked, same, apart) in [
        ("people/ana", "people/ben", "no", "yes"),
        ("people/ana", "people/ana", "yes", "no"),
        ("people/ana", "\"[[people/ana]]\"", "yes", "no"),
        ("[people/ana, people/ben]", "[people/ben, people/ana]", "yes", "no"),
        // Ana stands on both sides, so she would say yes to herself.
        ("[people/ana, people/ben]", "people/ana", "no", "no"),
        ("people/ana", "[people/ben, people/ana]", "no", "no"),
        ("[people/ana, people/ben]", "[people/tom, people/ruta]", "no", "yes"),
    ] {
        assert_eq!(
            [is("=", approved, asked), is("!=", approved, asked)],
            [same, apart],
            "{approved}, {asked}"
        );
    }
    for (approved, asked, wanted) in [
        ("", "people/ana", "Approved by is missing"),
        ("[]", "people/ana", "Approved by is missing"),
        ("people/ana", "", "Asked by is missing"),
        ("\"[[]]\"", "people/ana", "Approved by cannot be read"),
        ("Ana", "people/ana", "Approved by cannot be read"),
        ("\"[[people/ana|Ana]]\"", "people/ana", "Approved by cannot be read"),
        ("[people/ben, Ana]", "people/ana", "Approved by cannot be read"),
    ] {
        assert_eq!(
            [is("=", approved, asked), is("!=", approved, asked)],
            [wanted, wanted],
            "{approved}, {asked}"
        );
    }
}

/// Scenario: computed-values: Thousands of pages
#[test]
fn an_average_margin_over_ten_thousand_sales() {
    let has = all(json!([
        {"id": "p", "name": "Price", "field": "price", "type": "number", "unit": "EUR"},
        {"id": "c", "name": "Cost", "field": "cost", "type": "number", "unit": "EUR"}]));
    let margin = Formula::read("(Price - Cost) / Price * 100", &has).unwrap();
    let mut dice = Dice(0x5a1e);
    // The same by hand in whole numbers: each margin with 18 places, half away from zero.
    let (mut by_hand, places) = (0_i128, 10_i128.pow(18));
    let mut rows = Vec::new();
    for _ in 0..10_000 {
        let price = i128::try_from(1 + dice.below(99_999)).unwrap();
        let cost = i128::try_from(dice.below(120_000)).unwrap();
        let front =
            format!("price: {}.{:02}\ncost: {}.{:02}", price / 100, price % 100, cost / 100, cost % 100);
        rows.push((margin.work_out(&has, &page(&front), &BTreeMap::new()), Some("%")));
        let (over, sign) = ((price - cost).abs() * 100 * places, (price - cost).signum());
        by_hand += sign * ((over * 2 + price) / (price * 2));
    }
    let sum = added(AddUp::Sum, "Margin", rows.iter().cloned());
    assert_eq!(sum.worked.value, Ok(Got::Number(Exact::of(by_hand, places).unwrap())));
    let average = added(AddUp::Average, "Margin", rows);
    assert_eq!(average.worked.value, Ok(Got::Number(Exact::of(by_hand, places * 10_000).unwrap())));
}

/// Scenario: computed-values: A formula and the unit of its property
#[test]
fn percent_is_no_weight() {
    for (text, wanted, is) in [
        ("Stock * Germination / 100", Some("g"), Some("g")),
        // Nobody chose one, so it is the one of the formula and never none.
        ("Stock * Germination / 100", None, Some("g")),
        ("Stock * Germination / 100", Some(" "), Some("g")),
        ("Price / Price * 100", Some("%"), Some("%")),
        ("Price / Price * 100", None, None),
        ("Germination * 1", Some("%"), Some("%")),
        ("2 + 3", Some("kg"), Some("kg")),
        ("Price / Time", Some("EUR / hour"), Some("EUR / hour")),
    ] {
        assert_eq!(read(text).unit_for(wanted), Ok(is.map(str::to_owned)), "{text} in {wanted:?}");
    }
    for (text, wanted, says) in [
        ("Stock * Germination / 100", "kg", "in g, and not in kg"),
        ("Germination * 1", "kg", "in %, and not in kg"),
        ("Stock * 1", "%", "in g, and not in %"),
        ("Price / Price * 100", "kg", "nothing in this formula says kg"),
        ("Pieces * 12", "g", "nothing in this formula says g"),
        ("Next visit + 1", "g", "a day"),
    ] {
        let why = read(text).unit_for(Some(wanted)).unwrap_err();
        assert!(why.contains(says), "{text}: {why}");
    }
}

/// Scenario: computed-values: A time with its zone
#[test]
fn a_time_with_its_zone_is_read() {
    let gives = |text: &str, begins: &str, ends: &str| {
        gives(text, &format!("begins: {begins}\nends: {ends}\nvisit: 2026-02-06"))
    };
    let (minutes, zones) = ("minutes(Ends - Begins)", "one time says its zone and the other does not");
    for (text, begins, ends, wanted) in [
        (minutes, "2026-02-06T14:30:00Z", "2026-02-06T15:15:00Z", "45"),
        (minutes, "2026-02-06 14:30+07:00", "2026-02-06T08:00Z", "30"),
        (minutes, "2026-02-06T14:30:00", "2026-02-06 14:31", "1"),
        (minutes, "2026-02-06 14:30", "2026-02-06T15:15:00Z", zones),
        ("Ends > Begins", "2026-02-06 14:30", "2026-02-06T15:15:00Z", zones),
        ("max(Ends, Begins)", "2026-02-06 14:30", "2026-02-06T15:15:00Z", zones),
        // Its day is the one that is written there.
        ("Begins = Next visit", "2026-02-06 02:30+07:00", "", "yes"),
        ("Begins + 1", "2026-02-06 02:30+07:00", "", "2026-02-07 02:30+07:00"),
        ("Begins + 1", "2026-02-06T02:30:00-03:30", "", "2026-02-07 02:30-03:30"),
        ("Begins + 1", "2026-02-06T02:30:15Z", "", "2026-02-07 02:30:15Z"),
        ("Begins + 1", "2026-02-06 02:30 maybe", "", "Begins cannot be read"),
        ("Begins + 1", "2026-02-06 02:30+7", "", "Begins cannot be read"),
        ("Begins + 1", "2026-02-06 02:30+99:00", "", "Begins cannot be read"),
    ] {
        assert_eq!(gives(text, begins, ends), wanted, "{text}: {begins}, {ends}");
    }
}

/// Scenario: computed-values: Some pages say nothing
#[test]
fn a_value_that_cannot_be_read_is_not_a_missing_one() {
    let rows = |all: &[&str]| all.iter().map(|text| (number(text), Some("g"))).collect::<Vec<_>>();
    let long = format!("\"{}\"", "9".repeat(60));
    let none = added(AddUp::Sum, "Weight", rows(&["", "many", &long]));
    assert_eq!(says(&none.worked), "Weight cannot be read on 2 pages, and no other has it");
    assert_eq!(none.left_out, LeftOut { empty: 1, unread: 2 });
    let some = added(AddUp::Largest, "Weight", rows(&["", "many", "4"]));
    assert_eq!(some.worked.partly, BTreeMap::from([("Weight".to_owned(), LeftOut { empty: 1, unread: 1 })]));
}

/// Scenario: computed-values: Thousands of pages
#[test]
fn a_sum_says_if_it_rounded_first() {
    let part = |text: &str| (read(text).work_out(&[], &[], &BTreeMap::new()), None);
    let sum = |texts: &[&str]| added(AddUp::Sum, "Part", texts.iter().map(|text| part(text))).worked;
    let whole = sum(&["1 / 3", "1 / 3", "1 / 3"]);
    assert!(whole.rounded);
    assert_eq!(says(&whole), "1", "what people see is right in all its places");
    assert!(!sum(&["1 / 8", "0.000000000000000001"]).rounded);
    // The largest is only found, and nothing is added.
    let largest = added(AddUp::Largest, "Part", ["1 / 3", "1 / 7"].map(part)).worked;
    assert_eq!((largest.rounded, largest.value), (false, part("1 / 3").0.value));
    // Whatever is worked out from it says so too.
    let has = all(json!([{"id": "a", "name": "All", "field": "all", "type": "number"}]));
    let twice = Formula::read("All * 2", &has).unwrap();
    assert!(twice.work_out(&has, &[], &BTreeMap::from([("a".to_owned(), whole)])).rounded);
}

#[test]
fn a_share_is_a_part_of_the_whole() {
    assert_eq!(says(&share(&number("1"), &number("3"))), "33.3333333333");
    assert_eq!(says(&share(&number("5"), &number("4"))), "125");
    assert_eq!(says(&share(&number("5"), &number("0"))), "it would divide by zero");
    assert_eq!(says(&share(&number("5"), &number(""))), "weight is missing");
    for (one, two, same) in [
        (Some("EUR/h"), Some("EUR / hour"), true),
        (None, Some(""), true),
        (Some("g"), Some("kg"), false),
        (Some("g"), None, false),
        (Some("%"), None, false),
    ] {
        assert_eq!(same_unit(one, two), same, "{one:?}, {two:?}");
    }
}

#[test]
fn a_day_has_its_week_and_its_month() {
    for (text, groups) in [
        ("2026-02-06", ["2026-02-06", "2026-02-02", "2026-02", "2026"]),
        ("2026-02-02 00:00", ["2026-02-02", "2026-02-02", "2026-02", "2026"]),
        ("2026-02-01 23:59", ["2026-02-01", "2026-01-26", "2026-02", "2026"]),
        ("2027-01-01T01:00:00+07:00", ["2027-01-01", "2026-12-28", "2027-01", "2027"]),
        ("1969-12-31", ["1969-12-31", "1969-12-29", "1969-12", "1969"]),
    ] {
        let day = Moment::read(text).unwrap();
        assert_eq!([day.day(), day.week(), day.month(), day.year()], groups, "{text}");
    }
}
