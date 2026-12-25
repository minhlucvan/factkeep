//! What differs between two versions of a work.

use std::collections::HashMap;
use std::ops::Range;
use std::time::{Duration, Instant};

use factkeep_core::{Block, Grid, Shape};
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
}

impl Cells {
    pub fn is_same(&self) -> bool {
        *self == Self::default()
    }
}

pub fn cells(old: &Grid, new: &Grid) -> Cells {
    let row_names =
        |grid: &Grid| numbered(grid.rows.iter().map(|row| row.first().cloned().unwrap_or_default()));
    let (old_rows, new_rows) = (row_names(old), row_names(new));
    let (old_columns, new_columns) =
        (numbered(old.columns.iter().cloned()), numbered(new.columns.iter().cloned()));
    let index = |names: &[(String, usize)]| -> HashMap<(String, usize), usize> {
        names.iter().cloned().enumerate().map(|(at, name)| (name, at)).collect()
    };
    let (row_at, column_at) = (index(&old_rows), index(&old_columns));
    let mut found = Cells::default();
    for (row, name) in new_rows.iter().enumerate() {
        let Some(&before) = row_at.get(name) else {
            found.new_rows.push(row);
            continue;
        };
        for (column, name) in new_columns.iter().enumerate() {
            let was = column_at.get(name).map(|&column| &old.rows[before][column]);
            if let Some(was) = was.filter(|was| **was != new.rows[row][column]) {
                found.changed.push((row, column, was.clone()));
            }
        }
    }
    let gone = |names: &[(String, usize)], now: &[(String, usize)]| -> Vec<usize> {
        let now = index(now);
        names.iter().enumerate().filter(|(_, name)| !now.contains_key(name)).map(|(at, _)| at).collect()
    };
    found.gone_rows = gone(&old_rows, &new_rows).into_iter().map(|row| old.rows[row].clone()).collect();
    found.gone_columns =
        gone(&old_columns, &new_columns).into_iter().map(|column| old.columns[column].clone()).collect();
    found.new_columns = gone(&new_columns, &old_columns);
    found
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
