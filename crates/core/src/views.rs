//! What is wrong with a view, in words. The same rule is asked at every way in.
//!
//! It knows no file: a fault names its place, such as `read.low.fields[1]`, and whoever read the file knows the line.

mod check;
mod limits;
mod looks;
mod names;
mod over;
mod results;
mod rows;
mod slots;
mod source;
mod text;

use std::collections::BTreeSet;

use factkeep_contract::{Property, ViewFile, ViewWork, WorkHow};

use crate::plain::short;

pub use check::{setting_problem, view_faults};
pub use looks::nesting_problem;
pub use names::{ViewReads, view_names, view_reads, with_view_names};
pub use over::{
    ViewFollow, ViewHistory, ViewOtherUnit, ViewThen, ViewTold, ViewWent, too_many_followed,
    too_many_versions, view_went,
};
pub use results::{ViewAdded, ViewGives, ViewGroup, ViewResult, view_results};
pub use rows::{
    ViewCell, ViewColumns, ViewLack, ViewLand, ViewPiece, ViewReader, ViewRow, ViewRows, ViewThing,
    ViewValue, view_columns, view_follows, view_rows, view_said,
};
pub use text::with_view_words;

/// A kind or a place that a view can read, with what its pages have.
#[derive(Clone, Copy, Debug)]
pub struct ViewSource<'a> {
    /// The word for it in a file: the name of the kind, such as `variety`, or the place.
    pub word: &'a str,
    /// What people call it.
    pub called: &'a str,
    /// What its pages have, also what was taken off.
    pub properties: &'a [Property],
}

/// What there is for a view. Give only what whoever writes may read: everything else is not there, in the same words.
#[derive(Clone, Copy)]
pub struct ViewWorld<'a> {
    /// The kinds.
    pub kinds: &'a [ViewSource<'a>],
    /// The places whose pages have something of their own, without being a kind.
    pub places: &'a [ViewSource<'a>],
    /// Another view by its name.
    pub view: &'a dyn Fn(&str) -> Option<ViewFile>,
}

/// One step on the way to a place in a file.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ViewStep {
    /// A word.
    Word(String),
    /// A place in a list, from 0.
    At(usize),
}

/// Something that is wrong with a view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewFault {
    /// Where.
    pub at: Vec<ViewStep>,
    /// What is wrong, and what to do.
    pub says: String,
}

impl ViewFault {
    /// The place as people read it, such as `read.low.fields[1]`.
    #[must_use]
    pub fn place(&self) -> String {
        let mut place = String::new();
        for step in &self.at {
            match step {
                ViewStep::Word(word) if place.is_empty() => place = short(word),
                ViewStep::Word(word) => place.push_str(&format!(".{}", short(word))),
                ViewStep::At(number) => place.push_str(&format!("[{number}]")),
            }
        }
        place
    }

    /// The fault with its line. `line` knows it for a place in the file. Something that is missing has none, so it gets
    /// the line of what it is missing from.
    #[must_use]
    pub fn in_words(&self, line: impl Fn(&[ViewStep]) -> Option<usize>) -> String {
        let found = (1..=self.at.len()).rev().find_map(|end| line(&self.at[..end]));
        match found {
            Some(line) => format!("line {line}: {}", self.says),
            None => format!("`{}`: {}", self.place(), self.says),
        }
    }
}

/// A view with the words that people use now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Respelled {
    /// The view.
    pub view: ViewFile,
    /// Each place in the file that says something else now, with all that stands there.
    pub changed: Vec<(Vec<ViewStep>, String)>,
    /// What it needs and is gone.
    pub faults: Vec<ViewFault>,
    /// The same in sentences for whoever only looks at the view, each once.
    pub misses: BTreeSet<String>,
}

/// How many rows a read gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowsRead {
    /// All that there are.
    All(usize),
    /// Only some, and how many there are, if somebody knows.
    Part(Option<usize>),
}

impl RowsRead {
    /// What came of a read that found so many rows. It keeps [`ViewFile::MOST_ROWS`] of them.
    #[must_use]
    pub fn found(there: usize) -> Self {
        if there > ViewFile::MOST_ROWS { Self::Part(Some(there)) } else { Self::All(there) }
    }

    /// The same for a read that takes its rows from this one and keeps so many. What it keeps of a part is a part, however
    /// few they are.
    #[must_use]
    pub fn kept(self, rows: usize) -> Self {
        match self {
            Self::All(_) => Self::All(rows),
            Self::Part(_) => Self::Part(None),
        }
    }
}

/// Why this cannot be worked out of these rows, or nothing. A result of a part would look like one of the whole. How many
/// rows there are is known even then.
#[must_use]
pub fn part_problem(work: &ViewWork, rows: RowsRead) -> Option<String> {
    let RowsRead::Part(there) = rows else { return None };
    if work.how == WorkHow::Count && work.by.is_none() && there.is_some() {
        return None;
    }
    let most = with_groups(ViewFile::MOST_ROWS);
    let there = there.map_or_else(
        || format!("there are more rows than the {most} that a view reads"),
        |there| format!("there are {} rows, and a view reads at most {most}", with_groups(there)),
    );
    Some(format!("{there}, so this would be the result of a part: ask for fewer with `only`"))
}

fn with_groups(number: usize) -> String {
    let digits = number.to_string();
    let mut written = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            written.push(',');
        }
        written.push(digit);
    }
    written
}

/// A place in a file, on the way down.
#[derive(Clone, Debug, Default)]
struct Place(Vec<ViewStep>);

impl Place {
    fn with(&self, step: ViewStep) -> Self {
        Self(self.0.iter().cloned().chain([step]).collect())
    }

    fn word(&self, word: &str) -> Self {
        self.with(ViewStep::Word(word.to_owned()))
    }

    fn at(&self, number: usize) -> Self {
        self.with(ViewStep::At(number))
    }
}

#[cfg(test)]
mod reading_tests;
#[cfg(test)]
mod result_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod text_tests;
