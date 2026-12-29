//! A value in the words of a page that is tied to its property, such as `[1.50](#price)`. The property holds the value, and
//! the page says if its words say another one.

use std::fmt;

use factkeep_contract::{FieldKind, Property};

use crate::collections::{is_day, number, words};
use crate::editing::{Kind, Part, links_here, parts};
use crate::fields::{Field, FieldValue, Said, Unwritten, fields, said_of, with_field};
use crate::folder::fold;
use crate::numbers::{is_number, judged, rewritten, without_unit};
use crate::plain::{quoted, short};
use crate::{Item, Judged};

mod others;

pub use others::{Other, Shown, TieThere, Untaken, differing, taken, ties_there};

/// A tie of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tie {
    /// The word of the property, as the link has it.
    pub word: String,
    /// What people call the property.
    pub name: String,
    /// What the words say.
    pub says: String,
    /// What the property says.
    pub held: String,
    /// Whether they agree.
    pub judged: Judged,
    /// Where the words stand, if they stand there as they read.
    at: Option<std::ops::Range<usize>>,
}

/// Several ties of a page that say the same wrong thing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disagreement {
    /// What people call the property.
    pub name: String,
    /// What the words say.
    pub says: String,
    /// What the property says.
    pub held: String,
    /// How often.
    pub times: usize,
}

impl fmt::Display for Disagreement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (says, held, name) = (quoted(&self.says), quoted(&self.held), quoted(&self.name));
        let times = times(self.times);
        write!(f, "the text says {says}{times}, and the property {name} says {held}: change one of them")
    }
}

fn times(times: usize) -> String {
    match times {
        1 => String::new(),
        2 => " twice".into(),
        times => format!(" {times} times"),
    }
}

/// What a tie is compared with.
struct Value<'a> {
    property: &'a Property,
    kind: FieldKind,
    held: &'a FieldValue,
}

impl<'a> Value<'a> {
    fn new(property: &'a Property, held: &'a FieldValue) -> Self {
        // Nobody has to describe a field before it can be tied.
        let kind = property.kind.unwrap_or_else(|| match held {
            _ if !property.choices.is_empty() => FieldKind::Choice,
            FieldValue::One(word) if number(word).is_some() => FieldKind::Number,
            FieldValue::One(word) if is_day(word) => FieldKind::Date,
            _ => FieldKind::Words,
        });
        Self { property, kind, held }
    }

    fn one(&self) -> Option<&'a str> {
        match self.held {
            FieldValue::One(word) => Some(word),
            _ => None,
        }
    }

    /// The words of a tie without the unit of the property.
    fn bare<'w>(&self, says: &'w str) -> &'w str {
        let unit = self.property.unit.as_deref().filter(|_| self.kind == FieldKind::Number);
        unit.and_then(|unit| without_unit(says, unit)).unwrap_or(says)
    }

    /// Whether the words are a value of this kind, whichever it is.
    fn is_value(&self, says: &str) -> bool {
        match self.kind {
            FieldKind::Number => is_number(self.bare(says)),
            FieldKind::Date | FieldKind::DateTime => is_day(says),
            FieldKind::Choice | FieldKind::Status | FieldKind::Many if !self.property.choices.is_empty() => {
                self.property.choice(says).is_some()
            }
            _ => self.judged(says) == Judged::Agrees,
        }
    }

    fn judged(&self, says: &str) -> Judged {
        let either = |agrees: bool| if agrees { Judged::Agrees } else { Judged::Differs };
        let held = words(self.held);
        match self.kind {
            FieldKind::Number => self.one().map_or(Judged::Unsure, |value| judged(self.bare(says), value)),
            FieldKind::Date | FieldKind::DateTime => match self.one() {
                // A day of the text says nothing about the time.
                Some(value) if is_day(value) && is_day(says) => {
                    either(if says.len() == 10 { says == &value[..10] } else { says == value })
                }
                _ => Judged::Unsure,
            },
            FieldKind::Choice | FieldKind::Status | FieldKind::Many if !self.property.choices.is_empty() => {
                let Some(choice) = self.property.choice(says) else { return Judged::Unsure };
                let is = |word: &&str| self.property.choice(word).is_some_and(|other| other.id == choice.id);
                either(held.iter().any(is))
            }
            // The brackets of a link are no part of what it says.
            FieldKind::Page | FieldKind::Who => {
                either(held.iter().any(|word| *word == says || bracketless(word) == says))
            }
            _ => either(held.contains(&says) || held.join(", ") == says),
        }
    }

    /// The words that say `new` as these said this value, or `None` if nobody can know them.
    fn rewritten(&self, says: &str, new: &FieldValue) -> Option<String> {
        let (old, FieldValue::One(new)) = (self.one()?, new) else { return None };
        match self.kind {
            FieldKind::Number => {
                let bare = self.bare(says);
                let at = says.find(bare)?;
                let made = rewritten(bare, old, new)?;
                Some(format!("{}{made}{}", &says[..at], &says[at + bare.len()..]))
            }
            FieldKind::Date | FieldKind::DateTime if is_day(new) => {
                Some(if says.len() == 10 { new[..10].to_owned() } else { new.clone() })
            }
            FieldKind::Date | FieldKind::DateTime => None,
            FieldKind::Page | FieldKind::Who if old != says => Some(bracketless(new).to_owned()),
            _ => Some(new.clone()),
        }
    }
}

