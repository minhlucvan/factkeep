//! Spaces: a workspace with a name for people, at an address that nobody can guess.
//!
//! A request names its space at the start of its path: `/s/ADDRESS/w/reports/may`. [`take_out`] cuts that off before
//! any route sees it, so every route is the same in each space and none can forget to look. Without it, a request is
//! about the one space that its login opens.

use std::sync::{Arc, Mutex, PoisonError};

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::header::{CONTENT_SECURITY_POLICY, SET_COOKIE};
use axum::http::uri::PathAndQuery;
use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use factkeep_contract::{Clock, Key, Timestamp};
use factkeep_review::{Answer, field};
use factkeep_team::shapes::Role;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization as _;

use crate::api::table::ACTIONS;
use crate::api::unknown::misread;
use crate::caller::{self, Caller, check_origin};
use crate::keys::{KeyLine, hash};
use crate::page::{bare, read_form};
use crate::refused::Refused;
use crate::web::{escaped, send};
use crate::{Server, body, start};

/// How long the link for the first space works.
const LINK_MINUTES: i64 = 10;
/// The longest name of a space or a person.
const MOST_LETTERS: usize = 60;

const BEGIN: &str = include_str!("begin.html");
const BEGUN: &str = include_str!("begun.html");
const SCRIPT: &str = include_str!("begin.js");
const COPY: &str = include_str!("begun.js");
const GONE: &str = include_str!("gone.html");

/// The space that a request names. It can be any text, and whether there is such a space is nobody's business.
#[derive(Clone)]
pub(crate) struct Named(pub String);

/// The space at the start of a path, and the rest.
pub(crate) fn split(path: &str) -> (Option<&str>, &str) {
    let Some(rest) = path.strip_prefix("/s/") else { return (None, path) };
    let (name, rest) = rest.split_at(rest.find(['/', '?']).unwrap_or(rest.len()));
    (Some(name), rest)
}

/// Where a space is.
pub(crate) fn place(address: &str) -> String {
    format!("/s/{address}")
}

/// Takes the space out of the path of a request, and remembers it beside.
pub(crate) fn take_out<B>(request: &mut Request<B>) {
    let whole = request.uri().path_and_query().map_or("/", PathAndQuery::as_str);
    let (Some(name), rest) = split(whole) else { return };
    let named = Named(name.to_owned());
    let rest = if rest.starts_with('/') { rest.to_owned() } else { format!("/{rest}") };
    // It was a part of a good path, so it is one.
    let Ok(rest) = PathAndQuery::try_from(rest) else { return };
    let mut parts = std::mem::take(request.uri_mut()).into_parts();
    parts.path_and_query = Some(rest);
    *request.uri_mut() = Uri::from_parts(parts).unwrap_or_default();
    request.extensions_mut().insert(named);
}

/// The link with which one person makes the first space. It is kept in memory, and only as a hash.
#[derive(Default)]
pub(crate) struct Link(Mutex<Option<(String, Timestamp)>>);

impl Link {
    pub(crate) fn new(code: &str, now: Timestamp) -> Result<Self, factkeep_app::Error> {
        let ends = Timestamp::from_millis(now.as_millis() + LINK_MINUTES * 60 * 1000)
            .map_err(|error| factkeep_app::Error::Invalid(error.to_string()))?;
        Ok(Self(Mutex::new(Some((hash(code.as_bytes()), ends)))))
    }

    /// Whether there is still a link that nobody used.
    fn waits(&self, clock: &Clock) -> bool {
        let link = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        link.as_ref().is_some_and(|(_, ends)| clock() < *ends)
    }

    fn works(&self, code: &str, clock: &Clock) -> bool {
        fits(self.0.lock().unwrap_or_else(PoisonError::into_inner).as_ref(), code, clock)
    }

    /// Does something with the link, and ends it if that worked. Meanwhile nobody else can.
    fn spend<T>(
        &self,
        code: &str,
        clock: &Clock,
        then: impl FnOnce() -> Result<T, Refused>,
    ) -> Result<Option<T>, Refused> {
        let mut link = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if !fits(link.as_ref(), code, clock) {
            return Ok(None);
        }
        let done = then()?;
        *link = None;
        Ok(Some(done))
    }
}

