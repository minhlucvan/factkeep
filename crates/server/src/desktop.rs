//! Fixed requests for the desktop app of this server, kept in memory only.
//!
//! A page asks the server to start a built-in agent or to open a program with a prompt. The desktop app of this
//! server watches for them here, signed in as a person of its space. Nothing is stored, and nothing secret is kept:
//! a request holds its kind, an agent and, for an opening, a fixed program and the prompt text. A new start of the
//! server forgets all of them, and the page offers Start again.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use axum::http::StatusCode;
use factkeep_contract::{Key, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Server;
use crate::caller::Caller;
use crate::keys::random;
use crate::refused::Refused;

/// How long a desktop app that asked counts as there.
pub(crate) const THERE: i64 = 10_000;
/// How long a request that no desktop app took waits.
pub(crate) const WAITS: i64 = 60_000;
/// The longest that a desktop app may prepare one thing. The harness download can take minutes.
pub(crate) const MOST: i64 = 15 * 60 * 1000;
/// The most text of a plain sentence from the desktop app.
const LONGEST: usize = 500;
/// What a failed request says when the desktop app gave no words.
const UNTOLD: &str = "The Factkeep app could not do it: try again.";

/// What a desktop app does. Only these two fixed things exist: no command and no path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Kind {
    /// Runs the bundled `factkeep runner setup` for a built-in agent.
    RunnerStart,
    /// Opens a fixed program with a prompt.
    Open,
}

/// A fixed request, as the desktop app reads it.
#[derive(Clone, Debug, JsonSchema, Serialize)]
pub(crate) struct Shown {
    /// What the desktop app names when it says that it is done.
    pub(crate) id: String,
    /// What it shall do.
    pub(crate) kind: Kind,
    /// For which agent.
    pub(crate) agent: Key,
    /// For an opening: the fixed program, such as `claude-code`, `cowork` or `codex`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) program: Option<String>,
    /// For an opening: what a person pastes into the program, or copies in a browser.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) prompt: Option<String>,
}

/// The fixed requests that wait for the desktop app of a space, the oldest first.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Pending {
    /// Empty when nothing waits: the desktop app asks again.
    pub(crate) requests: Vec<Shown>,
}

/// The last start of an agent, for the page: it waits, it is being prepared, or the app said why not.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize)]
pub(crate) struct StartState {
    /// `queued`, `preparing` or `failed`.
    state: &'static str,
    /// The plain sentence that the desktop app said, when it failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    says: Option<String>,
}

/// What the desktop app says became of a request that it took.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct DesktopDone {
    /// The request that it took.
    id: String,
    /// Whether it did what the request said.
    ok: bool,
    /// Why not, in one plain sentence for a person.
    #[serde(default)]
    says: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Queued,
    Preparing,
}

#[derive(Clone)]
struct Held {
    id: String,
    workspace: String,
    agent: Key,
    kind: Kind,
    program: Option<String>,
    prompt: Option<String>,
    phase: Phase,
    made: Timestamp,
}

impl Held {
    fn shown(&self) -> Shown {
        Shown {
            id: self.id.clone(),
            kind: self.kind,
            agent: self.agent.clone(),
            program: self.program.clone(),
            prompt: self.prompt.clone(),
        }
    }
}

#[derive(Default)]
struct Inner {
    /// When a desktop app of a space asked last.
    seen: HashMap<String, Timestamp>,
    /// The requests that wait or that a desktop app prepares. One at a time for each agent.
    held: Vec<Held>,
    /// The plain sentence of the last failed request of an agent, until the page asks again.
    failed: HashMap<(String, Key), String>,
    next: u64,
}

impl Inner {
    /// Takes out what waited too long, and keeps its plain sentence for the page.
    fn expire(&mut self, now: Timestamp) {
        let mut kept = Vec::with_capacity(self.held.len());
        for held in self.held.drain(..) {
            let age = now.as_millis() - held.made.as_millis();
            let limit = match held.phase {
                Phase::Queued => WAITS,
                Phase::Preparing => MOST,
            };
            if age < limit {
                kept.push(held);
                continue;
            }
            let says = match held.phase {
                Phase::Queued => "The Factkeep app did not take the request in time. Try Start again.",
                Phase::Preparing => "The Factkeep app did not finish in time. Try Start again.",
            };
            self.failed.insert((held.workspace.clone(), held.agent.clone()), says.to_owned());
        }
        self.held = kept;
    }

