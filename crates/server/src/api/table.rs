//! Every address that this server answers, one line for each.
//!
//! The routes and the description are both made from these lines, so an address that nobody described does not exist. What
//! is still beside them is in `routes.rs`, on a list that may only get shorter.

use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodRouter, any, get, post, put};
use factkeep_contract::wire::{Commit, Get, Histories, Keys, Records, Scan, Since};
use factkeep_contract::{Changed, Committed, Dependency};
use factkeep_review::{FileShown, OnlyPeople};
use factkeep_team::shapes::{
    AcceptedAsk, AddResult, AgentLine, AllAlike, Answer, AnswerPlan, ApproveCanvasPage, ApproveRule,
    ApproveView, Ask, AskBrief, AskForMandate, AskPage, AskView, AskViewGuide, AskedForMandate, AskedPage,
    Assign, Assigned, BeginJob, BeginPage, BeginThread, BeginTry, Beginning, BriefAsk, BriefShown, Briefs,
    BundlePages, CanvasActivity, CanvasActivityAsk, CanvasPageShown, CanvasProposalDone, CanvasProposals,
    CanvasProposalsAsk, CanvasShown, ChangeBrief, ChangeCollection, ChangeKind, ChangeMandate, ChangePlan,
    ChangeTask, ChangedCollection, ChangedKind, ChangedMandate, ChangedTask, ClaimAsk, CloseQuestion,
    CommentPage, CommentedPage, ConfirmedPage, CreateCanvasTasks, DayAsk, DecideHandIn, DecidePage,
    DecideSteps, DecidedPage, DocumentRead, DropBrief, FileLooked, FolderRound, Follow, FollowableAsk,
    Followed, Framed, GiveCanvas, GivePlan, GiveStep, GiveTask, GiveUp, GivenCanvas, HandInSpace, HandIns,
    HandOver, HandedIn, HarnessAgents, HarnessAsk, HearMessage, Inbox, JobAsk, JobShown, KeepAnswer,
    KeepAtHand, KindList, LeftAsk, Line, MakeKind, MakeWork, MandateAsk, MandateList, Messages, MessagesAsk,
    MovePlace, MoveTask, MovedPlace, MovedTask, MyTasks, MyTasksAsk, NameResult, NewCanvasPage, OpenTask,
    OpenedTask, PageAt, PageSteps, PastDay, PauseMandate, PlaceResult, PlaybookLine, PlaybookList,
    PlaybooksAsk, PluginList, ProposeCanvas, Push, Pushed, PutAside, PutBackSet, PutSetBack, Queried, Query,
    ReadCanvas, ReadDocument, ReadFrom, ReadSteps, Reply, ReplyInThread, RestorePlace, ResumeMandate, Role,
    RunLine, RunList, RunStory, RunsAsk, SaidInThread, SavePage, SaveView, SavedPage, SavedView,
    ScriptTrustAsk, ScriptTrustShown, SeenAsk, SendBack, SetLook, SetMember, SetProperty, SettleComment,
    ShowPage, ShownView, Sign, Skip, Start, StartPlan, Started, StepDone, StillRight, Stop, SuggestPages,
    SwitchView, TakeBack, TakeForDay, TakeSet, TakeValue, TellWork, Thread, Threads, ThreadsAsk, TipsAsk,
    TookBack, TookSet, ToolList, TrashPlace, TriedView, TriggerAsk, Triggered, TrustSet, TryMandate, TryView,
    TurnPage, TurnThread, TurnedPage, TurnedPlace, Under, UndoCanvasProposal, UndoMandate, Undone,
    UpdateCanvasPage, ValueAsk, ValueStory, ViewGuide, ViewList, Waiting, WaitingAsk, WasPutAside,
    WasTakenForDay, Way, WayAsk, WithdrawHandIn, WithdrawTry, Work, WriteBrief, WriteMessage,
};
use schemars::{JsonSchema, Schema, SchemaGenerator};

use crate::access::{
    AgentProfileAsk, AgentProfileSet, KeyOnly, LaunchAsk, LaunchPostAsk, LaunchPreview, ModelsView,
    ProfileAddAsk, ProfileChangeAsk, ProfileRemoveAsk, ProfilesView, ResolvedLaunch, ResolvedRun,
    RouteAddAsk, RouteChangeAsk, RouteRemoveAsk, RunnerAsk, VaultAddAsk, VaultRemoveAsk, VaultReplaceAsk,
    VaultView,
};
use crate::api::actions::access as action_access;
use crate::api::actions::suggestions::{DecideSuggestion, DecidedSuggestion};
use crate::api::actions::{self, Did, collections, following, work};
use crate::api::lists::Part;
use crate::api::reads::access as read_access;
use crate::api::reads::hand_ins::{self, HandInAsk, HandInRead, HandInsAsk};
use crate::api::reads::messages;
use crate::api::reads::news::{self, NewsAsk, NewsTold};
use crate::api::reads::suggestions::{self, SuggestionAsk, SuggestionList, SuggestionShown, SuggestionsAsk};
use crate::api::reads::work::{AcceptedRead, LeftRead, MandateRead, TriedRead};
use crate::api::reads::{
    canvas as read_canvas, canvas_activity as read_canvas_activity, following as read_following,
    lists as read_lists, pages, people as read_people, views as read_views, work as read_work,
};
use crate::api::{mark, openapi};
use crate::app::{
    EndKey, EndedKey, KeyList, MadeBy, MadeKey, MemberList, NamesAsk, NamesShown, NewKey, NewRole, StartAsk,
    StartText,
};
use crate::caller::{Caller, WHO_IT_IS};
use crate::collection::{AskRows, Rows, RowsAsk};
use crate::editor::Versions;
use crate::favourites::Favourites;
use crate::graph::{Graph, GraphAsk};
use crate::inside::{FileOpened, FileSaved, OpenFile, SaveFile};
use crate::join::Typed;
use crate::listing::{FindAsk, FoundPages, Places, PlacesAsk};
use crate::login::{AgentAsk, ComputerAsk, EndLogin, EndedLogins, Logins, NewLogin};
use crate::map::{Map, MapAsk};
use crate::news::line;
use crate::offered::{
    AgentSetup, BeginAgent, OfferList, OpenAgent, SetupAsk, TakeOffer, ThisAgent, TookOffer,
};
use crate::refused::Refused;
use crate::returning::{BringBack, CameBack, ComeBack, CopiesAsk, CopyList, WayBack};
use crate::routes::{InboxAsk, PlaybookAsk, QueriedAsk, RunAsk, TaskAsk};
use crate::start::Ways;
use crate::trash::{ThrownPages, TrashAsk};
use crate::trust::Trust;
use crate::{Server, bytes, frame, join, mcp, page, routes, space};

/// The status for whoever has the answer already.
pub(crate) const UNCHANGED: u16 = 304;
/// The status if the bytes are at another address.
pub(crate) const ELSEWHERE: u16 = 303;

/// Who may ask.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Needs {
    /// Everybody.
    Nothing,
    /// Whoever is logged in, whichever space that is for. The route looks for itself.
    AnyLogin,
    /// Whoever is logged in to the space with at least this role.
    Role(Role),
}

/// How a type is described.
pub(crate) type Shape = fn(&mut SchemaGenerator) -> Schema;

/// What a request or an answer holds.
#[derive(Clone, Copy)]
pub(crate) enum Holds {
    Nothing,
    Json(Shape),
    /// Bytes that nobody reads here.
    Bytes,
    /// Something with rules of its own, such as a page for a browser. It is not described further.
    Other,
}

