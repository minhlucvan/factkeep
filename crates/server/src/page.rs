//! How a person signs in: once with a key, and then with a cookie that no script can read.

use std::collections::HashMap;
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
use crate::keys::{hash, random};
use crate::refused::Refused;
use crate::web::{escaped, wanted};

/// How long a person stays signed in.
const LASTS_SECONDS: i64 = 7 * 24 * 60 * 60;
/// How long without use, if there is no TLS. A browser sends such a cookie to every port of the computer, so another
/// program there can get it.
const QUIET_SECONDS: i64 = 8 * 60 * 60;
/// How many browsers one key may be signed in from. The oldest gives way.
const MOST_FOR_A_KEY: usize = 20;

const SIGN_IN: &str = include_str!("sign-in.html");
const WRONG: &str =
    "<p role=\"alert\">This key is not good. Look for a missing letter, or ask for a new key.</p>";

const NO_PERSON: &str = "<p role=\"alert\">Only a person signs in here, with their own key. An agent logs in with \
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
    secure: bool,
    /// The name of the cookie.
    name: String,
}

struct Session {
    key: String,
    /// The end, whatever happens.
    ends: Timestamp,
    /// The end if nothing more comes.
    until: Timestamp,
}

impl Sessions {
    pub(crate) fn new(secure: bool, port: u16) -> Self {
        // With `__Host-`, a browser takes the cookie only from this very host and only over TLS. Without TLS, the port
        // keeps two servers on one computer apart. That is order and no protection.
        let name = if secure { "__Host-factkeep".into() } else { format!("factkeep-{port}") };
        Self { open: Mutex::default(), starting: Semaphore::new(STARTING), secure, name }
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

    /// The id of the key that this browser signed in with. The key itself must still be checked.
    pub(crate) fn key_of(&self, headers: &HeaderMap, clock: &Clock) -> Option<String> {
        let token = self.token(headers)?;
        let now = clock();
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let session = open.get_mut(&token).filter(|session| now < session.until)?;
        session.until = self.until(now, session.ends);
        Some(session.key.clone())
    }

    fn start(&self, key: String, clock: &Clock) -> Result<String, Refused> {
        let (now, token) = (clock(), random()?);
        let ends = after(now, LASTS_SECONDS).ok_or_else(|| Refused::broken("the clock is wrong"))?;
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        open.retain(|_, session| now < session.until);
        let mut own: Vec<_> = open.iter().filter(|(_, session)| session.key == key).collect();
        own.sort_by_key(|(_, session)| session.until);
        let too_many = (own.len() + 1).saturating_sub(MOST_FOR_A_KEY);
        let oldest: Vec<String> = own.into_iter().take(too_many).map(|(token, _)| token.clone()).collect();
        oldest.iter().for_each(|token| drop(open.remove(token)));
        open.insert(hash(token.as_bytes()), Session { key, ends, until: self.until(now, ends) });
        Ok(token)
    }

    fn end(&self, headers: &HeaderMap) {
        if let Some(token) = self.token(headers) {
            self.open.lock().unwrap_or_else(PoisonError::into_inner).remove(&token);
        }
    }

    fn header(&self, value: &str, lasts: i64) -> Result<HeaderValue, Refused> {
        let secure = if self.secure { "; Secure" } else { "" };
        let name = &self.name;
        format!("{name}={value}; Path=/; HttpOnly; SameSite=Strict; Max-Age={lasts}{secure}")
            .parse()
            .map_err(|_| Refused::broken("a cookie could not be written"))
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
    let page = SIGN_IN.replace("<!--wrong-->", said).replace("<!--to-->", &to.unwrap_or_default());
    let mut response = (status, page).into_response();
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    // Only the address that was opened stands on it, as text, so its own style may stand in it. No script runs.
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
    let to = field(&form, "to");
    let to = to.as_deref().and_then(wanted);
    let secret = given.unwrap_or_default().trim_matches('+').to_owned();
    let Some(line) = server.blocking(move |server| Ok(server.folder.keys().good(&secret)?)).await? else {
        return Ok(ask_for_key(Asking::Wrong, to));
    };
    if !line.is_own() {
        return Ok(ask_for_key(Asking::NoPerson, to));
    }
    let token = server.sessions.start(line.id, server.clock())?;
    lead(to.unwrap_or("/"), server.sessions.header(&token, LASTS_SECONDS)?)
}

/// Ends the session of this browser.
pub(crate) async fn sign_out(
    State(server): State<Arc<Server>>,
    request: Request,
) -> Result<Response, Refused> {
    check_origin(request.headers(), server.secure)?;
    server.sessions.end(request.headers());
    lead("/", server.sessions.header("", 0)?)
}

fn lead(to: &str, cookie: HeaderValue) -> Result<Response, Refused> {
    let to = HeaderValue::from_str(to).map_err(|_| Refused::broken("an address could not be written"))?;
    let headers = [(LOCATION, to), (SET_COOKIE, cookie)];
    Ok((StatusCode::SEE_OTHER, headers).into_response())
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicI64, Ordering};

    use super::*;

    const HOUR: i64 = 60 * 60 * 1000;

    /// Signs in, and then asks again after each of these many hours. Gives the answers.
    fn asks(secure: bool, hours: &[i64]) -> Vec<bool> {
        let now = Arc::new(AtomicI64::new(1_800_000_000_000));
        let moment = Arc::clone(&now);
        let clock: Clock = Arc::new(move || Timestamp::from_millis(moment.load(Ordering::Relaxed)).unwrap());
        let sessions = Sessions::new(secure, 4600);
        let token = sessions.start("k1".into(), &clock).unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(COOKIE, format!("{}={token}", sessions.name).parse().unwrap());
        let ask = |hours: &i64| {
            now.fetch_add(hours * HOUR, Ordering::Relaxed);
            sessions.key_of(&headers, &clock).is_some()
        };
        hours.iter().map(ask).collect()
    }

    /// Scenario: server: A signed-in person goes away
    #[test]
    fn a_visit_without_tls_ends_when_nobody_uses_it() {
        assert_eq!(asks(false, &[7, 7, 7, 9, 0]), [true, true, true, false, false]);
        assert_eq!(asks(true, &[100, 60, 9]), [true, true, false]);
        // Use does not keep it open for ever.
        let week = asks(false, &[7; 25]);
        assert!(week[..23].iter().all(|open| *open) && !week[24], "{week:?}");
    }
}
