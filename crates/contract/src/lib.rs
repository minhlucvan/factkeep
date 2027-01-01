//! The shapes and the store trait that every Factkeep crate shares.
//!
//! This crate is the contract. Other crates and documents point here and never restate it.
//! It performs no input or output.

mod access;
mod address;
mod artifact;
mod author;
mod bundle;
mod canvas;
mod cell;
mod changed;
mod collection;
mod document;
mod edge;
mod face;
mod fact;
mod folder;
mod hand_in;
mod kept_view;
mod key;
mod looked;
mod mandate;
mod member;
mod message;
pub mod moves;
mod page_kind;
mod path;
mod playbook;
mod property;
mod recipe;
mod reserved;
mod rules;
mod run;
mod shared;
mod steps;
mod store;
mod suggestion;
mod task;
mod time;
mod tip;
pub mod tree;
mod trust;
mod types;
mod view;
pub mod wire;

pub use access::{Access, Level, WrongAccess};
pub use address::{Address, Before, FactId, InvalidId, Meant};
pub use artifact::{
    Act, Artifact, Asks, Body, Bytes, Cite, File, FileRef, InvalidShape, Place, Review, Table, document_type,
};
pub use author::{Author, MAX_NAME};
pub use bundle::{
    AnswerFact, AppPart, Bundle, BundlePage, Event, GivenAnswer, GivenFact, Harness, Mark, Marks, On,
    Question, RuleYes, Tool, ToolAnswer, ToolRequest, Trigger,
};
pub use canvas::{
    Canvas, CanvasAt, CanvasElement, CanvasKind, CanvasOp, CanvasPoint, CanvasProposal, CanvasProposalAct,
    CanvasProposalDecision, CanvasProposalStatus, CanvasShape,
};
pub use cell::{Cell, CellAt, CellBlock, CellValue, InvalidCell, sheet_in_address};
pub use collection::{
    Ask, Collection, Condition, FieldKind, Font, Frame, GivenType, Layout, Only, Order, SavedView, Sort,
    Test, View, Views, is_beside, is_views, place_of_views, views_of,
};
pub use document::{DocumentEdit, DocumentPart, InvalidPart, Span};
pub use edge::Edge;
pub use face::{Color, Cover, Face};
pub use fact::{Dependency, Evidence, Fact, Kind, Period, Record, Status, Version};
pub use folder::{Folder, FromFile, HeldBack, HeldFor, LeftOut, Part};
pub use hand_in::{HandIn, HandInEnd, HandInEnded, HandedKind, HandedNow, HandedPart};
pub use kept_view::{KeptView, VIEWS, ViewSwitch, view_at, view_name};
pub use key::{InvalidKey, Key};
pub use looked::{
    FileLook, InSearch, InTable, LookedArea, LookedCell, LookedChange, LookedKind, LookedParagraph,
    LookedSheet, LookedSlide, NotCompared, NotShown, NotShownKind, Unopened, UnopenedWhy, UnseenChange,
    UnseenKind,
};
pub use mandate::{
    AlsoLeft, AskJudge, AskTool, Check, CheckInWords, Checked, Corrections, Covers, Mandate, Pause, Rule,
    Ruling, Says, Stopped, StoppedBy, Tally, Word,
};
pub use member::{Leave, Member, Seat, Sees, Stands};
pub use message::{Halt, Heard, Message, Saying};
pub use page_kind::{
    KindCheck, KindRule, PageKind, Sentence, Then, When, Whom, beginning_of, kind_of_beginning,
};
pub use path::problem as path_problem;
pub use playbook::{Playbook, PlaybookStep};
pub use property::{AddUp, Choice, FromPages, Means, Property};
pub use recipe::{How, MAX_RECIPE, Ran, Recipe, Script};
pub use reserved::{
    belongs_to_tasks, check_move, desk_of, desk_view_name, desk_view_of, desk_views_scope, is_desk, is_kept,
    is_today, mark, own_desk, today_of,
};
pub use rules::{Needed, Rules, is_rules, place_of_rules, rules_of};
pub use run::{Run, Said, SentBack, Stays, StepOf};
/// The type of [`Fact::value`], for crates that need no other part of `serde_json`.
pub use serde_json::Value;
pub use steps::{PageRead, PageStep, Steps};
pub use store::{
    At, Changed, Commit, CommitId, Committed, Expected, MAX_KEY, MAX_NESTING, MAX_PART, Page, Store,
    StoreError, Unreadable, Which, Write, all_or_unreadable,
};
pub use suggestion::{SaidOfTry, Suggestion, Tried, TryAct, TryState, Wrote};
pub use task::{
    Applied, BoxSeen, Brief, BriefPage, Chosen, Claim, Closed, Drafted, Follows, Handed, Holder, Input, Lock,
    PageAnswer, PageOrder, PageQuestion, Plan, PlanAnswer, PlanYes, Planned, State, Task, Tips, Wanted,
    WorkQuestion,
};
pub use time::{Clock, InvalidTime, Timestamp};
pub use tip::Tip;
pub use tree::{Change, Entry, Pointer, Spot, Still};
pub use trust::{ScriptTrust, TrustFor};
pub use types::{TYPE_WORD, is_type, type_at, type_name};
pub use view::{
    Each, Every, Given, Look, ReadFrom, Show, ViewAsk, ViewFile, ViewNamed, ViewNamedThere, ViewNames,
    ViewOver, ViewRead, ViewSetting, ViewSort, ViewWork, WorkHow,
};
