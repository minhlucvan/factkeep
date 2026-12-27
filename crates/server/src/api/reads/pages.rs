//! The reads of pages: what they were, who made them, and what people call them.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, Request, State};
use axum::response::Response;
use factkeep_contract::{Key, Version};
use factkeep_review::Saved;
use pollster::block_on;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::Server;
use crate::api::reads::asked::asked;
use crate::api::reads::on;
use crate::app::{self, MadeBy, NamesAsk, NamesShown};
use crate::caller::Caller;
use crate::editor::{self, Versions};
use crate::favourites::{self, Favourites};
use crate::refused::Refused;
use crate::routes::{Answered, Json, Nothing};
use crate::{body, web};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// Which page.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct OfPage {
    key: Key,
}

pub(crate) async fn versions(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Versions> {
    on(server, &caller, query, |_, caller, ask: &OfPage| editor::versions(caller, &ask.key)).await
}

pub(crate) async fn made(State(server): Here, Extension(caller): Asker, query: RawQuery) -> Answered<MadeBy> {
    on(server, &caller, query, |_, caller, ask: &OfPage| app::made(caller, &ask.key)).await
}

/// What to save of a page.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ContentAsk {
    key: Key,
    /// Without it, the newest.
    #[serde(default)]
    version: Option<Version>,
    /// One file, if the page is a folder of files.
    #[serde(default)]
    path: Option<String>,
    /// Whether to give all that is stored, as JSON, and not only the content.
    #[serde(default)]
    all: bool,
}

pub(crate) async fn content(
    State(server): Here,
    Extension(caller): Asker,
    RawQuery(query): RawQuery,
) -> Result<Response, Refused> {
    let ContentAsk { key, version, path, all } = asked(query.as_deref().unwrap_or_default())?;
    let part = match path {
        Some(_) if all => return Err(Refused::invalid("name a `path` or say `all`, and not both")),
        Some(path) => Saved::File(path),
        None if all => Saved::All,
        None => Saved::Body,
    };
    let work = move |caller: &Caller| Ok(block_on(app::desk(caller).saved(&key, version, part))?);
    Ok(web::send(caller.run(&server, work).await?))
}

pub(crate) async fn names(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<NamesShown> {
    let ask: NamesAsk = body::json(request.into_body()).await?;
    Ok(Json(caller.run(&server, move |caller| app::names(caller, &ask)).await?))
}

pub(crate) async fn favourites(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Favourites> {
    on(server, &caller, query, |server, caller, Nothing {}| favourites::look(server, caller)).await
}
