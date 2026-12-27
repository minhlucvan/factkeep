//! A value in the words of a page that is tied to a property of another page, such as `[1.50](../products/milk#price)`.
//! The page keeps its words, and nothing here ever writes to one of the two by itself.

use std::fmt;

use factkeep_contract::{Property, Version};

use super::{Value, is_safe, property_of, tied, times};
use crate::Judged;
use crate::collections::words;
use crate::editing::links_to_places;
use crate::fields::{FieldValue, Said, fields, said_of};
use crate::numbers::only_reading;
use crate::plain::quoted;

/// Another page, as the reader may see it. In a view of the past, all of it is as it was then.
#[derive(Clone, Copy, Debug)]
pub struct Other<'a> {
    /// What people call the page.
    pub name: &'a str,
    /// The described properties at its place.
    pub properties: &'a [Property],
    /// The newest approved version, and its text.
    pub approved: Option<(Version, &'a str)>,
    /// The newest version that waits for a yes, and its text.
    pub proposed: Option<(Version, &'a str)>,
}

/// The value of another page that counts, as a person sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// What the property says.
    pub held: String,
    /// The version of the other page that says it.
    pub version: Version,
    /// Whether this version is approved. If not, whoever shows the value says so beside it.
    pub is_approved: bool,
}

/// A tie of a page to another page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TieThere {
    /// The address, as it is written.
    pub to: String,
    /// What people call the other page.
    pub page: String,
    /// What people call the property there.
    pub name: String,
    /// What the words say.
    pub says: String,
    /// What counts there.
    pub shown: Shown,
    /// Another value there that waits for a yes. It is only ever named as proposed.
    pub proposed: Option<String>,
    /// Whether the words agree with what counts.
    pub judged: Judged,
    at: Option<std::ops::Range<usize>>,
}

/// What a property of the other page says, by the version that counts.
struct There<'a> {
    property: Property,
    held: FieldValue,
    shown: Shown,
    proposed: Option<String>,
    page: &'a str,
}

impl<'a> There<'a> {
    fn new(word: &str, other: &Other<'a>) -> Option<Self> {
        let read = |(version, text): (Version, &str)| {
            let page = fields(text);
            let property = property_of(word, other.properties, &page)?;
            let Said::Held(held) = said_of(&property, &page) else { return None };
            let held = held.clone();
            Some((version, property, held))
        };
        let approved = other.approved.and_then(read);
        // What waited before the last yes does not wait any more.
        let is_newer = |version: Version| other.approved.is_none_or(|(approved, _)| version > approved);
        let proposed = other.proposed.filter(|(version, _)| is_newer(*version)).and_then(read);
        let is_approved = approved.is_some();
        let (counts, waits) = if is_approved { (approved, proposed) } else { (proposed, None) };
        let (version, property, held) = counts?;
        let proposed = waits.map(|(_, _, held)| words(&held).join(", "));
        let shown = Shown { held: words(&held).join(", "), version, is_approved };
        let is_other =
            |new: &String| *new != shown.held && Value::new(&property, &held).judged(new) != Judged::Agrees;
        Some(Self { proposed: proposed.filter(is_other), property, held, shown, page: other.name })
    }

    fn value(&self) -> Value<'_> {
        Value::new(&self.property, &self.held)
    }
}

/// The ties of a page to others, in their order. `other` gives the page that an address means, by the address as
/// [`links`](crate::links) has it.
///
/// It gives `None` for a page that is not there, for one that the reader may not see, and if two pages can be meant. Then
/// the link is no tie, and nothing tells the three apart. A link whose words are no value of the property is none either.
#[must_use]
pub fn ties_there<'a>(text: &str, other: &dyn Fn(&str) -> Option<Other<'a>>) -> Vec<TieThere> {
    let links = links_to_places(text).into_iter().filter(|link| !link.to.is_empty());
    let tie = |link: crate::editing::Here| {
        let there = There::new(&link.place, &other(&link.to)?)?;
        let value = there.value();
        value.is_value(&link.words).then(|| TieThere {
            judged: value.judged(&link.words),
            page: there.page.to_owned(),
            name: there.property.called().to_owned(),
            shown: there.shown.clone(),
            proposed: there.proposed.clone(),
            to: link.to,
            says: link.words,
            at: link.at,
        })
    };
    links.filter_map(tie).collect()
}