fn fits(link: Option<&(String, Timestamp)>, code: &str, clock: &Clock) -> bool {
    link.is_some_and(|(known, ends)| *known == hash(code.as_bytes()) && clock() < *ends)
}

/// The page that a link opens. Looking at it does not use the link up, because some programs look before a person does.
pub(crate) async fn open(State(server): State<Arc<Server>>) -> Response {
    if server.link.waits(server.clock()) { ask("", "", "", "") } else { gone() }
}

/// Puts the code of the link into the form.
pub(crate) async fn script() -> Response {
    send(Answer::script(SCRIPT))
}

/// Lets a person copy what the page after making a space shows.
pub(crate) async fn copying() -> Response {
    send(Answer::script(COPY))
}

/// The whole address of a space, as whoever asks reached this server.
pub(crate) fn address(server: &Server, headers: &HeaderMap, space: &str) -> String {
    let host = headers.get("host").and_then(|host| host.to_str().ok()).unwrap_or_default();
    format!("{}://{host}{}", if server.secure { "https" } else { "http" }, place(space))
}

/// Makes the first space, signs its person in and shows their key.
pub(crate) async fn make(State(server): State<Arc<Server>>, request: Request) -> Result<Response, Refused> {
    let headers = request.headers().clone();
    check_origin(&headers, server.secure)?;
    let form = read_form(&server, request).await?;
    let [code, name, space] = ["code", "name", "space"].map(|part| field(&form, part).unwrap_or_default());
    if !server.link.works(&code, server.clock()) {
        return Ok(gone());
    }
    let (person, title) = match person(&name).and_then(|person| Ok((person, title(&space)?))) {
        Ok(good) => good,
        Err(problem) => return Ok(ask(&problem, &code, &name, &space)),
    };
    let make = move |server: &Server| {
        server.link.spend(&code, server.clock(), || Ok(server.folder.add_space(&title, &person, None)?))
    };
    // `None` in it stands for a key that ended meanwhile, and here none was needed.
    let Some(Some((line, secret))) = server.blocking(make).await? else { return Ok(gone()) };
    let place = place(&line.workspace);
    let address = address(&server, &headers, &line.workspace);
    let page = [
        ("{person}", line.name.as_str()),
        ("{key}", &secret),
        ("{place}", &place),
        ("{admin}", &start::admin(&address, space.trim())),
        // What a person typed comes last, so nothing in it is taken for a place to fill.
        ("{space}", space.trim()),
    ];
    let page = page.iter().fold(BEGUN.to_owned(), |page, (from, to)| page.replace(from, &escaped(to)));
    let mut response = with_script(bare(StatusCode::OK, page));
    response.headers_mut().insert(SET_COOKIE, server.sessions.sign_in(&headers, &line, server.clock())?.0);
    Ok(response)
}

fn ask(problem: &str, code: &str, name: &str, space: &str) -> Response {
    let status = if problem.is_empty() { StatusCode::OK } else { StatusCode::BAD_REQUEST };
    let said = if problem.is_empty() {
        String::new()
    } else {
        format!("<p role=\"alert\">{}</p>", escaped(problem))
    };
    // One pass from the back, so nothing that was typed is taken for a place to fill.
    let mut page = BEGIN.to_owned();
    for (from, to) in [
        ("{space}", &escaped(space)),
        ("{name}", &escaped(name)),
        ("{code}", &escaped(code)),
        ("<!--wrong-->", &said),
    ] {
        if let Some(at) = page.find(from) {
            page.replace_range(at..at + from.len(), to);
        }
    }
    with_script(bare(status, page))
}

/// Lets the one script of such a page run. It is ours, and nothing that someone typed can be one.
fn with_script(mut response: Response) -> Response {
    let policy = "default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; form-action 'self'; \
                  frame-ancestors 'none'; base-uri 'none'";
    response.headers_mut().insert(CONTENT_SECURITY_POLICY, HeaderValue::from_static(policy));
    response
}

fn gone() -> Response {
    bare(StatusCode::GONE, GONE.to_owned())
}

