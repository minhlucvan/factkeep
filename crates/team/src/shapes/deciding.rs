//! What a person sees before a yes, and how they take one back.

use factkeep_contract::{Dependency, FactId, FieldKind, Key, Version};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::pages::{PageAt, address};
use super::{JournalEntry, NeedsYes};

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
    /// What this version says that it rests on, at most 20. What this person may not read is left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub from: Vec<Dependency>,
    /// The tasks that cannot go on before a yes, at most 20. Those that this person may not see are left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holds_up: Vec<HeldUp>,
    /// The pages that rest on an older version of it, so they are out of date already, at most 20.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reaches: Vec<Dependency>,
    /// How many there are. Those that this person may not read are not counted.
    #[serde(default)]
    pub reaches_total: usize,
    /// What was shown, for `page.decide`: a yes that names it counts only for that. Only a server gives it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<String>,
}

/// A task that waits for a yes.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct HeldUp {
    /// The task.
    pub task: Key,
    /// What a person calls it.
    pub title: String,
    /// Who does it, if that is said.
    #[serde(default, rename = "for", skip_serializing_if = "Option::is_none")]
    pub agent: Option<Key>,
}

/// Small changes that wait and that a person can look at together.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct AllAlike {
    /// The one with the most first. Whatever is in none stands in Today alone.
    pub groups: Vec<Alike>,
}

/// Small changes of the same properties by one agent, at least two. There is no yes for a group: each one that a person
/// ticks gets its own, with its own `version` and `shown`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Alike {
    /// The agent.
    pub by: String,
    /// The properties that all of them change, and nothing else.
    pub properties: Vec<String>,
    /// All of them, the oldest first.
    pub of: Vec<Waiting>,
}

/// Takes a task of one's own for a day. Only this person learns of it, and the task stays as it is.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TakeForDay {
    /// The task.
    pub task: Key,
    /// The day, such as `2026-12-29`, by the clock of this person. Without one, it is taken for no day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<String>,
}

/// What was taken for a day, or not any more.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct WasTakenForDay {
    /// What it is now.
    #[serde(flatten)]
    pub now: TakeForDay,
    /// The request that takes it back.
    pub undo: TakeForDay,
}

/// One place where two versions of a page differ.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[schemars(rename = "ChangeOfPage")]
pub struct Change {
    /// The property, if it is one. Without it, it is the title or a piece of the text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub property: Option<String>,
    /// What the page calls that property. Only a server gives this, and the next two.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub called: Option<String>,
    /// What its values are, if somebody said so.
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<FieldKind>,
    /// The unit of its numbers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// What stands there now. Without it, it is new.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// What would stand there. Without it, it goes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}

/// Puts something that waits aside, for this person alone. For everyone else it waits as before. It comes back on that day,
/// or at once if there is a new version of it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PutAside {
    /// What waits, as Today names it.
    pub key: Key,
    /// The version that waits.
    pub version: Version,
    /// The day on which it comes back, such as `2026-12-31`. Without one it comes back now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// How many minutes the clock of this person is ahead of UTC, -840 to 840. Without it, the day is one in UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<i32>,
}

/// What was put aside, or came back.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct WasPutAside {
    /// What it is now.
    #[serde(flatten)]
    pub now: PutAside,
    /// The request that takes it back.
    pub undo: PutAside,
}

/// Something that this person put aside.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Aside {
    /// What it is.
    #[serde(flatten)]
    pub what: Dependency,
    /// What a person calls it.
    pub title: String,
    /// The day on which it comes back.
    pub until: String,
}

/// Asks for a day that is over.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DayAsk {
    /// The day, such as `2026-12-28`.
    pub day: String,
    /// How many minutes the clock of this person was ahead of UTC on that day, -840 to 840. Without it, the day is one in
    /// UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<i32>,
}

/// What a person did on a day, and what went without a person. Nothing that came later changes it.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PastDay {
    /// The day.
    pub day: String,
    /// What this person decided, the newest first, at most 100. Also what they took back later.
    pub decided: Vec<JournalEntry>,
    /// How many there are.
    pub decided_total: usize,
    /// The tasks that this person finished, the newest first, at most 100.
    pub finished: Vec<JournalEntry>,
    /// How many there are.
    pub finished_total: usize,
    /// What each mandate accepted on that day, by its title.
    pub without: Vec<WithoutThem>,
}

/// What one mandate accepted on a day.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct WithoutThem {
    /// The mandate.
    pub mandate: Key,
    /// What it was called then.
    pub title: String,
    /// How many versions it accepted that this person may read.
    pub accepted: usize,
    /// Some of them, the newest first, at most 3.
    pub some: Vec<Dependency>,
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
