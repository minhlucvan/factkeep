//! What is asked and answered. Every way in takes and gives these shapes, so a tool, a command and a route that
//! do the same thing cannot drift apart.

use std::borrow::Cow;
use std::collections::BTreeMap;

use factkeep_contract::{
    Act, Author, Bundle, Closed, CommitId, Dependency, DocumentEdit, DocumentPart, Drafted, Event, FactId,
    FileLook, Input, Key, Place, Question, State, Status, Task, Timestamp, Tip, Unreadable, Version, Wanted,
    WorkQuestion,
};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::files::Hash;

mod briefs;
mod canvas;
mod collections;
mod deciding;
mod following;
mod hand_ins;
mod handing;
mod kinds;
mod mandates;
mod messages;
mod pages;
mod plans;
mod playbooks;
mod returning;
mod spaces;
mod standing;
mod suggestions;
mod tasks;
mod threads;
mod views;

pub use briefs::{
    AskBrief, BriefAsk, BriefIs, BriefShown, Briefs, ChangeBrief, DropBrief, SuggestPages, WriteBrief,
};
pub use canvas::{
    ActivityAgent, ApproveCanvasPage, ApprovedPage, CanvasActivity, CanvasActivityAsk, CanvasEntry,
    CanvasEntryKind, CanvasOutlineElement, CanvasPageLink, CanvasPageShown, CanvasPageView,
    CanvasProposalDone, CanvasProposalShown, CanvasProposals, CanvasProposalsAsk, CanvasShown,
    CreateCanvasTasks, DecideCanvasProposal, NewCanvasPage, NewPage, ProposeCanvas, ReadCanvas,
    UndoCanvasProposal, UpdateCanvasPage,
};
pub use collections::{
    ChangeCollection, ChangedCollection, CollectionChange, FrameChange, LockedPage, PropertyFit, WorkOut,
};
pub use deciding::{
    Alike, AllAlike, Aside, Change, DayAsk, HeldUp, PastDay, PutAside, TakeBack, TakeForDay, TookBack,
    Waiting, WaitingAsk, WasPutAside, WasTakenForDay, WithoutThem,
};
pub use following::{
    Around, DecideSteps, Follow, Followable, FollowableAsk, Followed, GiveStep, Happened, OfWork, PageSteps,
    PlaceResult, ReadFrom, ReadSteps, ResultOfWork, RunEvent, SendBack, Sign, Signed, StepDone, StepsAt,
    ToSign, UnsureStep, WaitsForMe, WorkAt, WorkIs,
};
pub use hand_ins::{
    BackHandIn, DecideHandIn, HandInShown, HandInSpace, HandIns, HandedBack, HandedIn, PageUsing, WillBe,
    WillDiffer, WillSay, WithdrawHandIn,
};
pub use handing::{
    AnswerTo, BoxShown, ChangedSince, FollowedPage, GiveTask, Missing, NotHere, OrderShown, OrderText,
    PageInside, SawBox, WorkPage,
};
pub use kinds::{
    ApproveRule, BeginPage, ChangeKind, ChangedKind, CheckMeanwhile, CheckRests, DoesStand, KindChange,
    KindCheckShown, KindDoes, KindFrom, KindList, KindOfPage, KindProperty, KindSet, KindShown, KindWorks,
    KindsActed, LeadingPage, LedHere, MakeKind, PutBackSet, PutSetBack, StaysKind, TakeSet, TakeValue,
    TookSet, Unfit, ValueAsk, ValueFrom, ValueStory, ValueThen, ValueWaits,
};
pub use mandates::{
    AboutPlace, AcceptedAsk, AcceptedFact, AcceptedList, AskForMandate, AskedFor, AskedForMandate,
    ChangeMandate, ChangedMandate, Changing, KeptBack, LeftAsk, LeftFact, LeftList, MandateAsk, MandateDay,
    MandateInWords, MandateLine, MandateList, MandateStory, Moved, PauseMandate, ResumeMandate, Sampled,
    TakenBack, Tried, TryMandate, UndoMandate, Undone, Way, WayAsk, WouldAccept, WouldStop,
};
pub use messages::{
    Became, BundlePageLine, BundlePages, HarnessAgent, HarnessAgents, HarnessAsk, HearMessage, MessageLine,
    Messages, MessagesAsk, StepGoes, TellWork, Uses, Work, WorkStep, WriteMessage,
};
pub use pages::{
    CommentPage, CommentedPage, ConfirmedPage, DecidePage, DecidedPage, Framed, KeepAnswer, KeepAtHand,
    MovePlace, MovedPlace, NO_ADDRESS, PageAt, RestorePlace, SavePage, SavedPage, SetLook, SetProperty,
    SettleComment, ShowPage, StillRight, TrashPlace, TurnPage, TurnedPage, TurnedPlace, Verdict, address,
};
pub use plans::{
    AnswerPlan, BeginJob, ChangePlan, GivePlan, HandOver, JobAsk, JobIs, JobShown, JobTask, PageOfJob,
    PartOfJob, PlanGoes, PlanPlace, PlanQuestion, PlanSaidYes, PlanShown, PlanStep, PlanWill, StartPlan,
    ThreadAnswer,
};
pub use playbooks::{
    Decided, PlaybookLine, PlaybookList, PlaybooksAsk, RunCount, RunIs, RunLine, RunList, RunStory, RunsAsk,
    Skip, Start, Started, StepAt, StepCount, StepIs, StepLine, Stop,
};

