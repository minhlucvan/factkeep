//! Work that follows a page: its steps, and who said yes to them.

use std::collections::BTreeMap;

use factkeep_contract::{Dependency, Key, Steps, Version};
use factkeep_core::Someone;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Held, PageAt, Verdict};

/// Reads the steps of a page from its words. They wait for a yes then. Needs `work`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadSteps {
    /// The page.
    pub key: Key,
    /// The version that was read. If the page is newer, nothing happens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saw: Option<Version>,
    /// Writes nothing, and only says what would come of it.
    #[serde(rename = "try", default, skip_serializing_if = "std::ops::Not::not")]
    pub is_try: bool,
}

/// What a team does not know by itself, and whoever calls it does.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Around {
    /// The people of the space. The agents are known.
    pub people: Vec<Someone>,
    /// Where each link of the page leads, by how it is written there. One that leads nowhere is not among them.
    pub links: BTreeMap<String, Key>,
}

/// What was read from a page.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ReadFrom {
    /// The page, at the version that was read.
    pub page: PageAt,
    /// The steps.
    pub steps: Steps,
    /// The version of the steps. Nothing if it was a try that found something new.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<Version>,
    /// Whether the words say something else than they did when someone read them last.
    pub is_new: bool,
    /// What was not understood.
    pub unsure: Vec<UnsureStep>,
    /// What to say if nobody signs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nobody_signs: Option<String>,
}

/// Something in the words that a person should look at.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct UnsureStep {
    /// The step that it is about, counted from 1.
    pub step: usize,
    /// What it is.
    pub why: String,
}

/// Says yes or no to the steps of a page, at the version that was shown. Needs `approve`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecideSteps {
    /// The page.
    pub key: Key,
    /// The version of the steps that was shown. It is not that of the page.
    pub saw: Version,
    /// Yes or no.
    pub what: Verdict,
    /// Why. A no needs it.
    #[serde(default)]
    pub text: String,
}

/// The steps of a page.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PageSteps {
    /// The page as it is now.
    pub page: PageAt,
    /// The steps that new work follows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<StepsAt>,
    /// Newer ones, which wait for a yes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<StepsAt>,
    /// Whether the words are others than those that a person saw when they last decided.
    pub is_older: bool,
}

/// Steps at one version.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct StepsAt {
    /// The version of the steps.
    pub version: Version,
    /// The steps.
    pub steps: Steps,
    /// What to say if nobody signs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nobody_signs: Option<String>,
}

/// Starts work that follows the approved steps of a page. Needs `work`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Follow {
    /// The page that says how it is done.
    pub key: Key,
    /// What this work is about, in one line, such as `Release 14`. Its page gets this title.
    pub line: String,
    /// The page below which its own page goes. Without one, that of the last work of this kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<Key>,
}

/// Work that was started.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Followed {
    /// The run. Name it to see how far it is.
    pub run: Key,
    /// The page of this work.
    pub page: PageAt,
    /// The page that lists all work of this kind.
    pub list: PageAt,
    /// The steps, at the version that this work keeps.
    pub steps: Dependency,
    /// The task of each step.
    pub tasks: BTreeMap<String, Key>,
}

/// Says who does a step. Needs `work`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GiveStep {
    /// The run.
    pub run: Key,
    /// The name of the step.
    pub step: String,
    /// The agent or the person who does it.
    pub to: Key,
}

/// Says that a person did a step. Needs `work`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepDone {
    /// The run.
    pub run: Key,
    /// The name of the step.
    pub step: String,
    /// What came of it, if there is something to say.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// Signs the yes that a step is. It names each result that was seen, and where each goes. Needs `approve`, and the person
/// whose step it is.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sign {
    /// The run.
    pub run: Key,
    /// The name of the step.
    pub step: String,
    /// Every result that waits for this yes.
    pub results: Vec<Signed>,
    /// What to say with it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// One result in a signature.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Signed {
    /// The draft or the page.
    pub key: Key,
    /// The version that was read.
    pub saw: Version,
    /// Where a draft goes. Without a place it stays with the work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<Key>,
}

/// Says where a result goes. Before it is signed that is a choice, which needs `work`. After that it goes there at once,
/// which needs `approve`. Only a person can do it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaceResult {
    /// The run.
    pub run: Key,
    /// The draft.
    pub result: Key,
    /// The version that was read.
    pub saw: Version,
    /// The place. Without one it stays with the work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<Key>,
}

/// A result that waits for a signature.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ToSign {
    /// The draft or the page, at its newest version.
    pub what: Dependency,
    /// What people call it.
    pub title: String,
    /// Whether it is a new page, which can go to a place. Any other is there already.
    pub is_draft: bool,
    /// Where it goes. Without a place it stays with the work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<Key>,
    /// Who chose that, if a person did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_by: Option<String>,
    /// Why it does not go where the approved words say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// Sends work back to an earlier step. That step and all after it are done again. Needs `work`, and whoever has the step
/// that the work is at.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SendBack {
    /// The run.
    pub run: Key,
    /// The earlier step.
    pub to: String,
    /// What is not right. Whoever does the step again reads it.
    pub why: String,
    /// The claim of the step that finds it. A person whose step it is needs none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<Held>,
}
