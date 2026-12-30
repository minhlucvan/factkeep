//! Values that are worked out: a formula over the values of one page, and the values of many pages as one.
//!
//! Nothing here is ever written into a page. Numbers are exact, two units are never added, and what is missing is never
//! zero: the answer says what is missing. A formula has no loops, so it always ends.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::ops::Range;

use factkeep_contract::{AddUp, FieldKind, Key, Property};

use crate::collections::words;
use crate::fields::{Field, FieldValue, Said as Stands, said_of};
use crate::plain::short;

mod exact;
mod kinds;
mod known;
mod pages;
pub(crate) mod reading;
mod units;

use exact::Unmoved;
pub use exact::{Exact, Moment};
pub use kinds::{KindOf, Settled, added_in_words, formula_in_words, settled, settled_anew};
pub use known::{KnownPage, KnownPages, as_if_written};
pub use pages::{KindPage, LeadsTo, worked_values};
use reading::{Gives, Said, Sign, Unread, kind_of};
use units::Unit;

/// A value to reckon with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Got {
    /// A number, without its unit.
    Number(Exact),
    /// A day, or a day with its time.
    Day(Moment),
    /// Words, or a choice by its word of now.
    Words(String),
    /// Yes or no.
    YesNo(bool),
    /// People and agents, by their keys.
    People(BTreeSet<String>),
}

/// As people read it, without a unit.
impl fmt::Display for Got {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(number) => number.fmt(f),
            Self::Day(day) => day.fmt(f),
            Self::Words(words) => f.write_str(words),
            Self::YesNo(is) => f.write_str(if *is { "yes" } else { "no" }),
            Self::People(all) => f.write_str(&all.iter().map(String::as_str).collect::<Vec<_>>().join(", ")),
        }
    }
}

/// Why there is no value. The words in it are the names of properties.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lack {
    /// Nothing stands there.
    Missing(String),
    /// Two fields of the page say it, and not the same.
    Twice(String),
    /// What stands there is no value of its kind.
    Unreadable(String),
    /// The property was taken off.
    Gone(String),
    /// It goes in a circle. Such a formula is refused, so only a store that was changed by hand has one.
    Circle(String),
    /// Of all these pages none has a value.
    Nobody(String),
    /// Of all these pages none has a value, and on so many something stands that cannot be read.
    NobodyReadable(String, usize),
    /// Only one of two times says its zone.
    Zones,
    /// These units cannot be added.
    Units(BTreeSet<String>),
    /// Only numbers have a sum and an average.
    NoNumbers,
    /// It would divide by zero.
    ByZero,
    /// The number has too many digits.
    TooLong,
    /// A day without a time was to move by a part of a day.
    NotWhole,
    /// The day is further away than any calendar goes.
    NoSuchDay,
}

impl Lack {
    /// Whether simply nothing stands there. All else is something that cannot be read or reckoned with.
    pub(crate) fn is_nothing(&self) -> bool {
        matches!(self, Self::Missing(_) | Self::Nobody(_) | Self::Gone(_))
    }
}

/// In a few words for people, such as `Germination is missing`.
impl fmt::Display for Lack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(name) => write!(f, "{} is missing", short(name)),
            Self::Twice(name) => write!(f, "{} stands there twice, and not the same", short(name)),
            Self::Unreadable(name) => write!(f, "{} cannot be read", short(name)),
            Self::Gone(name) => write!(f, "{} was taken off", short(name)),
            Self::Circle(name) => write!(f, "{} goes in a circle", short(name)),
            Self::Nobody(name) => write!(f, "no page has {}", short(name)),
            Self::NobodyReadable(name, 1) => {
                write!(f, "{} cannot be read on 1 page, and no other has it", short(name))
            }
            Self::NobodyReadable(name, pages) => {
                write!(f, "{} cannot be read on {pages} pages, and no other has it", short(name))
            }
            Self::Zones => f.write_str("one time says its zone and the other does not"),
            Self::Units(all) => {
                let all: Vec<_> = all.iter().map(|one| short(one)).collect();
                write!(
                    f,
                    "{} are {} units",
                    all.join(" and "),
                    if all.len() == 2 { "two" } else { "different" }
                )
            }
            Self::NoNumbers => f.write_str("only numbers can be added"),
            Self::ByZero => f.write_str("it would divide by zero"),
            Self::TooLong => f.write_str("the number is too long to reckon with"),
            Self::NotWhole => f.write_str("a day moves by whole days"),
            Self::NoSuchDay => f.write_str("there is no such day"),
        }
    }
}

