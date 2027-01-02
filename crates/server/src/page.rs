//! How a person signs in: once with a key, and then with a cookie that no script can read.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::header::{CONTENT_SECURITY_POLICY, CONTENT_TYPE, COOKIE, LOCATION, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use factkeep_contract::{Clock, Timestamp};
use factkeep_review::field;
use tokio::sync::Semaphore;

use crate::Server;
use crate::body;
use crate::caller::check_origin;
use crate::keys::{KeyLine, hash, random};
use crate::refused::Refused;
use crate::space::{Named, place, split, with_script};
use crate::web::{escaped, wanted};

/// How long a person stays signed in.
const LASTS_SECONDS: i64 = 7 * 24 * 60 * 60;
/// How long without use, if there is no TLS. A browser sends such a cookie to every port of the computer, so another
/// program there can get it.
const QUIET_SECONDS: i64 = 8 * 60 * 60;
/// How many browsers one key may be signed in from. The oldest gives way.
const MOST_FOR_A_KEY: usize = 20;
/// How many spaces one browser may be signed in to. The oldest gives way.
const MOST_SPACES: usize = 50;

const SIGN_IN: &str = include_str!("sign-in.html");
/// The look of the pages before the app. It stands in each of them, so nothing else has to be asked for.
const LOOK: &str = include_str!("door.css");
/// What is wrong stands below the field.
const WRONG: &str = "<p id=\"why\" role=\"alert\">This link is not good. It may have been used already, or it \
     has run out. Ask for a new link.</p>";

/// It fits the key of an agent and the login of a computer, because the page takes neither.
const NO_PERSON: &str = "<p id=\"why\" role=\"alert\">This link belongs to an agent or to a computer, not to a \
     person. Ask the person who looks after this space for a sign-in link. An agent logs in with \
     <code>factkeep login --as agents/NAME</code>, on a computer where a person is logged in.</p>";

/// How many browsers sign in at once, and how long each may take to send its form.
const STARTING: usize = 64;
const FORM: Duration = Duration::from_secs(5);

/// Who is signed in. It is kept in memory: after a new start of the server, people sign in again.
pub(crate) struct Sessions {
    /// Under the hash of the cookie.
    open: Mutex<HashMap<String, Session>>,
    /// Whoever signs in has no key yet, so all of them together get few places and little time.
    starting: Semaphore,
    /// How many cookies were given.
    count: AtomicU64,
    secure: bool,
    /// The name of the cookie.
    name: String,
}

/// A browser as a line knows it.
#[derive(Clone, Copy)]
pub(crate) struct Browser {
    /// It stays when the browser signs in to one more space.
    pub(crate) number: u64,
    /// Its cookie, by number. It gets a new one each time it signs in.
    cookie: u64,
}

/// What a browser has for a space.
pub(crate) enum Held {
    Key(String),
    Nothing,
    /// It signed in once more since, and has another cookie.
    Anew,
}

struct Session {
    /// See [`Browser`].
    number: u64,
    cookie: u64,
    /// At most one for each space, in the order in which they came.
    seats: Vec<Seat>,
    /// The end if nothing more comes.
    until: Timestamp,
}

/// One space that a browser is signed in to.
struct Seat {
    space: String,
    key: String,
    /// The end, whatever happens.
    ends: Timestamp,
}

impl Sessions {
    pub(crate) fn new(secure: bool, port: u16) -> Self {
        // With `__Host-`, a browser takes the cookie only from this very host and only over TLS. Without TLS, the port
        // keeps two servers on one computer apart. That is order and no protection.
        let name = if secure { "__Host-factkeep".into() } else { format!("factkeep-{port}") };
        Self {
            open: Mutex::default(),
            starting: Semaphore::new(STARTING),
            count: AtomicU64::new(0),
            secure,
            name,
        }
    }

    /// When a session ends that is used now for the last time.
    fn until(&self, now: Timestamp, ends: Timestamp) -> Timestamp {
        if self.secure { ends } else { after(now, QUIET_SECONDS).map_or(ends, |quiet| quiet.min(ends)) }
    }

    fn token(&self, headers: &HeaderMap) -> Option<String> {
        let all = headers.get_all(COOKIE).iter().filter_map(|value| value.to_str().ok());
        let mut pairs =
            all.flat_map(|cookies| cookies.split(';')).filter_map(|pair| pair.trim().split_once('='));
        pairs.find(|(name, _)| *name == self.name).map(|(_, value)| hash(value.as_bytes()))
    }

