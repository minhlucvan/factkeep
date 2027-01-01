//! What a person or an agent asks of a canvas proposal, and what they get back.

use factkeep_contract::{
    CanvasOp, CanvasProposal, CanvasProposalAct, CanvasShape, Dependency, FactId, Halt, Key, Timestamp,
    Version,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{BoardLine, NewTask, PageAt, Work};

/// Asks for a canvas change to wait as a proposal. Needs `work`. The author comes from the key.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposeCanvas {
    /// The canvas that it changes.
    pub key: Key,
    /// The version of the canvas that the agent saw.
    pub saw: Version,
    /// The typed changes, in order.
    pub operations: Vec<CanvasOp>,
}

/// A person accepts or rejects a canvas proposal. Only a person who may work decides.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecideCanvasProposal {
    /// The proposal.
    pub proposal: Key,
    /// The version of the proposal that was read.
    pub saw: Version,
    /// Accept it as one new canvas version, or reject it.
    pub act: CanvasProposalAct,
}

/// A person undoes an accepted canvas proposal. Only a person who may work undoes.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UndoCanvasProposal {
    /// The accepted proposal.
    pub proposal: Key,
    /// The version of the proposal that was read.
    pub saw: Version,
    /// The canvas version that holds the accepted change.
    pub canvas_saw: Version,
}

/// What came of a proposal: its version after this act, and the new canvas version when one was written.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanvasProposalDone {
    /// The proposal, at the version after this act.
    pub proposal: Dependency,
    /// The new canvas version, when the proposal was accepted or undone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canvas: Option<Dependency>,
}

/// Reads one version of a canvas as an outline, in parts.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadCanvas {
    /// The canvas.
    pub key: Key,
    /// The version to read. Without it, the newest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<Version>,
    /// The ID of the last element of the part before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// How many elements to show, 1 to 100. Without it, 50.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
}

/// One element of a canvas, as a text reader sees it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanvasOutlineElement {
    /// The stable ID.
    pub id: String,
    /// What it is: text, sticky, shape, connector, ink, frame or card.
    pub kind: String,
    /// Its words, if any.
    pub text: String,
    /// The frame that holds it, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<String>,
    /// The shape, for a shape element.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<CanvasShape>,
    /// The element a connector starts at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The element a connector ends at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// The fact that a card names, when the reader may read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<Key>,
    /// The version that a card names, when the reader may read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<Version>,
    /// Whether the reader may read what a card names.
    pub readable: bool,
}

/// A canvas as an outline, with its version and the part that came.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanvasShown {
    /// The canvas.
    pub key: Key,
    /// The version that is shown.
    pub version: Version,
    /// Its title, if it can be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The elements of this part, in drawing order.
    pub elements: Vec<CanvasOutlineElement>,
    /// How many elements the canvas has.
    pub total: usize,
    /// How many elements come after this part.
    pub left: usize,
    /// The ID to pass as `after` for the next part.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    /// The pages that come from this canvas, the newest first. Each rests on a version of it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<CanvasPageLink>,
    /// The tasks that name this canvas in their inputs or that a card on it names, at their state now, the newest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tasks: Vec<BoardLine>,
}

/// The view of a page that was made from a canvas. It is ordinary page content, never a new body or kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanvasPageView {
    /// Goal, what is known, the approach, open questions, sources, tasks and the human check.
    Plan,
    /// A short summary of what the canvas holds.
    Summary,
    /// What was decided, why, and what would change it.
    Decision,
    /// A short brief.
    Brief,
    /// A page of its own, with no view through the canvas.
    #[default]
    Free,
}

impl CanvasPageView {
    /// The word that the source part of the page carries.
    pub fn word(self) -> &'static str {
        match self {
            Self::Plan => "plan",
            Self::Summary => "summary",
            Self::Decision => "decision",
            Self::Brief => "brief",
            Self::Free => "free",
        }
    }

    /// The view that this word names, if one does.
    pub fn of(word: &str) -> Option<Self> {
        match word.trim() {
            "plan" => Some(Self::Plan),
            "summary" => Some(Self::Summary),
            "decision" => Some(Self::Decision),
            "brief" => Some(Self::Brief),
            "free" => Some(Self::Free),
            _ => None,
        }
    }
}

/// The version of a page that a person approved, who approved it, and when.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ApprovedPage {
    /// The version that is approved.
    pub version: Version,
    /// The person who said yes.
    pub by: String,
    /// When they did, as the record says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Timestamp>,
}

/// A page made from a canvas, as a person reads it and the page actions answer it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct CanvasPageShown {
    /// The page at the version shown.
    pub page: PageAt,
    /// The canvas and the version that the page pins in its `rests_on`.
    pub canvas: Dependency,
    /// The stable IDs of the elements and frames that the page lists.
    pub elements: Vec<String>,
    /// The view of the page.
    pub view: CanvasPageView,
    /// Whether the canvas has a newer version than the one that the page pins.
    pub stale: bool,
    /// The newest version of the canvas, if it can be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canvas_newest: Option<Version>,
    /// The last version of this page that a person approved, if one is approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<ApprovedPage>,
    /// The tasks that name this page, at their state now, the newest first.
    #[serde(default)]
    pub tasks: Vec<BoardLine>,
}

