//! Reads one note, and changes only the fields that differ.

use std::ops::Range;

use factkeep_contract::{Dependency, Evidence, Fact, Key, Kind, Period, Status, Timestamp, Version};
use serde_json::Value;

use crate::config::{Config, word};
use crate::{flow, links};

/// Something wrong in one note.
#[derive(Clone, Debug, PartialEq)]
pub struct Mistake {
    pub line: Option<usize>,
    pub problem: String,
    pub fix: String,
}

/// What a fact rests on, as the note says it.
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    /// An exact version.
    Pinned(Dependency),
    /// A link to a note, whose version depends on when it is read.
    Link(String),
}

/// A fact before its links are turned into versions.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    /// Without `rests_on`. The value is null if the note gives none.
    pub fact: Fact,
    pub has_value: bool,
    pub sources: Vec<Source>,
}

/// What a file holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Note {
    /// The key it names for itself.
    pub key: Option<Key>,
    /// Present if its status makes it a fact.
    pub draft: Option<Draft>,
    pub mistakes: Vec<Mistake>,
    /// The first title in the text.
    pub title: Option<String>,
    /// The line that names its sources.
    pub sources_line: Option<usize>,
}

struct Entry {
    name: String,
    line: usize,
    /// The whole field, with the lines that belong to it.
    at: Range<usize>,
    /// Where the value starts, right after the colon.
    value: usize,
}

struct Front {
    entries: Vec<Entry>,
    mistakes: Vec<Mistake>,
    /// Where the closing `---` starts.
    close: usize,
    /// Where the text starts.
    text: usize,
    eol: &'static str,
}

/// The line that starts with `---`, without a byte order mark.
fn opening(source: &str) -> Option<usize> {
    let mark = source.len() - source.strip_prefix('\u{feff}').unwrap_or(source).len();
    let line = source[mark..].split_inclusive('\n').next()?;
    (line.trim_end() == "---" && line.ends_with('\n')).then_some(mark + line.len())
}

fn front(source: &str) -> Option<Front> {
    let mut at = opening(source)?;
    let eol = if source[..at].ends_with("\r\n") { "\r\n" } else { "\n" };
    let mut entries: Vec<Entry> = Vec::new();
    let mut mistakes = Vec::new();
    for (index, line) in source[at..].split_inclusive('\n').enumerate() {
        let (start, number) = (at, index + 2);
        at += line.len();
        let content = line.trim_end();
        if content == "---" {
            return Some(Front { entries, mistakes, close: start, text: at, eol });
        }
        if content.is_empty() || content.trim_start().starts_with('#') {
            continue;
        }
        let belongs =
            content.starts_with([' ', '\t', ']', '}']) || content == "-" || content.starts_with("- ");
        if let (true, Some(entry)) = (belongs, entries.last_mut()) {
            entry.at.end = at;
            continue;
        }
        let Some((name, value)) = field_name(content) else {
            mistakes.push(Mistake {
                line: Some(number),
                problem: "this line is not a field".into(),
                fix: "write it as `name: value`, or indent it if it belongs to the field above".into(),
            });
            continue;
        };
        if entries.iter().any(|entry| entry.name == name) {
            mistakes.push(Mistake {
                line: Some(number),
                problem: format!("`{name}` is there twice"),
                fix: "keep one of them".into(),
            });
        }
        entries.push(Entry { name, line: number, at: start..at, value: start + value });
    }
    None
}

/// The name of a field, and where its value starts.
fn field_name(line: &str) -> Option<(String, usize)> {
    let end = line
        .match_indices(':')
        .map(|(index, _)| index)
        .find(|index| line[index + 1..].is_empty() || line[index + 1..].starts_with([' ', '\t']))?;
    let name = line[..end].trim();
    let name = [('"', '"'), ('\'', '\'')]
        .into_iter()
        .find_map(|(open, close)| name.strip_prefix(open)?.strip_suffix(close))
        .unwrap_or(name);
    (!name.is_empty()).then(|| (name.to_owned(), end + 1))
}

/// Where the text of a note starts.
pub fn text_start(source: &str) -> usize {
    front(source).map_or(0, |front| front.text)
}

