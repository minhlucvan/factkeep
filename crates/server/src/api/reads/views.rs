//! The reads of views. Every number of a view is worked out here, for the one who asked.

use std::sync::Arc;
use std::time::Duration;

use axum::Extension;
use axum::extract::{RawQuery, Request, State};
use factkeep_team::Error;
use factkeep_team::shapes::{
    AskView, AskViewGuide, ScriptTrustAsk, ScriptTrustShown, ShownView, TriedView, TryView, ViewGuide,
    ViewList,
};
use pollster::block_on;

use crate::Server;
use crate::api::lists::Part;
use crate::api::reads::lists::{Lost, whole};
use crate::api::reads::look;
use crate::api::unknown;
use crate::caller::Caller;
use crate::refused::Refused;
use crate::routes::{Answered, Json, Nothing};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// Nobody waits longer for a view. The work looks at the clock too, but only between its parts.
const PATIENCE: Duration = Duration::from_secs(2);

pub(crate) async fn guide(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<ViewGuide> {
    look(&server, &caller, query, |space, who, ask: AskViewGuide| block_on(space.team.view_guide(who, &ask)))
        .await
}

pub(crate) async fn list(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<ViewList>> {
    whole(server, &caller, query, Lost::Others, |_, caller, Nothing {}| {
        Ok(block_on(caller.workspace.team.views(&caller.who))?)
    })
    .await
}

pub(crate) async fn answer(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<ShownView> {
    let ask = unknown::content(request.into_body()).await?;
    Ok(Json(answered(&server, &caller, ask).await?))
}

/// What the scripts of one page or view version are trusted for, and what it reads and may reach.
pub(crate) async fn script_trust(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<ScriptTrustShown> {
    let ask: ScriptTrustAsk = crate::api::reads::asked::asked(query.0.as_deref().unwrap_or_default())?;
    let off = server.scripts_off(&caller.key.workspace);
    let work =
        move |caller: &Caller| Ok(block_on(caller.workspace.team.script_trust(&caller.who, &ask, off))?);
    Ok(Json(caller.run(&server, work).await?))
}

pub(crate) async fn try_it(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<TriedView> {
    let ask = unknown::content(request.into_body()).await?;
    Ok(Json(tried(&server, &caller, ask).await?))
}

/// Works a view out for this caller.
pub(crate) async fn answered(
    server: &Arc<Server>,
    caller: &Caller,
    ask: AskView,
) -> Result<ShownView, Refused> {
    let work = move |caller: &Caller| Ok(block_on(caller.workspace.team.view_answer(&caller.who, &ask))?);
    soon(caller.read_all(server, work)).await
}

/// Tries a file for this caller.
pub(crate) async fn tried(server: &Arc<Server>, caller: &Caller, ask: TryView) -> Result<TriedView, Refused> {
    let work = move |caller: &Caller| Ok(block_on(caller.workspace.team.try_view(&caller.who, &ask))?);
    soon(caller.read_all(server, work)).await
}

/// Ends with the same words for everybody. How long it took can tell how much there is, also of what is hidden.
async fn soon<T>(work: impl Future<Output = Result<T, Refused>>) -> Result<T, Refused> {
    tokio::time::timeout(PATIENCE, work).await.unwrap_or_else(|_| Err(Error::Slow.into()))
}
