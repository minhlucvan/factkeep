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
use factkeep_review::{NeedsPerson, OnlyPeople};
use factkeep_team::shapes::Who;
use pollster::block_on;
use tokio::sync::OwnedSemaphorePermit;

use crate::Server;
use crate::door::Guest;
use crate::keys::KeyLine;
use crate::listing;
use crate::load::{Place, Turn, role_of};
use crate::page::Browser;
use crate::refused::Refused;
use crate::space::Named;
use crate::workspace::{Guarded, Workspace};

/// How long a task that was offered to one program is not offered to another.
const OFFERED: Duration = Duration::from_secs(20);
/// How many tasks are on offer at once. Each claim makes room for the next, so a thousand tasks wake a thousand
/// programs one after the other, as fast as they can be served.
const ON_OFFER: usize = 200;

/// The one question that is answered also to an agent that is out, so that its program can say why it stops.
pub(crate) const WHO_IT_IS: &str = "/v1/me";
const INSTANCE: &str = "x-factkeep-instance";
const MODEL: &str = "x-factkeep-model";

/// Who asks, and what they can reach. There is no other way to a workspace.
#[derive(Clone)]
pub struct Caller {
    pub(crate) key: KeyLine,
    pub(crate) who: Who,
    /// Whether the caller says which of the programs with this key it is.
    pub(crate) named: bool,
    /// Whether it is a person in a browser, who came with a cookie.
    pub(crate) in_browser: bool,
    pub(crate) workspace: Arc<Workspace>,
    pub(crate) turn: Arc<Turn>,
    /// Whether it is about to take one of the few places for searches. Then it waits for nothing long.
    pub(crate) is_searching: bool,
}

impl Caller {
    /// Refuses what a person does with their own hand and only needs the right to write, unless this is their own key or
    /// their browser. The login of a computer has their name and may write, and any agent there can use it.
    ///
    /// What needs a higher role is refused by that already, because no such login has one.
    pub(crate) fn by_hand(&self, rule: OnlyPeople) -> Result<(), Refused> {
        if rule.needs() != NeedsPerson::Writes || self.key.is_own() {
            return Ok(());
        }
        let next = if self.key.is_agent() {
            "you are an agent, so ask a person"
        } else {
            "the login of a computer decides nothing. Do it in the app, or with your own key in `FACTKEEP_KEY`"
        };
        Err(Refused::only_people(rule, next))
    }

    pub(crate) fn log_name(&self) -> LogName {
        LogName::of(&self.key)
    }

    /// The store, which checks what this caller may write and names them as the author.
    pub fn store(&self) -> Guarded {
        Guarded::new(&self.workspace, self.who.clone())
    }

    /// Whether this reader may see what stands at an address. Everyone may see all of their space. Once a place has rights
    /// of its own, this says so, and the store of this caller has to ask it too: it answers when the index cannot.
    pub(crate) fn may_see(&self, _: &Key) -> bool {
        true
    }

    /// Refuses what this reader may not see, in the same words as what does not exist.
    pub(crate) fn must_see(&self, key: &Key) -> Result<(), Refused> {
        if self.may_see(key) { Ok(()) } else { Err(factkeep_team::Error::NotFound(key.clone()).into()) }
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
        self.run_after(server, async { None }, work).await
    }

