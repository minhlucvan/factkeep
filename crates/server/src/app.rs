//! What the pages of the web app ask for, besides artifacts and what agents can ask for too.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};

use axum::http::StatusCode;
use factkeep_contract::wire::MOST_KEYS;
use factkeep_contract::{
    Act, Artifact, At, CommitId, Key, Member, Record, Review, Stands, State, Store, Task, Tip,
};
use factkeep_review::{Answer, Asked, Checked, Desk, OnlyPeople, field};
use factkeep_team::shapes::{
    BoardAsk, ChangedFact, Decided, Doubt, Judge, Judged, Line, Origin, PluginLine, Reach, Role, Stage,
    Story, TipLine, TipsAsk,
};
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::caller::Caller;
use crate::keys::{Change, KeyLine};
use crate::refused::Refused;
use crate::workspace::Guarded;
use crate::{Server, listing, login, start};

/// How many commits back the activity begins, and how many changes it shows at most.
const BACK: u64 = 200;
const MOST_SHOWN: usize = 200;
const PAGE: usize = 1_000;
/// How many tasks in work are looked at, and how many are named for each agent.
const MOST_WORKS: usize = 2_000;
const WORKS_SHOWN: usize = 20;
/// How many tasks beside a chain are read. A picture is only drawn of fewer.
const MOST_BESIDE: usize = 200;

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
    /// How many tasks that a follower also waits for were left out.
    more: usize,
}

/// One task that comes before another.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Arrow {
    /// The first.
    from: Key,
    /// The one after it.
    to: Key,
    /// Whether the work of the first asked for the second. Otherwise the second waits for the first.
    asked: bool,
}

pub(crate) fn chain(caller: &Caller, ChainAsk { task }: ChainAsk) -> Result<Value, Refused> {
    let story = block_on(caller.workspace.team.task(&caller.who, &task))?;
    let (beside, arrows, more) = beside(caller, &story)?;
    let known = story.above.iter().chain(&story.below).chain(&beside).chain([&story.line.line]);
    let lines: BTreeMap<Key, Line> = known.map(by_key).collect();
    let tasks = read_tasks(caller, lines.keys())?;
    // In the order in which they were asked for.
    let mut lines: Vec<Line> = lines.into_values().collect();
    lines.sort_by_key(|line| tasks.get(&line.key).map(|task| (task.asked_at, task.number)));
    Ok(json!(Chain { story, lines, arrows, more }))
}

