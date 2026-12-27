//! The way of every read: the table looks at the role, the address is read, and the answer gets a mark.

use std::sync::Arc;

use axum::extract::RawQuery;
use factkeep_team::shapes::Who;
use serde::de::DeserializeOwned;

use crate::Server;
use crate::api::reads::asked::asked;
use crate::caller::Caller;
use crate::routes::{Answered, Json};
use crate::workspace::Workspace;

pub(crate) mod asked;
pub(crate) mod people;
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
