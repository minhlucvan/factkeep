//! The reads of tasks, runs, playbooks, tools and tips.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, Request, State};
use factkeep_contract::{Key, Word};
use factkeep_review::{BlockShown, words_shown};
use factkeep_team::shapes::{
    AcceptedAsk, AcceptedFact, AcceptedList, AllAlike, Beginning, BriefAsk, BriefShown, Briefs, DayAsk,
    Doubt, Inbox, JobAsk, JobShown, LeftAsk, LeftFact, LeftList, Line, MandateAsk, MandateInWords,
    MandateList, MandateStory, MyTasks, MyTasksAsk, PastDay, PlaybookLine, PlaybookList, PlaybooksAsk,
    PluginList, Queried, RunList, RunStory, RunsAsk, SeenBy, Story, Threads, ThreadsAsk, TipList, TipsAsk,
    ToolList, Tried, TryMandate, Waiting, WaitingAsk, Wants, Way, WayAsk,
};
use pollster::block_on;
use schemars::JsonSchema;
use serde::Serialize;

use crate::Server;
use crate::api::actions::jobs;
use crate::api::lists::Part;
use crate::api::reads::asked::asked;
use crate::api::reads::lists::{Lost, Named, whole, with_changes};
use crate::api::reads::{look, on};
use crate::api::unknown;
use crate::app::{Arrow, beside, desk};
use crate::caller::Caller;
use crate::comparing::name_changes;
use crate::listing::{PageLook, called, looks};
use crate::map::{RuleOnMap, rules_for};
use crate::members;
use crate::refused::Refused;
use crate::routes::{Answered, InboxAsk, Json, Nothing, PlaybookAsk, QueriedAsk, RunAsk, TaskAsk};
use crate::routes::{inbox_of, queried_after};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// Only what stands below this place is a policy.
const POLICIES: &str = "policies/";

pub(crate) async fn inbox(
    State(server): Here,
    Extension(caller): Asker,
    RawQuery(query): RawQuery,
) -> Answered<Inbox> {
    let InboxAsk { wait } = asked(query.as_deref().unwrap_or_default())?;
    Ok(Json(inbox_of(&server, &caller, wait).await?))
}

