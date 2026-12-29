//! The properties of a page: the fields of its front matter, read one by one, and written without moving anything else.

use std::fmt;
use std::ops::Range;

use crate::editing::front;

mod properties;

pub(crate) use properties::is_empty;
pub use properties::{Said, fits, is_same_value, said_of};

/// What a field holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldValue {
    /// Nothing stands there.
    Nothing,
    /// One line of words, also a number or a date.
    One(String),
    /// Several of them.
    Many(Vec<String>),
    /// Something that we show as it is and never write.
    AsIs(String),
}

/// A field, with its name as it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// The name.
    pub name: String,
    /// What it holds.
    pub held: FieldValue,
}

/// Why a field was not changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unwritten {
    /// What stands there is more than we can write again.
    AsIs(String),
    /// The top of the page is not a list of fields.
    NoFields,
    /// The name or the value cannot stand in a field.
    Unsayable(&'static str),
}

impl fmt::Display for Unwritten {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AsIs(name) => {
                write!(f, "the field `{name}` is written in a way that only its text can change: change it in the page")
            }
            Self::NoFields => f.write_str(
                "the top of this page is no plain list of fields, so none can be added: change the text of the page",
            ),
            Self::Unsayable(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for Unwritten {}

/// The fields of a page, in their order.
#[must_use]
pub fn fields(text: &str) -> Vec<Field> {
    read(text).map(|front| front.found.into_iter().map(|found| found.field).collect()).unwrap_or_default()
}

/// The lines of the front matter that [`fields`] does not tell in full, as they are written: a line that is no field, a
/// comment, and a value with a note behind it.
#[must_use]
pub fn beside_fields(text: &str) -> Vec<String> {
    read(text).map(|front| front.beside).unwrap_or_default()
}

/// One field that two versions of a page do not both have as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldChange {
    /// Its name.
    pub name: String,
    /// What it held. Nothing, if it was empty or not there.
    pub was: FieldValue,
    /// What it holds. Nothing, if it is empty or gone.
    pub now: FieldValue,
}

/// The fields that changed, and whether they say all that changed above the text. They do not if a comment, the order
/// or a line that is no field changed, or how a value is written.
#[must_use]
pub fn field_changes(old: &str, new: &str) -> (Vec<FieldChange>, bool) {
    let (before, after) = (Top::of(old), Top::of(new));
    // Two fields can have one name, so each is known by its name and which of them it is.
    let mut names: Vec<(&str, usize)> = after.names();
    names.extend(before.names().into_iter().filter(|name| !after.names().contains(name)));
    let mut changes = Vec::new();
    let mut told = Vec::new();
    let mut is_all = true;
    for name in names {
        let (was, now) = (before.found(name), after.found(name));
        let held =
            |found: Option<&Found>| found.map_or(FieldValue::Nothing, |found| found.field.held.clone());
        let (from, to) = (held(was), held(now));
        // One that came or went without a value is told too.
        if from == to && was.is_some() == now.is_some() {
            continue;
        }
        // A note behind the value is no part of it.
        let note = |text: &str, found: Option<&Found>| {
            found.map(|found| text[found.value.end..found.whole.end].trim().to_owned()).unwrap_or_default()
        };
        is_all &= note(old, was) == note(new, now);
        told.push(name);
        changes.push(FieldChange { name: name.0.to_owned(), was: from, now: to });
    }
    let order = |one: &Top<'_>, other: &Top<'_>| -> Vec<(String, usize)> {
        let both = one.names().into_iter().filter(|name| other.found(*name).is_some());
        both.map(|(name, at)| (name.to_owned(), at)).collect()
    };
    is_all &=
        order(&before, &after) == order(&after, &before) && before.without(&told) == after.without(&told);
    (changes, is_all)
}

/// What stands above a text, to compare it with another.
struct Top<'a> {
    text: &'a str,
    front: Option<Front>,
}

