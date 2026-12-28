//! What is asked and answered about playbooks and runs.

use std::collections::BTreeMap;

use factkeep_contract::{Dependency, Key, Playbook, Said, Stays, Timestamp, Version};
use factkeep_core::{RunStage, StepStage};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Happened, Scope, ToSign, WorkAt, none, place, whole_place};

/// Starts a playbook: makes a run and the task of each step.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
    /// The name of the playbook, which is the last part of its key. The nearest one that is approved is used.
    pub playbook: Key,
    /// Where the work belongs: this key and everything below it.
    #[serde(deserialize_with = "whole_place")]
    #[schemars(with = "Scope")]
    pub scope: Key,
    /// Which artifact each kind of the playbook is. It need not exist yet.
    #[serde(default)]
    pub works_on: BTreeMap<String, Key>,
    /// Why it is started.
    #[serde(default)]
    pub why: String,
}

/// A run that was started.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Started {
    /// The run. Name it to see how far it is.
    pub run: Key,
    /// The playbook, at the version that the run keeps.
    pub playbook: Dependency,
    /// The task of each step.
    pub tasks: BTreeMap<String, Key>,
}

/// Skips a step. Only a person who may approve can do it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skip {
    /// The run.
    pub run: Key,
    /// The name of the step.
    pub step: String,
    /// The reason.
    pub why: String,
}

/// Stops a run. Only a person can do it, and one who may write.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stop {
    /// The run.
    pub run: Key,
    /// The reason.
    pub why: String,
}

/// Asks for a list of playbooks.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PlaybooksAsk {
    /// Only those of this scope, and of all below it.
    #[serde(deserialize_with = "place")]
    #[schemars(with = "Option<Scope>")]
    pub scope: Option<Key>,
}

/// Asks for a list of runs.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RunsAsk {
    /// Only those of this scope, and of all below it.
    #[serde(deserialize_with = "place")]
    #[schemars(with = "Option<Scope>")]
    pub scope: Option<Key>,
    /// Only those that go on.
    pub going: bool,
    /// Only those that follow this page, or whose pages were made below it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<Key>,
}

/// The step of a run that a task belongs to.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, JsonSchema, Serialize, Deserialize)]
pub struct StepAt {
    /// The run.
    pub run: Key,
    /// The name of the step.
    pub step: String,
}

/// How far a step is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepIs {
    /// An agent can take it.
    Ready,
    /// Another step comes first, or another task holds what it gives.
    Blocked,
    /// An agent works on it.
    Claimed,
    /// It is done, and a person must approve what it gave.
    Undecided,
    /// Only a person can say how it goes on.
    Waiting,
    /// It is done, and approved where that is needed.
    Passed,
    /// A person skipped it.
    Skipped,
    /// It will not be done.
    Dropped,
}

impl From<StepStage> for StepIs {
    fn from(stage: StepStage) -> Self {
        match stage {
            StepStage::Ready => Self::Ready,
            StepStage::Blocked => Self::Blocked,
            StepStage::Claimed => Self::Claimed,
            StepStage::Undecided => Self::Undecided,
            StepStage::Waiting => Self::Waiting,
            StepStage::Passed => Self::Passed,
            StepStage::Skipped => Self::Skipped,
            StepStage::Dropped => Self::Dropped,
        }
    }
}

/// How far a run is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunIs {
    /// Some step is not passed yet.
    Going,
    /// Every step was passed.
    Kept,
    /// It came to its end, and a person skipped a step.
    Skipped,
    /// A person stopped it.
    Stopped,
}

impl From<RunStage> for RunIs {
    fn from(stage: RunStage) -> Self {
        match stage {
            RunStage::Going => Self::Going,
            RunStage::Kept => Self::Kept,
            RunStage::Skipped => Self::Skipped,
            RunStage::Stopped => Self::Stopped,
        }
    }
}

impl From<RunIs> for RunStage {
    fn from(stage: RunIs) -> Self {
        match stage {
            RunIs::Going => Self::Going,
            RunIs::Kept => Self::Kept,
            RunIs::Skipped => Self::Skipped,
            RunIs::Stopped => Self::Stopped,
        }
    }
}

/// Runs, the newest first.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct RunList {
    /// Each run once.
    pub runs: Vec<RunLine>,
}

