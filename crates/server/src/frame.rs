//! Frames of HTML pages and views: one ticket for one version, scripts only when trusted, and the bridge its scripts call.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use axum::body::Body as HttpBody;
use axum::extract::{Path as AxumPath, RawQuery, State};
use axum::http::header::{
    ACCESS_CONTROL_ALLOW_ORIGIN, CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE, HeaderName,
    REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use factkeep_app::from_toml;
use factkeep_contract::{Artifact, At, Body, Key, Look, Record, Store, Version, ViewFile, view_name};
use factkeep_review::{Answer, Desk, FrameSource, closed_frame, field, frame_source, open_frame};
use factkeep_team::Error as TeamError;
use factkeep_team::shapes::{ScriptTrustAsk, ViewReadShown, Who};
use pollster::block_on;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::Server;
use crate::caller::Caller;
use crate::refused::Refused;
use crate::workspace::{Guarded, Workspace};

/// How many open frames are remembered. The oldest is forgotten first.
const MOST_OPEN: usize = 1_000;

/// The beginning of the name of the client that runs inside a trusted frame, if the app brought one. `built_named` matches
/// it against `frame-client.js` and `frame-client-<hash>.js`.
const CLIENT: &str = "frame-client";

/// What a page asks for when it opens a frame.
#[derive(Debug, Deserialize)]
pub(crate) struct OpenAsk {
    pub key: Key,
    pub version: Version,
    #[serde(default)]
    pub path: Option<String>,
    /// Whether this is a view of a past day.
    #[serde(default)]
    pub past: bool,
    /// The same, as an old address named it.
    #[serde(default)]
    pub as_of: Option<Value>,
    /// The same, for a public view.
    #[serde(default)]
    pub public_by: Option<Value>,
}

/// One open frame: the exact version, the reader whose rights its bridge has, and whether it is a past view.
#[derive(Clone)]
struct Open {
    workspace: Arc<Workspace>,
    workspace_name: String,
    who: Who,
    /// The key of whoever opened the frame. Every bridge read and file load asks again whether it is still good.
    reader: String,
    key: Key,
    version: Version,
    path: Option<String>,
    past: bool,
}

/// Every frame that is open in this server, by the secret in its address.
#[derive(Default)]
pub(crate) struct Bridges {
    open: Mutex<VecDeque<(String, Open)>>,
}

impl Bridges {
    fn remember(&self, ticket: String, open: Open) {
        let mut all = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        if all.len() >= MOST_OPEN {
            all.pop_front();
        }
        all.push_back((ticket, open));
    }

    fn lookup(&self, ticket: &str) -> Option<Open> {
        let all = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        all.iter().find(|(one, _)| one == ticket).map(|(_, open)| open.clone())
    }
}

/// What the version says of itself for a frame.
struct Meta {
    /// The HTML file in the view, or the file path that was asked for.
    document_path: Option<String>,
    may_reach: Vec<String>,
}

fn closed() -> Refused {
    Refused::not_found("this frame is closed: open the page again")
}

/// The record of one exact version, if it is there and this caller may see it.
fn record_of(caller: &Caller, key: &Key, version: Version) -> Result<Record, Refused> {
    caller.must_see(key)?;
    let histories = caller.store().read_history(std::slice::from_ref(key), At::Latest)?;
    let versions = histories.into_iter().next().unwrap_or_default();
    versions
        .into_iter()
        .find(|record| record.version == version)
        .filter(|record| !Artifact::is_trashed(&record.fact))
        .ok_or_else(|| Refused::not_found("there is no such version of this page"))
}

/// The document path and the addresses of one version.
fn meta_of(caller: &Caller, key: &Key, version: Version, requested: Option<&str>) -> Result<Meta, Refused> {
    let record = record_of(caller, key, version)?;
    let artifact = Artifact::read(&record.fact)
        .and_then(Result::ok)
        .ok_or_else(|| Refused::invalid("this is not a page"))?;
    let is_view = view_name(key).is_some();
    let mut may_reach = Vec::new();
    let mut html_files = Vec::new();
    if let Body::Folder(files) = &artifact.body
        && let Some(file) = files.get("view.toml")
    {
        let bytes = caller
            .workspace
            .files
            .small(&file.sha256)
            .map_err(|problem| Refused::invalid(format!("view.toml cannot be read: {problem}")))?;
        let text = String::from_utf8(bytes).map_err(|_| Refused::invalid("view.toml is not UTF-8 text"))?;
        let view: ViewFile = from_toml(&text).map_err(|problem| Refused::invalid(problem))?;
        may_reach = view.may_reach;
        html_files = view
            .show
            .iter()
            .filter(|show| show.look == Look::Html)
            .filter_map(|show| show.file.clone())
            .collect();
    }
    let document_path = if is_view {
        if html_files.is_empty() {
            return Err(Refused::invalid("this view has no html look"));
        }
        match requested {
            Some(path) if !html_files.iter().any(|one| one == path) => {
                return Err(Refused::invalid("this view has no html look with that file"));
            }
            Some(path) => Some(path.to_owned()),
            None => html_files.into_iter().next(),
        }
    } else {
        requested.map(str::to_owned)
    };
    Ok(Meta { document_path, may_reach })
}

/// Puts a tag at the beginning of a page's head, or before the page if it has no head.
fn inject_head(html: &str, tag: &str) -> String {
    let lower = html.to_ascii_lowercase();
    if let Some(at) = lower.find("<head")
        && let Some(end) = lower[at..].find('>')
    {
        let at = at + end + 1;
        let mut out = String::with_capacity(html.len() + tag.len());
        out.push_str(&html[..at]);
        out.push_str(tag);
        out.push_str(&html[at..]);
        return out;
    }
    if let Some(at) = lower.find("<html")
        && let Some(end) = lower[at..].find('>')
    {
        let at = at + end + 1;
        let mut out = String::with_capacity(html.len() + tag.len());
        out.push_str(&html[..at]);
        out.push_str("<head>");
        out.push_str(tag);
        out.push_str("</head>");
        out.push_str(&html[at..]);
        return out;
    }
    format!("{tag}{html}")
}

/// The answer of one version's frame, with scripts open only for a trusted version.
fn rendered(source: FrameSource, runs: bool, meta: &Meta, ticket: Option<&str>) -> Answer {
    if !runs {
        return closed_frame(source);
    }
    match source {
        FrameSource::Page(mut html) => {
            if let Some(ticket) = ticket.filter(|_| meta.document_path.is_some()) {
                let base = format!("<base href=\"/frame/{ticket}/file/\">");
                html = inject_head(&html, &base);
            }
            if let Some(client) = factkeep_review::built_named(CLIENT) {
                html = inject_head(&html, &format!("<script src=\"/built/{client}\"></script>"));
            }
            let with_base = ticket.is_some() && meta.document_path.is_some();
            open_frame(FrameSource::Page(html), &meta.may_reach, with_base)
        }
        FrameSource::Drawing(html) => closed_frame(FrameSource::Drawing(html)),
    }
}

/// Opens one version's frame: checks it is a page, remembers who looks and where it stands, and gives its address.
pub(crate) fn open(
    server: &Server,
    caller: &Caller,
    desk: &Desk<Guarded>,
    ask: OpenAsk,
) -> Result<Answer, Refused> {
    let past = ask.past || ask.as_of.is_some() || ask.public_by.is_some();
    let meta = meta_of(caller, &ask.key, ask.version, ask.path.as_deref())?;
    block_on(frame_source(desk, &ask.key, ask.version, meta.document_path.as_deref()))?;
    let ticket = desk.frame_ticket(ask.key.clone(), ask.version, meta.document_path.clone())?;
    server.bridges.remember(
        ticket.clone(),
        Open {
            workspace: Arc::clone(&caller.workspace),
            workspace_name: caller.key.workspace.clone(),
            who: caller.who.clone(),
            reader: caller.key.id.clone(),
            key: ask.key,
            version: ask.version,
            path: meta.document_path,
            past,
        },
    );
    Ok(Answer::json(&json!({"frame": format!("/frame/{ticket}")})))
}

/// The page of a frame, for one person who is signed in to its space. Its policy follows the trust of whoever looks.
pub(crate) fn document(
    server: &Server,
    caller: &Caller,
    desk: &Desk<Guarded>,
    path: &str,
) -> Result<Answer, Refused> {
    let ticket = path
        .strip_prefix("/frame/")
        .filter(|ticket| !ticket.is_empty() && !ticket.contains('/'))
        .ok_or_else(closed)?;
    let opened = server.bridges.lookup(ticket).ok_or_else(closed)?;
    if opened.workspace_name != caller.key.workspace {
        return Err(closed());
    }
    let source = block_on(frame_source(desk, &opened.key, opened.version, opened.path.as_deref()))?;
    let meta = meta_of(caller, &opened.key, opened.version, opened.path.as_deref())?;
    let ask = ScriptTrustAsk { key: opened.key.clone(), version: Some(opened.version), as_of: opened.past };
    let off = server.scripts_off(&caller.key.workspace);
    let state = block_on(caller.workspace.team.script_trust(&caller.who, &ask, off))?;
    Ok(rendered(source, state.runs, &meta, Some(ticket)))
}

/// Refuses when the login that opened this frame has ended, or when its agent is out, and gives who looks now.
async fn opener(server: &Arc<Server>, opened: &Open) -> Result<Who, Refused> {
    let Some(line) = server
        .still_good(opened.reader.clone())
        .await?
        .filter(|line| line.workspace == opened.workspace_name && line.name == opened.who.name)
    else {
        return Err(Refused::new(
            StatusCode::FORBIDDEN,
            "stopped",
            "the login that opened this frame has ended: open the page again",
        ));
    };
    let workspace = Arc::clone(&opened.workspace);
    let name = line.name.clone();
    let out = server.blocking(move |_| Ok(block_on(workspace.team.reads_nothing(&name))?)).await?;
    if out {
        return Err(TeamError::Out(line.name).into());
    }
    let mut who = opened.who.clone();
    who.role = line.role;
    Ok(who)
}

/// Refuses unless the login behind the ticket is still good and the version is still trusted for that reader.
/// Gives who looks now, with the role the key has now.
async fn trusted(server: &Arc<Server>, opened: &Open) -> Result<Who, Refused> {
    let who = opener(server, opened).await?;
    let workspace = Arc::clone(&opened.workspace);
    let for_trust = who.clone();
    let key = opened.key.clone();
    let version = opened.version;
    let past = opened.past;
    let off = server.scripts_off(&opened.workspace_name);
    server
        .blocking(move |_| {
            let ask = ScriptTrustAsk { key, version: Some(version), as_of: past };
            let state = block_on(workspace.team.script_trust(&for_trust, &ask, off))?;
            if state.runs {
                Ok(())
            } else {
                Err(Refused::new(
                    StatusCode::FORBIDDEN,
                    "stopped",
                    "these scripts are not trusted for this version now: reload the page",
                ))
            }
        })
        .await?;
    Ok(who)
}

/// One named read through a frame's bridge, with the rights of whoever opened the frame.
async fn read_one(
    server: &Arc<Server>,
    opened: &Open,
    who: &Who,
    name: String,
) -> Result<ViewReadShown, Refused> {
    let workspace = Arc::clone(&opened.workspace);
    let who = who.clone();
    let key = opened.key.clone();
    let version = opened.version;
    server
        .blocking(move |_| match block_on(workspace.team.view_read(&who, &key, version, &name, None)) {
            Ok(read) => Ok(read),
            Err(TeamError::NotFound(_)) => {
                Err(Refused::not_found("there is no read with that name in this view"))
            }
            Err(error) => Err(Refused::from(error)),
        })
        .await
}

/// The JSON of a read, with a token that changes when the rows do.
fn with_token(read: &ViewReadShown) -> Result<(Value, String), Refused> {
    let value = serde_json::to_value(read).map_err(|error| Refused::broken(&error.to_string()))?;
    let bytes = serde_json::to_vec(&value).map_err(|error| Refused::broken(&error.to_string()))?;
    let token = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let mut object = value.as_object().cloned().unwrap_or_default();
    object.insert("token".into(), json!(token));
    Ok((Value::Object(object), token))
}

fn frame_json(value: &Value) -> Response {
    let mut response = Response::new(HttpBody::from(value.to_string()));
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    headers.insert(
        HeaderName::from_static("cross-origin-resource-policy"),
        HeaderValue::from_static("cross-origin"),
    );
    response
}

fn cors(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    headers.insert(
        HeaderName::from_static("cross-origin-resource-policy"),
        HeaderValue::from_static("cross-origin"),
    );
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// Reads one named read of a frame's view, without a login. The ticket is the only secret.
pub(crate) async fn bridge_read(
    State(server): State<Arc<Server>>,
    AxumPath(ticket): AxumPath<String>,
    RawQuery(query): RawQuery,
) -> Response {
    let query = query.unwrap_or_default();
    let result = async {
        let opened = server.bridges.lookup(&ticket).ok_or_else(closed)?;
        let who = trusted(&server, &opened).await?;
        let name = field(&query, "name")
            .filter(|name| !name.is_empty())
            .ok_or_else(|| Refused::invalid("say which read: `name` is missing"))?;
        let read = read_one(&server, &opened, &who, name).await?;
        let (value, _) = with_token(&read)?;
        Ok::<_, Refused>(value)
    }
    .await;
    match result {
        Ok(value) => frame_json(&value),
        Err(refused) => cors(refused.into_response()),
    }
}

/// Says whether the rows of a named read changed since the token that the client has.
pub(crate) async fn bridge_on(
    State(server): State<Arc<Server>>,
    AxumPath(ticket): AxumPath<String>,
    RawQuery(query): RawQuery,
) -> Response {
    let query = query.unwrap_or_default();
    let result = async {
        let opened = server.bridges.lookup(&ticket).ok_or_else(closed)?;
        let who = trusted(&server, &opened).await?;
        let name = field(&query, "name")
            .filter(|name| !name.is_empty())
            .ok_or_else(|| Refused::invalid("say which read: `name` is missing"))?;
        let read = read_one(&server, &opened, &who, name.clone()).await?;
        let (_, token) = with_token(&read)?;
        let after = field(&query, "token").or_else(|| field(&query, "after"));
        let changed = after.as_deref() != Some(token.as_str());
        Ok::<_, Refused>(json!({"name": name, "token": token, "changed": changed}))
    }
    .await;
    match result {
        Ok(value) => frame_json(&value),
        Err(refused) => cors(refused.into_response()),
    }
}

/// Whether a path of a file of a version is plain and relative.
fn safe_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains('\0')
        && path.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
}

/// The type of a file served to a frame, by its ending.
fn media(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, ending)| ending.to_ascii_lowercase()).as_deref() {
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        Some("wasm") => "application/wasm",
        _ => "application/octet-stream",
    }
}

