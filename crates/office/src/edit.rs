use crate::{Cell, Content, Piece, Place};

/// One change to a file.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    /// Sets a cell of a workbook. It keeps its look.
    Cell {
        /// The name of the sheet.
        sheet: String,
        /// The cell.
        cell: Cell,
        /// What it holds from now on.
        value: Value,
    },
    /// Puts new words for old ones in a document. The old words must be there exactly once, in one paragraph.
    Words {
        /// The words as the text has them.
        old: String,
        /// The words to put there. Empty takes the old ones out.
        new: String,
        /// Makes it a tracked change, which a person accepts or refuses in Word.
        suggest: Option<Suggestion>,
    },
    /// Puts new words for old ones on one slide. The old words must be there exactly once, in one paragraph.
    SlideWords {
        /// The number of the slide in the show, from 1.
        slide: u32,
        /// The words as the text has them.
        old: String,
        /// The words to put there. Empty takes the old ones out.
        new: String,
    },
}

/// What a cell is set to.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A number. A day is a number too: Excel counts days, and the look of the cell makes a date of it.
    Number(f64),
    /// Words. They are never read as a number, a date or a formula.
    Words(String),
    /// Nothing. The cell keeps its look.
    Empty,
}

/// Who suggests a tracked change, and when. The caller gives both, because this crate has no clock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    /// The name that Word shows.
    pub author: String,
    /// The time, as `2026-12-27T09:30:00Z`.
    pub date: String,
}

/// A changed file.
#[derive(Clone, Debug, PartialEq)]
pub struct Changed {
    /// The new file.
    pub bytes: Vec<u8>,
    /// What each edit did, in the order of the edits.
    pub places: Vec<ChangedPlace>,
    /// How many kept results of formulas were taken out, because they could be wrong now.
    pub results_removed: usize,
    /// What a person should know, such as a chart that keeps old numbers until Excel opens the file.
    pub notes: Vec<String>,
}

/// A place before and after a change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedPlace {
    /// Where it is.
    pub place: Place,
    /// What it held. `None` if it was empty.
    pub before: Option<Content>,
    /// What it holds now. `None` if it is empty.
    pub after: Option<Content>,
}

/// What became of a place between two versions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difference<'a> {
    /// It holds the same. Its place may have moved.
    Same {
        /// The place in the old version.
        old: &'a Piece,
        /// The place in the new version.
        new: &'a Piece,
    },
    /// It holds something else now.
    Changed {
        /// What the old version held.
        old: &'a Piece,
        /// What the new version holds.
        new: &'a Piece,
    },
    /// Only the new version has it.
    Added(&'a Piece),
    /// Only the old version has it.
    Gone(&'a Piece),
}
