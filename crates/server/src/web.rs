//! The web app. Everything that no other route takes comes here.
//!
//! A page may use every `/v1` route with its cookie. `fetch` sends the origin by itself.
//!
//! Whoever does not ask for HTML is a program, and gets the text of a page at the same address.

use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::header::{
    ACCEPT, ACCEPT_ENCODING, AUTHORIZATION, CONTENT_SECURITY_POLICY, CONTENT_TYPE, HeaderName, LOCATION, VARY,
};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use factkeep_contract::{CommitId, Key};
use factkeep_review::{Answer, Asked, built, built_page, field};
use pollster::block_on;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::caller::{Caller, find};
use crate::page::{Asking, ask_for_key};
use crate::refused::Refused;
use crate::space::{Named, place, split};
use crate::{
    Server, app, asking, body, collection, editor, favourites, holds, join, listing, login, start, texts,
    trash,
};

/// The addresses that the new app draws, out of `web/`. All others have the pages below `crates/server/page`. To give a
/// page back to those, take its line away: both apps read this list, and nothing else has to change. One that ends with
/// `/` is all that is below it.
const NEW: &[&str] = &[
    "/activity",
    "/agents",
    "/agents/",
    "/graph",
    "/journal",
    "/new",
    "/pages",
    "/pages/",
    "/people",
    "/plugins/",
    "/t/",
    "/tasks",
    "/tips",
    "/today",
    "/trust",
    "/trust/",
];
/// Where the files of the new app are.
const BUILT: &str = "/built/";

const PAGE: &str = include_str!("../page/index.html");
const SCRIPT: &str = include_str!("../page/team.js");
const SIGNS: &str = include_str!("../page/signs.js");
const START: &str = include_str!("../page/start.js");
const STEPS: &str = include_str!("../page/steps.js");
const DAY: &str = include_str!("../page/day.js");
const AGENTS: &str = include_str!("../page/agents.js");
const TRASH: &str = include_str!("../page/trash.js");
const STYLE: &str = include_str!("../page/team.css");
const PEOPLE: &str = include_str!("../page/people.js");
const PAGES: &str = include_str!("../page/pages.js");
const YES: &str = include_str!("../page/yes.js");
const PAGES_STYLE: &str = include_str!("../page/pages.css");

const MARKDOWN: &str = "text/markdown; charset=utf-8";
/// A browser shows this. Markdown it would save.
const PLAIN: &str = "text/plain; charset=utf-8";
const WORDS: &str =
    "sandbox; default-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
const NO_KEY: &str = "this needs a good key: send `Authorization: Bearer` and your key. If you did, it is wrong or has \
                      ended: ask for a new one. `/llms.txt` on this server says how to log in";

/// How long the address of a page may be that signing in leads to. A browser may send each byte of it as three, and the
/// key must still fit into the form.
const MOST_WANTED: usize = 1000;

