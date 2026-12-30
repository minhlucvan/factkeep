//! What a view of a collection shows: which pages, in which order and in which groups.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Ask, Condition, FieldKind, Key, Layout, Only, Order, Property, SavedView, Test, View,
};

use crate::fields::{Field, FieldValue, Said, fits, is_empty, said_of};
use crate::plain::quoted;

/// A page of a collection.
#[derive(Clone, Copy, Debug)]
pub struct PageRow<'a> {
    /// Its key.
    pub key: &'a Key,
    /// Its title.
    pub title: &'a str,
    /// Its fields.
    pub fields: &'a [Field],
}

/// A field of a collection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// Its name.
    pub name: String,
    /// The kind that a person set, or that its values suggest.
    pub kind: FieldKind,
    /// The values to choose from, if there are some. Words have them only while they are few.
    pub values: Vec<String>,
}

/// Pages that stand together. A view without groups is one group without a name.
#[derive(Clone, Debug)]
pub struct Group<'a> {
    /// The value that they share.
    pub name: Option<String>,
    /// The pages.
    pub rows: Vec<PageRow<'a>>,
}

/// With more values than this, a field is no choice.
const MOST_CHOICES: usize = 30;

/// The fields of these pages. Those that most pages have come first, and else they stand as in the pages.
#[must_use]
pub fn columns(rows: &[PageRow<'_>], set: &BTreeMap<String, FieldKind>) -> Vec<Column> {
    let mut found: Vec<(&str, Vec<&FieldValue>)> = Vec::new();
    let mut places: BTreeMap<&str, usize> = BTreeMap::new();
    for field in rows.iter().flat_map(|row| row.fields) {
        let place = *places.entry(&field.name).or_insert_with(|| {
            found.push((&field.name, Vec::new()));
            found.len() - 1
        });
        found[place].1.push(&field.held);
    }
    found.sort_by_key(|(_, held)| std::cmp::Reverse(held.len()));
    let column = |(name, held): (&str, Vec<&FieldValue>)| {
        let values: BTreeSet<&str> = held.iter().flat_map(|held| words(held)).collect();
        let kind = set.get(name).copied().unwrap_or_else(|| guessed(&held, &values));
        let offered = match kind {
            FieldKind::Choice | FieldKind::Many => true,
            FieldKind::Words => values.len() <= MOST_CHOICES,
            _ => false,
        };
        let values = values.into_iter().filter(|_| offered).map(str::to_owned).collect();
        Column { name: name.to_owned(), kind, values }
    };
    found.into_iter().map(column).collect()
}

/// The fields that only say the title of their page again. In a table they would take the best place for nothing.
#[must_use]
pub fn repeats(rows: &[PageRow<'_>]) -> Vec<String> {
    let mut found: BTreeMap<&str, bool> = BTreeMap::new();
    for row in rows {
        for field in row.fields {
            let same = match &field.held {
                FieldValue::Nothing => continue,
                FieldValue::One(value) => value.trim() == row.title.trim(),
                FieldValue::Many(_) | FieldValue::AsIs(_) => false,
            };
            *found.entry(&field.name).or_insert(true) &= same;
        }
    }
    found.into_iter().filter(|(_, same)| *same).map(|(name, _)| name.to_owned()).collect()
}

/// A property as the pages of a collection use it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    /// The property. One that nobody described has its word where else the id is.
    pub property: Property,
    /// The kind that a person set, or that the values suggest.
    pub kind: FieldKind,
    /// The values to choose from, by the words of now, if there are some.
    pub values: Vec<String>,
    /// How many pages have a value that is not of this kind.
    pub unfit: usize,
}

/// The properties of these pages, first those that most pages have. A described one is there without any page too.
#[must_use]
pub fn seen(rows: &[PageRow<'_>], properties: &[Property]) -> Vec<Seen> {
    let used = || properties.iter().filter(|one| !one.removed);
    // Each with what the pages say, and with how many pages say it.
    let mut found: Vec<(Property, Vec<&FieldValue>, usize)> = Vec::new();
    let mut places: BTreeMap<&str, Option<usize>> = BTreeMap::new();
    for row in rows {
        let mut here = BTreeSet::new();
        for field in row.fields {
            let place = *places.entry(&field.name).or_insert_with(|| {
                let word = &field.name;
                let known =
                    used().find(|one| one.field == *word).or_else(|| used().find(|one| one.has(word)));
                if known.is_none() && properties.iter().any(|one| one.has(word)) {
                    return None;
                }
                let property = known.cloned().unwrap_or_else(|| Property::by_word(word));
                let at = found.iter().position(|(one, ..)| *one == property);
                Some(at.unwrap_or_else(|| {
                    found.push((property, Vec::new(), 0));
                    found.len() - 1
                }))
            });
            // A field of a removed property stays in its page and is shown no more.
            let Some(place) = place else { continue };
            found[place].1.push(&field.held);
            found[place].2 += usize::from(here.insert(place));
        }
    }
    found.sort_by_key(|(_, _, pages)| std::cmp::Reverse(*pages));
    for property in used().filter(|one| Property::word_in(&one.id).is_none()) {
        if !found.iter().any(|(one, ..)| one == property) {
            found.push((property.clone(), Vec::new(), 0));
        }
    }
    let seen = |(property, held, _): (Property, Vec<&FieldValue>, usize)| {
        let held: Vec<&FieldValue> = held.into_iter().filter(|held| !is_empty(held)).collect();
        let written: BTreeSet<&str> = held.iter().flat_map(|held| words(held)).collect();
        let kind = property.kind.unwrap_or_else(|| {
            if property.choices.is_empty() { guessed(&held, &written) } else { FieldKind::Choice }
        });
        let choices = property.choices.iter().filter(|one| !one.removed).map(|one| one.word.as_str());
        let mut values: Vec<&str> = choices.collect();
        let others: BTreeSet<&str> = written.iter().map(|word| shown(&property, word)).collect();
        values.extend(others.into_iter().filter(|word| property.choice(word).is_none_or(|one| one.removed)));
        let offered = match kind {
            FieldKind::Choice | FieldKind::Many | FieldKind::Status => true,
            FieldKind::Words => values.len() <= MOST_CHOICES,
            _ => false,
        };
        let values = values.into_iter().filter(|_| offered).map(str::to_owned).collect();
        let unfit = held.iter().filter(|held| !fits(&property, kind, held)).count();
        Seen { kind, values, unfit, property }
    };
    found.into_iter().map(seen).collect()
}

/// The word of now for a value of a page.
fn shown<'a>(property: &'a Property, word: &'a str) -> &'a str {
    property.choice(word).map_or(word, |choice| &choice.word)
}

/// Something that a view asks for and that nobody can answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gone {
    /// The property was removed.
    Property {
        /// Its id.
        id: String,
        /// What people called it, if it is still known.
        name: Option<String>,
    },
    /// The choice was removed.
    Choice {
        /// Its id.
        id: String,
        /// The id of its property.
        property: String,
        /// Its word, if it is still known.
        name: Option<String>,
    },
    /// Two properties have this id.
    Double {
        /// The id.
        id: String,
        /// What people call them.
        names: Vec<String>,
    },
}

/// What this view asks for and is gone.
#[must_use]
pub fn gone(view: &SavedView, properties: &[Property]) -> Vec<Gone> {
    let mut found = Vec::new();
    let mut add = |gone: Gone| {
        if !found.contains(&gone) {
            found.push(gone);
        }
    };
    let property = |id: &str| {
        let with_id: Vec<&Property> = properties.iter().filter(|one| one.id == id).collect();
        match with_id[..] {
            // A field that nobody described is at worst a field that no page has.
            _ if Property::word_in(id).is_some() => None,
            [] => Some(Gone::Property { id: id.into(), name: None }),
            [one] => one.removed.then(|| Gone::Property { id: id.into(), name: Some(one.called().into()) }),
            _ => {
                let names = with_id.iter().map(|one| one.called().to_owned()).collect();
                Some(Gone::Double { id: id.into(), names })
            }
        }
    };
    for ask in view.only.iter().flat_map(asks) {
        if let Some(gone) = property(&ask.property) {
            add(gone);
        } else if let Some(id) = &ask.choice {
            let of = properties.iter().find(|one| one.id == ask.property);
            let choice = of.and_then(|of| of.choices.iter().find(|one| one.id == *id));
            if choice.is_none_or(|choice| choice.removed) {
                let name = choice.map(|choice| choice.word.clone());
                add(Gone::Choice { id: id.clone(), property: ask.property.clone(), name });
            }
        }
    }
    view.by.iter().chain(view.sort.iter().filter_map(|one| one.property.as_ref())).for_each(|id| {
        property(id).into_iter().for_each(&mut add);
    });
    found
}

fn asks(condition: &Condition) -> Vec<&Ask> {
    match condition {
        Condition::All(inner) | Condition::Any(inner) => inner.iter().flat_map(asks).collect(),
        Condition::Not(inner) => asks(inner),
        Condition::One(ask) => vec![ask],
    }
}

/// The view without the questions that nobody can answer. Whoever shows it says so.
#[must_use]
pub fn without(view: &SavedView, gone: &[Gone]) -> SavedView {
    let is_gone = |id: &str| {
        gone.iter().any(|one| match one {
            Gone::Property { id: gone, .. } | Gone::Double { id: gone, .. } => gone == id,
            Gone::Choice { .. } => false,
        })
    };
    let is_asked = |ask: &Ask| {
        let choice = |one: &Gone| matches!(one, Gone::Choice { id, property, .. } if *property == ask.property && ask.choice.as_ref() == Some(id));
        !is_gone(&ask.property) && !gone.iter().any(choice)
    };
    let mut view = view.clone();
    view.only = view.only.and_then(|only| kept(only, &is_asked));
    view.by = view.by.filter(|id| !is_gone(id));
    view.sort.retain(|one| one.property.as_ref().is_none_or(|id| !is_gone(id)));
    view
}

/// The condition with these questions alone, or nothing if none is left.
fn kept(condition: Condition, is_asked: &impl Fn(&Ask) -> bool) -> Option<Condition> {
    let all = |inner: Vec<Condition>| {
        let inner: Vec<Condition> = inner.into_iter().filter_map(|one| kept(one, is_asked)).collect();
        Some(inner).filter(|inner| !inner.is_empty())
    };
    match condition {
        Condition::All(inner) => all(inner).map(Condition::All),
        Condition::Any(inner) => all(inner).map(Condition::Any),
        Condition::Not(inner) => kept(*inner, is_asked).map(|inner| Condition::Not(Box::new(inner))),
        Condition::One(ask) => is_asked(&ask).then_some(Condition::One(ask)),
    }
}

/// What a view shows.
#[derive(Clone, Debug, Default)]
pub struct Answer<'a> {
    /// The pages, in their groups.
    pub groups: Vec<Group<'a>>,
    /// The pages of which nobody can say whether they belong here, because two of their fields are one property and
    /// say different things.
    pub unclear: Vec<PageRow<'a>>,
}

