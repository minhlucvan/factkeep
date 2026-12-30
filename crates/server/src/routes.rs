//! What can be asked over HTTP, and the answers as JSON.

use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use axum::Extension;
use axum::Router;
use axum::body::Body;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, RawQuery, Request, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode, Uri};
use axum::middleware::{from_fn, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, post};
use factkeep_contract::wire::{Commit, Get, Histories, Keys, MOST_KEYS, PROTOCOL, Records, Scan, Since};
use factkeep_contract::{At, CommitId, Key, Page, Store, Timestamp, document_type};
use factkeep_review::OnlyPeople;
use factkeep_team::files::Hash;
use factkeep_team::shapes::{
    Answer, Ask, AskPage, Assign, BoardAsk, Changes, ClaimAsk, CloseQuestion, ForPerson, GiveUp, Inbox,
    Judge, Keep, MakeWork, PlaybooksAsk, Push, Queried, Query, Reply, Role, RunStory, RunsAsk, Skip, Start,
    Stop, TipsAsk, TriggerAsk, Who,
};
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::{AsyncRead, ReadBuf};
use tokio::sync::watch;
use tokio::time::Instant;
use tokio_util::io::ReaderStream;

use crate::api::actions::work;
use crate::api::table::{self, ACTIONS, ROUTES};
use crate::api::unknown::unknown;
use crate::caller::{Caller, enter};
use crate::kept;
use crate::load::Place;
use crate::refused::Refused;
use crate::workspace::Workspace;
use crate::{Server, app, body, day, log, login, members, protocol, space, web};

/// The longest that a request may wait for news.
const MOST_WAIT: u64 = 60;
/// While waiting, look again after this long: a claim may have ended, or another program may have written.
const LOOK_AGAIN: Duration = Duration::from_secs(15);
/// While waiting, see this often whether the key is still good.
const KEY_AGAIN: Duration = Duration::from_secs(1);

pub(crate) type Answered<T> = Result<Json<T>, Refused>;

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
    let (keyed, open) = table::routers();
    // These are older than the table. Each one goes when its line in the table is there, and none may be added:
    // `cargo xtask check` has the list.
    let keyed = keyed
        .route("/v1/team/inbox", post(inbox))
        .route("/v1/team/claim", post(claim))
        .route("/v1/team/renew", post(renew))
        .route("/v1/team/assign", post(assign))
        .route("/v1/team/push", post(push))
        .route("/v1/team/ask", post(ask))
        .route("/v1/team/answer", post(answer))
        .route("/v1/team/give_up", post(give_up))
        .route("/v1/team/ask_page", post(ask_page))
        .route("/v1/team/reply", post(reply))
        .route("/v1/team/keep", post(keep))
        .route("/v1/team/make_work", post(make_work))
        .route("/v1/team/close", post(close))
        .route("/v1/team/review", post(review))
        .route("/v1/team/outbox", post(outbox))
        .route("/v1/team/tips", post(tips))
        .route("/v1/team/playbooks", post(playbooks))
        .route("/v1/team/playbook", post(playbook))
        .route("/v1/team/runs", post(runs))
        .route("/v1/team/run", post(run))
        .route("/v1/team/start", post(start))
        .route("/v1/team/skip", post(skip))
        .route("/v1/team/stop", post(stop))
        .route("/v1/team/tools", post(tools))
        .route("/v1/team/query", post(query))
        .route("/v1/team/queried", post(queried))
        .route("/v1/team/trigger", post(trigger))
        .route("/v1/team/task", post(task))
        .route("/v1/team/board", post(board))
        .route("/v1/team/changed", post(changed))
        .merge(members::router())
        .merge(day::router())
        .route("/v1/start", post(start_text))
        .route("/v1/members", post(members))
        .route("/v1/members/role", post(set_role))
        .merge(login::router())
        .route("/v1/{*rest}", any(nothing))
        .layer(from_fn_with_state(Arc::clone(server), enter));
    // Whatever is open answers without a key, so it checks for itself.
    open.merge(keyed)
        .route("/v1/spaces", post(space::add))
        .fallback(web::handle)
        .layer(from_fn(protocol::each))
        .layer(from_fn_with_state(Arc::clone(server), log::each))
        .with_state(Arc::clone(server))
}