/// A value, or all that keeps it from being there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Worked {
    /// The value, or why there is none.
    pub value: Result<Got, BTreeSet<Lack>>,
    /// The properties that a sum within it left out on some pages. The value is right for all others, and whoever shows it
    /// says so.
    pub partly: BTreeMap<String, LeftOut>,
    /// Whether a value within it had no end, such as a third, and got [`Exact::ADDED_PLACES`] places before it was added
    /// to others. Whoever shows it can say so.
    pub rounded: bool,
}

/// The pages that a sum left out, because nothing could be added.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeftOut {
    /// On so many nothing stands there.
    pub empty: usize,
    /// On so many something stands there, and it cannot be read or is too long.
    pub unread: usize,
}

impl Worked {
    fn new(value: Result<Got, Lack>) -> Self {
        Self { value: value.map_err(|lack| BTreeSet::from([lack])), partly: BTreeMap::new(), rounded: false }
    }

    fn lacks(lack: Lack) -> Self {
        Self::new(Err(lack))
    }

    /// The value as if somebody had written it into the page, for whatever shows, sorts and filters fields. Nothing if
    /// there is none, and the reason if nobody can work it out.
    #[must_use]
    pub fn as_written(&self) -> Option<FieldValue> {
        match &self.value {
            Ok(Got::People(all)) => Some(FieldValue::Many(all.iter().cloned().collect())),
            Ok(got) => Some(FieldValue::One(got.to_string())),
            Err(lacks) if lacks.iter().all(Lack::is_nothing) => None,
            Err(lacks) => {
                let why: Vec<String> = lacks.iter().map(ToString::to_string).collect();
                Some(FieldValue::AsIs(why.join(", and ")))
            }
        }
    }

    /// Takes over what a part of it did not find.
    fn with(mut self, parts: &[&Self]) -> Self {
        for (name, pages) in parts.iter().flat_map(|part| &part.partly) {
            // The same sum can stand in two parts of a formula.
            let known = self.partly.entry(name.clone()).or_default();
            *known = LeftOut { empty: known.empty.max(pages.empty), unread: known.unread.max(pages.unread) };
        }
        self.rounded |= parts.iter().any(|part| part.rounded);
        self
    }
}

/// What a page itself says of a property. Of one that is worked out it says nothing, whatever stands there.
#[must_use]
pub fn written(property: &Property, fields: &[Field]) -> Worked {
    let name = || property.called().to_owned();
    let held = match said_of(property, fields) {
        _ if property.removed => return Worked::lacks(Lack::Gone(name())),
        _ if property.is_worked_out() => return Worked::lacks(Lack::Missing(name())),
        Stands::Missing | Stands::Empty => return Worked::lacks(Lack::Missing(name())),
        Stands::Both(_) => return Worked::lacks(Lack::Twice(name())),
        Stands::Held(held) => held,
    };
    let one = if let FieldValue::One(word) = held { Some(word.trim()) } else { None };
    let kind = kind_of(property).unwrap_or(FieldKind::Words);
    let got = match kind {
        FieldKind::Number => match one.and_then(Exact::read) {
            Some(None) => return Worked::lacks(Lack::TooLong),
            read => read.flatten().map(Got::Number),
        },
        FieldKind::Date | FieldKind::DateTime => one.and_then(Moment::read).map(Got::Day),
        FieldKind::Check => match one {
            Some("true") => Some(Got::YesNo(true)),
            Some("false") => Some(Got::YesNo(false)),
            _ => None,
        },
        FieldKind::Who => {
            // One that nobody can be sure of keeps the others from being compared: it could be anybody.
            let is_sure = words(held).into_iter().all(|word| is_somebody(word.trim()));
            is_sure.then(|| {
                Got::People(words(held).into_iter().map(|word| led_to(word.trim()).into()).collect())
            })
        }
        FieldKind::Words
        | FieldKind::Choice
        | FieldKind::Status
        | FieldKind::Many
        | FieldKind::Page
        | FieldKind::File => {
            let word = |word| property.choice(word).map_or(word, |choice| &choice.word);
            Some(Got::Words(words(held).into_iter().map(word).collect::<Vec<_>>().join(", ")))
        }
    };
    Worked::new(got.ok_or_else(|| Lack::Unreadable(name())))
}

