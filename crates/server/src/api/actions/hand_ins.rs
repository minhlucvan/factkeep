//! The actions of a space that somebody hands in as files.
//!
//! The team says what each reader hears of it. Here it only learns what this caller may see.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_contract::Dependency;
use factkeep_team::shapes::{BackHandIn, DecideHandIn, HandInSpace, HandedBack, HandedIn, WithdrawHandIn};
use pollster::block_on;

use crate::Server;
use crate::api::actions::{Did, act, act_as};
use crate::caller::Caller;
use crate::routes::Answered;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn begin(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<HandedIn>> {
    let work = |caller: &Caller, ask: HandInSpace| {
        Ok(block_on(caller.workspace.team.hand_in(&caller.who, &ask, |key| caller.may_see(key)))?)
    };
    act_as(&server, &caller, request, work).await
}

pub(crate) async fn withdraw(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Dependency>> {
    act(&server, &caller, request, |space, who, ask: WithdrawHandIn| {
        block_on(space.team.withdraw_hand_in(who, &ask))
    })
    .await
}

pub(crate) async fn decide(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Dependency>> {
    let work = |caller: &Caller, ask: DecideHandIn| {
        Ok(block_on(caller.workspace.team.decide_hand_in(&caller.who, &ask, |key| caller.may_see(key)))?)
    };
    act_as(&server, &caller, request, work).await
}

pub(crate) async fn back(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<HandedBack>> {
    let work = |caller: &Caller, ask: BackHandIn| {
        Ok(block_on(caller.workspace.team.take_back_hand_in(&caller.who, &ask))?)
    };
    act_as(&server, &caller, request, work).await
}
