//! What the page asks for and what it gets, whoever carries the requests.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use factkeep_contract::{Body, Key, Store, Value, Version};
use serde::de::DeserializeOwned;
use serde_json::json;

use crate::desk::{Bad, Desk, Framed, Refusal};
use crate::files;
use crate::folder::alone;
use crate::view::{TOO_LARGE, at_version, read};

const STYLE: &str = include_str!("../page/app.css");
const SCRIPT: &str = include_str!("../page/app.js");
const ICON: &str = include_str!("../page/icon.svg");
/// The empty page in which the app shows a PDF. It holds nothing of a space, so it is the same for everybody.
const PDF: &str = include_str!("../page/pdf.html");

pub const JSON: &str = "application/json";
const HTML: &str = "text/html; charset=utf-8";
/// The app's own page. It runs only its own script, makes no markup from text and talks only to itself.
const OWN: &str = "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; img-src 'self' blob:; \
                   frame-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; \
                   require-trusted-types-for 'script'; trusted-types 'none'";
/// A page an agent made: no scripts, forms, network, storage or way out. Its own styles and images are allowed.
const CLOSED: &str = "sandbox; default-src 'none'; style-src 'unsafe-inline'; img-src data:; font-src data:; \
                      base-uri 'none'; form-action 'none'; frame-ancestors 'self'";
/// Reads a PDF of a stranger. It runs only its own first lines and what the app hands in. It belongs to no address, so it
/// has no login, and it can ask nobody for anything. It may run WebAssembly, which unpacks pictures of scans. The sum is that of the script in `pdf.html`.
const READER: &str = "sandbox allow-scripts; default-src 'none'; \
                      script-src 'sha256-kWzOyr2Zwpx/pwisBJ7WYAvhzCU7JBVrqscmEIy9jF8=' 'wasm-unsafe-eval' blob:; worker-src data:; \
                      style-src 'unsafe-inline'; img-src blob:; base-uri 'none'; form-action 'none'; \
                      frame-ancestors 'self'";
/// Shows where a citation is, when the frame's address names it. It comes last so that it cannot change how the
/// page itself is read.
const POINTER: &str =
    "\n<style>:target{outline:3px solid #2f6fde!important;outline-offset:3px!important}</style>";

/// A request for data. The page itself, and who may ask, are up to whoever carries the requests.
#[derive(Clone, Copy, Debug)]
pub struct Asked<'a> {
    /// Whether it may change something.
    pub post: bool,
    /// Such as `/api/home` or `/frame/` and a ticket.
    pub path: &'a str,
    /// What stands after the `?`, or nothing.
    pub query: &'a str,
    /// The JSON of a `POST`.
    pub body: &'a [u8],
}

/// What to send back. Send every header of [`Answer::headers`]: they keep what an agent wrote from acting.
#[derive(Debug)]
pub struct Answer {
    /// The status of HTTP.
    pub status: u16,
    /// The bytes.
    pub body: Vec<u8>,
    /// The address that has the bytes, if they are too many to send from here. The status is then 303.
    pub location: Option<String>,
    media: &'static str,
    policy: String,
    download: bool,
    /// Its name says what is in it, so a browser never has to ask again.
    kept: bool,
    packed: bool,
}

