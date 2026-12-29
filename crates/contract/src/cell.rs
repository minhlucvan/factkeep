//! Cells of a workbook: how one is named, and what it can be set to.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

/// The last column of a sheet, `XFD`.
const LAST_COLUMN: u32 = 16_384;
/// The last row of a sheet.
const LAST_ROW: u32 = 1_048_576;
/// Above it, a cell cannot hold every whole number.
const MOST_WHOLE: u64 = 1 << 53;

/// The address of a cell in its sheet, such as `B7`. Cells are in order row by row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cell {
    row: u32,
    column: u32,
}

/// Words that name no cell.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum InvalidCell {
    /// No sheet has such a cell.
    #[error("`{0}` is no cell: use a column and a row, such as B7, up to XFD1048576")]
    NoCell(String),
    /// The sheet is not named.
    #[error("`{0}` names no sheet: put its name before the cell, such as May!B7 or 'May 2026'!B7")]
    NoSheet(String),
}

impl Cell {
    /// The cell in this column and row, both counted from 1. `None` if a sheet has no such cell.
    pub fn new(column: u32, row: u32) -> Option<Self> {
        ((1..=LAST_COLUMN).contains(&column) && (1..=LAST_ROW).contains(&row)).then_some(Self { row, column })
    }

    /// The column, counted from 1.
    pub fn column(self) -> u32 {
        self.column
    }

    /// The row, counted from 1.
    pub fn row(self) -> u32 {
        self.row
    }
}

impl FromStr for Cell {
    type Err = InvalidCell;

    fn from_str(text: &str) -> Result<Self, InvalidCell> {
        let invalid = || InvalidCell::NoCell(text.chars().take(60).collect());
        let letters = text.bytes().take_while(u8::is_ascii_alphabetic).count();
        let (column, row) = text.split_at_checked(letters).ok_or_else(invalid)?;
        let plain = row.bytes().all(|byte| byte.is_ascii_digit()) && !row.starts_with('0');
        if !(1..=3).contains(&column.len()) || !(1..=7).contains(&row.len()) || !plain {
            return Err(invalid());
        }
        let column = column
            .bytes()
            .fold(0, |sum: u32, letter| sum * 26 + u32::from(letter.to_ascii_uppercase() - b'A') + 1);
        row.parse().ok().and_then(|row| Self::new(column, row)).ok_or_else(invalid)
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut letters = Vec::new();
        let mut rest = self.column;
        while rest > 0 {
            letters.push(char::from(b'A' + ((rest - 1) % 26) as u8));
            rest = (rest - 1) / 26;
        }
        let column: String = letters.iter().rev().collect();
        write!(f, "{column}{}", self.row)
    }
}

/// A rectangle of cells, such as `A7:B8`, or one cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CellBlock {
    first: Cell,
    last: Cell,
}

impl CellBlock {
    /// The smallest one that holds both cells.
    pub fn new(one: Cell, other: Cell) -> Self {
        Self {
            first: Cell { row: one.row.min(other.row), column: one.column.min(other.column) },
            last: Cell { row: one.row.max(other.row), column: one.column.max(other.column) },
        }
    }

    /// The smallest one that holds both blocks.
    #[must_use]
    pub fn around(self, other: Self) -> Self {
        let first = Self::new(self.first, other.first).first;
        Self { first, last: Self::new(self.last, other.last).last }
    }

    /// The cell at the top left.
    pub fn first(self) -> Cell {
        self.first
    }

    /// The cell at the bottom right.
    pub fn last(self) -> Cell {
        self.last
    }

    /// Whether the cell is in it.
    pub fn holds(self, cell: Cell) -> bool {
        (self.first.column..=self.last.column).contains(&cell.column)
            && (self.first.row..=self.last.row).contains(&cell.row)
    }
}

impl FromStr for CellBlock {
    type Err = InvalidCell;

    fn from_str(text: &str) -> Result<Self, InvalidCell> {
        let (first, last) = text.split_once(':').unwrap_or((text, text));
        Ok(Self::new(first.parse()?, last.parse()?))
    }
}

impl fmt::Display for CellBlock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.first == self.last {
            write!(f, "{}", self.first)
        } else {
            write!(f, "{}:{}", self.first, self.last)
        }
    }
}

