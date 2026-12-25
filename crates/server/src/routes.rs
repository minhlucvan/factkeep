//! What can be asked over HTTP, and the answers as JSON.

use std::sync::Arc;
use std::time::Duration;

use axum::Extension;
use axum::Router;
use axum::body::Body;
use axum::extract::{Path, Request, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::from_fn_with_state;
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get, post};
use factkeep_contract::wire::{Commit, Get, Histories, Keys, MOST_KEYS, Records, Scan, Since};
use factkeep_contract::{CommitId, Key, Store};
use factkeep_team::shapes::{
    Answer, Ask, Assign, BoardAsk, Changes, ClaimAsk, GiveUp, Held, Inbox, Push, Role, Who,
};
use pollster::block_on;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::time::Instant;
use tokio_util::io::ReaderStream;

use crate::caller::{Caller, enter};
use crate::files::Sha;
use crate::refused::Refused;
use crate::workspace::Workspace;
use crate::{Server, body, log, mcp, page, web};

/// The longest that a request may wait for news.
const MOST_WAIT: u64 = 60;
/// While waiting, look again after this long: a claim may have ended, or another program may have written.
const LOOK_AGAIN: Duration = Duration::from_secs(15);
/// While waiting, see this often whether the key is still good.
const KEY_AGAIN: Duration = Duration::from_secs(2);

type Answered<T> = Result<Json<T>, Refused>;

pub(crate) struct Json<T>(pub T);

impl<T: Serialize> IntoResponse for Json<T> {
    fn into_response(self) -> Response {
        match serde_json::to_vec(&self.0) {
            Ok(bytes) => {
                ([(CONTENT_TYPE, HeaderValue::from_static("application/json"))], bytes).into_response()
            }
            Err(error) => {
                Refused::broken(&format!("an answer could not be written: {error}")).into_response()
            }
        }
    }
}

pub(crate) fn router(server: &Arc<Server>) -> Router {
    // Whatever is added here needs a key. Only what is added below the line does not.
    let keyed = Router::new()
        .route("/v1/me", get(me))
        .route("/v1/store/get", post(store_get))
        .route("/v1/store/history", post(store_history))
        .route("/v1/store/scan", post(store_scan))
        .route("/v1/store/changed", post(store_changed))
        .route("/v1/store/commit", post(store_commit))
        .route("/v1/files/{sha}", get(file_get).put(file_put))
        .route("/v1/team/inbox", post(inbox))
        .route("/v1/team/claim", post(claim))
        .route("/v1/team/renew", post(renew))
        .route("/v1/team/assign", post(assign))
        .route("/v1/team/push", post(push))
        .route("/v1/team/ask", post(ask))
        .route("/v1/team/answer", post(answer))
        .route("/v1/team/give_up", post(give_up))
        .route("/v1/team/outbox", post(outbox))
        .route("/v1/team/task", post(task))
        .route("/v1/team/board", post(board))
        .route("/v1/team/changed", post(changed))
        .route("/v1/{*rest}", any(nothing))
        .route("/mcp", any(mcp::handle))
        .layer(from_fn_with_state(Arc::clone(server), enter));
    Router::new()
        .merge(keyed)
        // Everything below this line answers without a key, so it checks for itself.
        .route("/healthz", get(|| async { Json(json!({"ok": true})) }))
        .route("/sign-in", post(page::sign_in))
        .route("/sign-out", post(page::sign_out))
        .fallback(web::handle)
        .layer(from_fn_with_state(Arc::clone(server), log::each))
        .with_state(Arc::clone(server))
}

async fn nothing() -> Refused {
    Refused::not_found("there is no such route: see docs/server.md")
}

async fn me(Extension(caller): Extension<Caller>) -> Json<serde_json::Value> {
    let key = &caller.key;
    Json(json!({
        "workspace": key.workspace, "name": key.name, "role": key.role, "key": key.id, "ends_at": key.ends_at,
        "instance": caller.who.instance, "version": env!("CARGO_PKG_VERSION"),
    }))
}

fn few(keys: usize) -> Result<(), Refused> {
    if keys <= MOST_KEYS {
        return Ok(());
    }
    Err(Refused::invalid(format!("this asks for {keys} keys, and {MOST_KEYS} is the most: ask in parts")))
}

