//! A part of a document, and one edit of it. They are the same for every kind of document and through every door.

use std::borrow::Cow;
use std::fmt;
use std::num::NonZeroU32;
use std::str::FromStr;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

use crate::cell::split_sheet;
use crate::{CellAt, CellBlock, CellValue, path_problem, sheet_in_address};

/// Some of the lines, paragraphs or slides, counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Span {
    first: NonZeroU32,
    last: NonZeroU32,
}

impl Span {
    /// From the first to the last one. `None` if the last one comes before the first.
    pub fn new(first: NonZeroU32, last: NonZeroU32) -> Option<Self> {
        (first <= last).then_some(Self { first, last })
    }

    /// The same for what a program counted. It never holds less than the first one, and no number is below 1.
    pub fn counted(first: usize, last: usize) -> Self {
        let number = |count: usize| {
            NonZeroU32::new(u32::try_from(count).unwrap_or(u32::MAX)).unwrap_or(NonZeroU32::MIN)
        };
        let first = number(first);
        Self { first, last: number(last).max(first) }
    }

    /// The first one.
    pub fn first(self) -> u32 {
        self.first.get()
    }

    /// The last one.
    pub fn last(self) -> u32 {
        self.last.get()
    }

    fn read(text: &str) -> Option<Self> {
        let number = |text: &str| {
            let plain = text.bytes().all(|byte| byte.is_ascii_digit()) && !text.starts_with('0');
            plain.then(|| text.parse().ok()).flatten()
        };
        let (first, last) = text.split_once('-').unwrap_or((text, text));
        Self::new(number(first)?, number(last)?)
    }

    fn write(self, what: &str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.first == self.last {
            write!(f, "{what} {}", self.first)
        } else {
            write!(f, "{what}s {}-{}", self.first, self.last)
        }
    }
}

/// A part of a document, as an agent asks for it. An answer names its parts with the same words.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum DocumentPart {
    /// Cells of a workbook, such as `May!A1:C20` or `May!B7`.
    Cells {
        /// The name of the sheet.
        sheet: String,
        /// The cells in it.
        cells: CellBlock,
    },
    /// What stands under a heading, up to the next one that is as high, such as `# Prices`.
    Heading(String),
    /// Lines of a text, such as `lines 200-400`.
    Lines(Span),
    /// Paragraphs of a Word file, such as `paragraphs 1-20`.
    Paragraphs(Span),
    /// Slides of a presentation, such as `slide 2`.
    Slides(Span),
}

/// Words that name no part of a document.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{0}` names no part of a document: use `# Prices` for a heading, `lines 200-400`, `May!A1:C20` for cells, \
     `paragraphs 1-20` or `slide 2`"
)]
pub struct InvalidPart(pub String);

impl DocumentPart {
    /// The rule of its words, as a pattern for programs in other languages.
    pub const PATTERN: &str = "^(#{1,6} .*\\S.*|(line|paragraph|slide)s? [1-9][0-9]*(-[1-9][0-9]*)?|\
                               .+![A-Za-z]{1,3}[1-9][0-9]{0,6}(:[A-Za-z]{1,3}[1-9][0-9]{0,6})?)$";
}

impl FromStr for DocumentPart {
    type Err = InvalidPart;

    fn from_str(text: &str) -> Result<Self, InvalidPart> {
        let invalid = || InvalidPart(text.chars().take(60).collect());
        if text.contains(['\n', '\r']) {
            return Err(invalid());
        }
        let below = text.trim_start_matches('#');
        if let 1..=6 = text.len() - below.len() {
            let words = below.strip_prefix(' ').map(str::trim).filter(|words| !words.is_empty());
            return words.map(|words| Self::Heading(words.into())).ok_or_else(invalid);
        }
        // A sheet can be called `lines 2`, and no other part has this sign.
        if let Some((sheet, cells)) = split_sheet(text) {
            return cells.parse().map(|cells| Self::Cells { sheet, cells }).map_err(|_| invalid());
        }
        let (what, span) = text.split_once(' ').ok_or_else(invalid)?;
        let span = Span::read(span).ok_or_else(invalid)?;
        match what {
            "line" | "lines" => Ok(Self::Lines(span)),
            "paragraph" | "paragraphs" => Ok(Self::Paragraphs(span)),
            "slide" | "slides" => Ok(Self::Slides(span)),
            _ => Err(invalid()),
        }
    }
}

