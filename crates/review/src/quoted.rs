//! Words in a page that come from another fact, in the shape of the editor: where they stand, how a new value shows
//! there, and how it gets into the stored text.

use std::ops::Range;

use factkeep_contract::{Body, Cite, Place};
use factkeep_core::{Block, Grid, Shape, Spot, find};
use serde_json::{Value, json};

use crate::editor::{from_editor, unboxed, with_boxes};

/// A new value for the words of one citation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct New {
    /// Which citation, by its place in the list.
    pub cite: usize,
    /// Which part of its words changes, in bytes, and what stands there now. Without it, only the mark is shown.
    pub now: Option<(Range<usize>, String)>,
}

/// The words of each citation, or nothing where they cannot be found.
#[must_use]
pub fn quoted(text: &str, cites: &[Cite]) -> Vec<Option<String>> {
    let lines = Lines::of(&unboxed(text));
    let words = |cite| lines.spot(cite).map(|at| lines.texts[at.line][at.range].to_owned());
    cites.iter().map(words).collect()
}

/// The page for a reader, with the new values in it. Each has the mark `value`, with the number of its citation and the
/// words that are stored. Also says which citations have such a mark.
#[must_use]
pub fn with_new(text: &str, cites: &[Cite], news: &[New]) -> (Value, Vec<usize>) {
    let mut doc = unboxed(text);
    let lines = Lines::of(&doc);
    let mut shown = Vec::new();
    let mut taken: Vec<At> = Vec::new();
    let mut changes = Vec::new();
    for New { cite, now } in news {
        let Some(spot) = cites.get(*cite).and_then(|cite| lines.spot(cite)) else { continue };
        let (at, now) = match now {
            Some((part, now)) => (spot.part(part), now.clone()),
            None => (spot.clone(), lines.texts[spot.line][spot.range].to_owned()),
        };
        if !taken.iter().any(|other| other.overlaps(&at)) {
            taken.push(at.clone());
            changes.push((at, *cite, now));
        }
    }
    // From the end, so that no change moves the place of another.
    changes.sort_by_key(|(at, ..)| std::cmp::Reverse((at.line, at.range.start)));
    for (at, cite, now) in changes {
        let mark =
            |stored: &str| json!({"type": "value", "attrs": {"cite": cite, "shown": now, "stored": stored}});
        if with_line(&mut doc, at.line, |words| put(words, &at.range, &now, Some(&mark))) {
            shown.push(cite);
        }
    }
    shown.sort_unstable();
    (with_boxes(doc), shown)
}

/// The stored text with the new values in it, and the citations that go with it. Every other
/// part of the page stays as it is, byte for byte. `None` if one
/// of them cannot be written, or a citation would lose its place.
#[must_use]
pub fn renew(text: &str, cites: &[Cite], news: &[New]) -> Option<(String, Vec<Cite>)> {
    let before = unboxed(text);
    let lines = Lines::of(&before);
    let mut changes: Vec<(At, String)> = Vec::new();
    for New { cite, now } in news {
        let (part, now) = now.clone()?;
        let at = lines.spot(cites.get(*cite)?)?.part(&part);
        match changes.iter().find(|(other, _)| other.overlaps(&at)) {
            // Two citations of the same words can say the same.
            Some((other, said)) if *other == at && *said == now => {}
            Some(_) => return None,
            None => changes.push((at, now)),
        }
    }
    changes.sort_by_key(|(at, _)| std::cmp::Reverse((at.line, at.range.start)));
    let mut after = before.clone();
    for (at, now) in &changes {
        if !with_line(&mut after, at.line, |words| put(words, &at.range, now, None)) {
            return None;
        }
    }
    let new = Lines::of(&after);
    let moved = |cite: &Cite| {
        let Some(spot) = lines.spot(cite) else { return Some(cite.clone()) };
        new.named(&spot.after(&changes)?, &cite.at).map(|at| Cite { at, key: cite.key.clone() })
    };
    let new_cites: Vec<Cite> = cites.iter().map(moved).collect::<Option<_>>()?;
    let parts = |doc: &Value| doc["content"].as_array().cloned().unwrap_or_default();
    let left = parts(&before).into_iter().zip(parts(&after)).enumerate();
    let left =
        left.map(
            |(number, (old, new))| {
                if old == new { json!({"same": number}) } else { json!({"was": number, "node": new}) }
            },
        );
    let new_text = from_editor(text, &left.collect()).ok()?;
    // Whatever was overlooked above, no citation is lost.
    let wanted = |cite| Some(new.texts.get(new.spot(cite)?.line)?.get(new.spot(cite)?.range)?.to_owned());
    let found = quoted(&new_text, &new_cites);
    let is_there = cites.iter().zip(&new_cites).zip(found);
    let is_there = is_there
        .into_iter()
        .all(|((old, new), found)| lines.spot(old).is_none() || found.is_some() && found == wanted(new));
    is_there.then_some((new_text, new_cites))
}

