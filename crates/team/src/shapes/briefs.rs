//! Briefs: a person says what they need, an agent suggests the pages, the person changes the list, and the agent writes.

use factkeep_contract::{BriefPage, Key, Timestamp, Version};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Held;

/// Asks an agent which pages it would write. Needs `work`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskBrief {
    /// What the person needs, in their words.
    pub text: String,
    /// The place. Every page comes there or below. Without one, a new place at the top gets its address from `text`, and
    /// the answer names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<Key>,
    /// The agent. Without one, any agent of the space can take it.
    #[serde(default, rename = "for", skip_serializing_if = "Option::is_none")]
    pub agent: Option<Key>,
}

/// Suggests the pages of a brief, and ends the claim. Only the agent that holds it does so.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuggestPages {
    /// The claim.
    pub held: Held,
    /// The pages, 1 to 30, each at the place of the brief or below it, where nothing stands yet.
    pub pages: Vec<BriefPage>,
    /// What a person should know about them.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// Says a brief in other words, and asks for the pages again. Needs `work`, and whoever asked.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeBrief {
    /// The brief.
    pub brief: Key,
    /// The version that was read.
    pub saw: Version,
    /// What the person needs, in their words.
    pub text: String,
}

/// Lets the agent write these pages, as drafts. Needs `work`, and whoever asked.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WriteBrief {
    /// The brief.
    pub brief: Key,
    /// The version that was read.
    pub saw: Version,
    /// The pages that the person wants, 1 to 30: those of the agent, changed as they like, and their own.
    pub pages: Vec<BriefPage>,
}

/// Takes a brief away, with its work if that has begun. What was written stays with the task and goes nowhere. Needs
/// `work`, and whoever asked.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DropBrief {
    /// The brief.
    pub brief: Key,
    /// The version that was read.
    pub saw: Version,
}

/// Which brief.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BriefAsk {
    /// The brief.
    pub brief: Key,
}

/// The briefs of whoever asks that are not let go yet, the newest first, at most 20.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Briefs {
    /// Each is `asked`, `thinks` or `suggested`.
    pub briefs: Vec<BriefShown>,
}

/// How far a brief is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BriefIs {
    /// The agent has yet to suggest the pages.
    Asked,
    /// The agent looks at it now.
    Thinks,
    /// The pages wait for the person.
    Suggested,
    /// The agent writes, or will.
    Writes,
    /// The drafts are there.
    Written,
    /// It was taken away, or the agent gave it back.
    Dropped,
}

/// One brief.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct BriefShown {
    /// The brief, which is a task.
    pub brief: Key,
    /// Its version.
    pub version: Version,
    /// How far it is.
    pub is: BriefIs,
    /// The words of the person.
    pub text: String,
    /// The place.
    pub place: Key,
    /// The agent that it is for, or that took it last. None if nobody was named and nobody took it yet.
    #[serde(default, rename = "for", skip_serializing_if = "Option::is_none")]
    pub agent: Option<Key>,
    /// When the agent last asked the server for anything. Only a server knows this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heard_at: Option<Timestamp>,
    /// Whether that is more than 26 hours ago or never, so that it may begin much later.
    #[serde(default)]
    pub quiet: bool,
    /// The pages: what the agent suggested, and then what the person chose.
    pub pages: Vec<BriefPage>,
    /// What the agent said about them, or why it stopped.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// The task that writes the pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub writes: Option<Key>,
    /// The task of the person to read the drafts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reads: Option<Key>,
}