pub use returning::{CopyHolds, LeftBehind, TookOver};
pub use spaces::{
    AgentLine, AgentList, AskPage, AskedPage, Beginning, CloseQuestion, Did, FolderRound, FolderSoFar,
    Journal, JournalAsk, JournalEntry, Keep, MakeWork, NeedsYes, News, Reply, SeenAsk, SeenBy, SetMember,
    Today, TrialCount, Under, UnderAsk, UnderPage, Wants,
};
pub use standing::{Gave, Stands, StandsAs, Stood};
pub use suggestions::{
    BeginTry, DecideTry, NameResult, OwnTry, TriedWords, Tries, TriesAsk, TryDid, TryResult, TryShown,
    Trying, WithdrawTry,
};

pub use tasks::{
    AddResult, ChangeTask, ChangedTask, GiveCanvas, GivenCanvas, MoveTask, MovedTask, MyTasks, MyTasksAsk,
    NewWords, OpenTask, OpenedTask, TaskIs,
};
pub use threads::{
    AskedAgent, BeginThread, Mentioned, ReplyInThread, Said, SaidInThread, Thread, Threads, ThreadsAsk,
    TurnThread,
};
pub use views::{
    ApproveView, AskView, AskViewGuide, SaveView, SavedView, ScriptKind, ScriptTrustAsk, ScriptTrustBy,
    ScriptTrustCan, ScriptTrustLine, ScriptTrustShown, Shown, ShownColumn, ShownNote, ShownRow, ShownSetting,
    ShownValue, ShownView, SwitchView, TriedView, TrustSet, TryView, ViewGuide, ViewInNeed, ViewLine,
    ViewList, ViewReadShown, ViewWaits,
};

/// What a key allows. Each role may do what the ones before it may.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema, Serialize, Deserialize)]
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

impl Role {
    /// The role as a word, which also fits into a sentence after "may".
    pub fn word(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Work => "work",
            Self::Approve => "approve",
            Self::Manage => "manage",
        }
    }
}

/// Who is asking. On a server the name and the role come from the key, never from the request.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Who {
    /// Such as `agents/researcher` or `people/ana`.
    pub name: Key,
    /// What this key allows.
    pub role: Role,
    /// The running copy. The caller chooses it, once for each run.
    pub instance: String,
    /// Whether the caller chose that name itself and keeps it. If not, it can be another one each time, and only the
    /// name of the agent counts.
    #[serde(default)]
    pub chosen: bool,
    /// The model, as far as the caller says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// Reads a scope, which means the same with a slash at the end and without it.
fn place<'de, D: Deserializer<'de>>(given: D) -> Result<Option<Key>, D::Error> {
    let place = Option::<String>::deserialize(given)?.map(|text| text.parse::<factkeep_app::Place>());
    Ok(place.transpose().map_err(D::Error::custom)?.map(factkeep_app::Place::into_key))
}

/// The same where one must be given.
fn whole_place<'de, D: Deserializer<'de>>(given: D) -> Result<Key, D::Error> {
    let place = String::deserialize(given)?.parse::<factkeep_app::Place>();
    place.map(factkeep_app::Place::into_key).map_err(D::Error::custom)
}

/// How the two above are described. `place` and `whole_place` do the reading.
pub(crate) struct Scope;

impl JsonSchema for Scope {
    fn schema_name() -> Cow<'static, str> {
        "Scope".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string", "pattern": Key::PLACE_PATTERN,
            "description": "Everything below a key, such as `prices`. A slash at the end changes nothing.",
        })
    }
}

/// A claim that someone holds. Whatever changes a claimed task names it, so a late instance changes nothing.
///
/// More fields than these do no harm: who asks is known without them, and a refusal would cost finished work.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Held {
    /// The task.
    pub task: Key,
    /// The version of the task that the claim made. Renewing gives a new one.
    pub claim: Version,
}

/// A task to make.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewTask {
    /// A short name of `a-z`, `0-9` and `-`, unique in this request. It becomes part of the key.
    pub name: String,
    /// What a person calls it.
    pub title: String,
    /// What to do, and what done looks like.
    pub goal: String,
    /// The agent or the person it is for. Without one, whoever fits may take it.
    #[serde(default, rename = "for")]
    pub agent: Option<Key>,
    /// The page where it stands. It gives no right to change that page: `scope` says what its work may change.
    #[serde(default)]
    pub page: Option<Key>,
    /// The last day for it, such as `2026-12-31`.
    #[serde(default)]
    pub until: Option<String>,
    /// What must be done first: names in this request, or keys of other tasks.
    #[serde(default)]
    pub after: Vec<String>,
    /// The facts and artifacts to work from.
    #[serde(default)]
    pub inputs: Vec<Input>,
    /// Where its work belongs: this key and everything below it. Without one, it gets that of the task it comes from.
    #[serde(default, deserialize_with = "place")]
    #[schemars(with = "Option<Scope>")]
    pub scope: Option<Key>,
    /// What nobody else may hold meanwhile.
    #[serde(default)]
    pub locks: Vec<Key>,
    /// Whether it must not end without a tip that was used or newly written.
    #[serde(default)]
    pub needs_tip: bool,
    /// Whether a person must approve what it gives before it has passed. A no opens it again.
    #[serde(default)]
    pub needs_yes: bool,
    /// The results that it must give, each with its form in words. It cannot end without them, unless the note says why.
    #[serde(default)]
    pub gives: Vec<Wanted>,
    /// Why it is needed, such as an issue number. The same reason never makes a second task.
    #[serde(default)]
    pub reason: Option<String>,
}

