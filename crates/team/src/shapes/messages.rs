//! What people and agents with a harness say to each other, and what such an agent does right now.

use factkeep_contract::{Dependency, Halt, Heard, Key, Message, Saying, Timestamp, Version};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Says something to an agent that a harness runs. Needs `work`, and a person. To turn it off needs `approve`.
///
/// The agent itself may only say that it stopped, or that it was turned on at its computer.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WriteMessage {
    /// The agent.
    pub agent: Key,
    /// What.
    pub says: Saying,
}

/// Says what became of a message. Only the runner of that agent does this, with the login of the agent.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HearMessage {
    /// The message.
    pub message: Key,
    /// Its version. If there is a newer one, nothing is written.
    pub saw: Version,
    /// What became of it.
    pub became: Became,
    /// The answer, or why it came to nothing.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
}

/// What becomes of a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Became {
    /// The agent gets it now.
    Given,
    /// It is answered or done.
    Done,
    /// It came to nothing, or nobody knows.
    Lost,
}

/// Which messages to list.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MessagesAsk {
    /// The agent that they are for.
    pub agent: Key,
    /// Only those that wait or were given and have no answer.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub open: bool,
}

/// The talk with one agent.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Messages {
    /// The agent.
    pub agent: Key,
    /// Why it takes no work, if so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub halted: Option<Halt>,
    /// The newest hundred, the oldest of them first. If only open ones were asked for, all of them.
    pub messages: Vec<MessageLine>,
    /// Whether there are older ones.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub more: bool,
    /// When its runner, or anyone else with its login, was last heard from. Only a server knows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heard_at: Option<Timestamp>,
    /// Whether that is so long ago that no runner seems to be there.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub quiet: bool,
}

/// One message where it stands now.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct MessageLine {
    /// Its key.
    pub key: Key,
    /// Its version.
    pub version: Version,
    /// What, by whom, when and how far.
    #[serde(flatten)]
    pub message: Message,
}

impl MessageLine {
    /// Which version this is.
    pub fn at(&self) -> Dependency {
        Dependency::new(self.key.clone(), self.version)
    }

    /// Whether nothing came of it yet.
    pub fn is_open(&self) -> bool {
        matches!(self.message.state, Heard::Waits {} | Heard::Given { .. })
    }
}

/// What a runner tells of the work of its agent. It is held in memory, and never stored.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TellWork {
    /// Whether the agent runs now.
    pub runs: bool,
    /// The task or the message that it is at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Key>,
    /// What is new. A step with a name that was told before takes the place of that one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<WorkStep>,
}

/// What an agent with a harness does right now.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Work {
    /// Whether it runs, as far as its runner told.
    pub runs: bool,
    /// The task or the message that it is at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Key>,
    /// When its runner told something last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub told_at: Option<Timestamp>,
    /// The last two hundred steps, the oldest first.
    pub steps: Vec<WorkStep>,
}

/// One tool that the agent used.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkStep {
    /// What this step is called in this session.
    pub id: String,
    /// The tool, and what it works on.
    pub what: String,
    /// How it stands.
    pub is: StepGoes,
}

/// How the use of a tool goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepGoes {
    /// It goes on.
    Runs,
    /// It ended.
    Done,
    /// It failed.
    Failed,
}
