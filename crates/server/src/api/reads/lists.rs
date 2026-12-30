//! The reads that give a list part by part.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, Request, State};
use factkeep_contract::{
    CommitId, Dependency, Key, Lock, Marks, Run, Task, Timestamp, Unreadable, place_of_views,
};
use factkeep_team::shapes::{
    Aside, BoardAsk, BoardLine, BriefShown, ChangedFact, JournalAsk, JournalEntry, KindList, Line,
    MandateDay, Mentioned, NeedsYes, News, Sampled, Stage, TaskIs, Under, ViewInNeed, WaitsForMe,
};
use pollster::block_on;
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::api::lists::{Part, Question, cut, few};
use crate::api::reads::changed::{Before, ChangedPage, Seen, Wrote, what_changed};
use crate::api::reads::{on, search};
use crate::api::unknown;
use crate::caller::Caller;
use crate::collection::{self, AskRows, Rows, RowsAsk};
use crate::graph::{self, Graph, GraphAsk};
use crate::listing::{self, FindAsk, FoundPages, PageLook, Places, PlacesAsk, called, looks};
use crate::map::{self, Map, MapAsk};
use crate::refused::Refused;
use crate::routes::{Answered, Json, Nothing, is_here};
use crate::trash::{self, ThrownPages, TrashAsk};
use crate::{Server, members};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// What nobody can read and may belong to a list. What it was, nobody can say.
#[derive(Clone, Copy)]
pub(crate) enum Lost {
    /// The list comes from somewhere else, or whatever is wrong is refused.
    Nothing,
    /// Tasks and what belongs to them.
    Tasks,
    /// Everything but these.
    Others,
    /// Both.
    All,
}

/// Locks and marks are for the server alone.
pub(crate) fn is_kept(key: &Key) -> bool {
    [Lock::SCOPE, Marks::SCOPE].iter().any(|scope| is_below(key, scope))
}

fn is_below(key: &Key, scope: &str) -> bool {
    key.as_str().strip_prefix(scope).is_some_and(|rest| rest.starts_with('/'))
}

impl Lost {
    /// Asks what the last look at the space found, so call it after the work.
    fn of(self, caller: &Caller) -> Vec<Unreadable> {
        let is_task = |key: &Key| [Task::SCOPE, Run::SCOPE].iter().any(|scope| is_below(key, scope));
        let mut bad = match self {
            Self::Nothing => return Vec::new(),
            Self::Tasks | Self::Others | Self::All => caller.workspace.team.unreadable(),
        };
        bad.retain(|one| {
            let is_wanted = match self {
                Self::Tasks => is_task(&one.key),
                Self::Others => !is_task(&one.key),
                Self::Nothing | Self::All => true,
            };
            is_wanted && !is_kept(&one.key)
        });
        bad
    }
}

/// A list that always comes whole.
pub(crate) async fn whole<A: DeserializeOwned + Send + 'static, T: Send + 'static>(
    server: Arc<Server>,
    caller: &Caller,
    query: RawQuery,
    lost: Lost,
    work: impl FnOnce(&Server, &Caller, &A) -> Result<T, Refused> + Send + 'static,
) -> Answered<Part<T>> {
    on(server, caller, query, move |server, caller, ask: &A| {
        // What is written during the work may be in it, and all that was written before is.
        let upto = caller.workspace.store.last();
        let list = work(server, caller, ask)?;
        Ok(Part::new(list, None, upto, lost.of(caller)))
    })
    .await
}