/// The person or agent behind a link, or the word itself.
fn led_to(word: &str) -> &str {
    word.strip_prefix("[[").and_then(|word| word.strip_suffix("]]")).unwrap_or(word)
}

fn is_somebody(word: &str) -> bool {
    let key = led_to(word);
    ["people/", "agents/"].iter().any(|place| key.starts_with(place)) && Key::parse(key).is_ok()
}

/// A formula that can be worked out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formula {
    text: String,
    said: Said,
    gives: Gives,
    /// Where it names which property.
    named: Vec<(Range<usize>, String)>,
}

impl Formula {
    /// Reads a formula, such as `Stock * Germination / 100`. It names each property as people do, or by its id in braces.
    /// A property that is worked out itself needs its kind and its unit here, as any other.
    ///
    /// # Errors
    ///
    /// Says in a sentence for people what is wrong, such as a name that nothing has, or two units that are added.
    pub fn read(text: &str, properties: &[Property]) -> Result<Self, String> {
        Self::read_beside(text, properties, &BTreeSet::new()).map_err(|why| match why {
            Unread::Wrong(why) | Unread::Waits(why) => why,
        })
    }

    /// The same, while nobody knows yet what the properties in `open` give.
    fn read_beside(text: &str, properties: &[Property], open: &BTreeSet<String>) -> Result<Self, Unread> {
        let (said, gives, named) = reading::read(text, properties, open)?;
        Ok(Self { text: text.into(), said, gives, named })
    }

    /// The ids of the properties that it names.
    #[must_use]
    pub fn uses(&self) -> BTreeSet<&str> {
        self.named.iter().map(|(_, id)| id.as_str()).collect()
    }

    /// The kind of what it gives. A check gives [`FieldKind::Check`].
    #[must_use]
    pub fn kind(&self) -> FieldKind {
        // Whatever has no kind was refused when it was read.
        self.gives.kind().unwrap_or(FieldKind::Words)
    }

    /// The unit of what it gives, such as `EUR/h`.
    #[must_use]
    pub fn unit(&self) -> Option<String> {
        if let Gives::Number(unit) = &self.gives { unit.shown() } else { None }
    }

    /// The unit that its property has: the wanted one, or that of the formula if nobody chose one.
    ///
    /// # Errors
    ///
    /// Says which unit the formula gives, if that is not the wanted one. Else 90 % could stand there as 90 kg.
    pub fn unit_for(&self, wanted: Option<&str>) -> Result<Option<String>, String> {
        let Some(wanted) = wanted.map(str::trim).filter(|unit| !unit.is_empty()) else {
            return Ok(self.unit());
        };
        let Gives::Number(unit) = &self.gives else {
            return Err(format!("only a number has a unit, and this formula gives {}", self.gives.word()));
        };
        if unit.suits(&Unit::read(Some(wanted))) {
            return Ok(Some(wanted.to_owned()));
        }
        let (has, wanted) = (short(&unit.called()), short(wanted));
        Err(if unit.is_none() {
            format!("nothing in this formula says {wanted}: give the property that is in {wanted} its unit")
        } else {
            format!(
                "this formula gives a number in {has}, and not in {wanted}: nothing turns one unit into another"
            )
        })
    }

