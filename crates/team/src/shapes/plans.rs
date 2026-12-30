//! Jobs and their plans: a person says what they need, an agent writes a plan, and a yes makes the tasks from it.

use factkeep_contract::{Dependency, Handed, Key, Place, PlanAnswer, PlanYes, Timestamp, Version};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Held, Line, PageAt, UnsureStep};

/// Gives a job to the team. It becomes a task and the page of that task. Needs `work`, and a person.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BeginJob {
    /// What the person needs. The words are kept as they are. If they begin with a name such as `@penna`, the job is for
    /// that one. Else any agent of the space can take it. It can be empty for a page that is still
    /// written.
    #[serde(default)]
    pub text: String,
    /// What it is called. Without one, the first words of `text`, or "Untitled" for a page that is still written and empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Whether the person still writes on its page. Then nobody can take it before it is handed over with `task.give`. The
    /// text of such a page names nobody, so an `@` in front stays words.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub writing: bool,
    /// When it is done, one line each. Each becomes a box at the end of its page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub done_when: Vec<String>,
    /// The page below which its page comes. Without one it comes at the top.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub below: Option<Key>,
    /// Pages and files to work from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<Key>,
    /// Whether nothing is written before a person has approved a plan.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub plan: bool,
}

/// Hands in the plan of a job, or a new version of it, and ends the claim. Only the agent that holds the job does so.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GivePlan {
    /// The claim.
    pub held: Held,
    /// The plan, in Markdown.
    pub text: String,
    /// The version that it changes. None for the first one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saw: Option<Version>,
    /// What it says to the comments that asked for another plan.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<ThreadAnswer>,
    /// What a person should know about it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// An answer to a comment.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThreadAnswer {
    /// The comment.
    pub thread: Key,
    /// The words.
    pub text: String,
}

/// Says what should be different in a plan. It is a comment there, and whoever plans has the job again, with all that was
/// said until then. Needs `work`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangePlan {
    /// The job.
    pub task: Key,
    /// The version of the plan that was read.
    pub saw: Version,
    /// What should be different.
    pub text: String,
    /// The marked words, if it is about some.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Place>,
    /// The open thread on the plan that this goes on with. Without one it begins a thread.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread: Option<Key>,
}

/// Answers a question of a plan. Needs `approve`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerPlan {
    /// The job.
    pub task: Key,
    /// The question, in the words of the plan.
    pub question: String,
    /// The answer.
    pub answer: String,
}

/// The yes to a plan. It makes the tasks, and the same yes again makes none. Needs `approve`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartPlan {
    /// The job.
    pub task: Key,
    /// The version of the plan that was on the screen. If there is a newer one, nothing starts.
    pub saw: Version,
    /// The `seal` of the plan as it was shown.
    pub seal: String,
    /// The handbook of each agent that the plan adds, at the version that was shown.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agents: Vec<Dependency>,
}

/// Gives a task that one holds to another agent. It widens nothing. Needs the claim.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandOver {
    /// The claim, which ends.
    pub held: Held,
    /// The agent that it is for from now on.
    pub to: Key,
    /// Why, and what was done so far.
    pub why: String,
}

/// Which job.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobAsk {
    /// The job, or any task from its plan.
    pub task: Key,
}

/// How far a job is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobIs {
    /// The agent has yet to begin.
    Asked,
    /// The agent holds it now.
    Plans,
    /// The plan waits for a yes.
    PlanWaits,
    /// The tasks from the plan go on.
    Works,
    /// All tasks are over, and the agent says what came of them.
    LastLook,
    /// It is done.
    Done,
    /// It was dropped.
    Dropped,
}

/// What a page is for a job.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartOfJob {
    /// It is the page of the job.
    Task,
    /// It is the plan.
    Plan,
}

/// The job that a page belongs to.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PageOfJob {
    /// The task.
    pub task: Key,
    /// What people call it.
    pub title: String,
    /// What the page is for it.
    pub part: PartOfJob,
    /// How far the job is.
    pub is: JobIs,
    /// The yes that counts now. It can be one to an earlier version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<PlanSaidYes>,
    /// Whether there is a plan without a yes, and this caller may give it.
    pub may_start: bool,
}

/// The yes to a plan.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PlanSaidYes {
    /// The version of the plan.
    pub version: Version,
    /// Who.
    pub by: String,
    /// When.
    pub at: Timestamp,
}

