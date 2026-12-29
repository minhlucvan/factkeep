//! What the values of a page say by a description, and what is different by another one. The pages stay as they are, and
//! still a price in euros is something else when its unit becomes the dollar.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{FieldKind, Means, Property};

use crate::collections::words;
use crate::fields::{Field, FieldValue, is_empty};
use crate::plain::short;

/// What a value says by one description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The name that people read above it. It is the word in the page if nobody described that.
    pub name: String,
    /// The value, by the words of the choices.
    pub value: Vec<String>,
    /// Its kind, if somebody said it.
    pub kind: Option<FieldKind>,
    /// Its unit.
    pub unit: Option<String>,
    /// What it is for programs.
    pub means: Option<Means>,
}

/// A part of what a value says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Aspect {
    /// Its property. It has another one now, or one where it had none, or nobody sees it any more.
    Property,
    /// The name of its property.
    Name,
    /// Its word, which is a choice.
    Value,
    /// Its kind.
    Kind,
    /// Its unit.
    Unit,
    /// Its meaning.
    Meaning,
}

/// A value that says something else by the second description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Differs {
    /// The word of the field in the page.
    pub field: String,
    /// What is different.
    pub what: BTreeSet<Aspect>,
    /// What it said. `None` if nobody saw it, because its property was removed.
    pub then: Option<Reading>,
    /// What it says now.
    pub now: Option<Reading>,
}

impl Differs {
    /// Whether a page must say this beside its yes. A new name or a meaning alone changes nothing that a person approved.
    #[must_use]
    pub fn is_about_a_yes(&self) -> bool {
        self.what.iter().any(|what| !matches!(what, Aspect::Name | Aspect::Meaning))
    }
}

/// How one description reads a field.
enum Known<'a> {
    /// Nobody described it.
    Bare,
    /// Its property was removed.
    Hidden,
    /// By this property, with the meaning that counts.
    By(&'a Property, Option<Means>),
}

fn known<'a>(properties: &'a [Property], word: &str) -> Known<'a> {
    let used = || properties.iter().filter(|one| !one.removed);
    match used().find(|one| one.field == word).or_else(|| used().find(|one| one.has(word))) {
        Some(one) => {
            // If two mean the same, neither counts.
            let is_alone = |means: &Means| used().filter(|one| one.means == Some(*means)).count() == 1;
            Known::By(one, one.means.filter(|means| one.does_mean(*means) && is_alone(means)))
        }
        None if properties.iter().any(|one| one.has(word)) => Known::Hidden,
        None => Known::Bare,
    }
}

/// Two descriptions beside each other. The fields of many pages have few words, so each word is looked up once.
pub struct Compared<'a> {
    then: &'a [Property],
    now: &'a [Property],
    words: BTreeMap<String, (Known<'a>, Known<'a>)>,
}

impl<'a> Compared<'a> {
    /// The description of before and the one of now, as a page has them: see
    /// [`properties_of_page`](crate::properties_of_page).
    #[must_use]
    pub fn new(then: &'a [Property], now: &'a [Property]) -> Self {
        Self { then, now, words: BTreeMap::new() }
    }

    /// The values of this page that say something else now.
    ///
    /// What somebody says for the first time is nothing else: the first property for a word that nobody described, with
    /// its name, kind and meaning, the first name of a property, its first kind and meaning, a choice, a limit. **A unit
    /// is always something else**, because 1.50 is not 1.50 EUR. So is a property that takes in one more word.
    pub fn page(&mut self, fields: &[Field]) -> Vec<Differs> {
        let mut found = Vec::new();
        for field in fields.iter().filter(|field| !is_empty(&field.held)) {
            if !self.words.contains_key(&field.name) {
                let both = (known(self.then, &field.name), known(self.now, &field.name));
                self.words.insert(field.name.clone(), both);
            }
            let Some((then, now)) = self.words.get(&field.name) else { continue };
            let what = differs(field, then, now, self.then);
            if !what.is_empty() {
                let (then, now) = (reading(field, then), reading(field, now));
                found.push(Differs { field: field.name.clone(), what, then, now });
            }
        }
        found
    }
}

