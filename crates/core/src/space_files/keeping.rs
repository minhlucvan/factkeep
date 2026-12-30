//! Puts what is new into a file and keeps the comments of who wrote it.

use toml_edit::{Array, ArrayOfTables, DocumentMut, InlineTable, Item, RawString, Table, TableLike, Value};

use crate::page_kinds::word_for;

/// A name with what stands behind it.
pub(super) type Entry = (String, Value);

/// All that a file has to say.
pub(super) struct Sheet {
    /// What stands above all parts.
    pub(super) top: Vec<Entry>,
    /// Its parts.
    pub(super) parts: Vec<Part>,
}

/// The parts of a file with one name, such as each `[[property]]`.
pub(super) struct Part {
    /// The name.
    pub(super) name: &'static str,
    /// If all of these are the same, it is the same one, even if its words changed.
    pub(super) same: &'static [&'static str],
    /// Each of them.
    pub(super) rows: Vec<Row>,
}

/// One part of a file.
pub(super) struct Row {
    /// The word that it is known by, and then its older ones.
    pub(super) words: Vec<String>,
    /// What it says.
    pub(super) entries: Vec<Entry>,
}

/// The text from before with all that the sheet says, and nothing else. An empty text gives a fresh one.
pub(super) fn kept(sheet: &Sheet, before: &str) -> String {
    let is_windows = before.contains("\r\n");
    let before = before.replace("\r\n", "\n");
    let mut document = before.parse::<DocumentMut>().unwrap_or_default();
    // What stands over the whole file stays there, whatever comes first below it.
    let head = take_head(&mut document);
    let mut left = String::new();
    settle(document.as_table_mut(), &sheet.top, &sheet.parts, &mut left);
    for part in &sheet.parts {
        settle_part(document.as_table_mut(), part, &mut left);
    }
    if !left.is_empty() {
        let trailing = format!("{left}{}", text(Some(document.trailing())));
        document.set_trailing(trailing);
    }
    put_head(&mut document, &head);
    let text = document.to_string();
    if is_windows { text.replace('\n', "\r\n") } else { text }
}

fn text(raw: Option<&RawString>) -> &str {
    raw.and_then(RawString::as_str).unwrap_or_default()
}

/// Cuts the comments over something into those that stand apart by an empty line, and those that belong to it.
fn apart(over: &str) -> (&str, &str) {
    let (mut at, mut end, mut has_words) = (0, 0, false);
    for line in over.split_inclusive('\n') {
        at += line.len();
        if !line.trim().is_empty() {
            has_words = true;
        } else if has_words && line.ends_with('\n') {
            end = at;
        }
    }
    over.split_at(end)
}

fn without_first_end(over: &str) -> &str {
    over.strip_prefix('\n').unwrap_or(over)
}

// The first thing of a file

fn first_word(root: &Table) -> Option<String> {
    let mut words = root.iter().filter(|(_, item)| item.is_value());
    words.next().map(|(name, _)| name.to_owned())
}

fn first_part(root: &mut Table) -> Option<&mut Table> {
    let parts = root.iter_mut().filter_map(|(_, item)| item.as_array_of_tables_mut());
    parts.flat_map(ArrayOfTables::iter_mut).min_by_key(|part| part.position())
}

fn over_word(root: &mut Table, name: &str, change: impl FnOnce(&str) -> String) {
    if let Some(mut key) = root.key_mut(name) {
        let over = change(text(key.leaf_decor().prefix()));
        key.leaf_decor_mut().set_prefix(over);
    }
}

fn over_part(part: &mut Table, change: impl FnOnce(&str) -> String) {
    let over = change(text(part.decor().prefix()));
    part.decor_mut().set_prefix(over);
}

fn take_head(document: &mut DocumentMut) -> String {
    let mut head = String::new();
    let mut cut = |over: &str| {
        let (apart, own) = apart(over);
        head = apart.to_owned();
        own.to_owned()
    };
    if let Some(name) = first_word(document.as_table()) {
        over_word(document.as_table_mut(), &name, cut);
    } else if let Some(part) = first_part(document.as_table_mut()) {
        // So it stands apart if something comes before it.
        over_part(part, |over| format!("\n{}", cut(over)));
    } else {
        head = text(Some(document.trailing())).to_owned();
        document.set_trailing("");
    }
    head
}

fn put_head(document: &mut DocumentMut, head: &str) {
    let is_apart = head.is_empty() || head.ends_with("\n\n");
    let apart = if is_apart { head.to_owned() } else { format!("{}\n\n", head.trim_end_matches('\n')) };
    if let Some(name) = first_word(document.as_table()) {
        over_word(document.as_table_mut(), &name, |over| format!("{apart}{over}"));
    } else if let Some(part) = first_part(document.as_table_mut()) {
        over_part(part, |over| format!("{apart}{}", without_first_end(over)));
    } else {
        let trailing = format!("{head}{}", text(Some(document.trailing())));
        document.set_trailing(trailing);
    }
}

// The parts