    /// The text to store. It names each property by its id, so it goes on after any new name.
    #[must_use]
    pub fn stored(&self) -> String {
        self.text_with(|id| format!("{{{id}}}"))
    }

    /// The text for people, with the names of now.
    #[must_use]
    pub fn in_words(&self, properties: &[Property]) -> String {
        self.text_with(|id| {
            let used = || properties.iter().filter(|one| !one.removed);
            let name = used().find(|one| one.id == id).map(|one| one.called().trim());
            // A name that two have, or that would end its own bracket, says less than the id.
            let is_clear = |name: &&str| {
                !name.is_empty()
                    && !name.contains(']')
                    && used().filter(|one| one.called().trim() == *name).count() == 1
            };
            match name.filter(is_clear) {
                Some(name) if reading::is_plain_name(name) => name.to_owned(),
                Some(name) => format!("[{name}]"),
                None => format!("{{{id}}}"),
            }
        })
    }

    fn text_with(&self, name: impl Fn(&str) -> String) -> String {
        let is_word = |sign: char| sign.is_alphanumeric() || sign == '_';
        let (mut text, mut at) = (String::new(), 0);
        for (place, id) in &self.named {
            text.push_str(&self.text[at..place.start]);
            let name = name(id);
            // `not{p-1}` becomes `not Organic`.
            if text.ends_with(is_word) && name.starts_with(is_word) {
                text.push(' ');
            }
            text.push_str(&name);
            if name.ends_with(is_word) && self.text[place.end..].starts_with(is_word) {
                text.push(' ');
            }
            at = place.end;
        }
        text.push_str(&self.text[at..]);
        text
    }

    /// What it gives for the page with these fields. `worked` has the properties that are worked out, by their ids: what a
    /// page says of those does not count. Sums over other pages belong there, see [`added`].
    #[must_use]
    pub fn work_out(
        &self,
        properties: &[Property],
        fields: &[Field],
        worked: &BTreeMap<String, Worked>,
    ) -> Worked {
        Page { properties, fields, worked }.gives(&self.said)
    }
}

/// All formulas of a kind for one page, by the ids of their properties. One may use another, and `sums` has the values
/// that come from other pages.
#[must_use]
pub fn work_out(
    formulas: &BTreeMap<String, Formula>,
    properties: &[Property],
    fields: &[Field],
    sums: &BTreeMap<String, Worked>,
) -> BTreeMap<String, Worked> {
    let mut worked = sums.clone();
    let mut left: Vec<&String> = formulas.keys().collect();
    while !left.is_empty() {
        let waits = |id: &String| {
            formulas[id].uses().iter().any(|used| left.iter().any(|other| other.as_str() == *used))
        };
        let (others, ready): (Vec<&String>, Vec<&String>) = left.iter().copied().partition(|id| waits(id));
        if ready.is_empty() {
            for id in &others {
                let name = properties.iter().find(|one| one.id == **id).map_or(id.as_str(), Property::called);
                worked.insert((*id).clone(), Worked::lacks(Lack::Circle(name.into())));
            }
            break;
        }
        for id in ready {
            let value = formulas[id].work_out(properties, fields, &worked);
            worked.insert(id.clone(), value);
        }
        left = others;
    }
    worked.retain(|id, _| formulas.contains_key(id));
    worked
}

/// Why these formulas cannot stand beside each other, or nothing: one of them needs itself in the end.
#[must_use]
pub fn formula_circle(formulas: &BTreeMap<String, Formula>, properties: &[Property]) -> Option<String> {
    let uses = formulas.iter().map(|(id, one)| (id.as_str(), one.uses().into_iter().collect())).collect();
    let circle = crate::circle(&uses)?;
    let name = |id: &str| {
        let property = properties.iter().find(|one| one.id == id);
        short(property.map_or(id, Property::called))
    };
    Some(circle_in_words(&circle.into_iter().map(name).collect::<Vec<_>>()))
}

fn circle_in_words(names: &[String]) -> String {
    let next = names.iter().skip(1).chain(names.first());
    let needs: Vec<_> = names.iter().zip(next).map(|(name, next)| format!("{name} needs {next}")).collect();
    format!("{}: a value cannot go in a circle", needs.join(", and "))
}