/// The pages of a view, in their groups. Pages without the property that makes the groups stand together at the end.
/// `seen` comes from all pages of the collection, also if only some of them are asked.
///
/// # Errors
///
/// If something is gone that the view asks for. An empty table or a full one would both be a wrong answer.
pub fn answered<'a>(
    rows: &[PageRow<'a>],
    view: &SavedView,
    seen: &[Seen],
    properties: &[Property],
) -> Result<Answer<'a>, Vec<Gone>> {
    let gone = gone(view, properties);
    if !gone.is_empty() {
        return Err(gone);
    }
    let find = |id: &str| match Property::word_in(id) {
        Some(word) => seen.iter().find(|one| one.property.has(word)),
        None => seen.iter().find(|one| one.property.id == id),
    };
    let (mut found, mut unclear) = (Vec::new(), Vec::new());
    for row in rows {
        match view.only.as_ref().map_or(Some(true), |only| is_in(row, only, &find)) {
            Some(true) => found.push(*row),
            Some(false) => {}
            None => unclear.push(*row),
        }
    }
    let rows = sorted(found, view, &find);

    let is_calendar = view.layout == Layout::Calendar;
    let is_day =
        |by: &&str| find(by).is_some_and(|by| matches!(by.kind, FieldKind::Date | FieldKind::DateTime));
    let Some(by) = view.by.as_deref().filter(|by| !is_calendar || is_day(by)) else {
        return Ok(Answer { groups: vec![Group { name: None, rows }], unclear });
    };
    let by = find(by);
    // A value that every page lost through a condition keeps its group, so that a page can be moved there.
    let offered = by.filter(|_| !is_calendar).map(|by| by.values.as_slice()).unwrap_or_default();
    let mut groups: BTreeMap<&str, Vec<PageRow<'a>>> =
        offered.iter().map(|value| (value.as_str(), Vec::new())).collect();
    let mut without = Vec::new();
    for row in &rows {
        let values: BTreeSet<&str> =
            by.map(|by| all_values(row, by)).unwrap_or_default().into_iter().collect();
        if values.is_empty() {
            without.push(*row);
        }
        for value in values {
            groups.entry(value).or_default().push(*row);
        }
    }
    let mut groups: Vec<_> = groups.into_iter().collect();
    if let Some(by) = by {
        groups.sort_by(|(one, _), (two, _)| ordered(one, two, by));
    }
    let named = groups.into_iter().map(|(name, rows)| Group { name: Some(name.to_owned()), rows });
    Ok(Answer { groups: named.chain([Group { name: None, rows: without }]).collect(), unclear })
}

