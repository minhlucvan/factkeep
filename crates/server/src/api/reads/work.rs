//! The reads of tasks, runs, playbooks, tools and tips.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, Request, State};
use factkeep_team::shapes::{
    AcceptedAsk, AcceptedList, Beginning, Doubt, Inbox, Line, MandateList, PlaybookLine, PlaybookList,
    PlaybooksAsk, PluginList, Queried, RunList, RunStory, RunsAsk, Story, TipList, TipsAsk, ToolList, Tried,
    TryMandate,
};
use pollster::block_on;
use schemars::JsonSchema;
use serde::Serialize;

use crate::Server;
use crate::api::lists::Part;
use crate::api::reads::asked::asked;
use crate::api::reads::lists::{Lost, whole};
use crate::api::reads::look;
use crate::api::unknown;
use crate::app::{Arrow, beside};
use crate::caller::Caller;
use crate::routes::{Answered, InboxAsk, Json, Nothing, PlaybookAsk, QueriedAsk, RunAsk, TaskAsk};
use crate::routes::{inbox_of, queried_after};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn inbox(
    State(server): Here,
    Extension(caller): Asker,
    RawQuery(query): RawQuery,
) -> Answered<Inbox> {
    let InboxAsk { wait } = asked(query.as_deref().unwrap_or_default())?;
    Ok(Json(inbox_of(&server, &caller, wait).await?))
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
) -> Answered<Part<AcceptedList>> {
    whole(server, &caller, query, Lost::Others, |_, caller, ask: &AcceptedAsk| {
        Ok(block_on(caller.workspace.team.accepted(&caller.who, ask))?)
    })
    .await
}

pub(crate) async fn try_mandate(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Tried> {
    let ask: TryMandate = unknown::content(request.into_body()).await?;
    let work = move |caller: &Caller| Ok(block_on(caller.workspace.team.try_mandate(&caller.who, &ask))?);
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