/// The values of many pages as one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Added {
    /// The value.
    pub worked: Worked,
    /// How many pages there were.
    pub pages: usize,
    /// How many of them were left out, because nothing could be added.
    pub left_out: LeftOut,
}

/// Makes one value of many. `name` is what people call the property that is added up, and each row has its value and its
/// unit.
///
/// **Give only rows that the reader may read.** This function knows nothing of rights, and what it gives must be kept
/// apart for each set of them.
///
/// Over no pages a sum is 0. Over pages of which none has a value it is empty, and if only some have one it says so in
/// `partly`. Two units are never added. A value without an end gets [`Exact::ADDED_PLACES`] places first, and `rounded`
/// says so.
#[must_use]
pub fn added<'a>(how: AddUp, name: &str, rows: impl IntoIterator<Item = (Worked, Option<&'a str>)>) -> Added {
    let (mut pages, mut left_out) = (0, LeftOut::default());
    let (mut best, mut units, mut lack): (Option<Got>, Vec<Unit>, _) = (None, Vec::new(), None);
    let (mut partly, mut rounded) = (BTreeMap::<String, LeftOut>::new(), false);
    for (row, unit) in rows {
        pages += 1;
        for (name, more) in row.partly {
            let all = partly.entry(name).or_default();
            *all = LeftOut { empty: all.empty + more.empty, unread: all.unread + more.unread };
        }
        let mut got = match row.value {
            Ok(got) => got,
            Err(lacks) => {
                let count = if lacks.iter().all(Lack::is_nothing) {
                    &mut left_out.empty
                } else {
                    &mut left_out.unread
                };
                *count += 1;
                continue;
            }
        };
        if how == AddUp::Count {
            continue;
        }
        rounded |= row.rounded;
        let unit = Unit::read(unit);
        if !units.contains(&unit) {
            units.push(unit);
        }
        if let (AddUp::Sum | AddUp::Average, Got::Number(number)) = (how, &mut got) {
            match number.to_add() {
                Some((to_add, is_other)) => {
                    *number = to_add;
                    rounded |= is_other;
                }
                None => lack = lack.or(Some(Lack::TooLong)),
            }
        }
        match joined(how, best.as_ref(), got) {
            Ok(got) => best = Some(got),
            Err(why) => lack = lack.or(Some(why)),
        }
    }
    let with = pages - left_out.empty - left_out.unread;
    let number = |number: Option<Exact>| number.map(Got::Number).ok_or(Lack::TooLong);
    let value = match (how, best) {
        (AddUp::Count, _) => number(Exact::whole(pages)),
        _ if units.len() > 1 => Err(Lack::Units(units.iter().map(Unit::called).collect())),
        _ if lack.is_some() => Err(lack.unwrap_or(Lack::NoNumbers)),
        (AddUp::Sum, None) if pages == 0 => number(Exact::whole(0)),
        (_, None) if left_out.unread > 0 => Err(Lack::NobodyReadable(name.into(), left_out.unread)),
        (_, None) => Err(Lack::Nobody(name.into())),
        (AddUp::Average, Some(Got::Number(sum))) => {
            number(Exact::whole(with).and_then(|with| sum.over(with)))
        }
        (_, Some(got)) => Ok(got),
    };
    if how == AddUp::Count {
        partly.clear();
    } else if left_out != LeftOut::default() && value.is_ok() {
        let all = partly.entry(name.to_owned()).or_default();
        *all = LeftOut { empty: all.empty + left_out.empty, unread: all.unread + left_out.unread };
    }
    Added { worked: Worked { partly, rounded, ..Worked::new(value) }, pages, left_out }
}

/// How much of a whole a part of it is, in percent. Give two values in one unit, such as the sum of a group and of all.
#[must_use]
pub fn share(part: &Worked, whole: &Worked) -> Worked {
    both(part, whole, |part, whole| {
        let part = reckoned(part, Sign::Over, whole)?;
        reckoned(&part, Sign::Times, &Got::Number(Exact::whole(100).ok_or(Lack::TooLong)?))
    })
}

