use factkeep_contract::Choice;
use serde_json::{Value, json};

use super::*;
use crate::fields::fields;
use crate::properties_of_page;

fn read(all: Value) -> Vec<Property> {
    serde_json::from_value(all).unwrap()
}

fn price() -> Value {
    json!({"id": "p-1", "name": "Price", "field": "price", "was": ["cost"], "type": "number", "unit": "EUR", "means": "amount"})
}

fn state() -> Value {
    json!({"id": "p-2", "field": "state", "type": "status", "choices": [
        {"id": "c-1", "word": "Rejected", "was": ["No"]}, {"id": "c-2", "word": "Open"}]})
}

/// The same with these words changed.
fn with(mut one: Value, more: &Value) -> Value {
    one.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    one
}

fn page(front: &str) -> Vec<Field> {
    fields(&format!("---\n{front}\n---\n"))
}

fn differing(then: &[Property], now: &[Property], front: &str) -> Vec<Differs> {
    Compared::new(then, now).page(&page(front))
}

fn what(then: &Value, now: &Value, front: &str) -> Vec<Aspect> {
    let found = differing(&read(then.clone()), &read(now.clone()), front);
    found.into_iter().flat_map(|one| one.what).collect()
}

const PAGE: &str = "price: 1.50\nstate: No\nshelf: b\nempty:";

/// Scenario: properties: Rejected becomes accepted
#[test]
fn each_part_of_what_a_value_says_is_missed() {
    let then = json!([price(), state()]);
    for (now, wanted) in [
        (json!([with(price(), &json!({"name": "Cost"})), state()]), Aspect::Name),
        (json!([with(price(), &json!({"name": null})), state()]), Aspect::Name),
        (json!([with(price(), &json!({"unit": "USD"})), state()]), Aspect::Unit),
        (json!([with(price(), &json!({"unit": null})), state()]), Aspect::Unit),
        (json!([with(price(), &json!({"type": "words", "means": null})), state()]), Aspect::Kind),
        (json!([with(price(), &json!({"means": null})), state()]), Aspect::Meaning),
        (json!([with(price(), &json!({"removed": true})), state()]), Aspect::Property),
        (json!([with(price(), &json!({"field": "cost", "was": []})), state()]), Aspect::Property),
        (json!([state()]), Aspect::Property),
        (json!([with(price(), &json!({"was": ["cost", "shelf"]})), state()]), Aspect::Property),
        (json!([price(), with(state(), &json!({"was": ["price"], "field": "state"}))]), Aspect::Name),
        (
            json!([
                price(),
                with(
                    state(),
                    &json!({"choices": [{"id": "c-1", "word": "Accepted", "was": ["Rejected", "No"]}]})
                )
            ]),
            Aspect::Value,
        ),
        (
            json!([
                price(),
                with(state(), &json!({"choices": [{"id": "c-2", "word": "Open", "was": ["No"]}]}))
            ]),
            Aspect::Value,
        ),
        (json!([price(), with(state(), &json!({"choices": []}))]), Aspect::Value),
        // A second amount, and nobody knows any more which one it is.
        (
            json!([price(), state(), {"id": "p-9", "field": "x", "type": "number", "means": "amount"}]),
            Aspect::Meaning,
        ),
    ] {
        let found = what(&then, &now, PAGE);
        if now[1]["was"] == json!(["price"]) {
            assert_eq!(found, [], "the word of a property goes before an older one of another");
            continue;
        }
        assert!(found.contains(&wanted), "{now}: {found:?}");
        assert_eq!(what(&then, &now, "colour: red\nprice:\nstate: null"), [], "no page says it");
    }
    // The word goes to another property that was there before.
    let taken = json!([
        with(price(), &json!({"was": [], "field": "cost"})),
        with(state(), &json!({"was": ["price"]}))
    ]);
    assert!(what(&then, &taken, "price: 1.50").contains(&Aspect::Property));
}

