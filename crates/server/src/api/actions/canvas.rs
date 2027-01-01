//! The actions of a canvas proposal: propose it, accept or reject it, or undo an accepted one.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_contract::{CanvasProposalAct, Key, Version};
use factkeep_team::shapes::{
    ApproveCanvasPage, CanvasPageShown, CanvasProposalDone, CreateCanvasTasks, DecideCanvasProposal,
    GiveCanvas, GivenCanvas, NewCanvasPage, ProposeCanvas, UndoCanvasProposal, UpdateCanvasPage,
};
use pollster::block_on;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::Server;
use crate::api::actions::{Did, act};
use crate::caller::Caller;
use crate::routes::Answered;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn propose(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<CanvasProposalDone>> {
    act(&server, &caller, request, |space, who, ask: ProposeCanvas| {
        block_on(space.team.propose_canvas(who, &ask))
    })
    .await
}

pub(crate) async fn give(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<GivenCanvas>> {
    act(&server, &caller, request, |space, who, ask: GiveCanvas| block_on(space.team.give_canvas(who, &ask)))
        .await
}

/// The proposal and its version that a person read, for an accept or a reject.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct TurnProposal {
    /// The proposal.
    proposal: Key,
    /// The version of the proposal that was read.
    saw: Version,
}

fn turn(act: CanvasProposalAct, ask: TurnProposal) -> DecideCanvasProposal {
    DecideCanvasProposal { proposal: ask.proposal, saw: ask.saw, act }
}

pub(crate) async fn accept(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<CanvasProposalDone>> {
    act(&server, &caller, request, |space, who, ask: TurnProposal| {
        block_on(space.team.decide_canvas_proposal(who, &turn(CanvasProposalAct::Accept, ask)))
    })
    .await
}

pub(crate) async fn reject(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<CanvasProposalDone>> {
    act(&server, &caller, request, |space, who, ask: TurnProposal| {
        block_on(space.team.decide_canvas_proposal(who, &turn(CanvasProposalAct::Reject, ask)))
    })
    .await
}

pub(crate) async fn undo(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<CanvasProposalDone>> {
    act(&server, &caller, request, |space, who, ask: UndoCanvasProposal| {
        block_on(space.team.undo_canvas_proposal(who, &ask))
    })
    .await
}

pub(crate) async fn page(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<CanvasPageShown>> {
    act(&server, &caller, request, |space, who, ask: NewCanvasPage| {
        block_on(space.team.new_canvas_page(who, &ask))
    })
    .await
}

pub(crate) async fn page_update(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<CanvasPageShown>> {
    act(&server, &caller, request, |space, who, ask: UpdateCanvasPage| {
        block_on(space.team.update_canvas_page(who, &ask))
    })
    .await
}

pub(crate) async fn page_approve(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<CanvasPageShown>> {
    act(&server, &caller, request, |space, who, ask: ApproveCanvasPage| {
        block_on(space.team.approve_canvas_page(who, &ask))
    })
    .await
}

pub(crate) async fn create_tasks(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<CanvasPageShown>> {
    act(&server, &caller, request, |space, who, ask: CreateCanvasTasks| {
        block_on(space.team.create_canvas_tasks(who, &ask))
    })
    .await
}
