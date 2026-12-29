//! What differs between two versions of an artifact.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::time::{Duration, Instant};

use factkeep_contract::{Artifact, Body, Cite, Key, Place, Value};
use factkeep_core::{Block, Grid, Shape, Spot, find};
use similar::{Algorithm, DiffOp, capture_diff_slices_deadline};

/// One block of the newer version, or one that is gone.
#[derive(Debug, PartialEq)]
pub enum Line {
    /// Nothing changed. For a table, look at its cells.
    Same {
        old: usize,
        new: usize,
    },
    /// The same paragraph in other words.
    Changed {
        old: usize,
        new: usize,
    },
    New(usize),
    Gone(usize),
}

/// How long a comparison may take. After that, the rest counts as changed.
const PATIENCE: Duration = Duration::from_secs(1);
/// Above this many bytes, words are not compared.
const LONG: usize = 40_000;

/// What differs between two documents. The fields above a text are compared only with those of the other, and always come
/// first, in one line.
pub fn lines_apart((old, had): (&[Block], bool), (new, has): (&[Block], bool)) -> Vec<Line> {
    let first = match (had, has) {
        (true, true) if old[0] == new[0] => Some(Line::Same { old: 0, new: 0 }),
        (true, true) => Some(Line::Changed { old: 0, new: 0 }),
        (true, false) => Some(Line::Gone(0)),
        (false, true) => Some(Line::New(0)),
        (false, false) => None,
    };
    let (before, after) = (usize::from(had), usize::from(has));
    let rest = lines(&old[before..], &new[after..]).into_iter().map(|line| match line {
        Line::Same { old, new } => Line::Same { old: old + before, new: new + after },
        Line::Changed { old, new } => Line::Changed { old: old + before, new: new + after },
        Line::Gone(old) => Line::Gone(old + before),
        Line::New(new) => Line::New(new + after),
    });
    first.into_iter().chain(rest).collect()
}

pub fn lines(old: &[Block], new: &[Block]) -> Vec<Line> {
    let deadline = Instant::now() + PATIENCE;
    let (before, after) = (names(old), names(new));
    let ops = capture_diff_slices_deadline(Algorithm::Myers, &before, &after, Some(deadline));
    let mut lines = Vec::new();
    for op in ops {
        match op {
            DiffOp::Equal { old_index, new_index, len } => {
                lines.extend((0..len).map(|n| Line::Same { old: old_index + n, new: new_index + n }));
            }
            DiffOp::Delete { old_index, old_len, .. } => {
                lines.extend((old_index..old_index + old_len).map(Line::Gone));
            }
            DiffOp::Insert { new_index, new_len, .. } => {
                lines.extend((new_index..new_index + new_len).map(Line::New));
            }
            DiffOp::Replace { old_index, old_len, new_index, new_len } => {
                let (from, to) = (old_index..old_index + old_len, new_index..new_index + new_len);
                pair(old, new, from, to, deadline, &mut lines);
            }
        }
    }
    lines
}

/// What makes two blocks the same one. A table and a chart are known by where they stand, not by their numbers, so
/// that a table with one new cell is still that table.
fn names(blocks: &[Block]) -> Vec<String> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let name = |block: &Block| {
        let place = match &block.shape {
            Shape::Table(grid) => format!("table under {:?}", grid.heading),
            Shape::Chart(chart) => format!("chart of {:?} by {:?}", chart.value, chart.label),
            _ => return format!("{block:?}"),
        };
        let nth = seen.entry(place.clone()).or_default();
        *nth += 1;
        format!("{place}, number {nth}")
    };
    blocks.iter().map(name).collect()
}

/// Matches old and new blocks in order: each old one with the next new one that shares enough words.
fn pair(
    old: &[Block],
    new: &[Block],
    from: Range<usize>,
    mut to: Range<usize>,
    deadline: Instant,
    lines: &mut Vec<Line>,
) {
    /// How many new blocks to look at for each old one.
    const REACH: usize = 8;
    for before in from {
        let near = to.start..to.end.min(to.start + REACH);
        match near.into_iter().find(|&after| alike(&old[before], &new[after], deadline)) {
            Some(after) => {
                lines.extend((to.start..after).map(Line::New));
                lines.push(Line::Changed { old: before, new: after });
                to.start = after + 1;
            }
            None => lines.push(Line::Gone(before)),
        }
    }
    lines.extend(to.map(Line::New));
}

