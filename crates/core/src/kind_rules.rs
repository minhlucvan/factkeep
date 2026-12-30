//! What the rule of a kind says in plain words, whether it can be, and when it happens.
//!
//! The time is always given, so each rule can be tried for any day. Which rules count at all says
//! [`counting`](crate::counting).

use factkeep_contract::{FieldKind, KindRule, PageKind, Property, Test, Then, Timestamp, When, Whom};

use crate::collections::{holds_on, words};
use crate::fields::{Field, Said, said_of};
use crate::numbers::Digits;
use crate::plain::{safe, short};

/// So many days may lie between a day in a page and what a rule does about it: ten years.
const MOST_DAYS: u32 = 3_650;
const DAY: i64 = 24 * 60 * 60_000;

/// Why a rule cannot be, or nothing. Whoever writes one is refused with this.
#[must_use]
pub fn kind_rule_problem(rule: &KindRule, properties: &[Property]) -> Option<String> {
    let find = |id: &str| {
        let found = properties.iter().find(|one| one.id == id && !one.removed);
        found.ok_or_else(|| {
            format!(
                "the rule names `{}`, and this kind has nothing with that id: look at the kind again",
                short(id)
            )
        })
    };
    let check = || {
        match &rule.when {
            When::Becomes { property, test, value } => can_ask(find(property)?, *test, value)?,
            When::Changes { property } => drop(find(property)?),
            When::Before { property, days } => {
                let property = find(property)?;
                if !matches!(property.kind, Some(FieldKind::Date | FieldKind::DateTime)) {
                    return Err(format!(
                        "{} is no day, so nothing can come before it",
                        short(property.called())
                    ));
                }
                in_reach(0, *days)?;
            }
            When::Quiet { days } => in_reach(1, *days)?,
            When::Approved => {}
        }
        let (said, whom) = match &rule.then {
            Then::Task { words, whom } => (words, whom.as_ref()),
            Then::Tell { words, whom } => (words, Some(whom)),
        };
        if said.trim().is_empty() || said.chars().count() > PageKind::MOST_WORDS {
            return Err(format!("what it says must have 1 to {} letters", PageKind::MOST_WORDS));
        }
        match whom {
            Some(Whom::Property(id)) => {
                let property = find(id)?;
                let is_who = property.kind == Some(FieldKind::Who);
                is_who.then_some(()).ok_or_else(|| format!("{} names no person", short(property.called())))
            }
            Some(Whom::Is(key)) => {
                let is_known = ["people/", "agents/"].iter().any(|place| key.as_str().starts_with(place));
                is_known.then_some(()).ok_or_else(|| format!("`{key}` is no person and no agent"))
            }
            None => Ok(()),
        }
    };
    check().err()
}

fn in_reach(least: u32, days: u32) -> Result<(), String> {
    let is_good = (least..=MOST_DAYS).contains(&days);
    is_good.then_some(()).ok_or_else(|| format!("the days of a rule go from {least} to {MOST_DAYS}"))
}

/// Whether this can be asked of the property.
pub(crate) fn can_ask(property: &Property, test: Test, value: &str) -> Result<(), String> {
    let name = short(property.called());
    let needs_value = !matches!(test, Test::Filled | Test::Empty | Test::Missing | Test::Unfit);
    if needs_value && value.trim().is_empty() {
        return Err(format!("the rule does not say what {name} is compared with"));
    }
    if !matches!(test, Test::Over | Test::Under) {
        let choices = property.choices.iter().any(|one| !one.removed);
        let is_choice = matches!(test, Test::Is | Test::IsNot) && choices;
        return if is_choice && property.choice(value).is_none_or(|choice| choice.removed) {
            Err(format!("{name} has no choice “{}”", short(value)))
        } else {
            Ok(())
        };
    }
    let is_right = match property.kind {
        Some(FieldKind::Number) => Digits::held(value).is_some(),
        Some(FieldKind::Date | FieldKind::DateTime) => day(value).is_some(),
        _ => return Err(format!("{name} is no number and no day, so nothing is over or under it")),
    };
    is_right.then_some(()).ok_or_else(|| format!("“{}” cannot be compared with {name}", short(value)))
}

