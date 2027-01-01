//! MVP headless application core: session, navigation, Today/Inbox, review
//! actions, page reading and capture. The native shells draw `AppState` and
//! send `Event`s; no UI type lives here.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppFixture {
    pub demo: Demo,
    pub greeting: String,
    pub date_label: String,
    pub selected_day_index: usize,
    pub days: Vec<Day>,
    pub waiting: Vec<Item>,
    pub tasks: Vec<Task>,
    pub news: Vec<News>, 
    pub pages: Vec<Page>,
    #[serde(default)]
    pub saved_story: SavedStory,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Demo {
    pub workspace: String,
    pub person: String,
    pub server: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Day {
    pub weekday: String,
    pub day: String,
    pub label: String,
    pub selected: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Property {
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: String,
    pub kind: String,
    pub icon: String,
    pub title: String,
    pub summary: String,
    pub by: String,
    pub when: String,
    pub status: String,
    #[serde(default)]
    pub body: Vec<String>,
    #[serde(default)]
    pub properties: Vec<Property>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub title: String,
    pub detail: String,
    pub when: String,
    pub icon: String,
    #[serde(default)]
    pub page_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct News {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub when: String,
    pub icon: String,
    #[serde(default)]
    pub page_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub by: String,
    pub when: String,
    pub text: String,
}

/// One comment thread on a page: what was said, in order, and whether it is
/// still open. The shell gets the same Comment shape for each said line.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Thread {
    /// Server thread id, for example sys/reviews/notes/chioggia/c1.
    pub id: String,
    /// Relative label of the first said line ("just now", "5 min ago"), or empty.
    pub when: String,
    /// True when the thread is resolved (it then comes after the open ones).
    pub resolved: bool,
    /// True when this person may resolve or reopen it.
    pub may_resolve: bool,
    /// The said lines that carry text, in order, with the same shape as comments.
    pub said: Vec<Comment>,
}

/// What the Search screen shows: the last words searched and the pages found.
/// Empty before any search (the query is empty and there are no results).
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Search {
    /// The trimmed words that produced these results ("" before any search).
    pub query: String,
    /// The pages found, in server order.
    pub results: Vec<SearchResult>,
    /// The server's total for these words (it may exceed results.len()).
    pub total: u64,
    /// True when the server returned every result it had for these words.
    pub complete: bool,
}

/// One page the Search screen lists: its title and the line that matched.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    /// The page key to give openPage.
    pub key: String,
    pub title: String,
    /// The matching line, or "" when the server has none.
    pub line: String,
    /// The author's display name, or "" when unknown.
    pub by: String,
    /// The relative label of the server's time, or "" when unknown.
    pub when: String,
}

/// What the Journal screen shows: what happened, newest first.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Journal {
    pub entries: Vec<JournalEntry>,
    pub complete: bool,
}

/// One row of the Journal: who did what, in one line, with the page to open.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntry {
    /// Stable synthetic id, unique within the list (for UI keys).
    pub id: String,
    /// Relative label of at ("just now", "5 min ago").
    pub when: String,
    /// Day group label: "Today", "Yesterday", or "30 December" (with year when another year).
    pub day: String,
    /// What happened, one line, web-style.
    pub sentence: String,
    /// The raw server act: "did" | "learned" | "not_sure".
    pub act: String,
    /// Display author name, or "" when absent.
    pub by: String,
    /// The entry title, trimmed (fallbacks applied).
    pub title: String,
    /// Page key to open for this row; "" when there is none.
    pub page_key: String,
}

/// What the Graph screen reads: its things and the lines that connect them.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Graph {
    pub things: Vec<GraphThing>,
    pub lines: Vec<GraphLine>,
    pub total: u64,
    pub complete: bool,
}