/// What the tasks below one also wait for, which of all of them comes before which, and how many were left out.
pub(crate) fn beside(caller: &Caller, story: &Story) -> Result<(Vec<Line>, Vec<Arrow>, usize), Refused> {
    let known = story.above.iter().chain(&story.below).chain([&story.line.line]);
    let mut lines: BTreeMap<Key, Line> = known.map(by_key).collect();
    let mut tasks = read_tasks(caller, lines.keys())?;
    // What a follower also waits for is no ancestor of this task. Without it the follower would seem ready.
    let others: BTreeSet<&Key> =
        story.below.iter().filter_map(|line| tasks.get(&line.key)).flat_map(|task| &task.after).collect();
    let mut others: Vec<Key> = others.into_iter().filter(|key| !lines.contains_key(key)).cloned().collect();
    let more = others.len().saturating_sub(MOST_BESIDE);
    others.truncate(MOST_BESIDE);
    let mut beside = Vec::new();
    for key in &others {
        // It is there: nobody can wait for a task that is not.
        let line = block_on(caller.workspace.team.task(&caller.who, key))?.line.line;
        lines.insert(key.clone(), line.clone());
        beside.push(line);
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
    Ok((beside, arrows, more))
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

/// Every agent: whose it is, its versions, and what its instances work on now.
pub(crate) fn agents(server: &Server, caller: &Caller, desk: &Desk<Guarded>) -> Result<Value, Refused> {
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
    let owners = server.folder.keys().owners(&caller.key.workspace)?;
    let good = server.folder.keys().good_ones(&caller.key.workspace)?;
    let with_a_key = || good.iter().filter(|line| line.is_agent());
    let by_hand: BTreeSet<&str> =
        with_a_key().filter(|line| line.parent.is_none()).map(|line| line.name.as_str()).collect();
    let mut agents: Vec<Value> = known.into_iter().map(|one| json!(one)).collect();
    let named: BTreeSet<String> =
        agents.iter().filter_map(|agent| Some(agent["key"].as_str()?.to_owned())).collect();
    // Whoever works or has a key, without a description of itself. One who works may also be a person.
    let others: BTreeSet<&str> =
        works.keys().map(String::as_str).chain(with_a_key().map(|line| line.name.as_str())).collect();
    agents.extend(others.into_iter().filter(|name| !named.contains(*name)).map(|name| json!({"key": name})));
    for agent in &mut agents {
        let name = agent["key"].as_str().unwrap_or_default().to_owned();
        let owner = owners.get(&name);
        agent["owner"] = json!(owner);
        agent["by_hand"] = json!(owner.is_none() && by_hand.contains(name.as_str()));
        let mut own = works.remove(&name).unwrap_or_default();
        agent["works_total"] = json!(own.len());
        own.truncate(WORKS_SHOWN);
        agent["works"] = json!(own);
    }
    Ok(json!({"agents": agents, "more": ask.after.is_some()}))
}

/// What agents learned in one scope or anywhere: each tip with the words of a newer version that waits, and with
/// the owners of the agents that used it.
pub(crate) fn tips(server: &Server, caller: &Caller, query: &str) -> Result<Value, Refused> {
    let scope = field(query, "scope").filter(|scope| !scope.is_empty()).map(|scope| Key::parse(&scope));
    let scope = scope
        .transpose()
        .map_err(|error| Refused::invalid(format!("`scope` names a place such as prices: {error}")))?;
    let mut all = block_on(caller.workspace.team.tips(&caller.who, &TipsAsk::default()))?.tips;
    // The choice names every scope that has some, whichever is chosen.
    let mut scopes: BTreeMap<&str, usize> = BTreeMap::new();
    for line in &all {
        if let Some(scope) = scope_of(&line.key) {
            *scopes.entry(scope).or_default() += 1;
        }
    }
    let scopes = json!(scopes);
    all.retain(|line| scope.as_ref().is_none_or(|scope| line.key.is_within(scope)));
    // What waits for a decision comes first, and the rest stays in the order of the keys.
    all.sort_by_key(|line| line.reach != Reach::Shadow && line.waits.is_none());
    let waiting: Vec<Key> =
        all.iter().filter(|line| line.waits.is_some()).map(|line| line.key.clone()).collect();
    let histories = block_on(caller.store().history(&waiting, At::Latest))?;
    let histories: BTreeMap<Key, Vec<Record>> = waiting.into_iter().zip(histories).collect();
    let owners = server.folder.keys().owners(&caller.key.workspace)?;
    let shown = |line: &TipLine| {
        let versions = histories.get(&line.key).into_iter().flatten();
        let newer = versions.filter(|record| Some(record.version) == line.waits).find_map(|record| {
            let by = record.by.agent.as_ref().or(record.by.person.as_ref());
            let tip = Tip::read(&record.fact)?.ok()?;
            Some(json!({"version": record.version, "by": by, "tip": tip}))
        });
        let used_by = line.used_by.iter();
        let used_by: Vec<Value> = used_by
            .map(|(name, tasks)| json!({"name": name, "tasks": tasks, "owner": owners.get(name)}))
            .collect();
        let mut shown = json!(line);
        shown["newer"] = json!(newer);
        shown["used_by"] = json!(used_by);
        shown
    };
    Ok(json!({"tips": all.iter().map(shown).collect::<Vec<_>>(), "scopes": scopes}))
}

/// The scope that a tip lies in. `None` if it is for the whole workspace.
fn scope_of(book: &Key) -> Option<&str> {
    let (folder, _) = book.as_str().rsplit_once('/')?;
    folder.strip_suffix(Tip::FOLDER)?.strip_suffix('/')
}

/// The bundles of tools, with what waits for a decision first.
pub(crate) fn plugins(caller: &Caller) -> Result<Value, Refused> {
    let mut all = block_on(caller.workspace.team.plugins(&caller.who))?;
    let waits =
        |line: &PluginLine| line.versions.last().is_some_and(|version| version.state == Judged::Waiting);
    all.plugins.sort_by_key(|line| !waits(line));
    Ok(json!(all))
}

/// Every result that a person should look at again, with the tip that a person refused.
pub(crate) fn doubts(caller: &Caller) -> Result<Value, Refused> {
    Ok(json!({"doubted": block_on(caller.workspace.team.doubted(&caller.who))?}))
}

/// A name from an address, as a key.
pub(crate) fn key(name: &str) -> Result<Key, Refused> {
    Key::parse(name).map_err(|error| Refused::invalid(error.to_string()))
}

/// Which tasks made a page.
#[derive(JsonSchema, Serialize)]
pub(crate) struct MadeBy {
    pub(crate) made: Vec<FromTask>,
    /// The versions whose task used a tip that a person refused later.
    doubted: Vec<Doubt>,
}

/// A version and the task that made it.
#[derive(JsonSchema, Serialize)]
pub(crate) struct FromTask {
    #[serde(flatten)]
    pub(crate) origin: Origin,
    /// The title of the task.
    pub(crate) title: Option<String>,
}

/// Which task gave each version of an artifact, with who worked on it and from what, and which versions are in doubt.
pub(crate) fn made(caller: &Caller, key: &Key) -> Result<MadeBy, Refused> {
    let origins = block_on(caller.workspace.team.made_by(&caller.who, key))?;
    let tasks = read_tasks(caller, origins.iter().map(|origin| &origin.task))?;
    let made = origins.into_iter().map(|origin| {
        let title = tasks.get(&origin.task).map(|task| task.title.clone());
        FromTask { origin, title }
    });
    let made = made.collect();
    let mut doubted = block_on(caller.workspace.team.doubted(&caller.who))?;
    doubted.retain(|doubt| doubt.result.key == *key);
    Ok(MadeBy { made, doubted })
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

/// What shall be named.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct NamesAsk {
    /// Words that can be keys. Whatever is none, or names nothing here, is left out of the answer.
    keys: Vec<String>,
}

/// What people call things, by key. What has no name of its own is left out.
#[derive(JsonSchema, Serialize)]
pub(crate) struct NamesShown {
    names: BTreeMap<String, String>,
}

/// What people call each of these things of the workspace.
pub(crate) fn names(caller: &Caller, ask: &NamesAsk) -> Result<NamesShown, Refused> {
    if ask.keys.len() > MOST_NAMES {
        return Err(Refused::invalid(format!("ask for at most {MOST_NAMES} names at once")));
    }
    let keys: Vec<Key> = ask.keys.iter().filter_map(|key| Key::parse(key).ok()).collect();
    let records = block_on(caller.store().get_many(&keys, At::Latest))?;
    let named = records.into_iter().flatten().filter_map(|record| {
        let title = about(&record)["title"].as_str()?.trim().to_owned();
        (!title.is_empty()).then(|| (record.key.to_string(), title))
    });
    let mut names: BTreeMap<String, String> = named.collect();
    // An approved mandate keeps its name until a person says yes to another one.
    let approved = block_on(caller.workspace.team.mandate_titles(&keys.into_iter().collect()))?;
    names.extend(approved.into_iter().map(|(key, title)| (key.to_string(), title)));
    Ok(NamesShown { names })
}

/// How many names one page can ask for at once.
const MOST_NAMES: usize = 100;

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

/// Whether this key looks after the space. Making keys and giving rights are fixed rules, and the refusal says so.
fn may_manage(caller: &Caller) -> Result<(), Refused> {
    if caller.who.role >= Role::Manage {
        return Ok(());
    }
    let next = "your key may not look after keys. Ask a person whose key may manage";
    Err(Refused::only_people(OnlyPeople::GiveKeys, next))
}

/// The keys of the caller's own workspace. The server's file has those of all.
fn own_keys(server: &Server, caller: &Caller) -> Result<Vec<KeyLine>, Refused> {
    may_manage(caller)?;
    let mut keys = server.folder.keys().list()?;
    keys.retain(|key| key.workspace == caller.key.workspace);
    Ok(keys)
}

/// The keys of a space. None of them can be used to ask for anything.
#[derive(JsonSchema, Serialize)]
pub(crate) struct KeyList {
    keys: Vec<KeyShown>,
    /// The one that asks.
    yours: String,
}

#[derive(JsonSchema, Serialize)]
pub(crate) struct KeyShown {
    #[serde(flatten)]
    line: KeyLine,
    /// `person`, `computer` or `agent`.
    kind: &'static str,
}

pub(crate) fn key_list(server: &Server, caller: &Caller) -> Result<KeyList, Refused> {
    let shown = |line: KeyLine| KeyShown { kind: line.kind(), line };
    let keys = own_keys(server, caller)?.into_iter().map(shown).collect();
    Ok(KeyList { keys, yours: caller.key.id.clone() })
}

pub(crate) fn keys(server: &Server, caller: &Caller) -> Result<Value, Refused> {
    Ok(json!(key_list(server, caller)?))
}

/// A key to make by hand.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewKey {
    /// Who holds it, such as `people/ana`.
    name: Key,
    /// What it may do.
    role: Role,
    /// After how many days it ends by itself. Without it, never.
    #[serde(default)]
    days: Option<u32>,
}

/// Makes a key. This answer is the only place where it stands.
pub(crate) fn add_key(server: &Server, caller: &Caller, new: &NewKey) -> Result<MadeKey, Refused> {
    may_manage(caller)?;
    if new.name.as_str().starts_with("agents/") {
        login::has_a_yes(server, caller, &new.name)?;
    }
    let earlier = server.folder.had_one(&caller.key.workspace, &new.name)?;
    let (key, secret) = server.folder.keys().add(&caller.key.workspace, &new.name, new.role, new.days)?;
    Ok(MadeKey { key, secret, earlier })
}

/// A key that was made by hand.
#[derive(JsonSchema, Serialize)]
pub(crate) struct MadeKey {
    key: KeyLine,
    /// What to send as the key. It is shown only here.
    secret: String,
    /// What to know before somebody gets it, if this name had a key before.
    #[serde(skip_serializing_if = "Option::is_none")]
    earlier: Option<String>,
}

/// Which key shall end.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct EndKey {
    /// As `keys` lists it.
    id: String,
}

