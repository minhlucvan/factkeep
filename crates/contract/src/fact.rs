use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Address, Author, Before, CommitId, FactId, Key, Recipe, Timestamp};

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
    /// The item that is meant. If it is there, it counts and not the address, which may have another page now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
}

impl Dependency {
    /// A link by its address, as its author writes it. The way to make one, so that a new field changes no other place.
    pub fn new(key: Key, version: Version) -> Self {
        Self { key, version, id: None }
    }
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

    /// The version of the page at this address that this fact came from, if it names one. That is how a view only for
    /// one person names the view for all from which it came. It is no source link: nothing is decided by it.
    #[must_use]
    pub fn came_from(&self, page: &Key) -> Option<Version> {
        self.rests_on.iter().find(|one| one.key == *page).map(|one| one.version)
    }
}

/// One stored version of a fact.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct Record {
    /// Which fact this is, wherever it stands. A store gives it, and leaves it out only for a change in a vault that is
    /// not recorded yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
    /// Where it stands now. In a history it is where this version was written.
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
    /// How it was made, as far as they said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made: Option<Recipe>,
    /// Whether it is in the trash, by itself or with a page above it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trashed: bool,
    /// For each part of its key, the commit in which what stands there last got another place. Empty if the store does not
    /// say.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub since: Vec<CommitId>,
    /// The addresses that the fact left, the oldest first. Only its newest version names them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub addresses: Vec<Address>,
    /// Other facts that stood at one of its addresses before, the oldest first. Only its newest version names them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub before: Vec<Before>,
    /// What was written.
    pub fact: Fact,
}

impl Record {
    /// The commit that changed or moved the fact last. A move adds no version, so `commit` can be older.
    pub fn touched(&self) -> CommitId {
        self.addresses.iter().map(|address| address.commit).fold(self.commit, CommitId::max)
    }
}