/// The pages in the order of the view.
fn sorted<'a, 's>(
    rows: Vec<PageRow<'a>>,
    view: &SavedView,
    find: &impl Fn(&str) -> Option<&'s Seen>,
) -> Vec<PageRow<'a>> {
    // Each part is worked out once for a page, with the place of a choice before its word.
    let keys = |row: &PageRow<'_>| {
        let key = |part: &Order| match &part.property {
            None => Some((0, row.title.to_lowercase())),
            Some(id) => {
                let seen = find(id)?;
                let first = *values(row.fields, seen)?.first()?;
                Some((place(first, seen), first.to_owned()))
            }
        };
        view.sort.iter().map(key).collect::<Vec<_>>()
    };
    let kinds: Vec<FieldKind> = view
        .sort
        .iter()
        .map(|part| part.property.as_deref().and_then(find).map_or(FieldKind::Words, |seen| seen.kind))
        .collect();
    let mut rows: Vec<_> = rows.into_iter().map(|row| (keys(&row), row)).collect();
    // Pages with one title stand the other way round too, as in the first format.
    if view.sort.last().is_some_and(|last| last.property.is_none() && last.down) {
        rows.reverse();
    }
    rows.sort_by(|(one, _), (two, _)| {
        let parts = view.sort.iter().enumerate().map(|(at, part)| match (&one[at], &two[at]) {
            (Some((place, one)), Some((other, two))) => {
                let order = place.cmp(other).then_with(|| compared(one, two, kinds[at]));
                if part.down { order.reverse() } else { order }
            }
            // Whatever the order is, nothing comes last.
            (one, two) => two.is_some().cmp(&one.is_some()),
        });
        parts.fold(Ordering::Equal, Ordering::then)
    });
    rows.into_iter().map(|(_, row)| row).collect()
}