/// A rule in plain words, as a person reads it before their yes. `called` says what people call a person or an agent.
#[must_use]
pub fn kind_rule_in_words(
    rule: &KindRule,
    properties: &[Property],
    called: impl Fn(&factkeep_contract::Key) -> String,
) -> String {
    let find = |id: &str| properties.iter().find(|one| one.id == id);
    let name = |id: &str| find(id).map_or_else(|| "something that is gone".into(), |one| safe(one.called()));
    let when = match &rule.when {
        When::Becomes { property, test, value } => {
            let is_day = find(property)
                .is_some_and(|one| matches!(one.kind, Some(FieldKind::Date | FieldKind::DateTime)));
            let unit =
                find(property).and_then(|one| one.unit.as_deref()).map(|unit| format!(" {}", safe(unit)));
            let value = format!("{}{}", safe(value), unit.unwrap_or_default());
            let says = match test {
                Test::Is => format!("becomes {value}"),
                Test::IsNot => format!("is no longer {value}"),
                Test::Has => format!("gets “{value}” in it"),
                Test::Filled => "gets a value".into(),
                Test::Empty | Test::Missing => "becomes empty".into(),
                Test::Unfit => "gets a value that does not fit".into(),
                Test::Over if is_day => format!("becomes later than {value}"),
                Test::Under if is_day => format!("becomes earlier than {value}"),
                Test::Over => format!("goes above {value}"),
                Test::Under => format!("falls below {value}"),
            };
            format!("When {} {says}", name(property))
        }
        When::Changes { property } => format!("When {} changes", name(property)),
        When::Before { property, days: 0 } => format!("On the day in {}", name(property)),
        When::Before { property, days } => format!("{} before {}", in_days(*days), name(property)),
        When::Approved => "When a person approves a page of this kind".into(),
        When::Quiet { days } => format!("When nobody wrote in a page for {}", in_days(*days)),
    };
    let who = |whom: &Whom| match whom {
        Whom::Property(id) => format!("whoever stands in {}", name(id)),
        Whom::Is(key) if key.as_str() == "sys/closed" => safe(&called(key)),
        Whom::Is(key) => format!("{} ({key})", safe(&called(key))),
    };
    match &rule.then {
        Then::Task { words, whom: None } => {
            format!("{when}: make the task “{}”, open to everybody.", safe(words))
        }
        Then::Task { words, whom: Some(whom) } => {
            format!("{when}: make the task “{}” for {}.", safe(words), who(whom))
        }
        Then::Tell { words, whom } => format!("{when}: tell {} “{}”.", who(whom), safe(words)),
    }
}

fn in_days(days: u32) -> String {
    match days {
        1 => "1 day".into(),
        7 => "1 week".into(),
        days => format!("{days} days"),
    }
}

/// Whether a write makes the rule happen, given the fields of the page before and after it. A new page had none.
///
/// Nothing happens if two fields say different things, because nobody knows which one is right.
#[must_use]
pub fn kind_rule_happens(when: &When, properties: &[Property], before: &[Field], after: &[Field]) -> bool {
    let find = |id: &str| properties.iter().find(|one| one.id == id && !one.removed);
    match when {
        When::Becomes { property, test, value } => find(property).is_some_and(|property| {
            let holds = |fields: &[Field]| holds_on(fields, property, *test, value);
            holds(after) == Some(true) && holds(before) == Some(false)
        }),
        When::Changes { property } => find(property).is_some_and(|property| {
            let (was, is) = (said_of(property, before), said_of(property, after));
            let is_clear = |said: &Said<'_>| !matches!(said, Said::Both(_));
            is_clear(&was) && is_clear(&is) && held(&was) != held(&is)
        }),
        When::Before { .. } | When::Quiet { .. } | When::Approved => false,
    }
}

fn held<'a>(said: &Said<'a>) -> Vec<&'a str> {
    if let Said::Held(held) = said { words(held) } else { Vec::new() }
}