/// The name of a person in keys, from the name that they typed: `people/zoe-dang` from "Zoë Đặng".
fn person(name: &str) -> Result<Key, String> {
    let mut plain = String::new();
    for letter in name.trim().nfkd().flat_map(char::to_lowercase) {
        match letter {
            'a'..='z' | '0'..='9' => plain.push(letter),
            // These have no plain letter inside.
            'đ' | 'ð' => plain.push('d'),
            'ø' => plain.push('o'),
            'ł' => plain.push('l'),
            'ı' => plain.push('i'),
            'ß' => plain += "ss",
            'æ' => plain += "ae",
            'œ' => plain += "oe",
            'þ' => plain += "th",
            ' ' | '-' | '.' | '_' if !plain.is_empty() && !plain.ends_with('-') => plain.push('-'),
            _ => {}
        }
    }
    let plain = plain.trim_end_matches('-');
    if name.chars().count() > MOST_LETTERS || plain.is_empty() {
        return Err(format!(
            "Write your name with letters from a to z, at most {MOST_LETTERS}, such as Ana Lee."
        ));
    }
    Key::parse(&format!("people/{plain}")).map_err(|error| error.to_string())
}

/// A name for people: one line that says what it seems to say.
fn title(typed: &str) -> Result<String, String> {
    let title = typed.trim();
    let is_plain = title.chars().any(char::is_alphanumeric) && factkeep_app::visible(title) == title;
    if is_plain && title.chars().count() <= MOST_LETTERS {
        return Ok(title.to_owned());
    }
    Err(format!("Give the space a name of 1 to {MOST_LETTERS} letters on one line, such as Larkmoor Seeds."))
}

/// The spaces that a login opens.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Spaces {
    spaces: Vec<Space>,
}

/// A space, for someone who is in it.
#[derive(JsonSchema, Serialize)]
struct Space {
    /// What stands behind `/s/`.
    address: String,
    /// What people call it.
    name: String,
    /// Your own name there.
    you: Key,
    /// What you may do there.
    role: Role,
}

/// The spaces that this browser is signed in to, or the one of a key. It needs no name of a space.
pub(crate) async fn list(
    State(server): State<Arc<Server>>,
    request: Request,
) -> Result<crate::routes::Json<Spaces>, Refused> {
    let (parts, _) = request.into_parts();
    let lines = caller::all(&server, &parts).await?;
    let show = move |server: &Server| {
        let line = |line: &KeyLine| {
            let title = server.folder.keys().title(&line.workspace)?;
            Ok(Space {
                address: line.workspace.clone(),
                name: title,
                you: line.name.clone(),
                role: line.role,
            })
        };
        lines.iter().map(line).collect::<Result<Vec<_>, Refused>>()
    };
    Ok(crate::routes::Json(Spaces { spaces: server.blocking(show).await? }))
}

/// One more space.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewSpace {
    /// What people call it.
    name: String,
}

/// A space that was made.
#[derive(JsonSchema, Serialize)]
pub(crate) struct MadeSpace {
    /// What stands behind `/s/`.
    address: String,
    name: String,
    /// Your own name there.
    you: Key,
    /// Your key for it. It is shown only here.
    secret: String,
}

/// Makes one more space for a person who looks after this one. The answer never says whether others have the name.
pub(crate) async fn add(State(server): State<Arc<Server>>, request: Request) -> Result<Response, Refused> {
    let (parts, sent) = request.into_parts();
    let caller = caller::find(&server, &parts).await?;
    if !(caller.key.is_own() && caller.who.role >= Role::Manage) {
        let help = "only a person who looks after a space makes another one: ask one of them";
        return Err(Refused::new(StatusCode::FORBIDDEN, "forbidden", help));
    }
    let NewSpace { name: typed } = read(sent, parts.uri.path().starts_with(ACTIONS)).await?;
    let title = title(&typed).map_err(Refused::invalid)?;
    let (own, shown) = (Arc::clone(&server), title.clone());
    let make = move |caller: &Caller| {
        let from = &caller.key;
        Ok(own.folder.add_space(&title, &from.name, Some(from))?)
    };
    let (line, secret) = caller.run(&server, make).await?.ok_or_else(Refused::no_key)?;
    let made = MadeSpace { address: line.workspace.clone(), name: shown, you: line.name.clone(), secret };
    let mut response = crate::routes::Json(made).into_response();
    if server.sessions.is_open(&parts.headers) {
        let cookie = server.sessions.sign_in(&parts.headers, &line, server.clock())?.0;
        response.headers_mut().insert(SET_COOKIE, cookie);
    }
    response.extensions_mut().insert(caller.log_name());
    Ok(response)
}

