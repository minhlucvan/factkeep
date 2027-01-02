//! The fixed requests that the desktop app of this server carries out: it watches for them, and says what became of
//! them. Only a person's session may, and only fixed things are ever asked for.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, Request, State};

use crate::Server;
use crate::api::actions::{Did, It, act_as};
use crate::api::reads::asked::asked;
use crate::caller::Caller;
use crate::desktop::{self, DesktopDone, Pending};
use crate::routes::{Answered, Json, Nothing};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// GET /v1/desktop/next: what waits for the desktop app of this space, and that it is there now.
pub(crate) async fn next(
    State(server): Here,
    Extension(caller): Asker,
    RawQuery(query): RawQuery,
) -> Answered<Pending> {
    // Like every read of the table: an unknown name in the address is said, not passed over.
    let Nothing {} = asked(query.as_deref().unwrap_or_default())?;
    let own = Arc::clone(&server);
    let pending = caller.run(&server, move |caller| desktop::take(&own, caller)).await?;
    Ok(Json(pending))
}

/// POST /v1/do/desktop.done: what became of one fixed request that the desktop app took.
pub(crate) async fn done(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<It>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: DesktopDone| {
        desktop::finished(&own, caller, &ask).map(|()| It {})
    })
    .await
}