/// A status and the word of the refusal.
pub(crate) type Refusal = (u16, &'static str);

/// Any address may give these.
pub(crate) const ALWAYS: &[Refusal] =
    &[(400, "invalid"), (400, "old_client"), (400, "old_server"), (429, "busy"), (500, "storage")];
/// Any address with a body.
pub(crate) const BODY: &[Refusal] = &[(408, "slow"), (413, "too_large")];
/// Any address that needs a login.
pub(crate) const LOGIN: &[Refusal] = &[(400, "which_space"), (401, "no_key"), (404, "no_space")];
/// Any address that needs a login, apart from [`WHO_IT_IS`]: a person took the agent out of the team.
const OUT: &[Refusal] = &[(403, "out")];
/// Any address that works in a space.
pub(crate) const SPACE: &[Refusal] = &[(403, "forbidden"), (503, "busy")];

/// Whatever reads a request strictly.
const NAMES: &[Refusal] = &[(400, "unknown_name")];

/// Where the actions stand.
pub(crate) const ACTIONS: &str = "/v1/do/";

pub(crate) struct Route {
    pub method: &'static str,
    pub path: &'static str,
    /// What programs call it. It never changes.
    pub name: &'static str,
    /// What it does, in one sentence.
    pub says: &'static str,
    pub needs: Needs,
    /// The rule that keeps it for people, if it is one that always needs a person.
    pub rule: Option<OnlyPeople>,
    /// What stands behind `?`, as a type with a field for each.
    pub asks: Option<Shape>,
    pub takes: Holds,
    pub gives: Holds,
    /// How it can end well.
    pub good: &'static [u16],
    /// What it refuses besides what is common to all.
    pub refuses: &'static [Refusal],
    open: fn() -> MethodRouter<Arc<Server>>,
}

/// How `T` is described.
const fn json<T: JsonSchema>() -> Holds {
    Holds::Json(SchemaGenerator::subschema_for::<T>)
}

impl Route {
    const fn new(
        method: &'static str,
        path: &'static str,
        name: &'static str,
        says: &'static str,
        open: fn() -> MethodRouter<Arc<Server>>,
    ) -> Self {
        Self {
            method,
            path,
            name,
            says,
            needs: Needs::Role(Role::Read),
            rule: None,
            asks: None,
            takes: Holds::Nothing,
            gives: Holds::Nothing,
            good: &[200],
            refuses: &[],
            open,
        }
    }

    /// Something to look at by its address. The answer gets a mark.
    const fn read(
        path: &'static str,
        name: &'static str,
        says: &'static str,
        open: fn() -> MethodRouter<Arc<Server>>,
    ) -> Self {
        Self { good: &[200, UNCHANGED], ..Self::new("GET", path, name, says, open) }
    }

    /// Whether whoever has the mark of the last answer hears that nothing changed.
    pub(crate) fn is_marked(&self) -> bool {
        self.good.contains(&UNCHANGED)
    }

    const fn action(
        path: &'static str,
        name: &'static str,
        says: &'static str,
        open: fn() -> MethodRouter<Arc<Server>>,
    ) -> Self {
        Self { refuses: ACTION, ..Self::new("POST", path, name, says, open) }
    }

    /// Whether it refuses a field that it does not have by its name. The older addresses only say that something is wrong.
    fn names_what_is_wrong(&self) -> bool {
        self.is_marked() || self.path.starts_with(ACTIONS) || self.path.starts_with("/v1/ask/")
    }

    /// Whether it is one of the pages and doors that have rules of their own.
    pub(crate) fn is_described(&self) -> bool {
        self.path.starts_with("/v1/") || self.path == "/healthz"
    }

    /// Whatever it can refuse.
    pub(crate) fn refusals(&self) -> Vec<Refusal> {
        let body: &[Refusal] = if matches!(self.takes, Holds::Nothing) { &[] } else { BODY };
        let login: &[Refusal] = if self.needs == Needs::Nothing { &[] } else { LOGIN };
        let out: &[Refusal] = if self.needs == Needs::Nothing || self.path == WHO_IT_IS { &[] } else { OUT };
        let space: &[Refusal] = if matches!(self.needs, Needs::Role(_)) { SPACE } else { &[] };
        let names: &[Refusal] = if self.names_what_is_wrong() { NAMES } else { &[] };
        let mut all = [ALWAYS, body, login, out, space, names, self.refuses].concat();
        all.sort_unstable();
        all.dedup();
        all
    }
}

pub(crate) const ROUTES: &[Route] = &[
    Route {
        needs: Needs::Nothing,
        gives: Holds::Other,
        ..Route::new(
            "GET",
            "/frame/{ticket}/bridge/read",
            "frame_bridge_read",
            "Reads one named read of a trusted frame's view, without a login. The ticket is the only secret.",
            || get(frame::bridge_read),
        )
    },
    Route {
        needs: Needs::Nothing,
        gives: Holds::Other,
        ..Route::new(
            "GET",
            "/frame/{ticket}/bridge/on",
            "frame_bridge_on",
            "Says whether the rows of a named read changed since a token, without a login.",
            || get(frame::bridge_on),
        )
    },
    Route {
        needs: Needs::Nothing,
        gives: Holds::Other,
        ..Route::new(
            "GET",
            "/frame/{ticket}/file/{*path}",
            "frame_file",
            "Serves a file of a trusted frame's exact version, without a login. The ticket is the only secret.",
            || get(frame::frame_file),
        )
    },
    Route {
        needs: Needs::Nothing,
        gives: json::<routes::Health>(),
        ..Route::new("GET", "/healthz", "health", "Says that the server runs.", || get(routes::health))
    },
    Route {
        needs: Needs::Nothing,
        gives: Holds::Json(openapi::itself),
        ..Route::new("GET", "/v1/openapi.json", "description", "Gives this description.", || {
            get(openapi::give)
        })
    },
    Route {
        gives: json::<routes::Me>(),
        ..Route::read("/v1/me", "me", "Says who asks, in which space, and what they may do.", || {
            get(routes::me)
        })
    },
    Route {
        needs: Needs::AnyLogin,
        gives: json::<space::Spaces>(),
        ..Route::read(
            "/v1/spaces",
            "spaces",
            "Lists the spaces that this browser or key opens. It needs no space in front.",
            || get(space::list),
        )
    },
    Route {
        needs: Needs::AnyLogin,
        gives: Holds::Other,
        ..Route::new(
            "GET",
            "/v1/news",
            "news",
            "Tells as server-sent events what changes in all spaces of this login. The events are those of `ask_news`, \
             and a mark in `Last-Event-ID` goes on from there. The last event of a message has the mark as its `id`: \
             whoever has it heard all before it.",
            || get(line::open),
        )
    },
    Route {
        needs: Needs::AnyLogin,
        takes: json::<NewsAsk>(),
        gives: json::<NewsTold>(),
        refuses: &[(403, "forbidden")],
        ..Route::new(
            "POST",
            "/v1/ask/news",
            "ask_news",
            "Says what changed after a mark in all spaces of this login, and can wait for it.",
            || post(news::news),
        )
    },
    Route {
        needs: Needs::Nothing,
        takes: json::<join::JoinAsk>(),
        gives: json::<join::Code>(),
        ..Route::new(
            "POST",
            "/v1/join",
            "join",
            "Gives a computer without a key a code to show, and a secret to wait with.",
            || post(join::ask),
        )
    },
    Route {
        needs: Needs::Nothing,
        takes: json::<join::WaitAsk>(),
        gives: json::<join::Decided>(),
        refuses: &[(404, "not_found")],
        ..Route::new(
            "POST",
            "/v1/join/wait",
            "join_wait",
            "Says whether a person let the computer in. A yes or a no is said once.",
            || post(join::wait),
        )
    },
    Route {
        takes: json::<Get>(),
        gives: json::<Records>(),
        refuses: STORE,
        ..Route::new(
            "POST",
            "/v1/store/get",
            "store_get",
            "Reads one version of each fact, as of a moment.",
            || post(routes::store_get),
        )
    },
    Route {
        takes: json::<Get>(),
        gives: json::<Histories>(),
        refuses: STORE,
        ..Route::new(
            "POST",
            "/v1/store/history",
            "store_history",
            "Reads every version of each fact.",
            || post(routes::store_history),
        )
    },
    Route {
        takes: json::<Scan>(),
        gives: json::<Keys>(),
        refuses: STORE,
        ..Route::new(
            "POST",
            "/v1/store/scan",
            "store_scan",
            "Lists the keys of a scope in order, in parts.",
            || post(routes::store_scan),
        )
    },
    Route {
        takes: json::<Since>(),
        gives: json::<Changed>(),
        refuses: STORE,
        ..Route::new(
            "POST",
            "/v1/store/changed",
            "store_changed",
            "Gives what changed after a commit, in parts.",
            || post(routes::store_changed),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<Commit>(),
        gives: json::<Committed>(),
        refuses: &[
            (400, "unreadable"),
            (403, "replaced"),
            (404, "unknown_commit"),
            (409, "conflict"),
            (409, "moved"),
            (409, "name_taken"),
        ],
        ..Route::new(
            "POST",
            "/v1/store/commit",
            "store_commit",
            "Writes all of these versions, or none. A key that may only work writes what is `proposed`.",
            || post(routes::store_commit),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<routes::FileAsk>),
        gives: Holds::Bytes,
        refuses: &[(404, "not_found")],
        ..Route::new(
            "GET",
            "/v1/files/{sha}",
            "file_get",
            "Gives a file, named by the SHA-256 of its bytes. `HEAD` says only whether it is here.",
            || get(routes::file_get),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: Holds::Bytes,
        gives: json::<routes::Kept>(),
        good: &[200, 201],
        refuses: &[(403, "only_sees")],
        ..Route::new(
            "PUT",
            "/v1/files/{sha}",
            "file_put",
            "Keeps a file, if its bytes have this SHA-256.",
            || put(routes::file_put),
        )
    },
    Route {
        needs: Needs::Nothing,
        takes: Holds::Bytes,
        gives: json::<bytes::Came>(),
        refuses: bytes::REFUSES,
        ..Route::new(
            "PUT",
            bytes::PATH,
            "bytes_put",
            "Takes the bytes of one file once. The tool `push` of `/mcp` gives the secret for `Authorization: Bearer`, and \
             no other key opens this.",
            || put(bytes::take_in),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<InboxAsk>),
        gives: json::<Inbox>(),
        ..Route::read(
            "/v1/inbox",
            "inbox",
            "Gives the tasks that wait for you, and those that you hold.",
            || get(read_work::inbox),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<read_lists::TasksAsk>),
        gives: json::<Part<read_lists::Tasks>>(),
        refuses: CURSOR,
        ..Route::read("/v1/tasks", "tasks", "Lists tasks, the newest first.", || get(read_lists::tasks))
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<BriefAsk>),
        gives: json::<BriefShown>(),
        refuses: &[(404, "not_found")],
        ..Route::read("/v1/brief", "brief", "Gives a brief with its pages, by any of its tasks.", || {
            get(read_work::brief)
        })
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<JobAsk>),
        gives: json::<JobShown>(),
        refuses: &[(404, "not_found"), (503, "behind")],
        ..Route::read(
            "/v1/job",
            "job",
            "Gives a job with its plan as it was understood, and its tasks, by any of its tasks.",
            || get(read_work::job),
        )
    },
    Route {
        gives: json::<Briefs>(),
        ..Route::read("/v1/briefs", "briefs", "Lists your briefs whose pages are not chosen yet.", || {
            get(read_work::briefs)
        })
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<MyTasksAsk>),
        gives: json::<MyTasks>(),
        ..Route::read(
            "/v1/my-tasks",
            "my_tasks",
            "Gives your own tasks: this week, later, done, and what you asked others for.",
            || get(read_work::my_tasks),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<TaskAsk>),
        gives: json::<read_work::TaskStory>(),
        refuses: &[(404, "not_found")],
        ..Route::read(
            "/v1/task",
            "task",
            "Gives one task, with each version of it and all that comes before and after it.",
            || get(read_work::task),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<SuggestionsAsk>),
        gives: json::<Part<SuggestionList>>(),
        refuses: SUGGESTIONS,
        ..Route::read(
            "/v1/suggestions",
            "suggestions",
            "Lists other words that agents try beside pages, the one that changed last first.",
            || get(suggestions::list),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<SuggestionAsk>),
        gives: json::<SuggestionShown>(),
        refuses: &[(404, "not_found")],
        ..Route::read(
            "/v1/suggestion",
            "suggestion",
            "Gives one of them, with its results and all that a person needs to decide.",
            || get(suggestions::one),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<HandInsAsk>),
        gives: json::<HandIns>(),
        ..Route::read(
            "/v1/hand-ins",
            "hand_ins",
            "Lists what waits of the spaces that somebody handed in as files, the oldest first.",
            || get(hand_ins::list),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<HandInAsk>),
        gives: json::<HandInRead>(),
        refuses: &[(404, "not_found")],
        ..Route::read(
            "/v1/hand-in",
            "hand_in",
            "Gives one of them: all that a yes would change, as far as you may read it.",
            || get(hand_ins::one),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<RunsAsk>),
        gives: json::<Part<RunList>>(),
        ..Route::read("/v1/runs", "runs", "Lists the runs of playbooks, the newest first.", || {
            get(read_work::runs)
        })
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<RunAsk>),
        gives: json::<RunStory>(),
        refuses: &[(404, "not_found")],
        ..Route::read("/v1/run", "run", "Gives one run, with each step.", || get(read_work::run))
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<pages::OfPage>),
        gives: json::<PageSteps>(),
        refuses: &[(404, "not_found"), (404, "unknown_name")],
        ..Route::read(
            "/v1/page/steps",
            "page_steps",
            "Gives the steps of a page: those that a person approved, those that wait, and whether the text is newer.",
            || get(read_following::steps),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<FollowableAsk>),
        gives: json::<Part<read_following::FollowableList>>(),
        ..Route::read("/v1/steps", "steps", "Lists the pages that work can follow.", || {
            get(read_following::followable)
        })
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<PlaybooksAsk>),
        gives: json::<Part<PlaybookList>>(),
        ..Route::read("/v1/playbooks", "playbooks", "Lists the playbooks.", || get(read_work::playbooks))
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<PlaybookAsk>),
        gives: json::<PlaybookLine>(),
        refuses: &[(404, "not_found")],
        ..Route::read("/v1/playbook", "playbook", "Gives one playbook, with how its runs went.", || {
            get(read_work::playbook)
        })
    },
    Route {
        gives: json::<Part<MandateList>>(),
        ..Route::read(
            "/v1/mandates",
            "mandates",
            "Lists the mandates: what a person approved ahead of time, and how far each is.",
            || get(read_work::mandates),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<AcceptedAsk>),
        gives: json::<Part<AcceptedRead>>(),
        ..Route::read(
            "/v1/accepted",
            "accepted",
            "Lists the facts that a mandate accepted and that still stand, the newest first.",
            || get(read_work::accepted),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<MandateAsk>),
        gives: json::<MandateRead>(),
        refuses: &[(404, "not_found")],
        ..Route::read(
            "/v1/mandate",
            "mandate",
            "Gives one mandate in words, with its checks, how it went and the policies that hold where it works.",
            || get(read_work::mandate),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<LeftAsk>),
        gives: json::<Part<LeftRead>>(),
        ..Route::read(
            "/v1/left",
            "left",
            "Lists what one mandate left to a person and nobody decided since, each with the reason, the newest first.",
            || get(read_work::left),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<WayAsk>),
        gives: json::<Way>(),
        refuses: &[(404, "not_found")],
        ..Route::read(
            "/v1/way",
            "way",
            "Says how one accepted version came: its source, who wrote it, the checks, the mandate and who gave that.",
            || get(read_work::way),
        )
    },
    Route {
        takes: json::<ReadDocument>(),
        gives: json::<DocumentRead>(),
        refuses: &[(404, "not_found")],
        ..Route::new(
            "POST",
            "/v1/ask/document",
            "ask_document",
            "Says what a document is and which parts it has, or gives one part of it as text.",
            || post(pages::document),
        )
    },
    Route {
        takes: json::<TryMandate>(),
        gives: json::<TriedRead>(),
        ..Route::new(
            "POST",
            "/v1/ask/mandate",
            "ask_mandate",
            "Says what a mandate would have done with the changes of the last days. It writes nothing.",
            || post(read_work::try_mandate),
        )
    },
    Route {
        gives: json::<Part<ToolList>>(),
        ..Route::read("/v1/tools", "tools", "Lists the tools of bundles that can be asked.", || {
            get(read_work::tools)
        })
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<QueriedAsk>),
        gives: json::<Queried>(),
        refuses: &[(404, "not_found")],
        ..Route::read(
            "/v1/tool-answer",
            "tool_answer",
            "Says how far a question to a tool is, and gives its answer.",
            || get(read_work::tool_answer),
        )
    },
    Route {
        gives: json::<Part<PluginList>>(),
        ..Route::read("/v1/plugins", "plugins", "Lists the bundles of tools, with each version.", || {
            get(read_work::plugins)
        })
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<TipsAsk>),
        gives: json::<Part<read_work::TipsRead>>(),
        ..Route::read("/v1/tips", "tips", "Lists what agents learned.", || get(read_work::tips))
    },
    Route {
        gives: json::<Beginning>(),
        ..Route::read("/v1/beginning", "beginning", "Says how far a new space is.", || {
            get(read_work::beginning)
        })
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<read_lists::QuestionsAsk>),
        gives: json::<Part<Under>>(),
        refuses: &[(400, "wrong_cursor"), (404, "not_found")],
        ..Route::read(
            "/v1/page/questions",
            "page_questions",
            "Lists the questions under a page, the newest first.",
            || get(read_lists::questions),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<ThreadsAsk>),
        gives: json::<Threads>(),
        refuses: &[(404, "not_found")],
        ..Route::read(
            "/v1/page/threads",
            "page_threads",
            "Lists what people and agents say about a page, thread by thread.",
            || get(read_work::threads),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<pages::PageAsk>),
        gives: json::<pages::PageRead>(),
        refuses: &[(404, "not_found"), (404, "unknown_name")],
        ..Route::read(
            "/v1/page",
            "page",
            "Gives one version of a page or another fact, with all that a person needs to judge it. Name it by `id` or `key`.",
            || get(pages::page),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<pages::FileOfPage>),
        gives: json::<FileShown>(),
        refuses: &[(404, "not_found"), (404, "unknown_name")],
        ..Route::read(
            "/v1/page/file",
            "page_file",
            "Gives one file of a page that is a folder, and how it differs from an older version. Name the page by `id` or `key`.",
            || get(pages::file),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<OpenFile>),
        gives: json::<FileOpened>(),
        refuses: &[(404, "not_found"), (404, "unknown_name")],
        ..Route::read(
            "/v1/page/file/edit",
            "page_file_edit",
            "Gives one Markdown file of a page that is a folder, as the editor holds it. Name the page by `key` and the file by `path`.",
            || get(pages::file_edit),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<SaveFile>(),
        gives: json::<Did<FileSaved>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/page.file.save",
            "page_file_save",
            "Saves one Markdown file of a folder of a page as a new version of the folder.",
            || post(actions::pages::file_save),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<pages::LookOfPage>),
        gives: json::<pages::Of<FileLooked>>(),
        refuses: &[(404, "not_found"), (404, "unknown_name")],
        ..Route::read(
            "/v1/page/look",
            "page_file_look",
            "Shows a part of a file for Excel, Word or PowerPoint in words, what changed since an older version, and what is not shown. Name the page by `id` or `key`.",
            || get(pages::look),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<PlacesAsk>),
        gives: json::<Part<Places>>(),
        refuses: LISTED,
        ..Route::read("/v1/pages", "pages", "Lists what stands directly below a place, by key.", || {
            get(read_lists::pages)
        })
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<FindAsk>),
        gives: json::<Part<FoundPages>>(),
        refuses: LISTED,
        ..Route::read(
            "/v1/find",
            "find",
            "Finds the pages that have all these words, the best first.",
            || get(read_lists::find),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<MapAsk>),
        gives: json::<Map>(),
        refuses: &[(404, "not_found"), (404, "unknown_name"), (503, "behind")],
        ..Route::read(
            "/v1/map",
            "map",
            "Says what is in a space or a place, how much of it is approved, and which rules hold there.",
            || get(read_lists::map),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<GraphAsk>),
        gives: json::<Part<Graph>>(),
        refuses: &[(404, "not_found"), (404, "unknown_name"), (503, "behind")],
        ..Route::read(
            "/v1/graph",
            "graph",
            "Gives the pages, values and mandates of a space or a place, with the lines between them and to who made and approved them.",
            || get(read_lists::graph),
        )
    },
    Route {
        gives: json::<Part<Trust>>(),
        refuses: &[(503, "behind")],
        ..Route::read(
            "/v1/trust",
            "trust",
            "Lists the policies of a space, those that wait for a yes, and what always needs a person.",
            || get(read_people::trust),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<TrashAsk>),
        gives: json::<Part<ThrownPages>>(),
        refuses: LISTED,
        ..Route::read("/v1/trash", "trash", "Lists the pages in the trash, the newest first.", || {
            get(read_lists::trash)
        })
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<RowsAsk>),
        gives: json::<Part<Rows>>(),
        refuses: &[(400, "wrong_cursor"), (404, "not_found"), (404, "unknown_name"), (503, "behind")],
        ..Route::read("/v1/rows", "rows", "Gives the pages of a collection in a saved view.", || {
            get(read_lists::rows)
        })
    },
    Route {
        gives: json::<KindList>(),
        refuses: &[(503, "behind")],
        ..Route::read(
            "/v1/kinds",
            "kinds",
            "Lists the kinds of pages, with what each has and does, and the ready-made sets.",
            || get(read_lists::kinds),
        )
    },
    Route {
        takes: json::<AskRows>(),
        gives: json::<Part<Rows>>(),
        refuses: &[(400, "wrong_cursor"), (404, "unknown_name"), (503, "behind")],
        ..Route::new(
            "POST",
            "/v1/ask/rows",
            "ask_rows",
            "Gives the pages of a collection in a view that need not be saved.",
            || post(read_lists::ask_rows),
        )
    },
    Route {
        gives: json::<Part<ViewList>>(),
        ..Route::read("/v1/views", "views", "Lists the views that you may read, by title.", || {
            get(read_views::list)
        })
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<ScriptTrustAsk>),
        gives: json::<ScriptTrustShown>(),
        refuses: &[(404, "not_found"), (503, "behind")],
        ..Route::read(
            "/v1/trust/script",
            "script_trust",
            "Says what the scripts of one page or view version are trusted for, and what it reads and may reach.",
            || get(read_views::script_trust),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<AskViewGuide>),
        gives: json::<ViewGuide>(),
        ..Route::read(
            "/v1/views/guide",
            "view_guide",
            "Says how to write a view, and which kinds and properties there are to show.",
            || get(read_views::guide),
        )
    },
    Route {
        takes: json::<AskView>(),
        gives: json::<ShownView>(),
        refuses: &[(404, "not_found"), (503, "busy")],
        ..Route::new(
            "POST",
            "/v1/ask/view",
            "ask_view",
            "Gives what a view shows, worked out now and with your own rights. It ends after two seconds.",
            || post(read_views::answer),
        )
    },
    Route {
        takes: json::<TryView>(),
        gives: json::<TriedView>(),
        refuses: &[(503, "busy")],
        ..Route::new(
            "POST",
            "/v1/ask/view_try",
            "try_view",
            "Says what is wrong with the file of a view, or what it would show. It stores nothing.",
            || post(read_views::try_it),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<read_lists::ChangesAsk>),
        gives: json::<Part<read_lists::ChangedFacts>>(),
        refuses: &[(400, "wrong_cursor"), (404, "unknown_commit")],
        ..Route::read(
            "/v1/changes",
            "changes",
            "Says what changed after a commit and by whom, the oldest change first.",
            || get(read_lists::changes),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<read_lists::JournalPart>),
        gives: json::<Part<read_lists::Entries>>(),
        refuses: LISTED,
        ..Route::read("/v1/journal", "journal", "Says who did what, the newest first.", || {
            get(read_lists::journal)
        })
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<read_lists::TodayAsk>),
        gives: json::<Part<read_lists::TodayRead>>(),
        refuses: CURSOR,
        ..Route::read(
            "/v1/today",
            "today",
            "Gives what a person has to look at. Only a person can ask.",
            || get(read_lists::today),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<DayAsk>),
        gives: json::<PastDay>(),
        ..Route::read(
            "/v1/today/past",
            "today_past",
            "Gives what you decided and finished on a day that is over, and what mandates accepted then.",
            || get(read_work::past_day),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Decide),
        asks: Some(SchemaGenerator::subschema_for::<WaitingAsk>),
        gives: json::<Waiting>(),
        refuses: &[(404, "not_found")],
        ..Route::read(
            "/v1/today/one",
            "today_one",
            "Gives what a yes to one thing would change, why it was made, and what rests on it.",
            || get(read_work::today_one),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Decide),
        gives: json::<AllAlike>(),
        ..Route::read(
            "/v1/today/alike",
            "today_alike",
            "Gives the small changes that wait and that you can look at together.",
            || get(read_work::today_alike),
        )
    },
    Route {
        gives: json::<pages::Waits>(),
        ..Route::read(
            "/v1/waiting",
            "waiting",
            "Gives what waits for a person, what needs attention, and what became of your own work.",
            || get(pages::waiting),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<StartAsk>),
        gives: json::<StartText>(),
        refuses: &[(403, "needs_yes")],
        ..Route::read(
            "/v1/start-text",
            "start_text",
            "Gives the words that a person pastes to start an agent. They hold no key.",
            || get(pages::start_text),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<pages::OfPage>),
        gives: json::<Part<pages::Of<Versions>>>(),
        refuses: &[(404, "not_found"), (404, "unknown_name")],
        ..Route::read(
            "/v1/page/versions",
            "page_versions",
            "Lists the versions of a page, the newest first. What one person saved within a short time is one line. Name the page by `id` or `key`.",
            || get(pages::versions),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<ValueAsk>),
        gives: json::<ValueStory>(),
        refuses: &[(404, "not_found"), (404, "unknown_name")],
        ..Route::read(
            "/v1/page/value",
            "page_value",
            "Says who wrote one value of a page, from what, what stood there before, and what waits for a yes.",
            || get(pages::value),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<pages::OfPage>),
        gives: json::<Part<pages::Of<MadeBy>>>(),
        refuses: &[(404, "unknown_name")],
        ..Route::read(
            "/v1/page/made",
            "page_made",
            "Says which task made each version of a page, and from what. Name the page by `id` or `key`.",
            || get(pages::made),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<pages::ContentAsk>),
        gives: Holds::Bytes,
        good: &[200, ELSEWHERE, UNCHANGED],
        refuses: &[(404, "not_found"), (404, "unknown_name")],
        ..Route::read(
            "/v1/page/content",
            "page_content",
            "Gives what a version of a page holds, to save. What is large can be at another address, which is then named. Name the page by `id` or `key`.",
            || get(pages::content),
        )
    },
    Route {
        takes: json::<NamesAsk>(),
        gives: json::<NamesShown>(),
        ..Route::new("POST", "/v1/ask/names", "names", "Says what people call these things.", || {
            post(pages::names)
        })
    },
    Route {
        gives: json::<Part<Favourites>>(),
        refuses: &[(503, "behind")],
        ..Route::read(
            "/v1/favourites",
            "favourites",
            "Lists what a person keeps at hand. Only their own key or browser sees it.",
            || get(pages::favourites),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<MessagesAsk>),
        gives: json::<Messages>(),
        refuses: MESSAGE,
        ..Route::read(
            "/v1/messages",
            "messages",
            "Gives the talk with an agent, and whether it is stopped.",
            || get(messages::list),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<messages::WorkAsk>),
        gives: json::<Work>(),
        refuses: MESSAGE,
        ..Route::read(
            "/v1/work",
            "work",
            "Says what an agent with a harness does right now. This is never stored.",
            || get(messages::work),
        )
    },
    Route {
        gives: json::<Part<BundlePages>>(),
        ..Route::read(
            "/v1/bundle/pages",
            "bundle_pages",
            "Lists the pages that approved bundles bring into the app.",
            || get(messages::brought),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<HarnessAsk>),
        gives: json::<HarnessAgents>(),
        ..Route::read(
            "/v1/bundle/agents",
            "bundle_agents",
            "Lists the agents that the harness of a bundle runs, with what each does now and the tokens it used today.",
            || get(messages::harnessed),
        )
    },
    Route {
        gives: json::<OfferList>(),
        ..Route::read(
            "/v1/offers",
            "offers",
            "Lists the agents that come with the program, each with its handbook, and the plugins.",
            || get(read_people::offers),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<SetupAsk>),
        gives: json::<AgentSetup>(),
        refuses: &[(404, "not_found")],
        ..Route::read(
            "/v1/agent/setup",
            "agent_setup",
            "Says how far the setup of an agent is: its handbook, the yes to it, and the computer that is ready for it.",
            || get(read_people::setup),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<CopiesAsk>),
        gives: json::<CopyList>(),
        refuses: &[(404, "not_found")],
        ..Route::read(
            "/v1/agent/copies",
            "agent_copies",
            "Lists the windows of an agent that hold work or were heard lately, with what each holds.",
            || get(read_people::copies),
        )
    },
    Route {
        gives: json::<Part<read_people::Agents>>(),
        ..Route::read(
            "/v1/agents",
            "agents",
            "Lists the agents, with whose each is and how it stands.",
            || get(read_people::agents),
        )
    },
    Route {
        gives: json::<Part<MemberList>>(),
        ..Route::read(
            "/v1/members",
            "members",
            "Lists everyone who has a good key, and what each may do.",
            || get(read_people::members),
        )
    },
    Route {
        needs: Needs::Role(Role::Manage),
        gives: json::<Part<KeyList>>(),
        ..Route::read("/v1/keys", "keys", "Lists the keys of the space.", || get(read_people::keys))
    },
    Route {
        gives: json::<Part<Logins>>(),
        ..Route::read(
            "/v1/logins",
            "logins",
            "Lists the computers and agents that logged in through you. Only the own key of a person sees them.",
            || get(read_people::logins),
        )
    },
    Route {
        gives: json::<Ways>(),
        ..Route::read("/v1/ways", "ways", "Gives the ways in which an agent can begin.", || {
            get(read_people::ways)
        })
    },
    Route {
        takes: json::<SeenAsk>(),
        gives: json::<Did<actions::It>>(),
        refuses: &[(404, "not_found"), (404, "unknown_commit")],
        ..Route::action(
            "/v1/do/page.seen",
            "page_seen",
            "Remembers that a person has seen a page, or everything. Only for a person is this kept, and nobody else sees it.",
            || post(actions::pages::seen),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<SavePage>(),
        gives: json::<Did<SavedPage>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/page.save",
            "page_save",
            "Writes a page: the whole text, its parts, or old words and new words.",
            || post(actions::pages::save),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Decide),
        takes: json::<DecidePage>(),
        gives: json::<Did<DecidedPage>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/page.decide",
            "page_decide",
            "Says yes or no to one version of a page. A yes to a draft puts it in its place.",
            || post(actions::pages::decide),
        )
    },
    Route {
        takes: json::<TakeForDay>(),
        gives: json::<Did<WasTakenForDay>>(),
        refuses: &[(404, "not_found")],
        ..Route::action(
            "/v1/do/today.take",
            "today_take",
            "Takes a task of yours for a day, for you alone.",
            || post(actions::people::take_for_day),
        )
    },
    Route {
        takes: json::<PutAside>(),
        gives: json::<Did<WasPutAside>>(),
        ..Route::action(
            "/v1/do/today.later",
            "today_later",
            "Puts something that waits for you aside until a day, for you alone.",
            || post(actions::people::later),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Decide),
        takes: json::<TakeBack>(),
        gives: json::<Did<TookBack>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/page.take_back",
            "page_take_back",
            "Takes back your own yes or no, while nothing has followed from it.",
            || post(actions::pages::take_back),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<CommentPage>(),
        gives: json::<Did<CommentedPage>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/page.comment",
            "page_comment",
            "Says something about one version of a page.",
            || post(actions::pages::comment),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Settle),
        takes: json::<SettleComment>(),
        gives: json::<Did<actions::It>>(),
        refuses: PAGE,
        ..Route::action("/v1/do/page.settle", "page_settle", "Closes a comment.", || {
            post(actions::pages::settle)
        })
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Decide),
        takes: json::<StillRight>(),
        gives: json::<Did<ConfirmedPage>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/page.still_right",
            "page_still_right",
            "Says that an approved page is still right, though something under it moved.",
            || post(actions::pages::still_right),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<TurnPage>(),
        gives: json::<Did<TurnedPage>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/page.trash",
            "page_trash",
            "Moves a page to the trash, as a new version. If a person approved it, only one who may approve does that at once, and else it waits.",
            || post(actions::pages::trash),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<TurnPage>(),
        gives: json::<Did<TurnedPage>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/page.restore",
            "page_restore",
            "Takes a page out of the trash, as a new version. For an agent, one that a person put there waits for a yes.",
            || post(actions::pages::restore),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<MovePlace>(),
        gives: json::<Did<MovedPlace>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/place.move",
            "place_move",
            "Moves a page or a folder with all that lies below it.",
            || post(actions::places::go),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<TrashPlace>(),
        gives: json::<Did<TurnedPlace>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/place.trash",
            "place_trash",
            "Puts a page or a folder with all that lies below it into the trash.",
            || post(actions::places::trash),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<RestorePlace>(),
        gives: json::<Did<TurnedPlace>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/place.restore",
            "place_restore",
            "Takes pages out of the trash together, as new versions.",
            || post(actions::places::restore),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<SetProperty>(),
        gives: json::<Did<PageAt>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/page.set",
            "page_set",
            "Puts another value in one property of a page.",
            || post(actions::pages::set),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<SetLook>(),
        gives: json::<Did<PageAt>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/page.look",
            "page_look",
            "Gives a page another sign, colour and cover.",
            || post(actions::pages::look),
        )
    },
    Route {
        needs: Needs::Role(Role::Read),
        takes: json::<ShowPage>(),
        gives: json::<Did<Framed>>(),
        refuses: &[(404, "not_found"), (404, "unknown_name")],
        ..Route::action(
            "/v1/do/page.show",
            "page_show",
            "Gives an address that shows a page of HTML or an image in a closed frame.",
            || post(actions::pages::show),
        )
    },
    Route {
        needs: Needs::Role(Role::Manage),
        rule: Some(OnlyPeople::GiveKeys),
        takes: json::<NewKey>(),
        gives: json::<Did<MadeKey>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/key.add",
            "key_add",
            "Makes a key by hand. Its secret is only in this answer.",
            || post(actions::people::add_key),
        )
    },
    Route {
        needs: Needs::Role(Role::Manage),
        takes: json::<EndKey>(),
        gives: json::<Did<EndedKey>>(),
        refuses: &[(404, "not_found"), (409, "last_one")],
        ..Route::action("/v1/do/key.end", "key_end", "Ends a key of the space, but not your own.", || {
            post(actions::people::end_key)
        })
    },
    Route {
        needs: Needs::Role(Role::Read),
        takes: json::<EndLogin>(),
        gives: json::<Did<EndedLogins>>(),
        refuses: &[(404, "not_found")],
        ..Route::action(
            "/v1/do/login.end",
            "login_end",
            "Ends one of your logins, with all that came from it.",
            || post(actions::people::end_login),
        )
    },
    Route {
        needs: Needs::Role(Role::Read),
        takes: json::<ComputerAsk>(),
        gives: json::<Did<NewLogin>>(),
        refuses: &[],
        ..Route::action(
            "/v1/do/login.computer",
            "login_computer",
            "Gives a computer a login. Only the own key of a person does.",
            || post(actions::people::log_computer_in),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<AgentAsk>(),
        gives: json::<Did<NewLogin>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/login.agent",
            "login_agent",
            "Gives an agent a login, because a person who may work vouches for it.",
            || post(actions::people::log_agent_in),
        )
    },
    Route {
        needs: Needs::Role(Role::Read),
        takes: json::<Typed>(),
        gives: json::<Did<join::AtTheDoor>>(),
        refuses: &[(404, "not_found")],
        ..Route::action(
            "/v1/do/join.look",
            "join_look",
            "Shows which computer waits with this code. Only the own key of a person sees it.",
            || post(actions::people::look),
        )
    },
    Route {
        needs: Needs::Role(Role::Read),
        takes: json::<Typed>(),
        gives: json::<Did<actions::It>>(),
        refuses: &[(404, "not_found")],
        ..Route::action(
            "/v1/do/join.allow",
            "join_allow",
            "Lets the computer in that waits with this code.",
            || post(actions::people::allow),
        )
    },
    Route {
        needs: Needs::Role(Role::Read),
        takes: json::<Typed>(),
        gives: json::<Did<actions::It>>(),
        refuses: &[(404, "not_found")],
        ..Route::action(
            "/v1/do/join.refuse",
            "join_refuse",
            "Says no to the computer that waits with this code.",
            || post(actions::people::refuse),
        )
    },
    Route {
        takes: json::<AskForMandate>(),
        gives: json::<Did<AskedForMandate>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/mandate.ask",
            "mandate_ask",
            "Asks an agent to make a mandate from the words of a person, or to change one. Nothing counts before a yes.",
            || post(actions::work::ask_for_mandate),
        )
    },
    Route {
        takes: json::<ChangeMandate>(),
        gives: json::<Did<ChangedMandate>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/mandate.change",
            "mandate_change",
            "Changes properties or the words of a mandate. The new version waits for its yes, and the approved one goes on.",
            || post(actions::work::change_mandate),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::PauseMandate),
        takes: json::<PauseMandate>(),
        gives: json::<Did<MandateList>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/mandate.pause",
            "mandate_pause",
            "Stops one mandate, or all of them, at once.",
            || post(actions::work::pause_mandates),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::ResumeMandate),
        takes: json::<ResumeMandate>(),
        gives: json::<Did<MandateList>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/mandate.resume",
            "mandate_resume",
            "Goes on with a mandate that was stopped.",
            || post(actions::work::resume_mandate),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::UndoMandate),
        takes: json::<UndoMandate>(),
        gives: json::<Did<Undone>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/mandate.undo",
            "mandate_undo",
            "Takes back what a mandate accepted, as new versions, all of it or nothing. Without `yes` it only says what it would do.",
            || post(actions::work::undo_mandate),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::PlaceAgent),
        takes: json::<SetMember>(),
        gives: json::<Did<AgentLine>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/member.place",
            "member_place",
            "Says how an agent stands: in the team, on trial, or out. Or takes the newest decision about that back.",
            || post(actions::people::place),
        )
    },
    Route {
        needs: Needs::Role(Role::Manage),
        rule: Some(OnlyPeople::GiveKeys),
        takes: json::<NewRole>(),
        gives: json::<Did<NewRole>>(),
        refuses: &[(404, "not_found"), (409, "last_one")],
        ..Route::action("/v1/do/member.role", "member_role", "Says what a person may do from now on.", || {
            post(actions::people::set_role)
        })
    },
    Route {
        // Whoever may not is told the same as if there were no such folder, so the table does not refuse them first.
        needs: Needs::Role(Role::Read),
        takes: json::<FolderRound>(),
        gives: json::<Did<actions::It>>(),
        refuses: &[(404, "not_found"), (404, "unknown_name")],
        ..Route::action(
            "/v1/do/folder.round",
            "folder_round",
            "Tells which pages of a folder outside are not the same as their file, after a round of its program ended.",
            || post(actions::people::round_ended),
        )
    },
    Route {
        needs: Needs::Role(Role::Read),
        takes: json::<KeepAtHand>(),
        gives: json::<Did<actions::It>>(),
        refuses: &[(404, "not_found"), (409, "moved"), (404, "unknown_name"), (503, "behind")],
        ..Route::action(
            "/v1/do/favourite.keep",
            "favourite_keep",
            "Keeps a page or a folder at hand, or lets it go.",
            || post(actions::people::keep_at_hand),
        )
    },
    Route {
        needs: Needs::AnyLogin,
        takes: json::<space::NewSpace>(),
        gives: json::<space::MadeSpace>(),
        refuses: &[(403, "forbidden")],
        ..Route::action(
            "/v1/do/space.add",
            "space_add",
            "Makes one more space, for a person who looks after one. It needs no space in front.",
            || post(space::add),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<AskPage>(),
        gives: json::<Did<AskedPage>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/question.ask",
            "question_ask",
            "Asks an agent something under a page. Only a person asks.",
            || post(actions::questions::ask),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<Reply>(),
        gives: json::<Did<Line>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/question.reply",
            "question_reply",
            "Answers a question under a page, and ends its task.",
            || post(actions::questions::reply),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<KeepAnswer>(),
        gives: json::<Did<PageAt>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/question.keep",
            "question_keep",
            "Puts an answer into its page, as a version by this person.",
            || post(actions::questions::keep),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<MakeWork>(),
        gives: json::<Did<Line>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/question.make_work",
            "question_make_work",
            "Makes a task of an answer. Only a person does.",
            || post(actions::questions::make_work),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<CloseQuestion>(),
        gives: json::<Did<actions::It>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/question.close",
            "question_close",
            "Takes a question away from under its page. It stays in the history.",
            || post(actions::questions::close),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<TakeOffer>(),
        gives: json::<Did<TookOffer>>(),
        ..Route::action(
            "/v1/do/offer.take",
            "offer_take",
            "Takes an agent or a plugin that comes with the program. It then waits for a yes.",
            || post(actions::offers::take),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::LetAgentIn),
        takes: json::<BeginAgent>(),
        gives: json::<Did<ThisAgent>>(),
        ..Route::action(
            "/v1/do/agent.begin",
            "agent_begin",
            "Says yes to an agent that works by itself, and to the program that runs it.",
            || post(actions::offers::begin),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::LetAgentIn),
        takes: json::<OpenAgent>(),
        gives: json::<Did<ThisAgent>>(),
        ..Route::action(
            "/v1/do/agent.window",
            "agent_window",
            "Says yes to an agent that works in a window, and no longer by itself.",
            || post(actions::offers::window),
        )
    },
    Route {
        // Whoever may not is told who can.
        needs: Needs::Role(Role::Read),
        takes: json::<BringBack>(),
        gives: json::<Did<WayBack>>(),
        refuses: &[(404, "not_found"), (409, "not_ready"), (409, "several")],
        ..Route::action(
            "/v1/do/agent.back",
            "agent_back",
            "Gives a word with which a new window takes the place of a window of an agent. Nothing changes before that.",
            || post(actions::offers::back),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<ComeBack>(),
        gives: json::<Did<CameBack>>(),
        refuses: &[(403, "replaced"), (404, "not_found"), (409, "same_window"), (503, "busy")],
        ..Route::action(
            "/v1/do/agent.return",
            "agent_return",
            "Takes the place of another window of this agent, with its open work. That one writes nothing more.",
            || post(actions::offers::returns),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<WriteMessage>(),
        gives: json::<Did<Dependency>>(),
        ..Route::action(
            "/v1/do/message.write",
            "message_write",
            "Writes to an agent. One that a harness runs can also be stopped, and may then go on.",
            || post(actions::messages::write),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<HearMessage>(),
        gives: json::<Did<Dependency>>(),
        ..Route::action(
            "/v1/do/message.hear",
            "message_hear",
            "Says what became of a message. Only that agent does this, or its runner.",
            || post(actions::messages::hear),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<TellWork>(),
        gives: json::<Did<actions::It>>(),
        ..Route::action(
            "/v1/do/work.tell",
            "work_tell",
            "Tells what an agent with a harness does right now. It is held in memory, and never stored.",
            || post(actions::messages::tell_work),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<BeginThread>(),
        gives: json::<Did<SaidInThread>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/thread.begin",
            "thread_begin",
            "Says something about a page or marked words on it. To name an agent asks it.",
            || post(actions::threads::begin),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<ReplyInThread>(),
        gives: json::<Did<SaidInThread>>(),
        refuses: PAGE,
        ..Route::action("/v1/do/thread.reply", "thread_reply", "Goes on with a thread.", || {
            post(actions::threads::reply)
        })
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::ResolveThread),
        takes: json::<TurnThread>(),
        gives: json::<Did<Thread>>(),
        refuses: PAGE,
        ..Route::action("/v1/do/thread.resolve", "thread_resolve", "Resolves a thread.", || {
            post(actions::threads::resolve)
        })
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::ResolveThread),
        takes: json::<TurnThread>(),
        gives: json::<Did<Thread>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/thread.open_again",
            "thread_open_again",
            "Opens a resolved thread again.",
            || post(actions::threads::open_again),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::GiveJob),
        takes: json::<BeginJob>(),
        gives: json::<Did<JobShown>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/job.begin",
            "job_begin",
            "Gives a job in the words of a person. It becomes a task and the page of that task.",
            || post(actions::jobs::begin),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<GivePlan>(),
        gives: json::<Did<JobShown>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/plan.give",
            "plan_give",
            "Hands in the plan of a job, and ends its claim. Only the agent that holds it.",
            || post(actions::jobs::give),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::GiveJob),
        takes: json::<ChangePlan>(),
        gives: json::<Did<JobShown>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/plan.change",
            "plan_change",
            "Says what should be different in a plan, and gives the job back to be planned again.",
            || post(actions::jobs::change),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::StartPlan),
        takes: json::<AnswerPlan>(),
        gives: json::<Did<JobShown>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/plan.answer",
            "plan_answer",
            "Answers a question of a plan, and lets go on what waited only for that.",
            || post(actions::jobs::answer),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::StartPlan),
        takes: json::<StartPlan>(),
        gives: json::<Did<JobShown>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/plan.start",
            "plan_start",
            "Says yes to exactly this plan. Its steps become tasks, once.",
            || post(actions::jobs::start),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<HandOver>(),
        gives: json::<Did<Line>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/task.hand_over",
            "task_hand_over",
            "Gives a task that one holds to another agent, with why. It widens nothing.",
            || post(actions::jobs::hand_over),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::GiveBrief),
        takes: json::<AskBrief>(),
        gives: json::<Did<BriefShown>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/brief.ask",
            "brief_ask",
            "Asks which pages an agent would write. Nothing is written yet.",
            || post(actions::briefs::ask),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<SuggestPages>(),
        gives: json::<Did<BriefShown>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/brief.suggest",
            "brief_suggest",
            "Suggests the pages of a brief, and ends its claim. Only the agent that holds it.",
            || post(actions::briefs::suggest),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::GiveBrief),
        takes: json::<ChangeBrief>(),
        gives: json::<Did<BriefShown>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/brief.change",
            "brief_change",
            "Says a brief in other words, and asks for the pages again.",
            || post(actions::briefs::change),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::GiveBrief),
        takes: json::<WriteBrief>(),
        gives: json::<Did<BriefShown>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/brief.write",
            "brief_write",
            "Lets the agent write the chosen pages, each as a draft.",
            || post(actions::briefs::write),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::GiveBrief),
        takes: json::<DropBrief>(),
        gives: json::<Did<BriefShown>>(),
        refuses: ACTION,
        ..Route::action(
            "/v1/do/brief.drop",
            "brief_drop",
            "Takes a brief away, with the work that came from it.",
            || post(actions::briefs::drop),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<BeginTry>(),
        gives: json::<Did<Dependency>>(),
        refuses: TRY,
        ..Route::action(
            "/v1/do/suggestion.begin",
            "suggestion_begin",
            "Begins to try other words for a page, which stays as it is. Only an agent does this.",
            || post(actions::suggestions::begin),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<NameResult>(),
        gives: json::<Did<Dependency>>(),
        refuses: TRY,
        ..Route::action(
            "/v1/do/suggestion.tried",
            "suggestion_tried",
            "Names a page that came of the new words, for a person to judge.",
            || post(actions::suggestions::tried),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<WithdrawTry>(),
        gives: json::<Did<Dependency>>(),
        refuses: TRY,
        ..Route::action(
            "/v1/do/suggestion.withdraw",
            "suggestion_withdraw",
            "Takes back what an agent tries. It stays in the history.",
            || post(actions::suggestions::withdraw),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::DecideTry),
        takes: json::<DecideSuggestion>(),
        gives: json::<Did<DecidedSuggestion>>(),
        refuses: TRY,
        ..Route::action(
            "/v1/do/suggestion.decide",
            "suggestion_decide",
            "Says yes, longer or no to what an agent tries, or takes a yes back.",
            || post(actions::suggestions::decide),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<HandInSpace>(),
        gives: json::<Did<HandedIn>>(),
        refuses: HAND_IN,
        ..Route::action(
            "/v1/do/hand_in.begin",
            "hand_in_begin",
            "Hands in the files of a space as one change. Nothing of it counts before a person says yes.",
            || post(actions::hand_ins::begin),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<WithdrawHandIn>(),
        gives: json::<Did<Dependency>>(),
        refuses: HAND_IN,
        ..Route::action(
            "/v1/do/hand_in.withdraw",
            "hand_in_withdraw",
            "Takes back what you handed in. It stays in the history.",
            || post(actions::hand_ins::withdraw),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Decide),
        takes: json::<DecideHandIn>(),
        gives: json::<Did<Dependency>>(),
        refuses: HAND_IN,
        ..Route::action(
            "/v1/do/hand_in.decide",
            "hand_in_decide",
            "Says yes or no to what was handed in. A yes changes all of it at once, or nothing.",
            || post(actions::hand_ins::decide),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Decide),
        takes: json::<factkeep_team::shapes::BackHandIn>(),
        gives: json::<Did<factkeep_team::shapes::HandedBack>>(),
        refuses: HAND_IN,
        ..Route::action(
            "/v1/do/hand_in.back",
            "hand_in_back",
            "As a person: take back an approved hand-in as one new version. Pages keep their values.",
            || post(actions::hand_ins::back),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::DecideTry),
        takes: json::<TakeValue>(),
        gives: json::<Did<PageAt>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/value.take",
            "value_take",
            "Says yes or no to one value that waits on a page. Nothing else of the proposal is taken.",
            || post(actions::pages::take_value),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<MakeKind>(),
        gives: json::<Did<ChangedKind>>(),
        refuses: COLLECTION,
        ..Route::action(
            "/v1/do/kind.make",
            "kind_make",
            "Makes a kind of pages: an empty one, or one from its name, from a sentence or like another one.",
            || post(actions::kinds::make),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<ChangeKind>(),
        gives: json::<Did<ChangedKind>>(),
        refuses: COLLECTION,
        ..Route::action(
            "/v1/do/kind.change",
            "kind_change",
            "Changes what a kind of pages does and who works with it.",
            || post(actions::kinds::change),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Decide),
        takes: json::<ApproveRule>(),
        gives: json::<Did<ChangedKind>>(),
        refuses: COLLECTION,
        ..Route::action(
            "/v1/do/kind.approve_rule",
            "kind_approve_rule",
            "Says yes to the rule of one sentence of a kind, exactly as it was read. From then on it happens by itself.",
            || post(actions::kinds::approve_rule),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Decide),
        takes: json::<ApproveRule>(),
        gives: json::<Did<ChangedKind>>(),
        refuses: COLLECTION,
        ..Route::action(
            "/v1/do/kind.approve_check",
            "kind_approve_check",
            "Says yes to a check of a kind, exactly as it was read. From then on no page of this kind is written that breaks it.",
            || post(actions::kinds::approve_check),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<TakeSet>(),
        gives: json::<Did<TookSet>>(),
        refuses: COLLECTION,
        ..Route::action(
            "/v1/do/kind.take_set",
            "kind_take_set",
            "Makes the kinds of a ready-made set that are not there yet.",
            || post(actions::kinds::take_set),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<PutBackSet>(),
        gives: json::<Did<PutSetBack>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/kind.put_back",
            "kind_put_back",
            "Puts the kinds of a set into the trash that nobody changed or used.",
            || post(actions::kinds::put_back),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<BeginPage>(),
        gives: json::<Did<PageAt>>(),
        refuses: PAGE,
        ..Route::action(
            "/v1/do/page.begin",
            "page_begin",
            "Begins a page with the text and the sign of its kind.",
            || post(actions::kinds::begin),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<SaveView>(),
        gives: json::<Did<SavedView>>(),
        ..Route::action(
            "/v1/do/view.save",
            "view_save",
            "Stores one more version of a view. It waits for the yes of a person.",
            || post(actions::views::save),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Decide),
        takes: json::<ApproveView>(),
        gives: json::<Did<SavedView>>(),
        ..Route::action(
            "/v1/do/view.approve",
            "view_approve",
            "Says yes to the newest version of a view, so that everybody sees it.",
            || post(actions::views::approve),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Decide),
        takes: json::<SwitchView>(),
        gives: json::<Did<SwitchView>>(),
        ..Route::action(
            "/v1/do/view.switch",
            "view_switch",
            "Switches a view off everywhere, or on again. No version is lost.",
            || post(actions::views::switch),
        )
    },
    Route {
        needs: Needs::Role(Role::Read),
        takes: json::<TrustSet>(),
        gives: json::<Did<ScriptTrustShown>>(),
        refuses: &[(403, "forbidden"), (404, "not_found")],
        ..Route::action(
            "/v1/do/trust.set",
            "trust_set",
            "Trusts the scripts of one version for me or for everybody, or takes that back. Only a person can.",
            || post(actions::views::trust),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<ChangeCollection>(),
        gives: json::<Did<ChangedCollection>>(),
        refuses: COLLECTION,
        ..Route::action(
            "/v1/do/collection.change",
            "collection_change",
            "Changes what the properties and views of a collection are, and no page.",
            || post(collections::change),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<Assign>(),
        gives: json::<Did<Assigned>>(),
        ..Route::action("/v1/do/task.assign", "task_assign", "Asks for tasks, all or none.", || {
            post(work::assign)
        })
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<ClaimAsk>(),
        gives: json::<Did<work::MaybeYours>>(),
        ..Route::action(
            "/v1/do/task.claim",
            "task_claim",
            "Takes the oldest task that is ready, or the one that is named.",
            || post(work::claim),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<work::RenewAsk>(),
        gives: json::<Did<work::Renewed>>(),
        ..Route::action("/v1/do/task.renew", "task_renew", "Gives a claim more time.", || post(work::renew))
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<Push>(),
        gives: json::<Did<Pushed>>(),
        ..Route::action(
            "/v1/do/task.hand_in",
            "task_hand_in",
            "Writes what was made, all of it or nothing, and ends the task if it is done.",
            || post(work::hand_in),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<Ask>(),
        gives: json::<Did<Line>>(),
        ..Route::action(
            "/v1/do/task.ask",
            "task_ask",
            "Asks a person about a claimed task, which then waits for the answer.",
            || post(work::ask),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Answer),
        takes: json::<Answer>(),
        gives: json::<Did<Line>>(),
        ..Route::action(
            "/v1/do/task.answer",
            "task_answer",
            "Answers such a question, or drops the task.",
            || post(work::answer),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::MoveTask),
        takes: json::<MoveTask>(),
        gives: json::<Did<MovedTask>>(),
        ..Route::action(
            "/v1/do/task.move",
            "task_move",
            "Begins, finishes, opens again or drops a task by hand.",
            || post(work::move_task),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::MoveTask),
        takes: json::<GiveTask>(),
        gives: json::<Did<Line>>(),
        ..Route::action(
            "/v1/do/task.give",
            "task_give",
            "Hands over the page of a task as it was on the screen. That version is the order.",
            || post(actions::jobs::hand_in_page),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::MoveTask),
        takes: json::<ChangeTask>(),
        gives: json::<Did<ChangedTask>>(),
        ..Route::action(
            "/v1/do/task.change",
            "task_change",
            "Changes what a task asks for, whom it is for, until when, or where it stands.",
            || post(work::change_task),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::MoveTask),
        takes: json::<OpenTask>(),
        gives: json::<Did<OpenedTask>>(),
        ..Route::action(
            "/v1/do/task.open_page",
            "task_open_page",
            "Makes a page of a task, or gives the one that it has.",
            || post(work::open_task),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::MoveTask),
        takes: json::<AddResult>(),
        gives: json::<Did<Line>>(),
        ..Route::action(
            "/v1/do/task.add_result",
            "task_add_result",
            "Says that a page came out of a task that a person does.",
            || post(work::add_result),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<GiveUp>(),
        gives: json::<Did<Line>>(),
        ..Route::action("/v1/do/task.give_up", "task_give_up", "Gives a claimed task back.", || {
            post(work::give_up)
        })
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<Start>(),
        gives: json::<Did<Started>>(),
        ..Route::action(
            "/v1/do/run.start",
            "run_start",
            "Starts a playbook, which makes the task of each step.",
            || post(work::start),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<ReadSteps>(),
        gives: json::<Did<ReadFrom>>(),
        refuses: READING,
        ..Route::action(
            "/v1/do/steps.read",
            "steps_read",
            "Reads the steps of a page from its words. They wait for a yes then.",
            || post(following::read),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Decide),
        takes: json::<DecideSteps>(),
        gives: json::<Did<PageSteps>>(),
        ..Route::action(
            "/v1/do/steps.decide",
            "steps_decide",
            "Says yes or no to the steps of a page.",
            || post(following::decide),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<Follow>(),
        gives: json::<Did<Followed>>(),
        ..Route::action(
            "/v1/do/run.follow",
            "run_follow",
            "Starts work that follows the approved steps of a page.",
            || post(following::follow),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::ChooseWho),
        takes: json::<GiveStep>(),
        gives: json::<Did<RunLine>>(),
        ..Route::action("/v1/do/run.give", "run_give", "Says who does a step.", || post(following::give))
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::HandIn),
        takes: json::<StepDone>(),
        gives: json::<Did<RunLine>>(),
        ..Route::action("/v1/do/run.done", "run_done", "Says that a person did a step.", || {
            post(following::done)
        })
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Sign),
        takes: json::<Sign>(),
        gives: json::<Did<RunLine>>(),
        ..Route::action(
            "/v1/do/run.sign",
            "run_sign",
            "Signs the results of work, and puts each at its place.",
            || post(following::sign),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<SendBack>(),
        gives: json::<Did<RunLine>>(),
        ..Route::action(
            "/v1/do/run.send_back",
            "run_send_back",
            "Sends work back to an earlier step, with the reason.",
            || post(following::send_back),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::PlaceResult),
        takes: json::<PlaceResult>(),
        gives: json::<Did<RunLine>>(),
        ..Route::action("/v1/do/run.place", "run_place", "Says where a result goes.", || {
            post(following::place)
        })
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::SkipStep),
        takes: json::<Skip>(),
        gives: json::<Did<RunLine>>(),
        ..Route::action("/v1/do/run.skip", "run_skip", "Skips a step of a run.", || post(work::skip))
    },
    Route {
        needs: Needs::Role(Role::Work),
        rule: Some(OnlyPeople::StopRun),
        takes: json::<Stop>(),
        gives: json::<Did<RunLine>>(),
        ..Route::action("/v1/do/run.stop", "run_stop", "Stops a run.", || post(work::stop))
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<Query>(),
        gives: json::<Did<work::Questioned>>(),
        ..Route::action(
            "/v1/do/tool.ask",
            "tool_ask",
            "Asks a tool of a bundle. The answer comes later.",
            || post(work::query),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<TriggerAsk>(),
        gives: json::<Did<Triggered>>(),
        ..Route::action(
            "/v1/do/tool.trigger",
            "tool_trigger",
            "Asks what the triggers of these bundles ask, if it is time.",
            || post(work::trigger),
        )
    },
    Route {
        takes: Holds::Other,
        gives: Holds::Other,
        ..Route::new("POST", "/mcp", "mcp", "The tools, over MCP, which has versions of its own.", || {
            any(mcp::handle)
        })
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<ReadCanvas>),
        gives: json::<CanvasShown>(),
        refuses: &[(404, "not_found")],
        ..Route::read(
            "/v1/canvas",
            "canvas",
            "Reads a canvas as an outline: its elements, words, frames and references, in parts.",
            || get(read_canvas::read),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<CanvasProposalsAsk>),
        gives: json::<CanvasProposals>(),
        refuses: &[(404, "not_found")],
        ..Route::read(
            "/v1/canvas/proposals",
            "canvas_proposals",
            "Lists the proposals of a canvas, the oldest first. They stand outside its accepted versions.",
            || get(read_canvas::proposals),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<CanvasActivityAsk>),
        gives: json::<CanvasActivity>(),
        refuses: &[(404, "not_found")],
        ..Route::read(
            "/v1/canvas/activity",
            "canvas_activity",
            "Reads the Activity drawer of a canvas: live work of agents a harness runs, pending proposals, open tasks and recent entries. It has no messages and no write of its own.",
            || get(read_canvas_activity::activity),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<ProposeCanvas>(),
        gives: json::<Did<CanvasProposalDone>>(),
        refuses: CANVAS,
        ..Route::action(
            "/v1/do/canvas.propose",
            "canvas_propose",
            "Proposes typed changes to a canvas, against the version the agent saw. It waits for a person.",
            || post(actions::canvas::propose),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<actions::canvas::TurnProposal>(),
        gives: json::<Did<CanvasProposalDone>>(),
        refuses: CANVAS,
        ..Route::action(
            "/v1/do/canvas.accept",
            "canvas_accept",
            "A person accepts a canvas proposal: one new canvas version applies every operation.",
            || post(actions::canvas::accept),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<actions::canvas::TurnProposal>(),
        gives: json::<Did<CanvasProposalDone>>(),
        refuses: CANVAS,
        ..Route::action(
            "/v1/do/canvas.reject",
            "canvas_reject",
            "A person rejects a canvas proposal. The canvas gets no new version.",
            || post(actions::canvas::reject),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<UndoCanvasProposal>(),
        gives: json::<Did<CanvasProposalDone>>(),
        refuses: CANVAS,
        ..Route::action(
            "/v1/do/canvas.undo",
            "canvas_undo",
            "A person undoes an accepted canvas proposal, as a further canvas version.",
            || post(actions::canvas::undo),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<GiveCanvas>(),
        gives: json::<Did<GivenCanvas>>(),
        refuses: CANVAS,
        ..Route::action(
            "/v1/do/canvas.give",
            "canvas_give",
            "Gives work from a canvas as an ordinary task: it pins the canvas version, a snapshot file of the selection and the linked facts the caller may read. Only for a person.",
            || post(actions::canvas::give),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<NewCanvasPage>(),
        gives: json::<Did<CanvasPageShown>>(),
        refuses: CANVAS,
        ..Route::action(
            "/v1/do/canvas.page",
            "canvas_page",
            "Makes an ordinary page from a canvas: the page rests on the canvas version, lists the element IDs it used and links back to the canvas. Its view is plan, summary, decision, brief or free; no new page kind or body.",
            || post(actions::canvas::page),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<UpdateCanvasPage>(),
        gives: json::<Did<CanvasPageShown>>(),
        refuses: CANVAS,
        ..Route::action(
            "/v1/do/canvas.page_update",
            "canvas_page_update",
            "Brings a page made from a canvas up to a newer canvas version. It makes a new page version; the old one stays.",
            || post(actions::canvas::page_update),
        )
    },
    Route {
        needs: Needs::Role(Role::Approve),
        rule: Some(OnlyPeople::Decide),
        takes: json::<ApproveCanvasPage>(),
        gives: json::<Did<CanvasPageShown>>(),
        refuses: CANVAS,
        ..Route::action(
            "/v1/do/canvas.page_approve",
            "canvas_page_approve",
            "A person approves a page made from a canvas, at its newest version. It is the ordinary artifact approval, and no agent approves it.",
            || post(actions::canvas::page_approve),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<CreateCanvasTasks>(),
        gives: json::<Did<CanvasPageShown>>(),
        refuses: CANVAS,
        ..Route::action(
            "/v1/do/canvas.create_tasks",
            "canvas_create_tasks",
            "A person creates ordinary tasks from an approved page made from a canvas. Each task names the page and the canvas at their pinned versions and stands on the page.",
            || post(actions::canvas::create_tasks),
        )
    },
    page("GET", "/begin.js", "begin_script", || get(space::script)),
    page("GET", "/begun.js", "begun_script", || get(space::copying)),
    page("GET", "/begin", "begin", || get(space::open)),
    page("POST", "/begin", "begin_make", || post(space::make)),
    page("GET", "/sign-in", "sign_in_page", || get(page::asked)),
    page("POST", "/sign-in", "sign_in", || post(page::sign_in)),
    page("POST", "/sign-out", "sign_out", || post(page::sign_out)),
    Route {
        gives: json::<VaultView>(),
        refuses: &[(503, "vault_key")],
        ..Route::read(
            "/v1/vault",
            "vault",
            "Lists the entries of the vault, and the values of plain values for whoever may manage.",
            || get(read_access::vault),
        )
    },
    Route {
        gives: json::<ModelsView>(),
        ..Route::read(
            "/v1/models",
            "models",
            "Lists the model routes, the providers and today's use.",
            || get(read_access::models),
        )
    },
    Route {
        gives: json::<ProfilesView>(),
        ..Route::read(
            "/v1/profiles",
            "profiles",
            "Lists the profiles, with their route, grants, hosts and agents.",
            || get(read_access::profiles),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<LaunchAsk>),
        gives: json::<LaunchPreview>(),
        refuses: &[(404, "not_found")],
        ..Route::read(
            "/v1/launch",
            "launch",
            "Says what launching a profile would give a window agent, by names only and with no value.",
            || get(read_access::launch),
        )
    },
    Route {
        needs: Needs::Role(Role::Manage),
        rule: Some(OnlyPeople::GiveKeys),
        takes: json::<VaultAddAsk>(),
        gives: json::<Did<KeyOnly>>(),
        refuses: &[(409, "conflict"), (503, "not_ready"), (503, "vault_key")],
        ..Route::action(
            "/v1/do/vault.add",
            "vault_add",
            "Adds an entry to the vault, or replaces the secret of a known provider or service.",
            || post(action_access::vault_add),
        )
    },
    Route {
        needs: Needs::Role(Role::Manage),
        rule: Some(OnlyPeople::GiveKeys),
        takes: json::<VaultReplaceAsk>(),
        gives: json::<Did<KeyOnly>>(),
        refuses: &[(404, "not_found"), (503, "vault_key")],
        ..Route::action(
            "/v1/do/vault.replace",
            "vault_replace",
            "Replaces the value or secret of one vault entry. It is shown only here.",
            || post(action_access::vault_replace),
        )
    },
    Route {
        needs: Needs::Role(Role::Manage),
        rule: Some(OnlyPeople::GiveKeys),
        takes: json::<VaultRemoveAsk>(),
        gives: json::<Did<KeyOnly>>(),
        refuses: &[(404, "not_found"), (409, "conflict"), (503, "vault_key")],
        ..Route::action(
            "/v1/do/vault.remove",
            "vault_remove",
            "Removes an entry that no route and no grant uses.",
            || post(action_access::vault_remove),
        )
    },
    Route {
        needs: Needs::Role(Role::Manage),
        rule: Some(OnlyPeople::GiveKeys),
        takes: json::<RouteAddAsk>(),
        gives: json::<Did<KeyOnly>>(),
        refuses: &[(409, "name_taken"), (503, "not_ready")],
        ..Route::action(
            "/v1/do/route.add",
            "route_add",
            "Adds a route: one door and the models in the order in which they are tried.",
            || post(action_access::route_add),
        )
    },
    Route {
        needs: Needs::Role(Role::Manage),
        rule: Some(OnlyPeople::GiveKeys),
        takes: json::<RouteChangeAsk>(),
        gives: json::<Did<KeyOnly>>(),
        refuses: &[(404, "not_found"), (409, "name_taken"), (409, "needs_yes"), (503, "not_ready")],
        ..Route::action(
            "/v1/do/route.change",
            "route_change",
            "Changes a route. A new provider for a route that profiles use needs a person's yes.",
            || post(action_access::route_change),
        )
    },
    Route {
        needs: Needs::Role(Role::Manage),
        rule: Some(OnlyPeople::GiveKeys),
        takes: json::<RouteRemoveAsk>(),
        gives: json::<Did<KeyOnly>>(),
        refuses: &[(404, "not_found"), (409, "conflict")],
        ..Route::action(
            "/v1/do/route.remove",
            "route_remove",
            "Removes a route that no profile uses.",
            || post(action_access::route_remove),
        )
    },
    Route {
        needs: Needs::Role(Role::Manage),
        rule: Some(OnlyPeople::GiveKeys),
        takes: json::<ProfileAddAsk>(),
        gives: json::<Did<KeyOnly>>(),
        refuses: &[(404, "not_found"), (409, "name_taken")],
        ..Route::action(
            "/v1/do/profile.add",
            "profile_add",
            "Adds a profile with no grants yet, and perhaps a route.",
            || post(action_access::profile_add),
        )
    },
    Route {
        needs: Needs::Role(Role::Manage),
        rule: Some(OnlyPeople::GiveKeys),
        takes: json::<ProfileChangeAsk>(),
        gives: json::<Did<KeyOnly>>(),
        refuses: &[(404, "not_found"), (409, "name_taken"), (503, "not_ready")],
        ..Route::action(
            "/v1/do/profile.change",
            "profile_change",
            "Replaces a profile's name, description, route, grants and hosts.",
            || post(action_access::profile_change),
        )
    },
    Route {
        needs: Needs::Role(Role::Manage),
        rule: Some(OnlyPeople::GiveKeys),
        takes: json::<ProfileRemoveAsk>(),
        gives: json::<Did<KeyOnly>>(),
        refuses: &[(404, "not_found"), (409, "conflict")],
        ..Route::action(
            "/v1/do/profile.remove",
            "profile_remove",
            "Removes a profile that is not Default and that no agent uses.",
            || post(action_access::profile_remove),
        )
    },
    Route {
        needs: Needs::Role(Role::Manage),
        rule: Some(OnlyPeople::GiveKeys),
        takes: json::<AgentProfileAsk>(),
        gives: json::<Did<AgentProfileSet>>(),
        refuses: &[(404, "not_found")],
        ..Route::action(
            "/v1/do/agent.profile.set",
            "agent_profile_set",
            "Gives an agent a profile. The word default clears an explicit assignment.",
            || post(action_access::agent_profile_set),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<RunnerAsk>(),
        gives: json::<ResolvedRun>(),
        refuses: &[(503, "not_ready"), (503, "vault_key")],
        ..Route::new(
            "POST",
            "/v1/ask/runner",
            "ask_runner",
            "Says what a runner starts an agent with: its profile's route through the router, its grants and its hosts.",
            || post(action_access::runner),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<LaunchPostAsk>(),
        gives: json::<ResolvedLaunch>(),
        refuses: &[(404, "not_found"), (409, "conflict"), (503, "not_ready"), (503, "vault_key")],
        ..Route::new(
            "POST",
            "/v1/ask/launch",
            "ask_launch",
            "Says the environment that starts a window agent with a profile, for a person or a computer login.",
            || post(action_access::launch),
        )
    },
    // The router has its own door: a profile token, not a key of the server, and errors in the shape of the protocol.
    Route {
        needs: Needs::Nothing,
        takes: Holds::Other,
        gives: Holds::Other,
        ..Route::new(
            "POST",
            "/router/anthropic/v1/messages",
            "router_anthropic_messages",
            "The model router's Anthropic Messages door: a call goes to its profile's route, with the provider's key added.",
            || post(crate::router::anthropic_messages),
        )
    },
    Route {
        needs: Needs::Nothing,
        takes: Holds::Other,
        gives: Holds::Other,
        ..Route::new(
            "POST",
            "/router/openai/v1/chat/completions",
            "router_openai_chat",
            "The model router's OpenAI Chat Completions door: a call goes to its profile's route, with the provider's key added.",
            || post(crate::router::openai_chat),
        )
    },
    Route {
        needs: Needs::Nothing,
        gives: Holds::Other,
        ..Route::new(
            "GET",
            "/router/openai/v1/models",
            "router_openai_models",
            "The model router's OpenAI models: answered from the profile's route, without calling a provider.",
            || get(crate::router::openai_models),
        )
    },
];

/// The talk with an agent.
const MESSAGE: &[Refusal] = &[(404, "not_found")];

/// Any action of the team. Which of them one can meet depends on what it changes.
const ACTION: &[Refusal] = &[
    (400, "unreadable"),
    (403, "only_sees"),
    (403, "outside_scope"),
    (403, "replaced"),
    (403, "withdrawn"),
    (404, "not_found"),
    (404, "unknown_name"),
    (409, "conflict"),
    (409, "exists"),
    (409, "locked"),
    (409, "lost"),
    (409, "moved"),
    (409, "not_ready"),
    (409, "name_taken"),
    (409, "place_taken"),
    (409, "taken"),
];
/// Trying other words for a page, and deciding about them.
const TRY: &[Refusal] = &[
    (400, "unreadable"),
    (403, "only_sees"),
    (403, "outside_scope"),
    (403, "replaced"),
    (403, "withdrawn"),
    (404, "not_found"),
    (409, "conflict"),
    (409, "locked"),
    (409, "moved"),
    (409, "words_gone"),
    (503, "busy"),
];
/// Canvas proposals and the reads of a canvas.
const CANVAS: &[Refusal] = &[
    (400, "unreadable"),
    (403, "forbidden"),
    (403, "only_sees"),
    (403, "outside_scope"),
    (403, "replaced"),
    (403, "withdrawn"),
    (404, "not_found"),
    (409, "conflict"),
    (409, "locked"),
    (409, "moved"),
    (503, "busy"),
];
/// Handing in a space as files, and deciding about it.
const HAND_IN: &[Refusal] = &[
    (400, "unreadable"),
    (403, "only_sees"),
    (403, "outside_scope"),
    (403, "withdrawn"),
    (404, "not_found"),
    (409, "conflict"),
    (409, "locked"),
    (409, "out_of_date"),
    (503, "busy"),
];
/// The list of them can be asked for one page, which may be gone or somewhere else.
const SUGGESTIONS: &[Refusal] = &[(400, "wrong_cursor"), (404, "not_found"), (409, "moved")];
/// A collection is written as a page is, and has no claim. A newer program may have written what stands there.
const COLLECTION: &[Refusal] = &[
    (400, "does_not_fit"),
    (400, "unreadable"),
    (403, "only_sees"),
    (403, "outside_scope"),
    (403, "replaced"),
    (403, "withdrawn"),
    (404, "not_found"),
    (404, "unknown_name"),
    (409, "conflict"),
    (409, "moved"),
    (409, "unreadable"),
    (503, "behind"),
];
/// The steps of a page are read with where its links lead, and that can still be unknown.
const READING: &[Refusal] = &[
    (400, "unreadable"),
    (403, "only_sees"),
    (403, "outside_scope"),
    (403, "replaced"),
    (403, "withdrawn"),
    (404, "not_found"),
    (404, "unknown_name"),
    (409, "conflict"),
    (409, "moved"),
    (503, "behind"),
];
/// What someone does with one page.
const PAGE: &[Refusal] = &[
    (400, "does_not_fit"),
    (400, "no_room"),
    (400, "no_text"),
    (400, "not_approved"),
    (400, "unreadable"),
    (403, "only_sees"),
    (403, "outside_scope"),
    (403, "replaced"),
    (403, "withdrawn"),
    (404, "not_found"),
    (404, "unknown_name"),
    (409, "both"),
    (409, "conflict"),
    (409, "exists"),
    (409, "locked"),
    (409, "moved"),
    (409, "not_right"),
    (409, "name_taken"),
    (409, "place_taken"),
    (409, "taken"),
    (409, "trashed"),
];
const STORE: &[Refusal] = &[(400, "unreadable"), (404, "unknown_commit")];

/// Any list that can be read part by part.
const CURSOR: &[Refusal] = &[(400, "wrong_cursor")];

/// The same for a list that comes from the index of the space.
const LISTED: &[Refusal] = &[(400, "wrong_cursor"), (503, "behind")];

/// A page for a browser that nobody needs to be logged in for.
const fn page(
    method: &'static str,
    path: &'static str,
    name: &'static str,
    open: fn() -> MethodRouter<Arc<Server>>,
) -> Route {
    Route {
        needs: Needs::Nothing,
        gives: Holds::Other,
        ..Route::new(method, path, name, "A page for a browser.", open)
    }
}

/// The addresses that work in a space, which must stand behind the look at the key, and those that check for themselves.
pub(crate) fn routers() -> (Router<Arc<Server>>, Router<Arc<Server>>) {
    let (mut keyed, mut open) = (Router::new(), Router::new());
    for route in ROUTES {
        let mut how = (route.open)();
        if route.is_marked() {
            how = how.route_layer(from_fn(mark::each));
        }
        let router = match route.needs {
            Needs::Nothing | Needs::AnyLogin => &mut open,
            Needs::Role(Role::Read) => &mut keyed,
            // The last layer is the first to look.
            Needs::Role(needed) => {
                let rule = route.rule;
                how = how.route_layer(from_fn(move |request, next| at_least(needed, rule, request, next)));
                &mut keyed
            }
        };
        *router = std::mem::take(router).route(route.path, how);
    }
    (keyed, open)
}

/// Refuses whoever may do less than the table says, before anything of the request is read.
async fn at_least(needed: Role, rule: Option<OnlyPeople>, request: Request, next: Next) -> Response {
    let caller = request.extensions().get::<Caller>();
    if let Some((caller, rule)) = caller.zip(rule)
        && let Err(refused) = caller.by_hand(rule)
    {
        return refused.into_response();
    }
    let has = caller.map(|caller| caller.who.role);
    if has.is_some_and(|has| has >= needed) {
        return next.run(request).await;
    }
    let (may, needed) = (has.map_or("not ask", Role::word), needed.word());
    if let Some(rule) = rule {
        let next =
            format!("your key may only {may}, and this needs {needed}. Ask a person whose key may do that");
        return Refused::only_people(rule, &next).into_response();
    }
    let help = format!("your key may only {may}, and this needs {needed}: ask for a key that may {needed}");
    Refused::new(StatusCode::FORBIDDEN, "forbidden", help).into_response()
}

#[cfg(test)]
mod tests {
    use factkeep_review::NeedsPerson;

    use super::*;

    /// Someone who adds an action for people says which rule it is, so that the refusal and the list for people have it.
    #[test]
    fn each_action_that_needs_a_person_names_its_rule() {
        let for_people = |route: &&Route| {
            route.path.starts_with(ACTIONS)
                && matches!(route.needs, Needs::Role(Role::Approve | Role::Manage))
        };
        let without = ROUTES.iter().filter(for_people).filter(|route| route.rule.is_none());
        // To end a key takes rights away, and gives none.
        assert_eq!(without.map(|route| route.name).collect::<Vec<_>>(), ["key_end"]);
    }

    /// A command of the app says which address does the same, so that an agent need not press keys. It must be there, ask for
    /// the same role, and be marked if only people who approve may do it.
    #[test]
    fn each_command_of_the_app_names_an_address_with_its_role() {
        let all = include_str!("../../../../web/app/commands.json");
        let all: Vec<serde_json::Value> = serde_json::from_str(all).unwrap();
        let mut called = 0;
        for command in &all {
            let Some(call) = command["call"].as_str() else { continue };
            let route = ROUTES.iter().find(|route| route.name == call);
            let route = route.unwrap_or_else(|| panic!("no address is called `{call}`, as {command} says"));
            let Needs::Role(role) = route.needs else { panic!("`{call}` belongs to no space") };
            let from = command.get("from").cloned().unwrap_or_else(|| "read".into());
            assert_eq!(serde_json::to_value(role).unwrap(), from, "{command}");
            let is_careful = command["careful"] == true;
            assert!(is_careful || !matches!(role, Role::Approve | Role::Manage), "{command} is `careful`");
            called += 1;
        }
        assert!(called > 3, "{called} of {} name an address", all.len());
    }

    /// The list for people and the refusal come from the rule, and who is let through from the role. They must say the same.
    #[test]
    fn the_role_of_an_action_is_the_one_that_its_rule_names() {
        let role = |rule: OnlyPeople| match rule.needs() {
            NeedsPerson::Writes => Some(Role::Work),
            NeedsPerson::Approves => Some(Role::Approve),
            NeedsPerson::Manages => Some(Role::Manage),
            NeedsPerson::OwnKey => None,
        };
        let role = |rule| role(rule).map(Role::word);
        for route in ROUTES.iter().filter(|route| route.path.starts_with(ACTIONS)) {
            let (Needs::Role(needs), Some(rule)) = (route.needs, route.rule) else { continue };
            let wanted = role(rule);
            assert!(wanted.is_none_or(|wanted| wanted == needs.word()), "{} needs {wanted:?}", route.name);
        }
    }
}
