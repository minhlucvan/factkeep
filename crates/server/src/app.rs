//! What the pages of the web app ask for, besides artifacts and what agents can ask for too.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::Ordering;

use axum::http::StatusCode;
use factkeep_contract::{Artifact, At, CommitId, Dependency, Key, Record, Review, State, Store, Task};
use factkeep_review::{Desk, field};
use factkeep_team::shapes::{BoardAsk, ChangedFact, Line, Role, Stage, Story};
use pollster::block_on;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Server;
use crate::caller::Caller;
use crate::keys::KeyLine;
use crate::refused::Refused;
use crate::workspace::Guarded;

/// How many commits back the activity begins, and how many changes it shows at most.
const BACK: u64 = 200;
const MOST_SHOWN: usize = 200;
const PAGE: usize = 1_000;
/// How many tasks in work are looked at, and how many are named for each agent.
const MOST_WORKS: usize = 2_000;
const WORKS_SHOWN: usize = 20;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChainAsk {
    task: Key,
}

/// A task with everything the picture of its chain needs.
#[derive(Serialize)]
struct Chain {
    story: Story,
    lines: Vec<Line>,
    arrows: Vec<Arrow>,
}

/// One task that comes before another.
#[derive(Serialize)]
struct Arrow {
    from: Key,
    to: Key,
    /// Whether the work of the first asked for the second. Otherwise the second waits for the first.
    asked: bool,
}

pub(crate) fn chain(caller: &Caller, ChainAsk { task }: ChainAsk) -> Result<Value, Refused> {
    let (team, who) = (&caller.workspace.team, &caller.who);
    let story = block_on(team.task(who, &task))?;
    let mut lines: BTreeMap<Key, Line> = story.above.iter().chain(&story.below).map(by_key).collect();
    lines.insert(task, story.line.line.clone());
    let mut tasks = read_tasks(caller, lines.keys())?;
    // What a follower also waits for is no ancestor of this task. Without it the follower would seem ready.
    let others: BTreeSet<&Key> =
        story.below.iter().filter_map(|line| tasks.get(&line.key)).flat_map(|task| &task.after).collect();
    let others: Vec<Key> = others.into_iter().filter(|key| !lines.contains_key(key)).cloned().collect();
    for key in &others {
        // It is there: nobody can wait for a task that is not.
        lines.insert(key.clone(), block_on(team.task(who, key))?.line.line);
    }
    tasks.extend(read_tasks(caller, others.iter())?);
    let mut arrows = Vec::new();
    for (key, task) in &tasks {
        let before = task.after.iter().map(|from| (from, false));
        let asked = task.parent.iter().filter(|parent| !task.after.contains(parent)).map(|from| (from, true));
        for (from, asked) in before.chain(asked).filter(|(from, _)| lines.contains_key(from)) {
            arrows.push(Arrow { from: from.clone(), to: key.clone(), asked });
        }
    }
    Ok(json!(Chain { story, lines: lines.into_values().collect(), arrows }))
}

fn by_key(line: &Line) -> (Key, Line) {
    (line.key.clone(), line.clone())
}

fn read_tasks<'a>(
    caller: &Caller,
    keys: impl Iterator<Item = &'a Key>,
) -> Result<BTreeMap<Key, Task>, Refused> {
    let keys: Vec<Key> = keys.cloned().collect();
    let found = block_on(caller.store().get_many(&keys, At::Latest))?;
    let task = |record: Record| Some((record.key, Task::read(&record.fact)?));
    Ok(found.into_iter().flatten().filter_map(task).collect())
}

