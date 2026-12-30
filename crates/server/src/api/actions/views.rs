//! The actions of a view.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_team::shapes::{ApproveView, SaveView, SavedView, ScriptTrustShown, SwitchView, TrustSet};
use pollster::block_on;

use crate::Server;
use crate::api::actions::{Did, act, act_as};
use crate::caller::Caller;
use crate::routes::Answered;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn save(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<SavedView>> {
    act(&server, &caller, request, |space, who, ask: SaveView| block_on(space.team.save_view(who, &ask)))
        .await
}

pub(crate) async fn approve(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<SavedView>> {
    act(&server, &caller, request, |space, who, ask: ApproveView| {
        block_on(space.team.approve_view(who, &ask))
    })
    .await
}

pub(crate) async fn switch(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<SwitchView>> {
    act(&server, &caller, request, |space, who, ask: SwitchView| block_on(space.team.switch_view(who, &ask)))
        .await
}

/// Trusts the scripts of one version for me or for everybody, or takes that back.
pub(crate) async fn trust(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<ScriptTrustShown>> {
    let own = std::sync::Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: TrustSet| {
        let off = own.scripts_off(&caller.key.workspace);
        Ok(block_on(caller.workspace.team.set_script_trust(&caller.who, &ask, off))?)
    })
    .await
}
