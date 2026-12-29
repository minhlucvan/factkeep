//! The actions of tasks, runs and tools. The team does them, and here is only what the server adds.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use factkeep_contract::{
    At, Dependency, Key, Sees, Stands, State as TaskState, Store, StoreError, Timestamp,
};
use factkeep_review::OnlyPeople;
use factkeep_team::Error;
use factkeep_team::shapes::{
    AddResult, AgentLine, Answer, Ask, AskForMandate, AskedForMandate, Assign, Assigned, ChangeMandate,
    ChangeTask, ChangedMandate, ChangedTask, ClaimAsk, Claimed, GiveUp, Held, Line, MandateList, MoveTask,
    MovedTask, NewWords, OpenTask, OpenedTask, PauseMandate, Push, Pushed, Queried, Query, ResumeMandate,
    Role, RunLine, Skip, Stage, Start, Started, Stop, ToolList, TriggerAsk, Triggered, UndoMandate, Undone,
    Who,
};
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Server;
use crate::api::actions::{Did, act, act_as};
use crate::api::unknown::unknown;
use crate::caller::Caller;
use crate::members::agents_of;
use crate::own::Own;
use crate::refused::Refused;
use crate::routes::{Answered, few_parts, few_tasks};
use crate::workspace::Workspace;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// A claim, and for an agent the approved version that it works as.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Yours {
    #[serde(flatten)]
    claimed: Claimed,
    #[serde(skip_serializing_if = "Option::is_none")]
    you: Option<Own>,
}

/// The task that is now yours, with all that is needed to begin. If no task is ready, there is nothing of it.
#[derive(JsonSchema, Serialize)]
pub(crate) struct MaybeYours {
    #[serde(flatten)]
    yours: Option<Yours>,
}

/// Refuses a program without a name before it can claim.
pub(crate) fn has_a_name(caller: &Caller) -> Result<(), Refused> {
    if caller.named {
        return Ok(());
    }
    Err(Refused::invalid(
        "a claim needs the name of your program, or another one with the same key could take it: send the header \
         `X-Factkeep-Instance` with a name that each run chooses once, such as `run-7f3a`",
    ))
}

pub(crate) fn take(space: &Workspace, who: &Who, ask: &ClaimAsk) -> Result<Option<Yours>, Error> {
    let claimed = block_on(space.team.claim(who, ask))?;
    Ok(claimed.map(|claimed| Yours { you: Own::of(space, &claimed.task), claimed }))
}

pub(crate) async fn claim(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<MaybeYours>> {
    has_a_name(&caller)?;
    let work =
        |space: &Workspace, who: &Who, ask: ClaimAsk| Ok(MaybeYours { yours: take(space, who, &ask)? });
    let claimed = act(&server, &caller, request, work).await?;
    if claimed.0.did.yours.is_some() {
        caller.took().await;
    }
    Ok(claimed)
}

/// Asks for more time.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct RenewAsk {
    /// The claim.
    pub(crate) held: Held,
    /// For how long from now: 1 to 240 minutes, and 30 if it is not given.
    #[serde(default)]
    pub(crate) minutes: Option<u32>,
}

/// A claim that goes on.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Renewed {
    /// Name this from now on.
    held: Held,
    /// When it ends by itself.
    until: Option<Timestamp>,
    /// What a person changed about the task since it was claimed.
    #[serde(skip_serializing_if = "Option::is_none")]
    new_words: Option<NewWords>,
}