/// A key that ended.
#[derive(JsonSchema, Serialize)]
pub(crate) struct EndedKey {
    key: KeyLine,
}

pub(crate) fn end_key(server: &Server, caller: &Caller, EndKey { id }: &EndKey) -> Result<EndedKey, Refused> {
    let known = own_keys(server, caller)?.into_iter().any(|key| key.id == *id);
    if !known {
        return Err(Refused::not_found("there is no such key in this workspace: look at the list again"));
    }
    if *id == caller.key.id {
        return Err(Refused::invalid(
            "this is the key you are signed in with: sign in with another one that may manage, then end this one",
        ));
    }
    let keys = server.folder.keys();
    done(keys.end_other(&caller.key, id)?)?;
    Ok(EndedKey { key: keys.end(id)? })
}

/// Which agent shall start.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartAsk {
    /// Such as `agents/researcher`.
    agent: Key,
}

/// What a person pastes to start an agent.
#[derive(JsonSchema, Serialize)]
pub(crate) struct StartText {
    agent: Key,
    /// The words. They hold no key.
    text: String,
}

/// The text that a person pastes to start an agent. It holds no key.
pub(crate) fn start_text(
    server: &Server,
    caller: &Caller,
    StartAsk { agent }: &StartAsk,
    address: &str,
) -> Result<StartText, Refused> {
    let name = agent.as_str().strip_prefix("agents/").ok_or_else(|| {
        Refused::invalid(format!("`{agent}` is not the name of an agent: use one such as agents/researcher"))
    })?;
    login::has_a_yes(server, caller, agent)?;
    let space = server.folder.keys().title(&caller.key.workspace)?;
    Ok(StartText { agent: agent.clone(), text: start::agent(address, &space, name) })
}

