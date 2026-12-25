use serde::{Deserialize, Serialize};

use crate::{CommitId, Key};

/// Counts the versions of one key, starting at 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Version(pub u64);

/// How a fact came to be known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Read from a live system.
    Observed,
    /// Quoted from a document.
    Extracted,
    /// Worked out from other facts.
    Derived,
    /// Stated by a person.
    Asserted,
}

/// Whether a fact can be relied on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Written by an agent and not yet accepted.
    Proposed,
    /// Accepted, with its evidence in place.
    Supported,
    /// Something it rests on has changed.
    Stale,
    /// Contradicted by another fact.
    Disputed,
    /// Replaced by a newer fact.
    Superseded,
    /// Known to be false. It is kept, never deleted.
    Wrong,
}

/// The exact version of another fact that a fact was built on.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Dependency {
    /// The fact it rests on.
    pub key: Key,
    /// The version that was used.
    pub version: Version,
}

/// What an author writes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fact {
    /// The value itself.
    pub value: serde_json::Value,
    /// How it came to be known.
    pub kind: Kind,
    /// Whether it can be relied on.
    pub status: Status,
    /// The exact versions it was built on.
    pub rests_on: Vec<Dependency>,
}

/// One stored version of a fact.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    /// The fact's name.
    pub key: Key,
    /// Which version this is.
    pub version: Version,
    /// The commit that wrote it.
    pub commit: CommitId,
    /// What was written.
    pub fact: Fact,
}
