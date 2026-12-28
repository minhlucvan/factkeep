//! Changing a page with old words and new words. Each page becomes a whole one here, and then goes the way of every push.

use std::collections::BTreeMap;
use std::ops::Range;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use factkeep_app::plain;
use factkeep_contract::{Artifact, Body, Bytes, Drafted, Key, Store, Table};
use serde_json::{Number, Value};

use crate::artifact::{Cell, cells, ending, to_csv};
use crate::placing::is_draft;
use crate::shapes::{Changed, Edit, EditedPage, Made, Push, Who};
use crate::team::{Team, is_ours};
use crate::{Error, Moved};

/// How many edits one push holds.
const MOST_EDITS: usize = 200;
/// How many letters of the old and the new words an answer shows.
const SHOWN: usize = 80;
/// How many lines a refusal names.
const NAMED: usize = 3;

impl<S: Store> Team<S> {
    /// The same push with each edited page as a whole one, and what the edits did. The versions that were read are
    /// kept, so the push refuses if a page moves later. A refusal says what is on a page, so the caller must have
    /// checked that this one may work here.
    pub(crate) async fn edited(&self, who: &Who, push: &Push) -> Result<(Push, Vec<Vec<Changed>>), Error> {
        let count: usize = push.edits.iter().map(|page| page.edits.len()).sum();
        if count > MOST_EDITS {
            return Err(Error::Invalid(format!(
                "a push has at most {MOST_EDITS} edits, and this one has {count}: make several, or hand in the whole \
                 page"
            )));
        }
        let drafts = match &push.held {
            Some(held) => self.held(who, held).await?.task.drafts,
            None => Vec::new(),
        };
        // The place of a draft stands for the draft, as for a whole page.
        let real = |key: &Key| {
            let open = |draft: &&Drafted| draft.stands.is_none() && draft.place == *key;
            let mut found: Vec<&Drafted> = drafts.iter().filter(open).collect();
            found.sort_by_key(|draft| draft.went_back);
            found.first().map_or_else(|| key.clone(), |draft| draft.key.clone())
        };
        for EditedPage { key, .. } in &push.edits {
            if is_ours(key) && !is_draft(key) {
                return Err(Error::Invalid(format!(
                    "`{key}` is below `sys/`, which changes only through tasks: use another key"
                )));
            }
        }
        let known = self.newest(push.edits.iter().map(|page| real(&page.key)).collect()).await?;
        let mut moved = Vec::new();
        for page in &push.edits {
            let key = real(&page.key);
            let now = known.get(&key).ok_or_else(|| Error::NotFound(page.key.clone()))?.version;
            if now != page.saw {
                moved.push(Moved { key, saw: Some(page.saw), now: Some(now) });
            }
        }
        if !moved.is_empty() {
            return Err(Error::Conflict(moved));
        }
        let mut whole = Push { edits: Vec::new(), ..push.clone() };
        let mut all = Vec::new();
        for page in &push.edits {
            let artifact = known.get(&real(&page.key)).and_then(|record| Artifact::read(&record.fact));
            let (artifact, changes) = match artifact {
                Some(Ok(artifact)) => put_on(page, artifact)?,
                Some(Err(problem)) => return Err(Error::Invalid(format!("`{}`: {problem}", page.key))),
                None => {
                    return Err(Error::Invalid(format!(
                        "`{}` is no page, so it has no words to edit: change it as a fact",
                        page.key
                    )));
                }
            };
            all.push(changes);
            whole.artifacts.push(Made {
                key: page.key.clone(),
                saw: Some(page.saw),
                artifact: artifact.to_value(),
            });
        }
        Ok((whole, all))
    }
}

