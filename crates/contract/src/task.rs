use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use crate::reserved::{LOCK, TASK};
use crate::{Dependency, Fact, Key, Kind, Question, Status, StepOf, Timestamp, Version};

/// Something to do, that one agent claims. It is the value of a fact below `sys/tasks/`, under the name `_task`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Task {
    /// What a person calls it.
    pub title: String,
    /// What to do, and what done looks like. An agent reads it as an order only because of who asked.
    pub goal: String,
    /// The agent it is for, such as `agents/researcher`. Without one, any agent may claim it.
    #[serde(default, rename = "for", skip_serializing_if = "Option::is_none")]
    pub agent: Option<Key>,
    /// Who asked for it. On a server this comes from the key, never from the request.
    pub asked_by: String,
    /// When it was asked for. The oldest is claimed first.
    pub asked_at: Timestamp,
    /// Its place in the request it came in, from 0. Of two with the same time, the smaller number is claimed first.
    #[serde(default, skip_serializing_if = "is_first")]
    pub number: u32,
    /// The task whose work asked for it, if one did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<Key>,
    /// How many tasks above it asked for each other.
    #[serde(default)]
    pub depth: u32,
    /// The tasks that must be done first. Their outputs become inputs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub after: Vec<Key>,
    /// The facts and artifacts to work from. A claim fixes each version.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<Input>,
    /// Where its work belongs: this key and everything below it. Without one, anywhere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<Key>,
    /// The page where it stands. It says nothing about what its work may change: that is `scope`. Without one it stands
    /// on the page of its scope, if it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<Key>,
    /// Whether a person took it from every page, so that it does not stand on that of its scope either.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub on_no_page: bool,
    /// The page that it was opened as. It begins with the goal, and what stands there now is for whoever does the task.
    /// Both have the same title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_page: Option<Key>,
    /// The last day for it, such as `2026-12-31`. It ends nothing by itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// The person who has begun it by hand, and when. A claim is for programs, and ends by itself. This does not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub begun: Option<Closed>,
    /// Who last changed what it asks for after it was made, and when. Until then the words are those of `asked_by`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<Closed>,
    /// The version whose words its result follows, if they are older than the words now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by_words: Option<Version>,
    /// What a person wants written, and the pages for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brief: Option<Brief>,
    /// The plan for it. Each job that a person gave in a message has one, also before anybody wrote a word of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<Plan>,
    /// The step of a plan that it is, and what that lets it do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned: Option<Planned>,
    /// Who handed it over to whom, the last one last.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub handed: Vec<Handed>,
    /// The pages that say how work is done there, from the workspace down. A claim fixes them. They are no inputs, so
    /// a result does not rest on them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applies: Vec<Applied>,
    /// Whether a person still writes it, so that no program takes it or hears of it. Without this it is handed over, as
    /// every task from before is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub writing: bool,
    /// The page that is its order, once a person handed it over. Without one its goal is the order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<PageOrder>,
    /// The page that says how such work is done, if a person chose one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follows: Option<Follows>,
    /// What an agent saw for each box of the order. It is only the word of the agent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seen: Vec<BoxSeen>,
    /// What an agent wants to know before it begins, while nobody has answered.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub questions: Vec<WorkQuestion>,
    /// What people answered to such questions, as it stands on the page of the task. An agent that writes the page anew
    /// must keep it there.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answered: Vec<String>,
    /// What it has to do with what agents learned.
    #[serde(default, skip_serializing_if = "Tips::is_empty")]
    pub tips: Tips,
    /// The tool that it asks, if it is a question to one. Only a runner takes such a task.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<Question>,
    /// The step of a run that it is, or that it is a part of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<StepOf>,
    /// The page that it is a question about, with the answer. Such a task gives words and changes no page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub under: Option<PageQuestion>,
    /// Whether a person must approve what it gave before it has passed. A step of a run says so in [`StepOf`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub needs_yes: bool,
    /// The results that it must give, if whoever asked named them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gives: Vec<Wanted>,
    /// Which of them were written under the newest claim.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub given: Vec<Key>,
    /// What it ended with before a no opened it again, if it is no step.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub earlier: Vec<Dependency>,
    /// The pages that it made and that a person puts at their place with a yes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drafts: Vec<Drafted>,
    /// Why it is needed, if whoever asked said so. One reason makes one task.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// What nobody else may hold while this task is claimed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locks: Vec<Key>,
    /// How often it was claimed since a person last looked at it.
    #[serde(default)]
    pub tries: u32,
    /// Who held it lately, so that nobody hides how deep their work is by ending it first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held_by: Vec<Holder>,
    /// How many tasks its own work has asked for.
    #[serde(default)]
    pub asked: u32,
    /// Where it stands.
    pub state: State,
    /// What the task gave, at exact versions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outputs: Vec<Dependency>,
    /// The last words about it: what was done, what is left, or the answer of a person.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// A result that a task must give.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wanted {
    /// Its key.
    pub key: Key,
    /// The form that it must have, in words, such as "one line, and in it only the number".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub form: String,
}

