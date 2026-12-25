//! How a person signs in: once with a key, and then with a cookie that no script can read.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::header::{CONTENT_SECURITY_POLICY, CONTENT_TYPE, COOKIE, LOCATION, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use factkeep_contract::{Clock, Timestamp};
use tokio::sync::Semaphore;

use crate::Server;
use crate::body;
use crate::caller::check_origin;
use crate::keys::{hash, random};
use crate::refused::Refused;

/// How long a person stays signed in.
const LASTS_SECONDS: i64 = 7 * 24 * 60 * 60;
/// How many browsers one key may be signed in from. The oldest gives way.
const MOST_FOR_A_KEY: usize = 20;

const SIGN_IN: &str = include_str!("sign-in.html");
const WRONG: &str =
    "<p role=\"alert\">This key is not good. Look for a missing letter, or ask for a new key.</p>";

/// Who is signed in. It is kept in memory: after a new start of the server, people sign in again.
/// How many browsers sign in at once, and how long each may take to send its form.
const STARTING: usize = 64;
const FORM: Duration = Duration::from_secs(5);

pub(crate) struct Sessions {
    /// Under the hash of the cookie.
    open: Mutex<HashMap<String, Session>>,
    /// Whoever signs in has no key yet, so all of them together get few places and little time.
    starting: Semaphore,
    secure: bool,
}

struct Session {
    key: String,
    until: Timestamp,
}

impl Sessions {
    pub(crate) fn new(secure: bool) -> Self {
        Self { open: Mutex::default(), starting: Semaphore::new(STARTING), secure }
    }

    /// With this start, a browser takes the cookie only from this very host and only over TLS.
    fn cookie(&self) -> &'static str {
        if self.secure { "__Host-factkeep" } else { "factkeep" }
    }

    fn token(&self, headers: &HeaderMap) -> Option<String> {
        let all = headers.get_all(COOKIE).iter().filter_map(|value| value.to_str().ok());
        let mut pairs =
            all.flat_map(|cookies| cookies.split(';')).filter_map(|pair| pair.trim().split_once('='));
        pairs.find(|(name, _)| *name == self.cookie()).map(|(_, value)| hash(value.as_bytes()))
    }

    /// The id of the key that this browser signed in with. The key itself must still be checked.
    pub(crate) fn key_of(&self, headers: &HeaderMap, clock: &Clock) -> Option<String> {
        let token = self.token(headers)?;
        let open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        open.get(&token).filter(|session| clock() < session.until).map(|session| session.key.clone())
    }

    fn start(&self, key: String, clock: &Clock) -> Result<String, Refused> {
        let (now, token) = (clock(), random()?);
        let until = Timestamp::from_millis(now.as_millis() + LASTS_SECONDS * 1000)
            .map_err(|error| Refused::broken(&error.to_string()))?;
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        open.retain(|_, session| now < session.until);
        let mut own: Vec<_> = open.iter().filter(|(_, session)| session.key == key).collect();
        own.sort_by_key(|(_, session)| session.until);
        let too_many = (own.len() + 1).saturating_sub(MOST_FOR_A_KEY);
        let oldest: Vec<String> = own.into_iter().take(too_many).map(|(token, _)| token.clone()).collect();
        oldest.iter().for_each(|token| drop(open.remove(token)));
        open.insert(hash(token.as_bytes()), Session { key, until });
        Ok(token)
    }

    fn end(&self, headers: &HeaderMap) {
        if let Some(token) = self.token(headers) {
            self.open.lock().unwrap_or_else(PoisonError::into_inner).remove(&token);
        }
    }

    fn header(&self, value: &str, lasts: i64) -> Result<HeaderValue, Refused> {
        let secure = if self.secure { "; Secure" } else { "" };
        let name = self.cookie();
        format!("{name}={value}; Path=/; HttpOnly; SameSite=Strict; Max-Age={lasts}{secure}")
            .parse()
            .map_err(|_| Refused::broken("a cookie could not be written"))
    }
}

/// The page that asks for a key.
pub(crate) fn ask_for_key(wrong: bool) -> Response {
    let status = if wrong { StatusCode::UNAUTHORIZED } else { StatusCode::OK };
    let page = SIGN_IN.replace("<!--wrong-->", if wrong { WRONG } else { "" });
    let mut response = (status, page).into_response();
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    // Nothing on it comes from anyone, so its own style may stand in it. No script runs.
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
    check_origin(request.headers(), server.secure)?;
    let _place =
        server.sessions.starting.try_acquire().map_err(|_| {
            Refused::busy("too many people sign in at this moment: try again in a few seconds")
        })?;
    let form = tokio::time::timeout(FORM, body::whole(request.into_body(), body::MOST_FORM)).await;
    let form = form.map_err(|_| Refused::busy("the form came too slowly: try again"))??;
    let form = String::from_utf8_lossy(&form);
    // A key has only letters, digits and `_`, so nothing in it is encoded. Someone may paste spaces around it.
    let given = form.split('&').find_map(|pair| pair.strip_prefix("key="));
    let secret = given.unwrap_or_default().trim_matches('+').to_owned();
    let Some(line) = server.blocking(move |server| Ok(server.folder.keys().good(&secret)?)).await? else {
        return Ok(ask_for_key(true));
    };
    let token = server.sessions.start(line.id, server.clock())?;
    home(server.sessions.header(&token, LASTS_SECONDS)?)
}

/// Ends the session of this browser.
pub(crate) async fn sign_out(
    State(server): State<Arc<Server>>,
    request: Request,
) -> Result<Response, Refused> {
    check_origin(request.headers(), server.secure)?;
    server.sessions.end(request.headers());
    home(server.sessions.header("", 0)?)
}

fn home(cookie: HeaderValue) -> Result<Response, Refused> {
    let headers = [(LOCATION, HeaderValue::from_static("/")), (SET_COOKIE, cookie)];
    Ok((StatusCode::SEE_OTHER, headers).into_response())
}
