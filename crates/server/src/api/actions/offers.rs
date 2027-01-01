//! The actions with the agents that come with the program.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};

use crate::Server;
use crate::api::actions::{Did, act_as};
use crate::caller::Caller;
use crate::offered::{
    self, AgentPrompt, AgentStart, BeginAgent, OpenAgent, PromptAgent, StartAgent, TakeOffer, ThisAgent,
    TookOffer,
};
use crate::returning::{self, BringBack, CameBack, ComeBack, WayBack};
use crate::routes::Answered;
use crate::space;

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

/// The one click on a built-in agent: records a fixed request for the desktop app of this server.
pub(crate) async fn start(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<AgentStart>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: StartAgent| offered::start(&own, caller, &ask)).await
}

/// The one click on a window agent: gives its prompt, and records a fixed open request when a desktop app is here.
pub(crate) async fn prompt(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<AgentPrompt>> {
    let address = space::address(&server, request.headers(), &caller.key.workspace);
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: PromptAgent| {
        offered::prompt(&own, caller, &address, &ask)
    })
    .await
}

/// Gives a person the word for a window that takes the place of another one.
pub(crate) async fn back(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<WayBack>> {
    let address = space::address(&server, request.headers(), &caller.key.workspace);
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: BringBack| {
        returning::bring_back(&own, caller, ask, &address)
    })
    .await
}

/// The new window comes in with that word.
pub(crate) async fn returns(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<CameBack>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: ComeBack| returning::come_back(&own, caller, &ask))
        .await
}