/// Everyone who has a good key.
#[derive(JsonSchema, Serialize)]
pub(crate) struct MemberList {
    members: Vec<MemberLine>,
}

impl MemberList {
    /// The people among them. A person has no standing.
    pub(crate) fn people(self) -> impl Iterator<Item = Key> {
        self.members.into_iter().filter(|line| line.stands.is_none()).map(|line| line.name)
    }
}

/// One person or agent.
#[derive(JsonSchema, Serialize)]
pub(crate) struct MemberLine {
    /// Such as `people/ana`.
    name: Key,
    /// The most that a key of theirs allows.
    role: Role,
    /// How an agent stands. A person has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    stands: Option<Stands>,
}

/// Everyone in the workspace who has a good key, and what each may do.
pub(crate) fn members(server: &Server, caller: &Caller) -> Result<Value, Refused> {
    Ok(json!(member_list(server, caller)?))
}

pub(crate) fn member_list(server: &Server, caller: &Caller) -> Result<MemberList, Refused> {
    let mut members: BTreeMap<Key, Role> = BTreeMap::new();
    for line in server.folder.keys().good_ones(&caller.key.workspace)? {
        members.entry(line.name).and_modify(|role| *role = line.role.max(*role)).or_insert(line.role);
    }
    let agents: Vec<(Key, Key)> =
        members.keys().filter_map(|name| Some((name.clone(), Member::key(name)?))).collect();
    let decided: Vec<Key> = agents.iter().map(|(_, at)| at.clone()).collect();
    let mut stands = BTreeMap::new();
    for (names, keys) in agents.chunks(MOST_KEYS).zip(decided.chunks(MOST_KEYS)) {
        for ((name, _), record) in names.iter().zip(caller.store().read(keys, At::Latest)?) {
            let member = record.and_then(|record| Member::read(&record.fact));
            stands.insert(name.clone(), member.map_or(Stands::Team, |member| member.stands));
        }
    }
    let members = members.into_iter();
    let members = members.map(|(name, role)| MemberLine { stands: stands.remove(&name), name, role });
    Ok(MemberList { members: members.collect() })
}

