//! A page as an editor shows it, and the way back to its text.
//!
//! Whatever nobody changed is copied from the stored text and never written anew. Before a text is handed back it
//! is read again: if it does not say what the person left in the editor, there is no text but a problem.

mod boxes;
mod join;
mod links;
mod read;
mod shown;
mod write;

use std::fmt;
use std::ops::Range;

pub use boxes::{Boxed, Fold, boxed, tone};
pub use join::joined;
pub(crate) use join::{changes, stayed};
pub(crate) use links::{Here, in_brackets, links_here, links_to_places};
pub use links::{Leads, Link, Names, is_only_a_path, led_on, link_as_written, links, path_beside};
pub(crate) use read::front;
pub use read::parts;
pub use shown::{PagePart, Shows, as_tab, tab_of};
pub use write::{below, saved};

/// One part of a page: a paragraph, a list, a table. Between parts there are only empty lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// Where it stands in the text, in bytes.
    pub at: Range<usize>,
    /// What it is.
    pub kind: Kind,
}

/// What a part of a page is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The fields above the text, as they are written.
    Front(String),
    /// A paragraph.
    Paragraph(Line),
    /// A heading, from 1 to 6.
    Heading(u8, Line),
    /// A list. With numbers it has a first one.
    List(Option<u64>, Vec<Item>),
    /// A quotation.
    Quote(Vec<Part>),
    /// Code, with the word that names its language.
    Code(String, String),
    /// A table. The first row has the names of the columns.
    Table(Vec<Side>, Vec<Row>),
    /// A line across.
    Rule,
    /// Something that the editor does not know. It is shown as it is written, and a person can only move it or take
    /// it away.
    AsIs(String),
}

/// Something in a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// Where it stands.
    pub at: Range<usize>,
    /// Whether it is done, if it has a box to tick.
    pub done: Option<bool>,
    /// What it holds.
    pub parts: Vec<Part>,
}

/// A row of a table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Where it stands.
    pub at: Range<usize>,
    /// Its cells.
    pub cells: Vec<Line>,
}

/// To which side the cells of a column lean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Nobody said.
    Unsaid,
    /// To the left.
    Left,
    /// To the middle.
    Middle,
    /// To the right.
    Right,
}

/// Words that stand together, such as those of a paragraph or a cell.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    /// Where they stand.
    pub at: Range<usize>,
    /// The words.
    pub words: Vec<Word>,
}

/// Words that look the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    /// What it says.
    pub says: Says,
    /// How it looks.
    pub look: Look,
}

/// What stands in a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Says {
    /// Words.
    Text(String),
    /// Code.
    Code(String),
    /// The text goes on in the next line of the file. A reader sees a space.
    Wrap,
    /// A new line that a reader sees.
    Break,
    /// Something that the editor does not know, as it is written.
    AsIs(String),
}

/// How words look.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Look {
    /// Strong.
    pub strong: bool,
    /// Emphasised.
    pub emphasis: bool,
    /// Struck through.
    pub struck: bool,
    /// The address and the title of a link.
    pub link: Option<(String, String)>,
}

/// What a person left where a part was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Left {
    /// The part with this number, as it was.
    Same(usize),
    /// Something else, and the number of the part that it was before, if it was one.
    New(Option<usize>, Kind),
}

/// A place that two people changed at the same time, each in their own way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clash {
    /// What stood there before. Empty if both put something new there.
    pub before: String,
    /// What the one who saves now left there.
    pub mine: String,
    /// What the other one left there.
    pub theirs: String,
}

/// Why there is no text to store. The stored page is as it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsaved {
    /// The page has no part with this number.
    NoPart(usize),
    /// What stands at this place cannot be said in Markdown, or would change what stands beside it.
    Unsayable(usize),
}

impl fmt::Display for Unsaved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPart(number) => {
                write!(f, "the page has no part {number}: open the page again, and make the change there")
            }
            Self::Unsayable(place) => write!(
                f,
                "part {place} cannot be stored as it looks: put a space or an empty line around what you changed \
                 last, or take its bold or italic away"
            ),
        }
    }
}

impl std::error::Error for Unsaved {}

#[cfg(test)]
mod tests;
#[cfg(test)]
#[path = "editing/pages.rs"]
pub(crate) mod written;