/// The word that a part from before is known by.
fn word_of(part: &Table) -> Option<String> {
    let text = |name: &str| part.get(name).and_then(Item::as_str);
    let word = text("field").or_else(|| text("says")).map(str::to_owned);
    word.or_else(|| text("name").map(|name| word_for(name, |_| false)))
}

fn settle_part(root: &mut Table, part: &Part, left: &mut String) {
    let old = root.get_mut(part.name).and_then(Item::as_array_of_tables_mut).map(std::mem::take);
    let old: Vec<Table> = old.into_iter().flatten().collect();
    let found = paired(part, &old);
    let is_moved = found.iter().any(Option::is_none) || !found.is_sorted();
    let mut old: Vec<Option<Table>> = old.into_iter().map(Some).collect();

    // What stood apart over something that is gone goes to the next one that is still there.
    let mut over = String::new();
    for (at, one) in old.iter_mut().enumerate() {
        let Some(table) = one else { continue };
        if !found.contains(&Some(at)) {
            over.push_str(apart(text(table.decor().prefix())).0);
        } else if !over.is_empty() {
            let first = std::mem::take(&mut over);
            over_part(table, |own| format!("{first}{}", without_first_end(own)));
        }
    }
    left.push_str(&over);

    let mut now = ArrayOfTables::new();
    for (row, at) in part.rows.iter().zip(&found) {
        let before = at.and_then(|at| old.get_mut(at)).and_then(Option::take);
        let table = match before {
            Some(mut table) => {
                let says = said(row, &table);
                settle(&mut table, &says, &[], left);
                table
            }
            None => {
                let mut table = Table::new();
                over_part(&mut table, |_| "\n".into());
                for (name, value) in &row.entries {
                    table.insert(name, Item::Value(value.clone()));
                }
                table
            }
        };
        now.push(table);
    }
    if now.is_empty() {
        root.remove(part.name);
    } else {
        root.insert(part.name, Item::ArrayOfTables(now));
    }
    if is_moved {
        number(root, &mut 0);
    }
}

/// The place of each row among the parts from before. No part is taken twice.
fn paired(part: &Part, old: &[Table]) -> Vec<Option<usize>> {
    let words: Vec<Option<String>> = old.iter().map(word_of).collect();
    let mut found: Vec<Option<usize>> = vec![None; part.rows.len()];
    for step in 0..3 {
        for (at, row) in part.rows.iter().enumerate() {
            if found[at].is_some() {
                continue;
            }
            let is_it = |place: usize| match (step, &words[place]) {
                (0, Some(word)) => row.words.first() == Some(word),
                (1, Some(word)) => row.words.contains(word),
                (2, _) => is_same_part(part, row, &old[place]),
                _ => false,
            };
            found[at] = (0..old.len()).find(|place| !found.contains(&Some(*place)) && is_it(*place));
        }
    }
    found
}

fn is_same_part(part: &Part, row: &Row, old: &Table) -> bool {
    !part.same.is_empty()
        && part.same.iter().all(|name| {
            let now = row.entries.iter().find(|(other, _)| other == name);
            old.get(name).zip(now).is_some_and(|(old, (_, now))| is_said(old, now))
        })
}

/// What a row says here. A word that follows from the name stays out, if it was left out before.
fn said(row: &Row, before: &Table) -> Vec<Entry> {
    let value =
        |name: &str| row.entries.iter().find(|(other, _)| other == name).and_then(|(_, one)| one.as_str());
    let follows = value("name").map(|name| word_for(name, |_| false));
    let is_left_out =
        before.get("field").is_none() && follows.is_some() && value("field") == follows.as_deref();
    row.entries.iter().filter(|(name, _)| !(is_left_out && name == "field")).cloned().collect()
}

/// Gives each part its place in the text, in the order of the parts.
fn number(table: &mut Table, last: &mut isize) {
    for (_, item) in table.iter_mut() {
        match item {
            Item::Table(inner) => {
                *last += 1;
                inner.set_position(Some(*last));
                number(inner, last);
            }
            Item::ArrayOfTables(all) => {
                for inner in all.iter_mut() {
                    *last += 1;
                    inner.set_position(Some(*last));
                    number(inner, last);
                }
            }
            Item::None | Item::Value(_) => {}
        }
    }
}

// What stands in a table

/// Makes a table say this and nothing else, but for the parts that are settled by themselves.
fn settle(table: &mut dyn TableLike, now: &[Entry], parts: &[Part], left: &mut String) {
    let is_kept = |name: &str, item: &Item| {
        now.iter().any(|(other, _)| other == name)
            || parts.iter().any(|part| part.name == name)
            || says_nothing(name, item)
    };
    let gone: Vec<String> =
        table.iter().filter(|(name, item)| !is_kept(name, item)).map(|(name, _)| name.to_owned()).collect();
    for name in gone {
        let over = table.key(&name).map(|key| apart(text(key.leaf_decor().prefix())).0.to_owned());
        left.push_str(&over.unwrap_or_default());
        table.remove(&name);
    }
    for (name, value) in now {
        match table.get_mut(name) {
            Some(item) if is_said(item, value) => {}
            Some(item) => change(item, value, left),
            None => drop(table.insert(name, Item::Value(value.clone()))),
        }
    }
}