impl Task {
    /// The results that it must give and that nobody has written under the newest claim.
    pub fn missing(&self) -> impl Iterator<Item = &Key> {
        self.gives.iter().map(|wanted| &wanted.key).filter(|key| !self.given.contains(key))
    }
}

/// So that a task that was asked for alone has no number.
#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde gives a reference")]
fn is_first(number: &u32) -> bool {
    *number == 0
}

/// A question of a person under a page. The words of it are the goal of the task.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageQuestion {
    /// The page, at the version that the person read.
    pub page: Dependency,
    /// The answer, once there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<PageAnswer>,
    /// Who closed it, so that it no longer stands under the page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<Closed>,
    /// The comment that began the thread in which it was asked. Without one it began a thread itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread: Option<Key>,
    /// What was said there before it, and the marked words, for whoever answers. It gives no orders.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub so_far: String,
}

/// What an agent answered.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageAnswer {
    /// The words, in Markdown.
    pub text: String,
    /// The pages that it rests on, at the versions that were read.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rests_on: Vec<Dependency>,
    /// Who answered. On a server this comes from the key, never from the request.
    pub by: String,
    /// When.
    pub at: Timestamp,
}

/// Who did something, and when: closed a question, began a task by hand or changed its words.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Closed {
    /// Who.
    pub by: String,
    /// When.
    pub at: Timestamp,
}

/// What a person said they need, and what an agent would write for it. The words of the person are the goal of the task.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brief {
    /// The place. Every page of it comes there or below, and nowhere else.
    pub place: Key,
    /// The pages. The agent suggests them, and the person changes them. In the task that writes them they are the ones
    /// that the person chose.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<BriefPage>,
    /// The task that suggested them, in the task that writes them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<Dependency>,
}

/// One page of a brief.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BriefPage {
    /// Where it would stand.
    pub key: Key,
    /// What it would be called.
    pub title: String,
    /// What would stand in it, in one line.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub about: String,
}

/// The plan of a task. Its words are a page below that of the task. Here is only what a person said about them.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    /// Whether no page is written for the job before a person approved a plan.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub first: bool,
    /// The page. None before the agent has handed one in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<Key>,
    /// The version that a person approved last, and the tasks from it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<PlanYes>,
    /// What people answered to its questions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<PlanAnswer>,
}

/// The yes of a person to one version of a plan.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanYes {
    /// The page, at the version that was on the screen.
    pub page: Dependency,
    /// Who.
    pub by: String,
    /// When.
    pub at: Timestamp,
    /// The task of each step, by the name of the step.
    pub tasks: BTreeMap<String, Key>,
}

/// An answer to a question of a plan. It goes by the words of the question, because its number can move.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanAnswer {
    /// The question.
    pub question: String,
    /// The answer.
    pub answer: String,
    /// Who.
    pub by: String,
    /// When.
    pub at: Timestamp,
}