/// Puts the edits on one page.
pub(crate) fn put_on(page: &EditedPage, mut artifact: Artifact) -> Result<(Artifact, Vec<Changed>), Error> {
    let EditedPage { key, saw, edits } = page;
    let whole = format!("hand in the whole page: factkeep artifact put {key} PATH --saw {}", saw.0);
    let wrong = |problem: String| Error::Invalid(problem);
    if edits.is_empty() {
        return Err(wrong(format!("`{key}` names no edit: give old words and new words")));
    }
    if artifact.trashed {
        return Err(wrong(format!("`{key}` is in the trash: to bring it back, {whole}")));
    }
    let put = |text: &str| {
        Edits::on(text, edits).map_err(|(number, problem)| {
            wrong(format!("edit {number} of {} of `{key}`: {problem}", edits.len()))
        })
    };
    let done = match &mut artifact.body {
        Body::Markdown(text) | Body::Html(text) => {
            let done = put(text)?;
            text.clone_from(&done.text);
            done
        }
        Body::Table(table) => {
            let old = to_csv(table);
            let done = put(&old)?;
            *table = done.table(table, &old).ok_or_else(|| {
                wrong(format!(
                    "`{key}` would be no table any more, such as a row with a cell too many or a quote that never \
                     ends: nothing was written. Put a cell with a comma in \"…\", or {whole}"
                ))
            })?;
            done
        }
        Body::File(file) => {
            let is_text = matches!(
                &*ending(&file.name).to_ascii_lowercase(),
                ".md" | ".markdown" | ".html" | ".htm" | ".csv"
            );
            let words = match &file.bytes {
                Bytes::Base64(text) if is_text => BASE64_STANDARD.decode(text).ok(),
                _ => None,
            };
            let Some(words) = words.and_then(|words| String::from_utf8(words).ok()) else {
                return Err(wrong(format!("`{key}` is a file that cannot be edited by its words: {whole}")));
            };
            let done = put(&words)?;
            file.bytes = Bytes::Base64(BASE64_STANDARD.encode(&done.text));
            done
        }
        Body::Json(_) | Body::Folder(_) => {
            return Err(wrong(format!(
                "`{key}` is no page in Markdown or HTML and no table, so its words cannot be edited: {whole}"
            )));
        }
    };
    let changes = done.changes(edits);
    Ok((artifact, changes))
}

/// A part of the text: where it begins, and where it stood before the first edit if it is from there.
#[derive(Clone, Copy, Debug)]
struct Piece {
    at: usize,
    len: usize,
    was: Option<usize>,
}

/// A text after its edits.
#[derive(Debug)]
pub(crate) struct Edits {
    pub text: String,
    /// Where the new words of each edit begin now.
    starts: Vec<usize>,
    /// The parts of the text, in their order.
    pieces: Vec<Piece>,
}

impl Edits {
    /// Puts one edit after the other on a text. The error has the number of the edit that does not fit.
    pub fn on(text: &str, edits: &[Edit]) -> Result<Self, (usize, String)> {
        let first = Piece { at: 0, len: text.len(), was: Some(0) };
        let mut done = Self { text: text.to_owned(), starts: Vec::new(), pieces: vec![first] };
        for (number, Edit { old, new }) in (1..).zip(edits) {
            let at = once(&done.text, old, new).map_err(|problem| (number, problem))?;
            done.replace(at, old, new);
        }
        Ok(done)
    }

    fn replace(&mut self, at: usize, old: &str, new: &str) {
        let end = at + old.len();
        let after = |place: usize| place - old.len() + new.len();
        self.text.replace_range(at..end, new);
        for start in &mut self.starts {
            *start = if *start >= end { after(*start) } else { (*start).min(at) };
        }
        self.starts.push(at);
        // The letters that both have at their ends did not change.
        let same = |(a, b): &(char, char)| a == b;
        let head: usize = old.chars().zip(new.chars()).take_while(same).map(|(c, _)| c.len_utf8()).sum();
        let (old, new) = (&old[head..], &new[head..]);
        let tail: usize =
            old.chars().rev().zip(new.chars().rev()).take_while(same).map(|(c, _)| c.len_utf8()).sum();
        let (at, end, added) = (at + head, end - tail, new.len() - tail);
        let mut pieces = Vec::with_capacity(self.pieces.len() + 2);
        let mut place = 0;
        let mut add = |len: usize, was: Option<usize>| {
            if len > 0 {
                pieces.push(Piece { at: place, len, was });
                place += len;
            }
        };
        let mut is_in = false;
        for piece in &self.pieces {
            let stop = piece.at + piece.len;
            add(stop.min(at).saturating_sub(piece.at), piece.was);
            if !is_in && stop >= at {
                add(added, None);
                is_in = true;
            }
            let from = piece.at.max(end);
            add(stop.saturating_sub(from), piece.was.map(|was| was + (from - piece.at.min(from))));
        }
        if !is_in {
            add(added, None);
        }
        self.pieces = pieces;
    }