/// One thing on the Graph: a page, value, task, agent, person or mandate.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GraphThing {
    pub key: String,
    /// Trimmed title (fallback: the key's last segment).
    pub title: String,
    /// page | value | task | agent | person | mandate (fallback "page").
    pub kind: String,
    /// Server place (fallback: the key's first path segment).
    pub place: String,
    /// approved | nobody | waits | refused, or "" for kinds that have none.
    pub standing: String,
    /// Values only; "" otherwise.
    pub value: String,
    /// The page key to open: the key when kind is "page", else "".
    pub page_key: String,
}

/// One line on the Graph: what connects two things, as a sentence.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GraphLine {
    /// Stable id, unique within the list.
    pub id: String,
    /// One line, e.g. "How we work here was made by writer".
    pub sentence: String,
    /// rests | links | made | approved (raw server value).
    pub kind: String,
    pub from_key: String,
    pub from_title: String,
    pub to_key: String,
    pub to_title: String,
    /// True when the line holds an older version than the newest.
    pub behind: bool,
}

/// What the Members screen reads: everyone in the space, people first.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Members {
    pub members: Vec<Member>,
    pub complete: bool,
}

/// One person or agent in the space, with what they may do and what they do now.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    /// Raw name: people/ana, agents/writer.
    pub key: String,
    /// Display name: people/ana -> Ana, agents/writer -> writer.
    pub name: String,
    /// "person" | "agent" (key starts with agents/).
    pub kind: String,
    /// Raw role from /v1/members (manage|work|approve|read), or "".
    pub role: String,
    /// What they may do, in web MAY words: sees / writes / says yes / looks after it.
    pub may: String,
    /// True when this is the signed-in person.
    pub you: bool,
    /// Raw stands: "team", "out", or "" when absent.
    pub stands: String,
    /// Agent seat place ("writes"/"sees"); "" for people and unknown agents.
    pub place: String,
    /// Agent quiet flag; false for people and unknown agents.
    pub quiet: bool,
    /// Agent by_hand flag; false for people and unknown agents.
    pub by_hand: bool,
    /// Relative label of the agent's heard_at; "" for people and unknown agents.
    pub heard: String,
}

/// What the Trust page reads: who may approve, the policies, what waits, and
/// the fixed rules that always need a person.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Trust {
    /// Display names of the approvers, in server order.
    pub approvers: Vec<String>,
    /// Approved policies, in server order.
    pub policies: Vec<TrustPolicy>,
    /// Policies waiting for a yes, in server order.
    pub waiting: Vec<TrustWaiting>,
    /// Fixed rules that always need a person, in server order.
    pub rules: Vec<TrustRule>,
    /// Count of further policies not listed.
    pub more: u64,
    pub complete: bool,
}

/// One approved policy on the Trust page.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TrustPolicy {
    pub key: String,
    /// Trimmed title (fallback: the key's last segment).
    pub title: String,
    /// Raw server value: now | later | ended.
    pub stands: String,
    /// "Holds now" | "Begins later" | "Ended", or the raw value / "".
    pub stands_label: String,
    /// Display name of who approved it, or "".
    pub approved_by: String,
    /// Relative label of approved_at, or "".
    pub when: String,
    /// Raw words; empty means everyone.
    pub only_for: Vec<String>,
}

/// One policy waiting for a yes on the Trust page.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TrustWaiting {
    pub key: String,
    /// Trimmed title (fallback: the key's last segment).
    pub title: String,
    /// waitsFor copy, e.g. "Ana suggests this policy".
    pub sentence: String,
    /// Relative label of at.
    pub when: String,
    pub newer: bool,
    pub trashed: bool,
}

