//! The files that say what the kinds of a space are: `kind.toml` with what their pages have, and `rules.toml` with what
//! they do and what must hold.
//!
//! They are a way to write the same thing, and no second truth. So whoever reads a file gives what is stored now beside it:
//! what no file says, such as where a card stands or what was taken off, stays as it is there. A file holds no ids. It names
//! a property by its word in the pages, so the same folder can be given to another space, also as a plugin.
//!
//! What [`read_kinds`] gives is not checked as a whole yet. Whoever stores it asks [`checked_kinds`] first.

use std::collections::BTreeMap;
use std::fmt;

use factkeep_contract::{Collection, Key, Property};

use crate::page_kinds::{standard, with_standard};

mod checking;
mod closed;
mod differing;
mod keeping;
mod reading;
mod writing;

pub use checking::checked_kinds;
pub use closed::{
    CLOSED, changes_closed, filled, is_mark as is_closed_mark, kept_of_kind, kinds_as_seen, with_closed,
};
pub use differing::{Difference, Differs, NamedKind, kind_differences};
pub use reading::read_kinds;
use reading::title_in;
pub use writing::write_kind;

/// The text of the two files of a kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KindFiles {
    /// What its pages have: [`KindFiles::KIND`].
    pub kind: String,
    /// What it does and what must hold: [`KindFiles::RULES`]. It is empty if there is nothing to say, and then no file is
    /// needed.
    pub rules: String,
}

impl KindFiles {
    /// The file with what the pages of a kind have.
    pub const KIND: &str = "kind.toml";
    /// The file with what a kind does and what must hold.
    pub const RULES: &str = "rules.toml";

    /// What people call the kind, if its file says it.
    #[must_use]
    pub fn title(&self) -> Option<String> {
        title_in(&self.kind)
    }
}

impl FileProblem {
    /// A new kind stands where something else stands or stood. It never says which, because that can be closed to the
    /// reader.
    #[must_use]
    pub fn taken(key: Key) -> Self {
        let why = "no new kind can stand at this address: give the folder another name".into();
        Self { key, file: KindFiles::KIND, line: None, why }
    }
}

/// What is wrong with a file of a kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileProblem {
    /// The kind.
    pub key: Key,
    /// Which of its files.
    pub file: &'static str,
    /// The line, from 1. Nothing if it is about the whole file.
    pub line: Option<usize>,
    /// What is wrong and what to do.
    pub why: String,
}

impl fmt::Display for FileProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { key, file, line, why } = self;
        let line = line.map(|line| format!(", line {line}")).unwrap_or_default();
        write!(f, "`{key}/{file}`{line}: {why}")
    }
}

/// What the pages of a kind have, also what comes with Factkeep.
fn whole(key: &Key, own: &[Property]) -> Vec<Property> {
    let standard = standard().into_iter().find(|one| one.key == *key);
    standard.map_or_else(|| own.to_vec(), |standard| with_standard(&standard, own))
}

/// The same for each of these kinds.
fn all_whole(kinds: &BTreeMap<Key, Collection>) -> BTreeMap<Key, Vec<Property>> {
    kinds.iter().map(|(key, one)| (key.clone(), whole(key, &one.properties))).collect()
}

#[cfg(test)]
mod tests;
