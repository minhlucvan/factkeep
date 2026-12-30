//! Who wrote a value: worked out from the versions of its page, and from nothing else.

use factkeep_contract::Property;

use crate::editing::front;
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

/// How many versions back the value of now was written, given the fields of the versions, the newest first. It asks for no
/// more of them than it needs. Nothing, if the page has no value there.
#[must_use]
pub fn value_since<F: AsRef<[Field]>>(
    property: &Property,
    newest_first: impl IntoIterator<Item = F>,
) -> Option<usize> {
    let mut versions = newest_first.into_iter();
    let now = held_now(property, versions.next()?.as_ref());
    let same = versions.take_while(|own| held_now(property, own.as_ref()) == now).count();
    (now != FieldValue::Nothing).then_some(same)
}

/// Whether the other edits of a suggestion can still be made, with one of them made first and without it. Else a yes or a
/// no to that one alone would leave edits that nobody can decide about.
#[must_use]
pub fn stand_without(text: &str, edits: &[(&str, &str)], one: usize) -> bool {
    let make = |text: String, (old, new): &(&str, &str)| {
        (!old.is_empty() && text.matches(old).count() == 1).then(|| text.replacen(old, new, 1))
    };
    let all_after = |text: String| {
        let others = edits.iter().enumerate().filter(|(at, _)| *at != one);
        others.map(|(_, edit)| edit).try_fold(text, make).is_some()
    };
    let taken = edits.get(one).and_then(|edit| make(text.to_owned(), edit));
    all_after(text.to_owned()) && taken.is_some_and(all_after)
}

/// What a page says there, in the words of now. An empty value is nothing.
pub(crate) fn held_now(property: &Property, own: &[Field]) -> FieldValue {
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
    front(text).map_or(text, |top| &text[top.end..])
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

    /// Scenario: value-stories: A page with many versions
    #[test]
    fn it_reads_only_back_to_where_the_value_began() {
        use std::cell::Cell;
        let grows = Property { field: "grows".into(), ..Property::default() };
        let read = Cell::new(0);
        let since = |versions: &[&str]| {
            read.set(0);
            let one = |front: &&str| {
                read.set(read.get() + 1);
                fields(&format!("---\n{front}\n---\n"))
            };
            (value_since(&grows, versions.iter().map(one)), read.get())
        };
        assert_eq!(since(&["grows: 90", "grows: 90", "grows: 80", "grows: 70", ""]), (Some(1), 3));
        assert_eq!(since(&["grows: 90"]), (Some(0), 1));
        assert_eq!(since(&["", "grows: 90"]).0, None);
        assert_eq!(since(&[]).0, None);
    }

    /// Scenario: value-stories: Its words are part of another change
    #[test]
    fn the_other_changes_stand_with_one_of_them_and_without_it() {
        let text = "---\ngrows: 90\nplant: bean\n---\n\nIt grows well.\n";
        let value = ("grows: 90", "grows: 61");
        assert!(stand_without(text, &[value, ("well", "badly")], 0));
        assert!(stand_without(text, &[value], 0));
        assert!(!stand_without(text, &[value, ("grows: 61", "grows: 60")], 0), "it needs the first one");
        assert!(
            !stand_without(text, &[value, ("90\nplant", "90\nkind")], 0),
            "the first one takes its words away"
        );
        assert!(
            !stand_without(text, &[("bean", "bean, well"), ("well", "badly")], 0),
            "then it is there twice"
        );
        assert!(!stand_without(text, &[value, ("not there", "x")], 0));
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
        let from_windows = text.replace('\n', "\r\n");
        assert_eq!(
            value_alone(&grows, &from_windows, "\r\ngrows: 90\r\n", "\r\ngrows: 61\r\n"),
            Some(FieldValue::One("61".into())),
            "the lines may end in either way"
        );
        let new = Property { field: "tested".into(), ..Property::default() };
        let adds = value_alone(&new, text, "plant: bean", "plant: bean\ntested: 3 February");
        assert_eq!(adds, Some(FieldValue::One("3 February".into())));
    }
}