/// Serves a file of the trusted version to its frame, without a login. The ticket is the only secret.
pub(crate) async fn frame_file(State(server): State<Arc<Server>>, uri: Uri) -> Response {
    let result = async {
        let rest = uri.path().strip_prefix("/frame/").ok_or_else(closed)?;
        let (ticket, path) = rest.split_once("/file/").ok_or_else(closed)?;
        let path = path.to_owned();
        if !safe_path(&path) {
            return Err(Refused::not_found("this version has no such file"));
        }
        let lowered = path.to_ascii_lowercase();
        if lowered.ends_with(".html") || lowered.ends_with(".htm") {
            return Err(Refused::not_found("open the frame at its own address"));
        }
        let opened = server.bridges.lookup(ticket).ok_or_else(closed)?;
        trusted(&server, &opened).await?;
        let workspace = Arc::clone(&opened.workspace);
        let key = opened.key.clone();
        let version = opened.version;
        let content = server
            .blocking(move |_| {
                let histories = block_on(workspace.store.history(std::slice::from_ref(&key), At::Latest))?;
                let versions = histories.into_iter().next().unwrap_or_default();
                let record = versions
                    .iter()
                    .find(|record| record.version == version)
                    .ok_or_else(|| Refused::not_found("this version is gone"))?;
                let artifact = Artifact::read(&record.fact)
                    .and_then(Result::ok)
                    .ok_or_else(|| Refused::not_found("this version has no files"))?;
                let Body::Folder(files) = artifact.body else {
                    return Err(Refused::not_found("this version has no files"));
                };
                let file =
                    files.get(&path).ok_or_else(|| Refused::not_found("this version has no such file"))?;
                let bytes =
                    workspace.files.whole(&file.sha256).map_err(|problem| Refused::not_found(problem))?;
                Ok((bytes, media(&path)))
            })
            .await?;
        Ok::<_, Refused>(content)
    }
    .await;
    match result {
        Ok((bytes, media)) => {
            let mut response = Response::new(HttpBody::from(bytes));
            let headers = response.headers_mut();
            headers.insert(CONTENT_TYPE, HeaderValue::from_static(media));
            headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
            headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
            headers.insert(REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
            headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
            headers.insert(
                HeaderName::from_static("cross-origin-resource-policy"),
                HeaderValue::from_static("cross-origin"),
            );
            headers.insert(CONTENT_SECURITY_POLICY, HeaderValue::from_static("sandbox; default-src 'none'"));
            response
        }
        Err(refused) => cors(refused.into_response()),
    }
}
