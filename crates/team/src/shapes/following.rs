//! Work that follows a page: its steps, and who said yes to them.

use std::collections::BTreeMap;

use factkeep_contract::{Key, Steps, Version};
use factkeep_core::Someone;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{PageAt, Verdict};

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