/// One fixed rule that always needs a person on the Trust page.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TrustRule {
    /// Raw about: rules | agents | rights | decided | waits (unknown passed through).
    pub about: String,
    /// Web about name (unknown: the raw about).
    pub about_name: String,
    /// Web about description (unknown: "").
    pub about_says: String,
    pub words: String,
    pub needs: String,
    /// "{large(words)} needs {needs}."
    pub sentence: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub summary: String,
    pub author: String,
    pub updated: String,
    pub approved: String,
    #[serde(default)]
    pub properties: Vec<Property>,
    #[serde(default)]
    pub body: Vec<String>,
    #[serde(default)]
    pub comments: Vec<Comment>,
    #[serde(default)]
    pub threads: Vec<Thread>,
    /// The versions of this page, newest first, as the server lists them.
    #[serde(default)]
    pub history: Vec<PageVersion>,
}

/// One version in a page's history, as the Versions panel reads it.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PageVersion {
    /// The last (newest) version in this line.
    pub version: u64,
    /// The first version in this line (the server's `from`; equals `version` when not merged).
    pub from: u64,
    /// Display name of who saved it: agents/writer -> writer, people/ana -> Ana; "" when absent.
    pub by: String,
    /// Relative label of when it was saved.
    pub when: String,
    /// True for the page's current version (the version the page was read at).
    pub current: bool,
    /// Folder key when the version came in from a folder, else "".
    pub folder: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedStory {
    #[serde(default)]
    pub approved: usize,
    #[serde(default)]
    pub refused: usize,
    #[serde(default)]
    pub added: usize,
    #[serde(default)]
    pub note: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Toast {
    pub text: String,
    pub kind: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub waiting: usize,
    pub tasks: usize,
    pub news: usize,
    pub pages: usize,
    pub approved: usize,
    pub refused: usize,
    pub added: usize,
}

/// What the Devices screen reads: the keys of this workspace, yours first.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Devices {
    pub keys: Vec<DeviceKey>,
    /// The id of the key this session uses.
    pub yours: String,
    pub complete: bool,
}

/// One device key: who holds it, what it may do, when it was made/ends/ended.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DeviceKey {
    pub id: String,
    /// Display name of the holder: people/ana -> Ana, agents/writer -> writer.
    pub name: String,
    /// Raw role: manage, work, approve, read.
    pub role: String,
    /// Raw kind: hand, ...
    pub kind: String,
    /// Relative label of made_at.
    pub made: String,
    /// Relative label of ends_at when present, else "".
    pub ends: String,
    /// Relative label of ended_at when present, else "".
    pub ended: String,
    /// True when this is the key the session uses.
    pub you: bool,
    /// True when the key has not ended and is not past its ends_at.
    pub active: bool,
}

/// An open page edit: the raw stored Markdown and title the editor started from.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PageEdit {
    pub key: String,
    pub title: String,
    #[serde(default)]
    pub body: String,
    pub version: u64,
}

/// What the Tasks screen reads: the task board, grouped by who does each task.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TaskBoard {
    pub groups: Vec<TaskGroup>,
    /// Server total.
    pub total: u64,
    pub complete: bool,
    /// True when the server has more than this first part (next present or not complete).
    pub more: bool,
}

/// One group of the board: You first, then others by name, Nobody yet last.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TaskGroup {
    pub name: String,
    pub lines: Vec<TaskLine>,
}

/// One task row on the board.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TaskLine {
    pub key: String,
    /// Trimmed title (fallback: the key's last path segment).
    pub title: String,
    /// to_do | in_work | waits | done | dropped.
    pub r#where: String,
    /// To do | In work | Waits for a yes | Done | Dropped.
    pub where_label: String,
    /// Display name of who does it (You / Ana / writer / Nobody yet).
    pub for_name: String,
    /// Display name of who asked (You / Ana / writer); "" when absent.
    pub asked_by: String,
    /// Name of the page from /v1/ask/names (fallback the raw page key); "" when no page.
    pub page_title: String,
    /// Up to two made-page titles (names fallback key).
    pub made: Vec<String>,
    /// How many more made pages than the two shown.
    pub made_more: u64,
    /// Raw last day from the server, or "".
    pub until: String,
}

