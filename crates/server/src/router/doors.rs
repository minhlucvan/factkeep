//! The two doors of the router: Anthropic Messages and OpenAI Chat Completions.
//!
//! A door reads the profile token, resolves the route through the server, rewrites `model` to the model of the attempt
//! and passes the call on with the provider's key. Fallback happens only before a 2xx begins. Once an answer of a
//! provider has begun it goes to the client as it comes, and no other model is tried. Errors are shaped as the door's
//! own protocol shapes them, and never echo a key, a token or a prompt.

use std::convert::Infallible;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use axum::body::{Body, Bytes};
use axum::extract::{Request, State};
use axum::http::header::{AUTHORIZATION, CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::Response;
use factkeep_store_remote::Passed;
use hyper::body::Frame;
use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::upstream::{self, Outcome};
use super::usage::UsageReader;
use crate::Server;
use crate::access::{Attempt, Door, RoutePlan};
use crate::body;
use crate::caller::LogName;
use crate::refused::Refused;

/// How a profile token begins. A key to the server never opens a door.
const TOKEN_START: &str = "fkp_";
/// The most bytes that one call may hold: the same as the runner's proxy allows.
const MOST_BODY: usize = 20 * 1024 * 1024;
/// The most of a whole JSON answer that is held to find its count.
const MOST_ANSWER: usize = 64 * 1024 * 1024;
/// How many pieces of an answer may wait for the client before the provider is held.
const ROOM: usize = 8;
/// The version of Anthropic's messages that goes on when a program names none.
const ANTHROPIC_VERSION: &str = "2023-06-01";

/// What a door says when no profile token was sent.
const NO_TOKEN: &str = "this door needs a profile token: send it as `x-api-key: fkp_...` or `Authorization: Bearer \
                        fkp_...`. A Factkeep key does not open the router; run the program with `factkeep launch`, or \
                        copy the command from Settings → Profiles";
/// The same when a key of the server was sent in place of a profile token.
const NOT_PROFILE: &str = "a Factkeep key does not open the router: use the profile token that `factkeep launch` gives a \
                           program, from Settings → Profiles";

/// Anthropic Messages. Answers any call to `/router/anthropic/v1/messages`.
pub(crate) async fn anthropic_messages(State(server): State<Arc<Server>>, request: Request) -> Response {
    call(server, Door::Anthropic, request).await
}

/// OpenAI Chat Completions. Answers any call to `/router/openai/v1/chat/completions`.
pub(crate) async fn openai_chat(State(server): State<Arc<Server>>, request: Request) -> Response {
    call(server, Door::OpenAi, request).await
}

/// OpenAI's list of models, answered from the profile's route and never by a provider.
pub(crate) async fn openai_models(State(server): State<Arc<Server>>, request: Request) -> Response {
    let token = match token_of(request.headers()) {
        Ok(token) => token,
        Err(why) => return error(Door::OpenAi, StatusCode::UNAUTHORIZED, why),
    };
    let plan = match plan_for(&server, &token, Door::OpenAi) {
        Ok(plan) => plan,
        Err(response) => return response,
    };
    let mut data = vec![json!({"id": plan.route, "object": "model", "created": 0, "owned_by": "factkeep"})];
    for attempt in &plan.attempts {
        if attempt.model != plan.route {
            data.push(json!({
                "id": attempt.model,
                "object": "model",
                "created": 0,
                "owned_by": attempt.provider,
            }));
        }
    }
    let mut response = json_response(StatusCode::OK, json!({"object": "list", "data": data}));
    response.extensions_mut().insert(log_name(&plan));
    response
}

/// The token in `Authorization: Bearer` or `x-api-key`. Cookies and other credentials are ignored or refused. No words
/// of this error ever hold the token.
pub(super) fn token_of(headers: &HeaderMap) -> Result<String, &'static str> {
    let bearer = match headers.get(AUTHORIZATION) {
        None => None,
        Some(value) => {
            let text = value.to_str().map_err(|_| NO_TOKEN)?;
            let (scheme, token) = text.split_once(' ').ok_or(NO_TOKEN)?;
            if !scheme.eq_ignore_ascii_case("bearer") {
                return Err(NO_TOKEN);
            }
            let token = token.trim();
            (!token.is_empty()).then(|| token.to_owned())
        }
    };
    let key = match headers.get("x-api-key") {
        None => None,
        Some(value) => {
            let token = value.to_str().map_err(|_| NO_TOKEN)?.trim();
            (!token.is_empty()).then(|| token.to_owned())
        }
    };
    match (bearer, key) {
        (Some(one), Some(other)) if one != other => Err(NO_TOKEN),
        (Some(one), _) => Ok(one),
        (None, Some(other)) => Ok(other),
        (None, None) => Err(NO_TOKEN),
    }
}

