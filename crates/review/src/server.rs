//! Who may ask, and what may be sent.

use std::io::Read as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use factkeep_contract::{Body, Key, Store, Value, Version};
use pollster::block_on;
use serde::de::DeserializeOwned;
use serde_json::json;
use tiny_http::{Header, Method, Request, Response, Server};

use crate::desk::{Desk, Refusal};
use crate::files;
use crate::view::{at_version, read};

const PAGE: &str = include_str!("../page/index.html");
const STYLE: &str = include_str!("../page/app.css");
const SCRIPT: &str = include_str!("../page/app.js");

const ICON: &str = include_str!("../page/icon.svg");

const JSON: &str = "application/json";
const HTML: &str = "text/html; charset=utf-8";
/// The app's own page. It runs only its own script, makes no markup from text and talks only to itself.
const OWN: &str = "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; img-src 'self' blob:; \
                   frame-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; \
                   require-trusted-types-for 'script'; trusted-types 'none'";
/// A page an agent made: no scripts, forms, network, storage or way out. Its own styles and images are allowed.
const CLOSED: &str = "sandbox; default-src 'none'; style-src 'unsafe-inline'; img-src data:; font-src data:; \
                      base-uri 'none'; form-action 'none'; frame-ancestors 'self'";
/// Shows where a citation is, when the frame's address names it. It comes last so that it cannot change how the
/// page itself is read.
const POINTER: &str =
    "\n<style>:target{outline:3px solid #2f6fde!important;outline-offset:3px!important}</style>";
/// A comment has at most 10,000 characters, so nothing the page sends is longer.
const MOST: u64 = 100_000;

pub struct Door {
    /// Such as `127.0.0.1:4517`.
    pub address: String,
    pub secret: String,
}

struct Answer {
    status: u16,
    media: &'static str,
    policy: &'static str,
    download: bool,
    body: Vec<u8>,
}

impl Answer {
    fn new(media: &'static str, policy: &'static str, body: impl Into<Vec<u8>>) -> Self {
        Self { status: 200, media, policy, download: false, body: body.into() }
    }

    fn json(value: &Value) -> Self {
        Self::new(JSON, OWN, value.to_string())
    }
}

impl From<Refusal> for Answer {
    fn from(Refusal { status, problem }: Refusal) -> Self {
        Self { status, ..Self::json(&json!({"problem": problem})) }
    }
}

/// Answers requests until the server is told to stop.
pub fn serve<S: Store>(server: &Server, door: &Door, desk: &Arc<Desk<S>>) {
    while let Ok(mut request) = server.recv() {
        // One strange work must not stop the app.
        let answer = catch_unwind(AssertUnwindSafe(|| answer(&mut request, door, desk)));
        let broken =
            |_| Err(Refusal::new(500, "the app failed on this request. This is a fault in Factkeep"));
        // The person may have closed the page already.
        let _ = send(request, answer.unwrap_or_else(broken).unwrap_or_else(Answer::from));
    }
}

fn send(request: Request, answer: Answer) -> std::io::Result<()> {
    let mut headers = vec![
        ("Content-Type", answer.media),
        ("Content-Security-Policy", answer.policy),
        ("X-Content-Type-Options", "nosniff"),
        ("Referrer-Policy", "no-referrer"),
        ("Cache-Control", "no-store"),
        ("Cross-Origin-Opener-Policy", "same-origin"),
        ("Cross-Origin-Resource-Policy", "same-origin"),
        ("X-DNS-Prefetch-Control", "off"),
    ];
    if answer.download {
        headers.push(("Content-Disposition", "attachment"));
    }
    let mut response = Response::from_data(answer.body).with_status_code(answer.status);
    for (name, value) in headers {
        if let Ok(header) = Header::from_bytes(name, value) {
            response.add_header(header);
        }
    }
    request.respond(response)
}

/// The value of a header that may be sent once.
fn header<'a>(request: &'a Request, name: &'static str) -> Result<Option<&'a str>, Refusal> {
    let mut found = request.headers().iter().filter(|header| header.field.equiv(name));
    let first = found.next().map(|header| header.value.as_str());
    if found.next().is_some() { Err(Refusal::new(403, format!("{name} was sent twice"))) } else { Ok(first) }
}

