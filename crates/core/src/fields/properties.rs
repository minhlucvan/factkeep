//! What a page says of a property: which of its fields is meant, and whether something fitting stands there.

use factkeep_contract::{FieldKind, Key, Property};

use super::{Field, FieldValue};
use crate::collections::{is_day, number, words};
use crate::numbers::Digits;

/// What a page says of one property.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said<'a> {
    /// The page has no word of it, so nobody ever said.
    Missing,
    /// A word of it is there, and nothing behind it.
    Empty,
    /// This stands there.
    Held(&'a FieldValue),
    /// Two words of it are there, and they do not say the same. Nobody but a person can choose.
    Both(Vec<&'a Field>),
}

/// What the page says of this property.
#[must_use]
pub fn said_of<'a>(property: &Property, fields: &'a [Field]) -> Said<'a> {
    let mut found: Vec<&Field> = Vec::new();
    for field in fields.iter().filter(|field| property.has(&field.name)) {
        // Of one word that stands there twice, the first counts, as everywhere.
        if !found.iter().any(|one| one.name == field.name) {
            found.push(field);
        }
    }
    let Some((first, others)) = found.split_first() else { return Said::Missing };
    let value = |field: &'a Field| Some(&field.held).filter(|held| !is_empty(held));
    let first = value(first);
    if others.iter().any(|other| value(other) != first) {
        return Said::Both(found);
    }
    first.map_or(Said::Empty, Said::Held)
}

/// Whether this is a value of the property, if its values are of this kind.
#[must_use]
pub fn fits(property: &Property, kind: FieldKind, held: &FieldValue) -> bool {
    if is_empty(held) {
        return true;
    }
    let may_be_many = match held {
        FieldValue::AsIs(_) => return false,
        FieldValue::Many(_) => {
            matches!(kind, FieldKind::Words | FieldKind::Many | FieldKind::Page | FieldKind::Who)
        }
        FieldValue::Nothing | FieldValue::One(_) => true,
    };
    may_be_many && words(held).into_iter().all(|word| is_one(property, kind, word))
}

fn is_one(property: &Property, kind: FieldKind, word: &str) -> bool {
    let link = word.strip_prefix("[[").and_then(|word| word.strip_suffix("]]"));
    match kind {
        FieldKind::Words | FieldKind::File => true,
        FieldKind::Number => number(word).is_some(),
        FieldKind::Date | FieldKind::DateTime => is_day(word),
        FieldKind::Check => matches!(word, "true" | "false"),
        FieldKind::Page => link.is_some_and(|page| !page.trim().is_empty()),
        FieldKind::Who => {
            let name = link.unwrap_or(word);
            (name.starts_with("people/") || name.starts_with("agents/")) && Key::parse(name).is_ok()
        }
        FieldKind::Choice | FieldKind::Many | FieldKind::Status => {
            property.choices.iter().all(|choice| choice.removed)
                || property.choice(word).is_some_and(|choice| !choice.removed)
        }
    }
}

/// Whether two pages have the same value of a property that only one may have. Numbers are compared as numbers, all else
/// as it is written, and nothing is no value.
#[must_use]
pub fn is_same_value(property: &Property, one: &FieldValue, two: &FieldValue) -> bool {
    if is_empty(one) || is_empty(two) {
        return false;
    }
    let number = |held: &FieldValue| match held {
        FieldValue::One(word) if property.kind == Some(FieldKind::Number) => Digits::held(word),
        _ => None,
    };
    match (number(one), number(two)) {
        (Some(one), Some(two)) => one == two,
        _ => one == two,
    }
}

/// Whether somebody left this empty. Two quotation marks and the `null` of YAML say nothing either.
pub(crate) fn is_empty(held: &FieldValue) -> bool {
    match held {
        FieldValue::Nothing => true,
        FieldValue::One(word) => matches!(word.trim(), "" | "null" | "~"),
        FieldValue::Many(words) => words.is_empty(),
        FieldValue::AsIs(_) => false,
    }
}

#[cfg(test)]
mod tests;