/// Whether two units are the same, as every formula reads them: `EUR/h` and `EUR / hour` are. Without one, both have none.
#[must_use]
pub fn same_unit(one: Option<&str>, two: Option<&str>) -> bool {
    Unit::read(one) == Unit::read(two)
}

fn joined(how: AddUp, best: Option<&Got>, got: Got) -> Result<Got, Lack> {
    if matches!(how, AddUp::Sum | AddUp::Average) {
        return match (best, got) {
            (None, got @ Got::Number(_)) => Ok(got),
            (Some(Got::Number(sum)), Got::Number(next)) => {
                sum.plus(next).map(Got::Number).ok_or(Lack::TooLong)
            }
            _ => Err(Lack::NoNumbers),
        };
    }
    let order = match (best, &got) {
        (None, Got::Number(_) | Got::Day(_)) => return Ok(got),
        (Some(best), _) => Some(place(best, &got)?),
        (None, _) => None,
    };
    let is_better = match how {
        AddUp::Smallest => Ordering::Greater,
        _ => Ordering::Less,
    };
    match (order, best) {
        (Some(order), Some(best)) => Ok(if order == is_better { got } else { best.clone() }),
        _ => Err(Lack::NoNumbers),
    }
}

/// The order of two values among many.
fn place(one: &Got, two: &Got) -> Result<Ordering, Lack> {
    match (one, two) {
        (Got::Number(one), Got::Number(two)) => Ok(one.cmp(two)),
        (Got::Day(one), Got::Day(two)) => one.place(*two).ok_or(Lack::Zones),
        _ => Err(Lack::NoNumbers),
    }
}

/// A page whose formulas are worked out.
struct Page<'a> {
    properties: &'a [Property],
    fields: &'a [Field],
    worked: &'a BTreeMap<String, Worked>,
}

impl Page<'_> {
    fn property(&self, id: &str) -> Worked {
        if let Some(worked) = self.worked.get(id) {
            return worked.clone();
        }
        let property = self.properties.iter().find(|one| one.id == id);
        property
            .map_or_else(|| Worked::lacks(Lack::Gone(id.into())), |property| written(property, self.fields))
    }

    fn gives(&self, said: &Said) -> Worked {
        match said {
            Said::Number(number) => Worked::new(Ok(Got::Number(*number))),
            Said::Day(day) => Worked::new(Ok(Got::Day(*day))),
            Said::Words(words) => Worked::new(Ok(Got::Words(words.clone()))),
            Said::YesNo(is) => Worked::new(Ok(Got::YesNo(*is))),
            Said::Property(id) => self.property(id),
            Said::Empty(id) => {
                let is_there = |lack: &Lack| matches!(lack, Lack::Twice(_) | Lack::Unreadable(_));
                let value = self.property(id).value;
                let is_empty =
                    value.is_err_and(|lacks| !lacks.iter().any(is_there) && !lacks.contains(&Lack::TooLong));
                Worked::new(Ok(Got::YesNo(is_empty)))
            }
            Said::Minus(one) => self.of_number(one, |number| Some(number.minus())),
            Said::Round(one, places) => self.of_number(one, |number| number.round(*places)),
            Said::Not(one) => {
                let mut one = self.gives(one);
                if let Ok(Got::YesNo(is)) = &mut one.value {
                    *is = !*is;
                }
                one
            }
            Said::If(all) => {
                let [asked, then, other] = all.as_ref();
                let asked = self.gives(asked);
                match &asked.value {
                    Ok(is) => self.gives(if *is == Got::YesNo(true) { then } else { other }).with(&[&asked]),
                    Err(_) => asked,
                }
            }
            Said::One(all, is_largest) => {
                let mut all = all.iter().map(|one| self.gives(one));
                let Some(mut best) = all.next() else { return Worked::lacks(Lack::NoNumbers) };
                for next in all {
                    best = both(&best, &next, |one, two| {
                        let wanted = if *is_largest { Ordering::Less } else { Ordering::Greater };
                        let order = place(one, two)?;
                        Ok(if order == wanted { two.clone() } else { one.clone() })
                    });
                }
                best
            }
            Said::Two(one, sign @ (Sign::And | Sign::Or), two) => {
                let (one, two) = (self.gives(one), self.gives(two));
                // One of them can be enough, whatever the other is.
                let enough = Ok(Got::YesNo(*sign == Sign::Or));
                match [&one, &two].into_iter().find(|part| part.value == enough) {
                    Some(part) => part.clone(),
                    None => both(&one, &two, |_, two| Ok(two.clone())),
                }
            }
            Said::Two(one, sign, two) => {
                both(&self.gives(one), &self.gives(two), |one, two| reckoned(one, *sign, two))
            }
        }
    }

    fn of_number(&self, said: &Said, done: impl FnOnce(Exact) -> Option<Exact>) -> Worked {
        let mut one = self.gives(said);
        if let Ok(Got::Number(number)) = one.value {
            one.value = done(number).map(Got::Number).ok_or_else(|| BTreeSet::from([Lack::TooLong]));
        }
        one
    }
}