fn answer<S: Store>(request: &mut Request, door: &Door, desk: &Desk<S>) -> Result<Answer, Refusal> {
    let own = format!("http://{}", door.address);
    // A website can point its own name at this computer. Then the host is that name.
    if header(request, "Host")? != Some(&door.address) {
        return Err(Refusal::new(403, format!("this app answers only at {own}")));
    }
    let post = match request.method() {
        Method::Get => false,
        Method::Post => true,
        _ => return Err(Refusal::new(405, "this app reads and writes with GET and POST only")),
    };
    let url = request.url().to_owned();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    if !post {
        match path {
            "/app.css" => return Ok(Answer::new("text/css; charset=utf-8", OWN, STYLE)),
            "/app.js" => return Ok(Answer::new("text/javascript; charset=utf-8", OWN, SCRIPT)),
            "/icon.svg" => return Ok(Answer::new(files::SVG, OWN, ICON)),
            "/" => return Ok(Answer::new(HTML, OWN, PAGE)),
            _ if path.strip_prefix("/w/").is_some_and(|key| Key::parse(key).is_ok()) => {
                return Ok(Answer::new(HTML, OWN, PAGE));
            }
            _ => {}
        }
    }

    let elsewhere = || Refusal::new(403, "this request came from another website");
    if header(request, "Origin")?.map_or(post, |origin| origin != own) {
        return Err(elsewhere());
    }
    if header(request, "Sec-Fetch-Site")?.is_some_and(|site| site != "same-origin") {
        return Err(elsewhere());
    }
    if let Some(ticket) = path.strip_prefix("/frame/").filter(|_| !post) {
        let closed = || Refusal::new(404, "this page is closed: open the work again");
        let (key, version) = desk.framed(ticket).ok_or_else(closed)?;
        return block_on(frame(desk, &key, version));
    }
    let secret = header(request, "Authorization")?.and_then(|value| value.strip_prefix("Bearer "));
    if !secret.is_some_and(|secret| same(secret, &door.secret)) {
        return Err(Refusal::new(
            401,
            "open the link that `factkeep review` printed. Each start has a new one",
        ));
    }

    if post {
        if header(request, "Content-Type")? != Some(JSON) {
            return Err(Refusal::new(415, "send JSON"));
        }
        let mut body = Vec::new();
        let read = request.as_reader().take(MOST + 1).read_to_end(&mut body);
        read.map_err(|_| Refusal::new(400, "the request ended early"))?;
        if body.len() as u64 > MOST {
            return Err(Refusal::new(413, "this is too long to save"));
        }
        let done = match path {
            "/api/comment" => block_on(desk.say(parse(&body)?)),
            "/api/decide" => block_on(desk.decide(parse(&body)?)),
            "/api/settle" => block_on(desk.settle(parse(&body)?)),
            "/api/frame" => {
                let Shown { key, version } = parse(&body)?;
                block_on(frame(desk, &key, version))?;
                let ticket =
                    desk.ticket(key, version).map_err(|error| Refusal::new(500, error.to_string()))?;
                Ok(json!({"frame": format!("/frame/{ticket}")}))
            }
            _ => Err(nothing()),
        };
        return done.map(|value| Answer::json(&value));
    }
    let key = || {
        let key = field(query, "key").ok_or_else(|| Refusal::new(400, "the address has no key"))?;
        Key::parse(&key).map_err(|error| Refusal::new(400, error.to_string()))
    };
    let version = |name| match field(query, name).map(|text| text.parse()) {
        None => Ok(None),
        Some(Ok(version)) => Ok(Some(Version(version))),
        Some(Err(_)) => Err(Refusal::new(400, format!("`{name}` is not a version number"))),
    };
    match path {
        "/api/home" => Ok(Answer::json(&block_on(desk.home())?)),
        "/api/work" => {
            Ok(Answer::json(&block_on(desk.work(&key()?, version("version")?, version("since")?))?))
        }
        "/api/pulse" => {
            let mark = match field(query, "key") {
                Some(_) => block_on(desk.mark(&key()?))?,
                None => block_on(desk.pulse())?,
            };
            Ok(Answer::json(&json!({"mark": mark})))
        }
        "/api/content" => block_on(content(desk, &key()?, version("version")?)),
        _ => Err(nothing()),
    }
}

#[derive(serde::Deserialize)]
struct Shown {
    key: Key,
    version: Version,
}

fn nothing() -> Refusal {
    Refusal::new(404, "there is nothing at this address")
}

fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T, Refusal> {
    serde_json::from_slice(body)
        .map_err(|error| Refusal::new(400, format!("this request cannot be read: {error}")))
}

/// Compares in the same time wherever the texts differ, so that timing tells nothing.
fn same(one: &str, two: &str) -> bool {
    let differs = one.bytes().zip(two.bytes()).fold(0, |differs, (one, two)| differs | (one ^ two));
    one.len() == two.len() && std::hint::black_box(differs) == 0
}

/// One field of an address. Every value the app uses is a key or a number, so only `/` is ever escaped.
fn field(query: &str, name: &str) -> Option<String> {
    let pairs = query.split('&').filter_map(|pair| pair.split_once('='));
    pairs.clone().find(|(found, _)| *found == name).map(|(_, value)| value.replace("%2F", "/"))
}

/// An agent-made page or drawing, with the rules that close it in.
async fn frame<S: Store>(desk: &Desk<S>, key: &Key, version: Version) -> Result<Answer, Refusal> {
    let reviewed = desk.one(key).await?;
    let record = at_version(&reviewed.versions, version)?;
    match read(&record.fact).map_err(|problem| Refusal::new(400, problem))?.body {
        Body::Html(html) => Ok(Answer::new(HTML, CLOSED, html + POINTER)),
        Body::File(file) if file.media == files::SVG => {
            Ok(Answer::new(files::SVG, CLOSED, files::read(&file, desk.files.as_deref())?))
        }
        _ => Err(Refusal::new(400, "this is not a page")),
    }
}

/// What a work holds, to save. A browser never shows it, except for the four kinds of image.
async fn content<S: Store>(desk: &Desk<S>, key: &Key, version: Option<Version>) -> Result<Answer, Refusal> {
    let reviewed = desk.one(key).await?;
    let newest = reviewed.versions[reviewed.versions.len() - 1].version;
    let record = at_version(&reviewed.versions, version.unwrap_or(newest))?;
    let (media, body) = match read(&record.fact).map_err(|problem| Refusal::new(400, problem))?.body {
        Body::Markdown(text) | Body::Html(text) => (files::PLAIN, text.into_bytes()),
        Body::Table(table) => (files::PLAIN, json!(table).to_string().into_bytes()),
        Body::Json(value) => (files::PLAIN, value.to_string().into_bytes()),
        Body::File(file) => (files::media(&file), files::read(&file, desk.files.as_deref())?),
    };
    Ok(Answer { download: true, ..Answer::new(media, CLOSED, body) })
}