/// A part of one line of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
struct At {
    line: usize,
    range: Range<usize>,
}

impl At {
    fn part(&self, part: &Range<usize>) -> Self {
        let start = self.range.start;
        Self { line: self.line, range: start + part.start..start + part.end }
    }

    fn overlaps(&self, other: &Self) -> bool {
        self.line == other.line && self.range.start < other.range.end && other.range.start < self.range.end
    }

    /// Where it stands after these changes.
    fn after(&self, changes: &[(Self, String)]) -> Option<Self> {
        let Range { mut start, mut end } = self.range.clone();
        for (at, now) in changes.iter().filter(|(at, _)| at.line == self.line) {
            let (old, new) = (at.range.len(), now.len());
            if at.range.end <= self.range.start {
                start = start + new - old;
                end = end + new - old;
            } else if self.range.start <= at.range.start && at.range.end <= self.range.end {
                end = end + new - old;
            } else if at.range.start < self.range.end {
                return None;
            }
        }
        Some(Self { line: self.line, range: start..end })
    }
}

/// The lines of a page in their order, and the same as blocks, in which a place can be found.
#[derive(Default)]
struct Lines {
    texts: Vec<String>,
    blocks: Vec<Block>,
    /// For each block its line, or for a table the lines of each row.
    of: Vec<Of>,
}

enum Of {
    Line(usize),
    Rows(Vec<Vec<usize>>),
}

impl Lines {
    fn of(doc: &Value) -> Self {
        let mut lines = Self::default();
        lines.read(doc, &mut None);
        lines
    }

    fn read(&mut self, node: &Value, heading: &mut Option<String>) {
        let inside = node["content"].as_array().map_or(&[][..], Vec::as_slice);
        match node["type"].as_str() {
            Some("paragraph" | "heading") => {
                let text = said(inside);
                if node["type"] == "heading" {
                    *heading = Some(text.clone());
                }
                self.of.push(Of::Line(self.texts.len()));
                self.texts.push(text.clone());
                self.blocks.push(Block { shape: Shape::Paragraph, text, marks: Vec::new() });
            }
            Some("table") => self.table(inside, heading.as_ref()),
            // Nothing in code or in what we do not know comes from a fact.
            Some("codeBlock") => {}
            _ => inside.iter().for_each(|node| self.read(node, heading)),
        }
    }

    fn table(&mut self, rows: &[Value], heading: Option<&String>) {
        let mut grid: Vec<Vec<String>> = Vec::new();
        let mut of = Vec::new();
        for row in rows {
            let (mut cells, mut lines) = (Vec::new(), Vec::new());
            for cell in row["content"].as_array().into_iter().flatten() {
                let text = said(cell["content"][0]["content"].as_array().map_or(&[], Vec::as_slice));
                lines.push(self.texts.len());
                self.texts.push(text.clone());
                cells.push(text);
            }
            grid.push(cells);
            of.push(lines);
        }
        if grid.is_empty() {
            return;
        }
        let columns = grid.remove(0);
        of.remove(0);
        grid.iter_mut().for_each(|row| row.resize(columns.len(), String::new()));
        let shape = Shape::Table(Grid { heading: heading.cloned(), columns, rows: grid });
        self.blocks.push(Block { shape, text: String::new(), marks: Vec::new() });
        self.of.push(Of::Rows(of));
    }