/// Resolves the profile token to the route of this door. Errors are shaped for the door and name no secret.
fn plan_for(server: &Server, token: &str, door: Door) -> Result<RoutePlan, Response> {
    if !token.starts_with(TOKEN_START) {
        return Err(error(door, StatusCode::UNAUTHORIZED, NOT_PROFILE));
    }
    let plan = server
        .route_plan(token, door)
        .map_err(|refused: Refused| error(door, status_of(&refused), refused.message()))?;
    if plan.door != door {
        return Err(error(
            door,
            StatusCode::NOT_FOUND,
            "this profile has no route on this door: use the door of its route",
        ));
    }
    if plan.attempts.is_empty() {
        return Err(error(
            door,
            StatusCode::SERVICE_UNAVAILABLE,
            "this profile's route has no models: add one in Settings → Models",
        ));
    }
    Ok(plan)
}

/// The status that goes with a refusal of this server.
fn status_of(refused: &Refused) -> StatusCode {
    match refused.code() {
        "no_key" => StatusCode::UNAUTHORIZED,
        "not_found" | "no_space" => StatusCode::NOT_FOUND,
        "forbidden" | "out" | "only_people" => StatusCode::FORBIDDEN,
        "not_ready" | "vault_key" => StatusCode::SERVICE_UNAVAILABLE,
        "busy" => StatusCode::TOO_MANY_REQUESTS,
        "too_large" => StatusCode::PAYLOAD_TOO_LARGE,
        "slow" => StatusCode::REQUEST_TIMEOUT,
        "storage" => StatusCode::INTERNAL_SERVER_ERROR,
        _ => StatusCode::BAD_REQUEST,
    }
}

/// One call through a door: the token, the route, the body, and each attempt until an answer begins or none is left.
async fn call(server: Arc<Server>, door: Door, request: Request) -> Response {
    let (parts, incoming) = request.into_parts();
    let token = match token_of(&parts.headers) {
        Ok(token) => token,
        Err(why) => return error(door, StatusCode::UNAUTHORIZED, why),
    };
    let plan = match plan_for(&server, &token, door) {
        Ok(plan) => plan,
        Err(response) => return response,
    };
    let keeps = keeps_for(door, &parts.headers);
    let bytes = match body::whole(incoming, MOST_BODY).await {
        Ok(bytes) => bytes,
        Err(refused) => return signed(error(door, status_of(&refused), refused.message()), &plan),
    };
    let call: Value = match serde_json::from_slice(&bytes) {
        Ok(value @ Value::Object(_)) => value,
        _ => {
            return signed(
                error(
                    door,
                    StatusCode::BAD_REQUEST,
                    "the body is not one JSON object: send a call to the model as JSON",
                ),
                &plan,
            );
        }
    };
    let mut last: Option<Last> = None;
    for attempt in &plan.attempts {
        let outgoing = match rewrite_body(&call, attempt, door) {
            Ok(bytes) => bytes,
            Err(()) => {
                return signed(
                    error(door, StatusCode::BAD_REQUEST, "the call could not be written as JSON"),
                    &plan,
                );
            }
        };
        let attempt_for_call = attempt.clone();
        let keeps_for_call = keeps.clone();
        let started = tokio::task::spawn_blocking(move || {
            let kept: Vec<(&str, &str)> =
                keeps_for_call.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
            upstream::call(&attempt_for_call, door, &kept, &outgoing)
        })
        .await;
        let answer = match started {
            Ok(answer) => answer,
            Err(_) => {
                // The blocking call ended without an answer. Such a call may have reached the provider.
                server.note_usage(&plan, attempt, 0, 0, 1);
                last = Some(Last { status: None, retry_after: None });
                continue;
            }
        };
        match answer {
            Err(lost) => {
                // Nothing of a call that never left is counted. One that may have reached the provider is a call.
                if lost.went_out() {
                    server.note_usage(&plan, attempt, 0, 0, 1);
                }
                last = Some(Last { status: None, retry_after: None });
                continue;
            }
            Ok(passed) => match upstream::outcome(passed.status) {
                Outcome::Begin => return begun(&server, &plan, attempt, door, passed).await,
                Outcome::Next => {
                    let retry_after = passed.header("retry-after").map(str::to_owned);
                    server.note_usage(&plan, attempt, 0, 0, 1);
                    last = Some(Last { status: Some(passed.status), retry_after });
                    continue;
                }
                Outcome::Client => {
                    server.note_usage(&plan, attempt, 0, 0, 1);
                    return signed(client_error(door, passed.status), &plan);
                }
            },
        }
    }
    signed(exhausted(door, last.as_ref()), &plan)
}