async fn nothing(uri: Uri) -> Refused {
    if let Some((_, action)) = uri.path().split_once(ACTIONS) {
        let known = ROUTES.iter().filter_map(|route| route.path.strip_prefix(ACTIONS));
        return unknown(StatusCode::NOT_FOUND, "action", action, known, "docs/openapi.json has all of them");
    }
    Refused::not_found("there is no such route: see docs/server.md")
}

/// That the server runs.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Health {
    /// It is always `true`.
    ok: bool,
    /// The number of the protocol that it speaks.
    protocol: u32,
}

pub(crate) async fn health() -> Json<Health> {
    Json(Health { ok: true, protocol: PROTOCOL })
}

/// Who asks, and with which key.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Me {
    /// The space.
    workspace: String,
    /// What people call the space.
    title: String,
    /// Such as `people/ana` or `agents/researcher`.
    name: Key,
    /// What this key allows.
    role: Role,
    /// Names the key. It is not the key itself.
    key: String,
    /// When the key ends by itself.
    ends_at: Option<Timestamp>,
    /// The key that it came from, if it was made by logging in.
    parent: Option<String>,
    /// The person who logged in. A key that was made by hand has none.
    owner: Option<Key>,
    /// The running copy that asks.
    instance: String,
    /// Why it writes nothing more, if a person put another window in its place.
    #[serde(skip_serializing_if = "Option::is_none")]
    replaced: Option<String>,
    /// Of the program that is the server.
    version: &'static str,
    /// The number of the protocol that it speaks.
    protocol: u32,
    /// The most bytes that one file may have. A larger one is refused with `too_large`.
    largest_file: u64,
}

pub(crate) async fn me(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
) -> Answered<Me> {
    let (key, who) = (caller.key, caller.who);
    let (space, instance) = (key.workspace.clone(), who.instance.clone());
    let largest_file = server.most_file;
    let look = move |server: &Server| {
        let keys = server.folder.keys();
        let replaced =
            if who.name.as_str().starts_with("agents/") { keys.why_replaced(&space, &who)? } else { None };
        Ok((keys.title(&space)?, replaced))
    };
    let (title, replaced) = server.blocking(look).await?;
    Ok(Json(Me {
        workspace: key.workspace,
        title,
        name: key.name,
        role: key.role,
        key: key.id,
        ends_at: key.ends_at,
        parent: key.parent,
        owner: key.owner,
        instance,
        replaced,
        version: env!("CARGO_PKG_VERSION"),
        protocol: PROTOCOL,
        largest_file,
    }))
}

async fn start_text(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<app::StartText> {
    let address = space::address(&server, request.headers(), &caller.key.workspace);
    let ask = body::json(request.into_body()).await?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| app::start_text(&own, caller, &ask, &address)).await?))
}

async fn members(State(server): State<Arc<Server>>, Extension(caller): Extension<Caller>) -> Answered<Value> {
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| app::members(&own, caller)).await?))
}

async fn set_role(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<app::NewRole> {
    let new = body::json(request.into_body()).await?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| app::set_role(&own, caller, &new)).await?))
}

pub(crate) fn few(keys: usize) -> Result<(), Refused> {
    if keys <= MOST_KEYS {
        return Ok(());
    }
    Err(Refused::invalid(format!(
        "this names {keys} facts, and {MOST_KEYS} is the most at once: do it in parts"
    )))
}

