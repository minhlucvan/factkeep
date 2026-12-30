//! From the files of kinds to what is stored.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    AddUp, Ask, Choice, Collection, Condition, FieldKind, FromPages, Key, KindCheck, KindRule, Means,
    PageKind, Pointer, Property, Sentence, Test, Then, Value, When, Whom,
};
use toml_edit::{Document, Item, TableLike, Value as Written};

use super::closed::{CLOSED, closed_sum, mark};
use super::writing::test_word;
use super::{FileProblem, KindFiles, all_whole, whole};
use crate::formula::formula_in_words;
use crate::page_kinds::word_for;
use crate::plain::short;

/// Every type of a value, in the order of the contract.
pub(super) const KINDS: [FieldKind; 11] = [
    FieldKind::Words,
    FieldKind::Number,
    FieldKind::Date,
    FieldKind::Check,
    FieldKind::Choice,
    FieldKind::Many,
    FieldKind::Page,
    FieldKind::Status,
    FieldKind::DateTime,
    FieldKind::Who,
    FieldKind::File,
];
/// Every meaning for programs, in the order of the contract.
pub(super) const MEANS: [Means; 6] =
    [Means::When, Means::Until, Means::Who, Means::Status, Means::Amount, Means::PartOf];
/// All that a condition can ask, in the order of the contract.
pub(super) const TESTS: [Test; 9] = [
    Test::Is,
    Test::IsNot,
    Test::Has,
    Test::Filled,
    Test::Empty,
    Test::Missing,
    Test::Unfit,
    Test::Over,
    Test::Under,
];

/// Where something wrong begins in the text, and what is wrong.
type Wrong = (Option<usize>, String);
type Read<T> = Result<T, Wrong>;

/// What a kind is by its two files. `stands` has all kinds as they are stored now, so that a property that is still there
/// keeps its id, and what no file says stays. `new_id` gives an id that was never used.
///
/// A formula that is new stays in the words of its file, and its property has no type yet: see
/// [`settled`](crate::settled). A kind without a file is not in the answer.
///
/// # Errors
///
/// Says the file and the line of the first thing that cannot be read, or that names what is not there.
pub fn read_kinds(
    files: &BTreeMap<Key, KindFiles>,
    stands: &BTreeMap<Key, Collection>,
    mut new_id: impl FnMut() -> String,
) -> Result<BTreeMap<Key, Collection>, FileProblem> {
    let nothing = Collection::default();
    let old_of = |key: &Key| stands.get(key).unwrap_or(&nothing);
    // First what each kind has, because others name it.
    let mut open = BTreeMap::new();
    for (key, both) in files {
        let text = both.kind.as_str();
        let wrong = |(at, why)| problem(key, KindFiles::KIND, text, at, why);
        let document = parsed(text).map_err(wrong)?;
        let read = properties(key, &document, old_of(key), &mut new_id).map_err(wrong)?;
        open.insert(key, (document, read));
    }
    let mut all = all_whole(stands);
    for (key, (_, read)) in &open {
        all.insert((*key).clone(), whole(key, read));
    }
    // Then what names something of a kind.
    let mut kinds = BTreeMap::new();
    for (key, (document, read)) in open {
        let (both, old) = (&files[key], old_of(key));
        let wrong = |(at, why)| problem(key, KindFiles::KIND, &both.kind, at, why);
        let properties = worked_out(key, &document, read, old, &all).map_err(wrong)?;
        let works = works(&document).map_err(wrong)?;
        let wrong = |(at, why)| problem(key, KindFiles::RULES, &both.rules, at, why);
        let rules = parsed(&both.rules).map_err(wrong)?;
        let (does, checks) = rules_of(key, &rules, old, &all, &mut new_id).map_err(wrong)?;
        let kind = PageKind { does, checks, works, at: old.kind.at, set: old.kind.set.clone() };
        kinds.insert(key.clone(), Collection { properties, kind, ..old.clone() });
    }
    Ok(kinds)
}

/// Where something stands in a file.
#[derive(Clone, Copy, Debug)]
pub(super) enum Place<'a> {
    /// In the file, and nobody knows where.
    Nowhere,
    /// A word above all parts.
    Top(&'a str),
    /// The property with this word, and a word in it. Without that word it is where the property begins.
    Property(&'a str, &'a str),
    /// The part with this name and number, from 0, and a word in it.
    Nth(&'a str, usize, &'a str),
}