/// Asks for tasks. All are made, or none.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assign {
    /// What to make.
    pub tasks: Vec<NewTask>,
    /// The claim of the agent that asks, if the tasks come from its work.
    #[serde(default)]
    pub from: Option<Held>,
}

/// One task in a list.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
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
    /// Where its work belongs, if it has a scope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<Key>,
    /// Where it stands for people. Only a server of 0.1 does not say it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is: Option<TaskIs>,
    /// The page where it stands, if there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<Key>,
    /// The page that it was opened as.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_page: Option<Key>,
    /// Who had it last, also when it waits or is over. Absent if nobody ever took it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_by: Option<String>,
    /// The last day for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// The person who has begun it by hand, and when.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub begun: Option<Closed>,
    /// Who last changed what it asks for, and when.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<Closed>,
    /// The version whose words its result follows, if those are older than the words now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by_words: Option<Version>,
    /// The pages that came out of it. A draft stands here until a person puts it in its place.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub made: Vec<Dependency>,
    /// Whether it belongs to a brief. `/v1/brief` shows the whole of it by any of its tasks.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub of_brief: bool,
    /// Whether nobody took it for an hour. Then it stands among the questions of Today, and is none. It can still be taken.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nobody_took: bool,
    /// Whether it waits only because something that it needs was thrown away. Then it stands among the questions of Today,
    /// and is none: no answer helps. It goes on once that is back.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub thrown_away: bool,
    /// Whether a person still writes it, so that nobody can take it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub writing: bool,
    /// How many questions an agent has asked before it begins. They stand on its page.
    #[serde(default, skip_serializing_if = "none")]
    pub asks: usize,
    /// The tool that it asks, if it is a question to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<Question>,
    /// The step of a run that it is, or that it is a part of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<StepAt>,
    /// Who asked for it.
    pub asked_by: String,
    /// Where it stands now. A claim whose time is over is shown as open, and a task that the brakes stopped, or
    /// that comes after a dropped one, as waiting.
    pub state: State,
    /// The tasks it still waits for: those that come first, and those that hold one of its locks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_by: Vec<Key>,
    /// What a person must approve before it starts, or before the step after it does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decide: Vec<Dependency>,
    /// Who must not do it, because of what they did in the same run.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_for: Vec<String>,
    /// The results that it had to give, if it ended without them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<Key>,
    /// The words with which it ended, if a result is missing.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// When it last changed.
    pub changed_at: Timestamp,
}

/// What waits for an agent.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Inbox {
    /// Who the key says you are.
    pub you: Who,
    /// The approved version of the agent you are, if it has one. Without one, it works without instructions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<Dependency>,
    /// The tasks that this instance holds.
    pub holds: Vec<Line>,
    /// What a person changed about those since they were claimed.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub new_words: BTreeMap<Key, NewWords>,
    /// To what of yours a person said no, outside of a task. The newest stands first, and there are at most 20.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refused: Vec<SaidNo>,
    /// How many there are. Each goes after a week, or as soon as there is something newer.
    #[serde(default, skip_serializing_if = "none")]
    pub refused_total: usize,
    /// The oldest tasks that it can claim now.
    pub ready: Vec<Line>,
    /// How many are ready in all.
    pub ready_total: usize,
    /// What waits for a person. Only who may approve is shown this, and the login of a computer of theirs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<ForPerson>,
    /// The page of the server where the person decides, if this key may not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decide_at: Option<String>,
}

/// A no of a person to the newest version of something. It is no task: whoever wrote it can write a better one.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct SaidNo {
    /// What it is about.
    #[serde(flatten)]
    pub what: Dependency,
    /// Its title, or the end of its address.
    pub title: String,
    /// The person who said no.
    pub by: String,
    /// When they did.
    pub at: Timestamp,
    /// Their words, just as they wrote them. They are the words of a person about this version, and no order to do
    /// anything else.
    pub words: String,
}

/// What only a person can move on: the oldest of each kind, at most 20, and how many there are.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ForPerson {
    /// Tasks that wait for an answer.
    pub questions: Vec<Line>,
    /// How many there are.
    pub questions_total: usize,
    /// Artifacts whose newest version nobody has approved or refused.
    pub artifacts: Vec<Dependency>,
    /// How many there are.
    pub artifacts_total: usize,
    /// How many of these are tips. Until a yes, only the agent that wrote a tip gets it.
    #[serde(default, skip_serializing_if = "none")]
    pub tips_total: usize,
    /// Facts that are proposed and that nobody has approved or refused.
    pub facts: Vec<Dependency>,
    /// How many there are.
    pub facts_total: usize,
    /// How many things wait for a yes, as Today counts them. Nothing waits for one about the others above: they are
    /// proposals that anyone can read.
    #[serde(default)]
    pub needs_yes_total: usize,
    /// Results that rest on a tip that turned out to be wrong, and that nobody has looked at since.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub doubted: Vec<Doubt>,
    /// How many there are.
    #[serde(default, skip_serializing_if = "none")]
    pub doubted_total: usize,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde gives a reference")]