/// A line for each value that is not the one of the other page, as an agent or a person reads it below the text.
#[must_use]
pub fn differing(ties: &[TieThere]) -> Vec<String> {
    let mut found: Vec<(&TieThere, usize)> = Vec::new();
    for tie in ties.iter().filter(|tie| tie.judged == Judged::Differs) {
        let is_same = |one: &TieThere| {
            (&one.page, &one.name, &one.says, &one.shown, &one.proposed)
                == (&tie.page, &tie.name, &tie.says, &tie.shown, &tie.proposed)
        };
        match found.iter_mut().find(|(one, _)| is_same(one)) {
            Some((_, times)) => *times += 1,
            None => found.push((tie, 1)),
        }
    }
    let line = |(tie, count): (&TieThere, usize)| {
        let (says, held) = (quoted(&tie.says), quoted(&tie.shown.held));
        let (name, page) = (quoted(&tie.name), quoted(&tie.page));
        let approved = if tie.shown.is_approved { "" } else { ", and nobody approved it" };
        let proposed = tie.proposed.as_ref();
        let proposed = proposed.map_or(String::new(), |new| format!("; {} is proposed", quoted(new)));
        format!(
            "the text says {says}{}, and {name} of the page {page} says {held}{approved}{proposed}",
            times(count)
        )
    };
    found.into_iter().map(line).collect()
}

/// Why a value of another page is not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Untaken {
    /// The other page says this now, and not what the person saw.
    Changed(Shown),
    /// The page has no such tie, or the other page has no such value that the person may see.
    Gone,
    /// Nobody can know how to write the value in the way of these words.
    ByHand(String),
}

impl fmt::Display for Untaken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Changed(Shown { held, is_approved, .. }) => {
                let approved = if *is_approved { "" } else { ", and nobody approved it" };
                write!(
                    f,
                    "the other page changed: it says {} now{approved}. Look at it and take it again",
                    quoted(held)
                )
            }
            Self::Gone => f.write_str("this value is not there any more: load the page again"),
            Self::ByHand(held) => {
                write!(f, "it is not clear how to write {} here: change the words by hand", quoted(held))
            }
        }
    }
}

impl std::error::Error for Untaken {}

/// The text with the value of the other page in each place that links to `to` with the words `says`. `seen` is what the
/// person saw when they chose to take it. All other bytes stay.
///
/// # Errors
///
/// If the other page says something else by now, or the value cannot be written without guessing.
pub fn taken(text: &str, to: &str, says: &str, seen: &Shown, other: &Other) -> Result<String, Untaken> {
    let find = |text: &str| ties_there(text, &|address| (address == to).then_some(*other));
    let all = find(text);
    let mut wanted = all.iter().filter(|tie| tie.says == says).peekable();
    let first = wanted.peek().ok_or(Untaken::Gone)?;
    if first.shown != *seen {
        return Err(Untaken::Changed(first.shown.clone()));
    }
    let by_hand = || Untaken::ByHand(seen.held.clone());
    let mut new: Vec<Option<String>> = Vec::with_capacity(all.len());
    for tie in &all {
        if tie.says != says || tie.judged == Judged::Agrees {
            new.push(None);
            continue;
        }
        let place = links_to_places(text).into_iter().find(|link| link.at.is_some() && link.at == tie.at);
        let there = place.and_then(|link| There::new(&link.place, other)).ok_or_else(by_hand)?;
        let made = there.value().written(says).filter(|made| is_safe(made));
        new.push(Some(made.ok_or_else(by_hand)?));
    }
    let made = tied(text, all.iter().map(|tie| tie.at.as_ref()).zip(&new));
    // Whatever was overlooked above, no words are written that do not read as the value.
    let after = find(&made);
    let is_right = after.len() == all.len()
        && after.iter().zip(&all).zip(&new).all(|((after, before), new)| match new {
            Some(new) => after.says == *new && after.judged == Judged::Agrees,
            None => after.says == before.says,
        });
    if is_right { Ok(made) } else { Err(by_hand()) }
}

impl Value<'_> {
    /// This value in the way of these words, which say another one.
    fn written(&self, says: &str) -> Option<String> {
        let bare = self.bare(says);
        let old =
            if self.kind == factkeep_contract::FieldKind::Number { only_reading(bare)? } else { says.into() };
        Value { held: &FieldValue::One(old), ..*self }.rewritten(says, self.held)
    }
}

#[cfg(test)]
mod tests;