/// The day on which a rule that waits for a time happens for a page that stands like this, such as `2026-02-06`.
/// `written` is when somebody last wrote there.
#[must_use]
pub fn kind_rule_day(
    when: &When,
    properties: &[Property],
    fields: &[Field],
    written: Timestamp,
) -> Option<String> {
    let number = match when {
        When::Before { property, days } => {
            let property = properties.iter().find(|one| one.id == *property && !one.removed)?;
            let Said::Held(value) = said_of(property, fields) else { return None };
            day(words(value).first()?)? - i64::from(*days)
        }
        When::Quiet { days } => written.as_millis().div_euclid(DAY) + i64::from(*days),
        When::Becomes { .. } | When::Changes { .. } | When::Approved => return None,
    };
    Timestamp::from_millis(number.checked_mul(DAY)?).ok().map(crate::day_of)
}

/// The number of a day, counted from the start of 1970.
fn day(word: &str) -> Option<i64> {
    let end = Timestamp::end_of_day(word.get(..10).unwrap_or(word), 0).ok()?;
    Some(end.as_millis().div_euclid(DAY))
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Key;
    use serde_json::{Value, json};

    use super::*;
    use crate::fields;

    fn has() -> Vec<Property> {
        serde_json::from_value(json!([
            {"id": "s", "name": "Stock", "field": "stock", "was": ["left"], "type": "number", "unit": "g"},
            {"id": "v", "name": "Next visit", "field": "visit", "type": "date"},
            {"id": "c", "name": "Contact", "field": "contact", "type": "who"},
            {"id": "b", "name": "How bad", "field": "bad", "type": "choice", "choices": [
                {"id": "1", "word": "low"}, {"id": "2", "word": "high", "was": ["awful"]}, {"id": "3", "word": "old", "removed": true}]},
            {"id": "x", "field": "gone", "removed": true},
        ]))
        .unwrap()
    }

    fn when(when: Value) -> When {
        serde_json::from_value(when).unwrap()
    }

    fn page(front: &str) -> Vec<Field> {
        fields(&format!("---\n{front}\n---\n\nText\n"))
    }

    fn below() -> When {
        when(json!({"becomes": {"property": "s", "test": "under", "value": "100"}}))
    }

    /// How often it happens while a page goes through these.
    fn times(when: &When, fronts: &[&str]) -> usize {
        let pages: Vec<_> = fronts.iter().map(|front| page(front)).collect();
        pages.windows(2).filter(|two| kind_rule_happens(when, &has(), &two[0], &two[1])).count()
    }

    /// Scenario: kind-actions: The stock falls
    #[test]
    fn it_happens_when_a_value_becomes_so_and_not_while_it_stays_so() {
        let stock = ["stock: 120", "stock: 90", "stock: 80", "stock: 150", "stock: 95"];
        assert_eq!(times(&below(), &stock), 2);
        // The older word is the same property, and so is the older word of a choice.
        assert_eq!(times(&below(), &["left: 120", "stock: 90", "left: 80"]), 1);
        let high = when(json!({"becomes": {"property": "b", "test": "is", "value": "high"}}));
        assert_eq!(times(&high, &["bad: low", "bad: awful", "bad: high"]), 1);
        // A new page had nothing.
        assert!(kind_rule_happens(&below(), &has(), &[], &page("stock: 90")));
        assert!(!kind_rule_happens(&below(), &has(), &[], &page("stock: none")));
        // Two fields that say different things say nothing.
        assert_eq!(times(&below(), &["stock: 120", "stock: 90\nleft: 120"]), 0);
        let gone = when(json!({"becomes": {"property": "x", "test": "filled"}}));
        assert_eq!(times(&gone, &["stock: 1", "gone: 1"]), 0);
    }

    #[test]
    fn a_change_is_another_value() {
        let changes = when(json!({"changes": {"property": "s"}}));
        assert_eq!(
            times(&changes, &["stock: 1", "stock: 1", "stock: 2", "left: 2", "bad: low", "stock: 2"]),
            3
        );
        assert_eq!(times(&changes, &["bad: low", "stock: "]), 0, "nothing is still nothing");
    }

    /// Scenario: kind-actions: A day comes
    #[test]
    fn a_day_is_counted_back_from_the_page() {
        let at = |text: &str| text.parse::<Timestamp>().unwrap();
        let written = at("2026-02-20T23:30:00Z");
        let on = |rule: Value, front: &str| kind_rule_day(&when(rule), &has(), &page(front), written);
        let week = json!({"before": {"property": "v", "days": 7}});
        assert_eq!(on(week.clone(), "visit: 2026-03-03").as_deref(), Some("2026-02-24"));
        assert_eq!(on(week.clone(), "visit: 2026-03-03 14:30").as_deref(), Some("2026-02-24"));
        assert_eq!(on(week.clone(), "visit: 2026-02-30"), None);
        assert_eq!(on(week, "stock: 3"), None);
        assert_eq!(on(json!({"quiet": {"days": 30}}), "stock: 3").as_deref(), Some("2026-03-22"));
        assert_eq!(on(json!("approved"), "stock: 3"), None);
    }

    /// Scenario: kind-actions: A rule in plain words
    #[test]
    fn a_rule_reads_like_a_sentence() {
        let says = |rule: Value| {
            let rule: KindRule = serde_json::from_value(rule).unwrap();
            assert_eq!(kind_rule_problem(&rule, &has()), None);
            kind_rule_in_words(&rule, &has(), |key: &Key| key.as_str().replace("people/tom", "Tom"))
        };
        let task = json!({"task": {"words": "Order again"}});
        let tell = json!({"tell": {"words": "A visit is near", "for": {"property": "c"}}});
        for (when, then, words) in [
            (
                json!({"becomes": {"property": "s", "test": "under", "value": "100"}}),
                &task,
                "When Stock falls below 100 g: make the task “Order again”, open to everybody.",
            ),
            (
                json!({"before": {"property": "v", "days": 7}}),
                &tell,
                "1 week before Next visit: tell whoever stands in Contact “A visit is near”.",
            ),
            (
                json!({"before": {"property": "v", "days": 0}}),
                &tell,
                "On the day in Next visit: tell whoever stands in Contact “A visit is near”.",
            ),
            (
                json!({"becomes": {"property": "v", "test": "under", "value": "2026-02-06"}}),
                &json!({"task": {"words": "Ask", "for": {"is": "people/tom"}}}),
                "When Next visit becomes earlier than 2026-02-06: make the task “Ask” for Tom (people/tom).",
            ),
            (
                json!({"quiet": {"days": 30}}),
                &task,
                "When nobody wrote in a page for 30 days: make the task “Order again”, open to everybody.",
            ),
        ] {
            assert_eq!(says(json!({"when": when, "then": then})), words);
        }
    }

    /// Scenario: kind-actions: A rule that cannot be
    #[test]
    fn a_rule_that_cannot_be_says_why() {
        let task = json!({"task": {"words": "Order"}});
        let becomes = |property: &str, test: &str, value: &str| json!({"becomes": {"property": property, "test": test, "value": value}});
        for (when, then, named) in [
            (becomes("nothing", "filled", ""), task.clone(), "`nothing`"),
            (becomes("x", "filled", ""), task.clone(), "`x`"),
            (becomes("s", "under", ""), task.clone(), "compared with"),
            (becomes("s", "under", "much"), task.clone(), "“much”"),
            (becomes("c", "over", "3"), task.clone(), "Contact is no number"),
            (becomes("b", "is", "awesome"), task.clone(), "“awesome”"),
            (becomes("b", "is", "old"), task.clone(), "“old”"),
            (json!({"before": {"property": "s", "days": 1}}), task.clone(), "Stock is no day"),
            (json!({"before": {"property": "v", "days": 4000}}), task.clone(), "3650"),
            (json!({"quiet": {"days": 0}}), task, "from 1"),
            (json!("approved"), json!({"task": {"words": " "}}), "letters"),
            (json!("approved"), json!({"tell": {"words": "x", "for": {"property": "s"}}}), "names no person"),
            (json!("approved"), json!({"tell": {"words": "x", "for": {"is": "farms/ito"}}}), "`farms/ito`"),
        ] {
            let rule: KindRule = serde_json::from_value(json!({"when": when, "then": then})).unwrap();
            let problem = kind_rule_problem(&rule, &has()).unwrap_or_default();
            assert!(problem.contains(named), "{named}: {problem}");
        }
    }
}