    /// Where a part of the new text stood before all edits, if nothing in it is new.
    fn was(&self, part: &Range<usize>) -> Option<Range<usize>> {
        let last = self.pieces.partition_point(|piece| piece.at <= part.start).checked_sub(1)?;
        let piece = self.pieces[last];
        let was = piece.was? + (part.start - piece.at);
        (part.end <= piece.at + piece.len).then(|| was..was + part.len())
    }

    /// What each edit did, with the line in the text as it is now.
    fn changes(&self, edits: &[Edit]) -> Vec<Changed> {
        let one = |(edit, start): (&Edit, &usize)| Changed {
            line: line(&self.text, *start),
            old: cut(&edit.old),
            new: cut(&edit.new),
        };
        edits.iter().zip(&self.starts).map(one).collect()
    }

    /// The table that this text is now. A cell that did not change keeps its value, because CSV does not say what is a
    /// number.
    fn table(&self, old: &Table, csv: &str) -> Option<Table> {
        let mut before = cells(csv)?.into_iter();
        let same_names = before.next()?.iter().map(|(name, _)| name).eq(&old.columns);
        let before: Vec<_> = before.collect();
        if !same_names || before.len() != old.rows.len() {
            return None;
        }
        let mut stood = BTreeMap::new();
        for ((_, at), value) in before.iter().flatten().zip(old.rows.iter().flatten()) {
            stood.insert((at.start, at.end), value);
        }
        let mut now = cells(&self.text)?.into_iter();
        let columns: Vec<String> = now.next()?.into_iter().map(|(name, _)| name).collect();
        let now: Vec<_> = now.collect();
        if now.iter().any(|row| row.len() != columns.len()) {
            return None;
        }
        let has_same_shape = now.len() == before.len() && columns.len() == old.columns.len();
        let filled = |value: &&Value| !matches!(value, Value::Null) && value.as_str() != Some("");
        let holds_numbers: Vec<bool> = columns
            .iter()
            .map(|name| {
                let place = old.columns.iter().position(|old| old == name);
                let all = || old.rows.iter().filter_map(|row| row.get(place?)).filter(filled);
                all().next().is_some() && all().all(Value::is_number)
            })
            .collect();
        let value = |(row, column): (usize, usize), (text, at): Cell| {
            if let Some(value) = self.was(&at).and_then(|was| stood.get(&(was.start, was.end))) {
                return (*value).clone();
            }
            if has_same_shape && before[row][column].0 == text {
                return old.rows[row][column].clone();
            }
            let number = text.parse::<Number>().ok().filter(|number| number.to_string() == text);
            match number.filter(|_| holds_numbers[column]) {
                Some(number) => Value::Number(number),
                None => Value::String(text),
            }
        };
        let rows = now.into_iter().enumerate().map(|(row, all)| {
            all.into_iter().enumerate().map(|(column, cell)| value((row, column), cell)).collect()
        });
        Some(Table { rows: rows.collect(), columns })
    }
}

/// The only place where these words stand, or why they cannot be changed.
pub(crate) fn once(text: &str, old: &str, new: &str) -> Result<usize, String> {
    if old.is_empty() {
        return Err("it has no old words: give those that stand there. Nothing was written".into());
    }
    if old == new {
        return Err(
            "the old words and the new ones are the same: leave this edit out. Nothing was written".into()
        );
    }
    let Some(first) = text.find(old) else {
        let hint = nearly(text, old).map_or_else(
            || {
                "Read the page again. Copy the words as they stand there after the edits before this one"
                    .into()
            },
            |(line, how)| {
                format!("They stand in line {line} with other {how}: copy them exactly as they are there")
            },
        );
        return Err(format!("the old words are not there, so nothing was written. {hint}"));
    };
    let next = |from: usize| {
        // Places that overlap count too, so this goes on one letter later.
        let from = from + text[from..].chars().next().map_or(1, char::len_utf8);
        text[from..].find(old).map(|found| from + found)
    };
    let places: Vec<usize> =
        std::iter::successors(Some(first), |&place| next(place)).take(NAMED + 1).collect();
    if places.len() == 1 {
        return Ok(first);
    }
    let mut lines: Vec<usize> = places.iter().take(NAMED).map(|&place| line(text, place)).collect();
    lines.dedup();
    let named: Vec<String> = lines.iter().map(ToString::to_string).collect();
    let named = match (named.as_slice(), places.len() > NAMED) {
        ([one], _) => format!("line {one}"),
        (some, true) => format!("lines {} and others", some.join(", ")),
        ([some @ .., last], false) => format!("lines {} and {last}", some.join(", ")),
        ([], _) => String::new(),
    };
    Err(format!(
        "the old words stand there more than once, in {named}: nothing was written. Give more of the words around \
         the right place, in the old words and in the new ones"
    ))
}