/// Answers the browser of someone who is signed in, and asks everyone else for their key.
pub(crate) async fn handle(State(server): State<Arc<Server>>, request: Request) -> Response {
    let (request, sent) = request.into_parts();
    let reads = matches!(request.method, Method::GET | Method::HEAD);
    let path = request.uri.path().to_owned();
    let space = request.extensions.get::<Named>().map(|named| place(&named.0)).unwrap_or_default();
    // A script that asks for data must hear that the key has ended. Only a page can ask for a new one.
    let is_data = path.starts_with("/api/") || path.starts_with("/frame/");
    let is_built = path.starts_with(BUILT);
    let html = takes(&request.headers, &ACCEPT, "text/html");
    let packed = takes(&request.headers, &ACCEPT_ENCODING, "gzip");
    let mut response = match find(&server, &request).await {
        Ok(caller) => {
            let name = caller.log_name();
            let query = request.uri.query().unwrap_or_default().to_owned();
            let as_text = field(&query, "as").as_deref() == Some("text");
            let is_text = path == "/llms.txt" || (is_page(&path) && (as_text || !html));
            let done = if request.method == Method::GET && is_text {
                let media = if as_text || path == "/llms.txt" { PLAIN } else { MARKDOWN };
                text(&server, &caller, path, query).await.map(|text| as_words(text, media))
            } else {
                answer(&server, caller, &request.method, path, query, packed, sent).await
            };
            let mut response = done.unwrap_or_else(IntoResponse::into_response);
            response.extensions_mut().insert(name);
            response
        }
        Err(refused) => {
            let (no_key, several) = (refused.is("no_key"), refused.is("which_space"));
            let refused = refused.into_response();
            // Only a person can sign in on a page. Whoever sends a key in a header is a program, whatever it asks for.
            let person = reads && !is_data && html && !request.headers.contains_key(AUTHORIZATION);
            // Someone who is signed in to several spaces needs to name one for all but these.
            if let Some(part) = part(&path, packed).filter(|_| reads && several) {
                send(part)
            } else if reads && path == "/llms.txt" && no_key {
                as_words(texts::START.into(), PLAIN)
            } else if person && is_page(&path) {
                let opened = request.uri.path_and_query().map_or(&*path, |opened| opened.as_str());
                let last = server.sessions.last(&request.headers, server.clock());
                match last
                    .filter(|_| several)
                    .and_then(|last| (place(&last) + opened).parse::<HeaderValue>().ok())
                {
                    // It is signed in to several spaces. The address says which one it shows.
                    Some(there) => (StatusCode::SEE_OTHER, [(LOCATION, there)]).into_response(),
                    None => ask_for_key(Asking::First, wanted(&(space + opened))),
                }
            } else if person {
                (StatusCode::SEE_OTHER, [(LOCATION, HeaderValue::from_static("/"))]).into_response()
            } else if no_key {
                Refused::new(StatusCode::UNAUTHORIZED, "no_key", NO_KEY).into_response()
            } else {
                refused
            }
        }
    };
    if reads && !is_data {
        let by = if is_built { "Accept-Encoding" } else { "Accept" };
        response.headers_mut().insert(VARY, HeaderValue::from_static(by));
    }
    response
}

/// Whether the program names this one among what it takes. Every browser names `text/html` when it opens a page, and
/// nothing else does.
fn takes(headers: &HeaderMap, header: &HeaderName, wanted: &str) -> bool {
    let all = headers.get_all(header).iter().filter_map(|value| value.to_str().ok());
    all.flat_map(|accept| accept.split(',')).any(|one| {
        let mut parts = one.split(';').map(str::trim);
        let named = parts.next().is_some_and(|name| name.eq_ignore_ascii_case(wanted));
        // With a weight of 0 it is what the program does not want.
        let weight = parts.find_map(|part| part.strip_prefix("q=").or(part.strip_prefix("Q=")));
        named && weight.and_then(|weight| weight.trim().parse::<f32>().ok()).is_none_or(|weight| weight > 0.0)
    })
}

async fn text(server: &Arc<Server>, caller: &Caller, path: String, query: String) -> Result<String, Refused> {
    let own = Arc::clone(server);
    let work = move |caller: &Caller| {
        if path == "/llms.txt" { texts::map(caller) } else { texts::text(&own, caller, &path, &query) }
    };
    caller.run(server, work).await
}

/// A text with the rules that keep a browser from doing anything with it.
fn as_words(text: String, media: &'static str) -> Response {
    let mut response = Response::new(Body::from(text));
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(media));
    headers.insert(CONTENT_SECURITY_POLICY, HeaderValue::from_static(WORDS));
    response
}

/// What reads all pages of a space, and whether it is sent with POST.
const SEARCHES: [(bool, &str); 2] = [(false, "/api/pages/find"), (true, "/api/collection")];

async fn answer(
    server: &Arc<Server>,
    caller: Caller,
    method: &Method,
    path: String,
    query: String,
    packed: bool,
    sent: Body,
) -> Result<Response, Refused> {
    let post = match *method {
        Method::GET => false,
        Method::POST => true,
        _ => return Err(Refused::not_found("there is no such page: go to /")),
    };
    let own = Arc::clone(server);
    if !post {
        if is_new(&path) {
            return Ok(send(built_page("Factkeep", BUILT, &[("answers", &NEW.join(" "))])));
        }
        if is_page(&path) {
            return caller.run(server, move |caller| Ok(send(Answer::page(page(&own, caller)?)))).await;
        }
        if let Some(part) = part(&path, packed) {
            return Ok(send(part));
        }
    }
    let sent = if post { body::whole(sent, body::MOST_JSON).await? } else { Vec::new() };
    let is_search = SEARCHES.contains(&(post, &*path));
    let work = move |caller: &Caller| Ok(send(data(&own, caller, post, &path, &query, &sent)?));
    if is_search { caller.search(server, work).await } else { caller.run(server, work).await }
}