async fn store_get(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Records> {
    let Get { keys, at } = body::json(request.into_body()).await?;
    few(keys.len())?;
    let records = server.blocking(move |_| Ok(block_on(caller.store().get_many(&keys, at))?)).await?;
    Ok(Json(Records { records }))
}

async fn store_history(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Histories> {
    let Get { keys, at } = body::json(request.into_body()).await?;
    few(keys.len())?;
    let histories = server.blocking(move |_| Ok(block_on(caller.store().history(&keys, at))?)).await?;
    Ok(Json(Histories { histories }))
}

async fn store_scan(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Keys> {
    let Scan { scope, page, at } = body::json(request.into_body()).await?;
    few(page.limit)?;
    let keys = server.blocking(move |_| Ok(block_on(caller.store().scan(scope.as_ref(), page, at))?)).await?;
    Ok(Json(Keys { keys }))
}

async fn store_changed(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<factkeep_contract::Changed> {
    let Since { after, limit } = body::json(request.into_body()).await?;
    few(limit)?;
    Ok(Json(server.blocking(move |_| Ok(block_on(caller.store().changed(after, limit))?)).await?))
}

async fn store_commit(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<factkeep_contract::Committed> {
    let Commit { writes, expected, by } = body::json(request.into_body()).await?;
    few(writes.len().max(expected.len()))?;
    Ok(Json(server.blocking(move |_| Ok(block_on(caller.store().commit(writes, expected, by))?)).await?))
}

fn address(sha: &str) -> Result<Sha, Refused> {
    Sha::parse(sha)
        .ok_or_else(|| Refused::invalid("a file is named by its SHA-256, as 64 lower case hex digits"))
}

/// Also answers `HEAD`, for which the body is left out.
async fn file_get(
    Extension(caller): Extension<Caller>,
    Path(sha): Path<String>,
) -> Result<Response, Refused> {
    let sha = address(&sha)?;
    let found = caller.workspace.files.read(&sha).await;
    let found = found.map_err(|error| Refused::broken(&format!("a file could not be read: {error}")))?;
    let (file, size) = found.ok_or_else(|| Refused::not_found("this file is not here: send it first"))?;
    let mut response = Response::new(Body::from_stream(ReaderStream::with_capacity(file, 64 * 1024)));
    let headers = response.headers_mut();
    // Someone else made these bytes. No browser may take them for a page of ours.
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/octet-stream"));
    headers.insert(CONTENT_DISPOSITION, HeaderValue::from_static("attachment"));
    headers.insert(CONTENT_LENGTH, size.into());
    Ok(response)
}

async fn file_put(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    Path(sha): Path<String>,
    request: Request,
) -> Result<Response, Refused> {
    may_write(&caller.who)?;
    let sha = address(&sha)?;
    let failed = |error: std::io::Error| Refused::broken(&format!("a file could not be kept: {error}"));
    let files = Arc::clone(&caller.workspace.files);
    let mut coming = body::Coming::new(request.into_body(), server.most_file)?;
    let mut file = files.start().await?;
    while let Some(piece) = coming.next().await? {
        file.add(&piece).await.map_err(failed)?;
    }
    match files.finish(file, &sha).await.map_err(failed)? {
        Some(new) => {
            let status = if new { StatusCode::CREATED } else { StatusCode::OK };
            Ok((status, Json(json!({"new": new}))).into_response())
        }
        None => Err(Refused::invalid(
            "the bytes have another SHA-256 than the address: nothing was kept. Send the whole file again",
        )),
    }
}

pub(crate) fn may_write(who: &Who) -> Result<(), Refused> {
    if who.role >= Role::Work {
        return Ok(());
    }
    let message = "your key may only read: ask for a key that may work";
    Err(Refused::new(StatusCode::FORBIDDEN, "forbidden", message))
}

/// Reads the body, does the work on a thread that may block, and answers.
async fn team<A, T>(
    server: Arc<Server>,
    caller: Caller,
    request: Request,
    work: impl FnOnce(&Workspace, &Who, A) -> Result<T, factkeep_team::Error> + Send + 'static,
) -> Answered<T>
where
    A: serde::de::DeserializeOwned + Send + 'static,
    T: Send + 'static,
{
    let ask = body::json(request.into_body()).await?;
    Ok(Json(server.blocking(move |_| Ok(work(&caller.workspace, &caller.who, ask)?)).await?))
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct InboxAsk {
    wait: u64,
}

async fn inbox(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Inbox> {
    let InboxAsk { wait } = body::json(request.into_body()).await?;
    Ok(Json(inbox_after(&server, &caller, wait).await?))
}

/// The inbox, as soon as a task is ready or the time is over.
pub(crate) async fn inbox_after(server: &Arc<Server>, caller: &Caller, wait: u64) -> Result<Inbox, Refused> {
    news(
        server,
        caller,
        wait,
        |inbox: &Inbox| !inbox.ready.is_empty(),
        |workspace, who| block_on(workspace.team.inbox(who)),
    )
    .await
}

/// Looks until there is news, the time is over, or the server stops.
async fn news<T: Send + 'static>(
    server: &Arc<Server>,
    caller: &Caller,
    wait: u64,
    is_news: impl Fn(&T) -> bool,
    look: impl Fn(&Workspace, &Who) -> Result<T, factkeep_team::Error> + Clone + Send + 'static,
) -> Result<T, Refused> {
    if wait > MOST_WAIT {
        return Err(Refused::invalid(format!("`wait` is at most {MOST_WAIT} seconds: then ask again")));
    }
    let end = Instant::now() + Duration::from_secs(wait);
    let mut written = caller.workspace.store.news();
    let mut stop = server.stop.subscribe();
    loop {
        // Marked before looking, so a commit that comes while we look is seen after it.
        written.borrow_and_update();
        let (workspace, who, look) = (Arc::clone(&caller.workspace), caller.who.clone(), look.clone());
        let seen = server.blocking(move |_| Ok(look(&workspace, &who)?)).await?;
        if is_news(&seen) || Instant::now() >= end || *stop.borrow() {
            return Ok(seen);
        }
        let place = caller.turn.wait().await?;
        let again = end.min(Instant::now() + LOOK_AGAIN);
        loop {
            tokio::select! {
                _ = written.changed() => break,
                _ = stop.changed() => break,
                () = tokio::time::sleep_until(again) => break,
                () = tokio::time::sleep(KEY_AGAIN) => {
                    server.still_good(caller.key.id.clone()).await?.ok_or_else(Refused::no_key)?;
                }
            }
        }
        drop(place);
        caller.turn.go_on().await;
        server.still_good(caller.key.id.clone()).await?.ok_or_else(Refused::no_key)?;
    }
}

async fn claim(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: ClaimAsk| block_on(space.team.claim(who, &ask))).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RenewAsk {
    held: Held,
    #[serde(default)]
    minutes: Option<u32>,
}

async fn renew(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, RenewAsk { held, minutes }| {
        block_on(space.team.renew(who, &held, minutes))
    })
    .await
}

async fn assign(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: Assign| block_on(space.team.assign(who, &ask))).await
}

async fn push(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: Push| block_on(space.team.push(who, &ask))).await
}

async fn ask(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: Ask| block_on(space.team.ask(who, &ask))).await
}

async fn answer(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: Answer| block_on(space.team.answer(who, &ask))).await
}

async fn give_up(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: GiveUp| block_on(space.team.give_up(who, &ask))).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nothing {}

async fn outbox(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, Nothing {}| block_on(space.team.outbox(who))).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TaskAsk {
    task: Key,
}

async fn task(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, TaskAsk { task }| block_on(space.team.task(who, &task))).await
}

async fn board(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: BoardAsk| block_on(space.team.board(who, &ask))).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChangedAsk {
    since: CommitId,
    #[serde(default = "hundred")]
    limit: usize,
    #[serde(default)]
    wait: u64,
}

fn hundred() -> usize {
    100
}

async fn changed(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Changes> {
    let ChangedAsk { since, limit, wait } = body::json(request.into_body()).await?;
    few(limit)?;
    let is_news = |changes: &Changes| !changes.changed.is_empty();
    let look = move |space: &Workspace, who: &Who| block_on(space.team.changed(who, since, limit));
    Ok(Json(news(&server, &caller, wait, is_news, look).await?))
}
