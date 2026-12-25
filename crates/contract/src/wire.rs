//! A store over a wire: what is asked and answered, for the side that has the store and the side that does not.
//!
//! A refusal is [`Refusal`]. If a store refused, it holds the [`StoreError`] itself, so the far side can give its
//! caller the very same one.

use serde::{Deserialize, Serialize};

use crate::{At, Author, CommitId, Expected, Key, Page, Record, StoreError, Write};

/// How many keys one question may name or list. Whoever needs more asks again, in pages.
pub const MOST_KEYS: usize = 1_000;

/// Asks for [`Store::get_many`](crate::Store::get_many) or [`Store::history`](crate::Store::history).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Get {
    /// The facts, at most [`MOST_KEYS`].
    pub keys: Vec<Key>,
    /// Which past to read.
    #[serde(default)]
    pub at: At,
}

/// Asks for [`Store::scan`](crate::Store::scan).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scan {
    /// Only this key and everything below it.
    #[serde(default)]
    pub scope: Option<Key>,
    /// Which part, with a limit of at most [`MOST_KEYS`].
    pub page: Page,
    /// Which past to read.
    #[serde(default)]
    pub at: At,
}

/// Asks for [`Store::changed`](crate::Store::changed), which is also the answer's shape.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Since {
    /// Only what changed after this commit.
    pub after: CommitId,
    /// About how many, at most [`MOST_KEYS`].
    pub limit: usize,
}

/// Asks for [`Store::commit`](crate::Store::commit).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Commit {
    /// What to write.
    pub writes: Vec<Write>,
    /// What its author saw.
    pub expected: Vec<Expected>,
    /// Who writes. A server that knows who asks puts in the names it knows.
    #[serde(default)]
    pub by: Author,
}

/// Answers a [`Get`] of the newest versions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Records {
    /// In the order asked, with `null` for each that does not exist.
    pub records: Vec<Option<Record>>,
}

/// Answers a [`Get`] of every version.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Histories {
    /// In the order asked, each with its oldest version first.
    pub histories: Vec<Vec<Record>>,
}

/// Answers a [`Scan`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keys {
    /// In order.
    pub keys: Vec<Key>,
}

/// Why a request was refused.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Refusal {
    /// A word that does not change between releases.
    pub code: String,
    /// What is wrong and what to do next.
    pub message: String,
    /// The fact as it is now, if the change must be redone from it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<Record>,
    /// What the store said, if it was the store that refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store: Option<StoreError>,
}