fn bracketless(word: &str) -> &str {
    let inner = word.strip_prefix("[[").and_then(|word| word.strip_suffix("]]"));
    inner.map_or(word, |inner| inner.split('|').next().unwrap_or(inner))
}

/// The property that a word on this page means: a described one, or a field that nobody described.
fn property_of(word: &str, properties: &[Property], page: &[Field]) -> Option<Property> {
    let used = || properties.iter().filter(|one| !one.removed);
    let known = used().find(|one| one.field == word).or_else(|| used().find(|one| one.has(word)));
    known.cloned().or_else(|| {
        let is_bare =
            !properties.iter().any(|one| one.has(word)) && page.iter().any(|field| field.name == word);
        is_bare.then(|| Property::by_word(word))
    })
}

/// The words of the headings of a page, folded as a program that opens a link folds them.
fn headings(parts: &[Part], found: &mut Vec<String>) {
    for part in parts {
        match &part.kind {
            Kind::Heading(_, line) => {
                let tab = crate::tab_of(line);
                let words = tab.as_ref().unwrap_or(line).words.iter().map(|word| match &word.says {
                    crate::Says::Text(text) | crate::Says::Code(text) | crate::Says::AsIs(text) => {
                        text.as_str()
                    }
                    crate::Says::Wrap | crate::Says::Break => " ",
                });
                found.push(fold(&words.collect::<String>()));
            }
            Kind::Quote(parts) => headings(parts, found),
            Kind::List(_, items) => items.iter().for_each(|Item { parts, .. }| headings(parts, found)),
            _ => {}
        }
    }
}

/// The ties of a page, in their order. A link to a property that the page does not have, that is empty, or that two of its
/// fields say in two ways is no tie yet. A link to the name of a heading leads there, and is a tie too only if its words
/// are a value.
#[must_use]
pub fn ties(text: &str, properties: &[Property]) -> Vec<Tie> {
    let links = links_here(text);
    if links.is_empty() {
        return Vec::new();
    }
    let page = fields(text);
    let mut titles = Vec::new();
    headings(&parts(text), &mut titles);
    let tie = |link: crate::editing::Here| {
        let property = property_of(&link.place, properties, &page)?;
        let Said::Held(held) = said_of(&property, &page) else { return None };
        let value = Value::new(&property, held);
        if titles.contains(&fold(&link.place)) && !value.is_value(&link.words) {
            return None;
        }
        Some(Tie {
            name: property.called().to_owned(),
            held: words(held).join(", "),
            judged: value.judged(&link.words),
            says: link.words,
            word: link.place,
            at: link.at,
        })
    };
    links.into_iter().filter_map(tie).collect()
}

/// What of the words does not agree with the properties, each once with how often it is there.
#[must_use]
pub fn disagreements(ties: &[Tie]) -> Vec<Disagreement> {
    let mut found: Vec<Disagreement> = Vec::new();
    for tie in ties.iter().filter(|tie| tie.judged == Judged::Differs) {
        match found.iter_mut().find(|one| (&one.name, &one.says) == (&tie.name, &tie.says)) {
            Some(one) => one.times += 1,
            None => found.push(Disagreement {
                name: tie.name.clone(),
                says: tie.says.clone(),
                held: tie.held.clone(),
                times: 1,
            }),
        }
    }
    found
}

