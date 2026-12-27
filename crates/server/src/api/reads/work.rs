//! The reads of tasks, runs, playbooks, tools and tips.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, State};
use factkeep_team::shapes::{
    Beginning, Board, BoardAsk, Doubt, Inbox, Line, PlaybookLine, PlaybookList, PlaybooksAsk, PluginList,
    Queried, RunList, RunStory, RunsAsk, Story, TipList, TipsAsk, ToolList,
};
use pollster::block_on;
use schemars::JsonSchema;
use serde::Serialize;

use crate::Server;
use crate::api::reads::asked::asked;
use crate::api::reads::look;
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

pub(crate) async fn tasks(State(server): Here, Extension(caller): Asker, query: RawQuery) -> Answered<Board> {
    look(&server, &caller, query, |space, who, ask: BoardAsk| block_on(space.team.board(who, &ask))).await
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
) -> Answered<RunList> {
    look(&server, &caller, query, |space, who, ask: RunsAsk| block_on(space.team.runs(who, &ask))).await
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
) -> Answered<PlaybookList> {
    let work = |space: &crate::workspace::Workspace, who: &_, ask: PlaybooksAsk| {
        block_on(space.team.playbooks(who, &ask))
    };
    look(&server, &caller, query, work).await
}

pub(crate) async fn playbook(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<PlaybookLine> {
    look(&server, &caller, query, |space, who, PlaybookAsk { key }| block_on(space.team.playbook(who, &key)))
        .await
}

pub(crate) async fn tools(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<ToolList> {
    look(&server, &caller, query, |space, who, Nothing {}| block_on(space.team.tools(who))).await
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
) -> Answered<PluginList> {
    look(&server, &caller, query, |space, who, Nothing {}| block_on(space.team.plugins(who))).await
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
) -> Answered<TipsRead> {
    look(&server, &caller, query, |space, who, ask: TipsAsk| {
        let doubted = block_on(space.team.doubted(who))?;
        Ok(TipsRead { list: block_on(space.team.tips(who, &ask))?, doubted })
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