/// The name of a sheet as it stands before the `!`. Excel puts some names in quotes: `B7` or `2026` would else read as
/// something else.
pub fn sheet_in_address(sheet: &str) -> Cow<'_, str> {
    let is_plain = sheet.chars().all(|sign| sign.is_alphanumeric() || sign == '_')
        && !sheet.starts_with(|sign: char| sign.is_numeric())
        && !sheet.is_empty()
        && sheet.parse::<Cell>().is_err();
    if is_plain { sheet.into() } else { format!("'{}'", sheet.replace('\'', "''")).into() }
}

/// Parts `'May''s sales'!B7` into the name of the sheet and what follows. Names without their quotes are fine too.
pub(crate) fn split_sheet(text: &str) -> Option<(String, &str)> {
    let (sheet, rest) = text.rsplit_once('!')?;
    let quoted = sheet.strip_prefix('\'').and_then(|sheet| sheet.strip_suffix('\''));
    let sheet = quoted.map_or_else(|| sheet.to_owned(), |sheet| sheet.replace("''", "'"));
    (!sheet.is_empty()).then_some((sheet, rest))
}

/// A cell of a workbook, such as `May!B7`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct CellAt {
    /// The name of the sheet.
    pub sheet: String,
    /// The cell in it.
    pub cell: Cell,
}

impl CellAt {
    /// The rule of its words, as a pattern for programs in other languages.
    pub const PATTERN: &str = "^.+![A-Za-z]{1,3}[1-9][0-9]{0,6}$";
}

impl FromStr for CellAt {
    type Err = InvalidCell;

    fn from_str(text: &str) -> Result<Self, InvalidCell> {
        let no_sheet = || InvalidCell::NoSheet(text.chars().take(60).collect());
        let (sheet, cell) = split_sheet(text).ok_or_else(no_sheet)?;
        Ok(Self { sheet, cell: cell.parse()? })
    }
}

impl fmt::Display for CellAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}!{}", sheet_in_address(&self.sheet), self.cell)
    }
}

impl TryFrom<String> for CellAt {
    type Error = InvalidCell;

    fn try_from(text: String) -> Result<Self, InvalidCell> {
        text.parse()
    }
}

impl From<CellAt> for String {
    fn from(at: CellAt) -> Self {
        at.to_string()
    }
}

/// By hand, because serde reads it from a text and would say no more than that.
impl JsonSchema for CellAt {
    fn schema_name() -> Cow<'static, str> {
        "CellAt".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string", "pattern": Self::PATTERN,
            "description": "A cell of a workbook with its sheet, such as `May!B7` or `'May 2026'!B7`.",
        })
    }
}

/// What a cell is set to: a number, words, or nothing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "serde_json::Value", into = "serde_json::Value")]
pub enum CellValue {
    /// A number. A day is a number too: Excel counts days, and the look of the cell makes a date of it.
    Number(f64),
    /// Words. They are never read as a number or a formula. Exactly one day, such as `2026-05-03`, becomes a date if the
    /// cell shows dates. All other words stay words.
    Words(String),
    /// Nothing. The cell keeps its look.
    Empty,
}

impl TryFrom<serde_json::Value> for CellValue {
    type Error = String;

    fn try_from(value: serde_json::Value) -> Result<Self, String> {
        use serde_json::Value as Json;
        match value {
            Json::Null => Ok(Self::Empty),
            Json::String(words) => Ok(Self::Words(words)),
            Json::Number(number) => {
                let whole = number.as_u64().or(number.as_i64().map(i64::unsigned_abs));
                let fits = whole.is_none_or(|whole| whole <= MOST_WHOLE);
                number.as_f64().filter(|number| fits && number.is_finite()).map(Self::Number).ok_or_else(
                    || format!("a cell cannot hold {number} exactly: send it as words, in quotes"),
                )
            }
            _ => Err("a cell takes a number, words, or null to empty it".into()),
        }
    }
}

impl From<CellValue> for serde_json::Value {
    fn from(value: CellValue) -> Self {
        match value {
            // Without `.0` behind a whole number.
            CellValue::Number(number) if number.fract() == 0.0 && number.abs() <= MOST_WHOLE as f64 => {
                (number as i64).into()
            }
            CellValue::Number(number) => number.into(),
            CellValue::Words(words) => words.into(),
            CellValue::Empty => Self::Null,
        }
    }
}

