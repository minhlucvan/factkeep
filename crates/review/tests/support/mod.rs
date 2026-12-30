//! A person's browser, an agent and a store, for the tests.
#![allow(clippy::unwrap_used, reason = "this is for tests: a failure should stop them")]
#![allow(dead_code, unused_imports, reason = "each test file uses a part of it")]

use std::io::{Read, Write as _};
use std::net::TcpStream;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use factkeep_contract::{
    Artifact, At, Author, Body, Cite, Clock, Dependency, Evidence, Expected, Fact, Key, Kind, Page, Place,
    Record, Status, Store, Timestamp, Version, Write,
};
use factkeep_review::{App, Options, start};
use factkeep_store_memory::MemoryStore;
pub use pollster::block_on as block;
use pollster::block_on;
use serde_json::{Value, json};

pub fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

/// A clock that moves one minute with each commit, from noon on Christmas Day.
pub fn clock() -> Clock {
    let start: Timestamp = "2026-12-25T12:00:00Z".parse().unwrap();
    let minutes = AtomicI64::new(0);
    Arc::new(move || {
        let passed = minutes.fetch_add(1, Ordering::SeqCst);
        Timestamp::from_millis(start.as_millis() + passed * 60_000).unwrap()
    })
}

/// Writes a fact on top of whatever is there, as an agent with the store would.
/// Writes as someone who gives this name, whoever they are.
pub fn put_by(store: &impl Store, name: &str, fact: Fact, by: Author) -> Version {
    let key = key(name);
    let version = latest(store, name).map(|record| record.version);
    let expected = vec![Expected { key: key.clone(), version }];
    block_on(store.commit(vec![Write::new(key, fact)], expected, by)).unwrap().versions[0]
}

pub fn put(store: &impl Store, name: &str, fact: Fact) -> Version {
    let key = key(name);
    let seen = block_on(store.get_many(std::slice::from_ref(&key), At::Latest)).unwrap().remove(0);
    let expected = vec![Expected { key: key.clone(), version: seen.map(|record| record.version) }];
    block_on(store.commit(vec![Write::new(key, fact)], expected, Author::default())).unwrap().versions[0]
}

/// The latest record of every fact, as an agent reads them.
pub fn everything(store: &impl Store) -> Vec<Record> {
    let page = Page::first(usize::MAX);
    let keys = block_on(store.scan(None, page, At::Latest)).unwrap();
    block_on(store.get_many(&keys, At::Latest)).unwrap().into_iter().flatten().collect()
}

pub fn latest(store: &impl Store, name: &str) -> Option<Record> {
    block_on(store.get_many(&[key(name)], At::Latest)).unwrap().remove(0)
}

pub fn number(value: impl Into<Value>, source: &str) -> Fact {
    let mut fact = Fact::new(value, Kind::Extracted, Status::Supported);
    fact.evidence = vec![Evidence { source: source.into(), quote: Some("total for July".into()) }];
    fact.public_at = Some("2026-08-01T00:00:00Z".parse().unwrap());
    fact
}

pub fn artifact(title: &str, body: Body, cites: Vec<Cite>, rests_on: &[(&str, u64)]) -> Fact {
    let value =
        Artifact { title: title.into(), body, cites, from_file: None, trashed: false, asks: None }.to_value();
    let mut fact = Fact::new(value, Kind::Derived, Status::Proposed);
    fact.rests_on =
        rests_on.iter().map(|&(name, version)| Dependency::new(key(name), Version(version))).collect();
    fact
}

pub fn cell(row: &str, column: &str) -> Place {
    Place::Cell { row: row.into(), column: column.into(), heading: None }
}

pub fn passage(quote: &str) -> Place {
    Place::Passage { quote: quote.into(), before: String::new(), after: String::new() }
}

pub fn document(search: &str, sentence: &str) -> Body {
    Body::Markdown(format!(
        "# Spend in July\n\n{sentence}\n\n| Channel | Spend |\n| - | -: |\n| Search | {search} |\n| Video | 9,000 |\n"
    ))
}

/// A report whose Search cell cites `spend/search`.
pub fn report(search: &str, sentence: &str, version: u64) -> Fact {
    let cites = vec![Cite { at: cell("Search", "Spend"), key: key("spend/search") }];
    artifact("Spend in July", document(search, sentence), cites, &[("spend/search", version)])
}

pub const SENTENCE: &str = "Search was the largest channel in July.";

pub struct Desk<S: Store + 'static = MemoryStore> {
    pub store: Arc<S>,
    pub app: App,
    pub folder: tempfile::TempDir,
    pub port: u16,
    pub secret: String,
}

pub struct Answer {
    pub status: u16,
    pub head: String,
    pub body: Vec<u8>,
}