/// What the last failed attempt left for the answer when no model of the route is left.
struct Last {
    /// The status of the provider, or `None` when no answer began.
    status: Option<u16>,
    /// What the provider asked the caller to wait, if it said.
    retry_after: Option<String>,
}

/// An answer of a provider has begun. A stream goes to the client as it comes and is counted as it passes; a whole JSON
/// answer is read first, so that its count is in the ledger before the one who asked has it.
async fn begun(
    server: &Arc<Server>,
    plan: &RoutePlan,
    attempt: &Attempt,
    door: Door,
    passed: Passed,
) -> Response {
    let status = StatusCode::from_u16(passed.status).unwrap_or(StatusCode::OK);
    let content_type = passed.header("content-type").unwrap_or("application/json").to_owned();
    let stream = upstream::is_stream(&content_type);
    let body = passed.body;
    if stream {
        let (tx, rx) = mpsc::channel::<Bytes>(ROOM);
        let pump_server = Arc::clone(server);
        let pump_plan = plan.clone();
        let pump_attempt = attempt.clone();
        tokio::task::spawn_blocking(move || {
            let mut reader = UsageReader::new(door, true);
            let mut whole = true;
            let mut part = [0_u8; 16 * 1024];
            let mut body = body;
            loop {
                match body.read(&mut part) {
                    Ok(0) => break,
                    Ok(size) => {
                        reader.read(&part[..size]);
                        if tx.blocking_send(Bytes::copy_from_slice(&part[..size])).is_err() {
                            // The client is gone. Nothing more is read from the provider.
                            whole = false;
                            break;
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(_) => {
                        whole = false;
                        break;
                    }
                }
            }
            let tokens = reader.finish(whole);
            let (tokens_in, tokens_out) =
                tokens.map_or((0, 0), |tokens| (tokens.tokens_in, tokens.tokens_out));
            pump_server.note_usage(&pump_plan, &pump_attempt, tokens_in, tokens_out, 1);
        });
        let mut response = Response::new(Body::new(Said(rx)));
        *response.status_mut() = status;
        let headers = response.headers_mut();
        // A stream ends when the provider or the client does; its pieces are never held.
        headers.insert(CONTENT_TYPE, header_or(&content_type, "text/event-stream"));
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
        headers.insert(HeaderName::from_static("x-accel-buffering"), HeaderValue::from_static("no"));
        response.extensions_mut().insert(log_name(plan));
        response
    } else {
        let read_server = Arc::clone(server);
        let read_plan = plan.clone();
        let read_attempt = attempt.clone();
        let read = tokio::task::spawn_blocking(move || {
            let mut reader = UsageReader::new(door, false);
            let mut all = Vec::new();
            let mut part = [0_u8; 16 * 1024];
            let mut body = body;
            let mut whole = true;
            loop {
                match body.read(&mut part) {
                    Ok(0) => break,
                    Ok(size) => {
                        if all.len().saturating_add(size) > MOST_ANSWER {
                            whole = false;
                            break;
                        }
                        all.extend_from_slice(&part[..size]);
                        reader.read(&part[..size]);
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(_) => {
                        whole = false;
                        break;
                    }
                }
            }
            let tokens = reader.finish(whole);
            let (tokens_in, tokens_out) =
                tokens.map_or((0, 0), |tokens| (tokens.tokens_in, tokens.tokens_out));
            read_server.note_usage(&read_plan, &read_attempt, tokens_in, tokens_out, 1);
            (whole, all)
        })
        .await;
        match read {
            Ok((true, all)) => {
                let mut response = Response::new(Body::from(all));
                *response.status_mut() = status;
                response.headers_mut().insert(CONTENT_TYPE, header_or(&content_type, "application/json"));
                response.extensions_mut().insert(log_name(plan));
                response
            }
            Ok((false, _)) => signed(
                error(door, StatusCode::BAD_GATEWAY, "the model's answer did not come whole: try again"),
                plan,
            ),
            Err(_) => {
                server.note_usage(plan, attempt, 0, 0, 1);
                signed(
                    error(door, StatusCode::BAD_GATEWAY, "the model's answer did not come whole: try again"),
                    plan,
                )
            }
        }
    }
}

/// An answer that goes to the client as it comes from the provider.
struct Said(mpsc::Receiver<Bytes>);

impl hyper::body::Body for Said {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        self.0.poll_recv(cx).map(|said| said.map(|said| Ok(Frame::data(said))))
    }
}

/// Those headers of a call that go on to the provider. Everything else stays here: no login of the client, no cookie,
/// no length, no encoding that the router would have to undo to count the answer.
pub(super) fn keeps_for(door: Door, headers: &HeaderMap) -> Vec<(String, String)> {
    let text = |name: &str| {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(str::trim)
            .filter(|value| !value.is_empty())
    };
    let mut keeps: Vec<(String, String)> = Vec::new();
    keeps.push(("content-type".into(), text("content-type").unwrap_or("application/json").into()));
    if let Some(accept) = text("accept") {
        keeps.push(("accept".into(), accept.into()));
    }
    match door {
        Door::Anthropic => {
            keeps.push((
                "anthropic-version".into(),
                text("anthropic-version").unwrap_or(ANTHROPIC_VERSION).into(),
            ));
            if let Some(beta) = text("anthropic-beta") {
                keeps.push(("anthropic-beta".into(), beta.into()));
            }
        }
        Door::OpenAi => {
            if let Some(beta) = text("openai-beta") {
                keeps.push(("openai-beta".into(), beta.into()));
            }
        }
    }
    keeps
}

/// Writes the call for one attempt: the route's model in place of what the client sent, and perhaps OpenAI's count of
/// its own usage, so that a stream that ignores it still leaves a count. All other fields go on as they came.
pub(super) fn rewrite_body(call: &Value, attempt: &Attempt, door: Door) -> Result<Vec<u8>, ()> {
    let mut value = call.clone();
    let fields = value.as_object_mut().ok_or(())?;
    fields.insert("model".to_owned(), Value::String(attempt.model.clone()));
    if door == Door::OpenAi && fields.get("stream").and_then(Value::as_bool) == Some(true) {
        match fields.get_mut("stream_options") {
            Some(Value::Object(options)) => {
                options.insert("include_usage".to_owned(), Value::Bool(true));
            }
            Some(_) => {}
            None => {
                fields.insert("stream_options".to_owned(), json!({"include_usage": true}));
            }
        }
    }
    serde_json::to_vec(&value).map_err(|_| ())
}

/// The response with the caller's name for the log, never the token or a word of the call.
fn signed(mut response: Response, plan: &RoutePlan) -> Response {
    response.extensions_mut().insert(log_name(plan));
    response
}

fn log_name(plan: &RoutePlan) -> LogName {
    let agent = plan.agent.as_deref().map_or_else(String::new, |agent| format!(" agent {agent}"));
    LogName(format!("{} profile {} route {}{}", plan.workspace, plan.profile, plan.route, agent))
}

/// A status from a provider that the caller has to make right: it is returned as it is, with words of our own and
/// never the provider's body, which could hold the call or a key.
fn client_error(door: Door, status: u16) -> Response {
    let message = match status {
        413 => "the model refused this call as too large: send less",
        422 => "the model could not use this call: check its fields and try again",
        404 => {
            "the model provider does not know this model: ask the person who runs the router to check its route"
        }
        400 => "the model provider refused this call: check its fields and try again",
        _ if (400..=499).contains(&status) => {
            "the model provider refused this call: check its fields and try again"
        }
        _ => "the model provider gave no usable answer: try again",
    };
    let status = if (400..=499).contains(&status) {
        StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_REQUEST)
    } else {
        StatusCode::BAD_GATEWAY
    };
    error(door, status, message)
}

/// No model of the route answered. The last status is kept where it says who could not answer, and how to go on.
fn exhausted(door: Door, last: Option<&Last>) -> Response {
    let status = last
        .and_then(|last| last.status)
        .and_then(|code| StatusCode::from_u16(code).ok())
        .unwrap_or(StatusCode::BAD_GATEWAY);
    let message = match status.as_u16() {
        401 | 403 => {
            "the model provider did not take its key: ask the person who runs the router to check its key in \
                     the vault"
        }
        402 => "the model provider's account has no money left: add some there, then let it go on",
        408 | 504 => "the model did not answer in time: try again",
        429 => "the model is taking too many calls just now: wait a little and try again",
        500..=599 => {
            "the model provider could not answer: try again, and if it lasts tell the person who runs the router"
        }
        _ => "the model could not answer: try again",
    };
    let mut response = error(door, status, message);
    if let Some(after) =
        last.and_then(|last| last.retry_after.as_deref()).and_then(|after| HeaderValue::from_str(after).ok())
    {
        response.headers_mut().insert("retry-after", after);
    }
    response
}

/// An error in the shape that the door's programs read.
pub(super) fn error(door: Door, status: StatusCode, message: &str) -> Response {
    let body = match door {
        Door::Anthropic => {
            json!({"type": "error", "error": {"type": anthropic_kind(status), "message": message}})
        }
        Door::OpenAi => json!({"error": {
            "message": message,
            "type": openai_kind(status),
            "param": null,
            "code": openai_code(status),
        }}),
    };
    json_response(status, body)
}

fn anthropic_kind(status: StatusCode) -> &'static str {
    match status.as_u16() {
        400 | 422 => "invalid_request_error",
        401 => "authentication_error",
        403 => "permission_error",
        404 => "not_found_error",
        413 => "request_too_large",
        429 => "rate_limit_error",
        529 => "overloaded_error",
        _ => "api_error",
    }
}

fn openai_kind(status: StatusCode) -> &'static str {
    match status.as_u16() {
        400 | 413 | 422 => "invalid_request_error",
        401 => "authentication_error",
        402 => "insufficient_quota",
        403 => "permission_error",
        404 => "not_found_error",
        429 => "rate_limit_error",
        500..=599 => "server_error",
        _ => "invalid_request_error",
    }
}

fn openai_code(status: StatusCode) -> Value {
    match status.as_u16() {
        401 => json!("invalid_api_key"),
        402 => json!("insufficient_quota"),
        429 => json!("rate_limit_exceeded"),
        _ => Value::Null,
    }
}

fn json_response(status: StatusCode, body: Value) -> Response {
    let mut response = Response::new(Body::from(body.to_string().into_bytes()));
    *response.status_mut() = status;
    response.headers_mut().insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    response
}

/// A header value from the provider, or the one that the door uses when it cannot be written.
fn header_or(value: &str, fallback: &'static str) -> HeaderValue {
    HeaderValue::from_str(value).unwrap_or_else(|_| HeaderValue::from_static(fallback))
}