    /// The same for a search or a table, which reads all pages of a space. Those of programs wait in the line of their
    /// space before they take any other place, so that whoever stands there is in nobody's way.
    pub(crate) async fn search<T: Send + 'static>(
        &self,
        server: &Arc<Server>,
        work: impl FnOnce(&Self) -> Result<T, Refused> + Send + 'static,
    ) -> Result<T, Refused> {
        if self.turn.load.is_person() {
            return self.run(server, work).await;
        }
        listing::catch_up(self).await;
        self.read_all(server, work).await
    }

    /// The same for what reads the facts themselves and needs no index.
    pub(crate) async fn read_all<T: Send + 'static>(
        &self,
        server: &Arc<Server>,
        work: impl FnOnce(&Self) -> Result<T, Refused> + Send + 'static,
    ) -> Result<T, Refused> {
        if self.turn.load.is_person() {
            return self.run(server, work).await;
        }
        let line = self.workspace.line.take().await;
        let work = move |caller: &Self| {
            let _line = line;
            work(caller)
        };
        let caller = Self { is_searching: true, ..self.clone() };
        caller.run_after(server, server.searches.take(), work).await
    }

    /// Takes the places of the caller and of the space, and then this one, right before the work. Whoever has that one
    /// waits for nothing else.
    async fn run_after<T: Send + 'static>(
        &self,
        server: &Arc<Server>,
        last: impl Future<Output = Option<OwnedSemaphorePermit>>,
        work: impl FnOnce(&Self) -> Result<T, Refused> + Send + 'static,
    ) -> Result<T, Refused> {
        self.check_login(server).await?;
        let own = self.turn.load.work().await;
        let place = self.workspace.turns.take(&self.turn.load).await;
        let last = last.await;
        let caller = self.clone();
        server
            .blocking(move |_| {
                let _places = (own, place, last);
                // Only now, because it may have waited long for its places.
                check_place(&caller.workspace, &caller.who.name)?;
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
    pub(crate) fn download(&self) -> Result<Place, Refused> {
        self.turn.load.download()
    }

    /// Refuses if the key has ended, or if it is that of an agent that is out.
    pub(crate) async fn check_key(&self, server: &Arc<Server>) -> Result<(), Refused> {
        self.check_login(server).await?;
        let (workspace, name) = (Arc::clone(&self.workspace), self.who.name.clone());
        server.blocking(move |_| check_place(&workspace, &name)).await
    }

    async fn check_login(&self, server: &Arc<Server>) -> Result<(), Refused> {
        let role = role_of(server, &self.turn.load, &self.key.id, None).await?;
        role.map(|_| ()).ok_or_else(Refused::no_key)
    }
}

/// Refuses an agent that a person took out of the team. It may block.
fn check_place(workspace: &Workspace, name: &Key) -> Result<(), Refused> {
    if block_on(workspace.team.reads_nothing(name))? {
        return Err(factkeep_team::Error::Out(name.clone()).into());
    }
    Ok(())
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
pub(crate) struct LogName(pub String);

impl LogName {
    pub(crate) fn of(key: &KeyLine) -> Self {
        let KeyLine { workspace, name, owner, .. } = key;
        let owner = owner.as_ref().filter(|_| key.is_agent()).map(|owner| format!(" of {owner}"));
        Self(format!("{workspace} {name}{}", owner.unwrap_or_default()))
    }
}

/// What stands behind `Authorization: Bearer`.
pub(crate) fn secret_in(headers: &HeaderMap) -> Option<String> {
    let (scheme, secret) = headers.get(AUTHORIZATION)?.to_str().ok()?.split_once(' ')?;
    scheme.eq_ignore_ascii_case("bearer").then(|| secret.trim().to_owned())
}

/// The key in the header, if one was sent.
async fn in_header(server: &Arc<Server>, headers: &HeaderMap) -> Result<Option<KeyLine>, Refused> {
    if !headers.contains_key(AUTHORIZATION) {
        return Ok(None);
    }
    let secret = secret_in(headers).ok_or_else(Refused::no_key)?;
    let line = server.blocking(move |server| Ok(server.folder.keys().good(&secret)?)).await?;
    line.map(Some).ok_or_else(Refused::no_key)
}

/// Every login that a request comes with, whichever space it names: that of its key, or all of its browser.
pub(crate) async fn all(server: &Arc<Server>, request: &Parts) -> Result<Vec<KeyLine>, Refused> {
    if let Some(line) = in_header(server, &request.headers).await? {
        let (space, name) = (line.workspace.clone(), line.name.clone());
        let open = move |server: &Server| {
            let workspace = server.workspace(&space)?;
            check_place(&workspace, &name)
        };
        server.blocking(open).await?;
        return Ok(vec![line]);
    }
    // Only a person signs in with a browser, so none of these is out.
    let mut lines = Vec::new();
    for id in server.sessions.keys_of(&request.headers, server.clock()) {
        lines.extend(server.still_good(id).await?);
    }
    if lines.is_empty() { Err(Refused::no_key()) } else { Ok(lines) }
}

/// The logins of someone who listens to all of their spaces, and their browser if it is one.
pub(crate) async fn listening(
    server: &Arc<Server>,
    request: &Parts,
) -> Result<(Vec<KeyLine>, Option<Browser>), Refused> {
    // The browser first, so that whatever it signs in to meanwhile is noticed.
    let browser = match request.headers.contains_key(AUTHORIZATION) {
        true => None,
        false => Some(server.sessions.browser(&request.headers).ok_or_else(Refused::no_key)?),
    };
    let lines = all(server, request).await?;
    if browser.is_some() && !matches!(request.method, Method::GET | Method::HEAD) {
        check_origin(&request.headers, server.secure)?;
    }
    if let Some(guest) = request.extensions.get::<Guest>() {
        guest.is_known();
    }
    Ok((lines, browser))
}

/// The key in the header, or else the one of the cookie for the space that the request names.
pub(crate) async fn find(server: &Arc<Server>, request: &Parts) -> Result<Caller, Refused> {
    let headers = &request.headers;
    let space = request.extensions.get::<Named>().map(|named| named.0.as_str());
    let (line, signed_in) = match in_header(server, headers).await? {
        Some(line) if space.is_some_and(|space| space != line.workspace) => return Err(Refused::no_space()),
        Some(line) => (Some(line), false),
        // An agent never has a cookie, so its door has no need to look at one.
        None if request.uri.path() == "/mcp" => return Err(Refused::no_key()),
        None => (server.still_good(server.sessions.key_of(headers, space, server.clock())?).await?, true),
    };
    let line = line.ok_or_else(Refused::no_key)?;
    if server.folder.keys().is_time_to_hear(&line) {
        let heard = line.clone();
        let write = move |server: &Server| {
            // This only tells people who is there, so nobody is refused for it.
            if let Err(error) = server.folder.keys().hear(&heard) {
                eprintln!("factkeep: {error}");
            }
            Ok(())
        };
        server.blocking(write).await?;
    }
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
        chosen: instance.is_some(),
        instance: instance.unwrap_or_else(|| if signed_in { "browser" } else { "default" }.into()),
        model: said(MODEL)?,
    };
    if line.is_agent() && who.chosen && server.folder.keys().is_time_to_hear_copy(&line, &who.instance) {
        let (heard, copy) = (line.clone(), who.instance.clone());
        let write = move |server: &Server| {
            // Nobody is refused for this either.
            if let Err(error) = server.folder.keys().hear_copy(&heard, &copy) {
                eprintln!("factkeep: {error}");
            }
            Ok(())
        };
        server.blocking(write).await?;
    }
    let agent = (request.uri.path() != WHO_IT_IS).then(|| line.name.clone());
    opened(server, line, who, named, signed_in, agent).await
}

/// Whoever asked for something that is done only now, such as a file that comes in. What counts is what the key may do now,
/// so all of it is looked up again.
pub(crate) async fn again(server: &Arc<Server>, key: &str, who: &Who) -> Result<Caller, Refused> {
    let line = server.still_good(key.to_owned()).await?.ok_or_else(Refused::no_key)?;
    let who = Who { name: line.name.clone(), role: line.role, ..who.clone() };
    let agent = Some(line.name.clone());
    opened(server, line, who, true, false, agent).await
}

/// Takes a turn and opens the space. An agent that is named here must not be out.
async fn opened(
    server: &Arc<Server>,
    line: KeyLine,
    who: Who,
    named: bool,
    in_browser: bool,
    agent: Option<Key>,
) -> Result<Caller, Refused> {
    let turn = Arc::new(Turn::take(server.loads.of(&line)).await?);
    let name = line.workspace.clone();
    let open = move |server: &Server| {
        let workspace = server.workspace(&name)?;
        if let Some(agent) = agent {
            check_place(&workspace, &agent)?;
        }
        // A person who opens the app on a space that was made before the starter pages finds them there once, if
        // the space has no page of its own. A key or an agent alone does not fill a space: only a browser session
        // does, and a space that is already marked costs one look at its folder.
        if in_browser
            && let Err(error) =
                crate::seed::once(&server.folder.workspace(&name), &name, &workspace, server.folder.keys())
        {
            eprintln!("factkeep: workspace {name}: {error}");
        }
        Ok(workspace)
    };
    let workspace = server.blocking(open).await?;
    Ok(Caller { key: line, who, named, in_browser, workspace, turn, is_searching: false })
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