impl<'a> Top<'a> {
    fn of(text: &'a str) -> Self {
        Self { text, front: read(text) }
    }

    fn all(&self) -> &[Found] {
        self.front.as_ref().map_or(&[], |front| &front.found)
    }

    fn names(&self) -> Vec<(&str, usize)> {
        let all = self.all();
        let before = |at: usize, name: &str| all[..at].iter().filter(|one| one.field.name == name).count();
        all.iter().enumerate().map(|(at, one)| (&*one.field.name, before(at, &one.field.name))).collect()
    }

    fn found(&self, (name, at): (&str, usize)) -> Option<&Found> {
        self.all().iter().filter(|one| one.field.name == name).nth(at)
    }

    /// Its lines without those of some fields. How lines end says nothing.
    fn without(&self, told: &[(&str, usize)]) -> String {
        let (Some(front), Some(range)) = (&self.front, front(self.text)) else { return String::new() };
        let mut at = range.start + self.text[range].find('\n').map_or(0, |end| end + 1);
        let mut left = String::new();
        for (name, found) in self.names().into_iter().zip(&front.found) {
            if told.contains(&name) {
                left.push_str(&self.text[at..found.whole.start]);
                at = found.whole.end;
            }
        }
        left.push_str(&self.text[at..front.end]);
        left.replace("\r\n", "\n")
    }
}

/// The text of the page with another value in one field. Every other byte stays.
///
/// # Errors
///
/// If the field cannot be written without guessing.
pub fn with_field(text: &str, name: &str, held: &FieldValue) -> Result<String, Unwritten> {
    let words = match held {
        FieldValue::AsIs(_) => {
            return Err(Unwritten::Unsayable("only the text of the page can say this: change it there"));
        }
        FieldValue::Nothing => &[][..],
        FieldValue::One(word) => std::slice::from_ref(word),
        FieldValue::Many(words) => words,
    };
    if words.iter().flat_map(|word| word.chars()).any(breaks) {
        return Err(Unwritten::Unsayable("a field has one line: leave out the new lines"));
    }
    let front = read(text);
    let known: Vec<&Found> =
        front.iter().flat_map(|front| &front.found).filter(|found| found.field.name == name).collect();
    let new = match (known[..].split_first(), &front) {
        (Some((found, [])), _) if found.field.held == *held => return Ok(text.to_owned()),
        (Some((found, [])), _) if !matches!(found.field.held, FieldValue::AsIs(_)) => {
            let (from, to) = (&text[..found.colon], &text[found.value.end..]);
            let gap = &text[found.colon..found.value.start];
            match held {
                FieldValue::Nothing => format!("{from}{to}"),
                FieldValue::Many(words) if !words.is_empty() && matches!(found.style, Style::Block(_)) => {
                    let Style::Block(before) = &found.style else { return Err(Unwritten::AsIs(name.into())) };
                    let line =
                        |word: &String| format!("{}{before}{}", eol(text), said(word, &Style::Plain, false));
                    format!("{from}{}{to}", words.iter().map(line).collect::<String>())
                }
                _ => {
                    let gap = if gap.is_empty() { " " } else { gap };
                    format!("{from}{gap}{}{to}", value(held, &found.style))
                }
            }
        }
        (Some(_), _) => return Err(Unwritten::AsIs(name.into())),
        (None, _) if *held == FieldValue::Nothing => return Ok(text.to_owned()),
        (None, _) if !is_plain(name) => {
            return Err(Unwritten::Unsayable(
                "this cannot be the name of a field: use letters, digits and spaces",
            ));
        }
        (None, Some(front)) if front.odd => return Err(Unwritten::NoFields),
        (None, front) => {
            let (line, eol) = (format!("{name}: {}", value(held, &Style::Plain)), eol(text));
            if let Some(front) = front {
                format!("{}{line}{eol}{}", &text[..front.end], &text[front.end..])
            } else {
                let start = if text.starts_with('\u{feff}') { '\u{feff}'.len_utf8() } else { 0 };
                format!("{}---{eol}{line}{eol}---{eol}{eol}{}", &text[..start], &text[start..])
            }
        }
    };
    // Whatever was overlooked above, nothing is written that says something else.
    let (mut before, after) = (fields(text), fields(&new));
    match before.iter_mut().find(|field| field.name == name) {
        Some(field) => field.held = held.clone(),
        None => before.push(Field { name: name.into(), held: held.clone() }),
    }
    if before == after { Ok(new) } else { Err(Unwritten::AsIs(name.into())) }
}