/// The tasks of whoever asks, as a person sees them.
pub(crate) async fn my_tasks(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<MyTasks> {
    on(server, &caller, query, |server, caller, ask: &MyTasksAsk| {
        // The login of a computer has the name of a person, and what they took for a day is for them alone.
        let seen = match caller.key.is_own() {
            true => server.folder.keys().seen_by(&caller.key.workspace, &caller.key.name)?,
            false => SeenBy::default(),
        };
        Ok(block_on(caller.workspace.team.my_tasks(&caller.who, &seen, ask))?)
    })
    .await
}

/// What a yes to one thing would change.
pub(crate) async fn today_one(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Waiting> {
    on(server, &caller, query, |_, caller, ask: &WaitingAsk| {
        caller.must_see(&ask.key)?;
        let mut waiting = block_on(caller.workspace.team.waiting(&caller.who, ask))?;
        as_shown(caller, &mut waiting)?;
        Ok(waiting)
    })
    .await
}

/// The small changes that wait and that this person can look at together.
pub(crate) async fn today_alike(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<AllAlike> {
    on(server, &caller, query, |server, caller, _: &Nothing| {
        let seen = match caller.key.is_own() {
            true => server.folder.keys().seen_by(&caller.key.workspace, &caller.key.name)?,
            false => SeenBy::default(),
        };
        let mut all = block_on(caller.workspace.team.alike(&caller.who, &seen))?;
        for group in &mut all.groups {
            group.of.retain(|one| caller.may_see(&one.one.what.key));
            group.of.iter_mut().try_for_each(|one| as_shown(caller, one))?;
        }
        all.groups.retain(|group| group.of.len() > 1);
        Ok(all)
    })
    .await
}

/// Leaves out what this person may not see, and says what is shown.
fn as_shown(caller: &Caller, waiting: &mut Waiting) -> Result<(), Refused> {
    waiting.reaches.retain(|one| caller.may_see(&one.key));
    waiting.from.retain(|one| caller.may_see(&one.key));
    waiting.holds_up.retain(|one| caller.may_see(&one.task));
    name_changes(caller, waiting)?;
    let what = &waiting.one.what;
    waiting.shown = match block_on(desk(caller).artifact(&what.key, Some(what.version), None)) {
        Ok(page) => Some(page.shown),
        // What a mandate left can be a plain fact. It is decided on by its version alone.
        Err(_) if waiting.one.kind == Wants::Stopped => None,
        Err(refused) => return Err(refused.into()),
    };
    Ok(())
}

/// A day of this person that is over.
pub(crate) async fn past_day(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<PastDay> {
    on(server, &caller, query, |_, caller, ask: &DayAsk| {
        Ok(block_on(caller.workspace.team.past_day(&caller.who, ask))?)
    })
    .await
}

/// The briefs of whoever asks whose pages are not chosen yet.
pub(crate) async fn briefs(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Briefs> {
    on(server, &caller, query, |server, caller, _: &Nothing| {
        let mut briefs = block_on(caller.workspace.team.briefs(&caller.who))?;
        members::all_heard_of(server, caller, &mut briefs.briefs)?;
        Ok(briefs)
    })
    .await
}

/// How far a brief is.
pub(crate) async fn brief(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<BriefShown> {
    on(server, &caller, query, |server, caller, ask: &BriefAsk| {
        let shown = block_on(caller.workspace.team.brief(&caller.who, ask))?;
        members::heard_of(server, caller, shown)
    })
    .await
}

/// A job with its plan and its tasks.
pub(crate) async fn job(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<JobShown> {
    on(server, &caller, query, |server, caller, ask: &JobAsk| jobs::whole(server, caller, ask)).await
}

/// The threads of a page.
pub(crate) async fn threads(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Threads> {
    on(server, &caller, query, |server, caller, ask: &ThreadsAsk| members::threads(server, caller, ask)).await
}

/// One task, how it came to be, what follows from it, and what its picture needs.
#[derive(JsonSchema, Serialize)]
pub(crate) struct TaskStory {
    #[serde(flatten)]
    story: Story,
    /// What else a task below it waits for, at most 200.
    beside: Vec<Line>,
    /// How many of those were left out.
    beside_more: usize,
    /// Which of all these tasks comes before which.
    arrows: Vec<Arrow>,
}

pub(crate) async fn task(
    State(server): Here,
    Extension(caller): Asker,
    RawQuery(query): RawQuery,
) -> Answered<TaskStory> {
    let TaskAsk { task } = asked(query.as_deref().unwrap_or_default())?;
    let work = move |caller: &Caller| {
        let story = block_on(caller.workspace.team.task(&caller.who, &task))?;
        let (beside, arrows, beside_more) = beside(caller, &story)?;
        Ok(TaskStory { story, beside, beside_more, arrows })
    };
    Ok(Json(caller.run(&server, work).await?))
}

pub(crate) async fn runs(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<RunList>> {
    whole(server, &caller, query, Lost::Tasks, |_, caller, ask: &RunsAsk| {
        Ok(block_on(caller.workspace.team.runs(&caller.who, ask))?)
    })
    .await
}

pub(crate) async fn run(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<RunStory> {
    look(&server, &caller, query, |space, who, RunAsk { run }| block_on(space.team.run(who, &run))).await
}

pub(crate) async fn playbooks(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<PlaybookList>> {
    whole(server, &caller, query, Lost::Others, |_, caller, ask: &PlaybooksAsk| {
        Ok(block_on(caller.workspace.team.playbooks(&caller.who, ask))?)
    })
    .await
}

pub(crate) async fn playbook(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<PlaybookLine> {
    look(&server, &caller, query, |space, who, PlaybookAsk { key }| block_on(space.team.playbook(who, &key)))
        .await
}

pub(crate) async fn mandates(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<MandateList>> {
    whole(server, &caller, query, Lost::Others, |_, caller, Nothing {}| {
        Ok(block_on(caller.workspace.team.mandates(&caller.who))?)
    })
    .await
}

pub(crate) async fn accepted(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<AcceptedRead>> {
    whole(server, &caller, query, Lost::Others, |_, caller, ask: &AcceptedAsk| {
        let AcceptedList { accepted, total } = block_on(caller.workspace.team.accepted(&caller.who, ask))?;
        Ok(AcceptedRead { accepted: with_changes(caller, accepted, |one| &one.what)?, total })
    })
    .await
}

/// One mandate as a person sees it, with what else stands beside it.
#[derive(JsonSchema, Serialize)]
pub(crate) struct MandateRead {
    #[serde(flatten)]
    story: MandateStory,
    /// What people call the places and pages in its words, by key.
    called: BTreeMap<Key, String>,
    /// The words of the approved version and of the one that waits, as blocks to read.
    #[serde(skip_serializing_if = "Option::is_none")]
    now_words: Option<Vec<BlockShown>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_words: Option<Vec<BlockShown>>,
    /// The policies that hold where it works. Whether they fit, nobody says here.
    policies: Vec<RuleOnMap>,
    /// The signs of these policies. One that is not named here has the plain sign.
    looks: BTreeMap<Key, PageLook>,
    /// How many more there are.
    more_policies: usize,
    /// What a yes to the version that waits has to give as `shown`, so that nobody approves what they did not see.
    #[serde(skip_serializing_if = "Option::is_none")]
    shown: Option<String>,
}

pub(crate) async fn mandate(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<MandateRead> {
    on(server, &caller, query, |server, caller, ask: &MandateAsk| {
        let story = block_on(caller.workspace.team.mandate(&caller.who, ask))?;
        let read = |one: &Option<MandateInWords>| words_shown(&one.as_ref()?.about.as_ref()?.text);
        let (now_words, next_words) = (read(&story.now), read(&story.next));
        let both = [&story.now, &story.next].into_iter().flatten();
        let words =
            both.flat_map(|one| one.words.iter().chain(one.checks.iter().flat_map(|check| &check.says)));
        let place = |word: &Word| match word {
            Word::Place(key) => Some(key.clone()),
            Word::Text(_) | Word::Day(_) => None,
        };
        let called = called(caller, &words.filter_map(place).collect());
        let scope = story.line.says.as_ref().and_then(|says| says.covers.scope.clone());
        let is_policy = |key: &Key| key.as_str().starts_with(POLICIES);
        let now = server.clock()();
        let (policies, more_policies) = rules_for(caller, scope.as_ref(), now, is_policy)?;
        let looks = looks(caller, &policies.iter().map(|one| one.key.clone()).collect())?;
        let shown = match story.line.waits {
            Some(waits) => {
                let desk = desk(caller);
                Some(block_on(desk.artifact(&story.line.mandate, Some(waits), None))?.shown)
            }
            None => None,
        };
        Ok(MandateRead { story, called, now_words, next_words, policies, looks, more_policies, shown })
    })
    .await
}

/// The changes that a mandate left, each with what is different.
#[derive(JsonSchema, Serialize)]
pub(crate) struct LeftRead {
    /// The newest first, at most 500.
    left: Vec<Named<LeftFact>>,
    /// How many there are.
    total: usize,
}

pub(crate) async fn left(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<LeftRead>> {
    whole(server, &caller, query, Lost::Others, |_, caller, ask: &LeftAsk| {
        let LeftList { left, total } = block_on(caller.workspace.team.left(&caller.who, ask))?;
        Ok(LeftRead { left: with_changes(caller, left, |one| &one.what)?, total })
    })
    .await
}

pub(crate) async fn way(State(server): Here, Extension(caller): Asker, query: RawQuery) -> Answered<Way> {
    look(&server, &caller, query, |space, who, ask: WayAsk| block_on(space.team.way(who, &ask))).await
}

/// What a mandate would have done, with the signs of the pages about which it would have been wrong.
#[derive(JsonSchema, Serialize)]
pub(crate) struct TriedRead {
    #[serde(flatten)]
    tried: Tried,
    /// One that is not named here has the plain sign.
    looks: BTreeMap<Key, PageLook>,
}

pub(crate) async fn try_mandate(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<TriedRead> {
    let ask: TryMandate = unknown::content(request.into_body()).await?;
    let work = move |caller: &Caller| {
        let tried = block_on(caller.workspace.team.try_mandate(&caller.who, &ask))?;
        let looks = looks(caller, &tried.mistakes.iter().map(|one| one.what.key.clone()).collect())?;
        Ok(TriedRead { tried, looks })
    };
    // It reads the history of every fact, so that of a program stands in the line of the searches.
    Ok(Json(caller.read_all(&server, work).await?))
}

pub(crate) async fn tools(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<ToolList>> {
    whole(server, &caller, query, Lost::Others, |_, caller, Nothing {}| {
        Ok(block_on(caller.workspace.team.tools(&caller.who))?)
    })
    .await
}

pub(crate) async fn tool_answer(
    State(server): Here,
    Extension(caller): Asker,
    RawQuery(query): RawQuery,
) -> Answered<Queried> {
    let QueriedAsk { task, wait } = asked(query.as_deref().unwrap_or_default())?;
    Ok(Json(queried_after(&server, &caller, task, wait).await?))
}

pub(crate) async fn plugins(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<PluginList>> {
    whole(server, &caller, query, Lost::Others, |_, caller, Nothing {}| {
        Ok(block_on(caller.workspace.team.plugins(&caller.who))?)
    })
    .await
}

/// What a mandate accepted, each with what is different.
#[derive(JsonSchema, Serialize)]
pub(crate) struct AcceptedRead {
    /// The newest first, at most 500.
    accepted: Vec<Named<AcceptedFact>>,
    /// How many there are.
    total: usize,
}

/// What agents learned, by key, and what rests on a tip that turned out to be wrong.
#[derive(JsonSchema, Serialize)]
pub(crate) struct TipsRead {
    #[serde(flatten)]
    list: TipList,
    /// The results that a person should look at again, whatever scope was asked for.
    doubted: Vec<Doubt>,
}

pub(crate) async fn tips(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<TipsRead>> {
    whole(server, &caller, query, Lost::Others, |_, caller, ask: &TipsAsk| {
        let (team, who) = (&caller.workspace.team, &caller.who);
        let doubted = block_on(team.doubted(who))?;
        Ok(TipsRead { list: block_on(team.tips(who, ask))?, doubted })
    })
    .await
}

pub(crate) async fn beginning(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Beginning> {
    look(&server, &caller, query, |space, who, Nothing {}| block_on(space.team.beginning(who))).await
}