pub(crate) async fn store_get(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Records> {
    let Get { keys, at } = body::json(request.into_body()).await?;
    few(keys.len())?;
    let records = caller.run(&server, move |caller| caller.store().read(&keys, at)).await?;
    Ok(Json(Records { records }))
}

pub(crate) async fn store_history(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Histories> {
    let Get { keys, at } = body::json(request.into_body()).await?;
    few(keys.len())?;
    let histories = caller.run(&server, move |caller| caller.store().read_history(&keys, at)).await?;
    Ok(Json(Histories { histories }))
}

pub(crate) async fn store_scan(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Keys> {
    let Scan { scope, page, at } = body::json(request.into_body()).await?;
    few(page.limit)?;
    let keys = caller
        .run(&server, move |caller| Ok(block_on(caller.store().scan(scope.as_ref(), page, at))?))
        .await?;
    Ok(Json(Keys { keys }))
}

/// Refuses a commit that is newer than all of ours. After a restore, whoever follows would wait for it in silence.
pub(crate) fn is_here(caller: &Caller, commit: CommitId) -> Result<(), Refused> {
    if commit.0 > 0 {
        block_on(caller.store().scan(None, Page::first(1), At::Commit(commit)))?;
    }
    Ok(())
}

pub(crate) async fn store_changed(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<factkeep_contract::Changed> {
    let Since { after, limit } = body::json(request.into_body()).await?;
    few(limit)?;
    let look = move |caller: &Caller| {
        is_here(caller, after)?;
        caller.store().read_changed(after, limit)
    };
    Ok(Json(caller.run(&server, look).await?))
}

pub(crate) async fn store_commit(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<factkeep_contract::Committed> {
    let commit: Commit = body::json(request.into_body()).await?;
    let many = [
        commit.writes.len(),
        commit.expected.len(),
        commit.changes.len(),
        commit.still.len(),
        commit.copied.len(),
    ];
    many.into_iter().try_for_each(few)?;
    let own = Arc::clone(&server);
    let work = move |caller: &Caller| {
        let went = commit.writes.iter().filter_map(|write| Some((write.from.clone()?, write.key.clone())));
        let went: Vec<(Key, Key)> = went.collect();
        let done = block_on(caller.store().apply(commit))?;
        // It is written by then, so what goes wrong here must not look like a refusal of it.
        if let Err(refused) = kept::follow_folders(own.folder.keys(), caller, &went) {
            eprintln!("factkeep: a folder that moved is missing from the favourites: {}", refused.json());
        }
        Ok(done)
    };
    Ok(Json(caller.run(&server, work).await?))
}

/// What stands in the address of a file. If it is no text, axum would answer in words of its own.
type Sha = Result<Path<String>, PathRejection>;

fn address(sha: Sha) -> Result<Hash, Refused> {
    let Path(sha) = sha.map_err(|_| Refused::invalid("the address of a file is its SHA-256 in hex"))?;
    sha.parse().map_err(|error: factkeep_team::files::InvalidHash| Refused::invalid(error.to_string()))
}

/// A file on its way out. It keeps its place among the downloads of the key until the end.
struct Download {
    file: tokio::fs::File,
    _place: Place,
}

impl AsyncRead for Download {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.get_mut().file).poll_read(cx, buf)
    }
}

/// What a file is to be sent as.
#[derive(JsonSchema)]
#[expect(dead_code, reason = "it only describes what stands behind `?`")]
pub(crate) struct FileAsk {
    /// The end of the name that the file has with you, such as `pdf`. The answer then has the type of such a file.
    r#as: Option<String>,
}

/// Also answers `HEAD`, for which the body is left out.
pub(crate) async fn file_get(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    sha: Sha,
    RawQuery(query): RawQuery,
) -> Result<Response, Refused> {
    let sha = address(sha)?;
    let place = caller.download()?;
    // Only a type from our own list, which no browser takes for a page.
    let kind = factkeep_review::field(query.as_deref().unwrap_or_default(), "as");
    let kind =
        kind.and_then(|kind| document_type(&format!("a.{kind}"))).unwrap_or("application/octet-stream");
    let files = Arc::clone(&caller.workspace.files);
    let found = server.blocking(move |_| Ok(files.get(&sha)?)).await?;
    let (file, size) = found.ok_or_else(|| Refused::not_found("this file is not here: send it first"))?;
    let file = tokio::fs::File::from_std(file);
    let mut response = Response::new(Body::from_stream(ReaderStream::with_capacity(
        Download { file, _place: place },
        64 * 1024,
    )));
    let headers = response.headers_mut();
    // Someone else made these bytes. No browser may take them for a page of ours.
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(kind));
    headers.insert(CONTENT_DISPOSITION, HeaderValue::from_static("attachment"));
    headers.insert(CONTENT_LENGTH, size.into());
    Ok(response)
}

/// Whether a file was kept.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Kept {
    /// `false` if it was here before.
    new: bool,
}

pub(crate) async fn file_put(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    sha: Sha,
    request: Request,
) -> Result<Response, Refused> {
    caller.run(&server, |caller| Ok(block_on(caller.workspace.team.may_send(&caller.who))?)).await?;
    let sha = address(sha)?;
    let files = Arc::clone(&caller.workspace.files);
    let most = server.most_file;
    let mut pieces = body::Coming::new(request.into_body(), most)?;
    let mut coming = server.blocking(move |_| Ok(files.start(most)?)).await?;
    while let Some(piece) = pieces.next().await? {
        // A thread is taken for each piece, not for as long as a slow client sends.
        coming = server
            .blocking(move |_| {
                coming.add(&piece)?;
                Ok(coming)
            })
            .await?;
    }
    // Sending may take long, and the key may have ended meanwhile.
    let keep = move |caller: &Caller| Ok(caller.workspace.files.finish(coming, Some(&sha))?);
    let new = caller.run(&server, keep).await?;
    let status = if new { StatusCode::CREATED } else { StatusCode::OK };
    Ok((status, Json(Kept { new })).into_response())
}

/// The most tasks that one request may ask for.
const MOST_TASKS: usize = 200;

/// Refuses too many before anyone compares them with each other.
pub(crate) fn few_tasks(tasks: usize) -> Result<(), factkeep_team::Error> {
    if tasks <= MOST_TASKS {
        return Ok(());
    }
    let help = format!("this asks for {tasks} tasks, and {MOST_TASKS} is the most at once: ask in parts");
    Err(factkeep_team::Error::Invalid(help))
}

pub(crate) fn few_parts(push: &Push) -> Result<(), factkeep_team::Error> {
    few_tasks(push.next.len())?;
    let parts = push.artifacts.len() + push.facts.len() + push.used.len();
    if parts <= MOST_KEYS {
        return Ok(());
    }
    let help =
        format!("this push has {parts} parts, and {MOST_KEYS} is the most: push in parts, without `done`");
    Err(factkeep_team::Error::Invalid(help))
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
    Ok(Json(caller.run(&server, move |caller| Ok(work(&caller.workspace, &caller.who, ask)?)).await?))
}

/// Asks for the inbox.
#[derive(Default, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct InboxAsk {
    /// For how many seconds to wait until a task is ready, 60 at most.
    pub(crate) wait: u64,
}

