//! A table as CSV, and back.

use std::collections::BTreeMap;
use std::ops::Range;

use factkeep_contract::Table;
use factkeep_core::WordEdits;
use serde_json::{Number, Value};

/// A table as CSV. The first row has the names of the columns.
pub fn to_csv(table: &Table) -> String {
    let row = |cells: Vec<String>| {
        let quoted = |cell: &String| {
            let plain = !cell.contains([',', '"', '\n', '\r']) && cell.trim() == cell;
            // A row of one empty cell would else be an empty line, which is no row.
            let plain = plain && !(cells.len() == 1 && cell.is_empty());
            if plain { cell.clone() } else { format!("\"{}\"", cell.replace('"', "\"\"")) }
        };
        cells.iter().map(quoted).collect::<Vec<_>>().join(",") + "\n"
    };
    let cell = |cell: &Value| match cell {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    let rows = table.rows.iter().map(|cells| row(cells.iter().map(cell).collect()));
    std::iter::once(row(table.columns.clone())).chain(rows).collect()
}

/// Reads a table whose rows all have a cell for each column. Every cell stays text, so `007` is not 7.
pub fn from_csv(text: &str) -> Option<Table> {
    let mut rows = cells(text)?.into_iter().map(|row| row.into_iter().map(|(cell, _)| cell));
    let columns: Vec<String> = rows.next()?.collect();
    let rows: Vec<Vec<Value>> = rows.map(|row| row.map(Value::String).collect()).collect();
    rows.iter().all(|row| row.len() == columns.len()).then_some(Table { columns, rows })
}

/// The words of a cell, and where it stands in the text with its quotes.
type Cell = (String, Range<usize>);

/// The cells of each row. Rows need not have the same length.
fn cells(text: &str) -> Option<Vec<Vec<Cell>>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut letters = text.char_indices().peekable();
    letters.next_if(|(_, c)| *c == '\u{feff}');
    while let Some(&(start, _)) = letters.peek() {
        let mut cell = String::new();
        let quoted = letters.next_if(|(_, c)| *c == '"').is_some();
        if quoted {
            loop {
                match letters.next()?.1 {
                    '"' if letters.next_if(|(_, c)| *c == '"').is_none() => break,
                    letter => cell.push(letter),
                }
            }
        }
        while let Some((_, letter)) = letters.next_if(|(_, c)| !",\r\n".contains(*c)) {
            if quoted || letter == '"' {
                return None;
            }
            cell.push(letter);
        }
        let end = letters.peek().map_or(text.len(), |(end, _)| *end);
        let empty_line = row.is_empty() && cell.is_empty() && !quoted;
        row.push((cell, start..end));
        match letters.next().map(|(_, c)| c) {
            // What follows the last comma is a cell, also at the end of the text.
            Some(',') if letters.peek().is_none() => row.push((String::new(), text.len()..text.len())),
            Some(',') => continue,
            Some('\r') if letters.next_if(|(_, c)| *c == '\n').is_none() => return None,
            _ => {}
        }
        let row = std::mem::take(&mut row);
        if !empty_line {
            rows.push(row);
        }
    }
    Some(rows)
}

/// The table that `csv`, which is `old`, is after these edits. A cell that did not change keeps its value, because CSV does not say what is a
/// number.
pub(crate) fn edited(done: &WordEdits, old: &Table, csv: &str) -> Option<Table> {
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
    let mut now = cells(&done.text)?.into_iter();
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
        if let Some(value) = done.was(&at).and_then(|was| stood.get(&(was.start, was.end))) {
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn edit(old: &str, new: &str) -> (String, String) {
        (old.into(), new.into())
    }

    fn on(text: &str, edits: &[(String, String)]) -> Result<WordEdits, (usize, String)> {
        let edits: Vec<_> = edits.iter().map(|(old, new)| (old.as_str(), new.as_str())).collect();
        WordEdits::on(text, &edits)
    }

    #[test]
    fn a_table_comes_back_as_it_was() {
        let table = Table {
            columns: vec!["name".into(), "said, \"so\"".into()],
            rows: vec![vec![json!("007"), json!("two\nlines")], vec![json!(" x "), json!("")]],
        };
        assert_eq!(from_csv(&to_csv(&table)), Some(table));
        let one = Table { columns: vec!["a".into()], rows: vec![vec![json!("")], vec![json!("b")]] };
        assert_eq!(from_csv(&to_csv(&one)), Some(one));
        let read = |text| from_csv(text).map(|table| table.rows);
        assert_eq!(
            read("\u{feff}a,b\r\n1,\r\n\r\n,2"),
            Some(vec![vec![json!("1"), json!("")], vec![json!(""), json!("2")]])
        );
        for odd in ["", "a,b\n1\n", "a\n\"open", "a\n\"x\"y\n", "a\nx\"y\n", "a\rb\r"] {
            assert_eq!(read(odd), None, "{odd:?}");
        }
    }

    /// Numbers that are the same in every run.
    struct Dice(u64);

    impl Dice {
        fn below(&mut self, end: usize) -> usize {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(self.0 >> 33).unwrap_or_default() % end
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
            let Ok(done) = on(&before, &[pair]) else { panic!("{before}") };
            assert_eq!(done.text, after);
            assert_eq!(edited(&done, &old, &before), Some(new), "{before}");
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
            let done = on(&csv, &[edit(",b,\n", &format!(",b,\n{row}\n"))]).unwrap();
            json!(edited(&done, &old, &csv).unwrap().rows[2])
        };
        assert_eq!(last("2,2,2"), json!([2, "2", "2"]));
        for text in ["007", "1.50", "1e3", " 2", "", "NaN", "1_0"] {
            assert_eq!(last(&format!("{text},x,x"))[0], json!(text), "it stays as it was written");
        }
        assert_eq!(last("-2.5,x,x")[0], json!(-2.5));
        // The cell between two new ones is a number among words, and stays one.
        let done = on(&csv, &[edit("1,1,\n", "2,1,x\n")]).unwrap();
        let table = edited(&done, &old, &csv).unwrap();
        assert_eq!(json!(table.rows[0]), json!([2, 1, "x"]));
        // A column that goes away takes only its own cells.
        let all = [edit("n,mixed", "n"), edit("1,1,", "1,"), edit(",b,", ",")];
        let table = edited(&on(&csv, &all).unwrap(), &old, &csv).unwrap();
        assert_eq!(json!(table.rows), json!([[1, null], [null, ""]]));
    }
}