/// What two values give, if both are there. If not, it says all that is missing.
fn both(one: &Worked, two: &Worked, done: impl FnOnce(&Got, &Got) -> Result<Got, Lack>) -> Worked {
    let made = match (&one.value, &two.value) {
        (Ok(one), Ok(two)) => Worked::new(done(one, two)),
        (one, two) => {
            let lacks = [one, two].into_iter().filter_map(|side| side.as_ref().err()).flatten();
            Worked { value: Err(lacks.cloned().collect()), partly: BTreeMap::new(), rounded: false }
        }
    };
    made.with(&[one, two])
}

fn reckoned(one: &Got, sign: Sign, two: &Got) -> Result<Got, Lack> {
    let order = match (one, two) {
        (Got::Number(one), Got::Number(two)) => {
            let made = match sign {
                Sign::Plus => one.plus(*two),
                Sign::Minus => one.plus(two.minus()),
                Sign::Times => one.times(*two),
                Sign::Over if two.is_zero() => return Err(Lack::ByZero),
                Sign::Over => one.over(*two),
                _ => return Ok(Got::YesNo(holds(sign, one.cmp(two)))),
            };
            return made.map(Got::Number).ok_or(Lack::TooLong);
        }
        (Got::Day(day), Got::Number(days)) | (Got::Number(days), Got::Day(day)) => {
            let days = if sign == Sign::Minus { days.minus() } else { *days };
            return day.moved(days).map(Got::Day).map_err(|why| match why {
                Unmoved::NotWhole => Lack::NotWhole,
                Unmoved::NoSuchDay => Lack::NoSuchDay,
            });
        }
        (Got::Day(one), Got::Day(two)) if sign == Sign::Minus => {
            return one.days_since(*two).ok_or(Lack::Zones)?.map(Got::Number).ok_or(Lack::TooLong);
        }
        (Got::Day(one), Got::Day(two)) => one.against(*two).ok_or(Lack::Zones)?,
        // Of people, "not the same" means that nobody stands on both sides. Else one of two could approve what they asked
        // for themselves.
        (Got::People(one), Got::People(two)) if sign == Sign::IsNot => {
            return Ok(Got::YesNo(one.is_disjoint(two)));
        }
        // Of all else it is only asked whether it is the same.
        (one, two) if one == two => Ordering::Equal,
        _ => Ordering::Less,
    };
    Ok(Got::YesNo(holds(sign, order)))
}

fn holds(sign: Sign, order: Ordering) -> bool {
    match sign {
        Sign::IsNot => order.is_ne(),
        Sign::Less => order.is_lt(),
        Sign::AtMost => order.is_le(),
        Sign::More => order.is_gt(),
        Sign::AtLeast => order.is_ge(),
        _ => order.is_eq(),
    }
}

#[cfg(test)]
mod tests;