/// Every agent: its versions, and what its instances work on now.
pub(crate) fn agents(caller: &Caller, desk: &Desk<Guarded>) -> Result<Value, Refused> {
    let place = Key::parse("agents").map_err(|error| Refused::invalid(error.to_string()))?;
    let known = block_on(desk.standings(&place))
        .map_err(|answer| Refused::broken(&String::from_utf8_lossy(&answer.body)))?;
    let mut works: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let mut ask = BoardAsk { stage: Some(Stage::Claimed), limit: Some(200), ..BoardAsk::default() };
    let mut looked = 0;
    loop {
        let board = block_on(caller.workspace.team.board(&caller.who, &ask))?;
        looked += board.lines.len();
        for line in board.lines.into_iter().map(|line| line.line) {
            let State::Claimed(claim) = &line.state else { continue };
            works.entry(claim.by.clone()).or_default().push(json!({
                "task": line.key, "title": line.title, "instance": claim.instance, "until": claim.until,
                "agent": claim.agent,
            }));
        }
        ask.after = board.next;
        if ask.after.is_none() || looked >= MOST_WORKS {
            break;
        }
    }
    let mut agents = known;
    let named: BTreeSet<String> =
        agents.iter().filter_map(|agent| Some(agent["key"].as_str()?.to_owned())).collect();
    // Whoever works without a description of itself, also a person.
    agents.extend(works.keys().filter(|name| !named.contains(*name)).map(|name| json!({"key": name})));
    for agent in &mut agents {
        let mut own = works.remove(agent["key"].as_str().unwrap_or_default()).unwrap_or_default();
        agent["works_total"] = json!(own.len());
        own.truncate(WORKS_SHOWN);
        agent["works"] = json!(own);
    }
    Ok(json!({"agents": agents, "more": ask.after.is_some()}))
}

/// Which task gave each version of an artifact, with who worked on it and from what.
///
/// An agent can name any task as its evidence. So it counts only if that task took this version as its output in
/// the same commit. Not a precedent: the engine will answer this itself, and then this goes.
pub(crate) fn made(caller: &Caller, query: &str) -> Result<Value, Refused> {
    let key = field(query, "key").ok_or_else(|| Refused::invalid("say which artifact: `key` is missing"))?;
    let key = Key::parse(&key).map_err(|error| Refused::invalid(error.to_string()))?;
    let store = caller.store();
    let versions = block_on(store.history(std::slice::from_ref(&key), At::Latest))?.pop().unwrap_or_default();
    let scope = Key::parse(Task::SCOPE).map_err(|error| Refused::invalid(error.to_string()))?;
    let named = |record: &Record| {
        let mut sources =
            record.fact.evidence.iter().filter_map(|evidence| Key::parse(&evidence.source).ok());
        sources.find(|source| source.is_within(&scope))
    };
    let tasks: BTreeSet<Key> = versions.iter().filter_map(named).collect();
    let tasks: Vec<Key> = tasks.into_iter().collect();
    let histories: BTreeMap<Key, Vec<Record>> =
        tasks.iter().cloned().zip(block_on(store.history(&tasks, At::Latest))?).collect();
    let origin = |record: &Record| {
        let task = named(record)?;
        let steps = histories.get(&task)?;
        let pushed = steps.iter().position(|step| step.commit == record.commit)?;
        let output = Dependency { key: key.clone(), version: record.version };
        Task::read(&steps[pushed].fact).filter(|task| task.outputs.contains(&output))?;
        // The step before holds the claim, also if this push finished the task.
        let before = Task::read(&steps[pushed.checked_sub(1)?].fact)?;
        let State::Claimed(claim) = before.state else { return None };
        Some(json!({
            "version": record.version, "task": task, "title": before.title, "by": claim.by,
            "instance": claim.instance, "agent": claim.agent, "inputs": before.inputs,
        }))
    };
    let made: Vec<Value> = versions.iter().rev().filter_map(origin).collect();
    Ok(json!({"made": made}))
}