    /// The id of the key that this browser signed in with to a space, or to its only one. The key itself must still be
    /// checked.
    pub(crate) fn key_of(
        &self,
        headers: &HeaderMap,
        space: Option<&str>,
        clock: &Clock,
    ) -> Result<String, Refused> {
        self.seats(headers, clock, |seats| match (space, seats) {
            (_, []) => Err(Refused::no_key()),
            (Some(space), seats) => {
                let seat = seats.iter().find(|seat| seat.space == space).ok_or_else(Refused::no_space)?;
                Ok(seat.key.clone())
            }
            (None, [seat]) => Ok(seat.key.clone()),
            (None, _) => Err(Refused::invalid_as(
                "which_space",
                "this browser is signed in to more than one space: begin the path with /s/ and the address of the \
                 one you mean. /v1/spaces lists them",
            )),
        })
    }

    /// The same for every space that this browser is signed in to.
    pub(crate) fn keys_of(&self, headers: &HeaderMap, clock: &Clock) -> Vec<String> {
        self.seats(headers, clock, |seats| seats.iter().map(|seat| seat.key.clone()).collect())
    }

    /// The space that this browser signed in to last.
    pub(crate) fn last(&self, headers: &HeaderMap, clock: &Clock) -> Option<String> {
        self.seats(headers, clock, |seats| seats.last().map(|seat| seat.space.clone()))
    }

    /// Looks at the spaces of a browser. That counts as use.
    fn seats<T>(&self, headers: &HeaderMap, clock: &Clock, look: impl FnOnce(&[Seat]) -> T) -> T {
        let now = clock();
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let session = self.token(headers).and_then(|token| open.get_mut(&token));
        let Some(session) = session.filter(|session| now < session.until) else { return look(&[]) };
        session.seats.retain(|seat| now < seat.ends);
        session.until = self.until(now, session.ends(now));
        look(&session.seats)
    }

    /// The browser that is signed in, for a line that stays open.
    pub(crate) fn browser(&self, headers: &HeaderMap) -> Option<Browser> {
        let open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let session = open.get(&self.token(headers)?)?;
        Some(Browser { number: session.number, cookie: session.cookie })
    }

    /// The id of the key that this browser has for a space now. A page that listens counts as use.
    pub(crate) fn key_in(&self, browser: Browser, space: &str, clock: &Clock) -> Held {
        let now = clock();
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let session = open.values_mut().find(|one| one.number == browser.number && now < one.until);
        let Some(session) = session else { return Held::Nothing };
        if session.cookie != browser.cookie {
            return Held::Anew;
        }
        session.until = self.until(now, session.ends(now));
        let seat = session.seats.iter().find(|seat| seat.space == space && now < seat.ends);
        seat.map_or(Held::Nothing, |seat| Held::Key(seat.key.clone()))
    }

    /// Signs a browser in with a key, beside the other spaces that it is signed in to. Gives the cookie and how many
    /// spaces there are now.
    pub(crate) fn sign_in(
        &self,
        headers: &HeaderMap,
        line: &KeyLine,
        clock: &Clock,
    ) -> Result<(HeaderValue, usize), Refused> {
        let (now, token) = (clock(), random()?);
        let ends = after(now, LASTS_SECONDS).ok_or_else(|| Refused::broken("the clock is wrong"))?;
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        open.retain(|_, session| now < session.until);
        // The cookie from before ends, so whoever put it into this browser learns nothing from it.
        let before = self.token(headers).and_then(|token| open.remove(&token));
        let cookie = self.count.fetch_add(1, Ordering::Relaxed);
        let number = before.as_ref().map_or(cookie, |session| session.number);
        let mut seats = before.map(|session| session.seats).unwrap_or_default();
        seats.retain(|seat| now < seat.ends && seat.space != line.workspace);
        let too_many = (seats.len() + 1).saturating_sub(MOST_SPACES);
        seats.drain(..too_many);

        let mut own: Vec<_> = open.iter().filter(|(_, session)| session.has(&line.id)).collect();
        own.sort_by_key(|(_, session)| session.until);
        let too_many = (own.len() + 1).saturating_sub(MOST_FOR_A_KEY);
        let oldest: Vec<String> = own.into_iter().take(too_many).map(|(token, _)| token.clone()).collect();
        for token in oldest {
            if let Some(session) = open.get_mut(&token) {
                session.seats.retain(|seat| seat.key != line.id);
            }
        }
        open.retain(|_, session| !session.seats.is_empty());

        seats.push(Seat { space: line.workspace.clone(), key: line.id.clone(), ends });
        let many = seats.len();
        open.insert(hash(token.as_bytes()), Session { number, cookie, seats, until: self.until(now, ends) });
        Ok((self.header(&token, LASTS_SECONDS)?, many))
    }