/// By hand, because serde reads it from any JSON.
impl JsonSchema for CellValue {
    fn schema_name() -> Cow<'static, str> {
        "CellValue".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": ["number", "string", "null"],
            "description": "What a cell is set to: a number, words, or `null` for nothing. Words are never read as a number or a \
                            formula. One day such as `2026-05-03` becomes a date if the cell shows dates.",
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_cell_reads_back_as_it_was_written() {
        for text in ["A1", "Z9", "AA10", "AZ1", "BA1", "ZZ1", "AAA1", "XFD1048576"] {
            assert_eq!(text.parse::<Cell>().unwrap().to_string(), text);
        }
        assert_eq!("b7".parse::<Cell>().unwrap().to_string(), "B7");
    }

    #[test]
    fn what_no_sheet_has_is_no_cell() {
        for text in
            ["", "B", "7", "B0", "B07", "XFE1", "A1048577", "B7:B9", "$B$7", "é1", "B 7", "AAAA1", "B-1"]
        {
            assert!(text.parse::<Cell>().is_err(), "{text}");
        }
    }

    #[test]
    fn a_block_is_the_same_from_every_corner() {
        for text in ["A7:B8", "B8:A7", "B7:A8", "a8:b7"] {
            let block: CellBlock = text.parse().unwrap();
            assert_eq!(block.to_string(), "A7:B8");
            for (cell, inside) in [("A7", true), ("B8", true), ("A6", false), ("B9", false), ("C7", false)] {
                assert_eq!(block.holds(cell.parse().unwrap()), inside, "{cell}");
            }
        }
        assert_eq!("B7".parse::<CellBlock>().unwrap().to_string(), "B7");
        for text in ["A7:", ":B8", "A7:B8:C9", "A7-B8"] {
            assert!(text.parse::<CellBlock>().is_err(), "{text}");
        }
    }

    /// Scenario: agent-documents: One address for reading and changing
    #[test]
    fn an_address_with_its_sheet_reads_back() {
        for (sheet, text) in [
            ("May", "May!B7"),
            ("May's sales", "'May''s sales'!B7"),
            ("2026", "'2026'!B7"),
            ("Q1", "'Q1'!B7"),
            ("a!b", "'a!b'!B7"),
            ("'", "''''!B7"),
            ("Übersicht", "Übersicht!B7"),
        ] {
            let at = CellAt { sheet: sheet.into(), cell: Cell::new(2, 7).unwrap() };
            assert_eq!(at.to_string(), text);
            assert_eq!(text.parse(), Ok(at));
        }
        // A name without its quotes can mean only one thing.
        assert_eq!("May 2026!B7".parse::<CellAt>().unwrap().to_string(), "'May 2026'!B7");
    }

    /// Scenario: agent-documents: An address that means nothing
    #[test]
    fn a_cell_without_its_sheet_is_refused() {
        for text in ["B7", "!B7", "''!B7"] {
            let refusal = text.parse::<CellAt>().unwrap_err().to_string();
            assert!(refusal.contains("such as May!B7"), "{refusal}");
        }
        for text in ["May!", "May!B7:B9", "May!B0"] {
            assert!(text.parse::<CellAt>().unwrap_err().to_string().contains("is no cell"), "{text}");
        }
    }

    /// Scenario: agent-documents: Nothing and no value
    #[test]
    fn a_cell_takes_a_number_words_or_nothing() {
        for (json, value) in [
            (json!(443), CellValue::Number(443.0)),
            (json!(-0.5), CellValue::Number(-0.5)),
            (json!("443"), CellValue::Words("443".into())),
            (json!(null), CellValue::Empty),
        ] {
            assert_eq!(serde_json::from_value::<CellValue>(json.clone()).unwrap(), value);
            assert_eq!(json!(value), json);
        }
        for wrong in [json!(true), json!([1]), json!({}), json!(9_007_199_254_740_993_u64)] {
            assert!(serde_json::from_value::<CellValue>(wrong.clone()).is_err(), "{wrong}");
        }
    }
}
