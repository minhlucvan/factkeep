//! Live transport for the native Factkeep app.
//!
//! This talks to the real server through its public `/v1` API, with the same
//! `factkeep-store-remote::Client` the CLI and the desktop use: a Bearer key,
//! TLS (plain HTTP only on loopback), no redirects that would carry the key,
//! bounded timeouts and retries on a busy server.
//!
//! It exposes the same `AppState`/`Event` contract as the fixture core, so a
//! native shell draws live and fixture data with one set of views. On top of
//! the fixture state, `connection` says whether the last call worked, whether
//! a call is pending, and what to tell a person when it failed. Nothing here
//! is a claim about iOS or Android builds; this is the shared Rust side.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

use factkeep_contract::wire::Refusal;
use factkeep_mobile_core::app::{AppState, Comment, Day, Demo, DeviceKey, Devices, Event, Graph, GraphLine, GraphThing, Item, Journal, JournalEntry, Member, Members, News, Page, PageEdit, PageVersion, Property, SavedStory, Search, SearchResult, Stats, Task, TaskBoard, TaskDetail, TaskGroup, TaskLine, TaskRef, TaskStep, Thread, Toast, Trust, TrustPolicy, TrustRule, TrustWaiting};
use factkeep_store_remote::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const WEEKDAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const SHORT_WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November",
    "December",
];

// ------------------------------------------------------------------------- //
// The connection model
// ------------------------------------------------------------------------- //

/// What went wrong, in words a screen can show and a program can branch on.
/// `kind` is stable, `code` is the server's own word, `retryable` says whether
/// trying again can help.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LiveError {
    pub kind: String,
    pub code: Option<String>,
    pub message: String,
    pub retryable: bool,
}

impl LiveError {
    fn config(message: impl Into<String>, code: &str) -> Self {
        Self { kind: "invalid".into(), code: Some(code.into()), message: message.into(), retryable: false }
    }

    /// Maps the remote client's refusal to a kind a screen can act on.
    /// The key is never in a message: the client already omits it.
    fn from_refusal(refusal: &Refusal) -> Self {
        let code = refusal.code.clone();
        let message = refusal.message.clone();
        let (kind, retryable) = match code.as_str() {
            "no_key" | "out" => ("signedOut", false),
            "forbidden" => ("forbidden", false),
            "old_client" | "old_server" => ("version", false),
            "busy" => ("busy", true),
            "network" if message.contains("sends its callers elsewhere") => ("network", false),
            "network" => ("offline", true),
            "not_found" | "unknown_name" => ("notFound", false),
            "exists" | "both" | "invalid" | "wrong_cursor" | "unreadable" | "does_not_fit" | "no_room" | "no_text"
            | "not_approved" | "which_space" => ("invalid", false),
            _ => ("server", false),
        };
        Self { kind: kind.into(), code: Some(code), message: short(&message, 400), retryable }
    }
}

/// The live half of the state. `status` is `loading`, `ready`, or the kind of
/// the failure (`signedOut`, `offline`, `forbidden`, `invalid`, `version`,
/// `busy`, `network`, `notFound`, `server`). `pending` is true while a call
/// is in flight. The key is never in this struct.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Connection {
    pub mode: String,
    pub status: String,
    pub address: String,
    pub user: Option<String>,
    pub workspace: Option<String>,
    pub role: Option<String>,
    pub pending: bool,
    pub error: Option<LiveError>,
    pub retryable: bool,
    pub upto: u64,
    pub last_sync: Option<String>,
}

// ------------------------------------------------------------------------- //
// Wire shapes (only what this slice reads; unknown fields are ignored)
// ------------------------------------------------------------------------- //