/// One task with its goal, what it made, what blocks it and what happened.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TaskDetail {
    pub key: String,
    pub title: String,
    pub r#where: String,
    pub where_label: String,
    /// The goal with a leading title line removed.
    pub goal: String,
    pub for_name: String,
    pub asked_by: String,
    /// Relative label of when it was asked.
    pub asked_when: String,
    /// Page key the task is on, or "".
    pub page_key: String,
    /// Page title from /v1/ask/names (fallback the raw key); "" when no page.
    pub page_title: String,
    pub until: String,
    pub note: String,
    /// Pages the task made, from line.made.
    pub made: Vec<TaskRef>,
    /// Tasks this one comes after, from line.blocked_by.
    pub blocked_by: Vec<TaskRef>,
    /// Pages waiting for a yes, from line.decide.
    pub needs_yes: Vec<TaskRef>,
    /// Tasks it should have given, from line.missing.
    pub missing: Vec<TaskRef>,
    /// Versions of the task, oldest first.
    pub steps: Vec<TaskStep>,
}

/// One key and the name of a thing a task refers to.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TaskRef {
    pub key: String,
    pub title: String,
}

/// One version of a task, as "What happened" tells it.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TaskStep {
    pub version: u64,
    /// Relative label of when this version was made.
    pub when: String,
    /// Display name of who made it (You / Ana / writer).
    pub by_name: String,
    /// started it | took it | asked | answered | finished it | said yes | gave it back | opened it again | dropped it.
    pub action: String,
    /// The changed note or answer words; "" when none.
    pub words: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    pub screen: String,
    pub tab: String,
    pub demo: Demo,
    pub greeting: String,
    pub date_label: String,
    pub selected_day_index: usize,
    pub days: Vec<Day>,
    pub waiting: Vec<Item>,
    pub waiting_count: usize,
    pub tasks: Vec<Task>,
    pub news: Vec<News>,
    pub pages: Vec<Page>,
    pub item: Option<Item>,
    pub page: Option<Page>,
    #[serde(default)]
    pub search: Option<Search>,
    #[serde(default)]
    pub journal: Option<Journal>,
    #[serde(default)]
    pub graph: Option<Graph>,
    #[serde(default)]
    pub members: Option<Members>,
    #[serde(default)]
    pub trust: Option<Trust>,
    #[serde(default)]
    pub task_board: Option<TaskBoard>,
    #[serde(default)]
    pub task: Option<TaskDetail>,
    #[serde(default)]
    pub edit: Option<PageEdit>,
    #[serde(default)]
    pub devices: Option<Devices>,
    pub toast: Option<Toast>,
    pub saved_story: SavedStory,
    pub stats: Stats,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Event {
    Tab { tab: String },
    SelectDay { index: usize },
    OpenItem { id: String },
    OpenPage { id: String },
    Back,
    Approve { id: String },
    Refuse { id: String },
    Later { id: String },
    SavePage { title: String, body: String },
    ClearToast,
    Reset,
    SignOut,
}

pub struct AppCore {
    fixture: AppFixture,
    state: AppState,
}

fn root_for(tab: &str) -> &'static str {
    match tab {
        "inbox" => "inbox",
        "capture" => "capture",
        "settings" => "settings",
        _ => "today",
    }
}

fn toast(state: &mut AppState, kind: &str, text: impl Into<String>) {
    state.toast = Some(Toast { text: text.into(), kind: kind.into() });
}

impl AppCore {
    pub fn new(fixture_json: &str) -> Result<Self, String> {
        let fixture: AppFixture = serde_json::from_str(fixture_json).map_err(|error| format!("MVP fixture is not valid: {error}"))?;
        if fixture.days.is_empty() || fixture.selected_day_index >= fixture.days.len() {
            return Err("MVP fixture has no valid selected day".into());
        }
        let state = state_from(&fixture, "today", "today", None, None, None);
        Ok(Self { fixture, state })
    }

    pub fn state(&self) -> &AppState {
        &self.state
    }

