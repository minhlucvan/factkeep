//! Which values a kind of page takes. A rule looks only at what a write brings, so what stood there before stays.

use std::collections::BTreeMap;

use factkeep_contract::{FieldKind, Property};

use crate::collections::words;
use crate::fields::{Field, FieldValue, Said, fits, is_empty, said_of};
use crate::formula::{Formula, Got, Moment, work_out, written};
use crate::held_checks::HeldCheck;
use crate::numbers::Digits;
use crate::page_kinds::named_through;
use crate::plain::short;

/// A value that a kind does not take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unfitting {
    /// The word in the page.
    pub name: String,
    /// What fits, in a sentence for people.
    pub fits: String,
}

/// What people call the kind that a property leads to, if this word of its value leads to a page of another one. A page
/// that nobody knows is of no other kind.
pub type Apart<'a> = &'a dyn Fn(&Property, &str) -> Option<String>;

/// What fits, if this value of the property does not.
#[must_use]
pub fn unfit(property: &Property, held: &FieldValue, apart: Apart<'_>) -> Option<String> {
    if property.removed || is_empty(held) {
        return None;
    }
    if property.is_worked_out() {
        return Some(format!("{} is worked out, so nobody writes it", short(property.called())));
    }
    let choices: Vec<&str> =
        property.choices.iter().filter(|one| !one.removed).map(|one| one.word.as_str()).collect();
    let kind = property.kind.or_else(|| (!choices.is_empty()).then_some(FieldKind::Choice))?;
    let name = short(property.called());
    // A calendar shows whatever looks like a day. Here it has to be one.
    let is_no_day = matches!(kind, FieldKind::Date | FieldKind::DateTime)
        && words(held).iter().any(|word| Moment::read(word).is_none());
    if is_no_day || !fits(property, kind, held) {
        return Some(match kind {
            FieldKind::Number => match property.unit.as_deref().map(short) {
                Some(unit) => format!("{name} is a number, without its unit {unit}"),
                None => format!("{name} is a number"),
            },
            FieldKind::Date => format!("{name} is a day, such as 2026-02-06"),
            FieldKind::DateTime => format!("{name} is a day with its time, such as 2026-02-06 14:30"),
            FieldKind::Check => format!("{name} is yes or no: write true or false"),
            FieldKind::Page => format!("{name} is a link to a page, such as [[farms/ito]]"),
            FieldKind::Who => format!("{name} is a person or an agent, such as people/ana"),
            FieldKind::Many => format!("{name} has only these: {}", short(&choices.join(", "))),
            FieldKind::Choice | FieldKind::Status => {
                format!("{name} is one of these: {}", short(&choices.join(", ")))
            }
            // Only what the front matter says in a way of its own does not fit here.
            FieldKind::Words | FieldKind::File => format!("{name} is plain words"),
        });
    }
    match kind {
        FieldKind::Number => beyond(property, held).map(|limits| format!("{name} {limits}")),
        FieldKind::Page => {
            let other = words(held).into_iter().find_map(|word| apart(property, word))?;
            Some(format!("{name} leads only to pages of the kind {}", short(&other)))
        }
        _ => None,
    }
}

/// The limits of a number that is beyond them.
fn beyond(property: &Property, held: &FieldValue) -> Option<String> {
    // A limit that is no plain number, such as 1e300, stops nobody.
    let read = |limit: Option<String>| limit.and_then(|limit| Some((Digits::held(&limit)?, limit)));
    let least = read(property.min.as_ref().map(ToString::to_string));
    let most = read(property.max.as_ref().map(ToString::to_string));
    let is_beyond = words(held).into_iter().filter_map(Digits::held).any(|number| {
        least.as_ref().is_some_and(|(least, _)| number < *least)
            || most.as_ref().is_some_and(|(most, _)| number > *most)
    });
    is_beyond.then(|| match (least, most) {
        (Some((_, least)), Some((_, most))) => format!("goes from {least} to {most}"),
        (Some((_, least)), None) => format!("is at least {least}"),
        (_, Some((_, most))) => format!("is at most {most}"),
        (None, None) => String::new(),
    })
}

