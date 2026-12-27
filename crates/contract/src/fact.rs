use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Author, CommitId, Key, Timestamp};

/// Counts the versions of one key, starting at 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Version(pub u64);

/// How a fact came to be known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema, Serialize, Deserialize)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema, Serialize, Deserialize)]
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
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema, Serialize, Deserialize)]
pub struct Dependency {
    /// The fact it rests on.
    pub key: Key,
    /// The version that was used.
    pub version: Version,
}

/// Where a fact comes from.
#[derive(Clone, Debug, PartialEq, Eq, Hash, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    /// A link, a file path or the name of a query.
    pub source: String,
    /// The exact words, if the source has words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
}

/// A stretch of time, including both ends. An absent end is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Period {
    /// The first moment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<Timestamp>,
    /// The last moment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<Timestamp>,
}

/// What an author writes.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    /// The value itself.
    pub value: serde_json::Value,
    /// Words that explain it, in Markdown.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// How it came to be known.
    pub kind: Kind,
    /// Whether it can be relied on.
    pub status: Status,
    /// The exact versions it was built on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rests_on: Vec<Dependency>,
    /// Where it comes from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<Evidence>,
    /// When it was true. This never decides who may see it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid: Option<Period>,
    /// When anyone could have known it. Unknown counts as the recorded date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_at: Option<Timestamp>,
    /// When someone must look at it again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<Timestamp>,
}

impl Fact {
    /// A fact with only what every fact needs. Set the other fields as required.
    pub fn new(value: impl Into<serde_json::Value>, kind: Kind, status: Status) -> Self {
        Self {
            value: value.into(),
            text: String::new(),
            kind,
            status,
            rests_on: Vec::new(),
            evidence: Vec::new(),
            valid: None,
            public_at: None,
            due: None,
        }
    }
}

/// One stored version of a fact.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct Record {
    /// The fact's name.
    pub key: Key,
    /// Which version this is.
    pub version: Version,
    /// The commit that wrote it.
    pub commit: CommitId,
    /// When the store recorded it. Only the store sets this.
    pub recorded_at: Timestamp,
    /// Who wrote it, as far as they said.
    #[serde(default, skip_serializing_if = "Author::is_empty")]
    pub by: Author,
    /// What was written.
    pub fact: Fact,
}
