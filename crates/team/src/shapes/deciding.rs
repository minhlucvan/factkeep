//! What a person sees before a yes, and how they take one back.

use factkeep_contract::{Dependency, FactId, Key, Version};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::NeedsYes;
use super::pages::{PageAt, address};

/// Asks what a yes to this would change.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaitingAsk {
    /// What waits, as Today names it.
    pub key: Key,
}

/// All that a person needs to say yes or no. Only for one who may approve.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Waiting {
    /// What waits.
    #[serde(flatten)]
    pub one: NeedsYes,
    /// The version that counts now, which `changes` compares with. Without one, all of it is new.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<Version>,
    /// What a yes changes, in the order of the page, at most 20. Empty if all of it is new.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<Change>,
    /// How many more there are.
    #[serde(default)]
    pub more: usize,
    /// Why whoever made it did so, in their words: the last words of the task.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
    /// The pages that rest on it and that a yes makes older than what they rest on, at most 20.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reaches: Vec<Dependency>,
    /// How many there are. Those that this person may not read are not counted.
    #[serde(default)]
    pub reaches_total: usize,
}

/// One place where two versions of a page differ.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[schemars(rename = "ChangeOfPage")]
pub struct Change {
    /// The property, if it is one. Without it, it is the title or a piece of the text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub property: Option<String>,
    /// What stands there now. Without it, it is new.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// What would stand there. Without it, it goes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}

/// Takes back a yes or a no of one's own, as if it had not been said. Needs `approve`, and the person who said it.
///
/// It must be the newest decision, and nothing may have followed from it. Else it is refused with what did, and with the
/// way that is left.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TakeBack {
    /// What the page is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
    /// What was decided on. A draft is named as it was then.
    #[serde(default, deserialize_with = "address", skip_serializing_if = "Option::is_none")]
    pub key: Option<Key>,
    /// The version of the decision, as `page.decide` gave it.
    pub decision: Version,
}

/// What was taken back.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct TookBack {
    /// What waits again.
    #[serde(flatten)]
    pub page: PageAt,
    /// The page that the yes had made of a draft. It is in the trash now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trashed: Option<PageAt>,
    /// The tasks that the no had opened again, and that are done again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closed_tasks: Vec<Key>,
}