    pub fn state_json(&self) -> String {
        serde_json::to_string(&self.state).unwrap_or_else(|_| "{}".into())
    }

    /// Applies one of the 12 shared events to the fixture state. Reset restores the
    /// fixture baseline; every other event goes through AppState::dispatch, the shared
    /// reducer the phase 1 Store also delegates to.
    pub fn dispatch(&mut self, event: &Event) {
        if matches!(event, Event::Reset) {
            self.state = state_from(&self.fixture, "today", "today", None, None, None);
            return;
        }
        self.state.dispatch(event);
    }
}

impl AppState {
    /// Applies one of the 12 shared events to this state with the existing fixture
    /// semantics. Reset needs the fixture baseline, so AppCore and Store restore their
    /// baseline before calling; a bare Reset here is a no-op.
    pub fn dispatch(&mut self, event: &Event) {
        match event {
            Event::Tab { tab } => {
                self.tab = root_for(tab).into();
                self.screen = root_for(tab).into();
                self.item = None;
                self.page = None;
                self.toast = None;
            }
            Event::SelectDay { index } => {
                if *index < self.days.len() {
                    self.selected_day_index = *index;
                    for (at, day) in self.days.iter_mut().enumerate() {
                        day.selected = at == *index;
                    }
                }
            }
            Event::OpenItem { id } => {
                if let Some(item) = self.waiting.iter().find(|item| item.id == *id).cloned() {
                    self.item = Some(item);
                    self.page = None;
                    self.screen = "item".into();
                    self.toast = None;
                }
            }
            Event::OpenPage { id } => {
                if let Some(page) = self.pages.iter().find(|page| page.id == *id).cloned() {
                    self.page = Some(page);
                    self.item = None;
                    self.screen = "page".into();
                    self.toast = None;
                }
            }
            Event::Back => {
                if self.screen == "item" || self.screen == "page" {
                    self.screen = root_for(&self.tab).into();
                    self.item = None;
                    self.page = None;
                    self.toast = None;
                }
            }
            Event::Approve { id } => self.decide(id, true),
            Event::Refuse { id } => self.decide(id, false),
            Event::Later { id } => {
                if let Some(at) = self.waiting.iter().position(|item| item.id == *id) {
                    let item = self.waiting.remove(at);
                    self.waiting.push(item);
                    self.screen = root_for(&self.tab).into();
                    self.item = None;
                    toast(self, "info", "Kept for later");
                }
            }
            Event::SavePage { title, body } => self.save_page(title, body),
            Event::ClearToast => self.toast = None,
            Event::Reset => {}
            Event::SignOut => {
                toast(self, "info", "Demo mode only: no server session to sign out of.");
            }
        }
        self.waiting_count = self.waiting.len();
        self.stats.waiting = self.waiting.len();
        self.stats.news = self.news.len();
        self.stats.pages = self.pages.len();
        self.stats.approved = self.saved_story.approved;
        self.stats.refused = self.saved_story.refused;
        self.stats.added = self.saved_story.added;
    }

    fn decide(&mut self, id: &str, approved: bool) {
        let Some(at) = self.waiting.iter().position(|item| item.id == id) else {
            toast(self, "warn", "That item was already handled.");
            return;
        };
        let item = self.waiting.remove(at);
        let (word, kind, icon) = if approved { ("Approved", "ok", "check") } else { ("Refused", "warn", "x") };
        self.news.insert(0, News {
            id: format!("you-{}-{}", if approved { "approved" } else { "refused" }, item.id),
            title: item.title.clone(),
            summary: format!("{word} by you"),
            when: "just now".into(),
            icon: icon.into(),
            page_id: item.page_id(),
        });
        if approved {
            self.saved_story.approved += 1;
        } else {
            self.saved_story.refused += 1;
        }
        self.screen = root_for(&self.tab).into();
        self.item = None;
        toast(self, kind, format!("{word} “{}”", item.title));
    }

