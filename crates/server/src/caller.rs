//! Who asks. Every route but three is behind [`enter`], which finds the key, its workspace and its name.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::header::{AUTHORIZATION, HOST, ORIGIN};
use axum::http::request::Parts;
use axum::http::{HeaderMap, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use factkeep_contract::{Author, Key};
use factkeep_team::shapes::Who;
use tokio::sync::{Mutex, OwnedSemaphorePermit, Semaphore};

use crate::Server;
use crate::keys::KeyLine;
use crate::refused::Refused;
use crate::workspace::{Guarded, Workspace};

/// How many requests of one key run at once. More wait for a moment.
const AT_ONCE: usize = 32;
/// How many requests of one key may wait for news.
const WAITING: usize = 256;
/// How long a request waits for its turn.
const PATIENCE: Duration = Duration::from_secs(5);

const INSTANCE: &str = "x-factkeep-instance";
const MODEL: &str = "x-factkeep-model";

/// Who asks, and what they can reach. There is no other way to a workspace.
#[derive(Clone)]
pub struct Caller {
    pub(crate) key: KeyLine,
    pub(crate) who: Who,
    pub(crate) workspace: Arc<Workspace>,
    pub(crate) turn: Arc<Turn>,
}

impl Caller {
    pub(crate) fn log_name(&self) -> LogName {
        LogName(self.key.workspace.clone(), self.key.name.clone())
    }

    /// The store, which checks what this caller may write and names them as the author.
    pub fn store(&self) -> Guarded {
        Guarded::new(&self.workspace, self.who.clone())
    }
}

/// Bounds what one key can take of the server.
pub(crate) struct Load {
    turns: Arc<Semaphore>,
    waits: Arc<Semaphore>,
}

impl Default for Load {
    fn default() -> Self {
        Self { turns: Arc::new(Semaphore::new(AT_ONCE)), waits: Arc::new(Semaphore::new(WAITING)) }
    }
}

/// The right to run now. A request gives it back while it waits for news.
pub(crate) struct Turn {
    load: Arc<Load>,
    running: Mutex<Option<OwnedSemaphorePermit>>,
}

impl Turn {
    async fn take(load: Arc<Load>) -> Result<Self, Refused> {
        let turn = tokio::time::timeout(PATIENCE, Arc::clone(&load.turns).acquire_owned()).await;
        match turn {
            Ok(Ok(turn)) => Ok(Self { load, running: Mutex::new(Some(turn)) }),
            _ => Err(Refused::busy("your key has too many requests at once: wait, then send fewer")),
        }
    }

    /// Lets others run while this one waits, as long as the result lives.
    pub(crate) async fn wait(&self) -> Result<OwnedSemaphorePermit, Refused> {
        let place = Arc::clone(&self.load.waits).try_acquire_owned();
        let place =
            place.map_err(|_| Refused::busy("your key waits too often at once: wait in one place"))?;
        self.running.lock().await.take();
        Ok(place)
    }

    /// Takes a turn again after waiting.
    pub(crate) async fn go_on(&self) {
        *self.running.lock().await = Arc::clone(&self.load.turns).acquire_owned().await.ok();
    }
}

/// Lets a request in if its key is good, and gives the handler its [`Caller`].
pub(crate) async fn enter(State(server): State<Arc<Server>>, request: Request, next: Next) -> Response {
    let (mut parts, body) = request.into_parts();
    match find(&server, &parts).await {
        Ok(caller) => {
            let name = caller.log_name();
            parts.extensions.insert(caller);
            let mut response = next.run(Request::from_parts(parts, body)).await;
            response.extensions_mut().insert(name);
            response
        }
        Err(refused) => refused.into_response(),
    }
}

/// For the log, which is written after the caller is gone.
#[derive(Clone)]
pub(crate) struct LogName(pub String, pub Key);

/// The key in the header, or else the one of the cookie.
pub(crate) async fn find(server: &Arc<Server>, request: &Parts) -> Result<Caller, Refused> {
    let headers = &request.headers;
    let (line, signed_in) = match headers.get(AUTHORIZATION) {
        Some(given) => {
            let secret = given.to_str().ok().and_then(|text| {
                let (scheme, secret) = text.split_once(' ')?;
                scheme.eq_ignore_ascii_case("bearer").then(|| secret.trim().to_owned())
            });
            let secret = secret.ok_or_else(Refused::no_key)?;
            (server.blocking(move |server| Ok(server.folder.keys().good(&secret)?)).await?, false)
        }
        None => {
            // An agent never has a cookie, so its door has no need to look at one.
            let id = server.sessions.key_of(headers, server.clock()).filter(|_| request.uri.path() != "/mcp");
            let id = id.ok_or_else(Refused::no_key)?;
            (server.still_good(id).await?, true)
        }
    };
    let line = line.ok_or_else(Refused::no_key)?;
    if signed_in && !matches!(request.method, Method::GET | Method::HEAD) {
        check_origin(headers, server.secure)?;
    }

    let said = |name: &str| match headers.get(name) {
        None => Ok(None),
        Some(value) => match value.to_str() {
            Ok(text) if Author::fits(text) => Ok(Some(text.to_owned())),
            _ => Err(Refused::invalid(format!(
                "`{name}` must be 1 to 200 plain letters without spaces around"
            ))),
        },
    };
    let who = Who {
        name: line.name.clone(),
        role: line.role,
        instance: said(INSTANCE)?.unwrap_or_else(|| if signed_in { "browser" } else { "default" }.into()),
        model: said(MODEL)?,
    };
    let turn = Arc::new(Turn::take(server.load_of(&line.id)).await?);
    let name = line.workspace.clone();
    let workspace = server.blocking(move |server| server.workspace(&name)).await?;
    Ok(Caller { key: line, who, workspace, turn })
}

/// A browser sends a cookie for whatever page asks, so a page must show that it is ours.
pub(crate) fn check_origin(headers: &HeaderMap, secure: bool) -> Result<(), Refused> {
    let scheme = if secure { "https" } else { "http" };
    let text = |name| headers.get(name).and_then(|value| value.to_str().ok());
    match (text(ORIGIN), text(HOST)) {
        (Some(origin), Some(host)) if origin.eq_ignore_ascii_case(&format!("{scheme}://{host}")) => Ok(()),
        _ => Err(Refused::new(
            StatusCode::FORBIDDEN,
            "forbidden",
            "this request did not come from the page of this server: open the page itself. A proxy in front must \
             pass on `Host`",
        )),
    }
}