    /// Whether this browser is signed in to anything.
    pub(crate) fn is_open(&self, headers: &HeaderMap) -> bool {
        let open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        self.token(headers).is_some_and(|token| open.contains_key(&token))
    }

    /// Signs a browser out of one space, or of all. Says whether it is still signed in to another one.
    fn end(&self, headers: &HeaderMap, space: Option<&str>) -> bool {
        let Some(token) = self.token(headers) else { return false };
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(session) = open.get_mut(&token) else { return false };
        session.seats.retain(|seat| space.is_some_and(|space| seat.space != space));
        let is_left = !session.seats.is_empty();
        if !is_left {
            open.remove(&token);
        }
        is_left
    }

    fn header(&self, value: &str, lasts: i64) -> Result<HeaderValue, Refused> {
        let secure = if self.secure { "; Secure" } else { "" };
        let name = &self.name;
        format!("{name}={value}; Path=/; HttpOnly; SameSite=Strict; Max-Age={lasts}{secure}")
            .parse()
            .map_err(|_| Refused::broken("a cookie could not be written"))
    }
}

impl Session {
    fn has(&self, key: &str) -> bool {
        self.seats.iter().any(|seat| seat.key == key)
    }

    /// When the last of its spaces ends.
    fn ends(&self, now: Timestamp) -> Timestamp {
        self.seats.iter().map(|seat| seat.ends).max().unwrap_or(now)
    }
}

fn after(now: Timestamp, seconds: i64) -> Option<Timestamp> {
    Timestamp::from_millis(now.as_millis() + seconds * 1000).ok()
}

/// Why the page asks for a key.
pub(crate) enum Asking {
    First,
    /// The key that came is not good.
    Wrong,
    /// It is good, and not the own key of a person.
    NoPerson,
}

/// The page that asks for a key, and then leads to the page of the app that someone wanted, or home.
pub(crate) fn ask_for_key(why: Asking, wanted: Option<&str>) -> Response {
    let (status, said) = match why {
        Asking::First => (StatusCode::OK, ""),
        Asking::Wrong => (StatusCode::UNAUTHORIZED, WRONG),
        Asking::NoPerson => (StatusCode::FORBIDDEN, NO_PERSON),
    };
    let to = wanted.map(|to| format!("<input type=\"hidden\" name=\"to\" value=\"{}\">", escaped(to)));
    let mut page = SIGN_IN.replace("<!--wrong-->", said);
    if !said.is_empty() {
        // Whoever hears the page and stands in the field hears the reason too.
        page = page.replacen("id=\"key\"", "id=\"key\" aria-describedby=\"why\"", 1);
    }
    with_script(bare(status, page.replace("<!--to-->", &to.unwrap_or_default())))
}

/// The page that asks for a key, also for someone who is signed in and wants to add a space.
pub(crate) async fn asked() -> Response {
    ask_for_key(Asking::First, None)
}

/// A page without scripts, for someone who may not be signed in.
pub(crate) fn bare(status: StatusCode, page: String) -> Response {
    let mut response = (status, page.replacen("/*look*/", LOOK, 1)).into_response();
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    // Whatever someone sent stands on it as text, so its own style may stand in it. No script runs.
    let policy = "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'; \
                  base-uri 'none'";
    headers.insert(CONTENT_SECURITY_POLICY, HeaderValue::from_static(policy));
    response
}

