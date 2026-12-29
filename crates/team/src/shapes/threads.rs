//! Threads: what people and agents say about a page, or about marked words on it.
//!
//! A thread begins with a comment or with a question to an agent. Both kinds that were made before there were threads are
//! threads too.

use factkeep_contract::{Closed, Dependency, FactId, Key, Place, Timestamp, Version};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Stage;
use super::pages::{PageAt, address};

/// Which threads of a page.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThreadsAsk {
    /// The page.
    pub page: Key,
    /// Whether to give those that are resolved, and not the open ones.
    #[serde(default)]
    pub resolved: bool,
}

/// The threads of a page, the one that began last first.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Threads {
    /// At most 100.
    pub threads: Vec<Thread>,
    /// How many are open.
    pub open: usize,
    /// How many are resolved.
    pub resolved: usize,
    /// The newest version of the page.
    pub newest: Option<Version>,
}

/// One thread.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Thread {
    /// What it is known by: the comment or the question that began it.
    pub thread: Key,
    /// The version of the page that it is about.
    pub about: Version,
    /// The marked words, or another place in the page. Without one it is about the page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Place>,
    /// What was said, the oldest first. The first one began it.
    pub said: Vec<Said>,
    /// The agents that were asked and have not answered.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asked: Vec<AskedAgent>,
    /// Who resolved it, and when. Without it, it is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved: Option<Closed>,
    /// Whether this caller may resolve it, or open it again.
    pub may_resolve: bool,
}

/// Something that was said in a thread.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Said {
    /// The comment, or the question that this answers or asks.
    pub key: Key,
    /// Its version. Name it when you do something with an answer.
    pub version: Version,
    /// Who said it.
    pub by: String,
    /// When.
    pub at: Timestamp,
    /// The words, in Markdown.
    pub text: String,
    /// Whom it names.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mentions: Vec<Key>,
    /// Whether an agent answered here. Then `question.keep` and `question.make_work` take `key` and `version`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_answer: bool,
    /// The pages that an answer rests on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rests_on: Vec<Dependency>,
    /// The tasks that a person made of an answer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub work: Vec<Key>,
    /// The version of the page that an answer was put into. Only a server knows this and the next two.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept: Option<Version>,
    /// An answer as the editor shows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<serde_json::Value>,
    /// Where the links in an answer lead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub links: Option<serde_json::Value>,
}

/// An agent that was asked in a thread.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct AskedAgent {
    /// The agent.
    pub agent: Key,
    /// The question.
    pub question: Key,
    /// How far it is.
    pub stage: Stage,
    /// When the agent last asked the server for anything. Only a server knows this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heard_at: Option<Timestamp>,
    /// Whether that is more than 26 hours ago, so that the answer may take long.
    #[serde(default)]
    pub quiet: bool,
}

/// Begins a thread. Needs `work`. To name an agent asks it, and only a person does that.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BeginThread {
    /// What the page is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
    /// Where it stands.
    #[serde(default, deserialize_with = "address", skip_serializing_if = "Option::is_none")]
    pub key: Option<Key>,
    /// The version that was read.
    pub saw: Version,
    /// The words.
    pub text: String,
    /// The marked words. Without them it is about the page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Place>,
    /// Whom it names, at most 10. The words may say it as they like.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mentions: Vec<Key>,
    /// What was on the screen, as `review.shown` of the page says. With it, a page that changed in place is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<String>,
}

/// Goes on with a thread. One that is resolved is opened by it. Needs `work`. To name an agent asks it, and only a person
/// does that.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplyInThread {
    /// The thread.
    pub thread: Key,
    /// The words.
    pub text: String,
    /// Whom it names, at most 10.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mentions: Vec<Key>,
}

/// Resolves a thread, or opens it again. Needs `work` and a person: whoever began it, or one who may approve. One that
/// began with a question to an agent needs no more than `work`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnThread {
    /// The thread.
    pub thread: Key,
}

/// What was said.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct SaidInThread {
    /// The page.
    #[serde(flatten)]
    pub page: PageAt,
    /// The thread.
    pub thread: Key,
    /// The new comment.
    pub said: Key,
    /// The questions that were asked, one for each agent that was named.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub questions: Vec<Key>,
}

/// Someone named this person in an open thread, and they have said nothing there since.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Mentioned {
    /// The thread.
    pub thread: Key,
    /// The page.
    pub page: Dependency,
    /// Who named them.
    pub by: String,
    /// When.
    pub at: Timestamp,
    /// The words.
    pub text: String,
}