impl Answer {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or_else(|_| panic!("not JSON: {}", self.text()))
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    pub fn header(&self, name: &str) -> &str {
        let lines = self.head.lines().filter_map(|line| line.split_once(": "));
        lines.clone().find(|(found, _)| found.eq_ignore_ascii_case(name)).map_or("", |(_, value)| value)
    }
}

/// A store that holds the report at version 1 and its source.
pub fn desk() -> Desk {
    let store = MemoryStore::new(clock());
    put(&store, "spend/search", number(41_200, "ads-july.csv"));
    put(&store, "reports/july", report("41,200", SENTENCE, 1));
    open(store)
}

pub fn open<S: Store + 'static>(store: S) -> Desk<S> {
    open_in(Arc::new(store), tempfile::tempdir().unwrap())
}

pub fn open_in<S: Store + 'static>(store: Arc<S>, folder: tempfile::TempDir) -> Desk<S> {
    open_named(store, folder, "test")
}

/// `name` tells one store from another.
pub fn open_named<S: Store + 'static>(store: Arc<S>, folder: tempfile::TempDir, name: &str) -> Desk<S> {
    let files = Some(folder.path().join("files"));
    let options = Options {
        port: 0,
        by: "Mai".into(),
        store: name.into(),
        utc_offset: 420,
        seal_key: folder.path().join("seal"),
        files,
        mandate: |_, _| Err(String::new()),
    };
    let app = start(Arc::clone(&store), options).unwrap();
    let (address, secret) = app.link().split_once("/#open=").unwrap();
    let port = address.rsplit(':').next().unwrap().parse().unwrap();
    let secret = secret.to_owned();
    Desk { store, app, folder, port, secret }
}

impl<S: Store> Desk<S> {
    pub fn origin(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Sends exactly these lines, so that a test can send what no browser would.
    pub fn raw(&self, first: &str, headers: &[(&str, &str)], body: &str) -> Answer {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).expect("the app is not listening");
        let mut request =
            format!("{first} HTTP/1.1\r\nConnection: close\r\nContent-Length: {}\r\n", body.len());
        for (name, value) in headers {
            request.push_str(&format!("{name}: {value}\r\n"));
        }
        stream.write_all(format!("{request}\r\n{body}").as_bytes()).unwrap();
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer).unwrap();
        let split = answer.windows(4).position(|part| part == b"\r\n\r\n").expect("no answer");
        let head = String::from_utf8_lossy(&answer[..split]).into_owned();
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        let body = if head.to_lowercase().contains("transfer-encoding: chunked") {
            unchunk(&answer[split + 4..])
        } else {
            answer[split + 4..].to_vec()
        };
        Answer { status, head, body }
    }

    pub fn get(&self, path: &str) -> Answer {
        let (host, secret) = (format!("127.0.0.1:{}", self.port), format!("Bearer {}", self.secret));
        self.raw(&format!("GET {path}"), &[("Host", &host), ("Authorization", &secret)], "")
    }

    /// Sends what the page would. It has read the version it speaks about, and says what it saw.
    pub fn post(&self, path: &str, mut body: Value) -> Answer {
        let speaks = ["/api/comment", "/api/decide"].contains(&path);
        if let Some(body) = body.as_object_mut().filter(|body| speaks && !body.contains_key("shown")) {
            let (name, version) = (body.get("key").and_then(Value::as_str), body.get("version"));
            let seen =
                self.get(&format!("/api/artifact?key={}&version={}", name.unwrap_or(""), json!(version)));
            let shown = if seen.status == 200 { seen.json()["shown"].clone() } else { json!("") };
            body.insert("shown".into(), shown);
        }
        let (host, secret) = (format!("127.0.0.1:{}", self.port), format!("Bearer {}", self.secret));
        let headers = [
            ("Host", host.as_str()),
            ("Authorization", &secret),
            ("Origin", &self.origin()),
            ("Sec-Fetch-Site", "same-origin"),
            ("Content-Type", "application/json"),
        ];
        self.raw(&format!("POST {path}"), &headers, &body.to_string())
    }

    pub fn see(&self, name: &str) -> Value {
        let answer = self.get(&format!("/api/artifact?key={name}"));
        assert_eq!(answer.status, 200, "{}", answer.text());
        answer.json()
    }

    pub fn decide(&self, name: &str, version: u64, act: &str, words: &str) -> Answer {
        self.post("/api/decide", json!({"key": name, "version": version, "act": act, "words": words}))
    }
}

fn unchunk(mut rest: &[u8]) -> Vec<u8> {
    let mut whole = Vec::new();
    while let Some(line) = rest.windows(2).position(|part| part == b"\r\n") {
        let size = usize::from_str_radix(std::str::from_utf8(&rest[..line]).unwrap().trim(), 16).unwrap();
        if size == 0 {
            break;
        }
        whole.extend_from_slice(&rest[line + 2..line + 2 + size]);
        rest = &rest[line + 4 + size..];
    }
    whole
}
