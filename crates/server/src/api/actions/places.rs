//! The actions of a page or a folder with all that lies below it.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_team::shapes::{MovePlace, MovedPlace, RestorePlace, TrashPlace, TurnedPlace};

use crate::api::actions::{Did, act_as};
use crate::caller::Caller;
use crate::routes::Answered;
use crate::{Server, places};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn go(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<MovedPlace>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: MovePlace| places::go(&own, caller, &ask)).await
}

pub(crate) async fn trash(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<TurnedPlace>> {
    act_as(&server, &caller, request, |caller, ask: TrashPlace| places::trash(caller, &ask)).await
}

pub(crate) async fn restore(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<TurnedPlace>> {
    act_as(&server, &caller, request, |caller, ask: RestorePlace| places::restore(caller, ask)).await
}
