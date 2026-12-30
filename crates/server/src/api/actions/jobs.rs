//! The actions of a job and its plan. The team does them, and here is only what the server adds: who the people are, and
//! where the links of a plan lead.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_contract::Key;
use factkeep_team::shapes::{
    AnswerPlan, Around, BeginJob, ChangePlan, GivePlan, GiveTask, HandOver, JobAsk, JobShown, Line,
    StartPlan, Who,
};
use pollster::block_on;

use crate::Server;
use crate::api::actions::{Did, act, act_as};
use crate::api::reads::following;
use crate::caller::Caller;
use crate::refused::Refused;
use crate::routes::Answered;
use crate::workspace::Workspace;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// What the team has to know to read the plan of this job.
pub(crate) fn around(server: &Server, caller: &Caller, task: &Key) -> Result<Around, Refused> {
    let ask = JobAsk { task: task.clone() };
    let job = block_on(caller.workspace.team.job(&caller.who, &ask, &Around::default()))?;
    // Without a plan there are no links yet, but the people are known.
    let page = job.plan.map_or(job.task, |plan| plan.page.key);
    following::around(server, caller, &page)
}

/// A job as a whole.
pub(crate) fn whole(server: &Server, caller: &Caller, ask: &JobAsk) -> Result<JobShown, Refused> {
    let around = around(server, caller, &ask.task)?;
    Ok(block_on(caller.workspace.team.job(&caller.who, ask, &around))?)
}

/// Hands in a plan, and reads it again with the links that are in it now.
pub(crate) fn given(
    server: &Server,
    caller: &Caller,
    who: &Who,
    ask: &GivePlan,
) -> Result<JobShown, Refused> {
    let around = around(server, caller, &ask.held.task)?;
    let job = block_on(caller.workspace.team.give_plan(who, ask, &around))?;
    whole(server, caller, &JobAsk { task: job.task })
}

pub(crate) async fn begin(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<JobShown>> {
    let work = |space: &Workspace, who: &Who, ask: BeginJob| block_on(space.team.begin_job(who, &ask));
    act(&server, &caller, request, work).await
}

pub(crate) async fn give(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<JobShown>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: GivePlan| given(&own, caller, &caller.who, &ask))
        .await
}

pub(crate) async fn change(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<JobShown>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: ChangePlan| {
        let around = around(&own, caller, &ask.task)?;
        Ok(block_on(caller.workspace.team.change_plan(&caller.who, &ask, &around))?)
    })
    .await
}

pub(crate) async fn answer(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<JobShown>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: AnswerPlan| {
        let around = around(&own, caller, &ask.task)?;
        Ok(block_on(caller.workspace.team.answer_plan(&caller.who, &ask, &around))?)
    })
    .await
}

pub(crate) async fn start(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<JobShown>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: StartPlan| {
        let around = around(&own, caller, &ask.task)?;
        Ok(block_on(caller.workspace.team.start_plan(&caller.who, &ask, &around))?)
    })
    .await
}

/// Hands over a page of work. The links on it say what comes with it.
pub(crate) async fn hand_in_page(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Line>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: GiveTask| {
        let (space, who) = (&caller.workspace, &caller.who);
        let task = block_on(space.team.task(who, &ask.task))?;
        let around = match task.line.line.own_page.as_ref() {
            Some(page) => following::around(&own, caller, page)?,
            // The team says what is wrong with it.
            None => Around::default(),
        };
        Ok(block_on(space.team.give_task(who, &ask, &around))?)
    })
    .await
}

pub(crate) async fn hand_over(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Line>> {
    let work = |space: &Workspace, who: &Who, ask: HandOver| block_on(space.team.hand_over(who, &ask));
    act(&server, &caller, request, work).await
}