fn reading(field: &Field, known: &Known<'_>) -> Option<Reading> {
    let bare = |name: &str, value| Reading { name: name.into(), value, kind: None, unit: None, means: None };
    match known {
        Known::Hidden => None,
        Known::Bare => Some(bare(&field.name, shown(&field.held, None))),
        Known::By(property, means) => Some(Reading {
            kind: property.kind,
            unit: property.unit.clone(),
            means: *means,
            ..bare(property.called(), shown(&field.held, Some(property)))
        }),
    }
}

fn shown(held: &FieldValue, property: Option<&Property>) -> Vec<String> {
    let word = |word: &str| {
        property.and_then(|property| property.choice(word)).map_or(word, |choice| &choice.word).to_owned()
    };
    words(held).into_iter().map(word).collect()
}

fn differs(field: &Field, then: &Known<'_>, now: &Known<'_>, known_then: &[Property]) -> BTreeSet<Aspect> {
    let mut what = BTreeSet::new();
    let mut say = |is_other: bool, said: Aspect| {
        if is_other {
            what.insert(said);
        }
    };
    fn other<T: PartialEq>(then: Option<&T>, now: Option<&T>) -> bool {
        then.is_some() && then != now
    }
    match (then, now) {
        (Known::Hidden, Known::Hidden) | (Known::Bare, Known::Bare) => {}
        (Known::Bare, Known::By(property, _)) => {
            // It is the first one only for its own word. Else it takes in what other pages say of something else.
            let is_new = !known_then.iter().any(|one| one.id == property.id) && property.field == field.name;
            say(!is_new, Aspect::Property);
            say(property.unit.is_some(), Aspect::Unit);
            say(shown(&field.held, None) != shown(&field.held, Some(property)), Aspect::Value);
        }
        (Known::By(then, meant), Known::By(now, means)) => {
            say(then.called() != now.called() && (then.name.is_some() || now.name.is_none()), Aspect::Name);
            say(shown(&field.held, Some(then)) != shown(&field.held, Some(now)), Aspect::Value);
            say(other(then.kind.as_ref(), now.kind.as_ref()), Aspect::Kind);
            say(then.unit != now.unit, Aspect::Unit);
            say(other(meant.as_ref(), means.as_ref()), Aspect::Meaning);
            // The type of a page may take over from its folder. But no property takes a word from one that stays.
            let was_there = known_then.iter().any(|one| one.id == now.id);
            say(then.id != now.id && was_there, Aspect::Property);
        }
        _ => say(true, Aspect::Property),
    }
    what
}

/// The most names that [`since_a_yes`] gives.
pub const MOST_NEW: usize = 10;

/// What a description says that no person approved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct New {
    /// The first of them: `Next delivery` for a property, `Status: Paused` for a choice, and `Price means amount`.
    pub first: Vec<String>,
    /// How many more there are.
    pub more: usize,
}

/// What of the newest description is not in the one that a person approved, as it is now. Without an approved one all of
/// it is new. What was only removed is not named: nothing says it any more.
#[must_use]
pub fn since_a_yes(approved: &[Property], newest: &[Property]) -> New {
    let mut all = Vec::new();
    for property in newest.iter().filter(|one| !one.removed) {
        let name = short(property.called());
        let old = approved.iter().find(|one| {
            let words = |one: &Property| -> BTreeSet<String> {
                std::iter::once(&one.field).chain(&one.was).cloned().collect()
            };
            one.id == property.id
                && !one.removed
                && one.called() == property.called()
                && (one.kind, &one.unit) == (property.kind, &property.unit)
                && (&one.formula, &one.from) == (&property.formula, &property.from)
                && words(one) == words(property)
        });
        let Some(old) = old else {
            all.push(name);
            continue;
        };
        for choice in property.choices.iter().filter(|one| !one.removed) {
            let is_old = old.choices.iter().any(|one| {
                !one.removed && one.id == choice.id && one.word == choice.word && one.was == choice.was
            });
            if !is_old {
                all.push(format!("{name}: {}", short(&choice.word)));
            }
        }
        if let Some(means) = property.means.filter(|_| old.means != property.means) {
            all.push(format!("{name} means {}", means.word()));
        }
    }
    let more = all.len().saturating_sub(MOST_NEW);
    all.truncate(MOST_NEW);
    New { first: all.iter().map(|one| short(one)).collect(), more }
}

#[cfg(test)]
mod tests;