/// What every page of the app loads. It is the same in each space.
fn part(path: &str, packed: bool) -> Option<Answer> {
    if let Some(name) = path.strip_prefix(BUILT) {
        return built(name, packed);
    }
    match path {
        "/team.js" => Some(Answer::script(SCRIPT)),
        "/signs.js" => Some(Answer::script(SIGNS)),
        "/start.js" => Some(Answer::script(START)),
        "/steps.js" => Some(Answer::script(STEPS)),
        "/day.js" => Some(Answer::script(DAY)),
        "/agents.js" => Some(Answer::script(AGENTS)),
        "/trash.js" => Some(Answer::script(TRASH)),
        "/team.css" => Some(Answer::style(STYLE)),
        "/people.js" => Some(Answer::script(PEOPLE)),
        "/pages.js" => Some(Answer::script(PAGES)),
        "/yes.js" => Some(Answer::script(YES)),
        "/pages.css" => Some(Answer::style(PAGES_STYLE)),
        _ => Answer::part(path),
    }
}

/// Whether the new app draws this page.
fn is_new(path: &str) -> bool {
    let has = |one: &&str| if one.ends_with('/') { path.starts_with(one) } else { path == *one };
    is_page(path) && NEW.iter().any(has)
}

/// The pages of the app. The script reads the address and draws what it names.
fn is_page(path: &str) -> bool {
    let named = |place: &str| path.strip_prefix(place).is_some_and(|key| Key::parse(key).is_ok());
    matches!(
        path,
        "/" | "/pages"
            | "/people"
            | "/today"
            | "/graph"
            | "/journal"
            | "/trash"
            | "/artifacts"
            | "/agents"
            | "/tips"
            | "/trust"
            | "/plugins"
            | "/activity"
            | "/new"
            | "/start"
            | "/tasks"
    ) || named("/t/")
        || named("/w/")
        || named("/pages/")
        // A page that a plugin brings, such as `/plugins/dsh/agents`.
        || path.strip_prefix("/plugins/").is_some_and(|page| page.contains('/') && named("/plugins/"))
        // `/trust/shop/mandates/tea-prices` is one that a page has for itself.
        || named("/trust/")
        || path.strip_prefix("/agents/").is_some_and(|name| !name.contains('/') && named("/agents/"))
}

/// The page of the app that this address names, where signing in may lead. Anything else is none, so nobody can be sent
/// to a foreign place.
pub(crate) fn wanted(address: &str) -> Option<&str> {
    let whole = address.split_once('?').map_or(address, |(path, _)| path);
    let (space, path) = split(whole);
    let is_named = space.is_none_or(|space| space.len() <= 60 && Key::parse(space).is_ok());
    let is_plain = address.bytes().all(|byte| byte.is_ascii_graphic() && byte != b'\\');
    let leads = if address.len() > MOST_WANTED { whole } else { address };
    (is_plain && is_named && is_page(path) && leads.len() <= MOST_WANTED).then_some(leads)
}

/// The page with who is signed in. It holds nothing that an agent wrote.
fn page(server: &Server, caller: &Caller) -> Result<String, Refused> {
    let role = crate::keys::word(caller.who.role);
    let title = server.folder.keys().title(&caller.key.workspace)?;
    let page = PAGE.replace("{name}", &escaped(caller.key.name.as_str())).replace("{role}", role);
    let page = page.replace("{answers}", &NEW.join(" "));
    // A person chose the title, so it comes last and nothing in it is taken for a place to fill.
    Ok(page.replace("{workspace}", &escaped(&title)))
}