/// What changed last, the newest first, each thing once. It says from where to watch on.
pub(crate) fn activity(caller: &Caller, since: Option<CommitId>) -> Result<Value, Refused> {
    let (team, who, seen) = (&caller.workspace.team, &caller.who, &caller.workspace.seen);
    let mut last = CommitId(seen.load(Ordering::Relaxed));
    // The first time this goes through everything there is. After that, only through what is new.
    loop {
        let news = block_on(team.changed(who, last, PAGE))?;
        last = last.max(news.upto);
        if !news.more {
            break;
        }
    }
    seen.fetch_max(last.0, Ordering::Relaxed);

    // Whoever asks from after the end learns where the end is.
    let start = since.map_or(CommitId(last.0.saturating_sub(BACK)), |since| since.min(last));
    let (mut upto, mut changed, mut total) = (start, Vec::new(), 0);
    loop {
        let news = block_on(team.changed(who, upto, PAGE))?;
        upto = news.upto;
        total += news.changed.len();
        changed.extend(news.changed);
        let too_many = changed.len().saturating_sub(MOST_SHOWN);
        changed.drain(..too_many);
        if !news.more {
            break;
        }
    }
    let keys: Vec<Key> = changed.iter().map(|one| one.key.clone()).collect();
    let records = block_on(caller.store().get_many(&keys, At::Latest))?;
    let about: BTreeMap<Key, Value> =
        records.into_iter().flatten().map(|record| (record.key.clone(), about(&record))).collect();
    let line = |one: &ChangedFact| {
        let mut line = json!(one);
        if let (Some(line), Some(Value::Object(about))) = (line.as_object_mut(), about.get(&one.key)) {
            line.extend(about.clone());
        }
        line
    };
    let changed: Vec<Value> = changed.iter().rev().map(line).collect();
    Ok(json!({"changed": changed, "upto": upto, "since": start, "total": total}))
}

/// What a person calls a thing that changed, and how it stands.
fn about(record: &Record) -> Value {
    if let Some(task) = Task::read(&record.fact) {
        let (state, words) = match task.state {
            State::Open => ("open", None),
            State::Claimed(claim) => ("claimed", Some(claim.instance)),
            State::Waiting(why) => ("waiting", Some(why)),
            State::Done => ("done", None),
            State::Dropped(why) => ("dropped", Some(why)),
        };
        return json!({"is": "task", "title": task.title, "state": state, "words": words});
    }
    if let Some(Ok(review)) = Review::read(&record.fact) {
        let of = record.fact.rests_on.first();
        return json!({"is": "review", "act": review.act, "of": of, "words": record.fact.text});
    }
    match Artifact::read(&record.fact) {
        Some(artifact) => json!({"is": "artifact", "title": artifact.ok().map(|artifact| artifact.title)}),
        None => json!({"is": "fact"}),
    }
}

fn may_manage(caller: &Caller) -> Result<(), Refused> {
    if caller.who.role >= Role::Manage {
        return Ok(());
    }
    let message = "your key may not look after keys: ask a person whose key may manage";
    Err(Refused::new(StatusCode::FORBIDDEN, "forbidden", message))
}

/// The keys of the caller's own workspace. The server's file has those of all.
fn own_keys(server: &Server, caller: &Caller) -> Result<Vec<KeyLine>, Refused> {
    may_manage(caller)?;
    let mut keys = server.folder.keys().list()?;
    keys.retain(|key| key.workspace == caller.key.workspace);
    Ok(keys)
}

pub(crate) fn keys(server: &Server, caller: &Caller) -> Result<Value, Refused> {
    Ok(json!({"keys": own_keys(server, caller)?, "yours": caller.key.id}))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewKey {
    name: Key,
    role: Role,
    #[serde(default)]
    days: Option<u32>,
}

/// Makes a key. This answer is the only place where it stands.
pub(crate) fn add_key(server: &Server, caller: &Caller, new: &NewKey) -> Result<Value, Refused> {
    may_manage(caller)?;
    let (key, secret) = server.folder.keys().add(&caller.key.workspace, &new.name, new.role, new.days)?;
    Ok(json!({"key": key, "secret": secret}))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EndKey {
    id: String,
}

pub(crate) fn end_key(server: &Server, caller: &Caller, EndKey { id }: &EndKey) -> Result<Value, Refused> {
    let known = own_keys(server, caller)?.into_iter().any(|key| key.id == *id);
    if !known {
        return Err(Refused::not_found("there is no such key in this workspace: look at the list again"));
    }
    if *id == caller.key.id {
        return Err(Refused::invalid(
            "this is the key you are signed in with: sign in with another one that may manage, then end this one",
        ));
    }
    Ok(json!({"key": server.folder.keys().end(id)?}))
}

/// The person at the artifacts of their workspace.
pub(crate) fn desk(caller: &Caller) -> Desk<Guarded> {
    Desk::new(
        Arc::new(caller.store_for_reviews()),
        caller.key.name.to_string(),
        Arc::clone(&caller.workspace.room),
    )
}