/// The older address only says that something is wrong.
async fn read(sent: Body, is_action: bool) -> Result<NewSpace, Refused> {
    let sent = body::whole(sent, body::MOST_FORM).await?;
    let what = "the request is not right";
    serde_json::from_slice(&sent).map_err(|error| {
        if is_action {
            misread(what, &error.to_string())
        } else {
            Refused::invalid(format!("{what}: {error}"))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_space_goes_out_of_the_path() {
        for (from, name, to) in [
            ("/s/a1/w/x?v=2", Some("a1"), "/w/x?v=2"),
            ("/s/a1?q=/s/b", Some("a1"), "/?q=/s/b"),
            ("/s/a1", Some("a1"), "/"),
            ("/s//x", Some(""), "/x"),
            ("/s/a1//evil.example/", Some("a1"), "//evil.example/"),
            // Only the first one counts. No route takes what is left.
            ("/s/a1/s/b2/v1/me", Some("a1"), "/s/b2/v1/me"),
            ("/spaces", None, "/spaces"),
            ("/", None, "/"),
        ] {
            let mut request = Request::builder().uri(from).body(()).unwrap();
            take_out(&mut request);
            assert_eq!(request.extensions().get::<Named>().map(|named| &*named.0), name, "{from}");
            assert_eq!(request.uri().path_and_query().unwrap().as_str(), to);
        }
    }

    #[test]
    fn a_name_that_someone_types_becomes_a_key() {
        for (typed, key) in [
            ("Ana", "people/ana"),
            ("  Zoë   O'Hara-Łęcki ", "people/zoe-ohara-lecki"),
            ("Nguyễn Văn Đức", "people/nguyen-van-duc"),
            ("Jürgen Groß", "people/jurgen-gross"),
            ("ana.lee", "people/ana-lee"),
            ("../people/bo", "people/peoplebo"),
        ] {
            assert_eq!(person(typed).unwrap().as_str(), key);
        }
        for typed in ["", " - ", "李小龍", &"a".repeat(61)] {
            assert!(person(typed).unwrap_err().contains("a to z"), "{typed}");
        }
    }

    /// Scenario: spaces: The link is used again
    #[test]
    fn the_link_ends_after_ten_minutes() {
        let at = |millis: i64| -> Clock { Arc::new(move || Timestamp::from_millis(millis).unwrap()) };
        let link = Link::new("c0de", at(0)()).unwrap();
        let end = LINK_MINUTES * 60 * 1000;
        assert!(
            link.works("c0de", &at(end - 1))
                && !link.works("c0de", &at(end))
                && !link.works("c0de", &at(end + 1))
                && !link.works("", &at(0))
        );
        // What went wrong on this computer does not use it up.
        assert!(link.spend("c0de", &at(1), || Err::<(), _>(Refused::broken("a test"))).is_err());
        assert!(link.spend("c0de", &at(end), || Ok(())).unwrap().is_none());
        assert!(link.spend("c0de", &at(2), || Ok(())).unwrap().is_some());
        assert!(link.spend("c0de", &at(3), || Ok(())).unwrap().is_none());
    }

    #[test]
    fn nothing_that_was_typed_fills_another_place() {
        let page = |name: &str, space: &str| {
            let response = ask("wrong", "c0de", name, space);
            pollster::block_on(axum::body::to_bytes(response.into_body(), 100_000)).unwrap()
        };
        let page = page("{code}\"><b>", "{name}{code}");
        let page = String::from_utf8(page.to_vec()).unwrap();
        assert_eq!(page.matches("c0de").count(), 1);
        assert!(
            page.contains("value=\"{code}&quot;&gt;&lt;b&gt;\"") && page.contains("value=\"{name}{code}\"")
        );
    }
}