impl fmt::Display for DocumentPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cells { sheet, cells } => write!(f, "{}!{cells}", sheet_in_address(sheet)),
            Self::Heading(words) => write!(f, "# {words}"),
            Self::Lines(span) => span.write("line", f),
            Self::Paragraphs(span) => span.write("paragraph", f),
            Self::Slides(span) => span.write("slide", f),
        }
    }
}

impl TryFrom<String> for DocumentPart {
    type Error = InvalidPart;

    fn try_from(text: String) -> Result<Self, InvalidPart> {
        text.parse()
    }
}

impl From<DocumentPart> for String {
    fn from(part: DocumentPart) -> Self {
        part.to_string()
    }
}

/// By hand, because serde reads it from a text and would say no more than that.
impl JsonSchema for DocumentPart {
    fn schema_name() -> Cow<'static, str> {
        "DocumentPart".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string", "pattern": Self::PATTERN,
            "description": "A part of a document: `# Prices` for what stands under a heading, `lines 200-400`, \
                            `May!A1:C20` for cells, `paragraphs 1-20` or `slide 2`.",
        })
    }
}

/// One edit of a document: new words for old ones, or a new value for one cell.
///
/// As JSON it is `{"old": "440 pots", "new": "443 pots"}` or `{"cell": "May!B7", "value": 443}`.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum DocumentEdit {
    /// Puts new words for old ones.
    Words {
        /// The file, if the document is a folder, such as `app.js`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file: Option<String>,
        /// The slide, in a presentation.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        slide: Option<NonZeroU32>,
        /// The old words, exactly as they stand there, and there only once.
        old: String,
        /// The new words. Empty takes the old ones out.
        new: String,
    },
    /// Sets one cell of a workbook. It keeps its look.
    Cell {
        /// The file, if the document is a folder.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file: Option<String>,
        /// The cell.
        cell: CellAt,
        /// What it holds from now on.
        value: CellValue,
    },
}

impl DocumentEdit {
    /// What makes no sense about it, whatever the document holds, and what to do instead.
    pub fn problem(&self) -> Option<String> {
        let (Self::Words { file, .. } | Self::Cell { file, .. }) = self;
        if let Some(problem) = file.as_deref().and_then(|file| path_problem([file])) {
            return Some(problem);
        }
        match self {
            Self::Words { old, .. } if old.is_empty() => {
                Some("`old` is empty: give the words to change, exactly as they stand there".into())
            }
            Self::Words { old, new, .. } if old == new => {
                Some("`new` is the same as `old`: leave this edit out".into())
            }
            Self::Cell { cell, value: CellValue::Words(words), .. } if words.starts_with('=') => {
                Some(format!(
                    "{cell} would show `{}` as words and count nothing: set the cells that the formula counts from, or \
                 change the formula in Excel",
                    words.chars().take(40).collect::<String>()
                ))
            }
            Self::Cell { cell, value: CellValue::Words(words), .. } if words.is_empty() => {
                Some(format!("the words for {cell} are empty: use `null` to empty a cell"))
            }
            _ => None,
        }
    }
}