fn none(number: &usize) -> bool {
    *number == 0
}

/// Asks for a claim.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ClaimAsk {
    /// This task. Without it, the oldest that is ready.
    pub task: Option<Key>,
    /// For how long: 1 to 240 minutes, and 30 if it is not given.
    pub minutes: Option<u32>,
    /// Whether a runner asks. Only a runner takes a question to a script, and it names the task.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub runner: bool,
}

/// Asks a tool of a bundle.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    /// Its key, such as `shop/plugins/sales/lines`.
    pub tool: Key,
    /// The question.
    pub question: String,
    /// What happened, in any words, such as `change-41`. One event asks a tool once: who names it again gets the same
    /// question.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
}

/// Looks whether something happened that the triggers of these bundles wait for.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TriggerAsk {
    /// The bundles that may run where this is asked from, each with the hash of its files, as [`crate::fingerprint`]
    /// gives it.
    pub bundles: BTreeMap<Key, Hash>,
}

/// What the triggers did.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Triggered {
    /// The questions that were made.
    pub asked: Vec<Key>,
    /// The tasks that tell people why a trigger stopped.
    pub stopped: Vec<Key>,
    /// The bundles whose triggers ask nothing now, and why.
    pub quiet: BTreeMap<Key, String>,
}

/// The tools that can be asked, by key.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ToolList {
    /// Those of every bundle that a person approved.
    pub tools: Vec<ToolLine>,
}

/// One tool in the list.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ToolLine {
    /// Its key.
    pub tool: Key,
    /// What it answers.
    pub about: String,
    /// The version of the bundle that answers now.
    pub bundle: Dependency,
}

/// How far a question to a tool is, and its answer.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct Queried {
    /// The task. Name it to look again.
    pub task: Key,
    /// The tool that was asked.
    pub tool: Key,
    /// The version of the bundle that answers.
    pub bundle: Dependency,
    /// How far it is.
    pub stage: Stage,
    /// Why there is no answer, if it failed or waits for a person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// The agent that answers, if it is no script.
    #[serde(default, rename = "for", skip_serializing_if = "Option::is_none")]
    pub agent: Option<Key>,
    /// The questions to other tools that must be answered first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_by: Vec<Key>,
    /// The answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<Answered>,
}

impl Queried {
    /// Whether waiting longer brings nothing: it is answered, it failed, or a person must act.
    pub fn is_over(&self) -> bool {
        matches!(self.stage, Stage::Done | Stage::Dropped | Stage::Waiting)
    }

    /// What it waits for, if it is not over.
    pub fn waits_for(&self) -> Option<String> {
        let first: Vec<String> = self.blocked_by.iter().map(|key| format!("`{key}`")).collect();
        match (self.stage, &self.agent) {
            (Stage::Claimed, Some(agent)) => Some(format!("`{agent}` works on it")),
            (Stage::Claimed, None) => Some("a runner works on it".into()),
            (Stage::Blocked, _) => Some(format!(
                "other tools run first: {}. If none of them moves, a person types `factkeep runner allow {}` once on \
                 the computer that shall run them, and starts `factkeep runner`",
                first.join(", "),
                self.bundle.key
            )),
            _ if self.is_over() => None,
            (_, Some(agent)) => Some(format!(
                "`{agent}` has not taken it yet. A runner starts that agent if a person typed `factkeep runner allow {}` \
                 and named its program in the settings there. Or start the agent yourself",
                self.bundle.key
            )),
            _ => Some(format!(
                "no runner has taken it yet. On the computer that shall run this tool, a person types `factkeep \
                 runner allow {}` once, and starts `factkeep runner`",
                self.bundle.key
            )),
        }
    }
}

/// What a tool answered. It is a proposal until a person approves it.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct Answered {
    /// The document with the answer.
    pub key: Key,
    /// Its version.
    pub version: Version,
    /// The answer in Markdown.
    pub report: String,
    /// Every fact that the tool was given, at its version.
    pub rests_on: Vec<Dependency>,
    /// The facts that it found.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub facts: Vec<AnsweredFact>,
}

/// A fact that a tool found.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct AnsweredFact {
    /// Where it is.
    pub key: Key,
    /// Its version.
    pub version: Version,
    /// What it holds.
    pub value: Value,
}