fn alike(old: &Block, new: &Block, deadline: Instant) -> bool {
    match (&old.shape, &new.shape) {
        (Shape::Table(old), Shape::Table(new)) => old.columns == new.columns,
        (Shape::Table(_) | Shape::Chart(_) | Shape::Rule, _)
        | (_, Shape::Table(_) | Shape::Chart(_) | Shape::Rule) => false,
        _ => {
            let whole = old.text.len() + new.text.len();
            let (ins, del) = words(&old.text, &new.text, deadline);
            let changed: usize = ins.iter().chain(&del).map(|range| range.len()).sum();
            changed * 3 < whole * 2
        }
    }
}

/// The parts of `new` that were added and the parts of `old` that are gone, in bytes.
pub fn words(old: &str, new: &str, deadline: Instant) -> (Vec<Range<usize>>, Vec<Range<usize>>) {
    if old.len() + new.len() > LONG {
        let whole = |text: &str| std::iter::once(0..text.len()).collect();
        return (whole(new), whole(old));
    }
    let (before, after) = (split(old), split(new));
    let texts = |text: &'_ str, parts: &[Range<usize>]| -> Vec<String> {
        parts.iter().map(|part| text[part.clone()].to_owned()).collect()
    };
    let ops = capture_diff_slices_deadline(
        Algorithm::Myers,
        &texts(old, &before),
        &texts(new, &after),
        Some(deadline),
    );
    let (mut ins, mut del) = (Vec::new(), Vec::new());
    for op in ops.iter().filter(|op| !matches!(op, DiffOp::Equal { .. })) {
        join(new, &mut ins, &after[op.new_range()]);
        join(old, &mut del, &before[op.old_range()]);
    }
    (ins, del)
}

pub fn words_soon(old: &str, new: &str) -> (Vec<Range<usize>>, Vec<Range<usize>>) {
    words(old, new, Instant::now() + PATIENCE)
}

/// Words, spaces and the marks around words. `41,200` stays whole.
fn split(text: &str) -> Vec<Range<usize>> {
    let mut parts: Vec<Range<usize>> = Vec::new();
    let mut start = 0;
    for piece in text.split_inclusive(char::is_whitespace) {
        let word = piece.trim_end();
        let bare = word.trim_matches(|c: char| !c.is_alphanumeric());
        let lead = if bare.is_empty() {
            word.len()
        } else {
            word.len() - word.trim_start_matches(|c: char| !c.is_alphanumeric()).len()
        };
        let ends = [start + lead, start + lead + bare.len(), start + word.len(), start + piece.len()];
        for end in ends {
            if end > start {
                parts.push(start..end);
                start = end;
            }
        }
    }
    parts
}

/// Adds parts, and closes a gap that is only a space, so that three changed words are one change.
fn join(text: &str, ranges: &mut Vec<Range<usize>>, parts: &[Range<usize>]) {
    let (Some(first), Some(last)) = (parts.first(), parts.last()) else { return };
    match ranges.last_mut() {
        Some(before) if text[before.end..first.start].trim().is_empty() => before.end = last.end,
        _ => ranges.push(first.start..last.end),
    }
}

/// What differs between two versions of one table, by row and column name.
#[derive(Debug, Default, PartialEq)]
pub struct Cells {
    /// Row, column and what stood there before.
    pub changed: Vec<(usize, usize, String)>,
    /// Rows that were not there.
    pub new_rows: Vec<usize>,
    /// Rows that are gone.
    pub gone_rows: Vec<Vec<String>>,
    /// Columns that were not there.
    pub new_columns: Vec<usize>,
    /// The names of columns that are gone.
    pub gone_columns: Vec<String>,
    /// What stands in another order: rows, columns or both.
    pub reordered: Option<&'static str>,
}

impl Cells {
    pub fn is_same(&self) -> bool {
        *self == Self::default()
    }
}

/// The same rows and the same columns of two versions of a table, each as its old and its new place.
struct Pairs {
    rows: Vec<(usize, usize)>,
    columns: Vec<(usize, usize)>,
}

fn pairs(old: &Grid, new: &Grid) -> Pairs {
    let match_up = |old: Vec<(String, usize)>, new: Vec<(String, usize)>| {
        let places: HashMap<_, _> = old.into_iter().enumerate().map(|(at, name)| (name, at)).collect();
        new.iter().enumerate().filter_map(|(at, name)| Some((*places.get(name)?, at))).collect()
    };
    let rows = |grid: &Grid| numbered(grid.rows.iter().map(|row| row.first().cloned().unwrap_or_default()));
    let columns = |grid: &Grid| numbered(grid.columns.iter().cloned());
    Pairs { rows: match_up(rows(old), rows(new)), columns: match_up(columns(old), columns(new)) }
}