async fn inbox(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Inbox> {
    let InboxAsk { wait } = body::json(request.into_body()).await?;
    Ok(Json(inbox_of(&server, &caller, wait).await?))
}

/// The inbox, and for the login of a computer what waits for its person.
pub(crate) async fn inbox_of(server: &Arc<Server>, caller: &Caller, wait: u64) -> Result<Inbox, Refused> {
    let mut inbox = inbox_after(server, caller, wait).await?;
    if caller.key.kind() == "computer" {
        let own = Arc::clone(server);
        inbox.person = caller.run(server, move |caller| waits_for_the_person(&own, caller)).await?;
        inbox.decide_at = inbox.person.is_some().then(|| "/".into());
    }
    Ok(inbox)
}

/// The login of a computer decides nothing, but its person may, on the page.
fn waits_for_the_person(server: &Server, caller: &Caller) -> Result<Option<ForPerson>, Refused> {
    let Some(parent) = &caller.key.parent else { return Ok(None) };
    let person = server.folder.keys().still_good(parent)?.ok_or_else(Refused::no_key)?;
    if person.role < Role::Approve {
        return Ok(None);
    }
    Ok(Some(block_on(caller.workspace.team.waits_for_people())?))
}

/// The inbox, as soon as a task is ready or the time is over.
pub(crate) async fn inbox_after(server: &Arc<Server>, caller: &Caller, wait: u64) -> Result<Inbox, Refused> {
    in_time(wait)?;
    let end = Instant::now() + Duration::from_secs(wait);
    let mut written = caller.workspace.store.news();
    let mut stop = server.stop.subscribe();
    if wait > 0 {
        let place = caller.turn.wait().await?;
        loop {
            // Marked before looking, so a commit that comes while we look is seen after it.
            let commit = *written.borrow_and_update();
            if caller.offer(server, commit).await? || Instant::now() >= end || *stop.borrow() {
                break;
            }
            something(server, caller, &mut written, &mut stop, end).await?;
        }
        drop(place);
        caller.turn.go_on().await;
    }
    caller.run(server, |caller| Ok(block_on(caller.workspace.team.inbox(&caller.who))?)).await
}

pub(crate) fn in_time(wait: u64) -> Result<(), Refused> {
    if wait <= MOST_WAIT {
        return Ok(());
    }
    Err(Refused::invalid(format!("`wait` is at most {MOST_WAIT} seconds: then ask again")))
}

/// Ends when something was written, the server stops, or it is time to look again. Refuses if the key ends.
async fn something(
    server: &Arc<Server>,
    caller: &Caller,
    written: &mut watch::Receiver<u64>,
    stop: &mut watch::Receiver<bool>,
    end: Instant,
) -> Result<(), Refused> {
    let again = end.min(Instant::now() + LOOK_AGAIN);
    loop {
        tokio::select! {
            _ = written.changed() => break,
            _ = stop.changed() => break,
            () = tokio::time::sleep_until(again) => break,
            () = tokio::time::sleep(KEY_AGAIN) => caller.check_key(server).await?,
        }
    }
    Ok(())
}

/// Looks until there is news, the time is over, or the server stops.
async fn news<T: Send + 'static>(
    server: &Arc<Server>,
    caller: &Caller,
    wait: u64,
    is_news: impl Fn(&T) -> bool,
    look: impl Fn(&Workspace, &Who) -> Result<T, factkeep_team::Error> + Clone + Send + 'static,
) -> Result<T, Refused> {
    in_time(wait)?;
    let end = Instant::now() + Duration::from_secs(wait);
    let mut written = caller.workspace.store.news();
    let mut stop = server.stop.subscribe();
    loop {
        // Marked before looking, so a commit that comes while we look is seen after it.
        written.borrow_and_update();
        let look = look.clone();
        let seen = caller.run(server, move |caller| Ok(look(&caller.workspace, &caller.who)?)).await?;
        if is_news(&seen) || Instant::now() >= end || *stop.borrow() {
            return Ok(seen);
        }
        let place = caller.turn.wait().await?;
        something(server, caller, &mut written, &mut stop, end).await?;
        drop(place);
        caller.turn.go_on().await;
        caller.check_key(server).await?;
    }
}