#[derive(Debug, Clone, Deserialize, Default)]
struct Me {
    #[serde(default)]
    workspace: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    role: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct Few<T> {
    #[serde(default)]
    list: Vec<T>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct PageRef {
    #[serde(default)]
    key: String,
    #[serde(default)]
    version: u64,
}

/// One line of `/v1/today`, `/v1/today/one` or a page list. The union is read
/// leniently: which fields are present is what says what kind of line it is.
#[derive(Debug, Clone, Deserialize, Default)]
struct TodayItem {
    #[serde(default)]
    key: String,
    #[serde(default)]
    version: u64,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    why: Option<String>,
    #[serde(default)]
    by: Option<String>,
    #[serde(default)]
    at: String,
    #[serde(default)]
    changed_at: String,
    #[serde(default)]
    changed: Option<Value>,
    #[serde(default)]
    page: Option<PageRef>,
    #[serde(default)]
    folder: Option<String>,
    #[serde(default)]
    pages: Option<u64>,
    #[serde(default)]
    doing: Option<String>,
    #[serde(default)]
    question: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct TodayResponse {
    #[serde(default)]
    stopped: Few<TodayItem>,
    #[serde(default)]
    yes: Few<TodayItem>,
    #[serde(default)]
    own: Few<TodayItem>,
    #[serde(default)]
    news: Few<TodayItem>,
    #[serde(default)]
    upto: u64,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct Change {
    #[serde(default)]
    property: Option<String>,
    #[serde(default)]
    called: Option<String>,
    #[serde(default)]
    before: Option<String>,
    #[serde(default)]
    after: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct WaitingDetail {
    #[serde(default)]
    key: String,
    #[serde(default)]
    version: u64,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    by: Option<String>,
    #[serde(default)]
    at: String,
    #[serde(default)]
    before: Option<u64>,
    #[serde(default)]
    changes: Vec<Change>,
    #[serde(default)]
    more: u32,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    why: Option<String>,
    #[serde(default)]
    reaches_total: u32,
    #[serde(default)]
    folder: Option<String>,
    #[serde(default)]
    task: Option<String>,
    #[serde(default)]
    shown: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct OneProperty {
    #[serde(default)]
    name: String,
    #[serde(default)]
    called: Option<String>,
    #[serde(default)]
    held: Value,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct Properties {
    #[serde(default)]
    list: Vec<OneProperty>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct PageText {
    #[serde(default)]
    markdown: Option<String>,
    #[serde(default)]
    version: u64,
    #[serde(default)]
    key: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    by: Option<Value>,
    #[serde(default)]
    at: String,
    #[serde(default)]
    properties: Option<Properties>,
    /// Whether this version needs a person's yes. `standing` alone cannot tell:
    /// a new agent page is `waiting` without asking anybody.
    #[serde(default)]
    waits: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct Review {
    #[serde(default)]
    standing: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct PageResponse {
    #[serde(default)]
    key: String,
    #[serde(default)]
    version: u64,
    #[serde(default)]
    text: Option<PageText>,
    #[serde(default)]
    review: Option<Review>,
}

/// `GET /v1/page/versions`: every version of one page, newest first.
#[derive(Debug, Clone, Deserialize, Default)]
struct VersionsResponse {
    #[serde(default)]
    versions: Vec<VersionEntry>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct VersionEntry {
    #[serde(default)]
    version: u64,
    /// The first version of a merged burst; absent means the same as `version`.
    #[serde(default)]
    from: Option<u64>,
    #[serde(default)]
    by: Option<Value>,
    #[serde(default)]
    at: String,
    #[serde(default)]
    folder: Option<String>,
}

/// `GET /v1/page/threads`: the open threads, or the resolved ones with
/// `resolved=true`. Only what the comments slice reads is kept.
#[derive(Debug, Clone, Deserialize, Default)]
struct ThreadsResponse {
    #[serde(default)]
    threads: Vec<PageThread>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct PageThread {
    #[serde(default)]
    thread: String,
    /// Present only on resolved threads. The list a thread came from decides
    /// Thread.resolved; this value is kept only so the shape deserializes.
    #[allow(dead_code)]
    #[serde(default)]
    resolved: Option<Value>,
    #[serde(default)]
    may_resolve: bool,
    #[serde(default)]
    said: Vec<ThreadSaid>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct ThreadSaid {
    #[serde(default)]
    by: String,
    #[serde(default)]
    at: String,
    #[serde(default)]
    text: String,
}

/// GET /v1/find?words=...: the pages found, and the server's counts.
#[derive(Debug, Clone, Deserialize, Default)]
struct SearchResponse {
    #[serde(default)]
    found: Vec<FoundPage>,
    #[serde(default)]
    total: u64,
    #[serde(default)]
    complete: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct FoundPage {
    #[serde(default)]
    key: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    line: Option<String>,
    #[serde(default)]
    by: Option<Value>,
    #[serde(default)]
    at: String,
}

/// GET /v1/journal?limit=50: what happened, newest first.
#[derive(Debug, Clone, Deserialize, Default)]
struct JournalResponse {
    #[serde(default)]
    entries: Vec<JournalEntryNamed>,
    #[serde(default)]
    complete: bool,
}

/// A server journal entry. Only what the Journal rows read is kept.
#[derive(Debug, Clone, Deserialize, Default)]
struct JournalEntryNamed {
    #[serde(default)]
    at: String,
    #[serde(default)]
    by: String,
    #[serde(default)]
    act: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    pages: Option<Vec<JournalPageRef>>,
    #[serde(default)]
    called: Option<HashMap<String, String>>,
    #[serde(default)]
    words: Option<String>,
    #[serde(default)]
    judged: Option<String>,
    #[serde(default)]
    under: Option<String>,
    #[serde(default)]
    task: Option<String>,
    #[serde(default)]
    trashed: bool,
    #[serde(default)]
    folder: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct JournalPageRef {
    #[serde(default)]
    key: String,
    #[serde(default)]
    version: u64,
}

/// GET /v1/graph: the things and the lines that connect them.
#[derive(Debug, Clone, Deserialize, Default)]
struct GraphResponse {
    #[serde(default)]
    things: Vec<GraphThingNamed>,
    #[serde(default)]
    lines: Vec<GraphLineNamed>,
    #[serde(default)]
    total: u64,
    #[serde(default)]
    complete: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct GraphThingNamed {
    #[serde(default)]
    key: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    place: String,
    #[serde(default)]
    standing: Option<String>,
    #[serde(default)]
    value: Option<Value>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct GraphLineNamed {
    #[serde(default)]
    from: Option<usize>,
    #[serde(default)]
    to: Option<usize>,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    behind: Option<bool>,
}

/// GET /v1/members: who belongs to the space, and what role they have.
#[derive(Debug, Clone, Deserialize, Default)]
struct MembersResponse {
    #[serde(default)]
    members: Vec<MemberNamed>,
    #[serde(default)]
    complete: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct MemberNamed {
    #[serde(default)]
    name: String,
    #[serde(default)]
    role: Option<String>,
    #[serde(default)]
    stands: Option<String>,
}

/// GET /v1/agents (best effort): the agent lines that say what an agent does now.
#[derive(Debug, Clone, Deserialize, Default)]
struct AgentsResponse {
    #[serde(default)]
    agents: Vec<AgentLine>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct AgentLine {
    #[serde(default)]
    agent: String,
    #[serde(default)]
    seat: Option<AgentSeat>,
    #[serde(default)]
    stands: Option<String>,
    #[serde(default)]
    heard_at: Option<String>,
    #[serde(default)]
    quiet: bool,
    #[serde(default)]
    by_hand: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct AgentSeat {
    #[serde(default)]
    place: Option<String>,
}

/// GET /v1/trust: approvers, policies, what waits, and the fixed rules.
#[derive(Debug, Clone, Deserialize, Default)]
struct TrustResponse {
    #[serde(default)]
    policies: Vec<PolicyNamed>,
    #[serde(default)]
    waiting: Vec<OpenPolicyNamed>,
    #[serde(default)]
    rules: Vec<FixedRuleNamed>,
    #[serde(default)]
    approvers: Vec<String>,
    #[serde(default)]
    more: u64,
    #[serde(default)]
    complete: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct PolicyNamed {
    #[serde(default)]
    key: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    stands: String,
    #[serde(default)]
    approved_by: Option<String>,
    #[serde(default)]
    approved_at: String,
    #[serde(default)]
    only_for: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct OpenPolicyNamed {
    #[serde(default)]
    key: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    by: Option<String>,
    #[serde(default)]
    at: String,
    #[serde(default)]
    is_newer: bool,
    #[serde(default)]
    trashed: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct FixedRuleNamed {
    #[serde(default)]
    about: String,
    #[serde(default)]
    words: String,
    #[serde(default)]
    needs: String,
}

/// GET /v1/tasks: the first part of the task list.
#[derive(Debug, Clone, Deserialize, Default)]
struct TasksResponse {
    #[serde(default)]
    lines: Vec<TaskRow>,
    #[serde(default)]
    total: u64,
    #[serde(default)]
    complete: bool,
    #[serde(default)]
    next: Option<String>,
}

/// One line of /v1/tasks, or the line of a /v1/task story.
#[derive(Debug, Clone, Deserialize, Default)]
struct TaskRow {
    #[serde(default)]
    key: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    state: Value,
    #[serde(default)]
    is: Option<String>,
    #[serde(default, rename = "for")]
    for_: Option<String>,
    #[serde(default)]
    page: Option<String>,
    #[serde(default)]
    asked_by: String,
    #[serde(default)]
    made: Vec<TaskPageRef>,
    #[serde(default)]
    blocked_by: Vec<String>,
    #[serde(default)]
    decide: Vec<TaskPageRef>,
    #[serde(default)]
    missing: Vec<String>,
    #[serde(default)]
    until: Option<String>,
    #[serde(default)]
    note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct TaskPageRef {
    #[serde(default)]
    key: String,
}

/// GET /v1/task: the stored task, the line it stands on, and every version oldest first.
#[derive(Debug, Clone, Deserialize, Default)]
struct TaskStoryResponse {
    #[serde(default)]
    task: TaskStored,
    #[serde(default)]
    line: TaskRow,
    #[serde(default)]
    steps: Vec<TaskStepNamed>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct TaskStored {
    #[serde(default)]
    title: String,
    #[serde(default)]
    goal: String,
    #[serde(default)]
    asked_by: String,
    #[serde(default)]
    asked_at: String,
    #[serde(default, rename = "for")]
    for_: Option<String>,
    #[serde(default)]
    page: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct TaskStepNamed {
    #[serde(default)]
    version: u64,
    #[serde(default)]
    at: String,
    #[serde(default)]
    by: Option<Value>,
    #[serde(default)]
    state: Value,
    #[serde(default)]
    note: Option<String>,
}

/// GET /v1/keys: the workspace's keys, with the id of this session's key.
#[derive(Debug, Clone, Deserialize, Default)]
struct KeysResponse {
    #[serde(default)]
    keys: Vec<KeyRow>,
    #[serde(default)]
    yours: String,
    #[serde(default)]
    complete: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct KeyRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    role: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    made_at: String,
    #[serde(default)]
    ends_at: Option<String>,
    #[serde(default)]
    ended_at: Option<String>,
}

/// POST /v1/ask/names: what people call these things.
#[derive(Debug, Clone, Deserialize, Default)]
struct NamesResponse {
    #[serde(default)]
    names: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct MyTaskLine {
    #[serde(default)]
    key: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    asked_by: String,
    #[serde(default)]
    changed_at: String,
    #[serde(default)]
    note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct MyTasks {
    #[serde(default)]
    this_week: Vec<MyTaskLine>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct Saved {
    #[serde(default)]
    key: String,
    #[serde(default)]
    version: u64,
    #[serde(default)]
    joined: bool,
}

// ------------------------------------------------------------------------- //
// Small pure helpers: dates, relative times, Markdown paragraphs, names
// ------------------------------------------------------------------------- //

fn now_secs() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// Local days since the epoch and seconds into that day, from the offset the
/// shell passes in. The server keeps UTC; the person reads their own day.
fn local_now(offset_minutes: i32) -> (i64, u32) {
    let local = now_secs() + i64::from(offset_minutes) * 60;
    (local.div_euclid(86_400), local.rem_euclid(86_400) as u32)
}

/// Howard Hinnant's civil calendar: days since 1970-01-01 -> (year, month, day).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let mp = if month > 2 { month - 3 } else { month + 9 } as u64;
    let doy = (153 * mp + 2) / 5 + u64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

fn weekday_index(days: i64) -> usize {
    (days + 4).rem_euclid(7) as usize
}

fn day_label(days: i64) -> String {
    let (year, month, day) = civil_from_days(days);
    let _ = year;
    format!("{} {} {}", WEEKDAYS[weekday_index(days)], day, MONTHS[(month - 1) as usize])
}

fn clock_label(days: i64, secs: u32) -> String {
    let _ = days;
    format!("{:02}:{:02}", secs / 3600, (secs % 3600) / 60)
}

/// Parses the UTC timestamps the server writes, such as `2026-12-30T23:01:55.29Z`.
fn parse_iso(text: &str) -> Option<i64> {
    let text = text.trim();
    let (date, rest) = text.split_once('T')?;
    let mut parts = date.split('-');
    let year: i64 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    let day: u32 = parts.next()?.parse().ok()?;
    let time = rest.trim_end_matches('Z');
    let time = time.split('.').next().unwrap_or(time);
    let mut parts = time.split(':');
    let hour: i64 = parts.next()?.parse().ok()?;
    let minute: i64 = parts.next().unwrap_or("0").parse().ok()?;
    let second: i64 = parts.next().unwrap_or("0").parse().ok()?;
    Some(days_from_civil(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second)
}

fn relative_when(at: &str, now: i64) -> String {
    let Some(then) = parse_iso(at) else { return String::new() };
    let delta = now - then;
    if delta < 60 { "just now".into() }
    else if delta < 3_600 { format!("{} min ago", delta / 60) }
    else if delta < 86_400 { format!("{} h ago", delta / 3_600) }
    else if delta < 172_800 { "yesterday".into() }
    else if delta < 14 * 86_400 { format!("{} days ago", delta / 86_400) }
    else {
        let (_, month, day) = civil_from_days(then.div_euclid(86_400));
        format!("{day} {}", MONTHS[(month - 1) as usize])
    }
}

fn short(text: &str, max: usize) -> String {
    let one_line: String = text.chars().map(|c| if c == '\n' || c == '\r' { ' ' } else { c }).collect();
    if one_line.chars().count() <= max { one_line }
    else { format!("{}…", one_line.chars().take(max.saturating_sub(1)).collect::<String>()) }
}

/// Turns Markdown into the plain paragraphs a native reading view draws. Headings
/// stand alone, list markers go, and soft-wrapped lines join into one paragraph.
fn markdown_paragraphs(markdown: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut fence = false;
    let flush = |current: &mut Vec<String>, out: &mut Vec<String>| {
        if !current.is_empty() {
            let joined = current.join(" ");
            let trimmed = joined.trim();
            if !trimmed.is_empty() { out.push(trimmed.to_string()); }
            current.clear();
        }
    };
    for raw in markdown.lines() {
        let line = raw.trim_end();
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            flush(&mut current, &mut out);
            fence = !fence;
            continue;
        }
        if fence {
            if !trimmed.is_empty() { current.push(trimmed.to_string()); }
            continue;
        }
        if trimmed.is_empty() {
            flush(&mut current, &mut out);
            continue;
        }
        if let Some(heading) = trimmed.strip_prefix('#') {
            flush(&mut current, &mut out);
            let heading = heading.trim_start_matches('#').trim();
            if !heading.is_empty() { out.push(heading.to_string()); }
            continue;
        }
        let bullet = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("+ "));
        if let Some(rest) = bullet {
            flush(&mut current, &mut out);
            if !rest.trim().is_empty() { out.push(rest.trim().to_string()); }
            continue;
        }
        current.push(trimmed.to_string());
    }
    flush(&mut current, &mut out);
    out
}

fn value_text(held: &Value) -> String {
    match held {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Array(items) => items.iter().map(value_text).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "),
        Value::Object(map) => {
            if let Some(as_is) = map.get("as_is").or_else(|| map.get("value")) { value_text(as_is) }
            else { serde_json::to_string(held).unwrap_or_default() }
        }
    }
}

fn author_name(author: Option<&Value>) -> String {
    match author {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Object(map)) => {
            for key in ["person", "agent", "name", "instance"] {
                if let Some(Value::String(s)) = map.get(key) { return s.clone(); }
            }
            "someone".into()
        }
        _ => "someone".into(),
    }
}

/// `people/ana` -> `Ana`; `agents/writer` -> `writer`; anything else stays.
fn display_person(name: &str) -> String {
    let name = name.trim();
    if let Some(rest) = name.strip_prefix("people/") {
        if rest == "you" { return "you".into(); }
        return rest
            .split('/')
            .map(|part| {
                part.split(' ')
                    .map(|word| {
                        let mut chars = word.chars();
                        match chars.next() {
                            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                            None => String::new(),
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>()
            .join(" / ");
    }
    if let Some(rest) = name.strip_prefix("agents/") { return rest.to_string(); }
    name.to_string()
}

fn slugify(title: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            if dash && !out.is_empty() { out.push('-'); }
            dash = false;
            out.push(ch.to_ascii_lowercase());
        } else {
            dash = true;
        }
        if out.len() >= 48 { break; }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() { "note".into() } else { out }
}

fn encode_query(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn root_for(tab: &str) -> &'static str {
    match tab {
        "inbox" => "inbox",
        "capture" => "capture",
        "settings" => "settings",
        _ => "today",
    }
}

fn icon_for_kind(kind: &str) -> &'static str {
    match kind {
        "agent" | "playbook" | "steps" | "work" => "agents",
        "folder" => "folder",
        "page" | "result" => "page",
        "question" => "inbox",
        _ => "document",
    }
}

fn greeting(hour: u32, name: &str) -> String {
    let part = if hour < 12 { "morning" } else if hour < 18 { "afternoon" } else { "evening" };
    if name.is_empty() { format!("Good {part}") } else { format!("Good {part}, {name}") }
}

fn initial_state(offset_minutes: i32) -> AppState {
    let (days, secs) = local_now(offset_minutes);
    let (_, month, day) = civil_from_days(days);
    let _ = month;
    let label = day_label(days);
    let wd = weekday_index(days);
    AppState {
        screen: "today".into(),
        tab: "today".into(),
        demo: Demo { workspace: String::new(), person: String::new(), server: String::new(), note: "Live server".into() },
        greeting: greeting(secs / 3_600, ""),
        date_label: label.clone(),
        selected_day_index: 0,
        days: vec![Day { weekday: SHORT_WEEKDAYS[wd].into(), day: day.to_string(), label, selected: true }],
        waiting: Vec::new(),
        waiting_count: 0,
        tasks: Vec::new(),
        news: Vec::new(),
        pages: Vec::new(),
        item: None,
        page: None,
        search: None,
        journal: None,
        graph: None,
        members: None,
        trust: None,
        task_board: None,
        task: None,
        edit: None,
        devices: None,
        toast: None,
        saved_story: SavedStory::default(),
        stats: Stats { waiting: 0, tasks: 0, news: 0, pages: 0, approved: 0, refused: 0, added: 0 },
    }
}

// ------------------------------------------------------------------------- //
// The live core
// ------------------------------------------------------------------------- //

#[derive(Clone, Debug)]
struct Note {
    key: String,
    version: u64,
    shown: Option<String>,
}

/// The server-backed app core. One instance per signed-in workspace.
pub struct LiveCore {
    client: Client,
    address: String,
    offset_minutes: i32,
    app: AppState,
    connection: Connection,
    notes: HashMap<String, Note>,
    pages: BTreeMap<String, Page>,
    page_versions: HashMap<String, u64>,
    page_from_search: bool,
    page_from_journal: bool,
    page_from_graph: bool,
    /// The signed-in person's server key (from /v1/me name), for "You" in the Journal.
    me_name: String,
    started: bool,
}

impl LiveCore {
    /// Makes a core for one address and key. It calls nothing yet; `refresh`
    /// loads the workspace. The key must be a key the server accepts; an
    /// address with plain `http` is allowed only on loopback.
    pub fn new(address: &str, key: &str, offset_minutes: i32) -> Result<Self, LiveError> {
        let address = address.trim().trim_end_matches('/').to_string();
        let client = Client::new(&address, key, "mobile", None)
            .map_err(|message| LiveError::config(message, "bad_address"))?;
        let app = initial_state(offset_minutes);
        let connection = Connection {
            mode: "live".into(),
            status: "loading".into(),
            address: address.clone(),
            user: None,
            workspace: None,
            role: None,
            pending: false,
            error: None,
            retryable: false,
            upto: 0,
            last_sync: None,
        };
        Ok(Self {
            client,
            address,
            offset_minutes,
            app,
            connection,
            notes: HashMap::new(),
            pages: BTreeMap::new(),
            page_versions: HashMap::new(),
            page_from_search: false,
            page_from_journal: false,
            page_from_graph: false,
            me_name: String::new(),
            started: false,
        })
    }

    pub fn state(&self) -> &AppState {
        &self.app
    }

    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    /// The AppState plus a `connection` object. Fixture state has no such key,
    /// so a shell can decode both with one model and still tell them apart.
    pub fn state_json(&self) -> String {
        let mut value = serde_json::to_value(&self.app).unwrap_or(Value::Null);
        if let Some(map) = value.as_object_mut() {
            map.insert("connection".into(), serde_json::to_value(&self.connection).unwrap_or(Value::Null));
        }
        value.to_string()
    }

    /// The ids of the items that wait for a yes, in display order.
    pub fn waiting_ids(&self) -> Vec<String> {
        self.app.waiting.iter().map(|item| item.id.clone()).collect()
    }

    /// Loads `/v1/me`, `/v1/today` and `/v1/my-tasks`; refreshes what waits,
    /// what happened without you and your day. Never removes data already shown
    /// because of a failed refresh: the old view stays, with `connection.error`.
    pub fn refresh(&mut self) -> &AppState {
        // While editing, the draft is more important than a background refresh:
        // refresh/retry does nothing at all (no request, no state change). Reset,
        // Tab and SignOut leave the editor first and then refresh as usual.
        if self.app.screen == "edit" {
            return &self.app;
        }
        self.connection.pending = true;
        let result = self.load();
        self.connection.pending = false;
        match result {
            Ok(()) => {
                self.connection.status = "ready".into();
                self.connection.error = None;
                self.connection.retryable = false;
            }
            Err(error) => self.fail(error),
        }
        &self.app
    }

    fn fail(&mut self, error: LiveError) {
        self.connection.pending = false;
        self.connection.retryable = error.retryable;
        self.connection.status = error.kind.clone();
        if error.kind == "signedOut" {
            // Do not leave one session's data on screen after its key stopped working.
            self.notes.clear();
            self.pages.clear();
            self.page_versions.clear();
            self.app.waiting.clear();
            self.app.waiting_count = 0;
            self.app.tasks.clear();
            self.app.news.clear();
            self.app.pages.clear();
            self.app.item = None;
            self.app.page = None;
            self.app.search = None;
            self.page_from_search = false;
            self.app.journal = None;
            self.page_from_journal = false;
            self.app.graph = None;
            self.page_from_graph = false;
            self.app.members = None;
            self.app.trust = None;
            self.app.task_board = None;
            self.app.task = None;
            self.app.edit = None;
            self.app.devices = None;
            self.me_name.clear();
            self.app.screen = "today".into();
            self.app.tab = "today".into();
            self.app.stats = Stats { waiting: 0, tasks: 0, news: 0, pages: 0, approved: self.app.saved_story.approved, refused: self.app.saved_story.refused, added: self.app.saved_story.added };
            self.connection.user = None;
            self.connection.workspace = None;
            self.connection.role = None;
            self.started = false;
        }
        self.connection.error = Some(error);
    }

    fn get<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T, LiveError> {
        self.client.get::<T>(path).map_err(|refusal| LiveError::from_refusal(&refusal))
    }

    fn tell<T: serde::de::DeserializeOwned>(&self, path: &str, body: &Value) -> Result<T, LiveError> {
        self.client.tell::<Value, T>(path, body).map_err(|refusal| LiveError::from_refusal(&refusal))
    }

    fn load(&mut self) -> Result<(), LiveError> {
        let me: Me = self.get("/v1/me")?;
        self.me_name = me.name.clone();
        let today: TodayResponse = self.get("/v1/today")?;
        let (days, secs) = local_now(self.offset_minutes);
        let (year, month, day) = civil_from_days(days);
        let day_id = format!("{year:04}-{month:02}-{day:02}");
        let my_tasks: MyTasks = self.get(&format!("/v1/my-tasks?day={day_id}")).unwrap_or_default();
        let now = now_secs();
        let person = display_person(&me.name);

        // What waits for a yes. Only versions of pages are in this slice, and
        // every one of them is decided through /v1/do/page.decide.
        let mut waiting: Vec<Item> = Vec::new();
        let mut notes: HashMap<String, Note> = HashMap::new();
        let mut seen: HashSet<String> = HashSet::new();
        let sections: [(&[TodayItem], &str); 3] = [(&today.stopped.list, "stopped"), (&today.yes.list, "yes"), (&today.own.list, "own")];
        for (list, source) in sections {
            for item in list {
                if item.key.is_empty() || !seen.insert(item.key.clone()) { continue; }
                let summary = match (&item.why, source) {
                    (Some(why), _) if !why.trim().is_empty() => why.trim().to_string(),
                    (_, "stopped") => "A mandate left this for you.".to_string(),
                    (_, "own") => "You changed this after your own yes.".to_string(),
                    _ => "Waits for your yes.".to_string(),
                };
                let kind = if item.kind.is_empty() { "page".to_string() } else { item.kind.clone() };
                let title = if item.title.trim().is_empty() { item.key.clone() } else { item.title.trim().to_string() };
                let built = Item {
                    id: item.key.clone(),
                    kind: kind.clone(),
                    icon: icon_for_kind(&kind).into(),
                    title,
                    summary,
                    by: item.by.as_deref().map(display_person).unwrap_or_else(|| "someone".into()),
                    when: relative_when(&item.at, now),
                    status: "waits".into(),
                    body: Vec::new(),
                    properties: Vec::new(),
                };
                notes.insert(built.id.clone(), Note { key: item.key.clone(), version: item.version, shown: None });
                waiting.push(built);
            }
        }

        // Went without you: pages that agents wrote, answers and work. A page is
        // fetched so a tap opens it at the version this line names.
        let mut news: Vec<News> = Vec::new();
        let mut prefetch: Vec<(String, u64)> = Vec::new();
        for (index, line) in today.news.list.iter().enumerate() {
            let reference = line.page.as_ref().filter(|page| !page.key.is_empty());
            let title = if !line.title.trim().is_empty() {
                line.title.trim().to_string()
            } else if let Some(page) = reference {
                page.key.clone()
            } else if let Some(folder) = &line.folder {
                folder.clone()
            } else {
                "Something changed".into()
            };
            let by = line.by.as_deref().map(display_person).unwrap_or_else(|| "someone".into());
            let (summary, icon) = match line.kind.as_str() {
                "page" => (format!("{by} {} this page", if line.changed.is_some() { "changed" } else { "wrote" }), "page"),
                "answer" => (line.question.clone().filter(|question| !question.trim().is_empty()).unwrap_or_else(|| "answered a question".into()), "check"),
                "work" => (line.doing.clone().filter(|text| !text.trim().is_empty()).unwrap_or_else(|| "work moved on".into()), "agents"),
                "folder" => (format!("{} pages came in from a folder", line.pages.unwrap_or(0)), "folder"),
                _ => ("changed".into(), "page"),
            };
            let page_id = reference.map(|page| page.key.clone());
            if let Some(page) = reference {
                // A news line names the version it is about. Remember it even when
                // the page is already cached (the prefetch below skips cached
                // pages), so reopening from Today serves the version the line names.
                if page.version > 0 {
                    self.page_versions.insert(page.key.clone(), page.version);
                }
                if !self.pages.contains_key(&page.key) && prefetch.iter().filter(|(key, _)| key == &page.key).count() == 0 {
                    prefetch.push((page.key.clone(), page.version));
                }
            }
            let id = match reference {
                Some(page) => format!("news-{}-{}", page.key, page.version),
                None => format!("news-{index}-{}", line.at),
            };
            news.push(News {
                id,
                title,
                summary,
                when: relative_when(if line.at.is_empty() { &line.changed_at } else { &line.at }, now),
                icon: icon.into(),
                page_id,
            });
        }
        for (key, version) in prefetch.iter().take(8) {
            let path = format!("/v1/page?key={}&version={}", encode_query(key), version);
            if let Ok(response) = self.get::<PageResponse>(&path) {
                if let Some(mut page) = map_page(&response, now) {
                    let current_version = if response.version > 0 { response.version } else { *version };
                    // A reload must not forget comments/threads already loaded for a page.
                    if let Some(cached) = self.pages.get(&page.id) {
                        page.comments = cached.comments.clone();
                        page.threads = cached.threads.clone();
                    }
                    // Versions are best effort: a failed request keeps the cached history.
                    page.history = self.fetch_history(&page.id, current_version, now);
                    self.page_versions.insert(page.id.clone(), *version);
                    self.pages.insert(page.id.clone(), page);
                }
            }
        }

        // Reloading while a page is open re-reads that page at its newest version
        // and its versions, so a new version appears on reload. Best effort: a
        // failed page or versions read keeps the cached page and its history.
        if self.app.screen == "page" {
            if let Some(open_id) = self.app.page.as_ref().map(|page| page.id.clone()) {
                let path = format!("/v1/page?key={}", encode_query(&open_id));
                if let Ok(response) = self.get::<PageResponse>(&path) {
                    let current_version = if response.version > 0 { response.version } else { self.page_versions.get(&open_id).copied().unwrap_or(0) };
                    if let Some(mut page) = map_page(&response, now) {
                        // Keep what the page already showed; the threads reload below
                        // refreshes the comment sections.
                        if let Some(cached) = self.pages.get(&page.id) {
                            page.comments = cached.comments.clone();
                            page.threads = cached.threads.clone();
                        }
                        page.history = self.fetch_history(&page.id, current_version, now);
                        if current_version > 0 {
                            self.page_versions.insert(page.id.clone(), current_version);
                        }
                        self.pages.insert(page.id.clone(), page);
                    }
                }
            }
        }

        // Reloading while a page is open must pick up new threads/comments. This
        // runs after the news prefetch (which would cache the page without them)
        // and before the open page is read from the cache below. It is
        // best-effort: a failed threads request keeps what is already shown and
        // never fails the reload or flips the connection.
        if self.app.screen == "page" && self.app.page.as_ref().is_some_and(|page| self.pages.contains_key(&page.id)) {
            if !self.reload_page_threads(now) {
                self.warn_comments();
            }
        }

        // Your day: this week's open tasks.
        let tasks: Vec<Task> = my_tasks
            .this_week
            .iter()
            .take(8)
            .map(|line| Task {
                id: line.key.clone(),
                title: if line.title.trim().is_empty() { line.key.clone() } else { line.title.trim().to_string() },
                detail: line.note.clone().filter(|text| !text.trim().is_empty()).unwrap_or_else(|| format!("Asked by {}", display_person(&line.asked_by))),
                when: relative_when(&line.changed_at, now),
                icon: "agents".into(),
                page_id: None,
            })
            .collect();

        // Keep the screen the person is on when its data is still there.
        let tab = self.app.tab.clone();
        let screen = self.app.screen.clone();
        let open_item = self.app.item.as_ref().map(|item| item.id.clone());
        // Read the open page from the cache (not the old clone) so comments
        // refreshed just above reach `app.page` too.
        let open_page = self.app.page.as_ref().and_then(|page| self.pages.get(&page.id).cloned());
        let open_task = self.app.task.as_ref().map(|task| task.key.clone());

        self.app.demo = Demo {
            workspace: if me.title.trim().is_empty() { me.workspace.clone() } else { me.title.clone() },
            person: person.clone(),
            server: self.address.clone(),
            note: "Live server · real workspace data".into(),
        };
        self.app.greeting = greeting(secs / 3_600, &person);
        self.app.date_label = day_label(days);
        self.app.selected_day_index = 0;
        let weekday = SHORT_WEEKDAYS[weekday_index(days)].to_string();
        self.app.days = vec![Day { weekday, day: day.to_string(), label: day_label(days), selected: true }];
        self.app.waiting_count = waiting.len();
        self.app.waiting = waiting;
        self.app.tasks = tasks;
        self.app.news = news;
        self.app.pages = self.pages.values().cloned().collect();
        self.app.tab = tab.clone();
        self.app.item = None;
        self.app.page = None;
        self.app.screen = root_for(&tab).to_string();
        if screen == "item" {
            if let Some(id) = open_item {
                if let Some(item) = self.app.waiting.iter().find(|item| item.id == id) {
                    self.app.item = Some(item.clone());
                    self.app.screen = "item".into();
                }
            }
        } else if screen == "page" {
            if let Some(page) = open_page {
                self.app.page = Some(page);
                self.app.screen = "page".into();
            }
        } else if screen == "search" {
            self.app.screen = "search".into();
        } else if screen == "journal" {
            self.app.screen = "journal".into();
        } else if screen == "graph" {
            self.app.screen = "graph".into();
        } else if screen == "members" {
            self.app.screen = "members".into();
        } else if screen == "trust" {
            self.app.screen = "trust".into();
        } else if screen == "tasks" {
            self.app.screen = "tasks".into();
        } else if screen == "task" {
            self.app.screen = "task".into();
        } else if screen == "edit" {
            self.app.screen = "edit".into();
        } else if screen == "devices" {
            self.app.screen = "devices".into();
        }
        self.app.stats = Stats {
            waiting: self.app.waiting.len(),
            tasks: self.app.tasks.len(),
            news: self.app.news.len(),
            pages: self.app.pages.len(),
            approved: self.app.saved_story.approved,
            refused: self.app.saved_story.refused,
            added: self.app.saved_story.added,
        };
        self.notes = notes;
        self.connection.user = Some(person);
        self.connection.workspace = Some(if me.title.trim().is_empty() { me.workspace } else { me.title });
        self.connection.role = Some(me.role);
        self.connection.upto = today.upto;
        self.connection.last_sync = Some(clock_label(days, secs));
        // Tasks are the live route whose refresh re-reads the server: the board on
        // "tasks", the open detail on "task". A failed read keeps the old state and
        // goes through the usual refresh error path; names are best effort.
        let me_name = self.connection.user.clone().unwrap_or_default();
        if screen == "tasks" {
            let response = self.get::<TasksResponse>("/v1/tasks")?;
            let keys = task_board_name_keys(&response.lines);
            let names = self.task_names(&keys);
            self.app.task_board = Some(map_task_board(response, &names, &me_name));
            self.app.task = None;
            self.app.edit = None;
            self.app.devices = None;
        } else if screen == "task" {
            if let Some(key) = open_task {
                let response = self.get::<TaskStoryResponse>(&format!("/v1/task?task={}", encode_query(&key)))?;
                let keys = task_detail_name_keys(&response.line, &response.task);
                let names = self.task_names(&keys);
                self.app.task = Some(map_task_detail(response, &names, &me_name, now));
            }
        }
        if screen == "devices" {
            let response = self.get::<KeysResponse>("/v1/keys")?;
            self.app.devices = Some(map_devices(response, now));
        }
        self.started = true;
        Ok(())
    }

    fn cache_page(&mut self, page: &PageResponse, now: i64) {
        if let Some(mapped) = map_page(page, now) {
            self.pages.insert(mapped.id.clone(), mapped);
            self.app.pages = self.pages.values().cloned().collect();
            self.app.stats.pages = self.app.pages.len();
        }
    }

    /// Reads names for task keys in ONE best-effort `POST /v1/ask/names` call.
    /// A failed request returns no names; callers fall back to raw keys/last segments.
    fn task_names(&self, keys: &[String]) -> BTreeMap<String, String> {
        if keys.is_empty() { return BTreeMap::new(); }
        match self.tell::<NamesResponse>("/v1/ask/names", &json!({ "keys": keys })) {
            Ok(response) => response.names,
            Err(_) => BTreeMap::new(),
        }
    }

    /// Reads one page's versions, newest first, for the Versions panel. This is
    /// best effort: a failed request returns the history already cached for the
    /// page (or empty), never an error, so a page still opens and the
    /// connection stays as it was.
    fn fetch_history(&self, key: &str, current_version: u64, now: i64) -> Vec<PageVersion> {
        let path = format!("/v1/page/versions?key={}", encode_query(key));
        match self.get::<VersionsResponse>(&path) {
            Ok(response) => response
                .versions
                .into_iter()
                .map(|entry| {
                    let name = author_name(entry.by.as_ref());
                    let by = match &entry.by {
                        None | Some(Value::Null) => String::new(),
                        _ if name == "someone" => String::new(),
                        _ => display_person(&name),
                    };
                    PageVersion {
                        version: entry.version,
                        from: entry.from.unwrap_or(entry.version),
                        by,
                        when: relative_when(&entry.at, now),
                        current: entry.version == current_version,
                        folder: entry.folder.unwrap_or_default(),
                    }
                })
                .collect(),
            Err(_) => self.pages.get(key).map(|page| page.history.clone()).unwrap_or_default(),
        }
    }

    /// Reads the open then the resolved threads of one page. It returns the flat
    /// comments (every non-empty said line: open threads first, then resolved,
    /// each in order), the grouped threads in the same order, and whether both
    /// requests succeeded.
    ///
    /// A thread's when is the first said line's relative time, or empty when it
    /// has none. A said line with empty text is skipped. A failed request is not
    /// an error for the page: what did load is returned and false asks the
    /// caller to warn without going offline.
    fn fetch_threads(&self, page_key: &str, now: i64) -> (Vec<Comment>, Vec<Thread>, bool) {
        let open_path = format!("/v1/page/threads?page={}", encode_query(page_key));
        let resolved_path = format!("/v1/page/threads?page={}&resolved=true", encode_query(page_key));
        let mut comments = Vec::new();
        let mut threads = Vec::new();
        let mut complete = true;
        for (path, resolved) in [(open_path, false), (resolved_path, true)] {
            match self.get::<ThreadsResponse>(&path) {
                Ok(response) => {
                    for page_thread in response.threads {
                        let when = page_thread.said.first().map(|said| relative_when(&said.at, now)).unwrap_or_default();
                        let mut said_comments = Vec::new();
                        for said in page_thread.said {
                            let text = said.text.trim();
                            if text.is_empty() {
                                continue;
                            }
                            let comment = Comment {
                                by: display_person(&said.by),
                                when: relative_when(&said.at, now),
                                text: text.to_string(),
                            };
                            comments.push(comment.clone());
                            said_comments.push(comment);
                        }
                        threads.push(Thread {
                            id: page_thread.thread,
                            when,
                            resolved,
                            may_resolve: page_thread.may_resolve,
                            said: said_comments,
                        });
                    }
                }
                Err(_) => complete = false,
            }
        }
        (comments, threads, complete)
    }

    /// Writes one page's flat comments and grouped threads into the cache,
    /// app.pages and the open app.page when it is that page.
    fn store_page_threads(&mut self, page_id: &str, comments: Vec<Comment>, threads: Vec<Thread>) {
        let Some(cached) = self.pages.get_mut(page_id) else { return; };
        cached.comments = comments;
        cached.threads = threads;
        let updated = cached.clone();
        self.app.pages = self.pages.values().cloned().collect();
        if self.app.page.as_ref().is_some_and(|page| page.id == page_id) {
            self.app.page = Some(updated);
        }
    }

    /// Re-reads the open page's threads and stores them. Returns whether both
    /// thread requests succeeded; on failure the cached page, app.pages and
    /// app.page are left as they were.
    fn reload_page_threads(&mut self, now: i64) -> bool {
        let Some(page_id) = self.app.page.as_ref().map(|page| page.id.clone()) else { return false; };
        let (comments, threads, complete) = self.fetch_threads(&page_id, now);
        if complete {
            self.store_page_threads(&page_id, comments, threads);
        }
        complete
    }

    /// Posts one page-thread action and then re-reads the open page's threads.
    /// A write the server refuses keeps the page data (when the threads resync
    /// works), keeps the connection as it was and warns with the server's words;
    /// if the resync itself fails, the action error is recorded on connection.
    fn thread_action(&mut self, path: &str, body: Value, ok_word: &str, error_lead: &str) {
        match self.tell::<Value>(path, &body) {
            Ok(_) => {
                let _ = self.reload_page_threads(now_secs());
                self.set_toast("ok", ok_word);
            }
            Err(error) => {
                let resynced = self.reload_page_threads(now_secs());
                if !resynced {
                    self.fail(error.clone());
                }
                self.set_toast("warn", format!("{error_lead}: {}", short(&error.message, 140)));
            }
        }
    }

    /// Says comments could not load without replacing a toast that already
    /// says something more important.
    fn warn_comments(&mut self) {
        if self.app.toast.is_none() {
            self.set_toast("warn", "Comments couldn't load.");
        }
    }

    fn close_to_root(&mut self) {
        self.app.screen = root_for(&self.app.tab).into();
        self.app.item = None;
        self.app.page = None;
        self.app.search = None;
        self.page_from_search = false;
        self.app.journal = None;
        self.page_from_journal = false;
        self.app.graph = None;
        self.page_from_graph = false;
        self.app.members = None;
        self.app.trust = None;
        self.app.task_board = None;
        self.app.task = None;
        self.app.edit = None;
        self.app.devices = None;
        self.app.toast = None;
    }

    fn set_toast(&mut self, kind: &str, text: impl Into<String>) {
        self.app.toast = Some(Toast { text: text.into(), kind: kind.into() });
    }

    fn open_item(&mut self, id: &str) {
        let Some(note) = self.notes.get(id).cloned() else {
            self.set_toast("info", "That item was already handled.");
            return;
        };
        let Some(list_item) = self.app.waiting.iter().find(|item| item.id == id).cloned() else {
            self.set_toast("info", "That item was already handled.");
            return;
        };
        let path = format!("/v1/today/one?key={}", encode_query(&note.key));
        let detail = match self.get::<WaitingDetail>(&path) {
            Ok(detail) => detail,
            Err(error) => {
                let message = format!("Couldn't open this item: {}", short(&error.message, 120));
                self.fail(error);
                self.set_toast("warn", message);
                return;
            }
        };
        let now = now_secs();
        let page = self
            .get::<PageResponse>(&format!("/v1/page?key={}&version={}", encode_query(&note.key), note.version))
            .ok();
        let mapped_page = page.as_ref().and_then(|response| map_page(response, now));
        let title = if detail.title.trim().is_empty() { list_item.title.clone() } else { detail.title.trim().to_string() };
        let by = detail.by.as_deref().map(display_person).unwrap_or_else(|| list_item.by.clone());
        let mut prose: Vec<String> = detail
            .changes
            .iter()
            .map(|change| match (&change.property, &change.called) {
                (Some(property), called) => {
                    let name = called.clone().filter(|text| !text.trim().is_empty()).unwrap_or_else(|| property.clone());
                    let before = change.before.clone().unwrap_or_else(|| "nothing".into());
                    let after = change.after.clone().unwrap_or_else(|| "gone".into());
                    format!("{name}: {before} → {after}")
                }
                (None, _) => {
                    let before = short(change.before.as_deref().unwrap_or(""), 90);
                    let after = short(change.after.as_deref().unwrap_or(""), 90);
                    match (before.is_empty(), after.is_empty()) {
                        (false, false) => format!("Text: “{before}” → “{after}”"),
                        (false, true) => format!("Text removed: “{before}”"),
                        (true, false) => format!("Text added: “{after}”"),
                        (true, true) => "Text changed.".into(),
                    }
                }
            })
            .collect();
        if detail.more > 0 {
            prose.push(format!("…and {} more changes.", detail.more));
        }
        if let Some(mapped) = &mapped_page {
            if prose.is_empty() {
                prose = mapped.body.clone();
            }
        }
        if prose.is_empty() {
            prose.push("This version waits for your yes.".into());
        }
        let mut properties: Vec<Property> = Vec::new();
        let version_text = match detail.before {
            Some(before) => format!("v{} (now v{before})", detail.version),
            None => format!("v{} (new)", detail.version),
        };
        properties.push(Property { name: "Version".into(), value: version_text });
        if !detail.at.is_empty() {
            properties.push(Property { name: "Waiting since".into(), value: relative_when(&detail.at, now) });
        }
        if detail.reaches_total > 0 {
            properties.push(Property { name: "Pages that rest on an older version".into(), value: detail.reaches_total.to_string() });
        }
        if let Some(folder) = &detail.folder {
            properties.push(Property { name: "From folder".into(), value: folder.clone() });
        }
        if let Some(task) = &detail.task {
            properties.push(Property { name: "Task".into(), value: task.clone() });
        }
        // The page's own properties stand beside the version, so a yes is made with them in view.
        if let Some(mapped) = &mapped_page {
            for property in &mapped.properties {
                if property.value.is_empty() || properties.iter().any(|one| one.name == property.name) { continue; }
                properties.push(property.clone());
            }
        }
        let summary = match (detail.reason.as_deref(), detail.why.as_deref()) {
            (Some(reason), Some(why)) if !reason.trim().is_empty() && !why.trim().is_empty() && reason.trim() != why.trim() => {
                format!("{} {}", reason.trim(), why.trim())
            }
            (Some(reason), _) if !reason.trim().is_empty() => reason.trim().to_string(),
            (_, Some(why)) if !why.trim().is_empty() => why.trim().to_string(),
            _ => list_item.summary.clone(),
        };
        let kind = if !detail.kind.is_empty() {
            detail.kind.clone()
        } else if list_item.kind.is_empty() {
            "page".to_string()
        } else {
            list_item.kind.clone()
        };
        if let Some(page) = &page {
            self.cache_page(page, now);
        }
        if let Some(note) = self.notes.get_mut(id) {
            note.shown = detail.shown.clone();
            if !detail.key.is_empty() { note.key = detail.key.clone(); }
            if detail.version > 0 { note.version = detail.version; }
        }
        self.app.item = Some(Item {
            id: id.to_string(),
            kind: kind.clone(),
            icon: icon_for_kind(&kind).into(),
            title,
            summary,
            by,
            when: relative_when(if detail.at.is_empty() { &list_item.when } else { &detail.at }, now),
            status: "waits".into(),
            body: prose,
            properties,
        });
        self.app.page = None;
        self.app.task_board = None;
        self.app.task = None;
        self.app.edit = None;
        self.app.devices = None;
        self.app.screen = "item".into();
        self.page_from_search = false;
        self.page_from_journal = false;
        self.page_from_graph = false;
        self.app.toast = None;
    }

    fn open_page(&mut self, id: &str) {
        let from_search = self.app.screen == "search";
        let from_journal = self.app.screen == "journal";
        let from_graph = self.app.screen == "graph";
        self.page_from_search = false;
        self.page_from_journal = false;
        self.page_from_graph = false;
        // Search, Journal and Graph name no version, so they open the newest
        // version and remember it. Today's news and other entry points keep the
        // remembered version, which the news line names.
        let from_list = from_search || from_journal || from_graph;
        let remembered = self.page_versions.get(id).copied();
        let version = if from_list { None } else { remembered };
        let path = match version {
            Some(version) => format!("/v1/page?key={}&version={}", encode_query(id), version),
            None => format!("/v1/page?key={}", encode_query(id)),
        };
        match self.get::<PageResponse>(&path) {
            Ok(response) => {
                let now = now_secs();
                let current_version = if response.version > 0 { response.version } else { version.or(remembered).unwrap_or(0) };
                if let Some(mut page) = map_page(&response, now) {
                    // Remember the version this page was opened at, so a new
                    // thread can send it as saw.
                    if response.version > 0 {
                        self.page_versions.insert(page.id.clone(), response.version);
                    }
                    // Comments and thread groups come from the page's threads;
                    // a threads failure never stops the page from opening.
                    let (comments, threads, complete) = self.fetch_threads(&page.id, now);
                    page.comments = comments;
                    page.threads = threads;
                    // Versions are best effort too: a failure leaves the history
                    // empty (or as cached) and never stops the page opening.
                    page.history = self.fetch_history(&page.id, current_version, now);
                    self.pages.insert(page.id.clone(), page.clone());
                    self.app.pages = self.pages.values().cloned().collect();
                    self.app.stats.pages = self.app.pages.len();
                    self.app.page = Some(page);
                    self.app.item = None;
                    self.app.task_board = None;
                    self.app.task = None;
                    self.app.edit = None;
                    self.app.devices = None;
                    self.app.screen = "page".into();
                    self.page_from_search = from_search;
                    self.page_from_journal = from_journal;
                    self.page_from_graph = from_graph;
                    self.app.toast = None;
                    if !complete {
                        self.warn_comments();
                    }
                } else {
                    self.set_toast("warn", "That page has no readable text.");
                }
            }
            Err(error) => {
                let message = format!("Couldn't open the page: {}", short(&error.message, 120));
                self.fail(error);
                self.set_toast("warn", message);
            }
        }
    }

    /// Tries to load again after a failed change, to tell "somebody else already
    /// handled it" from "the server is still unreachable". Returns whether the
    /// item is gone from the waiting list now.
    fn resync(&mut self, id: &str) -> bool {
        let toast = self.app.toast.take();
        let saved = match self.load() {
            Ok(()) => {
                self.connection.status = "ready".into();
                self.connection.error = None;
                self.connection.retryable = false;
                true
            }
            Err(error) => {
                self.fail(error);
                false
            }
        };
        self.app.toast = toast;
        saved && !self.notes.contains_key(id)
    }

    fn decide(&mut self, id: &str, approve: bool) {
        self.decide_with_reason(id, approve, None)
    }

    /// Approves, or refuses with the words the server needs: a no must say what
    /// is wrong, so that whoever made the version can fix it. The server owns
    /// that rule; the shell asks for the reason before it sends a no.
    fn decide_with_reason(&mut self, id: &str, approve: bool, reason: Option<&str>) {
        let Some(note) = self.notes.get(id).cloned() else {
            self.set_toast("info", "That item was already handled.");
            return;
        };
        let action = if approve { "approve" } else { "refuse" };
        let title = self
            .app
            .item
            .as_ref()
            .filter(|item| item.id == id)
            .map(|item| item.title.clone())
            .or_else(|| self.app.waiting.iter().find(|item| item.id == id).map(|item| item.title.clone()))
            .unwrap_or_else(|| note.key.clone());
        let mut body = json!({ "key": note.key, "saw": note.version, "act": action });
        if let Some(shown) = &note.shown {
            body["shown"] = json!(shown);
        }
        if let Some(reason) = reason {
            body["text"] = json!(reason);
        }
        match self.tell::<Value>("/v1/do/page.decide", &body) {
            Ok(_) => {
                if approve { self.app.saved_story.approved += 1; } else { self.app.saved_story.refused += 1; }
                let (kind, word) = if approve { ("ok", "Approved") } else { ("warn", "Refused") };
                self.app.screen = root_for(&self.app.tab).into();
                self.app.item = None;
                self.app.page = None;
                self.app.toast = None;
                self.refresh();
                self.set_toast(kind, format!("{word} “{title}”"));
            }
            Err(error) => {
                let handled = self.resync(id);
                if handled {
                    self.app.screen = root_for(&self.app.tab).into();
                    self.app.item = None;
                    self.set_toast("info", "That item was already handled.");
                } else {
                    self.fail(error.clone());
                    self.set_toast("warn", format!("Couldn't {action} this item: {}", short(&error.message, 140)));
                }
            }
        }
    }

    fn later(&mut self, id: &str) {
        let Some(note) = self.notes.get(id).cloned() else {
            self.set_toast("info", "That item was already handled.");
            return;
        };
        let body = json!({ "key": note.key, "version": note.version, "offset": self.offset_minutes });
        match self.tell::<Value>("/v1/do/today.later", &body) {
            Ok(_) => {
                self.app.screen = root_for(&self.app.tab).into();
                self.app.item = None;
                self.refresh();
                self.set_toast("info", "Kept for later");
            }
            Err(error) => {
                let handled = self.resync(id);
                if handled {
                    self.set_toast("info", "That item was already handled.");
                } else {
                    self.fail(error.clone());
                    self.set_toast("warn", format!("Couldn't keep this for later: {}", short(&error.message, 140)));
                }
            }
        }
    }

    /// Opens the editor on the open page: fresh raw page read (no remembered
    /// version), raw stored Markdown + title + version. No-op unless ready, on a
    /// page with a page present and not already editing. On failure the page
    /// stays as it was and the connection records the error.
    fn edit_page(&mut self) {
        if self.connection.status != "ready" || self.app.screen != "page" {
            return;
        }
        let Some(page) = self.app.page.clone() else { return; };
        let path = format!("/v1/page?key={}", encode_query(&page.id));
        match self.get::<PageResponse>(&path) {
            Ok(response) => {
                let Some(mapped) = map_page(&response, now_secs()) else {
                    self.set_toast("warn", "That page has no readable text.");
                    return;
                };
                let text = response.text.as_ref();
                let title = text
                    .and_then(|text| text.title.as_deref())
                    .map(str::trim)
                    .filter(|title| !title.is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| mapped.title.clone());
                let body = text.and_then(|text| text.markdown.clone()).unwrap_or_default();
                let version = if response.version > 0 { response.version } else { text.map(|text| text.version).unwrap_or(0) };
                self.app.edit = Some(PageEdit { key: page.id.clone(), title, body, version });
                self.app.screen = "edit".into();
                self.app.item = None;
                self.app.toast = None;
            }
            Err(error) => {
                let message = format!("Couldn't open the editor: {}", short(&error.message, 120));
                self.fail(error);
                self.set_toast("warn", message);
            }
        }
    }

    /// Leaves the editor for the cached page without a server call.
    fn cancel_edit(&mut self) {
        if self.app.screen != "edit" { return; }
        self.app.screen = "page".into();
        self.app.edit = None;
        self.app.devices = None;
        self.app.item = None;
        self.app.toast = None;
    }

    /// Saves the editor's title + whole Markdown with the version read when the
    /// editor opened. A `both` conflict and any other failure keep the editor and
    /// its edit state as they were and never flip the connection; success reloads
    /// the page like save_page and ends on the page.
    fn save_edit(&mut self, title: &str, body: &str) {
        if self.connection.status != "ready" || self.app.screen != "edit" { return; }
        let Some(edit) = self.app.edit.clone() else { return; };
        let title = title.trim();
        if title.is_empty() {
            self.set_toast("warn", "A page needs a title.");
            return;
        }
        let saved = match self.tell::<Saved>("/v1/do/page.save", &json!({ "key": edit.key, "saw": edit.version, "title": title, "text": body })) {
            Ok(saved) => saved,
            Err(error) => {
                if error.code.as_deref() == Some("both") {
                    self.set_toast("warn", "Someone else changed this page while you were editing. Nothing was saved.");
                } else {
                    self.set_toast("warn", format!("Couldn't save the page: {}", short(&error.message, 140)));
                }
                return;
            }
        };
        let key = if saved.key.trim().is_empty() { edit.key.clone() } else { saved.key.clone() };
        let new_version = if saved.version > 0 { saved.version } else { edit.version };
        // The page now exists at the new version; later reads and saw use it.
        self.page_versions.insert(key.clone(), new_version);
        let response = self.get::<PageResponse>(&format!("/v1/page?key={}&version={}", encode_query(&key), new_version)).ok();
        let page = response.as_ref().and_then(|response| map_page(response, now_secs()));
        let joined = saved.joined;
        let toast = if joined { format!("Saved “{title}” — both changes are kept.") } else { format!("Saved “{title}”") };
        // The edit ends before any refresh so refresh treats this as the page (a
        // draft is never refreshed, and a failed reload still ends on the page).
        self.app.edit = None;
        self.app.devices = None;
        self.app.screen = "page".into();
        self.app.item = None;
        self.app.toast = None;
        self.page_from_search = false;
        self.page_from_journal = false;
        self.page_from_graph = false;
        if let Some(mut page) = page {
            self.refresh();
            // Keep any comments/threads the refresh loaded for this page instead
            // of replacing them with the freshly mapped page's empty lists.
            if let Some(cached) = self.pages.get(&page.id) {
                page.comments = cached.comments.clone();
                page.threads = cached.threads.clone();
            }
            page.history = self.fetch_history(&page.id, new_version, now_secs());
            self.page_versions.insert(page.id.clone(), new_version);
            self.pages.insert(page.id.clone(), page.clone());
            self.app.pages = self.pages.values().cloned().collect();
            self.app.stats.pages = self.app.pages.len();
            self.app.page = Some(page);
            self.app.screen = "page".into();
            self.app.item = None;
            self.app.edit = None;
            self.app.devices = None;
        }
        self.set_toast("ok", toast);
    }

    /// Opens the Devices list from live Settings: only in a ready workspace on
    /// the Settings screen. Fetches /v1/keys, maps it, clears every other route and
    /// keeps the tab. A failure keeps the screen and goes through the openTrust path.
    fn open_devices(&mut self) {
        if self.connection.status != "ready" || (self.app.screen != "settings" && self.app.screen != "devices") { return; }
        match self.get::<KeysResponse>("/v1/keys") {
            Ok(response) => {
                let devices = map_devices(response, now_secs());
                self.app.screen = "devices".into();
                self.app.item = None;
                self.app.page = None;
                self.app.toast = None;
                self.app.search = None;
                self.app.journal = None;
                self.app.graph = None;
                self.app.members = None;
                self.app.trust = None;
                self.app.task_board = None;
                self.app.task = None;
                self.app.edit = None;
                self.page_from_search = false;
                self.page_from_journal = false;
                self.page_from_graph = false;
                self.app.devices = Some(devices);
            }
            Err(error) => {
                let message = format!("Couldn't open devices: {}", short(&error.message, 120));
                self.fail(error);
                self.set_toast("warn", message);
            }
        }
    }

    /// Ends one key from the Devices list. Ending this session's own key signs out
    /// exactly like signOut; ending another key reloads the list (the ended key stays
    /// listed, inactive) and toasts "Ended "<name>"". Failures keep the list and warn
    /// through fail(error); a signedOut failure clears the workspace as everywhere.
    fn end_key(&mut self, id: &str) {
        if self.connection.status != "ready" || self.app.screen != "devices" { return; }
        let Some(devices) = self.app.devices.clone() else { return; };
        let id = id.trim();
        if id.is_empty() { return; }
        let name = devices.keys.iter().find(|key| key.id == id).map(|key| key.name.clone()).unwrap_or_else(|| id.to_string());
        let mine = id == devices.yours;
        match self.tell::<Value>("/v1/do/key.end", &json!({ "id": id })) {
            Ok(_) => {
                if mine {
                    // Ending the key this session uses ends the session exactly like
                    // SignOut; the shell clears its stored key on signedOut.
                    self.sign_out();
                    self.set_toast("ok", "Ended this device's key.");
                } else {
                    // Reload the list: the ended key stays listed, now ended/inactive.
                    match self.get::<KeysResponse>("/v1/keys") {
                        Ok(response) => {
                            let devices = map_devices(response, now_secs());
                            self.app.devices = Some(devices);
                            self.app.screen = "devices".into();
                            self.app.item = None;
                            self.app.page = None;
                            self.app.toast = None;
                            self.set_toast("ok", format!("Ended “{name}”"));
                        }
                        Err(error) => {
                            let message = format!("Couldn't end that key: {}", short(&error.message, 120));
                            self.fail(error);
                            self.set_toast("warn", message);
                        }
                    }
                }
            }
            Err(error) => {
                let message = format!("Couldn't end that key: {}", short(&error.message, 120));
                self.fail(error);
                self.set_toast("warn", message);
            }
        }
    }

    fn save_page(&mut self, title: &str, body: &str) {
        let title = title.trim();
        if title.is_empty() {
            self.set_toast("warn", "A page needs a title.");
            return;
        }
        // The title travels as its own field; the Markdown holds only the body.
        let mut markdown = String::new();
        for line in body.lines().map(str::trim).filter(|line| !line.is_empty()) {
            markdown.push_str(line);
            markdown.push_str("\n\n");
        }
        let slug = slugify(title);
        let mut saved: Option<Saved> = None;
        let mut last_error: Option<LiveError> = None;
        for attempt in 1..=6 {
            let key = if attempt == 1 { format!("notes/{slug}") } else { format!("notes/{slug}-{attempt}") };
            match self.tell::<Saved>("/v1/do/page.save", &json!({ "key": key, "title": title, "text": markdown })) {
                Ok(done) => {
                    saved = Some(done);
                    break;
                }
                Err(error) if error.code.as_deref() == Some("exists") => {
                    last_error = Some(error);
                    continue;
                }
                Err(error) => {
                    last_error = Some(error);
                    break;
                }
            }
        }
        let Some(saved) = saved else {
            let error = last_error.unwrap_or_else(|| LiveError::config("the server refused the page", "refused"));
            self.fail(error.clone());
            self.set_toast("warn", format!("Couldn't save the page: {}", short(&error.message, 140)));
            return;
        };
        self.app.saved_story.added += 1;
        self.app.tab = "today".into();
        self.app.toast = None;
        let response = self
            .get::<PageResponse>(&format!("/v1/page?key={}&version={}", encode_query(&saved.key), saved.version))
            .ok();
        let page = response.as_ref().and_then(|response| map_page(response, now_secs()));
        let page_version = response.as_ref().map(|response| if response.version > 0 { response.version } else { saved.version }).unwrap_or(saved.version);
        if let Some(page) = page.as_ref() {
            self.page_versions.insert(page.id.clone(), page_version);
        }
        self.refresh();
        if let Some(mut page) = page {
            // Keep any comments/threads the refresh loaded for this page instead
            // of replacing them with the freshly mapped page's empty lists.
            if let Some(cached) = self.pages.get(&page.id) {
                page.comments = cached.comments.clone();
                page.threads = cached.threads.clone();
            }
            // A new page's versions are best effort too (empty when the read fails).
            page.history = self.fetch_history(&page.id, page_version, now_secs());
            self.pages.insert(page.id.clone(), page.clone());
            self.app.pages = self.pages.values().cloned().collect();
            self.app.stats.pages = self.app.pages.len();
            self.app.page = Some(page);
            self.app.task_board = None;
            self.app.task = None;
            self.app.edit = None;
            self.app.devices = None;
            self.app.item = None;
            self.app.tab = "today".into();
            self.app.screen = "page".into();
            self.page_from_search = false;
            self.page_from_journal = false;
            self.page_from_graph = false;
        }
        self.set_toast("ok", format!("Saved “{title}”"));
    }

    fn reset(&mut self) {
        let from_route = self.app.screen == "search"
            || self.app.screen == "journal"
            || self.app.screen == "graph"
            || self.app.screen == "members"
            || self.app.screen == "trust"
            || self.app.screen == "tasks"
            || self.app.screen == "task"
            || self.app.screen == "edit"
            || self.app.screen == "devices"
            || self.page_from_search
            || self.page_from_journal
            || self.page_from_graph;
        self.app.search = None;
        self.app.journal = None;
        self.app.graph = None;
        self.app.members = None;
        self.app.trust = None;
        self.app.task_board = None;
        self.app.task = None;
        self.app.edit = None;
        self.app.devices = None;
        self.page_from_search = false;
        self.page_from_journal = false;
        self.page_from_graph = false;
        if from_route {
            self.app.screen = root_for(&self.app.tab).into();
            self.app.item = None;
            self.app.page = None;
        }
        self.refresh();
        if self.connection.status == "ready" {
            self.set_toast("info", "Reloaded from the server.");
        } else if let Some(error) = &self.connection.error {
            let message = format!("Couldn't reload: {}", short(&error.message, 120));
            self.set_toast("warn", message);
        }
    }

    fn sign_out(&mut self) {
        if let Ok(client) = Client::without_key(&self.address) { self.client = client; }
        self.notes.clear();
        self.pages.clear();
        self.page_versions.clear();
        let offset = self.offset_minutes;
        self.app = initial_state(offset);
        self.page_from_search = false;
        self.page_from_journal = false;
        self.page_from_graph = false;
        self.me_name.clear();
        self.started = false;
        self.connection = Connection {
            mode: "live".into(),
            status: "signedOut".into(),
            address: self.address.clone(),
            user: None,
            workspace: None,
            role: None,
            pending: false,
            error: None,
            retryable: false,
            upto: 0,
            last_sync: None,
        };
    }

    /// Applies one of the 12 shared events. Network calls are made here, in the
    /// core, so a shell never builds a URL or handles a key.
    pub fn dispatch(&mut self, event: &Event) {
        match event {
            Event::Tab { tab } => {
                self.app.tab = root_for(tab).into();
                self.close_to_root();
            }
            Event::SelectDay { index } => {
                if *index != self.app.selected_day_index && *index < self.app.days.len() {
                    self.set_toast("info", "Only today is loaded in this live slice.");
                }
            }
            Event::OpenItem { id } => self.open_item(id),
            Event::OpenPage { id } => self.open_page(id),
            Event::Back => {
                if self.app.screen == "edit" {
                    // Back leaves the editor like cancelEdit: the cached page stays,
                    // and no server call is made.
                    self.cancel_edit();
                } else if self.app.screen == "devices" {
                    // Devices is a Settings sub-screen: Back returns to Settings
                    // without closing to Today or refetching.
                    self.app.screen = "settings".into();
                    self.app.devices = None;
                    self.app.item = None;
                    self.app.page = None;
                    self.app.toast = None;
                } else if self.app.screen == "page" && self.page_from_search {
                    // A page opened from Search goes back to the same results,
                    // without asking the server again.
                    self.app.screen = "search".into();
                    self.app.item = None;
                    self.app.page = None;
                    self.app.toast = None;
                    self.page_from_search = false;
                } else if self.app.screen == "page" && self.page_from_journal {
                    // A page opened from the Journal goes back to the same rows,
                    // without asking the server again.
                    self.app.screen = "journal".into();
                    self.app.item = None;
                    self.app.page = None;
                    self.app.toast = None;
                    self.page_from_journal = false;
                } else if self.app.screen == "page" && self.page_from_graph {
                    // A page opened from the Graph goes back to the same graph,
                    // without asking the server again.
                    self.app.screen = "graph".into();
                    self.app.item = None;
                    self.app.page = None;
                    self.app.toast = None;
                    self.page_from_graph = false;
                } else if self.app.screen == "task" {
                    // Back from a task detail returns to the board it came from,
                    // without asking the server again.
                    self.app.screen = "tasks".into();
                    self.app.task = None;
                    self.app.edit = None;
                    self.app.devices = None;
                    self.app.item = None;
                    self.app.page = None;
                    self.app.toast = None;
                } else if self.app.screen == "item" || self.app.screen == "page" || self.app.screen == "search" || self.app.screen == "journal" || self.app.screen == "graph" || self.app.screen == "members" || self.app.screen == "trust" || self.app.screen == "tasks" {
                    self.close_to_root();
                }
            }
            Event::Approve { id } => self.decide(id, true),
            Event::Refuse { id } => self.decide(id, false),
            Event::Later { id } => self.later(id),
            Event::SavePage { title, body } => self.save_page(title, body),
            Event::ClearToast => self.app.toast = None,
            Event::Reset => self.reset(),
            Event::SignOut => self.sign_out(),
        }
    }

    /// Refuses a waiting version with the words the server needs. The shell
    /// asks "What is wrong?" before a no; this is the live path for it.
    pub fn refuse_with_reason(&mut self, id: &str, reason: &str) {
        self.decide_with_reason(id, false, Some(reason));
    }

    /// Dispatches an event JSON string. Besides the 12 shared events it accepts
    /// `{"type":"refresh"}` (or `retry`), which asks the server again, and
    /// `{"type":"refuse","id":"...","reason":"..."}` for a no that says why.
    pub fn dispatch_json(&mut self, event_json: &str) -> String {
        if let Ok(value) = serde_json::from_str::<Value>(event_json) {
            match value.get("type").and_then(Value::as_str) {
                Some("refresh") | Some("retry") => {
                    self.refresh();
                    return self.state_json();
                }
                // A no must say what is wrong. The shared Event carries no words,
                // so live mode reads `reason` here and sends it as the decision text.
                Some("refuse") if value.get("reason").is_some() => {
                    if let Some(id) = value.get("id").and_then(Value::as_str) {
                        let reason = value.get("reason").and_then(Value::as_str).unwrap_or("");
                        self.decide_with_reason(id, false, Some(reason));
                        return self.state_json();
                    }
                }
                // Page-thread writes: post to the server, then reload the open
                // page's threads. These never change screen, tab or selection.
                Some("pageComment") => {
                    let Some(page_id) = self.app.page.as_ref().map(|page| page.id.clone()) else {
                        return self.state_json();
                    };
                    let text = value.get("text").and_then(Value::as_str).unwrap_or("");
                    if text.trim().is_empty() {
                        self.set_toast("warn", "Write something first.");
                    } else {
                        let saw = self.page_versions.get(&page_id).copied().unwrap_or(0);
                        self.thread_action("/v1/do/thread.begin", json!({ "key": page_id, "saw": saw, "text": text }), "Commented", "Couldn't add the comment");
                    }
                    return self.state_json();
                }
                Some("threadReply") => {
                    if self.app.page.is_none() {
                        return self.state_json();
                    }
                    let thread = value.get("thread").and_then(Value::as_str).unwrap_or("");
                    let text = value.get("text").and_then(Value::as_str).unwrap_or("");
                    if text.trim().is_empty() {
                        self.set_toast("warn", "Write something first.");
                    } else if !thread.is_empty() {
                        self.thread_action("/v1/do/thread.reply", json!({ "thread": thread, "text": text }), "Replied", "Couldn't reply");
                    }
                    return self.state_json();
                }
                Some("threadResolve") => {
                    if self.app.page.is_some() {
                        if let Some(thread) = value.get("thread").and_then(Value::as_str).filter(|thread| !thread.is_empty()) {
                            self.thread_action("/v1/do/thread.resolve", json!({ "thread": thread }), "Resolved", "Couldn't resolve");
                        }
                    }
                    return self.state_json();
                }
                Some("threadReopen") => {
                    if self.app.page.is_some() {
                        if let Some(thread) = value.get("thread").and_then(Value::as_str).filter(|thread| !thread.is_empty()) {
                            self.thread_action("/v1/do/thread.open_again", json!({ "thread": thread }), "Opened again", "Couldn't open it again");
                        }
                    }
                    return self.state_json();
                }
                // Search: openSearch shows an empty search only in a ready
                // workspace; find asks the server only while on the search screen.
                Some("openSearch") => {
                    if self.connection.status == "ready" {
                        self.app.screen = "search".into();
                        self.app.search = Some(Search { query: String::new(), results: Vec::new(), total: 0, complete: true });
                        self.app.item = None;
                        self.app.page = None;
                        self.app.toast = None;
                        self.page_from_search = false;
                        self.app.journal = None;
                        self.page_from_journal = false;
                        self.app.graph = None;
                        self.page_from_graph = false;
                        self.app.members = None;
                        self.app.trust = None;
                        self.app.task_board = None;
                        self.app.task = None;
                        self.app.edit = None;
                        self.app.devices = None;
                    }
                    return self.state_json();
                }
                Some("find") => {
                    if self.app.screen != "search" {
                        return self.state_json();
                    }
                    let query = value.get("query").and_then(Value::as_str).unwrap_or("").trim().to_string();
                    if query.is_empty() {
                        match self.app.search.as_mut() {
                            Some(search) => {
                                search.query.clear();
                                search.results.clear();
                                search.total = 0;
                                search.complete = true;
                            }
                            None => {
                                self.app.search = Some(Search { query: String::new(), results: Vec::new(), total: 0, complete: true });
                            }
                        }
                        return self.state_json();
                    }
                    match self.get::<SearchResponse>(&format!("/v1/find?words={}", encode_query(&query))) {
                        Ok(response) => {
                            self.app.search = Some(map_search(response, query, now_secs()));
                            self.app.toast = None;
                        }
                        Err(error) => {
                            // Keep the previous search value; fail may move the
                            // screen to Today when the key is signed out.
                            let message = format!("Couldn't search: {}", short(&error.message, 120));
                            self.fail(error);
                            self.set_toast("warn", message);
                        }
                    }
                    return self.state_json();
                }
                // Journal: openJournal fetches the activity feed only in a ready
                // workspace. On success it replaces the Journal state; on failure
                // the screen and any previous journal stay as they were.
                Some("openJournal") => {
                    if self.connection.status == "ready" {
                        match self.get::<JournalResponse>("/v1/journal?limit=50") {
                            Ok(response) => {
                                self.app.journal = Some(map_journal(response, self.offset_minutes, &self.me_name, now_secs()));
                                self.app.screen = "journal".into();
                                self.app.item = None;
                                self.app.page = None;
                                self.app.toast = None;
                                self.app.search = None;
                                self.page_from_search = false;
                                self.page_from_journal = false;
                                self.app.graph = None;
                                self.page_from_graph = false;
                                self.app.members = None;
                                self.app.trust = None;
                                self.app.task_board = None;
                                self.app.task = None;
                                self.app.edit = None;
                                self.app.devices = None;
                            }
                            Err(error) => {
                                let message = format!("Couldn't open the journal: {}", short(&error.message, 120));
                                self.fail(error);
                                self.set_toast("warn", message);
                            }
                        }
                    }
                    return self.state_json();
                }
                // Graph: openGraph fetches the things and lines only in a ready
                // workspace. On success it replaces the Graph state; on failure
                // the screen and any previous graph stay as they were.
                Some("openGraph") => {
                    if self.connection.status == "ready" {
                        match self.get::<GraphResponse>("/v1/graph") {
                            Ok(response) => {
                                self.app.graph = Some(map_graph(response));
                                self.app.screen = "graph".into();
                                self.app.item = None;
                                self.app.page = None;
                                self.app.toast = None;
                                self.app.search = None;
                                self.app.journal = None;
                                self.app.members = None;
                                self.app.trust = None;
                                self.app.task_board = None;
                                self.app.task = None;
                                self.app.edit = None;
                                self.app.devices = None;
                                self.page_from_search = false;
                                self.page_from_journal = false;
                                self.page_from_graph = false;
                            }
                            Err(error) => {
                                let message = format!("Couldn't open the graph: {}", short(&error.message, 120));
                                self.fail(error);
                                self.set_toast("warn", message);
                            }
                        }
                    }
                    return self.state_json();
                }
                // Members: openMembers fetches the member list (required) and the
                // agent lines (best effort) only in a ready workspace. On failure
                // of the member list the screen and any previous members stay.
                Some("openMembers") => {
                    if self.connection.status == "ready" {
                        match self.get::<MembersResponse>("/v1/members") {
                            Ok(response) => {
                                // Agent lines are best effort: a failed /v1/agents
                                // still shows every member, with empty agent details.
                                let agents = self.get::<AgentsResponse>("/v1/agents").unwrap_or_default();
                                self.app.members = Some(map_members(response, agents, &self.me_name, now_secs()));
                                self.app.screen = "members".into();
                                self.app.item = None;
                                self.app.page = None;
                                self.app.toast = None;
                                self.app.search = None;
                                self.app.journal = None;
                                self.app.graph = None;
                                self.app.trust = None;
                                self.app.task_board = None;
                                self.app.task = None;
                                self.app.edit = None;
                                self.app.devices = None;
                                self.page_from_search = false;
                                self.page_from_journal = false;
                                self.page_from_graph = false;
                            }
                            Err(error) => {
                                let message = format!("Couldn't open the members: {}", short(&error.message, 120));
                                self.fail(error);
                                self.set_toast("warn", message);
                            }
                        }
                    }
                    return self.state_json();
                }
                // Trust: openTrust fetches the trust page only in a ready
                // workspace. On failure the screen and any previous trust stay.
                Some("openTrust") => {
                    if self.connection.status == "ready" {
                        match self.get::<TrustResponse>("/v1/trust") {
                            Ok(response) => {
                                self.app.trust = Some(map_trust(response, &self.me_name, now_secs()));
                                self.app.screen = "trust".into();
                                self.app.item = None;
                                self.app.page = None;
                                self.app.toast = None;
                                self.app.search = None;
                                self.app.journal = None;
                                self.app.graph = None;
                                self.app.members = None;
                                self.app.task_board = None;
                                self.app.task = None;
                                self.app.edit = None;
                                self.app.devices = None;
                                self.page_from_search = false;
                                self.page_from_journal = false;
                                self.page_from_graph = false;
                            }
                            Err(error) => {
                                let message = format!("Couldn't open the trust page: {}", short(&error.message, 120));
                                self.fail(error);
                                self.set_toast("warn", message);
                            }
                        }
                    }
                    return self.state_json();
                }
                // Tasks: openTasks fetches the first part of the task list only in
                // a ready workspace. On failure the screen and any previous board
                // stay; on success it clears every other route.
                Some("openTasks") => {
                    if self.connection.status == "ready" {
                        match self.get::<TasksResponse>("/v1/tasks") {
                            Ok(response) => {
                                let keys = task_board_name_keys(&response.lines);
                                let names = self.task_names(&keys);
                                let me = self.connection.user.clone().unwrap_or_default();
                                self.app.task_board = Some(map_task_board(response, &names, &me));
                                self.app.task = None;
                                self.app.edit = None;
                                self.app.devices = None;
                                self.app.screen = "tasks".into();
                                self.app.item = None;
                                self.app.page = None;
                                self.app.toast = None;
                                self.app.search = None;
                                self.app.journal = None;
                                self.app.graph = None;
                                self.app.members = None;
                                self.app.trust = None;
                                self.page_from_search = false;
                                self.page_from_journal = false;
                                self.page_from_graph = false;
                            }
                            Err(error) => {
                                let message = format!("Couldn't open tasks: {}", short(&error.message, 120));
                                self.fail(error);
                                self.set_toast("warn", message);
                            }
                        }
                    }
                    return self.state_json();
                }
                // Task: openTask fetches one task's story only from the task board in
                // a ready workspace and keeps the board for Back. On failure the board
                // and screen stay; a signed-out key still clears the workspace.
                Some("openTask") => {
                    if self.connection.status == "ready" && self.app.screen == "tasks" {
                        let key = value.get("task").and_then(Value::as_str).map(str::trim).filter(|key| !key.is_empty()).map(str::to_string);
                        if let Some(key) = key {
                            let path = format!("/v1/task?task={}", encode_query(&key));
                            match self.get::<TaskStoryResponse>(&path) {
                                Ok(response) => {
                                    let now = now_secs();
                                    let keys = task_detail_name_keys(&response.line, &response.task);
                                    let names = self.task_names(&keys);
                                    let me = self.connection.user.clone().unwrap_or_default();
                                    self.app.task = Some(map_task_detail(response, &names, &me, now));
                                    self.app.screen = "task".into();
                                    self.app.item = None;
                                    self.app.page = None;
                                    self.app.toast = None;
                                    self.app.devices = None;
                                }
                                Err(error) => {
                                    let message = format!("Couldn't open the task: {}", short(&error.message, 120));
                                    self.fail(error);
                                    self.set_toast("warn", message);
                                }
                            }
                        }
                    }
                    return self.state_json();
                }
                // Editor: editPage opens the raw page editor only from an open page
                // in a ready workspace; it always reads the page fresh.
                Some("editPage") => {
                    if self.connection.status == "ready" && self.app.screen == "page" {
                        self.edit_page();
                    }
                    return self.state_json();
                }
                // saveEdit trims the title and saves title + whole Markdown with the
                // version read when the editor opened. A conflict or failure keeps the
                // editor and its edit state; the connection is never flipped here.
                Some("saveEdit") => {
                    if self.connection.status == "ready" && self.app.screen == "edit" {
                        let (title, body) = match self.app.edit.as_ref() {
                            Some(edit) => (
                                value.get("title").and_then(Value::as_str).unwrap_or(&edit.title).to_string(),
                                value.get("body").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| edit.body.clone()),
                            ),
                            None => (String::new(), String::new()),
                        };
                        self.save_edit(&title, &body);
                    }
                    return self.state_json();
                }
                Some("cancelEdit") => {
                    if self.app.screen == "edit" {
                        self.cancel_edit();
                    }
                    return self.state_json();
                }
                Some("openDevices") => {
                    // From Settings it opens the list; on the Devices screen it reloads it.
                    if self.connection.status == "ready" && (self.app.screen == "settings" || self.app.screen == "devices") {
                        self.open_devices();
                    }
                    return self.state_json();
                }
                Some("endKey") => {
                    if self.connection.status == "ready" && self.app.screen == "devices" {
                        if let Some(id) = value.get("id").and_then(Value::as_str) {
                            self.end_key(id);
                        }
                    }
                    return self.state_json();
                }
                _ => {}

            }
            if let Ok(event) = serde_json::from_value::<Event>(value) {
                self.dispatch(&event);
            }
        }
        self.state_json()
    }
}

fn map_page(response: &PageResponse, now: i64) -> Option<Page> {
    let text = response.text.as_ref()?;
    let key = if response.key.is_empty() { text.key.clone() } else { response.key.clone() };
    if key.is_empty() { return None; }
    let title = text
        .title
        .clone()
        .filter(|title| !title.trim().is_empty())
        .unwrap_or_else(|| key.rsplit('/').next().unwrap_or(&key).to_string());
    let mut body = markdown_paragraphs(text.markdown.as_deref().unwrap_or(""));
    if body.first().is_some_and(|first| first.trim().eq_ignore_ascii_case(title.trim())) {
        body.remove(0);
    }
    let properties: Vec<Property> = text
        .properties
        .as_ref()
        .map(|properties| {
            properties
                .list
                .iter()
                .map(|one| Property {
                    name: one.called.clone().filter(|called| !called.trim().is_empty()).unwrap_or_else(|| one.name.clone()),
                    value: value_text(&one.held),
                })
                .collect()
        })
        .unwrap_or_default();
    let standing = response.review.as_ref().and_then(|review| review.standing.clone()).unwrap_or_default();
    let approved = match (text.waits, standing.as_str()) {
        (Some(true), _) => "Waiting for approval",
        (_, "approved") => "Approved",
        (_, "draft") => "Draft",
        _ => "Not approved",
    }
    .to_string();
    let summary = body.first().cloned().unwrap_or_default();
    Some(Page {
        id: key,
        title,
        kind: "Page".into(),
        summary,
        author: display_person(&author_name(text.by.as_ref())),
        updated: relative_when(&text.at, now),
        approved,
        properties,
        body,
        comments: Vec::new(),
        threads: Vec::new(),
        history: Vec::new(),
    })
}

/// Maps one /v1/find answer into the Search state: results in server order.
fn map_search(response: SearchResponse, query: String, now: i64) -> Search {
    let results = response
        .found
        .into_iter()
        .map(|found| {
            let title = if found.title.trim().is_empty() { found.key.clone() } else { found.title.trim().to_string() };
            let line = found.line.as_deref().map(str::trim).unwrap_or("").to_string();
            let by = found.by.as_ref().map(|by| display_person(&author_name(Some(by)))).unwrap_or_default();
            SearchResult { key: found.key, title, line, by, when: relative_when(&found.at, now) }
        })
        .collect();
    Search { query, results, total: response.total, complete: response.complete }
}

/// Maps one /v1/journal answer into the Journal state, newest first as sent.
fn map_journal(response: JournalResponse, offset_minutes: i32, me_name: &str, now: i64) -> Journal {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let entries = response
        .entries
        .into_iter()
        .map(|entry| {
            let pages: &[JournalPageRef] = entry.pages.as_deref().unwrap_or(&[]);
            let called = entry.called.as_ref();
            let first_key = pages.first().map(|page| page.key.clone()).unwrap_or_default();
            let title = {
                let trimmed = entry.title.trim();
                if !trimmed.is_empty() {
                    trimmed.to_string()
                } else if let Some(called_title) = called.and_then(|called| called.get(&first_key)) {
                    called_title.trim().to_string()
                } else if !first_key.is_empty() {
                    first_key.rsplit('/').next().unwrap_or(&first_key).to_string()
                } else {
                    String::new()
                }
            };
            let by_display = display_person(&entry.by);
            let who = if entry.by == me_name {
                "You".to_string()
            } else if entry.by.is_empty() {
                "Someone".to_string()
            } else {
                by_display.clone()
            };
            let sentence = journal_sentence(&entry, pages, called, &who, &title);
            let page_key = entry
                .under
                .as_deref()
                .map(str::trim)
                .filter(|key| !key.is_empty())
                .map(str::to_string)
                .or_else(|| pages.first().map(|page| page.key.clone()))
                .unwrap_or_default();
            let base = format!("{}|{}|{}|{}", entry.at, entry.by, entry.act, title);
            let count = seen.entry(base.clone()).or_insert(0);
            *count += 1;
            let id = if *count == 1 { base } else { format!("{base}#{count}") };
            JournalEntry {
                id,
                when: relative_when(&entry.at, now),
                day: journal_day(&entry.at, offset_minutes, now),
                sentence,
                act: entry.act,
                by: by_display,
                title,
                page_key,
            }
        })
        .collect();
    Journal { entries, complete: response.complete }
}

/// The day group label of an entry in the caller's offset: Today, Yesterday,
/// "30 December", or "30 December 2025" when another year.
fn journal_day(at: &str, offset_minutes: i32, now: i64) -> String {
    let Some(then) = parse_iso(at) else { return String::new(); };
    let offset = i64::from(offset_minutes) * 60;
    let then_day = (then + offset).div_euclid(86_400);
    let today = (now + offset).div_euclid(86_400);
    let (year_then, month_then, day_then) = civil_from_days(then_day);
    let (year_now, _, _) = civil_from_days(today);
    if then_day == today {
        "Today".into()
    } else if then_day == today - 1 {
        "Yesterday".into()
    } else {
        let month = MONTHS[(month_then - 1) as usize];
        if year_then == year_now {
            format!("{day_then} {month}")
        } else {
            format!("{day_then} {month} {year_then}")
        }
    }
}

/// One journal line, web-style but deterministic. See the README for the
/// simplified rules and how they differ from web sentenceOf.
fn journal_sentence(entry: &JournalEntryNamed, pages: &[JournalPageRef], called: Option<&HashMap<String, String>>, who: &str, title: &str) -> String {
    let words = entry.words.as_deref().map(str::trim).unwrap_or("");
    if entry.act == "not_sure" {
        let verb = if who == "You" { "are" } else { "is" };
        let what = if !words.is_empty() { words } else { title };
        return format!("{who} {verb} not sure: {what}");
    }
    if entry.act == "learned" {
        return format!("{who} learned: {title}");
    }
    if let Some(under) = entry.under.as_deref().map(str::trim).filter(|key| !key.is_empty()) {
        let name = called
            .and_then(|called| called.get(under))
            .map(|called| called.trim())
            .filter(|called| !called.is_empty())
            .unwrap_or_else(|| under.rsplit('/').next().unwrap_or(under));
        return format!("{who} answered a question under {name}");
    }
    if entry.task.as_deref().is_some_and(|task| !task.trim().is_empty()) {
        return format!("{who} finished {title}");
    }
    if pages.is_empty() {
        // No page to point at: the words (or title) are the sentence, as on the web.
        let what = if !words.is_empty() { words } else { title };
        return format!("{who} {what}");
    }
    match entry.judged.as_deref() {
        Some("let_on") => return format!("{who} let the work go on with {title}, which is not signed yet"),
        Some("refused") => return format!("{who} refused {title}"),
        Some("approved") => return format!("{who} approved {title}"),
        _ => {}
    }
    if entry.judged.is_none() && !words.is_empty() {
        return format!("{who} said about {title}");
    }
    if entry.trashed {
        return format!("{who} moved {title} to the trash");
    }
    if let Some(folder) = entry.folder.as_deref().map(str::trim).filter(|folder| !folder.is_empty()) {
        let folder_name = folder.rsplit('/').next().unwrap_or(folder);
        if pages.len() == 1 {
            return if pages[0].version > 1 {
                format!("{title} changed in {folder_name}")
            } else {
                format!("Brought in {title} from {folder_name}")
            };
        }
        if pages.len() > 1 {
            return if pages.iter().all(|page| page.version == 1) {
                format!("Brought in {} pages from {folder_name}", pages.len())
            } else {
                format!("{} pages changed in {folder_name}", pages.len())
            };
        }
    }
    if pages[0].version == 1 {
        format!("{who} wrote {title}")
    } else {
        format!("{who} changed {title}")
    }
}

/// Maps one /v1/graph answer into the Graph state: things in server order, then
/// the lines that point at them. A line whose from/to index is out of range is
/// skipped; a line id is from|to|kind with a counter for duplicates.
fn map_graph(response: GraphResponse) -> Graph {
    let things: Vec<GraphThing> = response
        .things
        .into_iter()
        .map(|thing| {
            let key = thing.key;
            let kind = {
                let kind = thing.kind.trim();
                if kind.is_empty() { "page".to_string() } else { kind.to_string() }
            };
            let title = if thing.title.trim().is_empty() {
                key.rsplit('/').next().unwrap_or(&key).to_string()
            } else {
                thing.title.trim().to_string()
            };
            let place = {
                let place = thing.place.trim();
                if place.is_empty() { key.split('/').next().unwrap_or("").to_string() } else { place.to_string() }
            };
            let standing = thing.standing.unwrap_or_default();
            let value = thing.value.as_ref().map(value_text).unwrap_or_default();
            let page_key = if kind == "page" { key.clone() } else { String::new() };
            GraphThing { key, title, kind, place, standing, value, page_key }
        })
        .collect();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let lines: Vec<GraphLine> = response
        .lines
        .iter()
        .filter_map(|line| {
            let from_thing = things.get(line.from?)?;
            let to_thing = things.get(line.to?)?;
            let kind = line.kind.clone();
            let behind = line.behind.unwrap_or(false);
            // The name a line uses: a page/task/mandate by its title, a person
            // or agent by its display name, a value by its key (so people/ana
            // reads "Ana" and price/chioggia keeps its key in the sentence).
            let from_name = graph_line_name(from_thing);
            let to_name = graph_line_name(to_thing);
            let sentence = match kind.as_str() {
                "rests" => format!("{from_name} rests on {to_name}"),
                "links" => format!("{from_name} links to {to_name}"),
                "made" => format!("{from_name} was made by {to_name}"),
                "approved" => format!("{from_name} was approved by {to_name}"),
                _ => format!("{from_name} is tied to {to_name}"),
            };
            let sentence = if behind { format!("{sentence} (older version)") } else { sentence };
            let base = format!("{}|{}|{}", from_thing.key, to_thing.key, kind);
            let count = seen.entry(base.clone()).or_insert(0);
            *count += 1;
            let id = if *count == 1 { base } else { format!("{base}#{count}") };
            Some(GraphLine {
                id,
                sentence,
                kind,
                from_key: from_thing.key.clone(),
                from_title: from_name,
                to_key: to_thing.key.clone(),
                to_title: to_name,
                behind,
            })
        })
        .collect();
    Graph { things, lines, total: response.total, complete: response.complete }
}

/// The name a Graph line uses for a thing: pages/tasks/mandates by title, people
/// and agents by display name (people/ana -> Ana), values by their key.
fn graph_line_name(thing: &GraphThing) -> String {
    match thing.kind.as_str() {
        "agent" | "person" => {
            if thing.key.is_empty() { thing.title.clone() } else { display_person(&thing.key) }
        }
        "value" => {
            if thing.key.is_empty() { thing.title.clone() } else { thing.key.clone() }
        }
        _ => thing.title.clone(),
    }
}

/// Maps /v1/members joined with the best-effort /v1/agents lines into the
/// Members state: people first, then agents, each group by raw key ascending.
fn map_members(response: MembersResponse, agents: AgentsResponse, me_name: &str, now: i64) -> Members {
    let lines: HashMap<String, AgentLine> = agents.agents.into_iter().map(|line| (line.agent.clone(), line)).collect();
    let mut members: Vec<Member> = response
        .members
        .into_iter()
        .map(|member| {
            let key = member.name;
            let kind = if key.starts_with("agents/") { "agent" } else { "person" }.to_string();
            let role = member.role.unwrap_or_default();
            let line = lines.get(&key);
            let seat_place = line
                .and_then(|line| line.seat.as_ref())
                .and_then(|seat| seat.place.as_deref())
                .unwrap_or("")
                .to_string();
            // Web may(): people follow their role; agents see when their role is
            // read or their seat sees, else they write (no line = no seat).
            let may = if kind == "person" {
                match role.as_str() {
                    "read" => "sees",
                    "work" => "writes",
                    "approve" => "says yes",
                    "manage" => "looks after it",
                    _ => "writes",
                }
                .to_string()
            } else if role == "read" || seat_place == "sees" {
                "sees".to_string()
            } else {
                "writes".to_string()
            };
            let stands = member
                .stands
                .filter(|stands| !stands.trim().is_empty())
                .or_else(|| line.and_then(|line| line.stands.clone()))
                .unwrap_or_default();
            let quiet = line.map(|line| line.quiet).unwrap_or(false);
            let by_hand = line.map(|line| line.by_hand).unwrap_or(false);
            let heard = line
                .and_then(|line| line.heard_at.as_deref())
                .map(|at| relative_when(at, now))
                .unwrap_or_default();
            let place = if kind == "agent" { seat_place } else { String::new() };
            let name = display_person(&key);
            let you = !key.is_empty() && key == me_name;
            Member { key, name, kind, role, may, you, stands, place, quiet, by_hand, heard }
        })
        .collect();
    members.sort_by(|a, b| {
        let a_agent = a.kind == "agent";
        let b_agent = b.kind == "agent";
        a_agent.cmp(&b_agent).then_with(|| a.key.cmp(&b.key))
    });
    Members { members, complete: response.complete }
}

/// Trimmed title, falling back to the last segment of the key.
fn trust_title(key: &str, title: &str) -> String {
    let title = title.trim();
    if title.is_empty() { key.rsplit('/').next().unwrap_or(key).to_string() } else { title.to_string() }
}

/// The web "large": a capital first letter, the rest as written.
fn large_first(words: &str) -> String {
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// The web about names and descriptions; an unknown about passes through.
fn trust_about(about: &str) -> (String, String) {
    match about {
        "rules" => ("The rules we work by".into(), "The handbook, policies, playbooks and how we work".into()),
        "agents" => ("What an agent is and may do".into(), "Its handbook, skills, tools and places".into()),
        "rights" => ("What gives rights".into(), "Mandates, plugins and keys".into()),
        "decided" => ("Approving, and moving what a person approved".into(), "An agent can suggest a newer version. It counts only after a yes".into()),
        "waits" => ("Work that waits for a person".into(), "Answering it, skipping a step, or stopping a run".into()),
        other => (other.to_string(), String::new()),
    }
}

/// The web waitsFor sentence: who wants what of the person who looks.
fn trust_waits_sentence(by: Option<&str>, me_name: &str, newer: bool, trashed: bool) -> String {
    let by = by.map(str::trim).filter(|by| !by.is_empty());
    let is_me = by.is_some_and(|by| !me_name.is_empty() && by == me_name);
    let who = if is_me {
        "You".to_string()
    } else {
        match by {
            Some(by) => display_person(by),
            None => "Someone".to_string(),
        }
    };
    if trashed {
        format!("{who} {} this policy in the trash", if is_me { "want" } else { "wants" })
    } else {
        format!("{who} {} {}", if is_me { "suggest" } else { "suggests" }, if newer { "a newer version of this policy" } else { "this policy" })
    }
}

/// Maps one /v1/trust answer into the Trust state, keeping server order.
fn map_trust(response: TrustResponse, me_name: &str, now: i64) -> Trust {
    let approvers = response.approvers.into_iter().map(|name| display_person(&name)).collect();
    let policies = response
        .policies
        .into_iter()
        .map(|policy| {
            let key = policy.key;
            let title = trust_title(&key, &policy.title);
            let stands = policy.stands;
            let stands_label = match stands.as_str() {
                "now" => "Holds now".to_string(),
                "later" => "Begins later".to_string(),
                "ended" => "Ended".to_string(),
                _ => stands.clone(),
            };
            let approved_by = policy.approved_by.as_deref().map(display_person).unwrap_or_default();
            TrustPolicy { key, title, stands, stands_label, approved_by, when: relative_when(&policy.approved_at, now), only_for: policy.only_for }
        })
        .collect();
    let waiting = response
        .waiting
        .into_iter()
        .map(|open| {
            let key = open.key;
            let title = trust_title(&key, &open.title);
            let sentence = trust_waits_sentence(open.by.as_deref(), me_name, open.is_newer, open.trashed);
            TrustWaiting { key, title, sentence, when: relative_when(&open.at, now), newer: open.is_newer, trashed: open.trashed }
        })
        .collect();
    let rules = response
        .rules
        .into_iter()
        .map(|rule| {
            let about = rule.about;
            let (about_name, about_says) = trust_about(&about);
            let sentence = format!("{} needs {}.", large_first(&rule.words), rule.needs);
            TrustRule { about, about_name, about_says, words: rule.words, needs: rule.needs, sentence }
        })
        .collect();
    Trust { approvers, policies, waiting, rules, more: response.more, complete: response.complete }
}

// ------------------------------------------------------------------------- //
// Tasks: the board and one task (read-only)
// ------------------------------------------------------------------------- //

fn task_display(raw: &str, me: &str) -> String {
    let name = display_person(raw.trim());
    if !me.is_empty() && name == me { "You".into() } else { name }
}

fn task_display_opt(raw: Option<&str>, me: &str) -> String {
    match raw.map(str::trim).filter(|name| !name.is_empty()) {
        Some(name) => task_display(name, me),
        None => String::new(),
    }
}

/// The raw doer of a task line: the claimer when claimed, else `for`.
fn task_doer_raw(line: &TaskRow) -> Option<String> {
    line.state
        .get("claimed")
        .and_then(|claimed| claimed.get("by"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|by| !by.is_empty())
        .map(str::to_string)
        .or_else(|| line.for_.as_deref().map(str::trim).filter(|who| !who.is_empty()).map(str::to_string))
}

fn task_doer_name(raw: Option<&str>, me: &str) -> String {
    match raw {
        Some(raw) => task_display(raw, me),
        None => "Nobody yet".into(),
    }
}

/// Where a task stands: the server's `is` when present, else from its state (web whereIs).
fn task_where(line: &TaskRow) -> String {
    if let Some(is) = line.is.as_deref().map(str::trim).filter(|is| !is.is_empty()) {
        return is.to_string();
    }
    let state = &line.state;
    if state.as_str() == Some("open") { return "to_do".into(); }
    if state.as_str() == Some("done") {
        return if line.decide.is_empty() { "done".into() } else { "waits".into() };
    }
    if state.get("claimed").is_some() { return "in_work".into(); }
    if state.get("waiting").is_some() { return "waits".into(); }
    "dropped".into()
}

/// The web STANDS words; an unknown where passes through.
fn task_where_label(where_: &str) -> String {
    match where_ {
        "to_do" => "To do".into(),
        "in_work" => "In work".into(),
        "waits" => "Waits for a yes".into(),
        "done" => "Done".into(),
        "dropped" => "Dropped".into(),
        other => other.to_string(),
    }
}

fn task_title(raw: &str, key: &str) -> String {
    let title = raw.trim();
    if title.is_empty() { key.rsplit('/').next().unwrap_or(key).to_string() } else { title.to_string() }
}

fn task_page_title(page: Option<&str>, names: &BTreeMap<String, String>) -> String {
    let Some(key) = page.map(str::trim).filter(|key| !key.is_empty()) else { return String::new(); };
    match names.get(key).map(|title| title.trim()).filter(|title| !title.is_empty()) {
        Some(title) => title.to_string(),
        None => key.to_string(),
    }
}

#[derive(Clone, Copy)]
enum TaskFallback {
    Page,
    Task,
}

/// A name from /v1/ask/names; a page falls back to its raw key, a task to its last path segment.
fn task_ref_title(names: &BTreeMap<String, String>, key: &str, fallback: TaskFallback) -> String {
    if let Some(title) = names.get(key).map(|title| title.trim()).filter(|title| !title.is_empty()) {
        return title.to_string();
    }
    match fallback {
        TaskFallback::Page => key.to_string(),
        TaskFallback::Task => key.rsplit('/').next().unwrap_or(key).to_string(),
    }
}

fn push_task_key(keys: &mut Vec<String>, key: &str) {
    let key = key.trim();
    if !key.is_empty() { keys.push(key.to_string()); }
}

fn finish_task_keys(mut keys: Vec<String>) -> Vec<String> {
    keys.sort();
    keys.dedup();
    keys.truncate(200);
    keys
}

fn task_board_name_keys(lines: &[TaskRow]) -> Vec<String> {
    let mut keys = Vec::new();
    for line in lines {
        if let Some(page) = &line.page { push_task_key(&mut keys, page); }
        for made in &line.made { push_task_key(&mut keys, &made.key); }
    }
    finish_task_keys(keys)
}

fn task_detail_name_keys(line: &TaskRow, task: &TaskStored) -> Vec<String> {
    let mut keys = Vec::new();
    match line.page.as_deref().map(str::trim).filter(|page| !page.is_empty()) {
        Some(page) => push_task_key(&mut keys, page),
        None => {
            if let Some(page) = task.page.as_deref() { push_task_key(&mut keys, page); }
        }
    }
    for made in &line.made { push_task_key(&mut keys, &made.key); }
    for decide in &line.decide { push_task_key(&mut keys, &decide.key); }
    for key in &line.blocked_by { push_task_key(&mut keys, key); }
    for key in &line.missing { push_task_key(&mut keys, key); }
    finish_task_keys(keys)
}

/// Maps /v1/tasks into the board: groups by doer, You first, others by name, Nobody yet last.
fn map_task_board(response: TasksResponse, names: &BTreeMap<String, String>, me: &str) -> TaskBoard {
    let mut groups: Vec<(Option<String>, String, Vec<TaskLine>)> = Vec::new();
    for row in response.lines {
        let doer = task_doer_raw(&row);
        let name = task_doer_name(doer.as_deref(), me);
        let key = row.key.clone();
        let where_ = task_where(&row);
        let made_all: Vec<String> = row.made.iter().map(|made| task_ref_title(names, &made.key, TaskFallback::Page)).collect();
        let line = TaskLine {
            key: key.clone(),
            title: task_title(&row.title, &key),
            r#where: where_.clone(),
            where_label: task_where_label(&where_),
            for_name: name.clone(),
            asked_by: task_display_opt(Some(&row.asked_by), me),
            page_title: task_page_title(row.page.as_deref(), names),
            made: made_all.iter().take(2).cloned().collect(),
            made_more: made_all.len().saturating_sub(2) as u64,
            until: row.until.unwrap_or_default(),
        };
        match groups.iter_mut().find(|(raw, _, _)| raw.as_deref() == doer.as_deref()) {
            Some(group) => group.2.push(line),
            None => groups.push((doer, name, vec![line])),
        }
    }
    let rank = |raw: &Option<String>| -> u8 {
        match raw {
            Some(raw) if task_display(raw, me) == "You" => 0,
            Some(_) => 1,
            None => 2,
        }
    };
    groups.sort_by(|(raw_a, name_a, _), (raw_b, name_b, _)| {
        rank(raw_a).cmp(&rank(raw_b)).then_with(|| name_a.to_lowercase().cmp(&name_b.to_lowercase())).then_with(|| name_a.cmp(name_b))
    });
    let more = response.next.as_deref().is_some_and(|next| !next.trim().is_empty()) || !response.complete;
    TaskBoard {
        groups: groups.into_iter().map(|(_, name, lines)| TaskGroup { name, lines }).collect(),
        total: response.total,
        complete: response.complete,
        more,
    }
}

/// A task goal without a leading line that only repeats the title (web textOf).
fn task_goal(title: &str, goal: &str) -> String {
    let lines: Vec<&str> = goal.split('\n').collect();
    match lines.iter().position(|line| !line.trim().is_empty()) {
        Some(first) if strip_task_marks(lines[first]).trim() == title.trim() => lines[first + 1..].join("\n").trim().to_string(),
        _ => goal.trim().to_string(),
    }
}

fn strip_task_marks(line: &str) -> &str {
    line.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '#' | '>' | '*' | '-'))
}

/// An answer is stored behind "<person> answered: "; the words after the last mark are the answer.
fn task_answer_in(note: &str, person: &str) -> String {
    let mark = format!("{person} answered: ");
    match note.rfind(&mark) {
        Some(at) => note[at + mark.len()..].to_string(),
        None => note.to_string(),
    }
}

/// A task author: web `by.agent ?? by.person`, plus the raw person for answers.
fn task_author(by: &Option<Value>) -> (String, String, bool) {
    let mut name = String::new();
    let mut person = String::new();
    let mut is_agent = false;
    match by {
        Some(Value::Object(map)) => {
            if let Some(Value::String(agent)) = map.get("agent") {
                name = agent.clone();
                is_agent = true;
            }
            if let Some(Value::String(raw)) = map.get("person") {
                person = raw.clone();
                if name.is_empty() { name = raw.clone(); }
            }
            if name.is_empty() {
                for field in ["name", "instance"] {
                    if let Some(Value::String(raw)) = map.get(field) { name = raw.clone(); break; }
                }
            }
        }
        Some(Value::String(raw)) => { name = raw.clone(); person = raw.clone(); }
        _ => {}
    }
    (name, person, is_agent)
}

fn map_task_step(step: &TaskStepNamed, before: Option<&TaskStepNamed>, me: &str, now: i64) -> TaskStep {
    let (author, person, is_agent) = task_author(&step.by);
    let note = step.note.as_deref().unwrap_or("");
    let before_note = before.and_then(|before| before.note.as_deref()).unwrap_or("");
    let own = if note == before_note { "" } else { note };
    let state = &step.state;
    let (action, words) = if state.as_str() == Some("done") {
        let prior_done = before.is_some_and(|before| before.state.as_str() == Some("done"));
        (if prior_done && !is_agent { "said yes" } else { "finished it" }, own.to_string())
    } else if state.as_str() != Some("open") {
        if state.get("claimed").is_some() {
            ("took it", own.to_string())
        } else if let Some(waiting) = state.get("waiting").and_then(Value::as_str) {
            ("asked", waiting.to_string())
        } else if let Some(dropped) = state.get("dropped").and_then(Value::as_str) {
            ("dropped it", dropped.to_string())
        } else {
            ("dropped it", own.to_string())
        }
    } else {
        match before {
            None => ("started it", own.to_string()),
            Some(previous) if previous.state.get("waiting").is_some() => ("answered", task_answer_in(own, &person)),
            Some(previous) if previous.state.get("claimed").is_some() && is_agent => ("gave it back", own.to_string()),
            _ => ("opened it again", own.to_string()),
        }
    };
    TaskStep {
        version: step.version,
        when: relative_when(&step.at, now),
        by_name: if author.is_empty() { String::new() } else { task_display(&author, me) },
        action: action.into(),
        words,
    }
}

fn map_task_detail(response: TaskStoryResponse, names: &BTreeMap<String, String>, me: &str, now: i64) -> TaskDetail {
    let line = response.line;
    let task = response.task;
    let key = line.key.clone();
    let raw_title = if task.title.trim().is_empty() { line.title.as_str() } else { task.title.as_str() };
    let title = task_title(raw_title, &key);
    let where_ = task_where(&line);
    let doer = task_doer_raw(&line).or_else(|| task.for_.as_deref().map(str::trim).filter(|who| !who.is_empty()).map(str::to_string));
    let page_key = match line.page.as_deref().map(str::trim).filter(|page| !page.is_empty()) {
        Some(page) => page.to_string(),
        None => task.page.as_deref().map(str::trim).filter(|page| !page.is_empty()).map(str::to_string).unwrap_or_default(),
    };
    let made: Vec<TaskRef> = line.made.iter().map(|made| TaskRef { key: made.key.clone(), title: task_ref_title(names, &made.key, TaskFallback::Page) }).collect();
    let blocked_by: Vec<TaskRef> = line.blocked_by.iter().map(|key| TaskRef { key: key.clone(), title: task_ref_title(names, key, TaskFallback::Task) }).collect();
    let needs_yes: Vec<TaskRef> = line.decide.iter().map(|decide| TaskRef { key: decide.key.clone(), title: task_ref_title(names, &decide.key, TaskFallback::Page) }).collect();
    let missing: Vec<TaskRef> = line.missing.iter().map(|key| TaskRef { key: key.clone(), title: task_ref_title(names, key, TaskFallback::Task) }).collect();
    let mut steps: Vec<TaskStep> = Vec::with_capacity(response.steps.len());
    for (place, step) in response.steps.iter().enumerate() {
        steps.push(map_task_step(step, if place > 0 { Some(&response.steps[place - 1]) } else { None }, me, now));
    }
    let asked_raw = if task.asked_by.trim().is_empty() { line.asked_by.as_str() } else { task.asked_by.as_str() };
    let goal = task_goal(&title, &task.goal);
    TaskDetail {
        key,
        title,
        r#where: where_.clone(),
        where_label: task_where_label(&where_),
        goal,
        for_name: task_doer_name(doer.as_deref(), me),
        asked_by: task_display_opt(Some(asked_raw), me),
        asked_when: relative_when(&task.asked_at, now),
        page_title: task_page_title(if page_key.is_empty() { None } else { Some(page_key.as_str()) }, names),
        page_key,
        until: line.until.unwrap_or_default(),
        note: line.note.unwrap_or_default(),
        made,
        blocked_by,
        needs_yes,
        missing,
        steps,
    }
}

// ------------------------------------------------------------------------- //
// Devices: the workspace's keys (list + ending one)
// ------------------------------------------------------------------------- //

fn map_devices(response: KeysResponse, now: i64) -> Devices {
    let mut keys: Vec<DeviceKey> = response
        .keys
        .into_iter()
        .map(|row| {
            let you = row.id == response.yours;
            let ends_at = row.ends_at.as_deref().map(str::trim).filter(|at| !at.is_empty());
            let ended_at = row.ended_at.as_deref().map(str::trim).filter(|at| !at.is_empty());
            let past_end = ends_at.and_then(parse_iso).is_some_and(|at| at <= now);
            let made = relative_when(&row.made_at, now);
            let ends = ends_at.map(|at| relative_when(at, now)).unwrap_or_default();
            let ended = ended_at.map(|at| relative_when(at, now)).unwrap_or_default();
            let active = ended_at.is_none() && !past_end;
            let name = display_person(&row.name);
            DeviceKey { id: row.id, name, role: row.role, kind: row.kind, made, ends, ended, you, active }
        })
        .collect();
    keys.sort_by(|a, b| {
        (!a.you)
            .cmp(&!b.you)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.id.cmp(&b.id))
    });
    Devices { keys, yours: response.yours, complete: response.complete }
}

// Exposed for tests and the CLI: a lightweight "was this a signed-out state?".
impl Connection {
    pub fn is_ready(&self) -> bool { self.status == "ready" }
    pub fn is_signed_out(&self) -> bool { self.status == "signedOut" }
}

#[cfg(test)]
mod tests;