/// The people whose key lets them approve, by name.
pub(crate) fn approvers(server: &Server, caller: &Caller) -> Result<Vec<Key>, Refused> {
    let is_one = |line: &MemberLine| line.stands.is_none() && line.role >= Role::Approve;
    Ok(member_list(server, caller)?.members.into_iter().filter(is_one).map(|line| line.name).collect())
}

/// What a person may do from now on.
#[derive(Clone, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewRole {
    /// The person, such as `people/ana`.
    name: Key,
    /// What they may do.
    role: Role,
}

/// Says what a person may do here from now on.
pub(crate) fn set_role(server: &Server, caller: &Caller, new: &NewRole) -> Result<NewRole, Refused> {
    may_manage(caller)?;
    let NewRole { name, role } = new;
    if !name.as_str().starts_with("people/") {
        return Err(Refused::invalid(format!(
            "`{name}` is no person: what an agent may do stands in its handbook, which a person approves"
        )));
    }
    done(server.folder.keys().set_role(&caller.key, name, *role)?)?;
    Ok(new.clone())
}

fn done(change: Change) -> Result<(), Refused> {
    match change {
        Change::Done => Ok(()),
        Change::Unknown => {
            Err(Refused::not_found("nobody in this space has this name or key: look at the list again"))
        }
        Change::Lost => Err(Refused::new(
            StatusCode::FORBIDDEN,
            "forbidden",
            "you do not look after this space any more: ask a person who does",
        )),
        Change::LastOne(other) => {
            let first = other.map_or("let someone else in and give them".into(), |name| {
                format!("give someone else, such as `{name}`,")
            });
            let help = format!("nobody else looks after this space: first {first} the role `manage`");
            Err(Refused::new(StatusCode::CONFLICT, "last_one", help))
        }
    }
}

/// A decision or a comment of a person. The page's own checks come first, and then the team writes it, but only if
/// nothing that was checked has moved since.
pub(crate) fn review(caller: &Caller, desk: &Desk<Guarded>, asked: Asked<'_>) -> Result<Answer, Refused> {
    may_review(caller)?;
    let checked = match block_on(desk.checked(asked.path == "/api/decide", asked.body)) {
        Ok(Some(checked)) => checked,
        Ok(None) => return Ok(Answer::json(&json!({}))),
        Err(answer) => return Ok(answer),
    };
    let judge = judge(checked);
    let done = block_on(caller.workspace.team.review(&caller.who, &judge))?;
    Ok(Answer::json(&if judge.act == Act::Comment { json!({"key": done.at.key}) } else { json!({}) }))
}