/// Reads a file that may not be text.
pub fn parse_bytes(bytes: &[u8], config: &Config) -> Note {
    match std::str::from_utf8(bytes) {
        Ok(source) => parse(source, config),
        Err(_) => {
            let mut note = parse(&String::from_utf8_lossy(bytes), config);
            note.mistakes = vec![Mistake {
                line: None,
                problem: "the file is not UTF-8 text".into(),
                fix: "save it as UTF-8".into(),
            }];
            note
        }
    }
}

/// Reads a note. It is a fact only if its status is known.
pub fn parse(source: &str, config: &Config) -> Note {
    let Some(front) = front(source) else {
        let mut note = Note { title: title(source), ..Note::default() };
        let next = opening(source).and_then(|at| source[at..].lines().next());
        if next.is_some_and(|line| field_name(line).is_some()) {
            note.mistakes.push(Mistake {
                line: Some(1),
                problem: "the front matter is never closed, so this note is not a fact".into(),
                fix: "add a line `---` after the last field".into(),
            });
        }
        return note;
    };
    let text = &source[front.text..];
    let mut reader = Reader { source, config, entries: &front.entries, mistakes: front.mistakes };
    let fields = &config.fields;

    let status_word = reader.word("status");
    let Some(status) = status_word.as_deref().and_then(|word| config.status(word)) else {
        let managed = ["key", "kind", "valid_from", "valid_until", &fields.value, &fields.evidence]
            .into_iter()
            .chain([fields.due.as_str(), &fields.public, &fields.rests_on]);
        let has_managed = managed.into_iter().any(|name| reader.entry(name).is_some());
        if let (Some(word), Some(entry), true) = (&status_word, reader.entry("status"), has_managed) {
            let line = entry.line;
            reader.mistake(
                line,
                format!("the status `{word}` is not known, so this note is not a fact"),
                format!(
                    "use proposed, supported, stale, disputed, superseded or wrong, or translate it under \
                     [status] in {}",
                    crate::config::FILE
                ),
            );
        }
        return Note { title: title(text), mistakes: reader.mistakes, ..Note::default() };
    };

    let kind = reader.kind(status_word.as_deref());
    let key = reader.key();
    let value = reader.value(&fields.value);
    let (from, until) = (reader.first("valid_from"), reader.date("valid_until"));
    let mut fact = Fact::new(value.clone().unwrap_or_default(), kind, status);
    fact.text = text.to_owned();
    // An explicit `null` is an open end. An empty field says nothing.
    fact.valid =
        (from.is_some() || until.is_some()).then(|| Period { from: from.flatten(), until: until.flatten() });
    fact.due = reader.date(&fields.due).flatten();
    fact.public_at = reader.date(&fields.public).flatten();
    fact.evidence = reader.evidence(&fields.evidence);
    let sources = reader.sources(&fields.rests_on);
    let sources_line = reader.entry(&fields.rests_on).map(|entry| entry.line);
    let draft = Draft { fact, has_value: value.is_some(), sources };
    Note { key, draft: Some(draft), mistakes: reader.mistakes, title: title(text), sources_line }
}

struct Reader<'a> {
    source: &'a str,
    config: &'a Config,
    entries: &'a [Entry],
    mistakes: Vec<Mistake>,
}