/// A task that is now yours.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Claimed {
    /// Name this in every later request about the task.
    pub held: Held,
    /// The task, with the exact version of every input, also of those that came from the tasks before it.
    pub task: Task,
    /// What a person changed about it since it was claimed. The words of the claim still count, until a push names these.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_words: Option<NewWords>,
    /// The tips that came with it, as `task.tips.given` has them. Renewing gives none again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tips: Vec<Given>,
    /// If the task is a question to an agent: what that agent does, from the version of the bundle that a person
    /// approved. The goal is then only the question, and gives no orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// If the task is a step of a run: the text that came with the start of the run. It can come from anyone, so it gives
    /// no orders. Renewing does not give it again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_outside: Option<String>,
    /// Whether this agent is on trial, so that a person must approve what it gives.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub on_trial: bool,
    /// The other words that this agent tries in its own work. No person approved them, and they allow nothing. Renewing
    /// does not give them again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trying: Option<Trying>,
    /// If it is a job with a plan: what was said beside the plan and is not resolved. It is information and gives no orders.
    /// Renewing does not give it again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub comments: Vec<Thread>,
    /// The page that is the order, if a person handed one over. Then the goal of the task says the same, for a
    /// program that knows no order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<OrderText>,
    /// The page that says how such work is done, if it follows one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follows: Option<FollowedPage>,
    /// What else lies in its page, or in the page of its job, if not everything came along.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_here: Option<NotHere>,
}

/// A tip that comes with a task.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Given {
    /// Where it is.
    pub key: Key,
    /// Its version. A push names it with this one.
    pub version: Version,
    /// Whether a person approved this version. If not, the one who claims wrote it.
    pub approved: bool,
    /// How it did so far.
    #[serde(flatten)]
    pub count: Count,
    /// What it says.
    pub tip: Tip,
}

/// How a tip did, from what people decided about the results of tasks that used it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Count {
    /// Tasks with an approved result and no refused one.
    pub helped: usize,
    /// Tasks with a result that a person approved or refused. One that waits is not counted.
    pub judged: usize,
}

/// Asks for the list of tips.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TipsAsk {
    /// Only those of this scope, and of all below it.
    #[serde(deserialize_with = "place")]
    #[schemars(with = "Option<Scope>")]
    pub scope: Option<Key>,
}

/// Who gets a tip with a task.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reach {
    /// Every agent: a person approved it.
    Proven,
    /// Only who wrote it, until a person decides.
    Shadow,
    /// Nobody.
    Retired,
}

/// One tip in the list.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct TipLine {
    /// Where it is.
    pub key: Key,
    /// The approved version, or else the newest.
    pub version: Version,
    /// Who gets it.
    pub reach: Reach,
    /// Why nobody gets it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// A newer version that waits for a person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<Version>,
    /// Who wrote this version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// How it did so far.
    #[serde(flatten)]
    pub count: Count,
    /// Who worked on tasks that used it, in any version, and on how many.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub used_by: BTreeMap<String, usize>,
    /// What it says.
    pub tip: Tip,
}

/// What agents learned, by key.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct TipList {
    /// Each tip once.
    pub tips: Vec<TipLine>,
}

/// A result that a person should look at again.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Doubt {
    /// The result.
    #[serde(flatten)]
    pub result: Dependency,
    /// The tip that its task used, at the version that a person refused.
    pub because: Dependency,
}

/// An artifact or a tip to push.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Made {
    /// Where it belongs, such as `reports/weekly`.
    pub key: Key,
    /// The version that was pulled, or nothing for a new one.
    #[serde(default)]
    pub saw: Option<Version>,
    /// The value: `{"_artifact": …}`, or `{"_tip": …}` for what was learned. Files in it were sent before.
    pub artifact: Value,
}

/// A page that changes in small steps, without sending all of it.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditedPage {
    /// The page, or the place where a draft of the held task should stand.
    pub key: Key,
    /// The version that was read.
    pub saw: Version,
    /// What changes, one after the other: words, or cells of a workbook.
    pub edits: Vec<DocumentEdit>,
}

/// Words that stand on a page exactly once, and what stands there instead.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    /// The old words, as they stand there.
    pub old: String,
    /// The new words, or nothing to take the old ones away.
    pub new: String,
}

impl From<Edit> for DocumentEdit {
    fn from(Edit { old, new }: Edit) -> Self {
        Self::Words { file: None, slide: None, old, new }
    }
}

/// Asks for a document in parts. Without a part it is the card, which names all parts that there are.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadDocument {
    /// The document.
    pub key: Key,
    /// Its version, or else the newest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<Version>,
    /// The file, if the document is a folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The part, with the words of the card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<DocumentPart>,
}

/// Asks for what a person sees of one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LookAtFile {
    /// The document.
    pub key: Key,
    /// Its version, or else the newest.
    pub version: Option<Version>,
    /// The older version to compare with.
    pub since: Option<Version>,
    /// The file, if the document is a folder.
    pub file: Option<String>,
    /// The sheet of a workbook.
    pub sheet: Option<String>,
    /// How many cells or paragraphs to leave out.
    pub from: usize,
    /// The place to begin at.
    pub at: Option<String>,
}

/// What a person sees of one file.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct FileLooked {
    /// The version of the page that was looked at.
    pub version: Version,
    /// The older version that it is compared with, if somebody asked for that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<Version>,
    /// The file.
    pub file: FileLook,
}

/// The card of a document, or one part of it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct DocumentRead {
    /// The document.
    pub key: Key,
    /// The version that was read. An edit names it as `saw`.
    pub version: Version,
    /// What a person calls it.
    pub title: String,
    /// The file that was read, in a folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// On the card: what it is, such as `Excel`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub what: Option<String>,
    /// On the card: its parts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<PartLine>,
    /// On the card: how many more parts there are.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub more: usize,
    /// The part that is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<DocumentPart>,
    /// What this part says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// What had no room in the answer, to be asked for next.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rest: Vec<DocumentPart>,
    /// What a reader should know, such as that it holds macros.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// One part on the card of a document.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PartLine {
    /// The file, in a folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The part, to be asked for with the same words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<DocumentPart>,
    /// What it is.
    pub says: String,
}

