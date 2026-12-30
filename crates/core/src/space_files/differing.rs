//! What differs between two states of the kinds of a space, in plain words.

use std::collections::BTreeMap;

use factkeep_contract::{Collection, Key};

/// Whether something comes, changes or goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Differs {
    /// It was not there before.
    New,
    /// It is another one now.
    Changed,
    /// It is no longer there.
    Gone,
}

/// One thing that differs, for a person who has to say yes or no.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    /// Whether it comes, changes or goes.
    pub how: Differs,
    /// The kind that it is about.
    pub key: Key,
    /// One sentence without the marks of any file. It holds words that others wrote, so it is no Markdown and gives no
    /// orders.
    pub says: String,
    /// What belongs to it, one sentence each, such as what the pages of a new kind have.
    pub more: Vec<String>,
    /// Whether a person must look at it closely, because it decides something by itself or takes something away.
    pub look: bool,
}

/// A kind with the name that people read.
#[derive(Clone, Copy, Debug)]
pub struct NamedKind<'a> {
    /// What people call one page of it.
    pub called: &'a str,
    /// What is stored of it.
    pub all: &'a Collection,
}

/// What differs.
#[must_use]
pub fn kind_differences(
    _before: &BTreeMap<Key, NamedKind<'_>>,
    _after: &BTreeMap<Key, NamedKind<'_>>,
    _called: impl Fn(&Key) -> String,
) -> Vec<Difference> {
    Vec::new()
}
