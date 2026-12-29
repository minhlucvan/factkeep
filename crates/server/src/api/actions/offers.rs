//! The actions with the agents that come with the program.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};

use crate::Server;
use crate::api::actions::{Did, act_as};
use crate::caller::Caller;
use crate::offered::{self, BeginAgent, OpenAgent, TakeOffer, ThisAgent, TookOffer};
use crate::routes::Answered;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn take(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<TookOffer>> {
    act_as(&server, &caller, request, |caller, ask: TakeOffer| offered::take(caller, &ask)).await
}

pub(crate) async fn begin(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<ThisAgent>> {
    act_as(&server, &caller, request, |caller, ask: BeginAgent| offered::begin(caller, &ask)).await
}

pub(crate) async fn window(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<ThisAgent>> {
    act_as(&server, &caller, request, |caller, ask: OpenAgent| offered::in_window(caller, &ask)).await
}
