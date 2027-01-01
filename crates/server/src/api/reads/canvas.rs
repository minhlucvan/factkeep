//! Reading a canvas as an outline, and the proposals that wait for it.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, State};
use factkeep_team::shapes::{CanvasProposals, CanvasProposalsAsk, CanvasShown, ReadCanvas};
use pollster::block_on;

use crate::Server;
use crate::api::reads::on;
use crate::caller::Caller;
use crate::routes::Answered;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn read(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<CanvasShown> {
    on(server, &caller, query, |_, caller, ask: &ReadCanvas| {
        Ok(block_on(caller.workspace.team.read_canvas(&caller.who, ask))?)
    })
    .await
}

pub(crate) async fn proposals(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<CanvasProposals> {
    on(server, &caller, query, |_, caller, ask: &CanvasProposalsAsk| {
        Ok(block_on(caller.workspace.team.canvas_proposals(&caller.who, ask))?)
    })
    .await
}