/// Takes the key from the form, and answers with a cookie.
pub(crate) async fn sign_in(
    State(server): State<Arc<Server>>,
    request: Request,
) -> Result<Response, Refused> {
    let headers = request.headers().clone();
    check_origin(&headers, server.secure)?;
    let form = read_form(&server, request).await?;
    if let Some(code) = field(&form, "window") {
        return sign_window_in(&server, &headers, code).await;
    }
    // A key has only letters, digits and `_`, so nothing in it is encoded. Someone may paste spaces around it.
    let given = form.split('&').find_map(|pair| pair.strip_prefix("key="));
    let to = field(&form, "to");
    let to = to.as_deref().and_then(wanted);
    let secret = given.unwrap_or_default().trim_matches('+').to_owned();
    let Some(line) = server.blocking(move |server| Ok(server.folder.keys().good(&secret)?)).await? else {
        return Ok(ask_for_key(Asking::Wrong, to));
    };
    if !line.is_own() {
        return Ok(ask_for_key(Asking::NoPerson, to));
    }
    let (cookie, many) = server.sessions.sign_in(&headers, &line, server.clock())?;
    let (asked, rest) = to.map_or((None, "/"), split);
    // Whoever asked for no page in particular begins with Home. Today and the board stay where they are.
    let rest = if rest == "/" { "/home" } else { rest };
    let place = place(&line.workspace);
    // The key may open another space than the link that was followed. Then its own space is the only good answer.
    let to = match asked {
        Some(asked) if asked != line.workspace => format!("{place}/home"),
        None if many == 1 => rest.to_owned(),
        _ => format!("{place}{rest}"),
    };
    lead(&to, Some(cookie))
}

/// Signs the window of the desktop app in to all spaces of its person, and leads to the first one. Behind a proxy,
/// whoever sends this may be on another computer.
async fn sign_window_in(
    server: &Arc<Server>,
    headers: &HeaderMap,
    code: String,
) -> Result<Response, Refused> {
    let lines = if server.secure {
        Vec::new()
    } else {
        server.blocking(move |server| Ok(server.folder.window_opens(&code)?)).await?
    };
    let Some(first) = lines.first() else { return Ok(ask_for_key(Asking::First, None)) };
    let to = if lines.len() == 1 { "/home".to_owned() } else { format!("{}/home", place(&first.workspace)) };
    let (mut headers, mut cookie) = (headers.clone(), None);
    // The first one comes last, because `/` leads to the space of the last one.
    for line in lines.iter().rev() {
        let given = server.sessions.sign_in(&headers, line, server.clock())?.0;
        headers.insert(COOKIE, given.clone());
        cookie = Some(given);
    }
    lead(&to, cookie)
}

/// Reads the form of someone who may have no key, so all of them together get few places and little time.
pub(crate) async fn read_form(server: &Server, request: Request) -> Result<String, Refused> {
    let _place =
        server.sessions.starting.try_acquire().map_err(|_| {
            Refused::busy("too many people sign in at this moment: try again in a few seconds")
        })?;
    let form = tokio::time::timeout(FORM, body::whole(request.into_body(), body::MOST_FORM)).await;
    let form = form.map_err(|_| Refused::busy("the form came too slowly: try again"))??;
    Ok(String::from_utf8_lossy(&form).into_owned())
}

/// Signs this browser out of the space that the request names, or of all.
pub(crate) async fn sign_out(
    State(server): State<Arc<Server>>,
    request: Request,
) -> Result<Response, Refused> {
    check_origin(request.headers(), server.secure)?;
    let space = request.extensions().get::<Named>().map(|named| named.0.as_str());
    let is_left = server.sessions.end(request.headers(), space);
    lead("/", if is_left { None } else { Some(server.sessions.header("", 0)?) })
}

