use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use axum::http::{HeaderMap, HeaderValue, StatusCode};
use serde_json::{Value, json};

use super::doors;
use super::upstream::{self, Outcome};
use super::usage::{Tokens, UsageReader};
use crate::access::{Attempt, Door};

const KEY: &str = "invented-provider-key";
const ANSWER: &str = r#"{"usage": {"input_tokens": 10, "cache_read_input_tokens": 70, "output_tokens": 20}}"#;
const STREAM: &str = "event: message_start\ndata: {\"type\": \"message_start\", \"message\": {\"usage\": \
    {\"input_tokens\": 10, \"cache_read_input_tokens\": 70, \"output_tokens\": 1}}}\n\ndata: {\"type\": \
    \"message_delta\", \"usage\": {\"output_tokens\": 20}}\n\ndata: {\"type\": \"message_stop\"}\n\n";
const OPENAI_STREAM: &str = "data: {\"choices\": [{\"delta\": {\"content\": \"hi\"}}]}\n\n\
    data: {\"choices\": [], \"usage\": {\"prompt_tokens\": 12, \"completion_tokens\": 5, \"total_tokens\": 17}}\n\n\
    data: [DONE]\n\n";

/// One answer that a stand-in provider says.
#[derive(Clone)]
struct Reply {
    status: u16,
    kind: &'static str,
    body: String,
}

impl Reply {
    fn new(status: u16, kind: &'static str, body: &str) -> Self {
        Self { status, kind, body: body.to_owned() }
    }

    fn json(status: u16, body: &str) -> Self {
        Self::new(status, "application/json", body)
    }

    fn stream(body: &str) -> Self {
        Self::new(200, "text/event-stream", body)
    }
}

/// What a stand-in provider got, one string for each call: the head and the body.
type Heard = Arc<Mutex<Vec<String>>>;

/// A stand-in provider on a loopback port. The last answer comes again and again.
fn stand_in(replies: Vec<Reply>) -> (String, Heard) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let heard: Heard = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&heard);
    thread::spawn(move || {
        let mut replies = replies;
        for caller in listener.incoming().flatten() {
            let mut from = BufReader::new(&caller);
            let (mut head, mut size) = (String::new(), 0_usize);
            loop {
                let mut line = String::new();
                if from.read_line(&mut line).unwrap_or(0) == 0 || line.trim().is_empty() {
                    break;
                }
                if let Some(length) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    size = length.trim().parse().unwrap_or(0);
                }
                head += &line;
            }
            let mut body = vec![0_u8; size];
            let _ = from.read_exact(&mut body);
            kept.lock().unwrap().push(format!("{head}\r\n{}", String::from_utf8_lossy(&body)));
            let reply = if replies.len() > 1 {
                replies.remove(0)
            } else {
                replies.first().cloned().unwrap_or_else(|| Reply::json(500, "{}"))
            };
            let reply_head = format!(
                "HTTP/1.1 {} X\r\ncontent-type: {}\r\nconnection: close\r\n\r\n",
                reply.status, reply.kind
            );
            (&caller).write_all(reply_head.as_bytes()).ok();
            (&caller).write_all(reply.body.as_bytes()).ok();
            let _ = (&caller).flush();
        }
    });
    (address, heard)
}

/// A port that takes a call and never begins its answer.
fn silent() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    thread::spawn(move || {
        for caller in listener.incoming().flatten() {
            let mut from = BufReader::new(&caller);
            let (mut head, mut size) = (String::new(), 0_usize);
            loop {
                let mut line = String::new();
                if from.read_line(&mut line).unwrap_or(0) == 0 || line.trim().is_empty() {
                    break;
                }
                if let Some(length) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    size = length.trim().parse().unwrap_or(0);
                }
                head += &line;
            }
            let _ = head;
            let mut body = vec![0_u8; size];
            let _ = from.read_exact(&mut body);
            thread::sleep(Duration::from_millis(1_000));
        }
    });
    address
}

fn attempt(address: &str, path: &str, protocol: Door, model: &str) -> Attempt {
    Attempt {
        provider: "stand-in".into(),
        model: model.into(),
        base_url: format!("{address}{path}"),
        protocol,
        key: KEY.into(),
    }
}

fn call_at(heard: &Heard, at: usize) -> String {
    heard.lock().unwrap().get(at).cloned().unwrap_or_default()
}

