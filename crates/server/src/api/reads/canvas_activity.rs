//! The Activity drawer of a canvas: what runs, what waits and what was said recently. It writes nothing.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, State};
use factkeep_team::shapes::{CanvasActivity, CanvasActivityAsk};
use pollster::block_on;

use crate::Server;
use crate::api::reads::on;
use crate::caller::Caller;
use crate::routes::Answered;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn activity(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<CanvasActivity> {
    on(server, &caller, query, |server, caller, ask: &CanvasActivityAsk| {
        let mut found = block_on(caller.workspace.team.canvas_activity(&caller.who, ask))?;
        let now = server.clock()();
        for one in &mut found.agents {
            if one.harness {
                one.work = Some(server.works.of(&caller.key.workspace, &one.agent, now));
            }
        }
        Ok(found)
    })
    .await
}