/// Where that begins in the text. Nothing if it is not there.
pub(super) fn place_in(text: &str, place: &Place<'_>) -> Option<usize> {
    let document = parsed(text).ok()?;
    let (row, word) = match *place {
        Place::Nowhere => return None,
        Place::Top(word) => return root(&document).get(word).and_then(begins),
        Place::Property(wanted, word) => {
            let all = rows(&document, "property").ok()?;
            (all.into_iter().find(|row| field(*row).is_ok_and(|field| field == wanted))?, word)
        }
        Place::Nth(part, at, word) => (*rows(&document, part).ok()?.get(at)?, word),
    };
    row.get(word).and_then(begins).or(row.at)
}

/// A problem at this place in one of the files.
pub(super) fn problem_at(
    key: &Key,
    files: &KindFiles,
    file: &'static str,
    place: Place<'_>,
    why: String,
) -> FileProblem {
    let text = if file == KindFiles::KIND { &files.kind } else { &files.rules };
    problem(key, file, text, place_in(text, &place), why)
}

/// What people call the kind, if this file says it.
pub(super) fn title_in(text: &str) -> Option<String> {
    let document = parsed(text).ok()?;
    root(&document).text("title").ok()?.map(str::to_owned)
}

fn problem(key: &Key, file: &'static str, text: &str, at: Option<usize>, why: String) -> FileProblem {
    let before = at.map(|at| text.bytes().take(at).filter(|byte| *byte == b'\n').count());
    FileProblem { key: key.clone(), file, line: before.map(|before| before + 1), why }
}

fn parsed(text: &str) -> Read<Document<&str>> {
    Document::parse(text).map_err(|error| {
        (error.span().map(|span| span.start), format!("this is no TOML: {}", error.message()))
    })
}

// What stands in a file

/// A table of a file, with the place where it begins.
#[derive(Clone, Copy)]
struct Row<'a> {
    table: &'a dyn TableLike,
    at: Option<usize>,
}

fn begins(item: &Item) -> Option<usize> {
    item.span().map(|span| span.start)
}

impl<'a> Row<'a> {
    fn of(item: &'a Item) -> Option<Self> {
        item.as_table_like().map(|table| Self { table, at: begins(item) })
    }

    fn of_value(value: &'a Written) -> Option<Self> {
        let table = value.as_inline_table()?;
        Some(Self { table, at: value.span().map(|span| span.start) })
    }