    fn save_page(&mut self, title: &str, body: &str) {
        let title = title.trim();
        if title.is_empty() {
            toast(self, "warn", "A page needs a title.");
            return;
        }
        let body = body.trim();
        let paragraphs: Vec<String> = body.lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_owned).collect();
        let n = self.saved_story.added + 1;
        let id = format!("you-note-{n}");
        let summary = if paragraphs.is_empty() { "A new note from you.".to_owned() } else { paragraphs[0].chars().take(96).collect() };
        let page = Page {
            id: id.clone(),
            title: title.to_owned(),
            kind: "Note".into(),
            summary: summary.clone(),
            author: self.demo.person.clone(),
            updated: "just now".into(),
            approved: "Draft".into(),
            properties: Vec::new(),
            body: paragraphs,
            comments: Vec::new(),
            threads: Vec::new(),
            history: Vec::new(),
        };
        self.pages.insert(0, page.clone());
        self.news.insert(0, News {
            id: format!("you-added-{n}"),
            title: title.to_owned(),
            summary: "You added a page".into(),
            when: "just now".into(),
            icon: "page".into(),
            page_id: Some(id),
        });
        self.saved_story.added = n;
        self.page = Some(page);
        self.item = None;
        self.tab = "today".into();
        self.screen = "page".into();
        toast(self, "ok", format!("Saved “{title}”"));
    }
}

impl Item {
    fn page_id(&self) -> Option<String> {
        // An item is a review, not a page; the review screen carries its body.
        None
    }
}