/// The text with some fields exactly as another version of the page says them, however they are written there. `is_one`
/// says which. Nothing, if that would change anything else.
#[must_use]
pub fn with_fields_of(text: &str, other: &str, is_one: impl Fn(&str) -> bool) -> Option<String> {
    let eol = eol(text);
    let old = read(other).map(|front| front.found).unwrap_or_default();
    let old = old.iter().filter(|found| is_one(&found.field.name));
    let old: String =
        old.map(|found| other[found.whole.clone()].replace("\r\n", "\n").replace('\n', eol)).collect();
    let new = if let Some(front) = read(text) {
        let mut new = String::new();
        let (mut at, mut left) = (0, Some(old));
        for found in front.found.iter().filter(|found| is_one(&found.field.name)) {
            new.push_str(&text[at..found.whole.start]);
            new.push_str(&left.take().unwrap_or_default());
            at = found.whole.end;
        }
        let end = at.max(front.end);
        new.push_str(&text[at..end]);
        new.push_str(&left.unwrap_or_default());
        new.push_str(&text[end..]);
        new
    } else if old.is_empty() {
        text.to_owned()
    } else {
        let start = if text.starts_with('\u{feff}') { '\u{feff}'.len_utf8() } else { 0 };
        format!("{}---{eol}{old}---{eol}{eol}{}", &text[..start], &text[start..])
    };
    // Whatever was overlooked above, nothing is written that says something else. How lines end says nothing.
    let said = |text: &str| fields(&text.replace("\r\n", "\n"));
    let (theirs, others): (Vec<_>, Vec<_>) = said(&new).into_iter().partition(|field| is_one(&field.name));
    let is_right = theirs.iter().eq(said(other).iter().filter(|field| is_one(&field.name)))
        && others.iter().eq(said(text).iter().filter(|field| !is_one(&field.name)));
    is_right.then_some(new)
}

/// How a value is written, so that a new one looks like it.
enum Style {
    Plain,
    Single,
    Double,
    /// One line for each, with what stands before the first of them, such as `  - `.
    Block(String),
}

struct Found {
    field: Field,
    /// Its lines, with what ends them.
    whole: Range<usize>,
    /// Where the name and its colon end.
    colon: usize,
    value: Range<usize>,
    style: Style,
}

struct Front {
    found: Vec<Found>,
    /// Where the closing line begins.
    end: usize,
    /// Whether a line is there that is no field.
    odd: bool,
    /// The lines that say more than the fields.
    beside: Vec<String>,
}

fn breaks(sign: char) -> bool {
    (sign.is_control() && sign != '\t') || matches!(sign, '\u{2028}' | '\u{2029}' | '\u{feff}')
}

fn eol(text: &str) -> &'static str {
    let first = text.find('\n').unwrap_or_default();
    if text[..first].ends_with('\r') { "\r\n" } else { "\n" }
}