    fn get(self, name: &str) -> Option<&'a Item> {
        self.table.get(name)
    }

    /// Refuses a word that means nothing here, so that nobody believes that a slip counts.
    fn knows(self, known: &[&str]) -> Read<()> {
        let other = self.table.iter().find(|(name, _)| !known.contains(name));
        other.map_or(Ok(()), |(name, item)| {
            Err((begins(item), format!("`{}` means nothing here: use {}", short(name), known.join(", "))))
        })
    }

    fn lacks<T>(self, why: &str) -> Read<T> {
        Err((self.at, why.into()))
    }

    fn text(self, name: &str) -> Read<Option<&'a str>> {
        let Some(item) = self.get(name) else { return Ok(None) };
        let help = || (begins(item), format!("`{name}` is a text: write it between \"quotes\""));
        item.as_str().map(Some).ok_or_else(help)
    }

    fn yes(self, name: &str, without: bool) -> Read<bool> {
        let Some(item) = self.get(name) else { return Ok(without) };
        item.as_bool().ok_or_else(|| (begins(item), format!("`{name}` is true or false")))
    }

    fn days(self, name: &str) -> Read<Option<u32>> {
        let Some(item) = self.get(name) else { return Ok(None) };
        let days = item.as_integer().and_then(|days| u32::try_from(days).ok());
        days.map(Some).ok_or_else(|| (begins(item), format!("`{name}` is a whole number of days, such as 3")))
    }

    fn list(self, name: &str) -> Read<Vec<&'a Written>> {
        let Some(item) = self.get(name) else { return Ok(Vec::new()) };
        let help = || (begins(item), format!("`{name}` is a list, such as [\"one\", \"two\"]"));
        item.as_array().map(|all| all.iter().collect()).ok_or_else(help)
    }

    fn texts(self, name: &str) -> Read<Vec<String>> {
        let text = |one: &Written| {
            let help = || (one.span().map(|span| span.start), format!("`{name}` is a list of texts"));
            one.as_str().map(str::to_owned).ok_or_else(help)
        };
        self.list(name)?.into_iter().map(text).collect()
    }

    fn inner(self, name: &str) -> Read<Option<Self>> {
        let Some(item) = self.get(name) else { return Ok(None) };
        let help = || (begins(item), format!("`{name}` has parts of its own: write them between {{ and }}"));
        Self::of(item).map(Some).ok_or_else(help)
    }

    /// The one of these that the word means.
    fn one_of<T: Copy>(self, name: &str, all: &[T], word: impl Fn(T) -> &'static str) -> Read<Option<T>> {
        let Some(text) = self.text(name)? else { return Ok(None) };
        all.iter().copied().find(|one| word(*one) == text).map(Some).ok_or_else(|| {
            let known: Vec<&str> = all.iter().map(|one| word(*one)).collect();
            let why = format!("`{name}` cannot be `{}`: use {}", short(text), known.join(", "));
            (self.get(name).and_then(begins), why)
        })
    }

    fn key(self, name: &str) -> Read<Option<Key>> {
        let Some(text) = self.text(name)? else { return Ok(None) };
        let help = |error| (self.get(name).and_then(begins), format!("`{name}` is no address: {error}"));
        Key::parse(text).map(Some).map_err(help)
    }

    /// The same, or that it is closed to whoever got the file.
    fn seen_key(self, name: &str) -> Read<Option<Key>> {
        if self.text(name)? == Some(CLOSED) { Ok(Some(mark())) } else { self.key(name) }
    }

    fn number(self, name: &str) -> Read<Option<Value>> {
        let Some(item) = self.get(name) else { return Ok(None) };
        let of_float = |float: f64| Some(Value::from(float)).filter(Value::is_number);
        // What is too large for TOML stands as a text.
        let of_text = |text: &str| text.parse::<u64>().ok().map(Value::from);
        let number = item
            .as_integer()
            .map(Value::from)
            .or_else(|| item.as_float().and_then(of_float))
            .or_else(|| item.as_str().and_then(of_text));
        number.map(Some).ok_or_else(|| (begins(item), format!("`{name}` is a number, such as 2.5")))
    }

    /// What something is compared with. A number and a yes can stand there without quotes.
    fn compared(self) -> Read<String> {
        let Some(item) = self.get("value") else { return Ok(String::new()) };
        let text = item
            .as_str()
            .map(str::to_owned)
            .or_else(|| item.as_integer().map(|number| number.to_string()))
            .or_else(|| item.as_float().map(|number| number.to_string()))
            .or_else(|| item.as_bool().map(|yes| yes.to_string()));
        text.ok_or_else(|| (begins(item), "`value` is a text, such as \"100\"".into()))
    }
}

/// The parts of a file with this name, each below a line such as `[[property]]`.
fn rows<'a>(document: &'a Document<&str>, name: &str) -> Read<Vec<Row<'a>>> {
    let Some(item) = document.as_table().get(name) else { return Ok(Vec::new()) };
    let help = || (begins(item), format!("write each one below a line of its own: [[{name}]]"));
    let all = item.as_array_of_tables().ok_or_else(help)?;
    Ok(all.iter().map(|table| Row { table, at: table.span().map(|span| span.start) }).collect())
}

fn root<'a>(document: &'a Document<&str>) -> Row<'a> {
    Row { table: document.as_table(), at: Some(0) }
}

// Which of the old ones is meant