impl<'a> Reader<'a> {
    fn entry(&self, name: &str) -> Option<&'a Entry> {
        self.entries.iter().find(|entry| entry.name == name)
    }

    fn mistake(&mut self, line: usize, problem: String, fix: impl Into<String>) {
        self.mistakes.push(Mistake { line: Some(line), problem, fix: fix.into() });
    }

    fn value(&mut self, name: &str) -> Option<Value> {
        let entry = self.entry(name)?;
        match flow::read(&self.source[entry.value..entry.at.end]) {
            Ok(field) => field.value,
            Err(reason) => {
                self.mistake(
                    entry.line,
                    format!("`{name}` cannot be read: {reason}"),
                    "write the value on one line, and put text that has marks in it in double quotes",
                );
                None
            }
        }
    }

    /// A field that holds one word. A list or a number is not a word.
    fn word(&mut self, name: &str) -> Option<String> {
        match self.value(name)? {
            Value::String(word) => Some(word),
            _ => None,
        }
    }

    fn kind(&mut self, status: Option<&str>) -> Kind {
        if let (Some(entry), Some(value)) = (self.entry("kind"), self.value("kind")) {
            let found = value.as_str().and_then(|word| self.config.kind(word));
            return found.unwrap_or_else(|| {
                self.mistake(
                    entry.line,
                    format!("the kind {value} is not known"),
                    format!(
                        "use observed, extracted, derived or asserted, or translate it under [kind] in {}",
                        crate::config::FILE
                    ),
                );
                Kind::Asserted
            });
        }
        let by_type = self.word("type").and_then(|word| self.config.kind.get(&word).copied());
        by_type.or_else(|| self.config.kind.get(status?).copied()).unwrap_or(Kind::Asserted)
    }

    fn key(&mut self) -> Option<Key> {
        let entry = self.entry("key")?;
        let value = self.value("key")?;
        match Key::parse(value.as_str().unwrap_or_default()) {
            Ok(key) => Some(key),
            Err(_) => {
                self.mistake(
                    entry.line,
                    format!("{value} is not a key"),
                    "use lower case letters, digits, `.`, `_` or `-`, with `/` between parts, or remove the field",
                );
                None
            }
        }
    }

    /// A date that ends something, or that something waits for: a day counts until its end.
    fn date(&mut self, name: &str) -> Option<Option<Timestamp>> {
        self.moment(name, end_of_day)
    }

    /// A date that starts something: a day counts from its start.
    fn first(&mut self, name: &str) -> Option<Option<Timestamp>> {
        self.moment(name, start_of_day)
    }

    /// `None` if nothing is written, `Some(None)` for an explicit `null`.
    fn moment(&mut self, name: &str, of_day: OfDay) -> Option<Option<Timestamp>> {
        let entry = self.entry(name)?;
        let value = self.value(name)?;
        if value.is_null() {
            return Some(None);
        }
        let text = value.as_str().unwrap_or_default();
        let date = if text.len() == 10 { of_day(text, self.config.minutes_ahead) } else { text.parse().ok() };
        match date {
            Some(date) => Some(Some(date)),
            None => {
                self.mistake(
                    entry.line,
                    format!("`{name}` is not a date: {value}"),
                    "write it as 2026-12-25 or 2026-12-25T09:30:00Z",
                );
                None
            }
        }
    }

    fn list(&mut self, name: &str) -> Vec<Value> {
        match self.value(name) {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => items,
            Some(one) => vec![one],
        }
    }

    fn evidence(&mut self, name: &str) -> Vec<Evidence> {
        let read = |item: Value| match item {
            Value::String(source) => Some(Evidence { source, quote: None }),
            Value::Number(number) => Some(Evidence { source: number.to_string(), quote: None }),
            Value::Array(_) => {
                unwrapped(&item).map(|link| Evidence { source: format!("[[{link}]]"), quote: None })
            }
            other => serde_json::from_value(other).ok(),
        };
        let items = self.list(name);
        let found: Vec<_> = items.into_iter().filter(|item| !item.is_null()).map(read).collect();
        if found.contains(&None) {
            let line = self.entry(name).map_or(1, |entry| entry.line);
            self.mistake(
                line,
                format!("`{name}` holds something that is not a source"),
                r#"write a link or text in quotes, or [{"source": "...", "quote": "..."}]"#,
            );
        }
        found.into_iter().flatten().collect()
    }

    fn sources(&mut self, name: &str) -> Vec<Source> {
        let items = self.list(name);
        let found: Vec<_> = items.iter().filter(|item| !item.is_null()).map(source).collect();
        if found.contains(&None) {
            let line = self.entry(name).map_or(1, |entry| entry.line);
            self.mistake(
                line,
                format!("`{name}` holds something that is neither a link nor a version of a fact"),
                r#"write ["[[Some note]]"] or ["team/spend@3"]"#,
            );
        }
        found.into_iter().flatten().collect()
    }
}

/// YAML reads an unquoted `[[note]]` as lists inside a list. This finds the note again.
fn unwrapped(item: &Value) -> Option<&str> {
    match item {
        Value::String(text) => Some(text),
        Value::Array(items) if items.len() == 1 => unwrapped(&items[0]),
        _ => None,
    }
}

fn source(item: &Value) -> Option<Source> {
    let Value::String(text) = item else {
        return unwrapped(item).map(|link| Source::Link(links::target(link).to_owned()));
    };
    if let Some(link) = text.trim().strip_prefix("[[").and_then(|text| text.strip_suffix("]]")) {
        return Some(Source::Link(links::target(link).to_owned()));
    }
    if let Some((key, version)) = text.rsplit_once('@') {
        let key = Key::parse(key).ok()?;
        return Some(Source::Pinned(Dependency { key, version: Version(version.parse().ok()?) }));
    }
    Key::parse(text).ok().map(|key| Source::Link(key.into()))
}