/// The values that a write brings and that do not fit: those that are new or changed, and those that are needed and gone.
#[must_use]
pub fn unfit_changes(
    before: &[Field],
    after: &[Field],
    properties: &[Property],
    apart: Apart<'_>,
) -> Vec<Unfitting> {
    let mut found = Vec::new();
    for property in properties.iter().filter(|one| !one.removed) {
        let was: Vec<&FieldValue> =
            before.iter().filter(|one| property.has(&one.name)).map(|one| &one.held).collect();
        for field in after.iter().filter(|one| property.has(&one.name)) {
            let brought = match &field.held {
                held if was.contains(&held) => continue,
                // Of a list only the words count that were not there.
                FieldValue::Many(all) => {
                    let known: Vec<&str> = was.iter().flat_map(|held| words(held)).collect();
                    let new = all.iter().filter(|word| !known.contains(&word.as_str())).cloned().collect();
                    FieldValue::Many(new)
                }
                held => held.clone(),
            };
            let fits = unfit(property, &brought, apart).map(|fits| match &property.formula {
                Some(formula) => match Formula::read(formula, properties) {
                    Ok(formula) => format!("{fits}: {}", short(&formula.in_words(properties))),
                    Err(_) => fits,
                },
                None if property.from.is_some() => {
                    format!("{} is added up from other pages, so nobody writes it", short(property.called()))
                }
                None => fits,
            });
            found.extend(fits.map(|fits| Unfitting { name: field.name.clone(), fits }));
        }
        let had_one = matches!(said_of(property, before), Said::Held(_) | Said::Both(_));
        if had_one && is_missing(property, after) {
            let fits = format!("{} is needed", short(property.called()));
            found.push(Unfitting { name: property.field.clone(), fits });
        }
    }
    found
}

/// The checks that a write breaks, each once for every value that it asks and that the write changed. Give only those that
/// a person approved: see [`approved_check`](crate::approved_check).
///
/// A page that broke one before stays as it is, as long as nobody touches what that check asks. If something is missing, a
/// check refuses nothing.
#[must_use]
pub fn unfit_checks(before: &[Field], after: &[Field], checks: &[HeldCheck]) -> Vec<Unfitting> {
    checks.iter().flat_map(|held| broken(before, after, held)).collect()
}

fn broken(
    before: &[Field],
    after: &[Field],
    HeldCheck { check, properties, .. }: &HeldCheck,
) -> Vec<Unfitting> {
    let Ok(holds) = Formula::read(&check.holds, properties) else { return Vec::new() };
    let worked = properties
        .iter()
        .filter(|one| !one.removed)
        .filter_map(|one| Some((one.id.clone(), Formula::read(one.formula.as_deref()?, properties).ok()?)));
    let formulas: BTreeMap<String, Formula> = worked.collect();
    let after_worked = work_out(&formulas, properties, after, &BTreeMap::new());
    let touched = |id: &str| {
        let property = properties.iter().find(|one| one.id == id && !one.is_worked_out())?;
        let is_other = written(property, before).value != written(property, after).value;
        is_other.then_some(property)
    };
    if holds.work_out(properties, after, &after_worked).value != Ok(Got::YesNo(false)) {
        return Vec::new();
    }
    let asked = named_through(holds.uses(), properties);
    let named = asked.iter().filter_map(|id| touched(id)).map(|property| {
        let field = after.iter().find(|field| property.has(&field.name));
        let name = field.map_or(&property.field, |field| &field.name).clone();
        Unfitting { name, fits: check.words.clone() }
    });
    named.collect()
}

