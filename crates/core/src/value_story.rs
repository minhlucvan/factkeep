//! Who wrote a value: worked out from the versions of its page, and from nothing else.

use factkeep_contract::Property;

use crate::fields::{Field, FieldValue, Said, beside_fields, fields, is_empty, said_of};

/// From when on a page had a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Began {
    /// The place of the version among those that were given.
    pub at: usize,
    /// The value, in the words of now.
    pub held: FieldValue,
}

/// Each value that a property had, the oldest first. `versions` are the fields of the page, also the oldest first. A version
/// that says the same as the one before it began nothing.
///
/// A property is known by all its words, and a choice too, so a new name for one of them is no new value.
#[must_use]
pub fn value_story(property: &Property, versions: &[Vec<Field>]) -> Vec<Began> {
    let mut all: Vec<Began> = Vec::new();
    for (at, own) in versions.iter().enumerate() {
        let held = held_now(property, own);
        let before = all.last().map_or(&FieldValue::Nothing, |one| &one.held);
        if *before != held {
            all.push(Began { at, held });
        }
    }
    all
}

/// What a page says there, in the words of now. An empty value is nothing.
fn held_now(property: &Property, own: &[Field]) -> FieldValue {
    let word = |word: &String| property.choice(word).map_or(word, |choice| &choice.word).clone();
    let held = match said_of(property, own) {
        Said::Missing | Said::Empty => return FieldValue::Nothing,
        Said::Held(held) => held,
        // Two of its words say different things. The first one is what the page shows.
        Said::Both(all) => match all.first() {
            Some(first) => &first.held,
            None => return FieldValue::Nothing,
        },
    };
    match held {
        held if is_empty(held) => FieldValue::Nothing,
        FieldValue::One(one) => FieldValue::One(word(one)),
        FieldValue::Many(all) => FieldValue::Many(all.iter().map(word).collect()),
        FieldValue::Nothing | FieldValue::AsIs(_) => held.clone(),
    }
}

/// The value that this one edit would write, if it changes nothing but this property. `text` is the whole page.
#[must_use]
pub fn value_alone(property: &Property, text: &str, old: &str, new: &str) -> Option<FieldValue> {
    let mut found = text.match_indices(old);
    let (at, _) = found.next().filter(|_| !old.is_empty())?;
    if found.next().is_some() {
        return None;
    }
    let after = format!("{}{new}{}", &text[..at], &text[at + old.len()..]);
    let others = |text: &str| -> Vec<Field> {
        fields(text).into_iter().filter(|field| !property.has(&field.name)).collect()
    };
    let is_alone = below(text) == below(&after)
        && others(text) == others(&after)
        && beside_fields(text) == beside_fields(&after);
    let [was, now] = [text, &after].map(|text| held_now(property, &fields(text)));
    (is_alone && was != now).then_some(now)
}

/// What stands below the lines at the top of a page.
fn below(text: &str) -> &str {
    let rest = text.strip_prefix("---\n").and_then(|rest| rest.split_once("\n---"));
    rest.map_or(text, |(_, below)| below)
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Choice;

    use super::*;

    fn story(property: &Property, versions: &[&str]) -> Vec<(usize, String)> {
        let versions: Vec<_> =
            versions.iter().map(|front| fields(&format!("---\n{front}\n---\n\nText\n"))).collect();
        let told = |one: Began| match one.held {
            FieldValue::One(word) => (one.at, word),
            other => (one.at, format!("{other:?}")),
        };
        value_story(property, &versions).into_iter().map(told).collect()
    }

    fn own(all: &[(usize, &str)]) -> Vec<(usize, String)> {
        all.iter().map(|(at, word)| (*at, (*word).to_owned())).collect()
    }

    /// Scenario: value-stories: Someone changes the text after that
    /// Scenario: value-stories: What stood there before
    #[test]
    fn a_value_is_from_the_version_that_wrote_it() {
        let grows = Property { field: "grows".into(), was: vec!["sprouts".into()], ..Property::default() };
        assert_eq!(story(&grows, &["grows: 90", "grows: 90\nplant: bean", "grows: 90"]), own(&[(0, "90")]));
        assert_eq!(
            story(&grows, &["plant: bean", "grows: 90", "grows: 96", "grows: 90", "grows: 90"]),
            own(&[(1, "90"), (2, "96"), (3, "90")])
        );
        assert_eq!(
            story(&grows, &["grows: 90", "grows:", "", "grows: 90"]),
            own(&[(0, "90"), (1, "Nothing"), (3, "90")])
        );
        assert_eq!(story(&grows, &["", "grows: \"\""]), []);
        assert_eq!(
            story(&grows, &["sprouts: 90", "grows: 90"]),
            own(&[(0, "90")]),
            "the word is new, not the value"
        );
        let choice = Choice {
            id: "1".into(),
            word: "for sale".into(),
            was: vec!["ready".into()],
            ..Choice::default()
        };
        let state = Property { field: "state".into(), choices: vec![choice], ..Property::default() };
        assert_eq!(story(&state, &["state: ready", "state: for sale"]), own(&[(0, "for sale")]));
    }

    /// Scenario: value-stories: A person takes it
    #[test]
    fn an_edit_of_one_value_changes_nothing_else() {
        let grows = Property { field: "grows".into(), ..Property::default() };
        let text = "---\ngrows: 90\nplant: bean\n---\n\nIt grows: 90 of 100.\n";
        let one = |old: &str, new: &str| value_alone(&grows, text, old, new);
        assert_eq!(one("\ngrows: 90\n", "\ngrows: 61\n"), Some(FieldValue::One("61".into())));
        assert_eq!(one("plant: bean\n---", "plant: bean\n---\n"), None, "it says the same value");
        assert_eq!(one("grows: 90", "grows: 61"), None, "nobody can say which one is meant");
        assert_eq!(one("\ngrows: 90\nplant: bean", "\ngrows: 61\nplant: pea"), None);
        assert_eq!(one("of 100", "of 200"), None);
        assert_eq!(one("\ngrows: 90\nplant: bean\n---\n\nIt", "\ngrows: 61\nplant: bean\n---\n\nThis"), None);
        assert_eq!(one("", "x"), None);
        let new = Property { field: "tested".into(), ..Property::default() };
        let adds = value_alone(&new, text, "plant: bean", "plant: bean\ntested: 3 February");
        assert_eq!(adds, Some(FieldValue::One("3 February".into())));
    }
}