/// Whether the page is in the view. `None` means that it depends on two fields that say different things.
pub(crate) fn is_in<'s>(
    row: &PageRow<'_>,
    only: &Condition,
    find: &impl Fn(&str) -> Option<&'s Seen>,
) -> Option<bool> {
    // One that decides alone makes it clear, whatever the others are.
    let decided = |inner: &[Condition], decides: bool| {
        let all: Vec<Option<bool>> = inner.iter().map(|one| is_in(row, one, find)).collect();
        if all.contains(&Some(decides)) {
            Some(decides)
        } else if all.contains(&None) {
            None
        } else {
            Some(!decides)
        }
    };
    match only {
        Condition::All(inner) => decided(inner, false),
        Condition::Any(inner) => decided(inner, true),
        Condition::Not(inner) => is_in(row, inner, find).map(|is_in| !is_in),
        Condition::One(ask) => {
            let Some(seen) = find(&ask.property) else {
                return Some(matches!(ask.test, Test::Missing | Test::Empty | Test::IsNot));
            };
            answers(row.fields, ask, seen)
        }
    }
}

/// Whether this holds for the fields of one page. `None` means that two fields say different things.
pub(crate) fn holds_on(fields: &[Field], property: &Property, test: Test, value: &str) -> Option<bool> {
    let kind = property.kind.unwrap_or(FieldKind::Words);
    let seen = Seen { kind, values: Vec::new(), unfit: 0, property: property.clone() };
    let ask = Ask { property: property.id.clone(), test, value: value.to_owned(), choice: None };
    answers(fields, &ask, &seen)
}