    fn make(
        &mut self,
        workspace: &str,
        agent: Key,
        kind: Kind,
        program: Option<String>,
        prompt: Option<String>,
        now: Timestamp,
    ) -> Held {
        self.next += 1;
        let fresh = random().unwrap_or_else(|_| format!("{:016x}", now.as_millis()));
        let id = format!("d{:016x}{}", self.next, &fresh[..fresh.len().min(8)]);
        Held {
            id,
            workspace: workspace.to_owned(),
            agent,
            kind,
            program,
            prompt,
            phase: Phase::Queued,
            made: now,
        }
    }

    fn start_of(&self, workspace: &str, agent: &Key) -> Option<StartState> {
        if let Some(held) =
            self.held.iter().rev().find(|one| one.workspace == workspace && one.agent == *agent)
        {
            let state = match held.phase {
                Phase::Queued => "queued",
                Phase::Preparing => "preparing",
            };
            return Some(StartState { state, says: None });
        }
        self.failed
            .get(&(workspace.to_owned(), agent.clone()))
            .map(|says| StartState { state: "failed", says: Some(says.clone()) })
    }
}

/// The requests and the desktop apps that watch for them. One of these for each server, in memory only.
#[derive(Default)]
pub(crate) struct Desks(Mutex<Inner>);

impl Desks {
    /// Whether a desktop app of this space asked within the last ten seconds.
    pub(crate) fn present(&self, workspace: &str, now: Timestamp) -> bool {
        let inner = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        inner.seen.get(workspace).is_some_and(|at| now.as_millis() - at.as_millis() < THERE)
    }

    /// What the page reads as the last start of this agent.
    pub(crate) fn start_of(&self, workspace: &str, agent: &Key, now: Timestamp) -> Option<StartState> {
        let mut inner = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        inner.expire(now);
        inner.start_of(workspace, agent)
    }

    /// What waits for the desktop app of this space. It is there now, and each request is taken once.
    pub(crate) fn next(&self, workspace: &str, now: Timestamp) -> Vec<Shown> {
        let mut inner = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        inner.expire(now);
        inner.seen.insert(workspace.to_owned(), now);
        let mut taken = Vec::new();
        for held in &mut inner.held {
            if held.workspace == workspace && held.phase == Phase::Queued {
                held.phase = Phase::Preparing;
                taken.push(held.shown());
            }
        }
        taken
    }

    /// Records a start of a built-in agent, or gives the one that waits already.
    pub(crate) fn queue_runner(&self, workspace: &str, agent: &Key, now: Timestamp) -> Shown {
        let mut inner = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        inner.expire(now);
        inner.failed.remove(&(workspace.to_owned(), agent.clone()));
        let waiting = inner
            .held
            .iter()
            .find(|one| one.workspace == workspace && one.agent == *agent && one.kind == Kind::RunnerStart);
        if let Some(held) = waiting {
            return held.shown();
        }
        inner.held.retain(|one| !(one.workspace == workspace && one.agent == *agent));
        let held = inner.make(workspace, agent.clone(), Kind::RunnerStart, None, None, now);
        let shown = held.shown();
        inner.held.push(held);
        shown
    }

    /// Records an opening of a fixed program with a prompt. What waits is not sent twice; what the app already took
    /// stands, with its prompt.
    pub(crate) fn queue_open(
        &self,
        workspace: &str,
        agent: &Key,
        program: &str,
        prompt: &str,
        now: Timestamp,
    ) -> Shown {
        let mut inner = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        inner.expire(now);
        inner.failed.remove(&(workspace.to_owned(), agent.clone()));
        let same = |one: &Held| one.workspace == workspace && one.agent == *agent && one.kind == Kind::Open;
        if let Some(held) = inner.held.iter_mut().find(|one| same(one) && one.phase == Phase::Queued) {
            // The desktop app has not taken it yet: it gets the newest prompt with the same request.
            held.program = Some(program.to_owned());
            held.prompt = Some(prompt.to_owned());
            held.made = now;
            return held.shown();
        }
        if let Some(held) = inner.held.iter().find(|one| same(one)) {
            return held.shown();
        }
        inner.held.retain(|one| !(one.workspace == workspace && one.agent == *agent));
        let held = inner.make(
            workspace,
            agent.clone(),
            Kind::Open,
            Some(program.to_owned()),
            Some(prompt.to_owned()),
            now,
        );
        let shown = held.shown();
        inner.held.push(held);
        shown
    }