/// For each word with its older words the place of what it was before: the one with this word, or the one whose word is an
/// older one now, or one that was taken off and comes back.
fn paired<T>(now: &[(&str, &[String])], old: &[T], said: impl Fn(&T) -> (&str, bool)) -> Vec<Option<usize>> {
    let mut found: Vec<Option<usize>> = vec![None; now.len()];
    let mut used = BTreeSet::new();
    // Whether its older words are asked, and whether it is looked for among those that were taken off.
    for (by_older, is_removed) in [(false, false), (true, false), (false, true)] {
        for ((word, was), place) in now.iter().zip(&mut found).filter(|(_, place)| place.is_none()) {
            *place = old.iter().enumerate().position(|(at, other)| {
                let (said, removed) = said(other);
                let is_it = if by_older { was.iter().any(|was| was == said) } else { *word == said };
                is_it && removed == is_removed && !used.contains(&at)
            });
            used.extend(*place);
        }
    }
    found
}

/// These with what is no longer among them, which stays as removed at the place that it had.
fn with_gone<T: Clone>(mut now: Vec<T>, old: &[T], id: impl Fn(&T) -> &str, gone: impl Fn(T) -> T) -> Vec<T> {
    let mut before: Option<&T> = None;
    for one in old {
        if !now.iter().any(|other| id(other) == id(one)) {
            let after = before.and_then(|before| now.iter().position(|other| id(other) == id(before)));
            now.insert(after.map_or(0, |at| at + 1), gone(one.clone()));
        }
        before = Some(one);
    }
    now
}

fn no_twice<'a>(words: impl Iterator<Item = (&'a str, Option<usize>)>) -> Read<()> {
    let mut seen = BTreeSet::new();
    for (word, at) in words {
        if !seen.insert(word) {
            return Err((at, format!("`{}` is there twice: give one of them another word", short(word))));
        }
    }
    Ok(())
}

// kind.toml

const PROPERTY: [&str; 15] = [
    "name",
    "field",
    "was",
    "type",
    "choices",
    "other_side",
    "means",
    "to",
    "unit",
    "min",
    "max",
    "only_one",
    "needed",
    "formula",
    "from",
];

/// What the pages of a kind have, without what names something of a kind.
fn properties(
    key: &Key,
    document: &Document<&str>,
    old: &Collection,
    new_id: &mut impl FnMut() -> String,
) -> Read<Vec<Property>> {
    root(document).knows(&["title", "works", "property"])?;
    root(document).text("title")?;
    let rows = rows(document, "property")?;
    let mut words = Vec::new();
    for row in &rows {
        row.knows(&PROPERTY)?;
        words.push((field(*row)?, row.texts("was")?));
    }
    let at = |row: &Row<'_>| row.get("field").and_then(begins).or(row.at);
    no_twice(words.iter().zip(&rows).map(|((field, _), row)| (field.as_str(), at(row))))?;
    let named: Vec<(&str, &[String])> = words.iter().map(|(field, was)| (field.as_str(), &was[..])).collect();
    let before = paired(&named, &old.properties, |one| (&one.field, one.removed));
    // What comes with Factkeep keeps its id when somebody writes over it.
    let standard = whole(key, &[]);
    let mut all = Vec::new();
    for ((row, (field, was)), before) in rows.iter().zip(words).zip(before) {
        let before = before.map(|at| &old.properties[at]);
        let id = before.or_else(|| standard.iter().find(|one| one.field == field)).map(|one| one.id.clone());
        let id = id.unwrap_or_else(&mut *new_id);
        all.push(property(*row, id, field, was, before, new_id)?);
    }
    Ok(with_gone(all, &old.properties, |one| &one.id, |one| Property { removed: true, ..one }))
}

fn field(row: Row<'_>) -> Read<String> {
    match (row.text("field")?, row.text("name")?) {
        (Some(field), _) => Ok(field.to_owned()),
        (None, Some(name)) => Ok(word_for(name, |_| false)),
        (None, None) => row.lacks("this has neither a `name` nor a `field`: say what people call it"),
    }
}

