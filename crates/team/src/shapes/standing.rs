//! What is told about how many things stand at once.

use std::collections::BTreeMap;

use factkeep_contract::{Key, Version};
use schemars::JsonSchema;
use serde::Serialize;

/// What was said about the newest version of something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StandsAs {
    /// A person approved it, or a mandate accepted it.
    Approved,
    /// A person said no.
    Refused,
    /// It waits for a person.
    Waits,
    /// Nobody looked at it, and nothing asks for that.
    Nobody,
}

/// How something stands, and who said so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stood {
    /// The newest version, which all of this is about.
    pub version: Version,
    /// What was said about it.
    pub stands: StandsAs,
    /// The person who approved it, or the mandate that accepted it.
    pub by: Option<String>,
    /// The version that counts, if it is an older one. Nothing if none does.
    pub counts: Option<Version>,
    /// The task that gave this version.
    pub task: Option<Key>,
}

/// A task that gave something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gave {
    /// What people call it.
    pub title: String,
    /// Who worked on it last.
    pub by: Option<String>,
}

/// How many things stand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stands {
    /// Each thing where it stands now.
    pub things: BTreeMap<Key, Stood>,
    /// The tasks that they name.
    pub tasks: BTreeMap<Key, Gave>,
}