/// Scenario: properties: An agent describes what is there
#[test]
fn what_is_said_for_the_first_time_is_nothing_else() {
    let bare = json!([{"id": "p-1", "field": "price"}, state()]);
    let first = json!({"id": "p-5", "field": "shelf", "name": "Shelf", "type": "words", "was": ["place"]});
    for (then, now) in [
        (json!([price(), state()]), json!([price(), state(), first])),
        (
            bare.clone(),
            json!([{"id": "p-1", "field": "price", "name": "Price", "type": "number", "means": "amount"}, state()]),
        ),
        (
            bare.clone(),
            json!([{"id": "p-1", "field": "price", "min": 2, "max": 3, "only_one": true, "other_side": "x"}, state()]),
        ),
        (bare.clone(), json!([state(), {"id": "p-1", "field": "price"}])),
        (
            bare.clone(),
            json!([{"id": "p-1", "field": "price"}, with(state(), &json!({"choices": [
            {"id": "c-1", "word": "Rejected", "was": ["No"]}, {"id": "c-2", "word": "Open"}, {"id": "c-3", "word": "Late"}]}))]),
        ),
    ] {
        assert_eq!(what(&then, &now, PAGE), [], "{now}");
    }
    let unit = json!([{"id": "p-1", "field": "price", "unit": "EUR"}, state()]);
    assert_eq!(what(&bare, &unit, PAGE), [Aspect::Unit]);
    assert_eq!(what(&bare, &unit, "state: No\nprice:"), [], "no page has a value yet");
}

#[test]
fn the_first_property_takes_in_only_its_own_word() {
    let now = json!([{"id": "p-5", "field": "shelf", "was": ["rack"]}]);
    assert_eq!(what(&json!([]), &now, "shelf: b"), []);
    assert_eq!(what(&json!([]), &now, "rack: b"), [Aspect::Property]);
    let turned = json!([{"id": "p-5", "field": "state", "choices": [{"id": "c", "word": "Accepted", "was": ["Rejected"]}]}]);
    assert_eq!(what(&json!([]), &turned, "state: Rejected"), [Aspect::Value]);
    let back = json!([{"id": "p-5", "field": "shelf"}]);
    let removed = json!([{"id": "p-4", "field": "shelf", "removed": true}]);
    assert_eq!(what(&removed, &back, "shelf: b"), [Aspect::Property], "a person took it out");
    assert_eq!(what(&removed, &json!([]), "shelf: b"), [Aspect::Property]);
}

/// Scenario: properties: An agent makes a type for words that are there
#[test]
fn a_type_that_takes_over_from_a_folder_is_compared_too() {
    let folder = read(json!([price()]));
    let of = |of_type: Value| {
        let now = properties_of_page(&read(of_type), &folder);
        differing(&folder, &now, "price: 1.50\nshelf: b")
            .into_iter()
            .flat_map(|one| one.what)
            .collect::<Vec<_>>()
    };
    assert_eq!(of(json!([with(price(), &json!({"id": "t-1"}))])), []);
    assert_eq!(of(json!([with(price(), &json!({"id": "t-1", "unit": "USD"}))])), [Aspect::Unit]);
    assert_eq!(of(json!([with(price(), &json!({"id": "t-1", "name": "Offer"}))])), [Aspect::Name]);
    let none = |of_type: Value| differing(&[], &properties_of_page(&read(of_type), &[]), "price: 1.50").len();
    assert_eq!(none(json!([with(price(), &json!({"id": "t-1"}))])), 1, "it brings a unit");
    assert_eq!(none(json!([with(price(), &json!({"id": "t-1", "unit": null}))])), 0);
}

/// Scenario: properties: Euros become dollars
/// Scenario: properties: Another word counts
#[test]
fn a_yes_is_told_what_it_was_given_for() {
    let then = read(json!([price()]));
    let usd = read(json!([with(price(), &json!({"unit": "USD"}))]));
    let found = differing(&then, &usd, PAGE);
    let [one] = &found[..] else { panic!("{found:?}") };
    let said = |one: &Option<Reading>| {
        let one = one.as_ref().unwrap();
        (one.name.clone(), one.value.join(", "), one.unit.clone())
    };
    assert!(one.is_about_a_yes());
    assert_eq!(said(&one.then), ("Price".into(), "1.50".into(), Some("EUR".into())));
    assert_eq!(said(&one.now), ("Price".into(), "1.50".into(), Some("USD".into())));

    let named =
        differing(&then, &read(json!([with(price(), &json!({"name": "Cost", "means": null}))])), PAGE);
    assert!(named.len() == 1 && !named[0].is_about_a_yes(), "{named:?}");

    let both = "price: 1.50\ncost: 0.90";
    let one_word = read(json!([with(price(), &json!({"was": []}))]));
    let cost = read(json!([with(price(), &json!({"field": "cost", "was": []}))]));
    let found = differing(&one_word, &cost, both);
    let price_is = |of: fn(&Differs) -> &Option<Reading>| {
        let all = found.iter().filter_map(|one| of(one).as_ref());
        all.filter(|one| one.name == "Price").map(|one| one.value.join(", ")).collect::<Vec<_>>()
    };
    assert_eq!(
        (price_is(|one| &one.then), price_is(|one| &one.now)),
        (vec!["1.50".into()], vec!["0.90".into()])
    );
    assert!(found.iter().all(Differs::is_about_a_yes));
}

