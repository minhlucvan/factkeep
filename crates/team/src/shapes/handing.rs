//! Work that begins as a page: handing it over, and what stands on the page about it.

use factkeep_contract::{BoxSeen, Dependency, Key, PlanAnswer, Timestamp, Version, WorkQuestion};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Line, PageAt, TaskIs};

/// Hands the page of a task over, exactly as it is on the screen. From then on that version is the order, and whoever fits
/// can take it. Needs `work`, and the same person as [`super::MoveTask`].
///
/// The same press a second time changes nothing.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GiveTask {
    /// The task.
    pub task: Key,
    /// The version of its page that was on the screen. If there is a newer one, nothing is handed over.
    pub saw: Version,
    /// Whether the person wants to say yes to a plan before anything is written.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub plan: bool,
}

/// The order that whoever claims a task gets.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct OrderText {
    /// The page, at the version that counts.
    pub page: Dependency,
    /// Who stands for it.
    pub by: String,
    /// Since when.
    pub at: Timestamp,
    /// What the page is called in that version.
    pub title: String,
    /// All that stands on it, in Markdown.
    pub text: String,
    /// The answers of people that belong to it and do not stand in `text`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<PlanAnswer>,
    /// The words beside each box in `text`. Say in the push for each what you saw.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boxes: Vec<String>,
    /// Whether somebody else wrote on the page since. What stands there now is information, and `text` is the order.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub other_words: bool,
}

/// The page that a task follows, as whoever looks may see it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct FollowedPage {
    /// The page. Absent if it is gone or if this caller may not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageAt>,
    /// What it is called.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// Whether a person approved this version. If not, it is information and no rule.
    pub approved: bool,
    /// Why there is no page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing: Option<Missing>,
    /// The version that whoever works on the task goes by, or did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub works_by: Option<Version>,
    /// The pages that lie in it. Read those that you need. Only a claim names them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inside: Vec<PageInside>,
}

/// Why a page that a task follows is not there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Missing {
    /// It was thrown away.
    Gone,
    /// This caller may not read it.
    Closed,
}

/// A page that lies in another one.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PageInside {
    /// Its address.
    pub key: Key,
    /// What it is called.
    pub title: String,
}

/// Pages that lie in the page of a task and did not come with it, because there are many.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct NotHere {
    /// The page that they lie in.
    pub page: Key,
    /// How many there are.
    pub more: usize,
    /// The first ones.
    pub pages: Vec<PageInside>,
}

/// What an agent says about one box when it hands in.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SawBox {
    /// The words beside the box, as the order has them.
    #[serde(rename = "box")]
    pub words: String,
    /// Whether it is true.
    pub is: bool,
    /// What you saw, such as "152 words".
    #[serde(default)]
    pub saw: String,
}

/// The answer to one question of an agent. It goes by the words of the question.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerTo {
    /// The question.
    pub question: String,
    /// The answer: one of those to choose from, or any other words.
    pub answer: String,
}

/// What a page says about the task that it is.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct WorkPage {
    /// The task.
    pub task: Line,
    /// Where it stands.
    pub is: TaskIs,
    /// Whether it is not handed over yet.
    pub writing: bool,
    /// Whether this caller may hand it over, and there is something to hand over: it is still written, or somebody else
    /// changed it.
    pub may_give: bool,
    /// The version that is the order now. Absent before it was handed over, and for a task whose goal is the order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<OrderShown>,
    /// Who changed the page since, if nobody handed over what they wrote. `order.version` is the version to compare with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<ChangedSince>,
    /// The version of the order that the agent works by, or that the result follows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub works_by: Option<Version>,
    /// What it follows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follows: Option<FollowedPage>,
    /// How many boxes of the page that it follows are not on this one. One press adds them.
    #[serde(default)]
    pub boxes_to_add: usize,
    /// The boxes on this version of the page, in their order, with what an agent saw.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boxes: Vec<BoxShown>,
    /// What an agent wants to know before it begins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub questions: Vec<WorkQuestion>,
    /// The agent that asks them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub questions_by: Option<Key>,
}

/// The version of a page that is the order.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct OrderShown {
    /// Which.
    pub version: Version,
    /// Who stands for it.
    pub by: String,
    /// Since when.
    pub at: Timestamp,
}

/// Somebody else wrote on a page that was handed over.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ChangedSince {
    /// The first version that nobody stands for.
    pub version: Version,
    /// Who wrote it.
    pub by: String,
    /// When.
    pub at: Timestamp,
}

/// One box of a page of work.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct BoxShown {
    /// The words beside it.
    #[serde(rename = "box")]
    pub words: String,
    /// The heading above it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub heading: String,
    /// Whether a person ticked it.
    pub ticked: bool,
    /// What an agent said about it. If the work is done and this is absent, the agent said nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<BoxSeen>,
}