/// The page that is the order of a task.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageOrder {
    /// The page, at the version that counts. A claim sets it to the newest version for which a person stands, and whoever
    /// claimed the task works by that one.
    pub page: Dependency,
    /// The person who handed over that version, or wrote it after they or another one had handed over the one before.
    pub by: String,
    /// When.
    pub at: Timestamp,
    /// The answers of people that stand on the page only in a version that nobody handed over, because somebody else wrote
    /// there too. They are part of the order all the same.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<PlanAnswer>,
    /// Whether somebody only opened the task as a page. That is no order of theirs, so the task asks for a yes only if
    /// whoever made it said so. It ends as soon as a person writes there or hands the page over.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub only_opened: bool,
}

/// The page that a task follows.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Follows {
    /// The page.
    pub page: Key,
    /// The version that whoever claimed the task last works by. A claim sets it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<Version>,
    /// Whether a person had approved that version. If not, it is information and no rule.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub approved: bool,
}

/// What an agent saw for one box of its order. It goes by the words of the box, so with other words it says nothing.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoxSeen {
    /// The words beside the box.
    #[serde(rename = "box")]
    pub words: String,
    /// Whether the agent says that it is true.
    pub is: bool,
    /// What it saw, such as "152 words".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub saw: String,
    /// The agent.
    pub by: String,
    /// When.
    pub at: Timestamp,
}

/// Something that an agent asks before it begins.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkQuestion {
    /// The question, in one line.
    pub text: String,
    /// What to choose from, at most four. A person can always write another answer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<String>,
}

/// What a plan lets one of its tasks do.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Planned {
    /// The plan, at the version of the last yes that this task was in.
    pub plan: Dependency,
    /// The name of the step.
    pub step: String,
    /// Where it may write: there and below. Without a place, nowhere.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub places: Vec<Key>,
    /// The questions without whose answer it does not begin.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
    /// The names of the steps whose doers must not do it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_by: Vec<String>,
}

/// One hand-over of a task.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Handed {
    /// Who held it.
    pub by: Key,
    /// Whom it is for since then.
    pub to: Key,
    /// Why, and what was done so far.
    pub why: String,
    /// When.
    pub at: Timestamp,
}

/// A page that a task made and that needs a yes. Until then it stands only with the task, and is among no pages.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drafted {
    /// Where the draft is. Each time it is handed in, it gets one more version.
    pub key: Key,
    /// Where the agent wants it to stand.
    pub place: Key,
    /// Where a yes put it, and as which version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stands: Option<Dependency>,
    /// Whether its agent has no say in where it goes, because its task is a step of work that follows a page. Then `place`
    /// is only what its agent called it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stays: bool,
    /// What a person said about where it goes, instead of what the approved words say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen: Option<Chosen>,
    /// Whether its agent sent the work back with it. Then it is no result until it is handed in again, or until a person
    /// signs a result that rests on it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub went_back: bool,
}

/// Where a person wants a draft to go once it has a yes.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chosen {
    /// The place. Without one it stays with the work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<Key>,
    /// Who chose it.
    pub by: String,
}

impl Drafted {
    /// Every draft is below this key, and then below the name of its task.
    pub const SCOPE: &str = "sys/drafts";

    /// The place of a draft of this task. The first one has the number 1.
    pub fn key(task: &Key, number: usize) -> Key {
        let task = task.as_str().strip_prefix(Task::SCOPE).unwrap_or(task.as_str());
        Key::known(format!("{}/{}/{number}", Self::SCOPE, task.trim_start_matches('/')))
    }

    /// The task that a draft belongs to. `None` means that this is no place for one.
    pub fn task(key: &Key) -> Option<Key> {
        let (task, _) = key.as_str().strip_prefix(Self::SCOPE)?.strip_prefix('/')?.rsplit_once('/')?;
        Some(Key::known(format!("{}/{task}", Task::SCOPE)))
    }
}