/// A page as a canvas links to it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct CanvasPageLink {
    /// Where the page stands.
    pub key: Key,
    /// What the page is, wherever it stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
    /// The newest version of the page.
    pub version: Version,
    /// What the page is called.
    pub title: String,
    /// The version of this canvas that the page pins.
    pub canvas_version: Version,
    /// The stable IDs of the elements and frames that the page lists.
    pub elements: Vec<String>,
    /// The view of the page.
    pub view: CanvasPageView,
    /// Whether this canvas has moved since the page pinned it.
    pub stale: bool,
    /// The last version of the page that a person approved, if one is approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<ApprovedPage>,
    /// Whether the page is in the trash.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trashed: bool,
}

/// A page to make from a canvas.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewPage {
    /// Where the page stands. It is an ordinary page, so any free address does.
    pub key: Key,
    /// What it is called. Without it, the title of the canvas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Which view of the page it is. Without it, an ordinary free page.
    #[serde(default)]
    pub view: CanvasPageView,
    /// The main text. Without it, it is written from the view and the elements used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Makes an ordinary page from a canvas. Needs `work`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewCanvasPage {
    /// The canvas and the version that the page is made from.
    pub canvas: Dependency,
    /// The elements and frames that the page uses, by stable ID. Without any, the whole canvas.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub elements: Vec<String>,
    /// The page to make: its address, title, view and text.
    pub page: NewPage,
}

/// Brings a page made from a canvas up to a newer version of it. Needs `work`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateCanvasPage {
    /// The page, at the version that was read.
    pub page: Dependency,
    /// The canvas, at the version to bring the page up to.
    pub canvas: Dependency,
    /// The elements and frames that the page uses, by stable ID. Without any, those that it used before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub elements: Vec<String>,
    /// A new title. Without it, the page keeps its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The new main text. Without it, the page keeps its own and only its sources change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// A person approves a page made from a canvas. Needs `approve`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApproveCanvasPage {
    /// The page and the version to approve.
    pub page: Dependency,
    /// Words that go with the yes.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// What moved under the page, at the versions that were read, when the page is out of date and still right.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub moved: Vec<Dependency>,
}

/// Creates ordinary tasks from an approved page made from a canvas. Needs `work`, and a person.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateCanvasTasks {
    /// The page and the version that was approved.
    pub page: Dependency,
    /// The tasks to make. Each names the page and the canvas at their pinned versions and stands on the page.
    pub tasks: Vec<NewTask>,
}

/// Which proposals to list for a canvas.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanvasProposalsAsk {
    /// The canvas.
    pub canvas: Key,
}

/// One proposal of a canvas, with its record.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanvasProposalShown {
    /// The proposal's key.
    pub key: Key,
    /// The newest version of the proposal.
    pub version: Version,
    /// Its record.
    pub proposal: CanvasProposal,
}

/// The proposals of a canvas, the oldest first.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanvasProposals {
    /// The canvas.
    pub canvas: Key,
    /// Its proposals.
    pub proposals: Vec<CanvasProposalShown>,
}

/// Asks for the Activity drawer of a canvas.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanvasActivityAsk {
    /// The canvas.
    pub canvas: Key,
}

/// What the Activity drawer of a canvas is: a read of pending proposals, open tasks, its agents and recent entries.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct CanvasActivity {
    /// The canvas.
    pub canvas: Key,
    /// Its newest version.
    pub version: Version,
    /// Its title.
    pub title: String,
    /// The proposals that wait for a person, the oldest first.
    pub proposals: Vec<CanvasProposalShown>,
    /// The tasks that are not over and name this canvas in their inputs or stand on it, the oldest first.
    pub tasks: Vec<BoardLine>,
    /// The agents that appear in the entries, proposals or tasks, by key.
    pub agents: Vec<ActivityAgent>,
    /// Recent entries from comments, tasks and proposals, the newest first.
    pub entries: Vec<CanvasEntry>,
    /// Whether older entries were left out.
    pub more: bool,
}

/// One agent that appears on a canvas, and whether a harness of a bundle runs it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ActivityAgent {
    /// Its key.
    pub agent: Key,
    /// Whether a bundle's harness runs it, as its approved folder says. Only a server knows the rest of its work.
    pub harness: bool,
    /// Why it takes no work, if so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub halted: Option<Halt>,
    /// What it does right now. Only a server knows this, and only when a harness runs it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work: Option<Work>,
}

/// Which kind of entry an Activity entry is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanvasEntryKind {
    /// A comment on the canvas or on one of its elements.
    Comment,
    /// A task that names the canvas.
    Task,
    /// A proposal for a change to the canvas.
    Proposal,
}

/// One recent entry of the Activity drawer. It is a comment, a task or a proposal, never a message.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct CanvasEntry {
    /// What kind of thing it is.
    pub kind: CanvasEntryKind,
    /// Its key: the comment, the task or the proposal.
    pub key: Key,
    /// Its version.
    pub version: Version,
    /// When.
    pub at: Timestamp,
    /// Who made it, as the record says.
    pub by: String,
    /// The words of a comment, the title of a task, or the state of a proposal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The element or frame that a comment is anchored to, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element: Option<String>,
    /// The thread that a comment belongs to, if it is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread: Option<Key>,
}