pub fn cells(old: &Grid, new: &Grid) -> Cells {
    let Pairs { rows, columns } = pairs(old, new);
    let mut found = Cells::default();
    for &(before, row) in &rows {
        for &(was, column) in &columns {
            let was = &old.rows[before][was];
            if *was != new.rows[row][column] {
                found.changed.push((row, column, was.clone()));
            }
        }
    }
    let missing = |known: Vec<usize>, all: usize| -> Vec<usize> {
        let known: HashSet<usize> = known.into_iter().collect();
        (0..all).filter(|at| !known.contains(at)).collect()
    };
    let (old_rows, new_rows): (Vec<_>, Vec<_>) = rows.iter().copied().unzip();
    let (old_columns, new_columns): (Vec<_>, Vec<_>) = columns.iter().copied().unzip();
    found.reordered = match (old_rows.is_sorted(), old_columns.is_sorted()) {
        (true, true) => None,
        (false, true) => Some("rows"),
        (true, false) => Some("columns"),
        (false, false) => Some("rows and columns"),
    };
    found.new_rows = missing(new_rows, new.rows.len());
    found.gone_rows =
        missing(old_rows, old.rows.len()).into_iter().map(|row| old.rows[row].clone()).collect();
    found.new_columns = missing(new_columns, new.columns.len());
    found.gone_columns =
        missing(old_columns, old.columns.len()).into_iter().map(|at| old.columns[at].clone()).collect();
    found
}

/// The values whose kind changed, such as `false` and `"false"`, as they were and as they are. Both look the same on
/// the page.
pub fn kinds(old: (&Body, &[Block]), new: (&Body, &[Block])) -> (Vec<String>, Vec<String>) {
    let mut found = (Vec::new(), Vec::new());
    match (old.0, new.0) {
        (Body::Json(was), Body::Json(now)) => differing(String::new(), was, now, &mut found),
        (Body::Table(was), Body::Table(now)) => {
            let (Some(Shape::Table(before)), Some(Shape::Table(after))) =
                (old.1.first().map(|block| &block.shape), new.1.first().map(|block| &block.shape))
            else {
                return found;
            };
            let Pairs { rows, columns } = pairs(before, after);
            for &(old_row, row) in &rows {
                for &(old_column, column) in &columns {
                    let was = was.rows.get(old_row).and_then(|row| row.get(old_column));
                    let now = now.rows.get(row).and_then(|row| row.get(column));
                    if let (Some(was), Some(now)) = (was, now) {
                        let name = after.rows[row].first().map_or("", String::as_str);
                        differing(format!("{name}, {}", after.columns[column]), was, now, &mut found);
                    }
                }
            }
        }
        _ => {}
    }
    found
}

fn differing(path: String, was: &Value, now: &Value, found: &mut (Vec<String>, Vec<String>)) {
    match (was, now) {
        (Value::Object(was), Value::Object(now)) => {
            for (name, was) in was {
                if let Some(now) = now.get(name) {
                    differing(format!("{path}/{name}"), was, now, found);
                }
            }
        }
        (Value::Array(was), Value::Array(now)) => {
            for (at, (was, now)) in was.iter().zip(now).enumerate() {
                differing(format!("{path}/{at}"), was, now, found);
            }
        }
        _ if std::mem::discriminant(was) != std::mem::discriminant(now) => {
            found.0.push(format!("{path} is {}", described(was)));
            found.1.push(format!("{path} is {}", described(now)));
        }
        _ => {}
    }
}

fn described(value: &Value) -> String {
    match value {
        Value::Object(_) => "an object".into(),
        Value::Array(_) => "a list".into(),
        Value::String(text) if text.chars().count() > 40 => "a long text".into(),
        other => other.to_string(),
    }
}