/// A page after a change of one property.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Followed {
    /// Its text.
    pub text: String,
    /// The words of the other ties to this property, which stay as they are. Each is there once, short enough to show.
    pub left: Vec<String>,
    /// How many places we cannot read, such as HTML, have a link to this property.
    pub unread: usize,
}

/// The text of the page with another value in the field `name`, and in each tie that said the value of before. All other
/// bytes stay.
///
/// # Errors
///
/// If the field cannot be written without guessing. See [`with_field`].
pub fn with_tied_field(
    text: &str,
    name: &str,
    held: &FieldValue,
    properties: &[Property],
) -> Result<Followed, Unwritten> {
    let page = fields(text);
    let plain = with_field(text, name, held)?;
    let is_same = page.iter().any(|field| field.name == name && field.held == *held);
    let property = property_of(name, properties, &page).unwrap_or_else(|| Property::by_word(name));
    let own: Vec<Tie> = ties(text, properties).into_iter().filter(|tie| property.has(&tie.word)).collect();
    let unread = unread(&parts(text), &property);
    if is_same {
        return Ok(Followed { text: plain, left: Vec::new(), unread: 0 });
    }
    let mut new: Vec<Option<String>> = vec![None; own.len()];
    // Two fields of one property say the same here, or there would be no ties. After the change they do not.
    let after = fields(&plain);
    let is_clear = matches!(said_of(&property, &after), Said::Held(_));
    if let (Said::Held(before), true) = (said_of(&property, &page), is_clear) {
        let value = Value::new(&property, before);
        for (tie, new) in own.iter().zip(&mut new) {
            if tie.judged == Judged::Agrees && tie.at.is_some() {
                *new = value.rewritten(&tie.says, held).filter(|words| is_safe(words));
            }
        }
    }
    let mut made = tied(text, own.iter().map(|tie| tie.at.as_ref()).zip(&new));
    // Whatever was overlooked above, no words are written that do not read as the value.
    let says = |all: Vec<crate::editing::Here>| -> Vec<(String, String)> {
        all.into_iter().map(|link| (link.place, link.words)).collect()
    };
    let mut wanted = links_here(text);
    for (tie, new) in own.iter().zip(&new) {
        if let (Some(new), Some(link)) =
            (new, wanted.iter_mut().find(|link| link.at.is_some() && link.at == tie.at))
        {
            link.words.clone_from(new);
        }
    }
    if says(links_here(&made)) != says(wanted) {
        new.fill(None);
        text.clone_into(&mut made);
    }
    let mut left: Vec<String> = Vec::new();
    for (tie, _) in own.iter().zip(&new).filter(|(_, new)| new.is_none()) {
        let words = short(&tie.says);
        if !left.contains(&words) {
            left.push(words);
        }
    }
    Ok(Followed { text: with_field(&made, name, held)?, left, unread })
}

/// The text with these words in the ties that have new ones.
fn tied<'a>(
    text: &str,
    places: impl Iterator<Item = (Option<&'a std::ops::Range<usize>>, &'a Option<String>)>,
) -> String {
    let mut made = String::with_capacity(text.len());
    let mut from = 0;
    for (at, new) in places {
        if let (Some(at), Some(new)) = (at, new) {
            made.push_str(&text[from..at.start]);
            made.push_str(new);
            from = at.end;
        }
    }
    made.push_str(&text[from..]);
    made
}

/// Whether Markdown leaves these words as they are, wherever they stand.
fn is_safe(words: &str) -> bool {
    let is_plain = |sign: char| sign.is_alphanumeric() || " \u{a0}\u{202f}.,'-+/:%()€$£".contains(sign);
    !words.trim().is_empty() && words.trim() == words && words.chars().all(is_plain)
}

/// How many parts that we only show as they are have a link to this property.
fn unread(parts: &[Part], property: &Property) -> usize {
    let names = |text: &str| {
        std::iter::once(&property.field)
            .chain(&property.was)
            .any(|word| text.contains(&format!("](#{word})")) || text.contains(&format!("href=\"#{word}\"")))
    };
    let count = |part: &Part| match &part.kind {
        Kind::AsIs(text) => usize::from(names(text)),
        _ => 0,
    };
    parts.iter().map(count).sum()
}

#[cfg(test)]
mod tests;
