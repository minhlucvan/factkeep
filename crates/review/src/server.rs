//! Who may ask, and what may be sent.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use factkeep_contract::{Body, Key, Store, Value, Version};
use pollster::block_on;
use serde::de::DeserializeOwned;
use serde_json::json;

use crate::desk::{Bad, Desk, Framed, Refusal};
use crate::files;
use crate::folder::alone;
use crate::http::{Listener, Request, Response};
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

/// Answers requests until the listener is told to stop.
pub fn serve<S: Store>(listener: &Listener, door: &Door, desk: &Desk<S>) {
    let refuse = |status, problem: &str| response(Refusal::new(status, problem).into());
    listener.serve(
        |request| knows(request, door, desk),
        |request| response(answer(request, door, desk).unwrap_or_else(Answer::from)),
        refuse,
    );
}

fn response(answer: Answer) -> Response {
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
    Response { status: answer.status, headers, body: answer.body }
}

/// The value of a header that may be sent once.
fn header<'a>(request: &'a Request, wanted: &'static str) -> Result<Option<&'a str>, Refusal> {
    let mut found = request.headers.iter().filter(|(name, _)| name.eq_ignore_ascii_case(wanted));
    let first = found.next().map(|(_, value)| value.as_str());
    if found.next().is_some() {
        Err(Refusal::new(403, format!("{wanted} was sent twice")))
    } else {
        Ok(first)
    }
}

fn has_secret(request: &Request, door: &Door) -> Result<bool, Refusal> {
    let secret = header(request, "Authorization")?.and_then(|value| value.strip_prefix("Bearer "));
    Ok(secret.is_some_and(|secret| same(secret, &door.secret)))
}

/// Whether this comes from the page of the person. The address of an open frame is a secret too.
fn knows<S: Store>(request: &Request, door: &Door, desk: &Desk<S>) -> bool {
    has_secret(request, door).unwrap_or(false)
        || request.url.strip_prefix("/frame/").is_some_and(|ticket| desk.framed(ticket).is_some())
}