/// Whether a citation stands at other words than before. One that goes with its words, or with a number that was
/// corrected, has not moved. If time runs out, it counts as moved.
pub fn cites_moved(
    old: (&Artifact, &[Block]),
    new: (&Artifact, &[Block]),
    lines: &[Line],
    most: usize,
) -> bool {
    if old.0.cites == new.0.cites {
        return false;
    }
    if old.0.cites.len().max(new.0.cites.len()) > most {
        return true;
    }
    let deadline = Instant::now() + PATIENCE;
    let places = |(artifact, blocks): (&Artifact, &[Block])| -> Vec<(Key, Place, Option<Spot>)> {
        let spot = |at: &Place| find(&artifact.body, blocks, at).map(|found| found.spot);
        let one = |cite: &Cite| {
            // Each look at an element reads the whole page, and tells no more than its name does.
            let spot = if matches!(cite.at, Place::Element(_)) { None } else { spot(&cite.at) };
            (cite.key.clone(), cite.at.clone(), spot)
        };
        artifact.cites.iter().map(one).collect()
    };
    let (before, mut after) = (places(old), places(new));
    let block_now: HashMap<usize, usize> = lines
        .iter()
        .filter_map(|line| match *line {
            Line::Same { old, new } | Line::Changed { old, new } => Some((old, new)),
            _ => None,
        })
        .collect();
    let mut shifts: HashMap<usize, Vec<(Range<usize>, usize)>> = HashMap::new();
    let mut tables: HashMap<usize, Pairs> = HashMap::new();
    // Where each old citation would be now, if its words are still there.
    let mut rest = Vec::new();
    for (key, at, spot) in before {
        let now = match &spot {
            None => match after.iter().position(|(other, place, _)| *other == key && *place == at) {
                Some(same) => {
                    after.swap_remove(same);
                    continue;
                }
                None => return true,
            },
            Some(Spot::Text { block, range }) => block_now.get(block).and_then(|&to| {
                let kept = shifts
                    .entry(*block)
                    .or_insert_with(|| kept(&old.1[*block].text, &new.1[to].text, deadline));
                let (part, start) =
                    kept.iter().find(|(part, _)| part.start <= range.start && range.end <= part.end)?;
                let start = start + range.start - part.start;
                Some(Spot::Text { block: to, range: start..start + range.len() })
            }),
            Some(Spot::Cell { block, row, column }) => block_now.get(block).and_then(|&to| {
                let (Shape::Table(was), Shape::Table(now)) = (&old.1[*block].shape, &new.1[to].shape) else {
                    return None;
                };
                let pairs = tables.entry(*block).or_insert_with(|| pairs(was, now));
                let row = pairs.rows.iter().find(|(old, _)| old == row)?.1;
                let column = pairs.columns.iter().find(|(old, _)| old == column)?.1;
                Some(Spot::Cell { block: to, row, column })
            }),
            Some(Spot::Element) => None,
        };
        match now {
            Some(now) => {
                let same =
                    after.iter().position(|(other, _, spot)| *other == key && spot.as_ref() == Some(&now));
                match same {
                    Some(same) => drop(after.swap_remove(same)),
                    None => return true,
                }
            }
            None => rest.push((order(spot.as_ref()), key)),
        }
    }
    // The words of these are gone. The sources must still follow one another as they did.
    let mut left: Vec<_> = after.into_iter().map(|(key, _, spot)| (order(spot.as_ref()), key)).collect();
    rest.sort();
    left.sort();
    !rest.iter().map(|(_, key)| key).eq(left.iter().map(|(_, key)| key))
}

fn order(spot: Option<&Spot>) -> (usize, usize, usize) {
    match spot {
        Some(Spot::Text { block, range }) => (*block, range.start, range.end),
        Some(Spot::Cell { block, row, column }) => (*block, *row, *column),
        _ => (usize::MAX, 0, 0),
    }
}

/// The parts of `old` that are still in `new`, and where each begins there.
fn kept(old: &str, new: &str, deadline: Instant) -> Vec<(Range<usize>, usize)> {
    if old == new {
        return vec![(0..old.len(), 0)];
    }
    if old.len() + new.len() > LONG {
        return Vec::new();
    }
    let (before, after) = (split(old), split(new));
    let texts = |text: &str, parts: &[Range<usize>]| -> Vec<String> {
        parts.iter().map(|part| text[part.clone()].to_owned()).collect()
    };
    let (olds, news) = (texts(old, &before), texts(new, &after));
    let ops = capture_diff_slices_deadline(Algorithm::Myers, &olds, &news, Some(deadline));
    ops.iter()
        .filter_map(|op| match *op {
            DiffOp::Equal { old_index, new_index, len } if len > 0 => {
                Some((before[old_index].start..before[old_index + len - 1].end, after[new_index].start))
            }
            _ => None,
        })
        .collect()
}