/// Whether a page of this kind should have a value there, and has none.
#[must_use]
pub fn is_missing(property: &Property, fields: &[Field]) -> bool {
    property.needed && !property.removed && matches!(said_of(property, fields), Said::Missing | Said::Empty)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use factkeep_contract::KindCheck;

    use super::*;
    use crate::editing::written::Dice;
    use crate::fields;

    fn seeds() -> Vec<Property> {
        serde_json::from_value(json!([
            {"id": "g", "name": "Germination", "field": "germination", "was": ["sprouts"], "type": "number", "min": 0, "max": 100},
            {"id": "s", "name": "State", "field": "state", "type": "status", "needed": true, "choices": [
                {"id": "1", "word": "Ready", "was": ["Done"]}, {"id": "2", "word": "Growing"}, {"id": "3", "word": "Lost", "removed": true}]},
            {"id": "d", "name": "Tested", "field": "tested", "type": "date"},
            {"id": "o", "name": "Organic", "field": "organic", "type": "check"},
            {"id": "b", "name": "Grower", "field": "grower", "type": "page", "to": {"key": "types/grower"}},
            {"id": "w", "name": "Looks after it", "field": "who", "type": "who"},
            {"id": "p", "name": "Price", "field": "price", "type": "number", "min": 0.5, "unit": "EUR"},
            {"id": "l", "name": "Left", "field": "left", "type": "number", "max": 9000},
            {"id": "t", "name": "Tags", "field": "tags", "type": "many", "choices": [{"id": "1", "word": "red"}, {"id": "2", "word": "old"}]},
            {"id": "n", "name": "Note", "field": "note"},
            {"id": "x", "field": "gone", "type": "number", "removed": true},
        ]))
        .unwrap()
    }

    /// `farms/x` is a page of another kind.
    fn apart(property: &Property, word: &str) -> Option<String> {
        (property.to.is_some() && word == "[[farms/x]]").then(|| "Grower".into())
    }

    fn page(front: &str) -> Vec<Field> {
        fields(&format!("---\n{front}\n---\n\nText\n"))
    }

    fn refused(before: &str, after: &str) -> Vec<String> {
        let all = unfit_changes(&page(before), &page(after), &seeds(), &apart);
        all.into_iter().map(|one| one.fits).collect()
    }

    /// Scenario: kind-values: A number that is too large
    /// Scenario: kind-values: Each kind of value
    #[test]
    fn each_kind_of_value_has_its_own_sentence() {
        for (front, says) in [
            ("germination: 120", "Germination goes from 0 to 100"),
            ("germination: -1", "Germination goes from 0 to 100"),
            ("germination: 120.", "Germination goes from 0 to 100"),
            ("germination: -.5", "Germination goes from 0 to 100"),
            ("germination: \"120.\"", "Germination goes from 0 to 100"),
            ("germination: many", "Germination is a number"),
            ("sprouts: 120", "Germination goes from 0 to 100"),
            ("price: 0.2", "Price is at least 0.5"),
            ("price: 3 EUR", "Price is a number, without its unit EUR"),
            ("left: 9000.5", "Left is at most 9000"),
            ("state: Broken", "State is one of these: Ready, Growing"),
            ("state: Lost", "State is one of these: Ready, Growing"),
            ("tags: [red, new]", "Tags has only these: red, old"),
            ("tested: 2026-02-30", "Tested is a day, such as 2026-02-06"),
            ("organic: yes please", "Organic is yes or no: write true or false"),
            ("grower: \"[[farms/x]]\"", "Grower leads only to pages of the kind Grower"),
            ("grower: Ito", "Grower is a link to a page, such as [[farms/ito]]"),
            ("who: Ana", "Looks after it is a person or an agent, such as people/ana"),
        ] {
            assert_eq!(refused("", front), [says], "{front}");
        }
        for front in [
            "germination: 100",
            "germination: 100.",
            "germination: .5",
            "state: Done",
            "grower: \"[[farms/nobody-knows]]\"",
            "grower: \"\"",
            "note: 120",
            "gone: words",
            "other: 120",
            "who: people/ana",
            "tags: [red, old]",
        ] {
            assert_eq!(refused("", front), [""; 0], "{front}");
        }
        let two = unfit_changes(&[], &page("germination: 120\ntested: soon"), &seeds(), &apart);
        assert_eq!(two.iter().map(|one| &*one.name).collect::<Vec<_>>(), ["germination", "tested"]);
    }

    /// Scenario: kind-values: Something needed is taken away
    #[test]
    fn what_is_needed_cannot_be_taken_away() {
        assert_eq!(refused("state: Ready", "tested: 2026-02-06"), ["State is needed"]);
        assert_eq!(refused("state: Ready", "state:"), ["State is needed"]);
        assert_eq!(refused("", "tested: 2026-02-06"), [""; 0], "a page can begin without it");
        assert_eq!(refused("state:", "state:"), [""; 0]);
        let state = &seeds()[1];
        assert!(is_missing(state, &page("state:")) && is_missing(state, &[]));
        assert!(!is_missing(state, &page("state: Broken")) && !is_missing(&seeds()[0], &[]));
    }

    /// Scenario: kind-values: A rule comes later
    #[test]
    fn what_stood_there_stays() {
        assert_eq!(
            refused("germination: 120\nstate: Broken", "germination: 120\nstate: Broken\nleft: 3"),
            [""; 0]
        );
        assert_eq!(refused("sprouts: 120", "germination: 120"), [""; 0], "only its word is another one");
        assert_eq!(refused("germination: 120", "germination: 121"), ["Germination goes from 0 to 100"]);
        assert_eq!(refused("tags: [blue, red]", "tags: [red, blue, old]"), [""; 0]);
        assert_eq!(refused("tags: [blue]", "tags: [blue, green]"), ["Tags has only these: red, old"]);
        assert_eq!(
            unfit(&seeds()[0], &FieldValue::One("120".into()), &apart).unwrap(),
            "Germination goes from 0 to 100"
        );
    }

    /// Scenario: kind-values: Random pages and rules
    #[test]
    fn an_edit_is_refused_exactly_if_it_brings_what_does_not_fit() {
        // Each value with whether it fits, known without the rule.
        const GERMINATION: [(&str, bool); 6] =
            [("0", true), ("99.9", true), ("100", true), ("100.1", false), ("-3", false), ("x", false)];
        const STATE: [(&str, bool); 5] =
            [("Ready", true), ("Done", true), ("Growing", true), ("Lost", false), ("ready", false)];
        const TESTED: [(&str, bool); 4] =
            [("2026-02-06", true), ("2024-02-29", true), ("2026-02-29", false), ("today", false)];
        let all = [("germination", &GERMINATION[..]), ("state", &STATE[..]), ("tested", &TESTED[..])];
        let mut dice = Dice(0x5eed_5eed);
        let (mut taken, mut not_taken) = (0, 0);
        for _ in 0..20_000 {
            let (mut before, mut after, mut wrong) = (String::new(), String::new(), Vec::new());
            for (name, values) in all {
                let mut one = || (dice.below(4) > 0).then(|| values[dice.below(values.len())]);
                let (was, now) = (one(), one());
                was.iter().for_each(|(value, _)| before.push_str(&format!("{name}: {value}\n")));
                now.iter().for_each(|(value, _)| after.push_str(&format!("{name}: {value}\n")));
                let brings =
                    now.is_some_and(|(value, fits)| !fits && was.is_none_or(|(was, _)| was != value));
                if brings || name == "state" && was.is_some() && now.is_none() {
                    wrong.push(name);
                }
            }
            let found = unfit_changes(&page(&before), &page(&after), &seeds(), &apart);
            assert_eq!(found.iter().map(|one| &*one.name).collect::<Vec<_>>(), wrong, "{before}\n{after}");
            *(if wrong.is_empty() { &mut taken } else { &mut not_taken }) += 1;
        }
        assert!(taken > 2_000 && not_taken > 2_000, "{taken} taken, {not_taken} not");
    }

    fn visits() -> Vec<Property> {
        serde_json::from_value(json!([
            {"id": "f", "name": "Begins", "field": "begins", "was": ["from"], "type": "date_time"},
            {"id": "t", "name": "Ends", "field": "ends", "type": "date_time"},
            {"id": "l", "name": "Length", "field": "length", "type": "number", "unit": "min", "formula": "minutes({t} - {f})"},
            {"id": "n", "name": "Notes", "field": "notes", "type": "number", "from":
                {"kind": {"key": "types/note"}, "through": "x", "how": "count"}},
        ]))
        .unwrap()
    }

    /// Scenario: computed-values: Written by hand
    #[test]
    fn nobody_writes_what_is_worked_out() {
        let refused = |before: &str, after: &str| {
            let all = unfit_changes(&page(before), &page(after), &visits(), &apart);
            all.into_iter().map(|one| (one.name, one.fits)).collect::<Vec<_>>()
        };
        let length = "Length is worked out, so nobody writes it: minutes(Ends - Begins)";
        assert_eq!(refused("", "length: 45"), [("length".to_owned(), length.to_owned())]);
        let notes = "Notes is added up from other pages, so nobody writes it";
        assert_eq!(refused("", "notes: 3"), [("notes".to_owned(), notes.to_owned())]);
        // What stood there before the formula came stays, does not count, and can be taken away.
        assert_eq!(refused("length: 45", "length: 45\nends: 2026-02-06"), []);
        assert_eq!(refused("length: 45", "length: 46").len(), 1);
        assert_eq!(refused("length: 45", ""), []);
        assert!(
            unfit(&visits()[2], &FieldValue::One("45".into()), &apart).unwrap().contains("nobody writes it")
        );
    }

    /// Scenario: computed-values: The end before the beginning
    /// Scenario: computed-values: Pages from before a check
    #[test]
    fn a_check_is_asked_of_what_a_write_brings() {
        let check = |words: &str, holds: &str| HeldCheck {
            check: KindCheck { id: words.into(), words: words.into(), holds: holds.into() },
            properties: visits(),
            is_newest: true,
        };
        let checks = [
            check("A visit ends after it begins.", "{t} > {f}"),
            check("A visit has at most an hour.", "{l} <= 60"),
        ];
        let refused = |before: &str, after: &str| {
            let all = unfit_checks(&page(before), &page(after), &checks);
            all.into_iter().map(|one| (one.name, one.fits)).collect::<Vec<_>>()
        };
        let ends = |name: &str| vec![(name.to_owned(), "A visit ends after it begins.".to_owned())];
        let (good, bad) = (
            "begins: 2026-02-06 09:00\nends: 2026-02-06 09:30",
            "begins: 2026-02-06 09:00\nends: 2026-02-06 08:30",
        );
        assert_eq!(refused("", good), []);
        // A form that puts back what was not taken needs both, or it would save half of what was brought.
        assert_eq!(refused("", bad), [ends("begins"), ends("ends")].concat());
        assert_eq!(refused(good, bad), ends("ends"), "it names what was changed");
        assert_eq!(refused(good, "from: 2026-02-06 09:45\nends: 2026-02-06 09:30"), ends("from"));
        // A page from before stays, as long as nobody touches what the check asks.
        assert_eq!(refused(bad, &format!("{bad}\nnote: new")), []);
        assert_eq!(refused(bad, "begins: 2026-02-06 09:00\nends: 2026-02-06 08:45"), ends("ends"));
        assert_eq!(refused(bad, good), []);
        // Something missing refuses nothing, and neither does a check that cannot be read any more.
        assert_eq!(refused(good, "begins: 2026-02-06 09:00"), []);
        let broken = [check("It is right.", "{gone} > 1")];
        assert_eq!(unfit_checks(&[], &page(bad), &broken), []);
        // Through a formula of the page. What the page itself says of that does not count.
        let long = "begins: 2026-02-06 09:00\nends: 2026-02-06 10:30\nlength: 5";
        assert_eq!(refused("length: 5", long)[0].1, "A visit has at most an hour.");
    }

    /// Scenario: kind-values: Each kind of value
    #[test]
    fn a_time_that_nobody_can_read_does_not_fit() {
        let refused = |after: &str| unfit_changes(&[], &page(after), &visits(), &apart).len();
        for good in ["2026-02-06", "2026-02-06 09:00", "2026-02-06T09:00:00Z", "2026-02-06T09:00:00+07:00"] {
            assert_eq!(refused(&format!("begins: {good}")), 0, "{good}");
        }
        for bad in ["2026-02-06 soon", "2026-02-06 25:00", "2026-02-06 09:00 maybe"] {
            assert_eq!(refused(&format!("begins: {bad}")), 1, "{bad}");
        }
    }
}
