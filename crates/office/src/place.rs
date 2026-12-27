use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

/// The last column of a sheet, `XFD`.
const LAST_COLUMN: u32 = 16_384;
/// The last row of a sheet.
const LAST_ROW: u32 = 1_048_576;

/// The address of a cell in its sheet, such as `B7`. Cells are in order row by row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cell {
    row: u32,
    column: u32,
}

/// Words that are no address of a cell.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is no cell: use a column and a row, such as B7, up to XFD1048576")]
pub struct InvalidCell(pub String);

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
        let invalid = || InvalidCell(text.to_owned());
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

/// The text of a Word file that a paragraph belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Area {
    /// The text itself.
    Body,
    /// The nth header.
    Header(u32),
    /// The nth footer.
    Footer(u32),
    /// The notes at the foot of a page.
    Footnotes,
    /// The notes at the end.
    Endnotes,
}

/// Where a piece stands in a file. Every number counts from 1.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// A cell of a workbook, such as `May!B7`.
    Cell {
        /// The name of the sheet.
        sheet: Arc<str>,
        /// The address in the sheet.
        cell: Cell,
    },
    /// A paragraph of a document, such as `paragraph 2`. Empty ones are counted too.
    Paragraph {
        /// The text it belongs to.
        area: Area,
        /// Its number in that text.
        number: u32,
    },
    /// A paragraph on a slide, such as `slide 2, paragraph 1`.
    Slide {
        /// The number of the slide in the show.
        slide: u32,
        /// Whether it is in the notes of the slide.
        notes: bool,
        /// Its number on the slide or in the notes.
        paragraph: u32,
    },
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cell { sheet, cell } => {
                // Excel puts such names in quotes. A name like `B7` or `2026` would else read as something else.
                let plain = sheet.chars().all(|sign| sign.is_alphanumeric() || sign == '_')
                    && !sheet.starts_with(|sign: char| sign.is_numeric())
                    && sheet.parse::<Cell>().is_err();
                if plain {
                    write!(f, "{sheet}!{cell}")
                } else {
                    write!(f, "'{}'!{cell}", sheet.replace('\'', "''"))
                }
            }
            Self::Paragraph { area, number } => {
                match area {
                    Area::Body => {}
                    Area::Header(nth) => write!(f, "header {nth}, ")?,
                    Area::Footer(nth) => write!(f, "footer {nth}, ")?,
                    Area::Footnotes => f.write_str("footnotes, ")?,
                    Area::Endnotes => f.write_str("endnotes, ")?,
                }
                write!(f, "paragraph {number}")
            }
            Self::Slide { slide, notes, paragraph } => {
                write!(f, "slide {slide}, {}paragraph {paragraph}", if *notes { "notes, " } else { "" })
            }
        }
    }
}

#[cfg(test)]
mod tests {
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
    fn a_sheet_name_is_quoted_when_it_must() {
        let place =
            |sheet: &str| Place::Cell { sheet: sheet.into(), cell: "B7".parse().unwrap() }.to_string();
        assert_eq!(place("May"), "May!B7");
        assert_eq!(place("May's sales"), "'May''s sales'!B7");
        assert_eq!(place("2026"), "'2026'!B7");
        assert_eq!(place("Q1"), "'Q1'!B7");
    }
}