fn property(
    row: Row<'_>,
    id: String,
    field: String,
    was: Vec<String>,
    old: Option<&Property>,
    new_id: &mut impl FnMut() -> String,
) -> Read<Property> {
    let nothing = Property::default();
    let before = old.unwrap_or(&nothing);
    let is_worked_out = row.get("formula").is_some() || row.get("from").is_some();
    let kind = row.one_of("type", &KINDS, FieldKind::word)?;
    if is_worked_out && kind.is_some() {
        let why = "this is worked out, so nobody says its type: take `type` out";
        return Err((row.get("type").and_then(begins), why.into()));
    }
    let number = |name: &str| -> Read<_> {
        Ok(row
            .number(name)?
            .and_then(|number| if let Value::Number(one) = number { Some(one) } else { None }))
    };
    let (name, to) = (row.text("name")?, row.seen_key("to")?);
    Ok(Property {
        id,
        // A name that is only the word says nothing, unless it stood there.
        name: name.filter(|name| *name != field || before.name.as_deref() == Some(*name)).map(str::to_owned),
        field,
        was,
        kind,
        choices: choices(row, &before.choices, new_id)?,
        other_side: row.text("other_side")?.map(str::to_owned),
        means: row.one_of("means", &MEANS, Means::word)?,
        to: to.map(|key| pointer(key, before.to.as_ref())),
        unit: row.text("unit")?.map(str::to_owned),
        min: number("min")?,
        max: number("max")?,
        only_one: row.yes("only_one", false)?,
        needed: row.yes("needed", false)?,
        formula: row.text("formula")?.map(str::to_owned),
        from: None,
        removed: false,
    })
}

/// A pointer to this address. If it is still the one from before, it goes on naming the same item.
fn pointer(key: Key, before: Option<&Pointer>) -> Pointer {
    before.filter(|before| before.key == key).cloned().unwrap_or(Pointer { id: None, key })
}

fn choices(row: Row<'_>, old: &[Choice], new_id: &mut impl FnMut() -> String) -> Read<Vec<Choice>> {
    let mut words = Vec::new();
    let mut places = Vec::new();
    for value in row.list("choices")? {
        let at = value.span().map(|span| span.start);
        let help = || (at, "a choice is a text, or { word = \"New\", was = [\"Old\"] }".to_owned());
        let (word, was) = match value.as_str() {
            Some(word) => (word.to_owned(), Vec::new()),
            None => {
                let inner = Row::of_value(value).ok_or_else(help)?;
                inner.knows(&["word", "was"])?;
                (inner.text("word")?.ok_or_else(help)?.to_owned(), inner.texts("was")?)
            }
        };
        words.push((word, was));
        places.push(at);
    }
    no_twice(words.iter().zip(&places).map(|((word, _), at)| (word.as_str(), *at)))?;
    let named: Vec<(&str, &[String])> = words.iter().map(|(word, was)| (word.as_str(), &was[..])).collect();
    let before = paired(&named, old, |one| (&one.word, one.removed));
    let mut all = Vec::new();
    for ((word, was), before) in words.into_iter().zip(before) {
        let id = before.map_or_else(&mut *new_id, |at| old[at].id.clone());
        all.push(Choice { id, word, was, removed: false });
    }
    Ok(with_gone(all, old, |one| &one.id, |one| Choice { removed: true, ..one }))
}

fn works(document: &Document<&str>) -> Read<Vec<Key>> {
    let key = |one: &Written| {
        let at = one.span().map(|span| span.start);
        let text = one.as_str().ok_or_else(|| (at, "`works` is a list of texts".to_owned()))?;
        if text == CLOSED {
            return Ok(mark());
        }
        Key::parse(text).map_err(|error| (at, format!("`works` has no address there: {error}")))
    };
    root(document).list("works")?.into_iter().map(key).collect()
}

/// The same with the formulas and the sums.
fn worked_out(
    key: &Key,
    document: &Document<&str>,
    mut read: Vec<Property>,
    old: &Collection,
    all: &BTreeMap<Key, Vec<Property>>,
) -> Read<Vec<Property>> {
    let (before, now) = (whole(key, &old.properties), whole(key, &read));
    let rows = rows(document, "property")?;
    for row in rows {
        let field = field(row)?;
        let Some(at) = read.iter().position(|one| !one.removed && one.field == field) else { continue };
        let was = old.properties.iter().find(|one| one.id == read[at].id);
        let from = if row.get("from").and_then(Item::as_str) == Some(CLOSED) {
            Some(closed_sum())
        } else {
            let before = was.and_then(|one| one.from.as_ref());
            row.inner("from")?.map(|from| from_pages(from, before, all)).transpose()?
        };
        let one = &mut read[at];
        one.from = from;
        if let Some(text) = one.formula.take() {
            let stored = was.and_then(|one| one.formula.as_deref());
            one.formula = Some(stored_formula(text, stored, &before, &now));
        }
        // What nobody changed is settled already.
        let is_same = |was: &&Property| (&was.formula, &was.from) == (&one.formula, &one.from);
        if one.is_worked_out() {
            one.kind = was.filter(is_same).and_then(|was| was.kind);
        }
    }
    Ok(read)
}