async fn claim(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Option<work::Yours>> {
    work::has_a_name(&caller)?;
    let asks = caller.clone();
    let claimed =
        team(server, asks, request, |space, who, ask: ClaimAsk| work::take(space, who, &ask)).await?;
    if claimed.0.is_some() {
        caller.took().await;
    }
    Ok(claimed)
}

async fn renew(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, work::RenewAsk { held, minutes }| {
        block_on(space.team.renew(who, &held, minutes))
    })
    .await
}

async fn assign(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: Assign| work::make(space, who, &ask)).await
}

async fn push(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: Push| work::take_in(space, who, &ask)).await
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

async fn ask_page(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: AskPage| block_on(space.team.ask_page(who, &ask))).await
}

async fn reply(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: Reply| block_on(space.team.reply(who, &ask))).await
}

async fn keep(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: Keep| block_on(space.team.keep(who, &ask))).await
}

async fn make_work(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: MakeWork| block_on(space.team.make_work(who, &ask))).await
}

async fn close(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: CloseQuestion| block_on(space.team.close(who, &ask)))
        .await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Nothing {}

async fn review(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, judge: Judge| block_on(space.team.review(who, &judge))).await
}

async fn outbox(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, Nothing {}| block_on(space.team.outbox(who))).await
}

async fn tips(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: TipsAsk| block_on(space.team.tips(who, &ask))).await
}

