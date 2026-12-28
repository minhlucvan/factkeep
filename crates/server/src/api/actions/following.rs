//! The actions of work that follows a page. The team does them, and here is only what the server adds: who the people are,
//! where the links of a page lead, and whether the page still stands at its address.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_review::OnlyPeople;
use factkeep_team::shapes::{
    DecideSteps, Follow, Followed, GiveStep, PageSteps, PlaceResult, ReadFrom, ReadSteps, RunLine, SendBack,
    Sign, StepDone, Who,
};
use pollster::block_on;

use crate::Server;
use crate::api::actions::{Did, act, act_as};
use crate::api::reads::following::around;
use crate::api::reads::named::to_change;
use crate::caller::Caller;
use crate::routes::Answered;
use crate::workspace::Workspace;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn read(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<ReadFrom>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: ReadSteps| {
        let key = to_change(caller, None, Some(&ask.key))?;
        let around = around(&own, caller, &key)?;
        let ask = ReadSteps { key, ..ask };
        Ok(block_on(caller.workspace.team.read_steps(&caller.who, &ask, &around))?)
    })
    .await
}

pub(crate) async fn decide(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<PageSteps>> {
    act_as(&server, &caller, request, |caller, ask: DecideSteps| {
        let ask = DecideSteps { key: to_change(caller, None, Some(&ask.key))?, ..ask };
        Ok(block_on(caller.workspace.team.decide_steps(&caller.who, &ask))?)
    })
    .await
}

pub(crate) async fn follow(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Followed>> {
    act_as(&server, &caller, request, |caller, ask: Follow| {
        let ask = Follow { key: to_change(caller, None, Some(&ask.key))?, ..ask };
        Ok(block_on(caller.workspace.team.follow(&caller.who, &ask))?)
    })
    .await
}

pub(crate) async fn give(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<RunLine>> {
    let work =
        |space: &Workspace, who: &Who, ask: GiveStep| Ok(block_on(space.team.give_step(who, &ask))?.line);
    act(&server, &caller, request, work).await
}

pub(crate) async fn done(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<RunLine>> {
    let work =
        |space: &Workspace, who: &Who, ask: StepDone| Ok(block_on(space.team.step_done(who, &ask))?.line);
    act(&server, &caller, request, work).await
}

pub(crate) async fn sign(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<RunLine>> {
    let work = |space: &Workspace, who: &Who, ask: Sign| Ok(block_on(space.team.sign(who, &ask))?.line);
    act(&server, &caller, request, work).await
}

pub(crate) async fn send_back(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<RunLine>> {
    act_as(&server, &caller, request, |caller, ask: SendBack| {
        // An agent hears from the team whose turn it is, and to name its claim.
        if ask.held.is_none() && !caller.key.is_agent() {
            caller.by_hand(OnlyPeople::SendBack)?;
        }
        Ok(block_on(caller.workspace.team.send_back(&caller.who, &ask))?.line)
    })
    .await
}

pub(crate) async fn place(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<RunLine>> {
    let work = |space: &Workspace, who: &Who, ask: PlaceResult| {
        Ok(block_on(space.team.place_result(who, &ask))?.line)
    };
    act(&server, &caller, request, work).await
}
