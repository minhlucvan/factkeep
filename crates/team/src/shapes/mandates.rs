//! What a person approved ahead of time, how far it is, and how they stop it and take back what it did.

use factkeep_contract::{Checked, Dependency, Key, Mandate, Pause, Timestamp, Version};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The mandates of a space, by name.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct MandateList {
    /// Also those that nobody approved yet, and those that are over.
    pub mandates: Vec<MandateLine>,
}

/// One mandate, and how far it is.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct MandateLine {
    /// Its key, such as `sys/mandates/tea-prices`.
    pub mandate: Key,
    /// The version that a person approved. Without one, it accepts nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<Version>,
    /// A newer version, or the first one, that waits for a person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<Version>,
    /// Who approved it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given_by: Option<String>,
    /// What it says: the approved version, or else the one that waits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub says: Option<Mandate>,
    /// What a yes to that means, in one sentence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_words: Option<String>,
    /// Why nobody can read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
    /// Whether its last day is over.
    #[serde(default)]
    pub over: bool,
    /// Who stopped it, when and why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused: Option<Pause>,
    /// How many changes it accepted today, in UTC.
    pub today: u32,
    /// How many it accepted in all.
    pub accepted: u64,
    /// How many a check stopped.
    pub stopped: u64,
    /// How many of its last changes people corrected.
    pub corrected: usize,
    /// Of so many.
    pub of_last: usize,
}

/// Stops a mandate at once, or all of them. Needs `approve`.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PauseMandate {
    /// This one. Without it, all that a person gave.
    #[serde(default)]
    pub mandate: Option<Key>,
    /// Why, which everyone can read.
    #[serde(default)]
    pub why: String,
}

/// Goes on with a mandate. Corrections from before are not counted again. Needs `approve`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResumeMandate {
    /// This one.
    pub mandate: Key,
}

/// Takes back what a mandate accepted: all since a time, or one version. Needs `approve`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UndoMandate {
    /// The mandate.
    pub mandate: Key,
    /// All that it accepted from this moment on.
    #[serde(default)]
    pub since: Option<Timestamp>,
    /// Only this version.
    #[serde(default)]
    pub only: Option<Dependency>,
    /// Why, which stands with each new version.
    #[serde(default)]
    pub why: String,
    /// Do it. Without this word it is only shown, and nothing is written.
    #[serde(default)]
    pub yes: bool,
}

/// What was taken back, or would be.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Undone {
    /// Whether it was done.
    pub done: bool,
    /// Each fact that gets a new version, by key.
    pub back: Vec<TakenBack>,
    /// Those that stay as they are, because someone changed or decided them since.
    pub kept: Vec<KeptBack>,
    /// What rests on the versions that are taken back, and is stale after that.
    pub rests: Vec<Dependency>,
}

/// One fact whose accepted version is taken back.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct TakenBack {
    /// The version that stands there before.
    #[serde(flatten)]
    pub from: Dependency,
    /// The version whose value stands there again. Without one there was none before, and the fact is marked as wrong.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub again: Option<Version>,
    /// The new version, if it was done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now: Option<Version>,
}

/// One fact that is left alone.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct KeptBack {
    /// The version that stands there.
    #[serde(flatten)]
    pub now: Dependency,
    /// The version that the mandate had accepted.
    pub accepted: Version,
    /// Who did what since.
    pub why: String,
}

/// Asks what a mandate would have done, and writes nothing. Needs `read`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TryMandate {
    /// What it would say.
    pub says: Mandate,
    /// Over so many days until now, 1 to 366.
    #[serde(default = "a_month")]
    pub days: u32,
}

fn a_month() -> u32 {
    30
}

/// What a mandate would have done.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Tried {
    /// What a yes to it means, in one sentence.
    pub in_words: String,
    /// How many changes it covers in that time.
    pub changes: usize,
    /// How many of them it would have accepted.
    pub accepted: usize,
    /// About how many of the changes a person decided, or corrected them.
    pub decided: usize,
    /// Those that it would have accepted, and that a person refused or corrected. At most 50.
    pub mistakes: Vec<WouldAccept>,
    /// How many there are.
    pub mistakes_total: usize,
    /// Those that it would have left to a person, the newest first. At most 50.
    pub stopped: Vec<WouldStop>,
}

/// One version that a mandate would have accepted wrongly.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct WouldAccept {
    /// The version.
    #[serde(flatten)]
    pub what: Dependency,
    /// Whether a person refused it. Else they corrected it.
    pub refused: bool,
}

/// One version that a mandate would have left to a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct WouldStop {
    /// The version.
    #[serde(flatten)]
    pub what: Dependency,
    /// Why.
    pub why: String,
}

/// What one mandate did on its last day of work, in one line of Today.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct MandateDay {
    /// The mandate.
    pub mandate: Key,
    /// The day, in UTC.
    pub day: String,
    /// How many changes it accepted on it.
    pub accepted: u32,
    /// How many wait only because its day is full, it is paused or it is over.
    #[serde(default)]
    pub waits: usize,
    /// Why it is paused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused: Option<Pause>,
    /// Its last day, if that is at most two weeks away or over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// How many of its sample are from the last 30 days.
    #[serde(default)]
    pub sample: usize,
    /// At how many of these someone looked.
    #[serde(default)]
    pub looked: usize,
}

/// An accepted change that a person can look at afterwards. Nothing waits for that.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Sampled {
    /// The accepted version.
    #[serde(flatten)]
    pub what: Dependency,
    /// What a person calls it.
    pub title: String,
    /// When it was accepted.
    pub at: Timestamp,
    /// The mandate that accepted it.
    pub mandate: Key,
}

/// Asks for the facts that a mandate accepted and that still stand. Needs `read`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcceptedAsk {
    /// The mandate.
    pub mandate: Key,
    /// Only those from this moment on.
    #[serde(default)]
    pub since: Option<Timestamp>,
}

/// The facts that a mandate accepted.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct AcceptedList {
    /// The newest first, at most 500.
    pub accepted: Vec<AcceptedFact>,
    /// How many there are.
    pub total: usize,
}

/// One accepted fact.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct AcceptedFact {
    /// The version.
    #[serde(flatten)]
    pub what: Dependency,
    /// What a person calls it.
    pub title: String,
    /// When.
    pub at: Timestamp,
    /// What each check said.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<Checked>,
}