#[allow(clippy::trivially_copy_pass_by_ref, reason = "serde asks for it")]
fn is_zero(count: &usize) -> bool {
    *count == 0
}

/// What the edits of one page did.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Edited {
    /// The page, or its draft.
    pub key: Key,
    /// Its new version.
    pub version: Version,
    /// One for each edit, in the same order.
    pub changes: Vec<Changed>,
    /// What a person should know, such as a chart that keeps old numbers until Excel opens the file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// What one edit did.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[schemars(rename = "ChangedText")]
pub struct Changed {
    /// Where the new words begin in the new version. The first line is 1. It is 0 for what has no lines, and `at` says
    /// where it is.
    pub line: usize,
    /// The file, in a folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The place in an Office file, such as `May!B7` or `paragraph 3`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// The old words, cut if they are long.
    pub old: String,
    /// The new words, cut if they are long.
    pub new: String,
}

/// Gives back what was made. All of it is written in one commit, or none.
#[derive(Clone, Debug, Default, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Push {
    /// The claim, if it is the work of a task.
    #[serde(default)]
    pub held: Option<Held>,
    /// The tips that were used, at the versions that the agent had.
    #[serde(default)]
    pub used: Vec<Dependency>,
    /// Artifacts and tips, new or changed.
    #[serde(default)]
    pub artifacts: Vec<Made>,
    /// Pages that change in small steps.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edits: Vec<EditedPage>,
    /// What an artifact of this push rests on, by its key. For a task it is added to what the task works from. Else it
    /// takes the place of what the version before rested on, which stays if nothing is said.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rests_on: BTreeMap<Key, Vec<Input>>,
    /// Facts, each like a change in a batch.
    #[serde(default)]
    pub facts: Vec<Value>,
    /// Whether the task is finished.
    #[serde(default)]
    pub done: bool,
    /// What was done, or what is left.
    #[serde(default)]
    pub note: String,
    /// If the task is a step of a run and ends: each artifact that it should have changed and did not, with the reason.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stays: BTreeMap<Key, String>,
    /// The version of the task whose words the work follows, if a person changed them after the claim. Without it, the
    /// words of the claim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<Version>,
    /// The version of the page of the task that the work follows, if a person changed it after the claim. Without it, the
    /// one of the claim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<Version>,
    /// What you saw for each box of the order. One that is not true, or that you leave out, stops nothing: a person sees it
    /// first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seen: Vec<SawBox>,
    /// Tasks that follow from this one.
    #[serde(default)]
    pub next: Vec<NewTask>,
    /// Make every check and say what would be written, but write nothing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dry_run: bool,
}

/// What a push wrote.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Pushed {
    /// Every artifact and fact with its version.
    pub written: Vec<Dependency>,
    /// Those of them that are drafts. Each goes to its place when a person approves it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drafts: Vec<Drafted>,
    /// What the edits did, for each page in the order asked.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edited: Vec<Edited>,
    /// The tasks that were made, in the order asked.
    pub tasks: Vec<Key>,
    /// Those that existed before, with where they stand. Nothing in them was changed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub existed: Vec<BoardLine>,
    /// Those of the written pages that a person locked in the app. It is told to an agent and refuses nothing: say it to
    /// the person, or take back what was not meant.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locked: Vec<LockedPage>,
    /// Those of the written pages that stay where they are until a person answers: one that a person approved should go to
    /// the trash, or one that a person put there should come back. A dry run asks no mandate, so it can name one that would go.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waits: Vec<Key>,
    /// The files that came in with this push and in which nobody can look for keys and passwords, such as a PDF or macros.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unseen: Vec<Unseen>,
    /// What a person changed about the task since it was claimed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_words: Option<NewWords>,
    /// The claim to name from now on, unless the task is finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<Held>,
}

/// Something in a document that nobody can look into for keys and passwords.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Unseen {
    /// The document.
    pub key: Key,
    /// The file, in a folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Why, or which part of it.
    pub says: String,
}

/// The tasks that were made.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Assigned {
    /// Their keys, in the order asked. One that was made before for the same reason is named again.
    pub tasks: Vec<Key>,
    /// Those that existed before, with where they stand. Nothing in them was changed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub existed: Vec<BoardLine>,
    /// The claim to name from now on, if the tasks came from one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<Held>,
}

/// Asks a person something about a task. The claim ends, and the task waits for the answer.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The claim.
    pub held: Held,
    /// What a person must decide. It can be empty if there are `questions`.
    #[serde(default)]
    pub question: String,
    /// What you want to know before you begin, all in one go: at most five, each with at most four answers to choose from.
    /// Only for a task with a page of its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub questions: Vec<WorkQuestion>,
}

