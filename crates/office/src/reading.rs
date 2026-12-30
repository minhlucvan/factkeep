use std::fmt;
use std::sync::Arc;

use factkeep_contract::InTable;

use crate::{Place, Refusal};

/// What was read from a file.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    /// What the file is.
    pub card: Card,
    /// Its pieces in order. Empty cells and paragraphs are left out.
    pub text: Vec<Piece>,
}

/// The program a file is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An Excel workbook.
    Excel,
    /// A Word document.
    Word,
    /// A PowerPoint presentation.
    PowerPoint,
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Excel => "Excel",
            Self::Word => "Word",
            Self::PowerPoint => "PowerPoint",
        })
    }
}

/// What a file is, in short.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    /// The program it is for. `None` if that could not be told.
    pub kind: Option<Kind>,
    /// The sheets of a workbook, in their order.
    pub sheets: Vec<Sheet>,
    /// The headings of a document, in their order.
    pub headings: Vec<Heading>,
    /// The slides of a presentation, in the order of the show.
    pub slides: Vec<Slide>,
    /// The paragraphs of a document that stand in a table, in their order. Those of a presentation are not told apart.
    pub tables: Vec<(Place, InTable)>,
    /// Whether a document has tracked changes. What they put in is in the text, and what they took out is not.
    pub tracked: bool,
    /// How many pieces the text has.
    pub pieces: usize,
    /// Whether it holds macros. They are never run.
    pub macros: bool,
    /// Whether it is signed. A change would break the signature, so it is refused.
    pub signed: bool,
    /// Where it points outside itself. No link is ever followed.
    pub outside_links: Vec<OutsideLink>,
    /// Parts that may hold words and are not in the text, such as a chart or a comment.
    pub not_read: Vec<String>,
    /// Why it cannot be read.
    pub unreadable: Option<Refusal>,
}

/// A sheet of a workbook.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// Its name.
    pub name: Arc<str>,
    /// Whether Excel hides it.
    pub hidden: bool,
    /// How many cells hold something.
    pub filled: usize,
    /// How many of them hold a formula.
    pub formulas: usize,
}

/// A heading of a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    /// Its level, from 1.
    pub level: u8,
    /// Its words.
    pub words: String,
    /// Where it stands.
    pub place: Place,
}

/// A slide of a presentation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slide {
    /// Its title, if it has one.
    pub title: Option<String>,
    /// Whether the show leaves it out.
    pub hidden: bool,
}

/// A link that leads out of the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutsideLink {
    /// Where it leads, as the file has it.
    pub target: String,
    /// Whether Office may load it by itself, such as data from another workbook. `false` for a link to click.
    pub loads: bool,
}

/// A piece of the text with its address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    /// Where it stands.
    pub place: Place,
    /// What it holds.
    pub content: Content,
}

/// What a place holds.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Content {
    /// Words.
    Words(String),
    /// A number, a date such as `2026-05-03`, a time, `TRUE`, `FALSE` or an error such as `#DIV/0!`.
    Value(String),
    /// A formula with the result that the file keeps. The result is never calculated here.
    Formula {
        /// The formula without its `=`, or in words where it comes from.
        formula: String,
        /// The kept result. `None` if there is none.
        result: Option<String>,
    },
}

impl Content {
    /// How many bytes its words have.
    pub(crate) fn len(&self) -> usize {
        match self {
            Self::Words(words) | Self::Value(words) => words.len(),
            Self::Formula { formula, result } => formula.len() + result.as_ref().map_or(0, String::len),
        }
    }
}

impl fmt::Display for Content {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Words(text) | Self::Value(text) => f.write_str(text),
            Self::Formula { formula, result: Some(result) } => write!(f, "={formula} → {result}"),
            Self::Formula { formula, result: None } => write!(f, "={formula} → not calculated"),
        }
    }
}