fn answers(fields: &[Field], ask: &Ask, seen: &Seen) -> Option<bool> {
    let said = said_of(&seen.property, fields);
    if ask.test == Test::Missing {
        return Some(said == Said::Missing);
    }
    let values = values(fields, seen)?;
    let choice = ask.choice.as_ref().and_then(|id| seen.property.choices.iter().find(|one| one.id == *id));
    let wanted = choice.map_or_else(|| shown(&seen.property, &ask.value), |choice| &choice.word);
    let any = |fits: fn(Ordering) -> bool| {
        values.iter().any(|value| comparable(value, wanted, seen.kind) && fits(ordered(value, wanted, seen)))
    };
    Some(match ask.test {
        Test::Is => any(Ordering::is_eq),
        Test::IsNot => !any(Ordering::is_eq),
        Test::Has => {
            let wanted = wanted.to_lowercase();
            values.iter().any(|value| value.to_lowercase().contains(&wanted))
        }
        Test::Filled => !values.is_empty(),
        Test::Empty | Test::Missing => values.is_empty(),
        Test::Unfit => matches!(said, Said::Held(held) if !fits(&seen.property, seen.kind, held)),
        Test::Over => any(Ordering::is_gt),
        Test::Under => any(Ordering::is_lt),
    })
}

/// What the page has there, by the words of now. `None` means that two fields say different things.
fn values<'a>(fields: &'a [Field], seen: &'a Seen) -> Option<Vec<&'a str>> {
    match said_of(&seen.property, fields) {
        Said::Missing | Said::Empty => Some(Vec::new()),
        Said::Held(held) => Some(words(held).into_iter().map(|word| shown(&seen.property, word)).collect()),
        Said::Both(_) => None,
    }
}

/// The same with the values of both fields, if there are two.
fn all_values<'a>(row: &PageRow<'a>, seen: &'a Seen) -> Vec<&'a str> {
    let Said::Both(fields) = said_of(&seen.property, row.fields) else {
        return values(row.fields, seen).unwrap_or_default();
    };
    let held = fields.into_iter().map(|field| &field.held).filter(|held| !is_empty(held));
    held.flat_map(words).map(|word| shown(&seen.property, word)).collect()
}

/// Choices stand in the order that a person gave them. All else is compared by its kind.
fn ordered(one: &str, two: &str, seen: &Seen) -> Ordering {
    place(one, seen).cmp(&place(two, seen)).then_with(|| compared(one, two, seen.kind))
}

