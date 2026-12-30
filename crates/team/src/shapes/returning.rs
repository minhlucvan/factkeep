//! What a running copy of an agent holds, and what goes to the window that takes its place.

use factkeep_contract::{Key, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A task that a running copy holds.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct CopyHolds {
    /// The running copy.
    pub instance: String,
    /// The task.
    pub task: Key,
    /// What people call it.
    pub title: String,
    /// What was handed in for it so far. Whatever else there is lies with the copy.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub given: Vec<Key>,
    /// When the claim ends by itself. This can be over: then the task goes to whoever asks first.
    pub until: Timestamp,
}

/// What a new copy got from the one whose place it took.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct TookOver {
    /// The tasks that are now with the new copy. This is no new try of them.
    pub took: Vec<CopyHolds>,
    /// Those that could not go on, and why.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left: Vec<LeftBehind>,
}

/// A task that did not go to the new copy.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct LeftBehind {
    /// The task.
    pub task: Key,
    /// What people call it.
    pub title: String,
    /// Why not.
    pub why: String,
}
