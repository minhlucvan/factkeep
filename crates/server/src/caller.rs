//! Who asks. Every route but three is behind [`enter`], which finds the key, its workspace and its name.

use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::{Request, State};
use axum::http::header::{AUTHORIZATION, HOST, ORIGIN};
use axum::http::request::Parts;
use axum::http::{HeaderMap, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use factkeep_contract::{Author, Key};
use factkeep_team::shapes::Who;
use pollster::block_on;
use tokio::sync::{Mutex, OwnedSemaphorePermit, Semaphore};

use crate::Server;
use crate::door::Guest;
use crate::keys::KeyLine;
use crate::refused::Refused;
use crate::workspace::{Guarded, Workspace};

/// How many requests of one key are inside at once, also those that are still coming. More wait for a moment.
const AT_ONCE: usize = 64;
/// How many of them work at once. A slow line takes none of these places.
const WORKING: usize = 16;
/// How many files one key may read at once.
const DOWNLOADS: usize = 64;
/// How many requests of one key may wait for news.
const WAITING: usize = 2_000;
/// How long a request waits for its turn. Standing in line costs little, and a refusal makes the client come again.
const PATIENCE: Duration = Duration::from_secs(30);

/// How long a waiting request believes that a key is still good.
const FRESH: Duration = Duration::from_millis(900);

/// How long a task that was offered to one program is not offered to another.
const OFFERED: Duration = Duration::from_secs(20);
/// How many tasks are on offer at once. Each claim makes room for the next, so a thousand tasks wake a thousand
/// programs one after the other, as fast as they can be served.
const ON_OFFER: usize = 200;

const INSTANCE: &str = "x-factkeep-instance";
const MODEL: &str = "x-factkeep-model";

/// Who asks, and what they can reach. There is no other way to a workspace.
#[derive(Clone)]
pub struct Caller {
    pub(crate) key: KeyLine,
    pub(crate) who: Who,
    /// Whether the caller says which of the programs with this key it is.
    pub(crate) named: bool,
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

    /// The store for the code that makes a review itself. It takes `sys/reviews` too, from a key that may approve.
    #[expect(dead_code, reason = "the page with the reviews is the first to need it")]
    pub fn store_for_reviews(&self) -> Guarded {
        self.store().with_reviews()
    }

    /// Does work that may block. The key must still be good, now that the whole request is here.
    ///
    /// The work keeps its places until it is done, even if the client has left, so nobody can start more than a key
    /// may have by hanging up.
    pub(crate) async fn run<T: Send + 'static>(
        &self,
        server: &Arc<Server>,
        work: impl FnOnce(&Self) -> Result<T, Refused> + Send + 'static,
    ) -> Result<T, Refused> {
        self.check_key(server).await?;
        let own = Arc::clone(&self.turn.load.work).acquire_owned().await;
        let place = Arc::clone(&self.workspace.turns).acquire_owned().await;
        let caller = self.clone();
        server
            .blocking(move |_| {
                let _places = (own, place);
                work(&caller)
            })
            .await
    }

    /// Whether there is a ready task for this program that was not offered to another one a moment ago.
    pub(crate) async fn offer(&self, server: &Arc<Server>, commit: u64) -> Result<bool, Refused> {
        let mut offers = self.turn.load.offers.lock().await;
        let known = offers.looked.is_some_and(|(seen, at)| seen >= commit && at.elapsed() < OFFERED / 2);
        if !known {
            let look = |caller: &Self| Ok(block_on(caller.workspace.team.inbox(&caller.who))?.ready_total);
            offers.ready = self.run(server, look).await?;
            offers.looked = Some((commit, Instant::now()));
        }
        offers.open.retain(|at| at.elapsed() < OFFERED);
        let free = offers.open.len() < offers.ready.min(ON_OFFER);
        if free {
            offers.open.push(Instant::now());
        }
        Ok(free)
    }

    /// Someone took a task, so one offer is used. Never from inside [`Self::run`]: whoever makes an offer waits for
    /// a place there while the offers are locked.
    pub(crate) async fn took(&self) {
        let mut offers = self.turn.load.offers.lock().await;
        offers.ready = offers.ready.saturating_sub(1);
        if !offers.open.is_empty() {
            offers.open.remove(0);
        }
    }

    /// A place to read a file, to keep until its last byte is sent.
    pub(crate) fn download(&self) -> Result<OwnedSemaphorePermit, Refused> {
        let place = Arc::clone(&self.turn.load.downloads).try_acquire_owned();
        place.map_err(|_| Refused::busy("your key reads too many files at once: finish some first"))
    }

    /// Refuses if the key has ended. Many may wait with one key, so one look counts for all of them for a moment.
    pub(crate) async fn check_key(&self, server: &Arc<Server>) -> Result<(), Refused> {
        let mut looked = self.turn.load.looked.lock().await;
        if looked.is_none_or(|at| at.elapsed() >= FRESH) {
            server.still_good(self.key.id.clone()).await?.ok_or_else(Refused::no_key)?;
            *looked = Some(Instant::now());
        }
        Ok(())
    }
}

/// Bounds what one key can take of the server.
pub(crate) struct Load {
    turns: Arc<Semaphore>,
    work: Arc<Semaphore>,
    waits: Arc<Semaphore>,
    downloads: Arc<Semaphore>,
    looked: Mutex<Option<Instant>>,
    offers: Mutex<Offers>,
}

/// Which ready tasks were offered to waiting programs of this key. One task wakes one of them, not a thousand.
#[derive(Default)]
struct Offers {
    /// The commit and the moment of the last look.
    looked: Option<(u64, Instant)>,
    ready: usize,
    /// When each offer was made that nobody has taken yet.
    open: Vec<Instant>,
}

impl Default for Load {
    fn default() -> Self {
        Self {
            turns: Arc::new(Semaphore::new(AT_ONCE)),
            work: Arc::new(Semaphore::new(WORKING)),
            waits: Arc::new(Semaphore::new(WAITING)),
            downloads: Arc::new(Semaphore::new(DOWNLOADS)),
            looked: Mutex::default(),
            offers: Mutex::default(),
        }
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
    if let Some(guest) = request.extensions.get::<Guest>() {
        guest.is_known();
    }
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
    let instance = said(INSTANCE)?;
    // A person in a browser is one, however many pages are open.
    let named = instance.is_some() || signed_in;
    let who = Who {
        name: line.name.clone(),
        role: line.role,
        instance: instance.unwrap_or_else(|| if signed_in { "browser" } else { "default" }.into()),
        // The strict answer for everyone, until the server tells them apart.
        chosen: false,
        model: said(MODEL)?,
    };
    let turn = Arc::new(Turn::take(server.load_of(&line.id)).await?);
    let name = line.workspace.clone();
    let workspace = server.blocking(move |server| server.workspace(&name)).await?;
    Ok(Caller { key: line, who, named, workspace, turn })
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