    /// Forgets what failed for this agent, because the page asked again without a desktop app.
    pub(crate) fn forget_failure(&self, workspace: &str, agent: &Key) {
        let mut inner = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        inner.failed.remove(&(workspace.to_owned(), agent.clone()));
    }

    /// Marks what the desktop app took as done. `Err` if no such request waits in this space any more.
    pub(crate) fn done(
        &self,
        workspace: &str,
        id: &str,
        ok: bool,
        says: &str,
        now: Timestamp,
    ) -> Result<(), ()> {
        let mut inner = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        inner.expire(now);
        inner.seen.insert(workspace.to_owned(), now);
        let Some(at) = inner.held.iter().position(|one| one.workspace == workspace && one.id == id) else {
            return Err(());
        };
        let held = inner.held.remove(at);
        let key = (held.workspace.clone(), held.agent.clone());
        if ok {
            inner.failed.remove(&key);
        } else {
            inner.failed.insert(key, plain(says));
        }
        Ok(())
    }
}

/// One plain sentence for a person: no control marks, no empty words, and not too long.
fn plain(says: &str) -> String {
    let one: String = says.chars().map(|one| if one.is_control() { ' ' } else { one }).collect();
    let one = one.trim();
    if one.is_empty() {
        return UNTOLD.to_owned();
    }
    let mut cut: String = one.chars().take(LONGEST).collect();
    if one.chars().nth(LONGEST).is_some() {
        cut.push('…');
    }
    cut
}

/// Who may watch for the fixed requests and say what became of them: a person, with their own key or a browser
/// session. An agent or the login of a computer may not.
fn a_person(caller: &Caller) -> Result<(), Refused> {
    if caller.key.is_own() {
        return Ok(());
    }
    Err(Refused::new(
        StatusCode::FORBIDDEN,
        "forbidden",
        "the desktop app signs in as a person of this space: an agent or the login of a computer cannot watch for \
         its requests or say that one is done",
    ))
}

/// GET /v1/desktop/next: the fixed requests of this space, and this desktop app is there.
pub(crate) fn take(server: &Server, caller: &Caller) -> Result<Pending, Refused> {
    a_person(caller)?;
    let now = server.clock()();
    let requests = server.desks.next(&caller.key.workspace, now);
    Ok(Pending { requests })
}