fn answer<S: Store>(request: &Request, door: &Door, desk: &Desk<S>) -> Result<Answer, Refusal> {
    let own = format!("http://{}", door.address);
    // A website can point its own name at this computer. Then the host is that name.
    if header(request, "Host")? != Some(&door.address) {
        return Err(Refusal::new(403, format!("this app answers only at {own}")));
    }
    let post = match request.method.as_str() {
        "GET" => false,
        "POST" => true,
        _ => return Err(Refusal::new(405, "this app reads and writes with GET and POST only")),
    };
    let (path, query) = request.url.split_once('?').unwrap_or((&request.url, ""));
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
        let closed = || Refusal::new(404, "this page is closed: open the artifact again");
        let framed = desk.framed(ticket).ok_or_else(closed)?;
        return block_on(frame(desk, &framed));
    }
    if !has_secret(request, door)? {
        return Err(Refusal::new(
            401,
            "open the link that `factkeep review` printed. Each start has a new one",
        ));
    }

    if post {
        if header(request, "Content-Type")? != Some(JSON) {
            return Err(Refusal::new(415, "send JSON"));
        }
        let body = &request.body;
        let done = match path {
            "/api/comment" => block_on(desk.say(parse(body)?)),
            "/api/decide" => block_on(desk.decide(parse(body)?)),
            "/api/settle" => block_on(desk.settle(parse(body)?)),
            "/api/frame" => {
                let Shown { key, version, path } = parse(body)?;
                let framed = (key, version, path);
                block_on(frame(desk, &framed))?;
                let ticket = desk.ticket(framed).map_err(|error| Refusal::new(500, error.to_string()))?;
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
        "/api/artifact" => {
            Ok(Answer::json(&block_on(desk.artifact(&key()?, version("version")?, version("since")?))?))
        }
        "/api/pulse" => {
            let mark = match field(query, "key") {
                Some(_) => block_on(desk.mark(&key()?))?,
                None => block_on(desk.pulse())?,
            };
            Ok(Answer::json(&json!({"mark": mark})))
        }
        "/api/content" => {
            let part = match (field(query, "all"), field(query, "path")) {
                (Some(_), _) => Part::All,
                (None, Some(path)) => Part::File(path),
                (None, None) => Part::Body,
            };
            block_on(content(desk, &key()?, version("version")?, part))
        }
        "/api/file" => {
            let missing = |name| move || Refusal::new(400, format!("the address has no {name}"));
            let (path, seen) = (field(query, "path").ok_or_else(missing("path"))?, version("version")?);
            let seen = seen.ok_or_else(missing("version"))?;
            Ok(Answer::json(&block_on(desk.file(&key()?, seen, version("since")?, &path))?))
        }
        _ => Err(nothing()),
    }
}

#[derive(serde::Deserialize)]
struct Shown {
    key: Key,
    version: Version,
    /// Of the file, if the artifact is a folder.
    #[serde(default)]
    path: Option<String>,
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

/// One field of an address, as a browser writes it. A value that is not text counts as missing.
fn field(query: &str, name: &str) -> Option<String> {
    let mut pairs = query.split('&').filter_map(|pair| pair.split_once('='));
    let (_, value) = pairs.find(|(found, _)| *found == name)?;
    let mut bytes = Vec::with_capacity(value.len());
    let mut rest = value.bytes();
    while let Some(byte) = rest.next() {
        bytes.push(match byte {
            b'+' => b' ',
            b'%' => {
                let mut digit = || char::from(rest.next()?).to_digit(16);
                u8::try_from(digit()? * 16 + digit()?).ok()?
            }
            other => other,
        });
    }
    String::from_utf8(bytes).ok()
}

/// An agent-made page or drawing, with the rules that close it in.
async fn frame<S: Store>(desk: &Desk<S>, (key, version, path): &Framed) -> Result<Answer, Refusal> {
    let reviewed = desk.one(key, &mut Bad::new()).await?;
    let record = at_version(&reviewed.versions, *version)?;
    let body = match path {
        Some(path) => Body::File(alone(record, path)?),
        None => read(&record.fact).map_err(|problem| Refusal::new(400, problem))?.body,
    };
    match body {
        Body::File(file) if path.is_some() && file.media == "text/html" => {
            let bytes = files::read(&file, desk.files.as_deref())?;
            let html = String::from_utf8(bytes).map_err(|_| Refusal::new(400, "this page is not text"))?;
            Ok(Answer::new(HTML, CLOSED, without_links(html) + POINTER))
        }
        Body::Html(html) => Ok(Answer::new(HTML, CLOSED, without_links(html) + POINTER)),
        // Inside an image nothing can load or run, whatever the drawing holds.
        Body::File(file) if file.media == files::SVG => {
            let bytes = STANDARD.encode(files::read(&file, desk.files.as_deref())?);
            let image = format!(
                "<!doctype html><img src=\"data:{};base64,{bytes}\" alt=\"\" style=\"max-width:100%\">",
                files::SVG
            );
            Ok(Answer::new(HTML, CLOSED, image))
        }
        _ => Err(Refusal::new(400, "this is not a page")),
    }
}

/// The policy already stops what a `link` tag could load. It does not stop a browser from connecting to another
/// computer early, which would tell its owner that the page was opened. So the tag gets a name that means nothing.
fn without_links(mut html: String) -> String {
    let small = html.to_ascii_lowercase();
    for (at, _) in small.rmatch_indices("<link") {
        html.insert_str(at + 1, "no-");
    }
    html
}

/// Which part of a fact to save.
enum Part {
    /// The whole fact, just as it is stored.
    All,
    /// What the artifact holds.
    Body,
    /// One file of a folder, by its path.
    File(String),
}

/// What an artifact holds, to save. A browser never shows it, except for the four kinds of image.
///
async fn content<S: Store>(
    desk: &Desk<S>,
    key: &Key,
    version: Option<Version>,
    part: Part,
) -> Result<Answer, Refusal> {
    let reviewed = desk.one(key, &mut Bad::new()).await?;
    let newest = reviewed.versions[reviewed.versions.len() - 1].version;
    let record = at_version(&reviewed.versions, version.unwrap_or(newest))?;
    if matches!(part, Part::All) {
        let whole =
            serde_json::to_vec_pretty(&record.fact).map_err(|error| Refusal::new(500, error.to_string()))?;
        return Ok(Answer { download: true, ..Answer::new(JSON, CLOSED, whole) });
    }
    let body = match part {
        Part::File(path) => Body::File(alone(record, &path)?),
        _ => read(&record.fact).map_err(|problem| Refusal::new(400, problem))?.body,
    };
    let (media, body) = match body {
        Body::Markdown(text) | Body::Html(text) => (files::PLAIN, text.into_bytes()),
        Body::Table(table) => (files::PLAIN, json!(table).to_string().into_bytes()),
        Body::Json(value) => (files::PLAIN, value.to_string().into_bytes()),
        Body::Folder(files) => (files::PLAIN, json!(files).to_string().into_bytes()),
        Body::File(file) => (files::media(&file), files::read(&file, desk.files.as_deref())?),
    };
    Ok(Answer { download: true, ..Answer::new(media, CLOSED, body) })
}

#[cfg(test)]
mod tests {
    use factkeep_store_memory::MemoryStore;

    use super::*;
    use crate::seal::Seal;

    /// Scenario: review-app: Programs do not take their answers
    #[test]
    fn only_the_secret_or_an_open_frame_is_known() {
        let folder = tempfile::tempdir().unwrap();
        let seal = Seal::open(&folder.path().join("seal"), "test".into()).unwrap();
        let store = MemoryStore::new(std::sync::Arc::new(crate::desk::now)).into();
        let desk = Desk {
            store,
            seal,
            by: "Mai".into(),
            utc_offset: 0,
            files: None,
            tickets: std::sync::Mutex::default(),
        };
        let door = Door { address: "127.0.0.1:1".into(), secret: "right".into() };
        let ticket = desk.ticket((Key::parse("page").unwrap(), Version(1), None)).unwrap();
        for (url, secret, expected) in [
            ("/api/home", Some("Bearer right"), true),
            ("/api/home", Some("Bearer wrong"), false),
            ("/app.js", None, false),
            (&*format!("/frame/{ticket}"), None, true),
            ("/frame/guessed", None, false),
        ] {
            let headers = secret.map(|secret| ("Authorization".to_owned(), secret.to_owned()));
            let headers = headers.into_iter().collect();
            let request = Request { method: "GET".into(), url: url.into(), headers, body: Vec::new() };
            assert_eq!(knows(&request, &door, &desk), expected, "{url}");
        }
    }
}