/// The formula as it is stored, if the words of a file still say it. A new one stays in these words.
fn stored_formula(text: String, stored: Option<&str>, before: &[Property], now: &[Property]) -> String {
    let Some(stored) = stored else { return text };
    let is_live = |one: &&Property| !one.removed;
    // If one has the old name of another, the old words mean something else now.
    let changed_places = || {
        now.iter().filter(is_live).any(|one| {
            before.iter().filter(is_live).any(|other| other.id != one.id && other.called() == one.called())
        })
    };
    if text == formula_in_words(stored, now)
        || (text == formula_in_words(stored, before) && !changed_places())
    {
        return stored.to_owned();
    }
    text
}

fn from_pages(row: Row<'_>, old: Option<&FromPages>, all: &BTreeMap<Key, Vec<Property>>) -> Read<FromPages> {
    row.knows(&["kind", "through", "how", "field", "only"])?;
    let Some(kind) = row.key("kind")? else {
        return row.lacks("this does not say of which `kind` the pages are, such as \"types/batch\"");
    };
    let there = all.get(&kind);
    let has = there.map(Vec::as_slice).unwrap_or_default();
    let find = |name: &str| -> Read<Option<String>> {
        let Some(word) = row.text(name)? else { return Ok(None) };
        let at = row.get(name).and_then(begins);
        if there.is_none() && in_braces(word).is_none() {
            let place = row.get("kind").and_then(begins);
            return Err((place, format!("there is no kind `{kind}`: look for its folder")));
        }
        id_of(word, has).map(Some).map_err(|why| (at, why))
    };
    let how = [AddUp::Count, AddUp::Sum, AddUp::Average, AddUp::Smallest, AddUp::Largest];
    let Some(how) = row.one_of("how", &how, AddUp::word)? else {
        return row.lacks("this does not say `how` the values become one, such as \"sum\"");
    };
    let Some(through) = find("through")? else {
        return row.lacks("this does not say `through` which property those pages lead here");
    };
    let field = find("field")?;
    let only = row.inner("only")?.map(|only| condition(only, has));
    let kind = pointer(kind, old.map(|old| &old.kind));
    Ok(FromPages { kind, through, how, field, only: only.transpose()? })
}

fn condition(row: Row<'_>, properties: &[Property]) -> Read<Condition> {
    let several = |name: &str| -> Read<Vec<Condition>> {
        row.knows(&[name])?;
        let one = |value: &'_ Written| {
            let help = || (value.span().map(|span| span.start), format!("`{name}` is a list of conditions"));
            Row::of_value(value).ok_or_else(help).and_then(|row| condition(row, properties))
        };
        row.list(name)?.into_iter().map(one).collect()
    };
    if row.get("all").is_some() {
        return several("all").map(Condition::All);
    }
    if row.get("any").is_some() {
        return several("any").map(Condition::Any);
    }
    if let Some(inner) = row.inner("not")? {
        row.knows(&["not"])?;
        return Ok(Condition::Not(Box::new(condition(inner, properties)?)));
    }
    row.knows(&["property", "test", "value", "choice"])?;
    let property = property_in(row, properties)?;
    let Some(test) = row.one_of("test", &TESTS, test_word)? else {
        return row.lacks("this does not say what must hold: add a `test`, such as \"is\"");
    };
    let choice = row.text("choice")?.map(|word| {
        let named = properties.iter().find(|one| one.id == property);
        let live = || named.iter().flat_map(|one| &one.choices).filter(|one| !one.removed);
        let found = live().find(|one| one.word == word);
        let found = found.or_else(|| live().find(|one| one.was.iter().any(|was| was == word)));
        let known: Vec<&str> = live().map(|one| one.word.as_str()).collect();
        let help = || {
            let why = format!("there is no choice “{}”. There is: {}", short(word), short(&known.join(", ")));
            (row.get("choice").and_then(begins), why)
        };
        in_braces(word).map(str::to_owned).or_else(|| found.map(|one| one.id.clone())).ok_or_else(help)
    });
    Ok(Condition::One(Ask { property, test, value: row.compared()?, choice: choice.transpose()? }))
}