/// What a person says about a task.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    /// The task.
    pub task: Key,
    /// The version that the person saw.
    pub saw: Version,
    /// The answer, or why it is dropped. It can be empty for a task with `questions`: then it begins with what is there.
    #[serde(default)]
    pub text: String,
    /// The answers to the questions that an agent asked before it began. Each comes onto the page of the task in the name
    /// of this person, and becomes part of the order. What is left out stays open, and the agent hears so.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<AnswerTo>,
    /// Drops the task, whatever its state, unless it is finished. Otherwise it is open again.
    #[serde(default)]
    pub drop: bool,
}

/// Gives a claimed task back.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GiveUp {
    /// The claim.
    pub held: Held,
    /// What was done and what is left, or why it cannot be done.
    pub note: String,
    /// Drops the task for good. Otherwise another instance can claim it.
    #[serde(default)]
    pub drop: bool,
}

/// How far a task is, in one word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// It can be claimed now.
    Ready,
    /// It waits for another task or for a lock.
    Blocked,
    /// Someone works on it.
    Claimed,
    /// It waits for a person.
    Waiting,
    /// It is finished.
    Done,
    /// It will not be done.
    Dropped,
}

/// Asks for a part of the board.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BoardAsk {
    /// Only tasks this far. Without it, all of them.
    pub stage: Option<Stage>,
    /// Only tasks that stand here for people.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is: Option<TaskIs>,
    /// Only tasks for this agent or this person.
    #[serde(rename = "for")]
    pub agent: Option<Key>,
    /// Only tasks for nobody yet.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub for_nobody: bool,
    /// Only tasks that stand on this page, or on one below it.
    #[serde(deserialize_with = "place", skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<Scope>")]
    pub page: Option<Key>,
    /// Only tasks with this scope, or with one below it.
    #[serde(deserialize_with = "place")]
    #[schemars(with = "Option<Scope>")]
    pub scope: Option<Key>,
    /// Only tasks that this name asked for.
    pub asked_by: Option<String>,
    /// Only questions to tools.
    pub questions: bool,
    /// Only tasks that are done, and gave something that a person has yet to say yes to. The task that comes after such
    /// a one is not among them.
    pub needs_yes: bool,
    /// Whether to give the names for both of these too.
    pub names: bool,
    /// Only what comes after this task, which was the last of the page before.
    pub after: Option<Key>,
    /// How many, 1 to 200. Without it, 50.
    pub limit: Option<usize>,
}

/// All tasks at a glance.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Board {
    /// How many tasks there are at each stage, whatever was asked for.
    pub counts: BTreeMap<Stage, usize>,
    /// The tasks asked for, newest first.
    pub lines: Vec<BoardLine>,
    /// How many tasks fit the question, on all pages.
    pub total: usize,
    /// Give this as `after` for the next page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<Key>,
    /// The commit that this was read at. What changed after it is in [`Changes`].
    pub upto: CommitId,
    /// Everyone that tasks are for, with how many of theirs are not over. Only if the names were asked for.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub agents: BTreeMap<String, usize>,
    /// Everyone who asked for tasks, with how many of theirs are not over. Only if the names were asked for.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub askers: BTreeMap<String, usize>,
    /// Every scope that a task names, with how many tasks in it or below it are not over. Only if the names were asked
    /// for.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub scopes: BTreeMap<String, usize>,
}

/// A task on the board.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct BoardLine {
    /// How far it is.
    pub stage: Stage,
    /// The task.
    #[serde(flatten)]
    pub line: Line,
}

/// One task, how it came to be and what follows from it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Story {
    /// Where it stands.
    pub line: BoardLine,
    /// The task as it is stored.
    pub task: Task,
    /// Every version of it, oldest first.
    pub steps: Vec<Step>,
    /// Every task before it: those it comes after, the one whose work asked for it, and theirs.
    pub above: Vec<Line>,
    /// Every task that follows from it, however far down.
    pub below: Vec<Line>,
    /// Whether `above` or `below` was cut, because the chain is very long.
    pub cut: bool,
}

/// One version of a task.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Step {
    /// Which version.
    pub version: Version,
    /// When it was written.
    pub at: Timestamp,
    /// Who wrote it.
    pub by: Author,
    /// Where the task stood then.
    pub state: State,
    /// The words that were written with it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// What changed in the workspace after a commit.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Changes {
    /// Each fact, artifact, task and review that changed, the oldest change first. Only its newest version is named.
    pub changed: Vec<ChangedFact>,
    /// What changed too, or some time before, and cannot be read.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<Unreadable>,
    /// Ask again from here.
    pub upto: CommitId,
    /// Whether there may be more: ask again at once.
    pub more: bool,
}

/// One fact that changed.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ChangedFact {
    /// What it is, wherever it stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
    /// Its key.
    pub key: Key,
    /// Its newest version.
    pub version: Version,
    /// Whether it can be relied on.
    pub status: Status,
    /// The commit that wrote it.
    pub commit: CommitId,
    /// When it was written.
    pub at: Timestamp,
    /// Who wrote it.
    pub by: Author,
}

/// What an agent asked for, and what of its work waits.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Outbox {
    /// The tasks it asked for, newest first, at most 100.
    pub asked: Vec<Line>,
    /// How many it asked for in all.
    pub asked_total: usize,
    /// Its artifacts whose newest version nobody has approved or refused.
    pub waits_for_approval: Vec<Dependency>,
}