/// Tells equal names apart by their order: the second `Search` is matched with the second `Search`.
fn numbered(names: impl Iterator<Item = String>) -> Vec<(String, usize)> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    names
        .map(|name| {
            let nth = seen.entry(name.clone()).or_default();
            *nth += 1;
            (name, *nth)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Body;
    use factkeep_core::blocks;

    use super::*;

    fn compare(old: &str, new: &str) -> Vec<Line> {
        lines(&blocks(&Body::Markdown(old.into())), &blocks(&Body::Markdown(new.into())))
    }

    /// Lines that go from above the text into the text are gone there and new here.
    #[test]
    fn the_fields_above_a_text_are_compared_apart() {
        let blocks = |text: &str| factkeep_core::blocks(&Body::Markdown(text.into()));
        let (old, new) = (blocks("---\na: 1\n---\n\nText.\n"), blocks("Text.\n\n```\na: 1\n```\n"));
        let wanted = [Line::Gone(0), Line::Same { old: 1, new: 0 }, Line::New(1)];
        assert_eq!(lines_apart((&old, true), (&new, false)), wanted);
        let back = [Line::New(0), Line::Same { old: 0, new: 1 }, Line::Gone(1)];
        assert_eq!(lines_apart((&new, false), (&old, true)), back);
        assert_eq!(lines_apart((&old, true), (&old, true))[0], Line::Same { old: 0, new: 0 });
    }

    #[test]
    fn a_reworded_paragraph_is_told_from_a_new_one() {
        let found = compare(
            "# A\n\nSearch took most of the money.\n\nThe end.",
            "# A\n\nAn opening line here.\n\nSearch took half of the money.\n\nThe end.",
        );
        let expected = [
            Line::Same { old: 0, new: 0 },
            Line::New(1),
            Line::Changed { old: 1, new: 2 },
            Line::Same { old: 2, new: 3 },
        ];
        assert_eq!(found, expected);
        assert_eq!(compare("One thing.\n\nTwo.", "Two."), [Line::Gone(0), Line::Same { old: 1, new: 0 }]);
    }

    #[test]
    fn a_number_changes_as_a_whole() {
        let (old, new) = ("It cost 41,200, more or less.", "It cost 39,800 in all, more or less.");
        let (ins, del) = words_soon(old, new);
        assert_eq!(ins.iter().map(|part| &new[part.clone()]).collect::<Vec<_>>(), ["39,800 in all"]);
        assert_eq!(del.iter().map(|part| &old[part.clone()]).collect::<Vec<_>>(), ["41,200"]);
        assert_eq!(words_soon("(a) — ạ b", "(a) — ạ b"), (vec![], vec![]));
    }

    #[test]
    fn tables_are_compared_by_name() {
        let grid = |columns: &[&str], rows: &[&[&str]]| Grid {
            heading: None,
            columns: columns.iter().map(|&name| name.into()).collect(),
            rows: rows.iter().map(|row| row.iter().map(|&cell| cell.into()).collect()).collect(),
        };
        let old = grid(
            &["Channel", "Spend", "Old"],
            &[&["Search", "1", "x"], &["Video", "2", "x"], &["TV", "3", "x"]],
        );
        let new = grid(
            &["Channel", "Days", "Spend"],
            &[&["Video", "7", "2"], &["Search", "7", "5"], &["Radio", "7", "9"]],
        );
        let expected = Cells {
            changed: vec![(1, 2, "1".into())],
            new_rows: vec![2],
            gone_rows: vec![vec!["TV".into(), "3".into(), "x".into()]],
            new_columns: vec![1],
            gone_columns: vec!["Old".into()],
            reordered: Some("rows"),
        };
        assert_eq!(cells(&old, &new), expected);
        assert!(cells(&old, &old).is_same());
    }

    #[test]
    fn a_very_long_change_ends_in_time() {
        let text = |step: usize| (0..60_000).map(|n| format!("Line {}.\n\n", n * step)).collect::<String>();
        let (old, new) = (text(3), text(7));
        let (old, new) = (blocks(&Body::Markdown(old)), blocks(&Body::Markdown(new)));
        let started = Instant::now();
        assert!(lines(&old, &new).len() >= 60_000);
        assert!(started.elapsed() < Duration::from_secs(20), "{:?}", started.elapsed());
    }
}