    fn spot(&self, cite: &Cite) -> Option<At> {
        match find(&Body::Markdown(String::new()), &self.blocks, &cite.at)?.spot {
            Spot::Text { block, range } => match self.of[block] {
                Of::Line(line) => Some(At { line, range }),
                Of::Rows(_) => None,
            },
            Spot::Cell { block, row, column } => match &self.of[block] {
                Of::Rows(rows) => {
                    let line = *rows.get(row)?.get(column)?;
                    Some(At { line, range: 0..self.texts[line].len() })
                }
                Of::Line(_) => None,
            },
            Spot::Element => None,
        }
    }

    /// The name of this place, with as much around it as the old name had.
    fn named(&self, at: &At, old: &Place) -> Option<Place> {
        let text = self.texts.get(at.line)?;
        Some(match old {
            Place::Passage { before, after, .. } => {
                let (left, right) = (text.get(..at.range.start)?, text.get(at.range.end..)?);
                let skip = left.chars().count().saturating_sub(before.chars().count());
                Place::Passage {
                    quote: text.get(at.range.clone())?.to_owned(),
                    before: left.chars().skip(skip).collect(),
                    after: right.chars().take(after.chars().count()).collect(),
                }
            }
            Place::Cell { column, heading, .. } => {
                let (block, line) = self.of.iter().enumerate().find_map(|(block, of)| match of {
                    Of::Rows(rows) => {
                        Some((block, *rows.iter().find(|row| row.contains(&at.line))?.first()?))
                    }
                    Of::Line(_) => None,
                })?;
                let Shape::Table(grid) = &self.blocks[block].shape else { return None };
                let heading = heading.as_ref().and(grid.heading.clone());
                Place::Cell { row: self.texts[line].clone(), column: column.clone(), heading }
            }
            Place::Element(_) => return None,
        })
    }
}

/// What a reader reads in some words.
fn said(words: &[Value]) -> String {
    words.iter().map(says).collect()
}

fn says(word: &Value) -> &str {
    match word["type"].as_str() {
        Some("text") => word["text"].as_str().unwrap_or_default(),
        Some("wrap") => " ",
        Some("hardBreak") => "\n",
        _ => word["attrs"]["text"].as_str().unwrap_or_default(),
    }
}

/// Changes the words of the line with this number, counted as [`Lines`] counts them.
fn with_line(doc: &mut Value, number: usize, change: impl FnOnce(&mut Vec<Value>) -> bool) -> bool {
    fn seek<'a>(node: &'a mut Value, left: &mut usize) -> Option<&'a mut Value> {
        match node["type"].as_str() {
            Some("paragraph" | "heading") => {
                if *left == 0 {
                    return Some(node);
                }
                *left -= 1;
                None
            }
            Some("codeBlock") => None,
            _ => node.get_mut("content")?.as_array_mut()?.iter_mut().find_map(|node| seek(node, left)),
        }
    }
    let mut left = number;
    let line = seek(doc, &mut left).and_then(|line| line.get_mut("content")?.as_array_mut());
    line.is_some_and(change)
}

/// Puts other words in a part of a line, which look like those that stood there. Says whether it could: the part must
/// not go over words that look different, or that the editor does not know.
fn put(words: &mut Vec<Value>, at: &Range<usize>, now: &str, mark: Option<&dyn Fn(&str) -> Value>) -> bool {
    let mut start = 0;
    for number in 0..words.len() {
        let text = says(&words[number]).to_owned();
        let end = start + text.len();
        if start <= at.start && at.end <= end {
            if words[number]["type"] != "text" {
                return false;
            }
            let (from, to) = (at.start - start, at.end - start);
            let like = |text: &str| {
                let mut word = words[number].clone();
                word["text"] = text.into();
                word
            };
            let Some(mark) = mark else {
                words[number] = like(&format!("{}{now}{}", &text[..from], &text[to..]));
                return true;
            };
            let mut new = like(now);
            let mark = mark(&text[from..to]);
            match new.get_mut("marks").and_then(Value::as_array_mut) {
                Some(marks) => marks.push(mark),
                None => new["marks"] = json!([mark]),
            }
            let around = [like(&text[..from]), new, like(&text[to..])];
            words.splice(number..=number, around.into_iter().filter(|word| word["text"] != ""));
            return true;
        }
        start = end;
    }
    false
}