/// POST /v1/do/desktop.done: what became of one.
pub(crate) fn finished(server: &Server, caller: &Caller, ask: &DesktopDone) -> Result<(), Refused> {
    a_person(caller)?;
    let now = server.clock()();
    let says = ask.says.as_deref().unwrap_or_default();
    server
        .desks
        .done(&caller.key.workspace, &ask.id, ask.ok, says, now)
        .map_err(|()| Refused::not_found("there is no such desktop request: it may have expired"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(millis: i64) -> Timestamp {
        Timestamp::from_millis(millis).unwrap()
    }

    fn agent() -> Key {
        Key::parse("agents/researcher").unwrap()
    }

    /// Scenario: agent-page: A desktop app is there
    #[test]
    fn a_desktop_is_there_for_ten_seconds_and_for_its_own_space() {
        let desks = Desks::default();
        assert!(!desks.present("acme", at(0)), "nobody asked yet");
        assert!(desks.next("acme", at(1_000)).is_empty());
        assert!(desks.present("acme", at(1_000)));
        assert!(desks.present("acme", at(10_999)), "it counts for ten seconds");
        assert!(!desks.present("acme", at(11_000)), "then it is gone");
        assert!(!desks.present("beta", at(1_000)), "each space has its own desktop app");
        desks.next("beta", at(5_000));
        assert!(desks.present("beta", at(5_000)) && desks.present("acme", at(5_000)));
        assert!(!desks.present("acme", at(11_000)) && desks.present("beta", at(11_000)));
        assert!(!desks.present("beta", at(15_000)));
    }

    /// Scenario: built-in-agents: A request that waits too long
    /// Scenario: built-in-agents: The desktop takes each request once
    #[test]
    fn what_waits_expires_and_what_is_taken_stands_until_done() {
        let desks = Desks::default();
        let started = desks.queue_runner("acme", &agent(), at(0));
        assert_eq!(started.kind, Kind::RunnerStart);
        assert_eq!((&started.program, &started.prompt), (&None, &None));
        let queued = desks.start_of("acme", &agent(), at(59_999)).unwrap();
        assert_eq!((queued.state, queued.says), ("queued", None));
        // Nothing took it in a minute, so it is a plain failure and the page may ask again.
        let late = desks.start_of("acme", &agent(), at(60_000)).unwrap();
        assert_eq!(late.state, "failed");
        assert!(late.says.unwrap().contains("did not take the request in time"));
        assert!(desks.next("acme", at(60_000)).is_empty(), "an expired request is not handed out");

        // A desktop app takes it once, and the page reads that it is preparing.
        let again = desks.queue_runner("acme", &agent(), at(61_000));
        assert_ne!(again.id, started.id, "a new start clears the failure and is a new request");
        let taken = desks.next("acme", at(61_100));
        assert_eq!(taken.len(), 1);
        assert_eq!(taken[0].id, again.id);
        assert!(desks.next("acme", at(61_200)).is_empty(), "one click starts one thing");
        assert_eq!(desks.start_of("acme", &agent(), at(61_200)).unwrap().state, "preparing");
        // The download of the harness can take minutes, so preparing does not expire after a minute.
        assert_eq!(desks.start_of("acme", &agent(), at(61_000 + MOST - 1)).unwrap().state, "preparing");
        // What is done ok leaves nothing; what is done with a sentence is remembered for the page.
        desks.done("acme", &again.id, true, "", at(62_000)).unwrap();
        assert_eq!(desks.start_of("acme", &agent(), at(62_000)), None);
        assert!(desks.done("acme", &again.id, true, "", at(62_000)).is_err(), "one request is done once");

        let third = desks.queue_runner("acme", &agent(), at(70_000));
        desks.next("acme", at(70_000));
        desks
            .done("acme", &third.id, false, "The DeepSeek Harness could not be downloaded.", at(71_000))
            .unwrap();
        let failed = desks.start_of("acme", &agent(), at(71_000)).unwrap();
        assert_eq!(failed.state, "failed");
        assert_eq!(failed.says.as_deref(), Some("The DeepSeek Harness could not be downloaded."));
        // A new request clears it; one of another space is not found here.
        assert!(desks.done("beta", &third.id, true, "", at(71_000)).is_err());
        let fourth = desks.queue_runner("acme", &agent(), at(72_000));
        assert_ne!(fourth.id, third.id);
        assert_eq!(desks.start_of("acme", &agent(), at(72_000)).unwrap().state, "queued");
        // Preparing too long is a plain failure.
        desks.next("acme", at(72_100));
        assert_eq!(desks.start_of("acme", &agent(), at(72_100 + MOST)).unwrap().state, "failed");
    }

    /// Scenario: built-in-agents: One request at a time
    #[test]
    fn one_request_is_held_for_an_agent_and_an_opening_keeps_its_prompt() {
        let desks = Desks::default();
        let first = desks.queue_runner("acme", &agent(), at(0));
        let second = desks.queue_runner("acme", &agent(), at(1_000));
        assert_eq!(first.id, second.id, "a second press keeps one request");
        assert_eq!(desks.next("acme", at(1_000)).len(), 1);

        // A window agent's opening: what waits is not sent twice and takes the newest prompt; what was taken stands.
        let open = desks.queue_open("acme", &agent(), "claude-code", "first prompt", at(2_000));
        assert_eq!(
            (open.kind, open.program.as_deref(), open.prompt.as_deref()),
            (Kind::Open, Some("claude-code"), Some("first prompt"))
        );
        let newer = desks.queue_open("acme", &agent(), "claude-code", "newer prompt", at(2_100));
        assert_eq!(newer.id, open.id);
        let taken = desks.next("acme", at(2_200));
        assert_eq!(taken.len(), 1);
        assert_eq!(taken[0].prompt.as_deref(), Some("newer prompt"));
        let again = desks.queue_open("acme", &agent(), "claude-code", "later prompt", at(2_300));
        assert_eq!((again.id.as_str(), again.prompt.as_deref()), (open.id.as_str(), Some("newer prompt")));
        assert!(desks.next("acme", at(2_400)).is_empty());

        // Forgetting a failure does not touch a request that waits.
        desks.done("acme", &open.id, false, "Claude Code is not installed.", at(2_500)).unwrap();
        assert_eq!(desks.start_of("acme", &agent(), at(2_500)).unwrap().state, "failed");
        desks.forget_failure("acme", &agent());
        assert_eq!(desks.start_of("acme", &agent(), at(2_500)), None);
        assert_eq!(plain("  "), UNTOLD);
        assert_eq!(plain("a\nb"), "a b");
        assert_eq!(plain(&"x".repeat(LONGEST + 5)).chars().count(), LONGEST + 1);
    }
}