pub(crate) fn lead(to: &str, cookie: Option<HeaderValue>) -> Result<Response, Refused> {
    let to = HeaderValue::from_str(to).map_err(|_| Refused::broken("an address could not be written"))?;
    let mut response = (StatusCode::SEE_OTHER, [(LOCATION, to)]).into_response();
    if let Some(cookie) = cookie {
        response.headers_mut().insert(SET_COOKIE, cookie);
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicI64, Ordering};

    use factkeep_contract::Key;
    use factkeep_team::shapes::Role;

    use super::*;

    /// The pages before the app have the colours of the app. They cannot load its style, so they hold a copy.
    #[test]
    fn the_door_has_the_colours_of_the_app() {
        let app = include_str!("../../../web/design/app.css");
        let root = LOOK.split_once(":root {").unwrap().1.split_once('}').unwrap().0;
        let colours: Vec<_> = root.split(';').map(str::trim).filter(|one| one.starts_with("--")).collect();
        assert!(colours.len() > 6, "{colours:?}");
        for colour in colours {
            let plain = colour.replace(": ", ":");
            assert!(
                app.contains(&plain),
                "`web/design/app.css` has another value than `{colour}` in `door.css`"
            );
        }
    }

    const HOUR: i64 = 60 * 60 * 1000;

    fn line(space: &str, id: &str) -> KeyLine {
        serde_json::from_value::<Key>("people/ana".into())
            .map(|name| KeyLine {
                id: id.into(),
                workspace: space.into(),
                name,
                role: Role::Manage,
                made_at: Timestamp::from_millis(0).unwrap(),
                ends_at: None,
                ended_at: None,
                parent: None,
                owner: None,
                computer: None,
            })
            .unwrap()
    }

    /// Signs in, and then asks again after each of these many hours. Gives the answers.
    fn asks(secure: bool, hours: &[i64]) -> Vec<bool> {
        let now = Arc::new(AtomicI64::new(1_800_000_000_000));
        let moment = Arc::clone(&now);
        let clock: Clock = Arc::new(move || Timestamp::from_millis(moment.load(Ordering::Relaxed)).unwrap());
        let sessions = Sessions::new(secure, 4600);
        let mut headers = HeaderMap::new();
        let cookie = sessions.sign_in(&headers, &line("acme", "k1"), &clock).unwrap().0;
        headers.insert(COOKIE, cookie);
        let ask = |hours: &i64| {
            now.fetch_add(hours * HOUR, Ordering::Relaxed);
            sessions.key_of(&headers, None, &clock).is_ok()
        };
        hours.iter().map(ask).collect()
    }

    /// Scenario: server: A signed-in person goes away
    #[test]
    fn a_visit_without_tls_ends_when_nobody_uses_it() {
        assert_eq!(asks(false, &[7, 7, 7, 9, 0]), [true, true, true, false, false]);
        assert_eq!(asks(true, &[100, 60, 9]), [true, true, false]);
        assert!(SIGN_IN.contains("for up to a week"), "the page promises what stands here");
        // Use does not keep it open for ever.
        let week = asks(false, &[7; 25]);
        assert!(week[..23].iter().all(|open| *open) && !week[24], "{week:?}");
    }

    /// Scenario: spaces: One browser, two spaces
    #[test]
    fn a_space_ends_a_week_after_its_own_key() {
        let now = Arc::new(AtomicI64::new(1_800_000_000_000));
        let moment = Arc::clone(&now);
        let clock: Clock = Arc::new(move || Timestamp::from_millis(moment.load(Ordering::Relaxed)).unwrap());
        let sessions = Sessions::new(true, 4600);
        let mut headers = HeaderMap::new();
        let mut enter = |space: &str, key: &str| {
            let (cookie, many) = sessions.sign_in(&headers, &line(space, key), &clock).unwrap();
            headers.insert(COOKIE, cookie);
            (headers.clone(), many)
        };
        enter("acme", "k1");
        now.fetch_add(6 * 24 * HOUR, Ordering::Relaxed);
        let (headers, many) = enter("beta", "k2");
        assert_eq!(many, 2);
        let key = |space: Option<&str>| sessions.key_of(&headers, space, &clock).ok();
        assert_eq!(
            (key(Some("acme")), key(Some("beta")), key(None)),
            (Some("k1".into()), Some("k2".into()), None)
        );
        now.fetch_add(25 * HOUR, Ordering::Relaxed);
        assert_eq!((key(Some("acme")), key(None)), (None, Some("k2".into())));
    }

    /// Scenario: spaces: One browser, two spaces
    #[test]
    fn too_many_browsers_or_spaces_end_the_oldest_alone() {
        // Each sign-in is a moment after the one before, so it is clear which is the oldest.
        let now = AtomicI64::new(1_800_000_000_000);
        let clock: Clock =
            Arc::new(move || Timestamp::from_millis(now.fetch_add(1, Ordering::Relaxed)).unwrap());
        let sessions = Sessions::new(true, 4600);
        let enter = |headers: &HeaderMap, space: &str, key: &str| {
            let mut next = HeaderMap::new();
            next.insert(COOKIE, sessions.sign_in(headers, &line(space, key), &clock).unwrap().0);
            next
        };
        let count = |headers: &HeaderMap| sessions.keys_of(headers, &clock).len();
        let own = enter(&HeaderMap::new(), "beta", "k2");
        let both = enter(&own, "acme", "k1");
        assert_eq!((count(&own), count(&both)), (0, 2), "the cookie from before is over");
        (0..MOST_FOR_A_KEY).for_each(|_| drop(enter(&HeaderMap::new(), "acme", "k1")));
        assert_eq!(count(&both), 1, "the other space stays");
        let mut all = own;
        for number in 0..=MOST_SPACES {
            all = enter(&all, &format!("s{number}"), &format!("k{number}"));
        }
        assert_eq!(count(&all), MOST_SPACES);
        assert!(sessions.key_of(&all, Some("s0"), &clock).is_err());
    }
}