fn read(text: &str) -> Option<Front> {
    // Only the lines at the top are read, however long the page is.
    let top = front(text)?;
    // Each line with its place, without what ends it.
    let mut at = top.start;
    let mut lines: Vec<Range<usize>> = Vec::new();
    for line in text[top].split_inclusive('\n') {
        lines.push(at..at + line.trim_end_matches(['\n', '\r']).len());
        at += line.len();
    }
    let end = lines.last()?.start;
    let lines = lines.get(1..lines.len() - 1).unwrap_or_default();
    let mut read = Front { found: Vec::new(), end, odd: false, beside: Vec::new() };
    let mut next = 0;
    while let Some(line) = lines.get(next) {
        next += 1;
        let words = &text[line.clone()];
        if words.trim().is_empty() {
            continue;
        }
        if words.starts_with('#') {
            read.beside.push(words.to_owned());
            continue;
        }
        let colon = words
            .match_indices(':')
            .map(|(at, _)| at + 1)
            .find(|at| words[*at..].is_empty() || words[*at..].starts_with([' ', '\t']));
        let Some(colon) = colon.filter(|colon| is_plain(&words[..colon - 1])) else {
            read.odd = true;
            read.beside.push(words.to_owned());
            continue;
        };
        // What belongs to it is set in, or is a list. Empty lines count only between such lines.
        let mut last = next;
        for (at, line) in lines.iter().enumerate().skip(next) {
            let words = &text[line.clone()];
            if words.starts_with([' ', '\t', '-']) && !words.trim().is_empty() {
                last = at + 1;
            } else if !words.trim().is_empty() {
                break;
            }
        }
        let below = &lines[next..last];
        next = last;
        let name = words[..colon - 1].to_owned();
        let colon = line.start + colon;
        let whole = line.start..lines.get(next).map_or(end, |line| line.start);
        let (value, held, style) = held(text, colon..line.end, below);
        // Behind the value stands a note, or nothing.
        if value.end < line.end && !text[value.end..line.end].trim().is_empty() {
            read.beside.push(words.to_owned());
        }
        read.found.push(Found { field: Field { name, held }, whole, colon, value, style });
    }
    Some(read)
}

/// What stands behind a colon, and in the lines below that belong to it.
fn held(text: &str, line: Range<usize>, below: &[Range<usize>]) -> (Range<usize>, FieldValue, Style) {
    let words = &text[line.clone()];
    let start = line.start + words.len() - words.trim_start().len();
    let as_is = |end: usize| (start..end, FieldValue::AsIs(text[start..end].trim().to_owned()), Style::Plain);
    if let Some(last) = below.last() {
        if words.trim().is_empty()
            && let Some((before, words)) = block(text, below)
        {
            return (line.start..last.end, FieldValue::Many(words), Style::Block(before));
        }
        return as_is(last.end);
    }
    let Some((held, length, style)) = scalar(&text[start..line.end]) else { return as_is(line.end) };
    if held == FieldValue::Nothing {
        (line.start..line.start, held, style)
    } else {
        (start..start + length, held, style)
    }
}

/// A list with one line for each.
fn block(text: &str, lines: &[Range<usize>]) -> Option<(String, Vec<String>)> {
    let first = &text[lines.first()?.clone()];
    let signs = first.len() - first.trim_start().strip_prefix('-')?.trim_start().len();
    let before = &first[..signs];
    if !before.ends_with(' ') {
        return None;
    }
    let one = |line: &Range<usize>| {
        let words = text[line.clone()].strip_prefix(before)?;
        match scalar(words)? {
            (FieldValue::One(word), length, _) if words[length..].trim().is_empty() => Some(word),
            _ => None,
        }
    };
    Some((before.to_owned(), lines.iter().map(one).collect::<Option<_>>()?))
}

/// A value on one line, how long it is there, and how it is written. A note may stand behind it.
fn scalar(words: &str) -> Option<(FieldValue, usize, Style)> {
    let (held, length, style) = match words.chars().next() {
        None | Some('#') => (FieldValue::Nothing, 0, Style::Plain),
        Some('"' | '\'') => {
            let (word, length) = quoted(words)?;
            (
                FieldValue::One(word),
                length,
                if words.starts_with('"') { Style::Double } else { Style::Single },
            )
        }
        Some('[') => {
            let (found, length) = flow(words)?;
            (FieldValue::Many(found), length, Style::Plain)
        }
        Some(_) => {
            let note = words.match_indices('#').find(|(at, _)| words[..*at].ends_with([' ', '\t']));
            let word = words[..note.map_or(words.len(), |(at, _)| at)].trim_end();
            (is_plain(word).then(|| FieldValue::One(word.to_owned()))?, word.len(), Style::Plain)
        }
    };
    let rest = &words[length..];
    let note = rest.trim_start();
    (note.is_empty() || (note.starts_with('#') && (note.len() < rest.len() || length == 0)))
        .then_some((held, length, style))
}