impl Answer {
    pub(crate) fn new(media: &'static str, policy: impl Into<String>, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status: 200,
            body: body.into(),
            location: None,
            media,
            policy: policy.into(),
            download: false,
            kept: false,
            packed: false,
        }
    }

    /// The page of an app. It must hold no text that anyone else wrote.
    pub fn page(html: impl Into<Vec<u8>>) -> Self {
        Self::new(HTML, OWN, html)
    }

    /// A script of an app.
    pub fn script(text: impl Into<Vec<u8>>) -> Self {
        Self::new("text/javascript; charset=utf-8", OWN, text)
    }

    /// The style of an app.
    pub fn style(text: impl Into<Vec<u8>>) -> Self {
        Self::new("text/css; charset=utf-8", OWN, text)
    }

    /// An icon of an app.
    pub(crate) fn sign(svg: impl Into<Vec<u8>>) -> Self {
        Self::new(files::SVG, OWN, svg)
    }

    /// A picture of an app, such as a capture in the tour. Its name never changes, so a browser asks again after a new capture.
    pub(crate) fn picture(bytes: impl Into<Vec<u8>>) -> Self {
        Self::new("image/webp", OWN, bytes)
    }

    /// Bytes that a part of the app reads.
    pub(crate) fn part_of_reader(bytes: impl Into<Vec<u8>>) -> Self {
        Self::new("application/octet-stream", OWN, bytes)
    }

    /// Plain words of an app.
    pub(crate) fn text(words: impl Into<Vec<u8>>) -> Self {
        Self::new("text/plain; charset=utf-8", OWN, words)
    }

    /// What every page needs: its script, its style and its icon.
    pub fn part(path: &str) -> Option<Self> {
        match path {
            "/app.css" => Some(Self::style(STYLE)),
            "/app.js" => Some(Self::script(SCRIPT)),
            "/icon.svg" => Some(Self::sign(ICON)),
            "/pdf" => Some(Self::new(HTML, READER, PDF)),
            _ => None,
        }
    }

    /// A file whose name changes with its content.
    pub(crate) fn kept(self) -> Self {
        Self { kept: true, ..self }
    }

    /// The same, packed with gzip.
    pub(crate) fn packed(self, bytes: impl Into<Vec<u8>>) -> Self {
        Self { packed: true, body: bytes.into(), ..self }
    }

    /// Data for the page.
    pub fn json(value: &Value) -> Self {
        Self::new(JSON, OWN, value.to_string())
    }

    /// Every header but the length and the location.
    pub fn headers(&self) -> Vec<(&'static str, String)> {
        let mut headers = vec![
            ("Content-Type", self.media.to_owned()),
            ("Content-Security-Policy", self.policy.clone()),
            ("X-Content-Type-Options", "nosniff".to_owned()),
            ("Referrer-Policy", "no-referrer".to_owned()),
            // The page and all data are never on the disk of a computer that others use too.
            (
                "Cache-Control",
                if self.kept { "public, max-age=31536000, immutable" } else { "no-store" }.to_owned(),
            ),
            ("Cross-Origin-Opener-Policy", "same-origin".to_owned()),
            ("Cross-Origin-Resource-Policy", "same-origin".to_owned()),
            ("X-DNS-Prefetch-Control", "off".to_owned()),
        ];
        if self.packed {
            headers.push(("Content-Encoding", "gzip".to_owned()));
        }
        if self.download {
            headers.push(("Content-Disposition", "attachment".to_owned()));
        }
        headers
    }
}

impl From<Refusal> for Answer {
    fn from(Refusal { status, problem }: Refusal) -> Self {
        Self { status, ..Self::json(&json!({"problem": problem})) }
    }
}

impl<S: Store> Desk<S> {
    /// Makes an address for a frame of one version, and remembers it until the oldest is forgotten.
    pub fn frame_ticket(&self, key: Key, version: Version, path: Option<String>) -> Result<String, Refusal> {
        self.ticket((key, version, path)).map_err(|error| Refusal::new(500, error.to_string()))
    }

    /// What a version holds, to save. Without a version it is the newest.
    pub async fn saved(&self, key: &Key, version: Option<Version>, part: Saved) -> Result<Answer, Refusal> {
        content(self, key, version, part).await
    }

    /// Answers a request of the page.
    pub async fn answer(&self, asked: Asked<'_>) -> Answer {
        self.try_answer(asked).await.unwrap_or_else(Answer::from)
    }