fn state_from(fixture: &AppFixture, tab: &str, screen: &str, item: Option<Item>, page: Option<Page>, toast: Option<Toast>) -> AppState {
    let waiting_count = fixture.waiting.len();
    AppState {
        screen: screen.into(),
        tab: tab.into(),
        demo: fixture.demo.clone(),
        greeting: fixture.greeting.clone(),
        date_label: fixture.date_label.clone(),
        selected_day_index: fixture.selected_day_index,
        days: fixture.days.clone(),
        waiting: fixture.waiting.clone(),
        waiting_count,
        tasks: fixture.tasks.clone(),
        news: fixture.news.clone(),
        pages: fixture.pages.clone(),
        item,
        page,
        search: None,
        journal: None,
        graph: None,
        members: None,
        trust: None,
        task_board: None,
        task: None,
        edit: None,
        devices: None,
        toast,
        saved_story: fixture.saved_story.clone(),
        stats: Stats {
            waiting: waiting_count,
            tasks: fixture.tasks.len(),
            news: fixture.news.len(),
            pages: fixture.pages.len(),
            approved: fixture.saved_story.approved,
            refused: fixture.saved_story.refused,
            added: fixture.saved_story.added,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../../mvp/fixture.json");

    fn event(core: &mut AppCore, text: &str) {
        let event: Event = serde_json::from_str(text).expect("valid event JSON");
        core.dispatch(&event);
    }

    fn fresh() -> AppCore {
        AppCore::new(FIXTURE).expect("fixture")
    }

    #[test]
    fn starts_on_today_with_the_fixture() {
        let core = fresh();
        let state = core.state();
        assert_eq!(state.screen, "today");
        assert_eq!(state.tab, "today");
        assert_eq!(state.waiting_count, 5);
        assert_eq!(state.stats.tasks, 3);
        assert_eq!(state.selected_day_index, 1);
        assert!(state.days[1].selected);
    }

    #[test]
    fn select_day_moves_selection() {
        let mut core = fresh();
        event(&mut core, r#"{"type":"selectDay","index":3}"#);
        assert_eq!(core.state().selected_day_index, 3);
        assert!(core.state().days[3].selected);
        assert!(!core.state().days[1].selected);
    }

    #[test]
    fn inbox_opens_an_item_and_approve_removes_it() {
        let mut core = fresh();
        event(&mut core, r#"{"type":"tab","tab":"inbox"}"#);
        assert_eq!(core.state().screen, "inbox");
        event(&mut core, r#"{"type":"openItem","id":"chioggia"}"#);
        assert_eq!(core.state().screen, "item");
        assert_eq!(core.state().item.as_ref().map(|item| item.id.as_str()), Some("chioggia"));
        event(&mut core, r#"{"type":"approve","id":"chioggia"}"#);
        assert_eq!(core.state().screen, "inbox");
        assert_eq!(core.state().waiting_count, 4);
        assert_eq!(core.state().saved_story.approved, 1);
        assert!(core.state().news[0].summary.contains("Approved"));
        assert!(core.state().toast.as_ref().is_some_and(|toast| toast.kind == "ok"));
    }

    #[test]
    fn refuse_and_later_keep_the_other_items() {
        let mut core = fresh();
        event(&mut core, r#"{"type":"approve","id":"red-kuri"}"#);
        assert_eq!(core.state().waiting_count, 4);
        event(&mut core, r#"{"type":"refuse","id":"germination"}"#);
        assert_eq!(core.state().waiting_count, 3);
        assert_eq!(core.state().saved_story.refused, 1);
        event(&mut core, r#"{"type":"later","id":"sown-march"}"#);
        assert_eq!(core.state().waiting_count, 3);
        assert_eq!(core.state().waiting.last().map(|item| item.id.as_str()), Some("sown-march"));
    }

    #[test]
    fn page_opens_and_back_returns_to_the_tab() {
        let mut core = fresh();
        event(&mut core, r#"{"type":"tab","tab":"inbox"}"#);
        event(&mut core, r#"{"type":"openPage","id":"black-krim"}"#);
        assert_eq!(core.state().screen, "page");
        assert_eq!(core.state().page.as_ref().map(|page| page.title.as_str()), Some("Black Krim"));
        event(&mut core, r#"{"type":"back"}"#);
        assert_eq!(core.state().screen, "inbox");
        assert!(core.state().page.is_none());
    }

    #[test]
    fn capture_saves_a_page_and_opens_it() {
        let mut core = fresh();
        event(&mut core, r#"{"type":"tab","tab":"capture"}"#);
        assert_eq!(core.state().screen, "capture");
        event(&mut core, r#"{"type":"savePage","title":"Trial note","body":"First line.\n\nSecond line."}"#);
        assert_eq!(core.state().screen, "page");
        assert_eq!(core.state().tab, "today");
        assert_eq!(core.state().page.as_ref().map(|page| page.title.as_str()), Some("Trial note"));
        assert_eq!(core.state().page.as_ref().map(|page| page.body.len()), Some(2));
        assert_eq!(core.state().saved_story.added, 1);
        assert_eq!(core.state().pages.len(), 4);
    }

    #[test]
    fn invalid_inputs_do_not_panic_or_mutate_impossible_state() {
        let mut core = fresh();
        event(&mut core, r#"{"type":"savePage","title":"   ","body":"x"}"#);
        assert_eq!(core.state().saved_story.added, 0);
        assert!(core.state().toast.as_ref().is_some_and(|toast| toast.kind == "warn"));
        event(&mut core, r#"{"type":"selectDay","index":99}"#);
        assert_eq!(core.state().selected_day_index, 1);
        event(&mut core, r#"{"type":"approve","id":"does-not-exist"}"#);
        assert_eq!(core.state().waiting_count, 5);
        assert!(AppCore::new("not json").is_err());
    }

    #[test]
    fn reset_restores_the_demo() {
        let mut core = fresh();
        event(&mut core, r#"{"type":"approve","id":"chioggia"}"#);
        assert_eq!(core.state().waiting_count, 4);
        event(&mut core, r#"{"type":"reset"}"#);
        assert_eq!(core.state().waiting_count, 5);
        assert_eq!(core.state().saved_story.approved, 0);
        assert!(core.state().page.is_none());
        assert!(core.state().toast.is_none());
    }
}