/// The first title in a text, outside code.
fn title(text: &str) -> Option<String> {
    links::prose(text).find_map(|line| {
        let title = line.raw.strip_prefix("# ")?.trim();
        let title = title.strip_suffix('#').map_or(title, |rest| {
            let rest = rest.trim_end_matches('#');
            if rest.ends_with(' ') { rest.trim_end() } else { title }
        });
        (!title.is_empty()).then(|| title.to_owned())
    })
}

/// Writes `fact` into a note, or into a new one, and changes no line that already says the same.
///
/// `meaning` tells what fact the store would read from a note.
pub fn render(
    old: Option<&str>,
    fact: &Fact,
    config: &Config,
    meaning: impl Fn(&Note) -> Option<Fact>,
) -> Result<String, String> {
    let mut source = old.unwrap_or("---\n---\n").to_owned();
    let names = &config.fields;
    let status = |status: Status| Some(config.word(status));
    let value = || Some(fact.value.to_string());
    if let Some(front) = front(&source)
        && source[front.text..] != fact.text
    {
        source.truncate(front.text);
        if !fact.text.is_empty() && !source.ends_with('\n') {
            source.push_str(front.eol);
        }
        source.push_str(&fact.text);
    }
    if old.is_none() {
        set(&mut source, &names.value, value())?;
        set(&mut source, "kind", Some(word(fact.kind)))?;
        set(&mut source, "status", status(fact.status))?;
    }
    // People write days, so a moment that a day stands for is written as that day.
    let written = |date: Timestamp, of_day: OfDay| {
        let day = day(date, config.minutes_ahead);
        if of_day(&day, config.minutes_ahead) == Some(date) { day } else { date.to_string() }
    };
    let date = |date: Timestamp| written(date, end_of_day);
    // Changing one field can change what another one means, so look again after each round.
    for _ in 0..4 {
        let read = meaning(&parse(&source, config)).ok_or("the note would no longer be a fact")?;
        if read == *fact {
            return Ok(source);
        }
        if read.status != fact.status {
            set(&mut source, "status", status(fact.status))?;
        }
        if read.kind != fact.kind {
            set(&mut source, "kind", Some(word(fact.kind)))?;
        }
        if read.value != fact.value {
            set(&mut source, &names.value, value())?;
        }
        if read.valid != fact.valid {
            let end = |end: fn(Period) -> Option<Timestamp>, of_day: OfDay| {
                fact.valid.map(|valid| end(valid).map_or("null".into(), |date| written(date, of_day)))
            };
            set(&mut source, "valid_from", end(|valid| valid.from, start_of_day))?;
            set(&mut source, "valid_until", end(|valid| valid.until, end_of_day))?;
        }
        if read.public_at != fact.public_at {
            set(&mut source, &names.public, fact.public_at.map(date))?;
        }
        if read.due != fact.due {
            set(&mut source, &names.due, fact.due.map(date))?;
        }
        if read.rests_on != fact.rests_on {
            let pins: Vec<_> =
                fact.rests_on.iter().map(|source| format!("{}@{}", source.key, source.version.0)).collect();
            set(&mut source, &names.rests_on, (!pins.is_empty()).then(|| Value::from(pins).to_string()))?;
        }
        if read.evidence != fact.evidence {
            let evidence = serde_json::to_string(&fact.evidence).map_err(|error| error.to_string())?;
            set(&mut source, &names.evidence, (!fact.evidence.is_empty()).then_some(evidence))?;
        }
    }
    Err("the note cannot hold this fact exactly".into())
}

/// Turns a day into the moment it stands for, in a place this many minutes ahead of UTC.
type OfDay = fn(&str, i32) -> Option<Timestamp>;

fn end_of_day(day: &str, minutes_ahead: i32) -> Option<Timestamp> {
    Timestamp::end_of_day(day, minutes_ahead).ok()
}

pub fn start_of_day(day: &str, minutes_ahead: i32) -> Option<Timestamp> {
    const LENGTH: i64 = 86_400_000;
    let end = end_of_day(day, minutes_ahead)?;
    Timestamp::from_millis(end.as_millis() - LENGTH + 1).ok()
}