    async fn try_answer(&self, Asked { post, path, query, body }: Asked<'_>) -> Result<Answer, Refusal> {
        let desk = self;
        if let Some(ticket) = path.strip_prefix("/frame/").filter(|_| !post) {
            let closed = || Refusal::new(404, "this page is closed: open the artifact again");
            let framed = desk.framed(ticket).ok_or_else(closed)?;
            return frame(desk, &framed).await;
        }
        if post {
            let done = match path {
                "/api/comment" => desk.say(parse(body)?).await,
                "/api/decide" => desk.decide(parse(body)?).await,
                "/api/settle" => desk.settle(parse(body)?).await,
                "/api/frame" => {
                    let Shown { key, version, path } = parse(body)?;
                    let framed = (key, version, path);
                    frame(desk, &framed).await?;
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
            "/api/home" => Ok(Answer::json(&json!(desk.home().await?))),
            "/api/artifact" => Ok(Answer::json(&json!(
                desk.artifact(&key()?, version("version")?, version("since")?).await?
            ))),
            "/api/pulse" => {
                let mark = match field(query, "key") {
                    Some(_) => desk.mark(&key()?).await?,
                    None => desk.pulse().await?,
                };
                Ok(Answer::json(&json!({"mark": mark})))
            }
            "/api/content" => {
                let part = match (field(query, "all"), field(query, "path")) {
                    (Some(_), _) => Saved::All,
                    (None, Some(path)) => Saved::File(path),
                    (None, None) => Saved::Body,
                };
                content(desk, &key()?, version("version")?, part).await
            }
            "/api/file" => {
                let missing = |name| move || Refusal::new(400, format!("the address has no {name}"));
                let (path, seen) = (field(query, "path").ok_or_else(missing("path"))?, version("version")?);
                let seen = seen.ok_or_else(missing("version"))?;
                Ok(Answer::json(&json!(desk.file(&key()?, seen, version("since")?, &path).await?)))
            }
            _ => Err(nothing()),
        }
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

pub fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T, Refusal> {
    serde_json::from_slice(body)
        .map_err(|error| Refusal::new(400, format!("this request cannot be read: {error}")))
}

/// One field of an address, as a browser writes it. A value that is not text counts as missing.
pub fn field(query: &str, name: &str) -> Option<String> {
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

/// What a frame shows: a page in HTML, or a drawing wrapped so that it cannot run.
#[derive(Debug)]
pub enum FrameSource {
    /// A page in HTML, as it was written.
    Page(String),
    /// An image wrapped in a closed page, so nothing of it can run.
    Drawing(String),
}

/// The policy of a frame. Untrusted pages are closed. A trusted page runs scripts, but never has the origin of the app.
/// `with_base` is for a trusted view whose document carries the server's `<base>` for its own files: that base is
/// this same server, and nothing else passes. Every other frame keeps `base-uri 'none'`.
#[must_use]
pub fn frame_policy(trusted: bool, may_reach: &[String], with_base: bool) -> String {
    if !trusted {
        return CLOSED.to_owned();
    }
    let sources: Vec<String> = may_reach
        .iter()
        .map(|address| if address == "anywhere" { "*".to_owned() } else { address.clone() })
        .collect();
    let reach = sources.join(" ");
    let with = |base: &str| if reach.is_empty() { base.to_owned() } else { format!("{base} {reach}") };
    let connect = if reach.is_empty() { "'self'".to_owned() } else { format!("'self' {reach}") };
    let base = if with_base { "'self'" } else { "'none'" };
    format!(
        "sandbox allow-scripts; default-src 'none'; script-src {}; style-src {}; img-src {}; font-src {}; \
         media-src {}; connect-src {connect}; worker-src 'none'; object-src 'none'; frame-src 'none'; \
         base-uri {base}; form-action 'none'; frame-ancestors 'self'",
        with("'self' 'unsafe-inline'"),
        with("'self' 'unsafe-inline'"),
        with("'self' data: blob:"),
        with("'self' data:"),
        with("'self'"),
    )
}

/// What one exact version shows in a frame, before trust is decided.
pub async fn frame_source<S: Store>(
    desk: &Desk<S>,
    key: &Key,
    version: Version,
    path: Option<&str>,
) -> Result<FrameSource, Refusal> {
    let reviewed = desk.one(key, &mut Bad::new()).await?;
    let record = at_version(&reviewed.versions, version)?;
    let body = match path {
        Some(path) => Body::File(alone(record, path)?),
        None => read(&record.fact).map_err(|problem| Refusal::new(400, problem))?.body,
    };
    match body {
        Body::File(file) if file.media == "text/html" => {
            let bytes = desk.room.files.read(&file)?;
            let html = String::from_utf8(bytes).map_err(|_| Refusal::new(400, "this page is not text"))?;
            Ok(FrameSource::Page(html))
        }
        Body::Html(html) => Ok(FrameSource::Page(html)),
        // Inside an image nothing can load or run, whatever the drawing holds.
        Body::File(file) if file.media == files::SVG => {
            let bytes = STANDARD.encode(desk.room.files.read(&file)?);
            let image = format!(
                "<!doctype html><img src=\"data:{};base64,{bytes}\" alt=\"\" style=\"max-width:100%\">",
                files::SVG
            );
            Ok(FrameSource::Drawing(image))
        }
        _ => Err(Refusal::new(400, "this is not a page")),
    }
}

/// A frame whose scripts are off.
#[must_use]
pub fn closed_frame(source: FrameSource) -> Answer {
    match source {
        FrameSource::Page(html) => Answer::new(HTML, CLOSED, without_links(html) + POINTER),
        FrameSource::Drawing(html) => Answer::new(HTML, CLOSED, html),
    }
}

/// A trusted frame: scripts may run, and only the addresses in `may_reach` may be reached. `with_base` allows the
/// server's own `<base>` in a trusted view; see [`frame_policy`].
#[must_use]
pub fn open_frame(source: FrameSource, may_reach: &[String], with_base: bool) -> Answer {
    match source {
        FrameSource::Page(html) => Answer::new(HTML, frame_policy(true, may_reach, with_base), html),
        FrameSource::Drawing(html) => Answer::new(HTML, CLOSED, html),
    }
}

/// An agent-made page or drawing, with the rules that close it in.
async fn frame<S: Store>(desk: &Desk<S>, (key, version, path): &Framed) -> Result<Answer, Refusal> {
    let source = frame_source(desk, key, *version, path.as_deref()).await?;
    Ok(closed_frame(source))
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
#[derive(Debug)]
pub enum Saved {
    /// The whole fact, just as it is stored.
    All,
    /// What the artifact holds.
    Body,
    /// One file of a folder, by its path.
    File(String),
}

/// What an artifact holds, to save. A browser never shows it, except for the four kinds of image.
async fn content<S: Store>(
    desk: &Desk<S>,
    key: &Key,
    version: Option<Version>,
    part: Saved,
) -> Result<Answer, Refusal> {
    let reviewed = desk.one(key, &mut Bad::new()).await?;
    let newest = reviewed.versions[reviewed.versions.len() - 1].version;
    let record = at_version(&reviewed.versions, version.unwrap_or(newest))?;
    if matches!(part, Saved::All) {
        let whole =
            serde_json::to_vec_pretty(&record.fact).map_err(|error| Refusal::new(500, error.to_string()))?;
        return Ok(Answer { download: true, ..Answer::new(JSON, CLOSED, whole) });
    }
    let body = match part {
        Saved::File(path) => Body::File(alone(record, &path)?),
        _ => read(&record.fact).map_err(|problem| Refusal::new(400, problem))?.body,
    };
    let (media, body) = match body {
        Body::Markdown(text) | Body::Html(text) => (files::PLAIN, text.into_bytes()),
        Body::Table(table) => (files::PLAIN, json!(table).to_string().into_bytes()),
        Body::Json(value) => (files::PLAIN, value.to_string().into_bytes()),
        Body::Folder(files) => (files::PLAIN, json!(files).to_string().into_bytes()),
        Body::File(file) => {
            if let Some(location) =
                desk.room.files.elsewhere(&file).filter(|_| files::size(&file) > TOO_LARGE)
            {
                return Ok(Answer {
                    status: 303,
                    location: Some(location),
                    ..Answer::new(files::PLAIN, CLOSED, "")
                });
            }
            (files::media(&file), desk.room.files.read(&file)?)
        }
    };
    Ok(Answer { download: true, ..Answer::new(media, CLOSED, body) })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "this only runs in tests")]
mod tests {
    use sha2::{Digest, Sha256};

    use super::*;

    /// Scenario: file-views: PDF
    #[test]
    fn what_reads_a_pdf_has_no_login_and_reaches_nobody() {
        let answer = Answer::part("/pdf").unwrap();
        let page = String::from_utf8(answer.body.clone()).unwrap();
        let script = page.split_once("<script>").unwrap().1.split_once("</script>").unwrap().0;
        let sum = STANDARD.encode(Sha256::digest(script));
        assert!(READER.contains(&format!("'sha256-{sum}'")), "the script is now {sum}");
        let headers = answer.headers();
        let policy = headers.iter().find(|(name, _)| *name == "Content-Security-Policy").unwrap().1.as_str();
        assert_eq!(policy, READER);
        assert!(policy.starts_with("sandbox allow-scripts; default-src 'none';"), "{policy}");
        // With its own address it would have the login of the person. Any of the others leads out.
        for way in
            ["same-origin", "'self' ", "http", "connect-src", "allow-popups", "allow-top", "'unsafe-eval'"]
        {
            assert!(!policy.contains(way), "{way}: {policy}");
        }
        // No page of the app itself may run anything that it did not bring as a script.
        assert!(!OWN.contains("eval"), "{OWN}");
    }
}