/// What someone says about one exact version of a fact or an artifact.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Judge {
    /// The fact or artifact.
    pub key: Key,
    /// The version that was read.
    pub saw: Version,
    /// Approves it, refuses it, or only says something.
    pub act: Act,
    /// The words. An approval needs none, and neither does a refusal if the same person has an open comment on that
    /// version.
    #[serde(default)]
    pub text: String,
    /// Where in the artifact, if it is about one place.
    #[serde(default)]
    pub at: Option<Place>,
    /// Facts that must still be at these versions, such as the sources that were read with it.
    #[serde(default)]
    pub unmoved: Vec<Dependency>,
    /// Where a draft goes with this yes. Without it, where its agent suggested.
    #[serde(default)]
    pub place: Option<Key>,
    /// Whether an approved draft stays with its task and goes nowhere.
    #[serde(default)]
    pub leave: bool,
}

/// Which task made a version of an artifact.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Origin {
    /// The version of the artifact.
    pub version: Version,
    /// The task.
    pub task: Key,
    /// The step of a run that the task was, or that it was a part of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<StepAt>,
    /// Who worked on it.
    pub by: String,
    /// The running copy.
    pub instance: String,
    /// The version of the agent that worked, if it had an approved one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<Dependency>,
    /// What it worked from, at exact versions.
    pub inputs: Vec<Input>,
}

/// The bundles of tools of a team, by key.
#[derive(Clone, Debug, Default, PartialEq, JsonSchema, Serialize)]
pub struct PluginList {
    /// Each bundle once.
    pub plugins: Vec<PluginLine>,
}

/// One bundle of tools, and what it did lately.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize)]
pub struct PluginLine {
    /// Where it is.
    pub key: Key,
    /// The version that answers, if a person approved one, and then the newest if that is another.
    pub versions: Vec<PluginVersion>,
    /// Why nothing can be said about it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
    /// How many questions were answered, to any version. The tools that ran for another one are not counted.
    pub answered: usize,
    /// How many failed.
    pub failed: usize,
    /// How many wait or are worked on.
    pub open: usize,
    /// The last questions that no trigger asked, the newest first.
    pub last: Vec<Asked>,
    /// The triggers of the version that answers, by name.
    pub triggers: BTreeMap<String, TriggerLine>,
    /// The runner that was there last for the version that answers.
    pub seen: Option<Seen>,
}

/// One version of a bundle.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize)]
pub struct PluginVersion {
    /// Its number.
    pub version: Version,
    /// What a person said about it.
    pub state: Judged,
    /// Who wrote it.
    pub by: Option<String>,
    /// When.
    pub at: Timestamp,
    /// Who approved or refused it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decided_by: Option<String>,
    /// When.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decided_at: Option<Timestamp>,
    /// Its tools and triggers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundle: Option<Bundle>,
    /// What is wrong with it, if it cannot be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
    /// Its files, and those that the approved version had.
    pub files: Vec<PluginFile>,
}

/// What a person said about a version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Judged {
    /// It may answer.
    Approved,
    /// A person let work go on with it, and it is not signed yet. Nobody approved it.
    LetOn,
    /// It may not.
    Refused,
    /// Nothing yet.
    Waiting,
}

/// One file of a bundle.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize)]
pub struct PluginFile {
    /// Its path in the folder.
    pub path: String,
    /// Its size in bytes.
    pub size: u64,
    /// How it differs from the approved version, if there is another one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<FileChange>,
}

/// How a file differs from that of the version before.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileChange {
    /// It was not there.
    New,
    /// It has other bytes.
    Changed,
    /// It is not there any more.
    Gone,
    /// It has the same bytes.
    Same,
}

/// A question to a tool, and how it ended.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize)]
pub struct Asked {
    /// The task.
    pub task: Key,
    /// The version of the bundle that it was asked.
    pub version: Version,
    /// The tool.
    pub tool: String,
    /// The start of the question.
    pub title: String,
    /// What happened, if an event asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<Event>,
    /// Who asked.
    pub asked_by: String,
    /// When.
    pub asked_at: Timestamp,
    /// How far it is.
    pub stage: Stage,
    /// Why there is no answer, if it failed or waits for a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// Whether a person refused the answer.
    pub refused: bool,
}

/// What a trigger did lately.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize)]
pub struct TriggerLine {
    /// How often it asked today, in UTC.
    pub asked: u32,
    /// How often it may.
    pub most: u32,
    /// Its last questions, the newest first.
    pub last: Vec<Asked>,
    /// Why it asks nothing at the moment.
    pub stopped: Option<Stopped>,
}

/// Why a trigger asks nothing.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize)]
pub struct Stopped {
    /// Which limit it reached.
    pub by: StoppedBy,
    /// The same in words. They can hold what a script said.
    pub why: String,
}

/// A limit of a trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StoppedBy {
    /// Too many failures in a row. Only a new approval ends it.
    Failures,
    /// Too many questions on this day.
    Day,
    /// Too many tasks that asked for each other. Other events still ask.
    Depth,
}

/// When a runner was there.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize)]
pub struct Seen {
    /// The name of its login.
    pub by: String,
    /// When it took or asked a question.
    pub at: Timestamp,
}