pub(crate) fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn data(
    server: &Server,
    caller: &Caller,
    post: bool,
    path: &str,
    query: &str,
    sent: &[u8],
) -> Result<Answer, Refused> {
    let desk = app::desk(caller);
    let found = match (post, path) {
        (true, "/api/chain") => app::chain(caller, read(sent)?),
        (true, "/api/decide" | "/api/comment") => {
            let answer = app::review(caller, &desk, Asked { post, path, query, body: sent })?;
            if path == "/api/decide" && answer.status < 400 {
                holds::agreed(server, caller, sent);
            }
            return whole(answer);
        }
        (false, "/api/pages") => listing::places(caller, query),
        (false, "/api/pages/find") => listing::find(caller, query),
        (false, "/api/favourites") => Ok(json!(favourites::look(server, caller)?)),
        (true, "/api/favourites/keep") => favourites::keep(server, caller, &read(sent)?),
        (false, "/api/trash") => trash::look(caller, query),
        (true, "/api/trash/back") => trash::back(caller, &read(sent)?),
        (false, "/api/page") => Ok(json!(editor::open(server, caller, query)?)),
        (true, "/api/names") => Ok(json!(app::names(caller, &read(sent)?)?)),
        (true, "/api/collection") => collection::look(caller, &read(sent)?),
        (true, "/api/collection/save") => collection::save(caller, &read(sent)?),
        (true, "/api/page/field") => collection::set_field(caller, &read(sent)?),
        (true, "/api/page/under") => asking::look(server, caller, &read(sent)?),
        (true, "/api/page/keep") => asking::keep(server, caller, &read(sent)?),
        (true, "/api/page/trash") => Ok(json!(editor::trash(server, caller, &read(sent)?)?)),
        (true, "/api/page/back") => Ok(json!(editor::back(server, caller, &read(sent)?)?)),
        (true, "/api/page/seen") => holds::seen(server, caller, &read(sent)?),
        (true, "/api/page/still") => Ok(json!(holds::still(server, caller, &desk, &read(sent)?)?)),
        (true, "/api/page/save") => editor::save(caller, &read(sent)?),
        (true, "/api/settle") => app::settle(caller, &read(sent)?),
        (false, "/api/agents") => app::agents(server, caller, &desk),
        (false, "/api/tips") => app::tips(server, caller, query),
        (false, "/api/plugins") => app::plugins(caller),
        (false, "/api/doubts") => app::doubts(caller),
        (false, "/api/made") => Ok(json!(app::made(caller, &queried_key(query)?)?)),
        (false, "/api/activity") => app::activity(caller, since(query)?),
        (false, "/api/logins") => login::logins(server, caller),
        (true, "/api/logins/end") => Ok(json!(login::end(server, caller, &read(sent)?)?)),
        (false, "/api/start") => Ok(json!(start::ways())),
        (true, "/api/join") => Ok(json!(join::look(server, caller, &read(sent)?)?)),
        (true, "/api/join/allow") => join::allow(server, caller, read(sent)?),
        (true, "/api/join/refuse") => join::refuse(server, caller, &read(sent)?),
        (false, "/api/keys") => app::keys(server, caller),
        (true, "/api/keys/add") => Ok(json!(app::add_key(server, caller, &read(sent)?)?)),
        (true, "/api/keys/end") => Ok(json!(app::end_key(server, caller, &read(sent)?)?)),
        _ => {
            return whole(block_on(desk.answer(Asked { post, path, query, body: sent })));
        }
    };
    found.map(|value: Value| Answer::json(&value))
}

/// What is wrong with this computer is for the log, not for the browser.
fn whole(answer: Answer) -> Result<Answer, Refused> {
    if answer.status >= 500 {
        return Err(Refused::broken(&String::from_utf8_lossy(&answer.body)));
    }
    Ok(answer)
}

fn read<T: DeserializeOwned>(sent: &[u8]) -> Result<T, Refused> {
    serde_json::from_slice(sent)
        .map_err(|error| Refused::invalid(format!("the request is not right: {error}")))
}

fn queried_key(query: &str) -> Result<Key, Refused> {
    let key = field(query, "key").ok_or_else(|| Refused::invalid("say which artifact: `key` is missing"))?;
    app::key(&key)
}

fn since(query: &str) -> Result<Option<CommitId>, Refused> {
    let Some(text) = query.split('&').find_map(|pair| pair.strip_prefix("since=")) else { return Ok(None) };
    let number = text.parse().map_err(|_| Refused::invalid("`since` is the number of a commit"))?;
    Ok(Some(CommitId(number)))
}

pub(crate) fn send(answer: Answer) -> Response {
    let headers = answer.headers();
    let mut response = Response::new(Body::from(answer.body));
    *response.status_mut() = StatusCode::from_u16(answer.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    for (name, value) in headers {
        let name = HeaderName::from_bytes(name.as_bytes());
        if let Ok(name) = name {
            response.headers_mut().insert(name, HeaderValue::from_static(value));
        }
    }
    if let Some(location) = answer.location.and_then(|location| location.parse().ok()) {
        response.headers_mut().insert(LOCATION, location);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::escaped;

    /// Today no name can hold any of these. If names are allowed more one day, the page must still hold.
    #[test]
    fn a_name_is_never_a_tag() {
        assert_eq!(escaped("<a b=\"c\">&amp;"), "&lt;a b=&quot;c&quot;&gt;&amp;amp;");
    }
}
