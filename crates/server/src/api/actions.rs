//! The way of every action: the table looks at the role, then the content is read, then it is done, then answered.
//!
//! An action answers shortly. What a page or a task holds is read with a read.

use std::sync::Arc;

use axum::extract::Request;
use factkeep_contract::CommitId;
use factkeep_team::shapes::Who;
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::Server;
use crate::api::reads::named;
use crate::api::unknown;
use crate::caller::Caller;
use crate::refused::Refused;
use crate::routes::{Answered, Json};
use crate::workspace::Workspace;

pub(crate) mod access;
pub(crate) mod briefs;
pub(crate) mod collections;
pub(crate) mod desktop;
pub(crate) mod following;
pub(crate) mod hand_ins;
pub(crate) mod jobs;
pub(crate) mod kinds;
pub(crate) mod messages;
pub(crate) mod offers;
pub(crate) mod pages;
pub(crate) mod people;
pub(crate) mod places;
pub(crate) mod questions;
pub(crate) mod rename;
pub(crate) mod suggestions;
pub(crate) mod threads;
pub(crate) mod views;
pub(crate) mod work;

/// What an action did.
#[derive(JsonSchema, Serialize)]
#[schemars(rename = "Did{T}")]
pub(crate) struct Did<T> {
    /// The newest commit of the space. What this action wrote is in it or before it.
    commit: CommitId,
    #[serde(flatten)]
    did: T,
}

/// Nothing more to say.
#[derive(JsonSchema, Serialize)]
pub(crate) struct It {}

/// Reads the content, does the work on a thread that may block, and answers.
async fn act<A, T>(
    server: &Arc<Server>,
    caller: &Caller,
    request: Request,
    work: impl FnOnce(&Workspace, &Who, A) -> Result<T, factkeep_team::Error> + Send + 'static,
) -> Answered<Did<T>>
where
    A: DeserializeOwned + Send + 'static,
    T: Send + 'static,
{
    act_as(server, caller, request, |caller, ask| Ok(work(&caller.workspace, &caller.who, ask)?)).await
}

/// The same for work that is not of the team: it needs to know the whole caller, and says itself how it refuses.
pub(crate) async fn act_as<A, T>(
    server: &Arc<Server>,
    caller: &Caller,
    request: Request,
    work: impl FnOnce(&Caller, A) -> Result<T, Refused> + Send + 'static,
) -> Answered<Did<T>>
where
    A: DeserializeOwned + Send + 'static,
    T: Send + 'static,
{
    let ask = named::near(server, caller, unknown::content(request.into_body()).await).await?;
    let work = move |caller: &Caller| {
        let did = work(caller, ask)?;
        Ok(Did { commit: caller.workspace.store.last(), did })
    };
    Ok(Json(caller.run(server, work).await?))
}