/// Where a value stands among the choices. What is none of them stands behind.
fn place(word: &str, seen: &Seen) -> usize {
    let choices = &seen.property.choices;
    if choices.is_empty() {
        return 0;
    }
    let word = word.to_lowercase();
    choices.iter().position(|choice| choice.word.to_lowercase() == word).unwrap_or(choices.len())
}

impl std::fmt::Display for Gone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let removed = |what: &str, id: &str, name: &Option<String>| {
            let name = quoted(name.as_deref().unwrap_or(id));
            format!("this view asks for the {what} {name}, which was removed: choose another one in the view")
        };
        match self {
            Self::Property { id, name } => f.write_str(&removed("property", id, name)),
            Self::Choice { id, name, .. } => f.write_str(&removed("choice", id, name)),
            Self::Double { id, names } => {
                let names: Vec<String> = names.iter().map(|name| quoted(name)).collect();
                let (id, names) = (quoted(id), names.join(" and "));
                write!(
                    f,
                    "this view asks for {id}, and that is the id of {names}: give one of them another id"
                )
            }
        }
    }
}

fn guessed(held: &[&FieldValue], values: &BTreeSet<&str>) -> FieldKind {
    if held.iter().any(|held| matches!(held, FieldValue::Many(_))) {
        return FieldKind::Many;
    }
    if values.is_empty() || held.iter().any(|held| matches!(held, FieldValue::AsIs(_))) {
        return FieldKind::Words;
    }
    let all = |fits: fn(&str) -> bool| values.iter().all(|value| fits(value));
    let uses = held.iter().filter(|held| matches!(held, FieldValue::One(_))).count();
    if all(|value| matches!(value, "true" | "false")) {
        FieldKind::Check
    } else if all(is_day) {
        FieldKind::Date
    } else if all(|value| number(value).is_some()) {
        FieldKind::Number
    } else if all(|value| value.starts_with("[[") && value.ends_with("]]")) {
        FieldKind::Page
    } else if values.len() <= MOST_CHOICES && values.len() * 2 <= uses {
        FieldKind::Choice
    } else {
        FieldKind::Words
    }
}

/// The pages of a view, in their groups. Pages without the field that makes the groups stand together at the end.
#[must_use]
pub fn arranged<'a>(rows: &[PageRow<'a>], view: &View, columns: &[Column]) -> Vec<Group<'a>> {
    let column = |name: &str| columns.iter().find(|column| column.name == name);
    let kind = |name: &str| column(name).map_or(FieldKind::Words, |column| column.kind);
    let mut rows: Vec<PageRow<'a>> = rows
        .iter()
        .filter(|row| view.only.iter().all(|only| holds(row, only, kind(&only.field))))
        .copied()
        .collect();
    if let Some(sort) = &view.sort {
        let turned = |order: Ordering| if sort.down { order.reverse() } else { order };
        match &sort.field {
            None => rows.sort_by_cached_key(|row| row.title.to_lowercase()),
            Some(field) => {
                let kind = kind(field);
                rows.sort_by(|one, two| match (first(one, field), first(two, field)) {
                    (Some(one), Some(two)) => turned(compared(one, two, kind)),
                    // Whatever the order is, nothing comes last.
                    (one, two) => two.is_some().cmp(&one.is_some()),
                });
            }
        }
        if sort.field.is_none() && sort.down {
            rows.reverse();
        }
    }
    let is_calendar = view.layout == Layout::Calendar;
    let by = view.by.as_deref().filter(|by| !is_calendar || kind(by) == FieldKind::Date);
    let Some(by) = by else { return vec![Group { name: None, rows }] };
    // A value that every page lost through a condition keeps its group, so that a page can be moved there.
    let offered =
        column(by).filter(|_| !is_calendar).map(|column| column.values.as_slice()).unwrap_or_default();
    let mut groups: BTreeMap<&str, Vec<PageRow<'a>>> =
        offered.iter().map(|value| (value.as_str(), Vec::new())).collect();
    let mut without = Vec::new();
    for row in &rows {
        let values: BTreeSet<&str> = held(row, by).map(words).unwrap_or_default().into_iter().collect();
        if values.is_empty() {
            without.push(*row);
        }
        for value in values {
            groups.entry(value).or_default().push(*row);
        }
    }
    let kind = kind(by);
    let mut groups: Vec<_> = groups.into_iter().collect();
    groups.sort_by(|(one, _), (two, _)| compared(one, two, kind));
    let named = groups.into_iter().map(|(name, rows)| Group { name: Some(name.to_owned()), rows });
    named.chain([Group { name: None, rows: without }]).collect()
}

