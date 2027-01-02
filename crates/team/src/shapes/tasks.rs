//! Tasks as people use them: moving, changing, opening one as a page, and the tasks of one person.

use factkeep_contract::{Dependency, Key, Version};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use super::{Line, NewTask};

/// Where a task stands for people, in one word. A board has one column for each of the first four.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskIs {
    /// Nobody has begun it. It can wait for another one.
    ToDo,
    /// Someone works on it.
    InWork,
    /// A person must say something first: a yes to what it gave, or an answer.
    Waits,
    /// It is finished, and nothing of it waits for a yes.
    Done,
    /// It will not be done.
    Dropped,
}

/// Moves a task by hand. Needs `work`, and a person: whoever it is for, whoever asked for it, or one who may approve.
///
/// What an agent works on is moved by that agent, and what waits for a yes is decided, not moved. To drop it ends the
/// claim of an agent too.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveTask {
    /// The task.
    pub task: Key,
    /// The version that was read.
    pub saw: Version,
    /// Where it goes. Nobody moves one to `waits`: that comes from the work. One for nobody that goes to `in_work` is
    /// then for whoever moved it.
    pub to: TaskIs,
    /// What was done, or why it is dropped.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// Whether it is for nobody again, to take back that someone began it. Only with `to_do`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub for_nobody: bool,
    /// Whether a person writes on it again, so that nobody takes it before it is handed over once more. Only with `to_do`.
    /// It ends the claim of an agent, and what that handed in stays.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub writing: bool,
}

impl MoveTask {
    /// A move without words.
    #[must_use]
    pub fn to(task: &Key, saw: Version, to: TaskIs) -> Self {
        Self { task: task.clone(), saw, to, note: String::new(), for_nobody: false, writing: false }
    }
}

/// Changes what a task asks for. Only what is named changes. Needs `work`, and the same person as [`MoveTask`].
///
/// An agent that works on it goes on by the words that it claimed, hears of the change with its next request, and its
/// result says which words it followed.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeTask {
    /// The task.
    pub task: Key,
    /// The version that was read.
    pub saw: Version,
    /// What a person calls it. The page that it was opened as is called the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// What to do, and what done looks like.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    /// Who does it, or `null` for whoever fits. Not while an agent works on it.
    #[serde(default, rename = "for", deserialize_with = "told", skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<Key>")]
    pub agent: Option<Option<Key>>,
    /// The page where it stands, or `null` for none. Its own page goes along. What its work may change stays the same.
    #[serde(default, deserialize_with = "told", skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<Key>")]
    pub page: Option<Option<Key>>,
    /// The last day, such as `2026-12-31`, or `null` for none.
    #[serde(default, deserialize_with = "told", skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub until: Option<Option<String>>,
    /// The page that says how such work is done, or `null` for none. If its own page has no boxes, those of that page are
    /// copied into it.
    #[serde(default, deserialize_with = "told", skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<Key>")]
    pub follows: Option<Option<Key>>,
    /// Whether the boxes of the page that it follows are added to those that its own page has. Only approved ones.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub add_boxes: bool,
}

impl ChangeTask {
    /// One that changes nothing yet.
    #[must_use]
    pub fn of(task: &Key, saw: Version) -> Self {
        Self {
            task: task.clone(),
            saw,
            title: None,
            goal: None,
            agent: None,
            page: None,
            until: None,
            follows: None,
            add_boxes: false,
        }
    }
}

/// So that `null` says something else than nothing.
fn told<'de, D: Deserializer<'de>, T: Deserialize<'de>>(given: D) -> Result<Option<T>, D::Error> {
    T::deserialize(given).map(Some)
}

/// A task that was moved.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct MovedTask {
    /// The task as it is now.
    pub line: Line,
    /// The request that takes it back, for as long as nobody changed the task since. Without one there is no way back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undo: Option<MoveTask>,
}

/// A task that was changed.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ChangedTask {
    /// The task as it is now.
    pub line: Line,
    /// The request that takes it back, for as long as nobody changed the task since.
    pub undo: ChangeTask,
    /// The agent that works on it by the words from before, if one does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub works_by_older: Option<Key>,
}

/// Makes a page of a task, or gives the one that it has. Needs `work`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenTask {
    /// The task.
    pub task: Key,
    /// The version that was read.
    pub saw: Version,
}

/// The page of a task.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct OpenedTask {
    /// The task as it is now.
    pub line: Line,
    /// The page.
    pub page: Dependency,
}

/// Says that a page came out of a task that a person does. Needs `work`, and the same person as [`MoveTask`].
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddResult {
    /// The task.
    pub task: Key,
    /// The version that was read.
    pub saw: Version,
    /// The page, at the version that the person wrote.
    pub page: Dependency,
}

/// Asks for the tasks of one person.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MyTasksAsk {
    /// The day of the person who asks, such as `2026-12-29`. Without it, the day in UTC.
    pub day: Option<String>,
}

/// The tasks of a person, each once, the first day first and those without a day last. At most 50 of each.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct MyTasks {
    /// Those that end until Sunday or should have ended, those that they took for a day until Sunday, and those that they
    /// have begun.
    pub this_week: Vec<Line>,
    /// How many there are.
    pub this_week_total: usize,
    /// The other ones that are not over.
    pub later: Vec<Line>,
    /// How many there are.
    pub later_total: usize,
    /// What they asked others for and that is not over.
    pub asked: Vec<Line>,
    /// How many there are.
    pub asked_total: usize,
    /// Those of `this_week` and `later` that they took for a day that is not over, for themself alone.
    #[serde(default)]
    pub days: Vec<super::TakeForDay>,
    /// Their own that are done, the last one first.
    pub done: Vec<Line>,
    /// How many there are.
    pub done_total: usize,
}

/// The words of a task that a person changed while someone works on it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct NewWords {
    /// The version of the task that has them. Name it as `words` in the push if the work follows them.
    pub version: Version,
    /// Who changed them.
    pub by: String,
    /// What it is called now.
    pub title: String,
    /// What to do now. For a task with a page that was handed over, all that stands on it now.
    pub goal: String,
    /// The version of that page, if the page is what changed. Name it as `order` in the push if the work follows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<Version>,
}

/// Gives work from a canvas as an ordinary task. Needs `work`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GiveCanvas {
    /// The canvas and the version that was read.
    pub canvas: Dependency,
    /// The selected elements and frames, by stable ID. Without any, the whole canvas.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub elements: Vec<String>,
    /// The task to make: its name, title, goal and who it is for. Its inputs are filled in from the selection.
    pub task: NewTask,
}

/// What giving work from a canvas made: the task, its snapshot file and the linked facts the requester could read.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct GivenCanvas {
    /// The task, with its pinned inputs.
    pub task: Line,
    /// The snapshot file that the task carries as an input.
    pub snapshot: Dependency,
    /// The facts that the selected cards name and that the requester could read, at their versions.
    pub facts: Vec<Dependency>,
}
