//! Which check of a kind holds its pages, given what a person approved and how the kind is now.

use factkeep_contract::{Collection, FieldKind, KindCheck, Property};

use crate::formula::Formula;
use crate::formula::reading::ids_in;
use crate::page_kinds::{checks_that_count, named_through};

/// A check that a person approved, and the properties that it is worked out with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldCheck {
    /// Exactly what the person read.
    pub check: KindCheck,
    /// What it asks, as it was approved, and written in the pages as now.
    pub properties: Vec<Property>,
    /// Whether the kind says the same now. Else the new one waits for a yes, and this one goes on until then.
    pub is_newest: bool,
}

/// The approved check with this id, as long as the kind has one with that id and what it asks is there.
///
/// Who changes a check, or a formula below it, does not switch it off: the approved one goes on until the next yes. It
/// rests, and there is nothing, if something that it asks is gone or holds something else now.
///
/// Give both with the things that come with Factkeep: see [`with_standard`](crate::with_standard).
#[must_use]
pub fn held_check(now: &Collection, approved: &Collection, id: &str) -> Option<HeldCheck> {
    let check = approved.kind.checks.iter().find(|one| one.id == id)?;
    now.kind.checks.iter().find(|one| one.id == id)?;
    let held = |properties, is_newest| HeldCheck { check: check.clone(), properties, is_newest };
    if checks_that_count(now, Some(approved)).iter().any(|one| one.id == id) {
        return Some(held(now.properties.clone(), true));
    }
    let asked = ids_in(&check.holds);
    let asked = named_through(asked.iter().map(String::as_str), &approved.properties);
    let find = |all: &[Property], id: &str| all.iter().find(|one| one.id == id && !one.removed).cloned();
    let as_approved = |id: &String| {
        let (was, is) = find(&approved.properties, id).zip(find(&now.properties, id))?;
        if was.is_worked_out() {
            return Some(Property { name: is.name, ..was });
        }
        let is_read_alike = !is.is_worked_out()
            && (is.kind, &is.unit) == (was.kind, &was.unit)
            && std::iter::once(&was.field).chain(&was.was).all(|word| is.has(word));
        is_read_alike.then_some(is)
    };
    let properties: Vec<Property> = asked.iter().map(as_approved).collect::<Option<_>>()?;
    let can_be = Formula::read(&check.holds, &properties).is_ok_and(|one| one.kind() == FieldKind::Check);
    let formulas = properties.iter().filter_map(|one| one.formula.as_deref());
    let can_all_be = can_be && formulas.into_iter().all(|one| Formula::read(one, &properties).is_ok());
    can_all_be.then(|| held(properties, false))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

    use serde_json::{Value, json};

    use super::*;

    fn kind(properties: Value, holds: &str) -> Collection {
        serde_json::from_value(json!({
            "format": 4,
            "properties": properties,
            "kind": {"checks": [{"id": "c", "words": "Some is left.", "holds": holds}]},
        }))
        .unwrap()
    }

    fn stock(good: &str) -> Value {
        json!([
            {"id": "s", "name": "Stock", "field": "stock", "type": "number", "unit": "g"},
            {"id": "g", "name": "Good", "field": "good", "type": "number", "unit": "g", "formula": good},
        ])
    }

    /// Scenario: computed-values: A check that is changed after its yes
    /// Scenario: computed-values: What a formula stands on changes
    #[test]
    fn the_approved_check_goes_on_until_the_next_yes() {
        let approved = kind(stock("{s} / 2"), "{g} > 0");
        let held = |now: &Collection| held_check(now, &approved, "c");
        assert!(held(&approved).unwrap().is_newest);

        let other = held(&kind(stock("{s} / 2"), "{g} > 100")).unwrap();
        assert_eq!((other.check.holds.as_str(), other.is_newest), ("{g} > 0", false));
        // The formula below it changed, so it goes on with the one that the person read.
        let below = held(&kind(stock("{s} * 1000"), "{g} > 0")).unwrap();
        assert!(!below.is_newest);
        assert_eq!(
            below.properties.iter().find(|one| one.id == "g").unwrap().formula.as_deref(),
            Some("{s} / 2")
        );

        // Another word in the pages is no other value, as long as the old one counts too.
        let mut renamed = kind(stock("{s} / 2"), "{g} > 100");
        renamed.properties[0].field = "store".into();
        assert_eq!(held(&renamed), None);
        renamed.properties[0].was = vec!["stock".into()];
        assert_eq!(
            held(&renamed).unwrap().properties.iter().find(|one| one.id == "s").unwrap().field,
            "store"
        );
    }

    /// Scenario: computed-values: What a check asks is gone
    #[test]
    fn it_rests_if_what_it_asks_is_gone_or_another_thing() {
        let approved = kind(stock("{s} / 2"), "{g} > 0");
        let after = |change: &dyn Fn(&mut Collection)| {
            let mut now = approved.clone();
            change(&mut now);
            held_check(&now, &approved, "c").is_some()
        };
        assert!(after(&|_| {}));
        assert!(!after(&|all| all.properties[0].removed = true));
        assert!(!after(&|all| all.properties[1].removed = true));
        assert!(!after(&|all| all.properties[0].kind = Some(FieldKind::Words)));
        assert!(!after(&|all| all.properties[0].unit = Some("kg".into())), "100 g is not 100 kg");
        assert!(!after(&|all| all.kind.checks.clear()), "a person took it away");
    }
}