/// A job as a whole.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct JobShown {
    /// The task.
    pub task: Key,
    /// Its version.
    pub version: Version,
    /// What people call it.
    pub title: String,
    /// The words of the person.
    pub want: String,
    /// When it is done.
    pub done_when: Vec<String>,
    /// Who asked.
    pub asked_by: String,
    /// The agent that the person or a hand-over named.
    #[serde(default, rename = "for", skip_serializing_if = "Option::is_none")]
    pub agent: Option<Key>,
    /// Who works on it, or did so last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who: Option<Key>,
    /// The hand-overs of the job itself, the last one last.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub handed: Vec<Handed>,
    /// Its page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageAt>,
    /// How far it is.
    pub is: JobIs,
    /// What the agent said last.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// The plan, once there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<PlanShown>,
    /// The tasks from the plan, in the order of its steps.
    pub tasks: Vec<JobTask>,
}

/// A plan as the server understood it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PlanShown {
    /// Its page, at the newest version.
    pub page: PageAt,
    /// Who wrote that version.
    pub by: String,
    /// When.
    pub at: Timestamp,
    /// What a yes names, so that it is a yes to exactly this.
    pub seal: String,
    /// The version before, to compare with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<Version>,
    /// The yes that counts now. It can be one to an earlier version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<PlanYes>,
    /// The steps.
    pub steps: Vec<PlanStep>,
    /// The tasks that a yes to this version takes away.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goes: Vec<PlanGoes>,
    /// What its writer needs to know.
    pub questions: Vec<PlanQuestion>,
    /// The agents that a yes adds, each with its handbook at this version.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agents: Vec<Dependency>,
    /// What was not understood, and what that means for the work, in plain words. It stops nothing: a person decides.
    /// Step 0 is the plan as a whole.
    pub unsure: Vec<UnsureStep>,
    /// Why nobody can start it: there is nothing to do in it, or more than one plan can hold.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stops: Vec<UnsureStep>,
    /// Whether this caller may start it.
    pub may_start: bool,
}

/// One step of a plan.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PlanStep {
    /// What it is known by. It comes from the first title that the step had.
    pub name: String,
    /// The title.
    pub title: String,
    /// All its words.
    pub says: String,
    /// The person who must do it. A plan names no agent for a step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who: Option<Key>,
    /// Where it may write: there and below.
    pub writes: Vec<PlanPlace>,
    /// The steps that come first, counted from 1.
    pub after: Vec<usize>,
    /// The questions that it needs, counted from 1.
    pub needs: Vec<usize>,
    /// The steps whose doers must not do it, counted from 1.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_by: Vec<usize>,
    /// The title that it had in the approved plan, if that was another one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was: Option<String>,
    /// What a yes to this version does with it.
    pub will: PlanWill,
}

/// A place in a plan.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PlanPlace {
    /// The address.
    pub key: Key,
    /// Whether nothing stands there yet.
    pub is_new: bool,
    /// Whether the plan names no place for this step, and the server proposes this one. A yes counts for it as for one that
    /// stands in the plan.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proposed: bool,
}

/// What a yes does with a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanWill {
    /// It becomes a new task.
    Begin,
    /// Its task goes on as it is.
    Stay,
    /// Its task goes on by other words.
    Change,
    /// It is done, and stays so.
    IsDone,
}

/// A task that a yes takes away, because its step is no longer in the plan.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PlanGoes {
    /// The task.
    pub task: Key,
    /// What people call it.
    pub title: String,
    /// Who works on it now, so that this work would be lost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_work: Option<Key>,
}

/// A question of a plan.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PlanQuestion {
    /// Counted from 1.
    pub number: usize,
    /// The words.
    pub text: String,
    /// What to choose from. Any other answer is fine too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
    /// The steps that wait for the answer, counted from 1.
    pub holds: Vec<usize>,
    /// The answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<PlanAnswer>,
}

/// A task from a plan.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct JobTask {
    /// The task, as every list of tasks shows it.
    #[serde(flatten)]
    pub line: Line,
    /// The name of its step in the plan.
    pub plan_step: String,
    /// Who works on it, or did so last. Nobody yet if it is not there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who: Option<Key>,
    /// The hand-overs, the last one last.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub handed: Vec<Handed>,
    /// Why it waits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// What it gave.
    pub gave: Vec<Dependency>,
}