fn held<'a>(row: &PageRow<'a>, field: &str) -> Option<&'a FieldValue> {
    row.fields.iter().find(|one| one.name == field).map(|one| &one.held)
}

fn first<'a>(row: &PageRow<'a>, field: &str) -> Option<&'a str> {
    words(held(row, field)?).first().copied()
}

/// The values in a field. What we cannot read is one value, as it stands.
pub(crate) fn words(held: &FieldValue) -> Vec<&str> {
    match held {
        FieldValue::Nothing => Vec::new(),
        FieldValue::One(word) | FieldValue::AsIs(word) => vec![word],
        FieldValue::Many(words) => words.iter().map(String::as_str).collect(),
    }
}

fn holds(row: &PageRow<'_>, only: &Only, kind: FieldKind) -> bool {
    let values = held(row, &only.field).map(words).unwrap_or_default();
    let any = |fits: &dyn Fn(Ordering) -> bool| {
        values
            .iter()
            .any(|value| comparable(value, &only.value, kind) && fits(compared(value, &only.value, kind)))
    };
    match only.test {
        Test::Is => any(&Ordering::is_eq),
        Test::IsNot => !any(&Ordering::is_eq),
        Test::Has => {
            let wanted = only.value.to_lowercase();
            values.iter().any(|value| value.to_lowercase().contains(&wanted))
        }
        Test::Filled => !values.is_empty(),
        Test::Empty => values.is_empty(),
        Test::Missing => held(row, &only.field).is_none(),
        // The first format has no such question.
        Test::Unfit => false,
        Test::Over => any(&Ordering::is_gt),
        Test::Under => any(&Ordering::is_lt),
    }
}

/// Words are neither more nor less than a number.
fn comparable(one: &str, two: &str, kind: FieldKind) -> bool {
    kind != FieldKind::Number || number(one).is_some() == number(two).is_some()
}

pub(crate) fn compared(one: &str, two: &str, kind: FieldKind) -> Ordering {
    match (kind, number(one), number(two)) {
        (FieldKind::Number, Some(one), Some(two)) => one.total_cmp(&two),
        (FieldKind::Number, one, two) if one.is_some() != two.is_some() => two.is_some().cmp(&one.is_some()),
        _ => one.to_lowercase().cmp(&two.to_lowercase()),
    }
}

pub(crate) fn number(value: &str) -> Option<f64> {
    let plain = value.bytes().all(|sign| sign.is_ascii_digit() || matches!(sign, b'.' | b'-' | b'+'));
    // `-0` and `0` are one number.
    value.parse::<f64>().ok().filter(|_| plain).map(|number| number + 0.0)
}

/// Whether this begins with a day, such as `2026-02-06` or `2026-02-06 14:30`.
pub(crate) fn is_day(value: &str) -> bool {
    let bytes = value.as_bytes();
    let digits = |from: usize, to: usize| bytes[from..to].iter().all(u8::is_ascii_digit);
    let ends = bytes.len() == 10 || matches!(bytes.get(10), Some(b' ' | b'T'));
    ends && bytes.len() >= 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && digits(0, 4)
        && digits(5, 7)
        && digits(8, 10)
        && ("01"..="12").contains(&&value[5..7])
        && ("01"..="31").contains(&&value[8..10])
}

#[cfg(test)]
mod tests;