/// Someone who held a task.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Holder {
    /// The name on the key, such as `agents/researcher`.
    pub by: String,
    /// The running copy.
    pub instance: String,
    /// When it claimed the task, or last renewed the claim.
    pub at: Timestamp,
}

impl Task {
    /// Every task is below this key.
    pub const SCOPE: &str = "sys/tasks";

    /// Reads the task that a fact holds, if it holds one.
    pub fn read(fact: &Fact) -> Option<Self> {
        marked(&fact.value, TASK)
    }

    /// The fact to store.
    pub fn fact(&self) -> Fact {
        Fact::new(json!({TASK: self}), Kind::Asserted, Status::Supported)
    }
}

impl Lock {
    /// Every lock is below this key.
    pub const SCOPE: &str = "sys/locks";

    /// Where the lock of a key is kept.
    pub fn key(of: &Key) -> Key {
        Key::known(format!("{}/{of}", Self::SCOPE))
    }

    /// Reads the lock that a fact holds, if it holds one.
    pub fn read(fact: &Fact) -> Option<Self> {
        marked(&fact.value, LOCK)
    }

    /// The fact to store.
    pub fn fact(&self) -> Fact {
        Fact::new(json!({LOCK: self}), Kind::Asserted, Status::Supported)
    }
}

/// Reads what an object with one single name holds under it.
fn marked<T: serde::de::DeserializeOwned>(value: &Value, name: &str) -> Option<T> {
    let fields = value.as_object().filter(|fields| fields.len() == 1)?;
    T::deserialize(fields.get(name)?).ok()
}

/// Something to work from.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    /// The fact or artifact.
    pub key: Key,
    /// The version to use. Without one, the claim takes the newest and writes it here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<Version>,
    /// Whether the claim chose the version. The next claim then chooses again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub newest: bool,
}

/// A page or a tip that came with a task when it was claimed.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Applied {
    /// Such as `prices/how-we-work` or `prices/tips/round-down`.
    pub key: Key,
    /// The version that came.
    pub version: Version,
    /// Whether a person had approved that version.
    pub approved: bool,
}

/// The tips of a task. A push says which were used, and a claim which were given.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Tips {
    /// Whether the task must not end without one that was used or newly written.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub needed: bool,
    /// Those that the last claim gave.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub given: Vec<Applied>,
    /// How many more would have fitted.
    #[serde(skip_serializing_if = "is_first")]
    pub more: u32,
    /// Those that its work used.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub used: Vec<Dependency>,
    /// Those that its work wrote. They are no outputs, so the next task does not get them, and nobody takes a decision
    /// about one for a decision about the work.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub learned: Vec<Dependency>,
}

impl Tips {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Where a task stands.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// Nobody works on it.
    Open,
    /// One instance works on it until its time ends.
    Claimed(Claim),
    /// Only a person can say how it goes on. The text says why.
    Waiting(String),
    /// It was finished.
    Done,
    /// It will not be done. The text says why.
    Dropped(String),
}

/// Who works on a task, and until when. The claim is known by the version of the task that it made.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    /// The name on the key, such as `agents/researcher` or `people/ana`.
    pub by: String,
    /// The running copy, so that a thousand with one name stay apart.
    pub instance: String,
    /// The version of the agent that works, if it is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<Dependency>,
    /// When the claim ends by itself.
    pub until: Timestamp,
    /// The number of the claim, if someone changed the task since. Whoever holds it goes on naming this one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim: Option<Version>,
    /// The version whose words the holder works by, if a person changed them since.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<Version>,
}

/// Says that a task holds a key. It is the value of the fact `sys/locks/` and that key, under the name `_lock`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lock {
    /// The task that holds it, or `None` if it is free.
    pub task: Option<Key>,
    /// When it ends by itself.
    pub until: Timestamp,
}
