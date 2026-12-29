//! Who wrote a value: worked out from the versions of its page, and from nothing else.

use factkeep_contract::Property;

use crate::fields::{Field, FieldValue, Said, is_empty, said_of};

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

#[cfg(test)]
mod tests {
    use factkeep_contract::Choice;

    use super::*;
    use crate::fields;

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
}