async fn playbooks(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: PlaybooksAsk| block_on(space.team.playbooks(who, &ask)))
        .await
}

/// Names one.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlaybookAsk {
    /// Its key, such as `sales/playbooks/win`.
    pub(crate) key: Key,
}

async fn playbook(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, PlaybookAsk { key }| block_on(space.team.playbook(who, &key)))
        .await
}

async fn runs(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: RunsAsk| block_on(space.team.runs(who, &ask))).await
}

/// Names one.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct RunAsk {
    /// The run.
    pub(crate) run: Key,
}

async fn run(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, RunAsk { run }| block_on(space.team.run(who, &run))).await
}

async fn start(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: Start| block_on(space.team.start(who, &ask))).await
}

async fn skip(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: Skip| block_on(space.team.skip(who, &ask))).await
}

async fn stop(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<RunStory> {
    caller.by_hand(OnlyPeople::StopRun)?;
    team(server, caller, request, |space, who, ask: Stop| block_on(space.team.stop(who, &ask))).await
}

async fn tools(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, Nothing {}| block_on(space.team.tools(who))).await
}

async fn query(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: Query| block_on(space.team.query(who, &ask))).await
}

/// Asks how far a question to a tool is.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct QueriedAsk {
    /// The task that the question got.
    pub(crate) task: Key,
    /// For how many seconds to wait until it is over, 60 at most.
    #[serde(default)]
    pub(crate) wait: u64,
}

/// Asks what the triggers of some bundles ask, as the one who calls. The server never does so by itself, because only a
/// runner knows what may run on its computer.
async fn trigger(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> impl IntoResponse {
    team(server, caller, request, |space, who, ask: TriggerAsk| block_on(space.team.trigger(who, &ask))).await
}

async fn queried(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Queried> {
    let QueriedAsk { task, wait } = body::json(request.into_body()).await?;
    Ok(Json(queried_after(&server, &caller, task, wait).await?))
}

/// A question to a tool, as soon as it has an answer or failed, or the time is over.
pub(crate) async fn queried_after(
    server: &Arc<Server>,
    caller: &Caller,
    task: Key,
    wait: u64,
) -> Result<Queried, Refused> {
    let look = move |space: &Workspace, who: &Who| block_on(space.team.queried(who, &task));
    news(server, caller, wait, Queried::is_over, look).await
}

/// Names one.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct TaskAsk {
    /// The task.
    pub(crate) task: Key,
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
    caller.run(&server, move |caller| is_here(caller, since)).await?;
    let is_news = |changes: &Changes| !changes.changed.is_empty();
    let look = move |space: &Workspace, who: &Who| block_on(space.team.changed(who, since, limit));
    Ok(Json(news(&server, &caller, wait, is_news, look).await?))
}