/// The words between two signs, and how long that is with the signs.
fn quoted(words: &str) -> Option<(String, usize)> {
    let sign = words.chars().next()?;
    let mut found = String::new();
    let mut signs = words.char_indices().skip(1).peekable();
    while let Some((at, next)) = signs.next() {
        if next == sign {
            if sign == '\'' && signs.next_if(|(_, next)| *next == '\'').is_some() {
                found.push('\'');
                continue;
            }
            return Some((found, at + 1));
        }
        found.push(match next {
            '\\' if sign == '"' => match signs.next()?.1 {
                same @ ('"' | '\\' | '/') => same,
                't' => '\t',
                _ => return None,
            },
            other => other,
        });
    }
    None
}

/// A list between brackets, and how long it is.
fn flow(words: &str) -> Option<(Vec<String>, usize)> {
    let mut found = Vec::new();
    let mut at = 1;
    loop {
        at += words[at..].len() - words[at..].trim_start().len();
        let rest = &words[at..];
        if rest.starts_with(']') && found.is_empty() {
            return Some((found, at + 1));
        }
        let length = if rest.starts_with(['"', '\'']) {
            let (word, length) = quoted(rest)?;
            found.push(word);
            length
        } else {
            let length = rest.find([',', ']'])?;
            let word = rest[..length].trim_end();
            found.push((is_plain(word) && !word.contains(IN_LISTS)).then(|| word.to_owned())?);
            length
        };
        at += length;
        at += words[at..].len() - words[at..].trim_start().len();
        match words[at..].chars().next()? {
            ',' => at += 1,
            ']' => return Some((found, at + 1)),
            _ => return None,
        }
    }
}

/// These mean something between brackets.
const IN_LISTS: [char; 5] = [',', '[', ']', '{', '}'];

/// Whether every reader of front matter takes these words as they stand.
fn is_plain(words: &str) -> bool {
    let first = words.chars().next();
    let begins = first.is_some_and(|first| !"{}[]&*!|>%@`\"'#,:".contains(first))
        && !["-", "?"].iter().any(|sign| words == *sign || words.starts_with(&format!("{sign} ")))
        && !["---", "..."].iter().any(|line| words.starts_with(line));
    let inside = ![": ", " #"].iter().any(|signs| words.contains(signs)) && !words.ends_with(':');
    begins && inside && words.trim() == words && !words.contains('\t') && !words.chars().any(breaks)
}

fn value(held: &FieldValue, style: &Style) -> String {
    match held {
        FieldValue::Nothing => String::new(),
        FieldValue::One(word) | FieldValue::AsIs(word) => said(word, style, false),
        FieldValue::Many(words) => {
            let words: Vec<String> = words.iter().map(|word| said(word, &Style::Plain, true)).collect();
            format!("[{}]", words.join(", "))
        }
    }
}

fn said(word: &str, style: &Style, in_list: bool) -> String {
    match style {
        Style::Single if !word.contains('\t') => format!("'{}'", word.replace('\'', "''")),
        Style::Plain | Style::Block(_) if is_plain(word) && !(in_list && word.contains(IN_LISTS)) => {
            word.to_owned()
        }
        _ => format!("\"{}\"", word.replace('\\', "\\\\").replace('"', "\\\"").replace('\t', "\\t")),
    }
}

#[cfg(test)]
mod tests;