/// A decision or a comment that names a page by itself. If the asker says what was shown, the checks of the page come
/// first, as in the app. `None` if it was decided like that already.
pub(crate) fn judged(caller: &Caller, shown: Option<&str>, judge: Judge) -> Result<Option<Decided>, Refused> {
    let Some(judge) = as_it_was_shown(caller, shown, judge)? else { return Ok(None) };
    Ok(Some(block_on(caller.workspace.team.review(&caller.who, &judge))?))
}

/// The same with what must not have moved, if the page is still what was on the screen. `None` if it is decided like that
/// already.
pub(crate) fn as_it_was_shown(
    caller: &Caller,
    shown: Option<&str>,
    mut judge: Judge,
) -> Result<Option<Judge>, Refused> {
    if let Some(shown) = shown {
        let Judge { key, saw, act, text, at, place, leave, .. } = &judge;
        let (decides, says_where) = (*act != Act::Comment, place.is_some() || *leave);
        let mut said = json!({"key": key, "version": saw, "shown": shown, "words": text, "at": at});
        if decides {
            said["act"] = json!(act);
        }
        match block_on(desk(caller).checked(decides, said.to_string().as_bytes())) {
            Ok(Some(checked)) => judge.unmoved = checked.unmoved,
            // Where a draft goes is more than the yes that it has, so the team looks whether that still can be said.
            Ok(None) if says_where => {}
            Ok(None) => return Ok(None),
            Err(answer) => return Err(of_page(&answer)),
        }
    }
    Ok(Some(judge))
}

/// The refusal of the page for decisions, with a word for a program.
pub(crate) fn of_page(answer: &Answer) -> Refused {
    let said: Value = serde_json::from_slice(&answer.body).unwrap_or_default();
    let problem = said["problem"].as_str().unwrap_or("the page cannot be judged now: look at it again");
    match answer.status {
        404 => Refused::not_found(problem),
        409 => Refused::new(StatusCode::CONFLICT, "conflict", problem),
        500.. => Refused::broken(problem),
        _ => Refused::invalid(problem),
    }
}

/// The same for the team, with all that must not have moved.
fn judge(Checked { key, version, act, words, at, unmoved }: Checked) -> Judge {
    Judge { key, saw: version, act, text: words, at, unmoved, place: None, leave: false }
}

pub(crate) fn may_review(caller: &Caller) -> Result<(), Refused> {
    if caller.who.role >= Role::Approve {
        return Ok(());
    }
    let message = "your key may not decide or comment here: ask a person whose key may approve";
    Err(Refused::new(StatusCode::FORBIDDEN, "forbidden", message))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SettleAsk {
    key: Key,
}

pub(crate) fn settle(caller: &Caller, SettleAsk { key }: &SettleAsk) -> Result<Value, Refused> {
    may_review(caller)?;
    block_on(caller.workspace.team.settle(&caller.who, key))?;
    Ok(json!({}))
}

/// The person at the artifacts of their workspace. The desk only reads here: what a person does is written by the team.
pub(crate) fn desk(caller: &Caller) -> Desk<Guarded> {
    let desk =
        Desk::new(Arc::new(caller.store()), caller.key.name.to_string(), Arc::clone(&caller.workspace.room));
    let caller = caller.clone();
    // A page can have many links, and all of them start at the same place.
    let places: Mutex<BTreeMap<Key, Option<Key>>> = Mutex::default();
    desk.with_names(Arc::new(move |record, page, to, words| {
        let mut places = places.lock().unwrap_or_else(PoisonError::into_inner);
        let place = places.entry(record.key.clone());
        let place = place.or_insert_with(|| listing::draft_place(&caller, &record.key));
        listing::names_its_page(&caller, record, page, place.as_ref(), to, words)
    }))
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{Act, Dependency, Key, Version};
    use factkeep_review::Checked;

    use super::judge;

    /// The race itself is in the tests of the program. This one never depends on the moment.
    #[test]
    fn the_team_learns_what_must_not_move() {
        let key = Key::parse("spend/search").unwrap();
        let unmoved = vec![Dependency::new(key.clone(), Version(3))];
        let words = String::new();
        let checked = Checked {
            key,
            version: Version(2),
            act: Act::Approve,
            words,
            at: None,
            unmoved: unmoved.clone(),
        };
        let judge = judge(checked);
        assert_eq!((judge.saw, judge.unmoved), (Version(2), unmoved));
    }
}
