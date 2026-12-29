use std::fmt;
use std::sync::Arc;

use factkeep_contract::{Cell, sheet_in_address};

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
            Self::Cell { sheet, cell } => write!(f, "{}!{cell}", sheet_in_address(sheet)),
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
