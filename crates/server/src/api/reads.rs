//! The way of every read: the table looks at the role, the address is read, and the answer gets a mark.

use std::sync::Arc;

use axum::extract::RawQuery;
use factkeep_team::shapes::Who;
use serde::de::DeserializeOwned;

use crate::Server;
use crate::api::reads::asked::asked;
use crate::caller::Caller;
use crate::refused::Refused;
use crate::routes::{Answered, Json};
use crate::workspace::Workspace;

pub(crate) mod access;
pub(crate) mod asked;
pub(crate) mod canvas;
pub(crate) mod canvas_activity;
pub(crate) mod changed;
pub(crate) mod following;
pub(crate) mod hand_ins;
pub(crate) mod lists;
pub(crate) mod messages;
pub(crate) mod named;
pub(crate) mod news;
pub(crate) mod pages;
pub(crate) mod people;
pub(crate) mod suggestions;
pub(crate) mod views;
pub(crate) mod work;

/// Reads the address, does the work on a thread that may block, and answers.
async fn look<A, T>(
    server: &Arc<Server>,
    caller: &Caller,
    RawQuery(query): RawQuery,
    work: impl FnOnce(&Workspace, &Who, A) -> Result<T, factkeep_team::Error> + Send + 'static,
) -> Answered<T>
where
    A: DeserializeOwned + Send + 'static,
    T: Send + 'static,
{
    let ask = asked(query.as_deref().unwrap_or_default())?;
    Ok(Json(caller.run(server, move |caller| Ok(work(&caller.workspace, &caller.who, ask)?)).await?))
}

/// Does a search or a table.
async fn search<A: DeserializeOwned + Send + 'static, T: Send + 'static>(
    server: Arc<Server>,
    caller: &Caller,
    RawQuery(query): RawQuery,
    work: impl FnOnce(&Caller, &A) -> Result<T, Refused> + Send + 'static,
) -> Answered<T> {
    let ask = named::near(&server, caller, asked(query.as_deref().unwrap_or_default())).await?;
    Ok(Json(caller.search(&server, move |caller| work(caller, &ask)).await?))
}

/// Does a read that needs the server and not only the space.
async fn on<A: DeserializeOwned + Send + 'static, T: Send + 'static>(
    server: Arc<Server>,
    caller: &Caller,
    RawQuery(query): RawQuery,
    work: impl FnOnce(&Server, &Caller, &A) -> Result<T, Refused> + Send + 'static,
) -> Answered<T> {
    let ask = named::near(&server, caller, asked(query.as_deref().unwrap_or_default())).await?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| work(&own, caller, &ask)).await?))
}
