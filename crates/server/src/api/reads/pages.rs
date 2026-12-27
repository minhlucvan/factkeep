//! The reads of pages: what they were, who made them, and what people call them.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, Request, State};
use axum::http::HeaderMap;
use axum::response::Response;
use factkeep_contract::{Key, Version};
use factkeep_review::{ArtifactShown, FileShown, Form, Home, Saved};
use factkeep_team::shapes::Outbox;
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Server;
use crate::api::reads::asked::asked;
use crate::api::reads::on;
use crate::app::{self, MadeBy, NamesAsk, NamesShown, StartAsk, StartText};
use crate::caller::Caller;
use crate::editor::{self, Opened, TRIES, Versions};
use crate::favourites::{self, Favourites};
use crate::refused::Refused;
use crate::routes::{Answered, Json, Nothing};
use crate::{body, space, web};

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

/// Which page to read.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PageAsk {
    key: Key,
    /// Without it, the newest.
    #[serde(default)]
    version: Option<Version>,
    /// The older version to compare with. Without it, the one that a person decided on last.
    #[serde(default)]
    since: Option<Version>,
}

/// A page, or any other fact.
#[derive(JsonSchema, Serialize)]
pub(crate) struct PageRead {
    key: Key,
    version: Version,
    /// The newest version.
    newest: Version,
    /// The text, if the page is in Markdown.
    text: Option<PageText>,
    /// What a person needs to judge this version.
    review: ArtifactShown,
}

/// A page in Markdown, open to be read and changed.
#[derive(JsonSchema, Serialize)]
pub(crate) struct PageText {
    /// The text as it is stored.
    markdown: String,
    #[serde(flatten)]
    page: Opened,
}

pub(crate) async fn page(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<PageRead> {
    on(server, &caller, query, |server, caller, ask: &PageAsk| {
        let desk = app::desk(caller);
        for _ in 0..TRIES {
            let review = block_on(desk.artifact(&ask.key, ask.version, ask.since))?;
            let (version, newest) = (review.version, review.latest);
            let text = if review.kind == Form::Document {
                let (markdown, page) = editor::with_text(server, caller, &ask.key, version)?;
                if page.shown.newest != newest {
                    // Someone wrote between the two looks, so they are not of one moment.
                    continue;
                }
                Some(PageText { markdown, page })
            } else {
                None
            };
            return Ok(PageRead { key: ask.key.clone(), version, newest, text, review });
        }
        Err(Refused::busy("many people change this page at this moment: read it again"))
    })
    .await
}

/// Which file of a folder.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct FileOfPage {
    key: Key,
    version: Version,
    /// The older version to compare with.
    #[serde(default)]
    since: Option<Version>,
    /// Where the file stands in the folder.
    path: String,
}

pub(crate) async fn file(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<FileShown> {
    on(server, &caller, query, |_, caller, FileOfPage { key, version, since, path }: &FileOfPage| {
        Ok(block_on(app::desk(caller).file(key, *version, *since, path))?)
    })
    .await
}

/// What waits for a person, and what became of the work of whoever asks.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Waits {
    #[serde(flatten)]
    all: Home,
    /// What whoever asks has asked for, and what of their own work waits.
    yours: Outbox,
}

pub(crate) async fn waiting(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Waits> {
    on(server, &caller, query, |_, caller, Nothing {}| {
        let all = block_on(app::desk(caller).home())?;
        Ok(Waits { all, yours: block_on(caller.workspace.team.outbox(&caller.who))? })
    })
    .await
}

pub(crate) async fn start_text(
    State(server): Here,
    Extension(caller): Asker,
    headers: HeaderMap,
    query: RawQuery,
) -> Answered<StartText> {
    let address = space::address(&server, &headers, &caller.key.workspace);
    let work = move |server: &Server, caller: &Caller, ask: &StartAsk| {
        app::start_text(server, caller, ask, &address)
    };
    on(server, &caller, query, work).await
}