/// Whether this says only what holds without it.
fn says_nothing(name: &str, item: &Item) -> bool {
    match name {
        "on" => item.as_bool() == Some(true),
        "needed" | "only_one" => item.as_bool() == Some(false),
        "was" | "works" | "choices" => item.as_array().is_some_and(Array::is_empty),
        _ => false,
    }
}

fn change(item: &mut Item, now: &Value, left: &mut String) {
    match (&mut *item, now) {
        (Item::Table(old), Value::InlineTable(now)) => settle(old, &entries(now), &[], left),
        (Item::Value(old), now) => change_value(old, now, left),
        (item, now) => *item = Item::Value(now.clone()),
    }
}

fn entries(table: &InlineTable) -> Vec<Entry> {
    table.iter().map(|(name, value)| (name.to_owned(), value.clone())).collect()
}

fn change_value(old: &mut Value, now: &Value, left: &mut String) {
    match (&mut *old, now) {
        (Value::Array(old), Value::Array(now)) => change_list(old, now),
        // Without a comment in it, a fresh one is easier to read than a mended one.
        (Value::InlineTable(old), Value::InlineTable(now)) if old.to_string().contains('#') => {
            settle(old, &entries(now), &[], left);
        }
        (old, now) => {
            let mut now = now.clone();
            *now.decor_mut() = old.decor().clone();
            *old = now;
        }
    }
}

/// Makes a list say this. What was in it before keeps its comments, and those of what is gone stand at the end.
fn change_list(old: &mut Array, now: &Array) {
    let over = |value: &Value| text(value.decor().prefix()).to_owned();
    // How a line of this list begins, if each value has a line of its own.
    let line = old.iter().map(over).find_map(|over| over.rfind('\n').map(|at| over[at..].to_owned()));
    let mut trailing = text(Some(old.trailing())).to_owned();
    let mut before: Vec<Option<Value>> = old.iter().cloned().map(Some).collect();
    let last = before.len().checked_sub(1);
    let mut all: Vec<Value> = Vec::new();
    let mut follows_last = false;
    for value in now {
        let place = before.iter().position(|one| one.as_ref().is_some_and(|one| is_same(one, value)));
        let mut one = match place.and_then(|place| before.get_mut(place)).and_then(Option::take) {
            Some(one) => one,
            None => {
                let mut one = value.clone();
                let mut over = line.clone().unwrap_or_else(|| " ".into());
                // What stands behind the last value, on its line, stays there.
                if let (true, Some((behind, rest))) = (follows_last, trailing.split_once('\n'))
                    && behind.contains('#')
                {
                    over = format!("{behind}{}", line.as_deref().unwrap_or("\n"));
                    trailing = format!("\n{rest}");
                }
                *one.decor_mut() = toml_edit::Decor::new(over, "");
                one
            }
        };
        follows_last = place.is_some() && place == last;
        let (over, behind) = (over(&one), text(one.decor().suffix()).to_owned());
        if all.is_empty() && over == " " {
            one.decor_mut().set_prefix("");
        } else if !all.is_empty() && over.is_empty() {
            one.decor_mut().set_prefix(" ");
        }
        if behind.trim().is_empty() {
            one.decor_mut().set_suffix("");
        }
        all.push(one);
    }
    let gone = before.into_iter().flatten().flat_map(|one| {
        let decor = one.decor();
        [text(decor.prefix()).to_owned(), text(decor.suffix()).to_owned()]
    });
    let gone: String = gone.filter(|one| one.contains('#')).collect();
    trailing.insert_str(0, &gone);
    if line.is_some() && !trailing.contains('\n') {
        trailing.push('\n');
    }
    old.clear();
    all.into_iter().for_each(|one| old.push_formatted(one));
    old.set_trailing(trailing);
}

// The same

/// Whether this item says the same as the value, however it is written.
fn is_said(item: &Item, now: &Value) -> bool {
    item.clone().into_value().is_ok_and(|item| is_same(&item, now))
}

fn is_same(one: &Value, other: &Value) -> bool {
    match (one, other) {
        (Value::String(one), Value::String(other)) => one.value() == other.value(),
        (Value::Integer(one), Value::Integer(other)) => one.value() == other.value(),
        (Value::Float(one), Value::Float(other)) => one.value() == other.value(),
        (Value::Boolean(one), Value::Boolean(other)) => one.value() == other.value(),
        (Value::Array(one), Value::Array(other)) => {
            one.len() == other.len() && one.iter().zip(other).all(|(one, other)| is_same(one, other))
        }
        (Value::InlineTable(one), Value::InlineTable(other)) => {
            let is_there = |(name, one)| other.get(name).is_some_and(|other| is_same(one, other));
            one.len() == other.len() && one.iter().all(is_there)
        }
        _ => false,
    }
}