/// The day of a moment, in a place this many minutes ahead of UTC.
pub fn day(moment: Timestamp, minutes_ahead: i32) -> String {
    let local = Timestamp::from_millis(moment.as_millis() + i64::from(minutes_ahead) * 60_000);
    local.unwrap_or(moment).to_string().chars().take(10).collect()
}

/// The note with another key in the line that names it. Nothing else changes.
pub fn with_key(source: &str, key: &Key) -> Result<String, String> {
    let mut source = source.to_owned();
    set(&mut source, "key", Some(key.to_string()))?;
    Ok(source)
}

/// Writes, replaces or removes one field. A comment after the old value stays.
fn set(source: &mut String, name: &str, value: Option<String>) -> Result<(), String> {
    let front = front(source).ok_or("the front matter is gone")?;
    let old = front.entries.iter().find(|entry| entry.name == name);
    let Some(value) = value else {
        if let Some(entry) = old {
            source.replace_range(entry.at.clone(), "");
        }
        return Ok(());
    };
    match old {
        Some(entry) => {
            let raw = &source[entry.value..entry.at.end];
            let content = raw.trim_end_matches(['\r', '\n']);
            let comment = flow::read(raw).ok().and_then(|field| field.comment);
            let comment = comment.and_then(|at| content.get(at..)).unwrap_or_default().to_owned();
            source.replace_range(entry.value..entry.at.end, &format!(" {value}{comment}{}", front.eol));
        }
        None => source.insert_str(front.close, &format!("{name}: {value}{}", front.eol)),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(source: &str) -> Note {
        parse(source, &Config::default())
    }

    #[test]
    fn only_a_known_status_makes_a_fact() {
        for page in [
            "",
            "# T",
            "---\n---\n",
            "---\nstatus: done\n---\n",
            "---\nstatus: [wrong]\n---\n",
            "x\n---\nstatus: wrong\n---\n",
            "---\nstatus:\n---\n",
        ] {
            let note = note(page);
            assert!(note.draft.is_none() && note.mistakes.is_empty(), "{page:?}: {note:?}");
        }
        for fact in ["---\nstatus: wrong\n---", "\u{feff}--- \r\n\"status\": 'wrong'\r\n---\r\n"] {
            assert!(note(fact).draft.is_some(), "{fact:?}");
        }
    }

    #[test]
    fn finds_the_title_outside_code() {
        let text = "---\nstatus: wrong\n---\n```\n# no\n```\n#tag\n## two\n# Yes C# ##\n# later\n";
        assert_eq!(note(text).title.as_deref(), Some("Yes C#"));
    }

    /// Scenario: vault-store: A period is given in days
    #[test]
    fn a_period_holds_its_first_and_last_day() {
        let config = Config::parse(b"utc_offset = \"+07:00\"").unwrap();
        let source = "---\nstatus: supported\nvalid_from: 2026-03-01\nvalid_until: 2026-03-31\n---\n# Rent\n";
        let fact = |source: &str| parse(source, &config).draft.unwrap().fact;
        let valid = fact(source).valid.unwrap();
        assert_eq!(valid.from.unwrap().to_string(), "2026-02-28T17:00:00Z");
        assert_eq!(valid.until.unwrap().to_string(), "2026-03-31T16:59:59.999Z");

        let written = render(None, &fact(source), &config, |note| Some(note.draft.clone()?.fact)).unwrap();
        assert!(written.contains("\nvalid_from: 2026-03-01\nvalid_until: 2026-03-31\n"), "{written}");
        let mut exact = fact(source);
        exact.due = Some("2026-03-31T12:00:00Z".parse().unwrap());
        let written = render(Some(source), &exact, &config, |note| Some(note.draft.clone()?.fact)).unwrap();
        assert!(written.contains("\ndue: 2026-03-31T12:00:00Z\n"), "{written}");
    }

    #[test]
    fn a_field_over_several_lines_is_replaced_whole() {
        let mut source = "---\nsource:\n  - a\n\n  - b\n# c\nx: 1\n---\n".to_owned();
        set(&mut source, "source", Some("[]".into())).unwrap();
        assert_eq!(source, "---\nsource: []\n# c\nx: 1\n---\n");
        set(&mut source, "x", None).unwrap();
        assert_eq!(source, "---\nsource: []\n# c\n---\n");
    }
}