pub(crate) async fn renew(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Renewed>> {
    act(&server, &caller, request, |space, who, RenewAsk { held, minutes }| {
        let Claimed { held, task, new_words, .. } = block_on(space.team.renew(who, &held, minutes))?;
        let until = if let TaskState::Claimed(claim) = task.state { Some(claim.until) } else { None };
        Ok(Renewed { held, until, new_words })
    })
    .await
}

pub(crate) fn make(space: &Workspace, who: &Who, ask: &Assign) -> Result<Assigned, Error> {
    few_tasks(ask.tasks.len())?;
    block_on(space.team.assign(who, ask))
}

pub(crate) async fn assign(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Assigned>> {
    act(&server, &caller, request, |space, who, ask: Assign| make(space, who, &ask)).await
}

pub(crate) fn take_in(space: &Workspace, who: &Who, push: &Push) -> Result<Pushed, Error> {
    few_parts(push)?;
    // The engine would make a proposal of it and say yes. Whoever asks for more must hear no, as everywhere else.
    let more = |fact: &&Value| fact["set"]["status"].as_str().is_some_and(|status| status != "proposed");
    if who.role < Role::Approve
        && let Some(fact) = push.facts.iter().find(more)
    {
        return Err(StoreError::NotAllowed(format!(
            "your key may only propose, so leave the status of {} out: {} needs {}",
            fact["key"],
            OnlyPeople::WriteDecided.words(),
            OnlyPeople::WriteDecided.needs().words()
        ))
        .into());
    }
    block_on(space.team.push_told(who, push))
}

pub(crate) async fn hand_in(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Pushed>> {
    act(&server, &caller, request, |space, who, ask: Push| take_in(space, who, &ask)).await
}

pub(crate) async fn ask(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Line>> {
    act(&server, &caller, request, |space, who, ask: Ask| block_on(space.team.ask(who, &ask))).await
}

pub(crate) async fn answer(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Line>> {
    act(&server, &caller, request, |space, who, ask: Answer| block_on(space.team.answer(who, &ask))).await
}

pub(crate) async fn give_up(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Line>> {
    act(&server, &caller, request, |space, who, ask: GiveUp| block_on(space.team.give_up(who, &ask))).await
}

pub(crate) async fn start(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Started>> {
    act(&server, &caller, request, |space, who, ask: Start| block_on(space.team.start(who, &ask))).await
}

pub(crate) async fn skip(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<RunLine>> {
    let work = |space: &Workspace, who: &Who, ask: Skip| Ok(block_on(space.team.skip(who, &ask))?.line);
    act(&server, &caller, request, work).await
}

pub(crate) async fn stop(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<RunLine>> {
    let work = |space: &Workspace, who: &Who, ask: Stop| Ok(block_on(space.team.stop(who, &ask))?.line);
    act(&server, &caller, request, work).await
}

/// A question to a tool. Its answer is a read.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Questioned {
    /// The task. Name it to read the answer.
    task: Key,
    /// The tool that was asked.
    tool: Key,
    /// The version of the bundle that answers.
    bundle: Dependency,
    /// How far it is.
    stage: Stage,
}

pub(crate) async fn query(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Questioned>> {
    act_as(&server, &caller, request, |caller, ask: Query| {
        let asked = block_on(caller.workspace.team.query(&caller.who, &ask));
        let Queried { task, tool, bundle, stage, .. } = asked.map_err(|no| no_tool(caller, &ask.tool, no))?;
        Ok(Questioned { task, tool, bundle, stage })
    })
    .await
}

/// Says it, if there is no such tool. One that waits for a yes, or that cannot be read, is there.
fn no_tool(caller: &Caller, tool: &Key, no: Error) -> Refused {
    let is_about_it = matches!(no, Error::Invalid(_) | Error::NotFound(_));
    let refused = Refused::from(no);
    if !is_about_it {
        return refused;
    }
    let team = &caller.workspace.team;
    let ToolList { tools } = match block_on(team.tools(&caller.who)) {
        Ok(list) => list,
        Err(error) => return error.into(),
    };
    let bundle = tool.as_str().rsplit_once('/').and_then(|(bundle, _)| Key::parse(bundle).ok());
    let is_there = tools.iter().any(|one| one.tool == *tool)
        || bundle.is_some_and(|bundle| {
            // Of a bundle that answers, all tools are in the list.
            let waits =
                || block_on(caller.workspace.store.get_many(std::slice::from_ref(&bundle), At::Latest));
            tools.iter().all(|one| one.bundle.key != bundle)
                && waits().map_or(true, |found| found.iter().any(Option::is_some))
        });
    if is_there {
        return refused;
    }
    let known = tools.iter().map(|one| one.tool.as_str());
    unknown(StatusCode::NOT_FOUND, "tool", tool.as_str(), known, "ask for the list of tools")
}

pub(crate) async fn trigger(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Triggered>> {
    act(&server, &caller, request, |space, who, ask: TriggerAsk| block_on(space.team.trigger(who, &ask)))
        .await
}

/// Who can make a mandate: an agent of this space that writes and is not out. Of these, the one that was heard last.
fn maker(server: &Server, caller: &Caller) -> Result<Option<Key>, Refused> {
    let can = |one: &AgentLine| {
        let writes = one.seat.place == Sees::Writes;
        let is_ready = if one.approved.is_none() { one.waits.is_none() } else { writes };
        is_ready && one.stands != Stands::Out
    };
    let all = agents_of(server, caller)?.agents;
    let last =
        all.into_iter().filter(can).max_by_key(|one| (one.heard_at, std::cmp::Reverse(one.agent.clone())));
    Ok(last.map(|one| one.agent))
}

pub(crate) async fn ask_for_mandate(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<AskedForMandate>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, mut ask: AskForMandate| {
        if ask.agent.is_none() {
            ask.agent = maker(&own, caller)?;
        }
        Ok(block_on(caller.workspace.team.ask_for_mandate(&caller.who, &ask))?)
    })
    .await
}

pub(crate) async fn change_mandate(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<ChangedMandate>> {
    act(&server, &caller, request, |space, who, ask: ChangeMandate| {
        let made = block_on(space.team.change_mandate(who, &ask))?;
        Ok(ChangedMandate { mandate: made.key, version: made.version })
    })
    .await
}

pub(crate) async fn pause_mandates(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<MandateList>> {
    act(&server, &caller, request, |space, who, ask: PauseMandate| {
        block_on(space.team.pause_mandates(who, &ask))
    })
    .await
}

pub(crate) async fn resume_mandate(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<MandateList>> {
    act(&server, &caller, request, |space, who, ask: ResumeMandate| {
        block_on(space.team.resume_mandate(who, &ask))
    })
    .await
}

pub(crate) async fn undo_mandate(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Undone>> {
    act(&server, &caller, request, |space, who, ask: UndoMandate| block_on(space.team.undo(who, &ask))).await
}

pub(crate) async fn move_task(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<MovedTask>> {
    act(&server, &caller, request, |space, who, ask: MoveTask| block_on(space.team.move_task(who, &ask)))
        .await
}

pub(crate) async fn change_task(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<ChangedTask>> {
    act(&server, &caller, request, |space, who, ask: ChangeTask| block_on(space.team.change_task(who, &ask)))
        .await
}

pub(crate) async fn open_task(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<OpenedTask>> {
    act(&server, &caller, request, |space, who, ask: OpenTask| block_on(space.team.open_task(who, &ask)))
        .await
}

pub(crate) async fn add_result(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Line>> {
    act(&server, &caller, request, |space, who, ask: AddResult| block_on(space.team.add_result(who, &ask)))
        .await
}