struct Dice(u64);

impl Dice {
    fn below(&mut self, most: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        usize::try_from((self.0 >> 33) % most as u64).unwrap()
    }

    fn maybe<T: Clone>(&mut self, all: &[T]) -> Option<T> {
        let at = self.below(all.len() + 1);
        all.get(at).cloned()
    }

    /// Up to four properties over five words, with everything that a value can say.
    fn description(&mut self) -> Vec<Property> {
        let words = ["a", "b", "c", "d", "e"];
        let kinds = [FieldKind::Number, FieldKind::Words, FieldKind::Status, FieldKind::Date];
        let choice = |id: usize, word: &str, was: &str| Choice {
            id: format!("c-{id}"),
            word: word.into(),
            was: vec![was.into()],
            removed: false,
        };
        let mut all: Vec<Property> = Vec::new();
        for _ in 0..self.below(5) {
            let id = format!("p-{}", self.below(5));
            if all.iter().any(|one| one.id == id) {
                continue;
            }
            all.push(Property {
                id,
                name: self.maybe(&["N", "M"]).map(Into::into),
                field: words[self.below(5)].into(),
                was: self.maybe(&words).map(Into::into).into_iter().collect(),
                kind: self.maybe(&kinds),
                choices: self
                    .maybe(&[choice(1, "x", "y"), choice(2, "z", "x"), choice(3, "x", "x")])
                    .into_iter()
                    .collect(),
                unit: self.maybe(&["EUR", "g"]).map(Into::into),
                means: self.maybe(&[Means::Amount, Means::When, Means::Status]),
                removed: self.below(6) == 0,
                ..Property::default()
            });
        }
        all
    }

    /// The same description after a few changes, so that most of it stays.
    fn changed(&mut self, from: &[Property]) -> Vec<Property> {
        let (mut all, other) = (from.to_vec(), self.description());
        for property in &mut all {
            match self.below(12) {
                0 => property.name = self.maybe(&["N", "M"]).map(Into::into),
                1 => property.unit = self.maybe(&["EUR", "g"]).map(Into::into),
                2 => property.kind = self.maybe(&[FieldKind::Number, FieldKind::Date]),
                3 => property.removed = !property.removed,
                4 => property.was = self.maybe(&["a", "b", "c"]).map(Into::into).into_iter().collect(),
                5 => property.means = self.maybe(&[Means::Amount, Means::When]),
                _ => {}
            }
        }
        if self.below(3) == 0 {
            all.extend(other.into_iter().find(|one| !from.iter().any(|was| was.id == one.id)));
        }
        all
    }
}

/// The rule in the words of the design, value by value and without a table: what a value says now must be all that it
/// said before, and more only where nothing was said.
fn says_something_else(then: &[Property], now: &[Property], word: &str, value: &str) -> bool {
    let by = |all: &'_ [Property]| -> Option<Property> {
        let mut ranked: Vec<(usize, usize, Property)> = Vec::new();
        for (at, one) in all.iter().enumerate() {
            let rank = if one.field == word {
                0
            } else if one.was.iter().any(|was| was == word) {
                1
            } else {
                continue;
            };
            ranked.push((if one.removed { 2 } else { rank }, at, one.clone()));
        }
        ranked.sort_by_key(|(rank, at, _)| (*rank, *at));
        ranked.into_iter().next().map(|(_, _, one)| one)
    };
    let shown = |one: &Property| -> String {
        let is = |choice: &&Choice| choice.word == value || choice.was.iter().any(|was| was == value);
        one.choices.iter().find(is).map_or(value.to_owned(), |choice| choice.word.clone())
    };
    let means = |all: &[Property], one: &Property| {
        let fits = matches!(
            (one.means, one.kind),
            (Some(Means::Amount), Some(FieldKind::Number))
                | (Some(Means::When), Some(FieldKind::Date))
                | (Some(Means::Status), Some(FieldKind::Status))
        );
        let others = all.iter().filter(|other| !other.removed && other.means == one.means).count();
        if fits && others == 1 { one.means } else { None }
    };
    let was_there = |one: &Property| then.iter().any(|old| old.id == one.id);
    match (by(then), by(now)) {
        (None, None) => false,
        (Some(old), Some(new)) if old.removed && new.removed => false,
        (Some(old), _) if old.removed => true,
        (_, Some(new)) if new.removed => true,
        (Some(_), None) => true,
        (None, Some(new)) => {
            was_there(&new) || new.field != word || new.unit.is_some() || shown(&new) != value
        }
        (Some(old), Some(new)) => {
            let name = |one: &Property| one.name.clone().unwrap_or_else(|| one.field.clone());
            let first_name = old.name.is_none() && new.name.is_some();
            (old.id != new.id && was_there(&new))
                || (name(&old) != name(&new) && !first_name)
                || shown(&old) != shown(&new)
                || (old.kind.is_some() && old.kind != new.kind)
                || old.unit != new.unit
                || (means(then, &old).is_some() && means(then, &old) != means(now, &new))
        }
    }
}