/// One run in a list.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct RunLine {
    /// The run.
    pub run: Key,
    /// The playbook, at the version that it keeps.
    pub playbook: Dependency,
    /// Where its work belongs.
    pub scope: Key,
    /// How far it is.
    pub stage: RunIs,
    /// Who started it.
    pub started_by: String,
    /// When.
    pub started_at: Timestamp,
    /// What a person must decide about before it goes on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decide: Vec<Dependency>,
    /// Its page and the step that it is at, if it follows a page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work: Option<WorkAt>,
}

/// One run, with each step.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct RunStory {
    /// The run at a glance.
    #[serde(flatten)]
    pub line: RunLine,
    /// Which artifact each kind is.
    pub works_on: BTreeMap<String, Key>,
    /// Why it was started.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
    /// Its steps, in the order of the playbook.
    pub steps: Vec<StepLine>,
    /// What the next yes is about, in work that follows a page. A signature names each of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sign: Vec<ToSign>,
    /// Who stopped it, and why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped: Option<Said>,
    /// What happened in work that follows a page, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub happened: Vec<Happened>,
}

/// One step of a run.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct StepLine {
    /// Its name.
    pub name: String,
    /// What a person calls it.
    pub title: String,
    /// The whole sentence that a person approved, if it follows a page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub says: Option<String>,
    /// Its task.
    pub task: Key,
    /// How far it is.
    pub stage: StepIs,
    /// Whether it is a yes, which a person signs, in work that follows a page.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_yes: bool,
    /// The agent it is for.
    #[serde(default, rename = "for", skip_serializing_if = "Option::is_none")]
    pub agent: Option<Key>,
    /// Who worked on it, in the order in which they began.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by: Vec<String>,
    /// What it gave.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gave: Vec<Dependency>,
    /// The pages that it made in work that follows a page, and where each goes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub made: Vec<ToSign>,
    /// What it left as it was, and why.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stays: Vec<Stays>,
    /// The tasks it waits for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_by: Vec<Key>,
    /// What a person must decide about before the next step starts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decide: Vec<Dependency>,
    /// Who must not do it, because of what they did in this run.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_for: Vec<String>,
    /// Why it waits for a person, or will not be done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// Who skipped it, and why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Said>,
    /// How often a person refused what it gave.
    #[serde(default, skip_serializing_if = "none")]
    pub noes: usize,
}

/// Playbooks, by key.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PlaybookList {
    /// Each playbook once.
    pub playbooks: Vec<PlaybookLine>,
}

/// One playbook, and what became of its runs. None of these numbers says that an artifact is good.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PlaybookLine {
    /// Where it is.
    pub key: Key,
    /// The version that a start uses, if a person approved one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<Version>,
    /// The newest version, if it is another one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newer: Option<Version>,
    /// What is in the approved version, or else in the newest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playbook: Option<Playbook>,
    /// Why it cannot be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
    /// How its runs ended, those of every version.
    pub runs: RunCount,
    /// What became of each step, by its name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub steps: BTreeMap<String, StepCount>,
}

/// How many runs of a playbook there are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct RunCount {
    /// Those that go on.
    pub going: usize,
    /// Those that kept every step.
    pub kept: usize,
    /// Those that came to their end with a step that a person skipped.
    pub skipped: usize,
    /// Those that a person stopped.
    pub stopped: usize,
}

/// What became of one step, in all runs of a playbook.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct StepCount {
    /// How many versions of it a person refused, and did not approve later.
    pub noes: usize,
    /// How many versions a person decided about, if it needs a yes.
    pub decided: usize,
    /// How long those waited for the decision, all together, in milliseconds.
    pub waited: i64,
}

/// What a decision or a comment wrote.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Decided {
    /// The decision, or the comment.
    #[serde(flatten)]
    pub at: Dependency,
    /// The steps that this no opened again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opened: Vec<StepAt>,
    /// The steps that had begun already, so nothing was opened again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub begun: Vec<StepAt>,
    /// The other tasks that this no opened again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opened_tasks: Vec<Key>,
    /// The tasks that had begun already, so the one before them was not opened again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub begun_tasks: Vec<Key>,
    /// Whether this yes only lets the work go on, because a person has yet to sign it. Then nobody approved the result.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub let_on: bool,
    /// Where this yes put a draft.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stands: Option<Dependency>,
    /// The mandates that this yes to a plugin handed in. Each waits for a yes of its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mandates: Vec<Dependency>,
}