fn body_of(response: axum::response::Response) -> String {
    pollster::block_on(axum::body::to_bytes(response.into_body(), 1024 * 1024))
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default()
}

#[test]
fn the_anthropic_door_adds_the_key_and_rewrites_the_model() {
    let (address, heard) = stand_in(vec![Reply::json(200, ANSWER)]);
    let attempt = attempt(&address, "/anthropic", Door::Anthropic, "deepseek-flash");
    let call =
        json!({"model": "whatever", "max_tokens": 20, "messages": [{"role": "user", "content": "hi"}]});
    let body = doors::rewrite_body(&call, &attempt, Door::Anthropic).unwrap();
    let keeps = [("content-type", "application/json"), ("anthropic-version", "2023-06-01")];
    let mut passed = upstream::call(&attempt, Door::Anthropic, &keeps, &body).unwrap();
    assert_eq!(passed.status, 200);
    let mut reader = UsageReader::new(Door::Anthropic, false);
    let mut part = [0_u8; 64];
    loop {
        match passed.body.read(&mut part) {
            Ok(0) => break,
            Ok(size) => reader.read(&part[..size]),
            Err(_) => panic!("the stand-in's answer broke"),
        }
    }
    assert_eq!(reader.finish(true), Some(Tokens { tokens_in: 80, tokens_out: 20 }));

    let got = call_at(&heard, 0);
    assert!(got.starts_with("POST /anthropic/v1/messages HTTP/1.1"), "{got}");
    let lower = got.to_ascii_lowercase();
    assert!(lower.contains("x-api-key: invented-provider-key"), "{got}");
    assert!(lower.contains("anthropic-version: 2023-06-01"), "{got}");
    assert!(!lower.contains("authorization:"), "{got}");
    let sent: Value = serde_json::from_str(got.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(sent["model"], "deepseek-flash");
    assert_eq!(sent["max_tokens"], 20);
    assert_eq!(sent["messages"][0]["content"], "hi");
    assert!(!got.contains("whatever"), "{got}");
}

#[test]
fn the_openai_door_asks_for_usage_and_counts_a_stream() {
    let (address, heard) = stand_in(vec![Reply::stream(OPENAI_STREAM)]);
    let attempt = attempt(&address, "/v1", Door::OpenAi, "gpt-5");
    let call = json!({"model": "whatever", "stream": true, "messages": []});
    let body = doors::rewrite_body(&call, &attempt, Door::OpenAi).unwrap();
    let sent: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(sent["model"], "gpt-5");
    assert_eq!(sent["stream_options"]["include_usage"], true);
    let mut passed =
        upstream::call(&attempt, Door::OpenAi, &[("content-type", "application/json")], &body).unwrap();
    assert_eq!(passed.status, 200);
    let mut reader = UsageReader::new(Door::OpenAi, true);
    let mut part = [0_u8; 64];
    loop {
        match passed.body.read(&mut part) {
            Ok(0) => break,
            Ok(size) => reader.read(&part[..size]),
            Err(_) => panic!("the stand-in's answer broke"),
        }
    }
    assert_eq!(reader.finish(true), Some(Tokens { tokens_in: 12, tokens_out: 5 }));

    let got = call_at(&heard, 0);
    assert!(got.starts_with("POST /v1/chat/completions HTTP/1.1"), "{got}");
    assert!(got.to_ascii_lowercase().contains("authorization: bearer invented-provider-key"), "{got}");
    assert!(!got.to_ascii_lowercase().contains("x-api-key"), "{got}");
}

#[test]
fn openai_stream_options_keep_what_was_there_and_anthropic_is_left_alone() {
    let openai = attempt("http://127.0.0.1:1", "/v1", Door::OpenAi, "gpt-5");
    let body = doors::rewrite_body(
        &json!({"model": "x", "stream": true, "stream_options": {"foo": 1}}),
        &openai,
        Door::OpenAi,
    )
    .unwrap();
    let sent: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(sent["stream_options"]["foo"], 1);
    assert_eq!(sent["stream_options"]["include_usage"], true);

    let body = doors::rewrite_body(&json!({"model": "x", "messages": []}), &openai, Door::OpenAi).unwrap();
    let sent: Value = serde_json::from_slice(&body).unwrap();
    assert!(sent.get("stream_options").is_none());

    let anthropic = attempt("http://127.0.0.1:1", "/anthropic", Door::Anthropic, "deepseek-flash");
    let body = doors::rewrite_body(
        &json!({"model": "x", "stream": true, "max_tokens": 1}),
        &anthropic,
        Door::Anthropic,
    )
    .unwrap();
    let sent: Value = serde_json::from_slice(&body).unwrap();
    assert!(sent.get("stream_options").is_none());
    assert_eq!(sent["model"], "deepseek-flash");
    assert_eq!(sent["stream"], true);
}

#[test]
fn usage_is_counted_only_when_the_answer_ends_whole() {
    // An Anthropic answer that came whole, as JSON.
    let mut reader = UsageReader::new(Door::Anthropic, false);
    reader.read(ANSWER.as_bytes());
    assert_eq!(reader.finish(true), Some(Tokens { tokens_in: 80, tokens_out: 20 }));
    // The same bytes, cut off before their end.
    let mut reader = UsageReader::new(Door::Anthropic, false);
    reader.read(ANSWER.as_bytes());
    assert_eq!(reader.finish(false), None);

    // An Anthropic stream in pieces of one byte, so that every line is split across reads.
    let mut reader = UsageReader::new(Door::Anthropic, true);
    for byte in STREAM.as_bytes() {
        reader.read(std::slice::from_ref(byte));
    }
    assert_eq!(reader.finish(true), Some(Tokens { tokens_in: 80, tokens_out: 20 }));

    // A stream without its message_stop was cut off.
    let broken = STREAM.split("data: {\"type\": \"message_stop\"").next().unwrap();
    let mut reader = UsageReader::new(Door::Anthropic, true);
    reader.read(broken.as_bytes());
    assert_eq!(reader.finish(true), None);

    // An OpenAI stream with its counts and [DONE], in pieces.
    let mut reader = UsageReader::new(Door::OpenAi, true);
    for part in OPENAI_STREAM.as_bytes().chunks(7) {
        reader.read(part);
    }
    assert_eq!(reader.finish(true), Some(Tokens { tokens_in: 12, tokens_out: 5 }));

    // A stream that ended before its counts.
    let cut = &OPENAI_STREAM[..OPENAI_STREAM.find("data: {\"choices\": [],").unwrap()];
    let mut reader = UsageReader::new(Door::OpenAi, true);
    reader.read(cut.as_bytes());
    assert_eq!(reader.finish(false), None);

    // An OpenAI answer as JSON.
    let mut reader = UsageReader::new(Door::OpenAi, false);
    reader.read(br#"{"usage": {"prompt_tokens": 7, "completion_tokens": 3}}"#);
    assert_eq!(reader.finish(true), Some(Tokens { tokens_in: 7, tokens_out: 3 }));
    let mut reader = UsageReader::new(Door::OpenAi, false);
    reader.read(br#"{"usage": {"total_tokens": 10}}"#);
    assert_eq!(reader.finish(true), None);
}

#[test]
fn only_the_failures_that_try_another_model_move_on() {
    for status in [200, 201, 204] {
        assert_eq!(upstream::outcome(status), Outcome::Begin, "{status}");
    }
    for status in [401, 402, 403, 408, 409, 425, 429, 500, 502, 503, 529] {
        assert_eq!(upstream::outcome(status), Outcome::Next, "{status}");
    }
    for status in [400, 404, 405, 413, 422] {
        assert_eq!(upstream::outcome(status), Outcome::Client, "{status}");
    }
    assert_eq!(upstream::path(Door::Anthropic), "/v1/messages");
    assert_eq!(upstream::path(Door::OpenAi), "/chat/completions");
    assert!(upstream::is_stream("text/event-stream; charset=utf-8"));
    assert!(!upstream::is_stream("application/json"));
}

#[test]
fn the_doors_take_only_their_own_headers() {
    let mut headers = HeaderMap::new();
    headers.insert("authorization", HeaderValue::from_static("Bearer fkp_one"));
    headers.insert("x-api-key", HeaderValue::from_static("fkp_one"));
    headers.insert("cookie", HeaderValue::from_static("a=b"));
    headers.insert("content-type", HeaderValue::from_static("application/json"));
    headers.insert("anthropic-version", HeaderValue::from_static("2024-01-01"));
    headers.insert("accept-encoding", HeaderValue::from_static("gzip"));
    assert_eq!(doors::token_of(&headers).as_deref(), Ok("fkp_one"));

    let keeps = doors::keeps_for(Door::Anthropic, &headers);
    let names: Vec<&str> = keeps.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["content-type", "anthropic-version"]);
    assert!(!names.contains(&"authorization"));
    assert!(!names.contains(&"cookie"));
    assert!(!names.contains(&"x-api-key"));
    assert!(!names.contains(&"accept-encoding"));

    // Without a version, the one that the messages door uses goes on.
    let keeps = doors::keeps_for(Door::Anthropic, &HeaderMap::new());
    assert!(keeps.contains(&("anthropic-version".to_owned(), "2023-06-01".to_owned())));

    // Both headers with different tokens are refused.
    let mut both = HeaderMap::new();
    both.insert("authorization", HeaderValue::from_static("Bearer fkp_one"));
    both.insert("x-api-key", HeaderValue::from_static("fkp_other"));
    assert!(doors::token_of(&both).is_err());

    // An empty bearer leaves the one in x-api-key.
    let mut key_only = HeaderMap::new();
    key_only.insert("authorization", HeaderValue::from_static("Bearer "));
    key_only.insert("x-api-key", HeaderValue::from_static("fkp_two"));
    assert_eq!(doors::token_of(&key_only).as_deref(), Ok("fkp_two"));

    // No token, or another kind of authorization, is refused.
    assert!(doors::token_of(&HeaderMap::new()).is_err());
    let mut basic = HeaderMap::new();
    basic.insert("authorization", HeaderValue::from_static("Basic abc"));
    basic.insert("x-api-key", HeaderValue::from_static("fkp_two"));
    assert!(doors::token_of(&basic).is_err());
}

#[test]
fn errors_are_shaped_as_their_door_and_name_no_secret() {
    let anthropic = doors::error(Door::Anthropic, StatusCode::UNAUTHORIZED, "a message");
    let body: Value = serde_json::from_str(&body_of(anthropic)).unwrap();
    assert_eq!(body["type"], "error");
    assert_eq!(body["error"]["type"], "authentication_error");
    assert_eq!(body["error"]["message"], "a message");

    let openai = doors::error(Door::OpenAi, StatusCode::TOO_MANY_REQUESTS, "slow down");
    let body: Value = serde_json::from_str(&body_of(openai)).unwrap();
    assert_eq!(body["error"]["type"], "rate_limit_error");
    assert_eq!(body["error"]["message"], "slow down");
    assert_eq!(body["error"]["code"], "rate_limit_exceeded");
}

#[test]
fn a_provider_that_does_not_begin_times_out_and_falls_back() {
    let address = silent();
    let attempt = attempt(&address, "/anthropic", Door::Anthropic, "slow");
    let started = Instant::now();
    let why = upstream::call_within(&attempt, Door::Anthropic, &[], b"{}", Duration::from_millis(150));
    let Err(lost) = why else { panic!("the silent provider answered") };
    assert!(lost.went_out(), "the call was sent before it timed out");
    assert!(!lost.words.contains(KEY), "{lost:?}");
    assert!(started.elapsed() < Duration::from_secs(2), "{:?}", started.elapsed());
}

#[test]
fn the_router_may_call_a_loopback_provider_but_the_proxy_may_not() {
    let (address, _heard) = stand_in(vec![Reply::json(200, "{}")]);
    let url = format!("{address}/anthropic");
    let direct = factkeep_store_remote::Forward::new(
        &url,
        factkeep_store_remote::is_public,
        vec![("x-api-key", KEY.to_owned())],
    )
    .unwrap();
    let Err(lost) = direct.pass("POST", "/v1/messages", &[], Some(b"{}")) else {
        panic!("a loopback provider was called without the router's leave")
    };
    assert!(!lost.went_out());
    let local = factkeep_store_remote::Forward::with_options(
        &url,
        factkeep_store_remote::is_public,
        vec![("x-api-key", KEY.to_owned())],
        factkeep_store_remote::ForwardOptions { local: true, ..Default::default() },
    )
    .unwrap();
    assert!(local.pass("POST", "/v1/messages", &[], Some(b"{}")).is_ok());
}