pub(crate) async fn pages(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<Places>> {
    on(server, &caller, query, |_, caller, ask: &PlacesAsk| listing::places_part(caller, ask)).await
}

pub(crate) async fn find(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<FoundPages>> {
    search(server, &caller, query, |caller, ask: &FindAsk| listing::find_part(caller, ask)).await
}

pub(crate) async fn map(State(server): Here, Extension(caller): Asker, query: RawQuery) -> Answered<Map> {
    on(server, &caller, query, |server, caller, ask: &MapAsk| map::map(caller, ask, (server.clock())())).await
}

pub(crate) async fn graph(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<Graph>> {
    search(server, &caller, query, |caller, ask: &GraphAsk| graph::graph(caller, ask)).await
}

pub(crate) async fn trash(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<ThrownPages>> {
    on(server, &caller, query, |_, caller, ask: &TrashAsk| trash::part(caller, ask)).await
}

pub(crate) async fn rows(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<Rows>> {
    search(server, &caller, query, |caller, ask: &RowsAsk| collection::named_part(caller, ask)).await
}

pub(crate) async fn kinds(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<KindList> {
    search(server, &caller, query, |caller, Nothing {}: &Nothing| crate::kinds::list(caller)).await
}

pub(crate) async fn ask_rows(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Part<Rows>> {
    let ask: AskRows = unknown::content(request.into_body()).await?;
    Ok(Json(caller.search(&server, move |caller| collection::part(caller, &ask)).await?))
}

/// Which tasks to list.
#[derive(Default, Deserialize, JsonSchema, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct TasksAsk {
    /// Only tasks this far. Without it, all of them.
    stage: Option<Stage>,
    /// Only tasks that stand here for people.
    is: Option<TaskIs>,
    /// Only tasks for this agent or this person.
    #[serde(rename = "for")]
    agent: Option<Key>,
    /// Only tasks for nobody yet.
    for_nobody: bool,
    /// Only tasks that stand on this page, or on one below it. It may end with `/`.
    page: Option<String>,
    /// Only tasks with this scope, or with one below it. It may end with `/`.
    scope: Option<String>,
    /// Only tasks that this name asked for.
    asked_by: Option<String>,
    /// Only questions to tools.
    questions: bool,
    /// Only tasks that are done, and gave something that a person has yet to say yes to. The task that comes after such
    /// a one is not among them.
    needs_yes: bool,
    /// Whether to give the names for these too.
    names: bool,
    /// The `next` of the part before.
    cursor: Option<String>,
    /// How many, 1 to 200. Without it, 50.
    limit: Option<usize>,
}

/// Tasks, the newest first.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Tasks {
    /// How many tasks there are at each stage, whatever was asked for.
    counts: BTreeMap<Stage, usize>,
    lines: Vec<BoardLine>,
    /// How many tasks fit the question.
    total: usize,
    /// Everyone that tasks are for, with how many of theirs are not over. Only if the names were asked for.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    agents: BTreeMap<String, usize>,
    /// Everyone who asked for tasks, with how many of theirs are not over. Only if the names were asked for.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    askers: BTreeMap<String, usize>,
    /// Every scope that a task names, with how many tasks in it or below it are not over. Only if the names were asked
    /// for.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    scopes: BTreeMap<String, usize>,
}

pub(crate) async fn tasks(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<Tasks>> {
    on(server, &caller, query, |_, caller, ask: &TasksAsk| {
        let question = Question::new("tasks", ask)?;
        let place = |place: &Option<String>| {
            let key = place.as_deref().map(|place| Key::parse(place.strip_suffix('/').unwrap_or(place)));
            key.transpose().map_err(|error| Refused::invalid(error.to_string()))
        };
        let board = BoardAsk {
            stage: ask.stage,
            agent: ask.agent.clone(),
            scope: place(&ask.scope)?,
            page: place(&ask.page)?,
            is: ask.is,
            for_nobody: ask.for_nobody,
            asked_by: ask.asked_by.clone(),
            questions: ask.questions,
            needs_yes: ask.needs_yes,
            names: ask.names,
            after: question.after(ask.cursor.as_deref())?,
            limit: ask.limit,
        };
        let board = block_on(caller.workspace.team.board(&caller.who, &board))?;
        let next = board.next.map(|last| question.next(&last)).transpose()?;
        let tasks = Tasks {
            counts: board.counts,
            lines: board.lines,
            total: board.total,
            agents: board.agents,
            askers: board.askers,
            scopes: board.scopes,
        };
        Ok(Part::new(tasks, next, board.upto, Lost::Tasks.of(caller)))
    })
    .await
}

/// From where to tell what changed.
#[derive(Default, Deserialize, JsonSchema, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct ChangesAsk {
    /// Only what changed after this commit, such as `upto` of an earlier answer. Without it, everything.
    since: CommitId,
    /// The `next` of the part before.
    cursor: Option<String>,
    /// About how many, 1 to 1000. Without it, 100. A commit is never cut, so there can be a few more, and what only
    /// the server needs is left out, so there can be fewer.
    limit: Option<usize>,
}

/// What changed, the oldest change first. Only the newest version of each thing is named.
#[derive(JsonSchema, Serialize)]
pub(crate) struct ChangedFacts {
    changed: Vec<ChangedFact>,
}

pub(crate) async fn changes(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<ChangedFacts>> {
    on(server, &caller, query, |_, caller, ask: &ChangesAsk| {
        let question = Question::new("changes", ask)?;
        let since = question.after(ask.cursor.as_deref())?.unwrap_or(ask.since);
        is_here(caller, since)?;
        let news = block_on(caller.workspace.team.changed(&caller.who, since, few(ask.limit, 100, 1_000)?))?;
        let next = news.more.then(|| question.next(&news.upto)).transpose()?;
        // Whoever goes on gets no second look at these, so each part names its own.
        Ok(Part::with_bad(ChangedFacts { changed: news.changed }, next, news.upto, news.unreadable))
    })
    .await
}

/// Which part of the journal.
#[derive(Default, Deserialize, JsonSchema, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct JournalPart {
    /// Only what this name did, such as `agents/writer`.
    by: Option<String>,
    /// The `next` of the part before.
    cursor: Option<String>,
    /// How many, 1 to 200. Without it, 50.
    limit: Option<usize>,
}

/// Who did what, the newest first.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Entries {
    entries: Vec<Named<JournalEntry>>,
}

/// Something about pages, with what people call these, how they look, and what changed.
#[derive(JsonSchema, Serialize)]
#[schemars(rename = "{T}Named")]
pub(crate) struct Named<T> {
    #[serde(flatten)]
    one: T,
    /// The titles of the pages that this space lists, if they do not stand here already.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    called: BTreeMap<Key, String>,
    /// The signs of the pages, as `pages` gives them. A page that is not named here has the plain sign.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    looks: BTreeMap<Key, PageLook>,
    /// What changed in the page, if this is about one that changed. Nothing stands here if there is no version to
    /// compare with, if that one cannot be read, or if neither a property nor the title nor the text is another.
    /// What waits for a yes never has it: `page` tells what changed since the last yes.
    #[serde(skip_serializing_if = "Option::is_none")]
    changed: Option<ChangedPage>,
}

/// The pages that something is about.
#[derive(Default)]
struct About {
    /// Those whose title does not stand there.
    called: BTreeSet<Key>,
    looks: BTreeSet<Key>,
    /// The version that it wrote of one page, and with which one to compare that.
    wrote: Option<Wrote>,
}

fn with_names<T>(
    caller: &Caller,
    all: Vec<T>,
    about: impl Fn(&T) -> About,
) -> Result<Vec<Named<T>>, Refused> {
    let each: Vec<About> = all.iter().map(about).collect();
    let titles = called(caller, &each.iter().flat_map(|one| one.called.iter().cloned()).collect());
    let looks = looks(caller, &each.iter().flat_map(|one| one.looks.iter().cloned()).collect())?;
    let changed = what_changed(caller, &each.iter().map(|one| one.wrote.as_ref()).collect::<Vec<_>>())?;
    let named = all.into_iter().zip(each).zip(changed).map(|((one, about), changed)| Named {
        one,
        called: only(&titles, about.called),
        looks: only(&looks, about.looks),
        changed,
    });
    Ok(named.collect())
}

/// How many lines of a long list say what is different. Each needs all versions of its page.
const CHANGES: usize = 50;

/// The same for changes that a mandate accepted or left.
pub(crate) fn with_changes<T>(
    caller: &Caller,
    all: Vec<T>,
    what: impl Fn(&T) -> &Dependency,
) -> Result<Vec<Named<T>>, Refused> {
    let place = Cell::new(0);
    with_names(caller, all, |one| {
        let what = what(one);
        let is_first = place.replace(place.get() + 1) < CHANGES;
        let wrote = is_first.then(|| Wrote { page: what.clone(), before: Before::Act(None) });
        About { looks: [what.key.clone()].into(), wrote, ..About::default() }
    })
}

/// The same with no more than how the page looks that each is about.
pub(super) fn with_looks<T>(
    caller: &Caller,
    all: Vec<T>,
    page: impl Fn(&T) -> &Key,
) -> Result<Vec<Named<T>>, Refused> {
    with_names(caller, all, |one| About { looks: [page(one).clone()].into(), ..About::default() })
}

fn only<T: Clone>(all: &BTreeMap<Key, T>, keys: BTreeSet<Key>) -> BTreeMap<Key, T> {
    keys.into_iter().filter_map(|key| all.get(&key).cloned().map(|one| (key, one))).collect()
}

/// Something that stands in a list with its title. A draft stands in no list, but the page that it changes does.
fn needs_yes(one: &NeedsYes) -> About {
    // A check has the look of its kind.
    let kind = place_of_views(&one.what.key);
    let looks = [Some(&one.what.key), one.place.as_ref(), kind.as_ref()].into_iter().flatten();
    let looks = looks.cloned().collect();
    About { looks, ..About::default() }
}

pub(crate) async fn journal(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<Entries>> {
    on(server, &caller, query, |_, caller, ask: &JournalPart| {
        let question = Question::new("journal", ask)?;
        let before = question.after(ask.cursor.as_deref())?;
        let upto = caller.workspace.store.last();
        let ask = JournalAsk { by: ask.by.clone(), before, limit: ask.limit };
        let journal = block_on(caller.workspace.team.journal(&caller.who, &ask))?;
        let next = journal.next.map(|last| question.next(&last)).transpose()?;
        let entries = with_names(caller, journal.entries, |one| {
            let called: BTreeSet<Key> =
                one.pages.iter().map(|page| page.key.clone()).chain(one.under.clone()).collect();
            // What a folder brought can be thousands of pages, and the line shows the sign of the folder.
            let looks = if one.folder.is_some() { BTreeSet::new() } else { called.clone() };
            let wrote = match one.pages.as_slice() {
                [page] if one.wrote => {
                    Some(Wrote { page: page.clone(), before: Before::Act(one.task.clone()) })
                }
                _ => None,
            };
            About { called, looks, wrote }
        })?;
        // The journal reads the same store as the list of pages, and does not keep what it could not read.
        let bad = listing::known(caller)?.bad(|key| !is_kept(key));
        Ok(Part::new(Entries { entries }, next, upto, bad))
    })
    .await
}

/// How much of each list, or how to go on with one of them.
#[derive(Default, Deserialize, JsonSchema, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct TodayAsk {
    /// The `next` of one of the lists. The answer has only that list then.
    cursor: Option<String>,
    /// How many of each, 1 to 200. Without it, 50.
    limit: Option<usize>,
}

/// One of several lists in an answer.
#[derive(JsonSchema, Serialize)]
#[schemars(rename = "{T}Few")]
pub(crate) struct Few<T> {
    list: Vec<T>,
    /// How many there are.
    total: usize,
    /// Whether these are all, up to the end.
    complete: bool,
    /// Give this as `cursor` to get what comes after these.
    #[serde(skip_serializing_if = "Option::is_none")]
    next: Option<String>,
}

impl<T> Few<T> {
    fn named(self, caller: &Caller, about: impl Fn(&T) -> About) -> Result<Few<Named<T>>, Refused> {
        let Self { list, total, complete, next } = self;
        Ok(Few { list: with_names(caller, list, about)?, total, complete, next })
    }
}

/// How many of the sample one answer shows.
const SAMPLE: usize = 50;

/// What a person has to look at. Nothing here is a message that is stored.
#[derive(JsonSchema, Serialize)]
pub(crate) struct TodayRead {
    /// What a mandate covers and left to a person, each with the reason, the oldest first. It comes before all others.
    #[serde(skip_serializing_if = "Option::is_none")]
    stopped: Option<Few<Named<NeedsYes>>>,
    /// What each mandate accepted, one line for each that did something lately, is paused or ends soon.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    mandates: Vec<MandateDay>,
    /// Some accepted changes to look at afterwards, the newest first, at most 50. Nothing waits for that.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    sample: Vec<Sampled>,
    /// What needs the yes of this person, the oldest first. Empty for someone who may not say yes.
    #[serde(skip_serializing_if = "Option::is_none")]
    yes: Option<Few<Named<NeedsYes>>>,
    /// The approved pages that only this person changed since they approved them, the oldest first. They ask for
    /// nothing, and are not among the others.
    #[serde(skip_serializing_if = "Option::is_none")]
    own: Option<Few<Named<NeedsYes>>>,
    /// The work that waits for this person, the oldest first: a step of theirs, or one for nobody in work that they
    /// started.
    #[serde(skip_serializing_if = "Option::is_none")]
    mine: Option<Few<WaitsForMe>>,
    /// What agents ask, the oldest first.
    #[serde(skip_serializing_if = "Option::is_none")]
    questions: Option<Few<Line>>,
    /// Where someone named this person in a thread and they have said nothing since, the newest first, at most 50.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    mentions: Vec<Mentioned>,
    /// How many there are.
    #[serde(skip_serializing_if = "Option::is_none")]
    mentions_total: Option<usize>,
    /// What would wait if this person had not put it aside, by the day on which it comes back, at most 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    aside: Option<Vec<Aside>>,
    /// How many there are.
    #[serde(skip_serializing_if = "Option::is_none")]
    aside_total: Option<usize>,
    /// The briefs of this person whose pages wait for them, the newest first, at most 20.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    briefs: Vec<BriefShown>,
    /// The views that do not work any more, one line for each, for whoever says yes to views.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    views: Vec<ViewInNeed>,
    /// What others changed since this person last looked, the newest first.
    #[serde(skip_serializing_if = "Option::is_none")]
    news: Option<Few<Named<News>>>,
}

/// The part of one of these lists that is wanted. `place` is what the word to go on names.
fn first<T>(
    question: &Question,
    mut list: Vec<T>,
    most: usize,
    is_later: impl Fn(&T) -> bool,
    place: impl Fn(&T) -> LastOfDay,
) -> Result<Few<T>, Refused> {
    let total = list.len();
    list.retain(is_later);
    let more = cut(&mut list, most);
    let next = list.last().filter(|_| more).map(|last| question.next(&place(last))).transpose()?;
    Ok(Few { complete: next.is_none(), next, list, total })
}

/// The same list, with what its writer said of each value for its title. Only for what is given out, because each is read.
fn titled(caller: &Caller, mut few: Few<NeedsYes>) -> Result<Few<NeedsYes>, Refused> {
    let shown = few.list.iter_mut().map(|one| (&one.what.key, &mut one.title)).collect();
    block_on(caller.workspace.team.name_values(shown))?;
    block_on(caller.workspace.team.count_plans(&mut few.list))?;
    Ok(few)
}

/// The last entry of one of these lists.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum LastOfDay {
    Stopped(Timestamp, Key),
    Yes(Timestamp, Key),
    Own(Timestamp, Key),
    Mine(Timestamp, Key),
    Questions(Key),
    News(Timestamp, Key),
}

pub(crate) async fn today(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<TodayRead>> {
    on(server, &caller, query, |server, caller, ask: &TodayAsk| {
        let question = Question::new("today", ask)?;
        let last: Option<LastOfDay> = question.after(ask.cursor.as_deref())?;
        let most = few(ask.limit, 50, 200)?;
        let team = &caller.workspace.team;
        let seen = server.folder.keys().seen_by(&caller.key.workspace, &caller.key.name)?;
        let day = block_on(team.whole_day(&caller.who, &seen))?;
        let is_first = last.is_none();
        let mut read = TodayRead {
            stopped: None,
            mandates: Vec::new(),
            sample: Vec::new(),
            yes: None,
            own: None,
            mine: None,
            questions: None,
            mentions: Vec::new(),
            mentions_total: None,
            aside: None,
            aside_total: None,
            briefs: Vec::new(),
            views: Vec::new(),
            news: None,
        };
        if is_first {
            read.mandates = day.mandates;
            read.sample = day.sample.into_iter().take(SAMPLE).collect();
            let shown = read.sample.iter_mut().map(|one| (&one.what.key, &mut one.title)).collect();
            block_on(team.name_values(shown))?;
            read.mentions_total = Some(day.mentions_total);
            read.mentions = day.mentions.into_iter().take(SAMPLE).collect();
            read.aside_total = Some(day.aside_total);
            read.aside = Some(day.aside.into_iter().take(SAMPLE).collect());
            read.briefs = day.briefs;
            members::all_heard_of(server, caller, &mut read.briefs)?;
            read.views = block_on(team.views_in_need(&caller.who))?;
        }
        if is_first || matches!(last, Some(LastOfDay::Stopped(..))) {
            let is_later = |one: &NeedsYes| match &last {
                Some(LastOfDay::Stopped(at, key)) => (one.at, &one.what.key) > (*at, key),
                _ => true,
            };
            let place = |one: &NeedsYes| LastOfDay::Stopped(one.at, one.what.key.clone());
            read.stopped = Some(
                titled(caller, first(&question, day.stopped, most, is_later, place)?)?
                    .named(caller, needs_yes)?,
            );
        }
        if is_first || matches!(last, Some(LastOfDay::Yes(..))) {
            let is_later = |one: &NeedsYes| match &last {
                Some(LastOfDay::Yes(at, key)) => (one.at, &one.what.key) > (*at, key),
                _ => true,
            };
            let place = |one: &NeedsYes| LastOfDay::Yes(one.at, one.what.key.clone());
            read.yes = Some(
                titled(caller, first(&question, day.yes, most, is_later, place)?)?
                    .named(caller, needs_yes)?,
            );
        }
        if is_first || matches!(last, Some(LastOfDay::Own(..))) {
            let is_later = |one: &NeedsYes| match &last {
                Some(LastOfDay::Own(at, key)) => (one.at, &one.what.key) > (*at, key),
                _ => true,
            };
            let place = |one: &NeedsYes| LastOfDay::Own(one.at, one.what.key.clone());
            read.own = Some(
                titled(caller, first(&question, day.own, most, is_later, place)?)?
                    .named(caller, needs_yes)?,
            );
        }
        if is_first || matches!(last, Some(LastOfDay::Mine(..))) {
            let is_later = |one: &WaitsForMe| match &last {
                Some(LastOfDay::Mine(at, key)) => (one.at, &one.run) > (*at, key),
                _ => true,
            };
            let place = |one: &WaitsForMe| LastOfDay::Mine(one.at, one.run.clone());
            read.mine = Some(first(&question, day.mine, most, is_later, place)?);
        }
        if is_first || matches!(last, Some(LastOfDay::Questions(..))) {
            let is_later = |one: &Line| match &last {
                Some(LastOfDay::Questions(key)) => team.is_younger(&one.key, key),
                _ => true,
            };
            let place = |one: &Line| LastOfDay::Questions(one.key.clone());
            read.questions = Some(first(&question, day.questions, most, is_later, place)?);
        }
        if is_first || matches!(last, Some(LastOfDay::News(..))) {
            let is_later = |one: &News| match &last {
                Some(LastOfDay::News(at, key)) => one.at() < *at || (one.at() == *at && one.about() > key),
                _ => true,
            };
            let place = |one: &News| LastOfDay::News(one.at(), one.about().clone());
            let news = first(&question, day.news, most, is_later, place)?;
            let values = server.folder.keys().all_values_seen(&caller.key.workspace, &caller.key.name)?;
            let seen = Rc::new(Seen { pages: seen, values, newest: day.upto });
            read.news = Some(news.named(caller, |one| match one {
                News::Answer { page, .. } => {
                    let page = BTreeSet::from([page.key.clone()]);
                    About { called: page.clone(), looks: page, wrote: None }
                }
                News::Page { page, trashed, .. } => {
                    let wrote = Wrote { page: page.clone(), before: Before::Seen(Rc::clone(&seen)) };
                    About {
                        looks: BTreeSet::from([page.key.clone()]),
                        wrote: (!trashed).then_some(wrote),
                        ..About::default()
                    }
                }
                News::Work { page, .. } => {
                    About { looks: BTreeSet::from([page.key.clone()]), ..About::default() }
                }
                News::Folder { .. } => About::default(),
            })?);
        }
        let is_whole = [
            read.yes.as_ref().is_none_or(|one| one.complete),
            read.own.as_ref().is_none_or(|one| one.complete),
            read.mine.as_ref().is_none_or(|one| one.complete),
            read.questions.as_ref().is_none_or(|one| one.complete),
            read.news.as_ref().is_none_or(|one| one.complete),
        ];
        let part = Part::new(read, None, day.upto, Lost::All.of(caller));
        Ok(if is_whole.iter().all(|whole| *whole) { part } else { part.cut_inside() })
    })
    .await
}

/// Which page, and how many of the questions under it.
#[derive(Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct QuestionsAsk {
    /// The page.
    page: Key,
    /// The `next` of the part before.
    #[serde(default)]
    cursor: Option<String>,
    /// How many, 1 to 100. Without it, 100.
    #[serde(default)]
    limit: Option<usize>,
}

pub(crate) async fn questions(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<Under>> {
    on(server, &caller, query, |server, caller, ask: &QuestionsAsk| {
        let question = Question::new("page/questions", ask)?;
        let after: Option<Key> = question.after(ask.cursor.as_deref())?;
        let most = few(ask.limit, 100, 100)?;
        let upto = caller.workspace.store.last();
        let (under, more) = members::questions_after(server, caller, &ask.page, after.as_ref(), most)?;
        let last = under.questions.last().filter(|_| more);
        let next = last.map(|last| question.next(&last.question)).transpose()?;
        Ok(Part::new(under, next, upto, Lost::Tasks.of(caller)))
    })
    .await
}