// Names of properties

/// The id in a word such as `{p-1}`, which names what has no word of its own any more.
fn in_braces(word: &str) -> Option<&str> {
    word.strip_prefix('{')?.strip_suffix('}')
}

fn id_of(word: &str, properties: &[Property]) -> Result<String, String> {
    if let Some(id) = in_braces(word) {
        return Ok(id.to_owned());
    }
    let live = || properties.iter().filter(|one| !one.removed);
    let found = live().find(|one| one.field == word).or_else(|| live().find(|one| one.has(word)));
    let found = found.or_else(|| live().find(|one| one.called() == word));
    found.map(|one| one.id.clone()).ok_or_else(|| {
        let known: Vec<&str> = live().map(|one| one.field.as_str()).collect();
        let known = if known.is_empty() { "nothing yet".into() } else { short(&known.join(", ")) };
        format!("nothing there has the word `{}` in its pages. There is: {known}", short(word))
    })
}

fn property_in(row: Row<'_>, properties: &[Property]) -> Read<String> {
    let Some(word) = row.text("property")? else {
        return row.lacks("this does not say which `property` it is about");
    };
    id_of(word, properties).map_err(|why| (row.get("property").and_then(begins), why))
}

// rules.toml

/// The sentences and the checks.
fn rules_of(
    key: &Key,
    document: &Document<&str>,
    old: &Collection,
    all: &BTreeMap<Key, Vec<Property>>,
    new_id: &mut impl FnMut() -> String,
) -> Read<(Vec<Sentence>, Vec<KindCheck>)> {
    root(document).knows(&["rule", "check"])?;
    let now = all.get(key).map(Vec::as_slice).unwrap_or_default();
    let mut does = Vec::new();
    for row in rows(document, "rule")? {
        row.knows(&["says", "on", "when", "then"])?;
        let rule = match (row.inner("when")?, row.inner("then")?) {
            (Some(when), Some(then)) => {
                Some(KindRule { when: when_of(when, now)?, then: then_of(then, now)? })
            }
            (None, None) => None,
            (Some(_), None) => return row.lacks("this says `when` and not what happens: add `then`"),
            (None, Some(_)) => return row.lacks("this says what happens and not `when`: add it"),
        };
        does.push(Sentence { id: String::new(), words: says(row)?, on: row.yes("on", true)?, rule });
    }
    let same: [Same<'_, Sentence>; 3] = [
        &|one, other| (&one.words, one.on, &one.rule) == (&other.words, other.on, &other.rule),
        &|one, other| one.words == other.words,
        // A note says nothing for programs, so two of them are not the same because of that.
        &|one, other| one.rule.is_some() && one.rule == other.rule,
    ];
    let ids = ids_of(&does, &old.kind.does, &same, |one| &one.id, new_id);
    does.iter_mut().zip(ids).for_each(|(one, id)| one.id = id);

    let before = whole(key, &old.properties);
    let mut checks = Vec::new();
    for row in rows(document, "check")? {
        row.knows(&["says", "holds"])?;
        let Some(holds) = row.text("holds")? else {
            return row.lacks("this does not say what must hold: add `holds`, such as \"Ends > Begins\"");
        };
        checks.push(KindCheck { id: String::new(), words: says(row)?, holds: holds.to_owned() });
    }
    let is_said = |one: &KindCheck, other: &KindCheck| {
        stored_formula(one.holds.clone(), Some(&other.holds), &before, now) == other.holds
    };
    let same: [Same<'_, KindCheck>; 3] = [
        &|one, other| one.words == other.words && is_said(one, other),
        &|one, other| one.words == other.words,
        &is_said,
    ];
    let ids = ids_of(&checks, &old.kind.checks, &same, |one| &one.id, new_id);
    for (one, id) in checks.iter_mut().zip(ids) {
        let stored = old.kind.checks.iter().find(|other| other.id == id).map(|other| other.holds.as_str());
        one.holds = stored_formula(std::mem::take(&mut one.holds), stored, &before, now);
        one.id = id;
    }
    Ok((does, checks))
}