#[test]
fn random_descriptions_are_compared_as_a_slow_reader_would() {
    let mut dice = Dice(11);
    let (mut same, mut others) = (0, 0);
    for round in 0..20_000 {
        let then = dice.description();
        let now = if round % 4 == 0 { dice.description() } else { dice.changed(&then) };
        let front: Vec<Field> = ["a", "b", "c", "d", "e"]
            .iter()
            .map(|word| Field {
                name: (*word).into(),
                held: FieldValue::One(["x", "y", "z", "5"][dice.below(4)].into()),
            })
            .collect();
        let found: Vec<String> =
            Compared::new(&then, &now).page(&front).into_iter().map(|one| one.field).collect();
        let slow: Vec<String> = front
            .iter()
            .filter(|field| {
                let FieldValue::One(value) = &field.held else { return false };
                says_something_else(&then, &now, &field.name, value)
            })
            .map(|field| field.name.clone())
            .collect();
        assert_eq!(found, slow, "{then:#?}\n{now:#?}");
        if slow.is_empty() { same += 1 } else { others += 1 }
    }
    assert!(same > 2_000 && others > 2_000, "both happen: {same} and {others}");
}

/// Scenario: types: A choice came after the yes
#[test]
fn what_no_person_approved_is_named() {
    let approved = read(json!([price(), state()]));
    let none = New::default();
    assert_eq!(since_a_yes(&approved, &approved), none);
    let turned: Vec<Property> = approved.iter().rev().cloned().collect();
    assert_eq!(since_a_yes(&approved, &turned), none, "another order says nothing");

    let mut newest = approved.clone();
    newest[1].choices.push(Choice { id: "c-9".into(), word: "Paused".into(), ..Choice::default() });
    newest[1].means = Some(Means::Status);
    assert_eq!(since_a_yes(&approved, &newest).first, ["state: Paused", "state means status"]);
    newest.push(Property {
        id: "p-3".into(),
        name: Some("Next delivery".into()),
        field: "next".into(),
        choices: newest[1].choices.clone(),
        ..Property::default()
    });
    assert_eq!(
        since_a_yes(&approved, &newest).first,
        ["state: Paused", "state means status", "Next delivery"]
    );
    newest[2].removed = true;
    newest[0].unit = Some("USD".into());
    newest[1].choices[0].word = "Accepted".into();
    assert_eq!(
        since_a_yes(&approved, &newest).first,
        ["Price", "state: Accepted", "state: Paused", "state means status"]
    );
    assert_eq!(since_a_yes(&[], &approved).first, ["Price", "state"], "nobody approved any of it");
}

/// Scenario: types: An order hides in a type
#[test]
fn a_name_that_nobody_approved_is_short_and_shows_what_it_hides() {
    let long = format!("Send the space away\u{202e}\n{}", "now ".repeat(100));
    let all: Vec<Property> = (0..14)
        .map(|at| Property {
            id: format!("p-{at}"),
            name: Some(long.clone()),
            ..Property::by_word(&format!("f{at}"))
        })
        .collect();
    let new = since_a_yes(&[], &all);
    assert_eq!((new.first.len(), new.more), (10, 4));
    assert!(
        new.first.iter().all(|one| one.chars().count() <= 100 && !one.contains(['\n', '\u{202e}'])),
        "{new:?}"
    );
}