/// The line of words that are there but not byte for byte, and how they differ.
fn nearly(text: &str, old: &str) -> Option<(usize, &'static str)> {
    let spaces = among(text, old).map(|line| (line, "spaces or line ends"));
    // An accent can be a part of its letter or a mark after it, and both look the same.
    spaces.or_else(|| among(&plain(text), &plain(old)).map(|line| (line, "accents or capitals")))
}

/// The line of these words, whatever spaces and line ends are between them.
fn among(text: &str, old: &str) -> Option<usize> {
    let words: Vec<&str> = old.split_whitespace().collect();
    if words.is_empty() {
        return None;
    }
    let mut plain = String::with_capacity(text.len());
    let mut lines = Vec::new();
    for (number, line) in (1..).zip(text.split('\n')) {
        for word in line.split_whitespace() {
            lines.push((plain.len(), number));
            plain.push_str(word);
            plain.push(' ');
        }
    }
    let found = plain.find(&words.join(" "))?;
    let before = lines.partition_point(|(start, _)| *start <= found);
    lines.get(before.checked_sub(1)?).map(|(_, line)| *line)
}

fn line(text: &str, place: usize) -> usize {
    1 + text.as_bytes()[..place].iter().filter(|byte| **byte == b'\n').count()
}

fn cut(words: &str) -> String {
    match words.char_indices().nth(SHOWN) {
        Some((end, _)) => format!("{}…", &words[..end]),
        None => words.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn edit(old: &str, new: &str) -> Edit {
        Edit { old: old.into(), new: new.into() }
    }

    /// Numbers that are the same in every run.
    struct Dice(u64);

    impl Dice {
        fn below(&mut self, end: usize) -> usize {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(self.0 >> 33).unwrap_or_default() % end
        }
    }

    /// Every letter of the first text is another one, so each letter says where it stood.
    #[test]
    fn every_part_knows_where_it_stood() {
        let mut dice = Dice(7);
        for _ in 0..3_000 {
            let mut fresh = (0x4e00..).filter_map(char::from_u32);
            let first: Vec<char> = fresh.by_ref().take(12).collect();
            let text: String = first.iter().collect();
            let (mut now, mut edits) = (first.clone(), Vec::new());
            for _ in 0..dice.below(5) {
                if now.is_empty() {
                    break;
                }
                let start = dice.below(now.len());
                let end = start + 1 + dice.below(now.len() - start);
                let old: String = now[start..end].iter().collect();
                let mut new: Vec<char> = fresh.by_ref().take(dice.below(4)).collect();
                // Often the new words keep one of the old ones at an end.
                match dice.below(3) {
                    0 => new.insert(0, now[start]),
                    1 => new.push(now[end - 1]),
                    _ => {}
                }
                edits.push(edit(&old, &new.iter().collect::<String>()));
                if edits.last().is_some_and(|edit| edit.old == edit.new) {
                    edits.pop();
                    continue;
                }
                now.splice(start..end, new);
            }
            let done = Edits::on(&text, &edits).unwrap();
            assert_eq!(done.text, now.iter().collect::<String>());
            assert_eq!(done.pieces.iter().map(|piece| piece.len).sum::<usize>(), done.text.len());
            for (place, letter) in done.text.char_indices() {
                let was = done.was(&(place..place + letter.len_utf8()));
                let stood = text.find(letter).map(|at| at..at + letter.len_utf8());
                assert_eq!(was, stood, "{text} {edits:?} {letter}");
            }
        }
    }

    /// Any one cell of any table changes, with more or less of its row around it, and no other value does.
    #[test]
    fn no_other_cell_changes() {
        let values = [json!("a"), json!(""), json!(null), json!(7), json!("7"), json!(1.5), json!(true)];
        let more =
            [json!("x, y"), json!("say \"no\""), json!(" a "), json!("two\nlines"), json!("é"), json!(-3)];
        let values: Vec<Value> = values.into_iter().chain(more).collect();
        let mut dice = Dice(11);
        for _ in 0..3_000 {
            let (width, height) = (1 + dice.below(4), 1 + dice.below(5));
            let mut row = |_| (0..width).map(|_| values[dice.below(values.len())].clone()).collect();
            let rows: Vec<Vec<Value>> = (0..height).map(&mut row).collect();
            let old = Table { columns: (0..width).map(|name| format!("c{name}")).collect(), rows };
            let (row, column) = (dice.below(height), dice.below(width));
            let mut new = old.clone();
            new.rows[row][column] = json!("new");
            let (before, after) = (to_csv(&old), to_csv(&new));
            let line = |table: &Table| {
                let one = Table { columns: Vec::new(), rows: vec![table.rows[row].clone()] };
                to_csv(&one)[1..].to_owned()
            };
            // The whole row if it is there once, else all of the table.
            let pair = if before.matches(&line(&old)).count() == 1 {
                edit(&line(&old), &line(&new))
            } else {
                edit(&before, &after)
            };
            let Ok(done) = Edits::on(&before, &[pair]) else { panic!("{before}") };
            assert_eq!(done.text, after);
            assert_eq!(done.table(&old, &before), Some(new), "{before}");
        }
    }

    #[test]
    fn a_new_cell_is_a_number_only_among_numbers() {
        let old = Table {
            columns: vec!["n".into(), "mixed".into(), "none".into()],
            rows: vec![vec![json!(1), json!(1), json!(null)], vec![json!(null), json!("b"), json!("")]],
        };
        let csv = to_csv(&old);
        let last = |row: &str| {
            let done = Edits::on(&csv, &[edit(",b,\n", &format!(",b,\n{row}\n"))]).unwrap();
            json!(done.table(&old, &csv).unwrap().rows[2])
        };
        assert_eq!(last("2,2,2"), json!([2, "2", "2"]));
        for text in ["007", "1.50", "1e3", " 2", "", "NaN", "1_0"] {
            assert_eq!(last(&format!("{text},x,x"))[0], json!(text), "it stays as it was written");
        }
        assert_eq!(last("-2.5,x,x")[0], json!(-2.5));
        // The cell between two new ones is a number among words, and stays one.
        let table = Edits::on(&csv, &[edit("1,1,\n", "2,1,x\n")]).unwrap().table(&old, &csv).unwrap();
        assert_eq!(json!(table.rows[0]), json!([2, 1, "x"]));
        // A column that goes away takes only its own cells.
        let all = [edit("n,mixed", "n"), edit("1,1,", "1,"), edit(",b,", ",")];
        let table = Edits::on(&csv, &all).unwrap().table(&old, &csv).unwrap();
        assert_eq!(json!(table.rows), json!([[1, null], [null, ""]]));
    }

    #[test]
    fn words_nearly_there_are_named_by_their_line() {
        assert_eq!(nearly("a\r\nb  c\r\nd", "b c\nd"), Some((2, "spaces or line ends")));
        assert_eq!(nearly("a\nbc d", "C d"), Some((2, "accents or capitals")));
        assert_eq!(nearly("a b", "b a"), None);
        assert_eq!(nearly("a b", " \n"), None);
        assert_eq!(once("éé", "é", "e").unwrap_err().matches("line 1").count(), 1);
    }

    /// The largest page that can be stored, with the words that take longest to look for.
    #[test]
    fn a_large_page_takes_no_long_time() {
        let text = "a".repeat(2_000_000);
        let started = std::time::Instant::now();
        assert!(Edits::on(&text, &[edit(&text[..900_000], "b")]).is_err());
        assert!(started.elapsed().as_secs() < 5, "{:?}", started.elapsed());
    }
}