/// Whether two of them are the same one in some way.
type Same<'a, T> = &'a dyn Fn(&T, &T) -> bool;

/// The id of each one: that of the first from before that is the same in one of these ways, the best way first. No id goes
/// to two.
fn ids_of<T>(
    now: &[T],
    old: &[T],
    same: &[Same<'_, T>],
    id: impl Fn(&T) -> &str,
    new_id: &mut impl FnMut() -> String,
) -> Vec<String> {
    let mut found: Vec<Option<usize>> = vec![None; now.len()];
    let mut used = BTreeSet::new();
    for is_same in same {
        for (one, place) in now.iter().zip(&mut found).filter(|(_, place)| place.is_none()) {
            *place =
                old.iter().enumerate().position(|(at, other)| !used.contains(&at) && is_same(one, other));
            used.extend(*place);
        }
    }
    found.into_iter().map(|at| at.map_or_else(&mut *new_id, |at| id(&old[at]).to_owned())).collect()
}

fn says(row: Row<'_>) -> Read<String> {
    match row.text("says")? {
        Some(words) => Ok(words.to_owned()),
        None => row.lacks("this has no sentence for people: add `says`"),
    }
}

fn when_of(row: Row<'_>, properties: &[Property]) -> Read<When> {
    let waits = ["becomes", "changes", "days_before", "approved", "quiet_days"];
    let mut said = waits.into_iter().filter(|name| row.get(name).is_some());
    let (Some(first), None) = (said.next(), said.next()) else {
        row.knows(&["property", "value", "becomes", "changes", "days_before", "approved", "quiet_days"])?;
        return row.lacks(&format!("say exactly one thing that it waits for: {}", waits.join(", ")));
    };
    let is_said = |name: &str| -> Read<()> {
        let help = || (row.get(name).and_then(begins), format!("`{name}` can only be true"));
        row.yes(name, true)?.then_some(()).ok_or_else(help)
    };
    Ok(match first {
        "becomes" => {
            row.knows(&["property", "becomes", "value"])?;
            let property = property_in(row, properties)?;
            let test = row.one_of("becomes", &TESTS, test_word)?.unwrap_or(Test::Filled);
            When::Becomes { property, test, value: row.compared()? }
        }
        "changes" => {
            row.knows(&["property", "changes"])?;
            is_said("changes")?;
            When::Changes { property: property_in(row, properties)? }
        }
        "days_before" => {
            row.knows(&["property", "days_before"])?;
            let days = row.days("days_before")?.unwrap_or_default();
            When::Before { property: property_in(row, properties)?, days }
        }
        "approved" => {
            row.knows(&["approved"])?;
            is_said("approved")?;
            When::Approved
        }
        _ => {
            row.knows(&["quiet_days"])?;
            When::Quiet { days: row.days("quiet_days")?.unwrap_or_default() }
        }
    })
}

fn then_of(row: Row<'_>, properties: &[Property]) -> Read<Then> {
    row.knows(&["task", "tell", "for"])?;
    let whom = match row.get("for") {
        None => None,
        Some(item) if item.as_str().is_some() => row.seen_key("for")?.map(Whom::Is),
        Some(item) => {
            let help = "`for` is somebody, such as \"people/ana\", or { property = \"owner\" }";
            let inner = Row::of(item).ok_or_else(|| (begins(item), help.to_owned()))?;
            inner.knows(&["property"])?;
            Some(Whom::Property(property_in(inner, properties)?))
        }
    };
    match (row.text("task")?, row.text("tell")?, whom) {
        (Some(words), None, whom) => Ok(Then::Task { words: words.to_owned(), whom }),
        (None, Some(words), Some(whom)) => Ok(Then::Tell { words: words.to_owned(), whom }),
        (None, Some(_), None) => row.lacks("this does not say whom it tells: add `for`"),
        _ => row.lacks("say exactly one thing that it does: `task` or `tell`"),
    }
}