/// By hand, because serde would only say that no form fits.
impl<'de> Deserialize<'de> for DocumentEdit {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Sent {
            file: Option<String>,
            slide: Option<NonZeroU32>,
            old: Option<String>,
            new: Option<String>,
            cell: Option<CellAt>,
            // `null` empties a cell, and no value at all is a mistake.
            #[serde(default, deserialize_with = "sent")]
            value: Option<CellValue>,
        }
        fn sent<'de, D: Deserializer<'de>>(input: D) -> Result<Option<CellValue>, D::Error> {
            CellValue::deserialize(input).map(Some)
        }
        let Sent { file, slide, old, new, cell, value } = Sent::deserialize(input)?;
        let edit = match (old, new, cell, value) {
            (Some(old), Some(new), None, None) => Self::Words { file, slide, old, new },
            (None, None, Some(cell), Some(value)) if slide.is_none() => Self::Cell { file, cell, value },
            (_, _, Some(_), None) => {
                return Err(D::Error::custom(
                    "this edit names a `cell` and no `value`: `null` empties the cell",
                ));
            }
            (_, _, None, Some(_)) => {
                return Err(D::Error::custom(
                    "this edit has a `value` and no `cell`: name it, such as May!B7",
                ));
            }
            (_, _, Some(_), _) => {
                return Err(D::Error::custom(
                    "this edit sets a cell and has more than `cell` and `value`: make two edits of it",
                ));
            }
            _ => {
                return Err(D::Error::custom(
                    "an edit has `old` and `new` for words, or `cell` and `value` for a cell of a workbook",
                ));
            }
        };
        match edit.problem() {
            Some(problem) => Err(D::Error::custom(problem)),
            None => Ok(edit),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    /// Scenario: agent-documents: One address for reading and changing
    #[test]
    fn a_part_reads_back_as_it_was_written() {
        for text in [
            "May!B7",
            "May!A1:C20",
            "'May 2026'!B7",
            "'lines 2'!B7",
            "# Prices",
            "# lines 2",
            "# Sold out!",
            "# C# and F#",
            "line 7",
            "lines 200-400",
            "paragraphs 1-20",
            "slide 2",
        ] {
            assert_eq!(text.parse::<DocumentPart>().unwrap().to_string(), text);
        }
        for (text, short) in [("### Prices ", "# Prices"), ("lines 7", "line 7"), ("line 7-9", "lines 7-9")] {
            assert_eq!(text.parse::<DocumentPart>().unwrap().to_string(), short);
        }
    }

    /// Scenario: agent-documents: An address that means nothing
    #[test]
    fn what_names_no_part_is_refused() {
        for text in [
            "",
            "B7",
            "May",
            "May!",
            "May!B0",
            "May!A1:",
            "#",
            "# ",
            "#Prices",
            "####### a",
            "lines",
            "lines 0",
            "lines 9-3",
            "lines 1-2-3",
            "lines 1 - 2",
            "lines +1",
            "lines 99999999999",
            "pages 1",
            "# a\nb",
        ] {
            let refusal = text.parse::<DocumentPart>().map(|part| part.to_string()).unwrap_err().to_string();
            assert!(refusal.contains("`May!A1:C20` for cells"), "{refusal}");
        }
    }

    fn refusal(edit: Value) -> String {
        serde_json::from_value::<DocumentEdit>(edit).unwrap_err().to_string()
    }

    /// Scenario: agent-documents: An edit that is both or neither
    #[test]
    fn an_edit_says_one_thing() {
        for (edit, says) in [
            (json!({}), "`old` and `new`"),
            (json!({"old": "a"}), "`old` and `new`"),
            (json!({"cell": "May!B7"}), "no `value`"),
            (json!({"value": 4}), "no `cell`"),
            (json!({"cell": "May!B7", "value": 4, "old": "a", "new": "b"}), "make two edits"),
            (json!({"cell": "May!B7", "value": 4, "slide": 2}), "make two edits"),
            (json!({"cell": "B7", "value": 4}), "names no sheet"),
            (json!({"cell": "May!B7", "value": true}), "a number, words, or null"),
            (json!({"old": "a", "new": "b", "slide": 0}), "nonzero"),
            (json!({"old": "", "new": "b"}), "`old` is empty"),
            (json!({"old": "a", "new": "a"}), "leave this edit out"),
            (json!({"old": "a", "new": "b", "file": "../a.js"}), "from the top of the folder"),
            (json!({"cell": "May!B7", "value": ""}), "use `null`"),
            (json!({"old": "a", "new": "b", "all": true}), "all"),
        ] {
            let refusal = refusal(edit);
            assert!(refusal.contains(says), "{says}: {refusal}");
        }
    }

    /// Scenario: agent-documents: Nothing and no value
    #[test]
    fn null_empties_a_cell() {
        let edit: DocumentEdit = serde_json::from_value(json!({"cell": "May!B7", "value": null})).unwrap();
        assert!(matches!(edit, DocumentEdit::Cell { value: CellValue::Empty, .. }));
        assert_eq!(json!(edit), json!({"cell": "May!B7", "value": null}));
    }

    /// Scenario: agent-documents: A formula as words
    #[test]
    fn a_formula_is_not_written_as_words() {
        let refusal = refusal(json!({"cell": "May!B12", "value": "=SUM(B2:B11)"}));
        assert!(refusal.contains("May!B12 would show `=SUM(B2:B11)` as words"), "{refusal}");
    }
}
