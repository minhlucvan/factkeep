//! What is asked and answered. Every way in takes and gives these shapes, so a tool, a command and a route that
//! do the same thing cannot drift apart.

use factkeep_contract::{Dependency, Input, Key, State, Task, Timestamp, Version};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a key allows. Each role may do what the ones before it may.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Reads everything in its workspace.
    Read,
    /// Claims tasks, asks for tasks and pushes proposals. A key for an agent has at most this.
    Work,
    /// Accepts and refuses, and answers for tasks that wait.
    Approve,
    /// Makes keys and takes them back.
    Manage,
}

/// Who is asking. On a server the name and the role come from the key, never from the request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Who {
    /// Such as `agents/researcher` or `people/ana`.
    pub name: Key,
    /// What this key allows.
    pub role: Role,
    /// The running copy. The caller chooses it, once for each run.
    pub instance: String,
    /// The model, as far as the caller says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// A claim that someone holds. Whatever changes a claimed task names it, so a late instance changes nothing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Held {
    /// The task.
    pub task: Key,
    /// The version of the task that the claim made. Renewing gives a new one.
    pub claim: Version,
}

/// A task to make.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewTask {
    /// A short name of `a-z`, `0-9` and `-`, unique in this request. It becomes part of the key.
    pub name: String,
    /// What a person calls it.
    pub title: String,
    /// What to do, and what done looks like.
    pub goal: String,
    /// The agent it is for. Without one, any agent may claim it.
    #[serde(default, rename = "for")]
    pub agent: Option<Key>,
    /// What must be done first: names in this request, or keys of other tasks.
    #[serde(default)]
    pub after: Vec<String>,
    /// The facts and artifacts to work from.
    #[serde(default)]
    pub inputs: Vec<Input>,
    /// What nobody else may hold meanwhile.
    #[serde(default)]
    pub locks: Vec<Key>,
    /// Why it is needed, such as an issue number. The same reason never makes a second task.
    #[serde(default)]
    pub reason: Option<String>,
}

/// Asks for tasks. All are made, or none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assign {
    /// What to make.
    pub tasks: Vec<NewTask>,
    /// The claim of the agent that asks, if the tasks come from its work.
    #[serde(default)]
    pub from: Option<Held>,
}

/// One task in a list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    /// Its key.
    pub key: Key,
    /// Its newest version.
    pub version: Version,
    /// What a person calls it.
    pub title: String,
    /// The agent it is for.
    #[serde(default, rename = "for", skip_serializing_if = "Option::is_none")]
    pub agent: Option<Key>,
    /// Who asked for it.
    pub asked_by: String,
    /// Where it stands. A claim whose time is over is shown as open.
    pub state: State,
    /// The tasks it still waits for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_by: Vec<Key>,
    /// When it last changed.
    pub changed_at: Timestamp,
}

/// What waits for an agent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inbox {
    /// Who the key says you are.
    pub you: Who,
    /// The approved version of the agent you are, if it is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<Dependency>,
    /// The tasks that this instance holds.
    pub holds: Vec<Line>,
    /// The oldest tasks that it can claim now.
    pub ready: Vec<Line>,
    /// How many are ready in all.
    pub ready_total: usize,
}

/// Asks for a claim.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ClaimAsk {
    /// This task. Without it, the oldest that is ready.
    pub task: Option<Key>,
    /// For how long: 1 to 240 minutes, and 30 if it is not given.
    pub minutes: Option<u32>,
}

/// A task that is now yours.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claimed {
    /// Name this in every later request about the task.
    pub held: Held,
    /// The task, with the exact version of every input, also of those that came from the tasks before it.
    pub task: Task,
}

/// An artifact to push.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Made {
    /// Where it belongs, such as `reports/weekly`.
    pub key: Key,
    /// The version that was pulled, or nothing for a new one.
    #[serde(default)]
    pub saw: Option<Version>,
    /// The artifact, as the contract has it. Files in it were sent before.
    pub artifact: Value,
}

/// Gives back what was made. All of it is written in one commit, or none.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Push {
    /// The claim, if it is the work of a task.
    #[serde(default)]
    pub held: Option<Held>,
    /// Artifacts, new or changed.
    #[serde(default)]
    pub artifacts: Vec<Made>,
    /// Facts, each like a change in a batch.
    #[serde(default)]
    pub facts: Vec<Value>,
    /// Whether the task is finished.
    #[serde(default)]
    pub done: bool,
    /// What was done, or what is left.
    #[serde(default)]
    pub note: String,
    /// Tasks that follow from this one.
    #[serde(default)]
    pub next: Vec<NewTask>,
}

/// What a push wrote.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pushed {
    /// Every artifact and fact with its version.
    pub written: Vec<Dependency>,
    /// The tasks that were made, in the order asked.
    pub tasks: Vec<Key>,
    /// The claim to name from now on, unless the task is finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<Held>,
}

/// What an agent asked for, and what of its work waits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outbox {
    /// The tasks it asked for, newest first.
    pub asked: Vec<Line>,
    /// Its artifacts whose newest version nobody has approved or refused.
    pub waits_for_approval: Vec<Dependency>,
}
