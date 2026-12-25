//! Where a key may go, and what is said when a server does not do what it should.

#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use common::{client, real, small};
use factkeep_conformance::{TestClock, block_on};
use factkeep_contract::{At, Author, Expected, Fact, Key, Kind, Page, Status, Store, StoreError, Write};
use factkeep_server::Role;
use factkeep_store_remote::{Client, RemoteStore};
use serde_json::{Value, json};

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

/// Scenario: remote-store: The server sends the client elsewhere
#[test]
fn a_redirect_is_not_followed() {
    for status in ["301 Moved", "302 Found", "307 Temporary Redirect", "308 Permanent Redirect"] {
        let hits = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&hits);
        let elsewhere = small(move |_| {
            seen.fetch_add(1, Ordering::SeqCst);
            ("200 OK".into(), b"{}".to_vec())
        });
        let here = small(move |_| (format!("{status}\r\nlocation: {elsewhere}/v1/me"), Vec::new()));
        let refusal = client(&here, "secret").get::<Value>("/v1/me").unwrap_err();
        assert!(refusal.message.contains("elsewhere"), "{}", refusal.message);
        assert_eq!(hits.load(Ordering::SeqCst), 0);
    }
}

/// Scenario: remote-store: The connection is open
#[test]
fn a_key_never_crosses_the_network_in_the_open() {
    for bad in [
        "http://example.com",
        "http://127.0.0.1.example.com",
        "http://localhost@example.com",
        "http://10.0.0.1",
        "https://user:word@example.com",
        "https://example.com?x=1",
        "https://example.com/#x",
        "ftp://example.com",
        "https://",
        "example.com",
        "https://exa mple.com",
    ] {
        let error = Client::new(bad, "secret", "run-1", None).map(|_| ()).unwrap_err();
        assert!(!error.contains("secret") && !error.contains("word"), "{error}");
        assert!(error.contains("https://"), "{bad}: {error}");
    }
    for good in [
        "https://example.com",
        "https://example.com:8443/team/",
        "http://localhost:4600",
        "http://[::1]:4600",
    ] {
        Client::new(good, "secret", "run-1", None).unwrap();
    }
    // A key with a line break would become a header of its own.
    assert!(Client::new("https://example.com", "a\r\nX: y", "run-1", None).is_err());
    assert!(!format!("{:?}", client("https://example.com", "secret")).contains("secret"));
}

/// Scenario: remote-store: The server is not there
#[test]
fn a_server_that_is_not_there() {
    let gone = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        format!("http://{}", listener.local_addr().unwrap())
    };
    let store = RemoteStore::new(client(&gone, "secret"));
    let page = Page { after: None, limit: 10 };
    let error = block_on(store.scan(None, page, At::Latest)).unwrap_err();
    assert!(matches!(error, StoreError::Backend(_)) && error.to_string().contains(&gone), "{error}");
}

#[test]
fn what_is_no_answer_is_an_error() {
    for (head, body) in [
        ("200 OK", "<html>sign in to the hotel</html>"),
        ("500 Oops", "boom"),
        ("200 OK", "{}"),
        ("", ""),
        ("404 Not Found", ""),
    ] {
        let place = small(move |_| (head.into(), body.into()));
        let store = RemoteStore::new(client(&place, "secret"));
        let error = block_on(store.get_many(&[key("a")], At::Latest)).unwrap_err();
        assert!(error.to_string().contains(&place), "{error}");
    }
    // An answer for fewer keys than were asked is none either.
    let place = small(|_| ("200 OK".into(), br#"{"records": []}"#.to_vec()));
    let store = RemoteStore::new(client(&place, "secret"));
    assert!(block_on(store.get_many(&[key("a")], At::Latest)).is_err());
}

#[test]
fn a_write_without_an_answer_says_that_it_may_be_there() {
    let store = RemoteStore::new(client(&small(|_| (String::new(), Vec::new())), "secret"));
    let write = Write { key: key("a"), fact: Fact::new(1, Kind::Observed, Status::Proposed) };
    let expected = vec![Expected { key: key("a"), version: None }];
    let error = block_on(store.commit(vec![write], expected, Author::default())).unwrap_err();
    assert!(error.to_string().contains("may have been written"), "{error}");
}

#[test]
fn a_busy_server_is_asked_again() {
    let left = Arc::new(Mutex::new(2));
    let place = small(move |_| {
        let mut left = left.lock().unwrap();
        if *left > 0 {
            *left -= 1;
            let body = br#"{"code": "busy", "message": "wait"}"#.to_vec();
            return ("429 Too Many Requests\r\nretry-after: 0".into(), body);
        }
        ("200 OK".into(), br#"{"fine": true}"#.to_vec())
    });
    assert_eq!(client(&place, "secret").get::<Value>("/v1/me").unwrap(), json!({"fine": true}));
}

#[test]
fn it_says_who_asks() {
    let place = small(|asked| {
        let headers = asked.headers.to_ascii_lowercase();
        let has = |line: &str| headers.contains(&format!("{line}\r\n"));
        let all = has("authorization: bearer secret")
            && has("x-factkeep-instance: run-1")
            && has("x-factkeep-model: m");
        ("200 OK".into(), all.to_string().into_bytes())
    });
    let client = Client::new(&place, "secret", "run-1", Some("m")).unwrap();
    assert!(client.get::<bool>("/v1/me").unwrap());
}

#[test]
fn a_wrong_key_and_a_small_role_are_refused() {
    let clock = TestClock::new();
    let (reader, _place) = real(clock.clock(), Role::Read);
    let me: Value = reader.get("/v1/me").unwrap();
    assert_eq!((&me["name"], &me["role"]), (&json!("people/ana"), &json!("read")));
    let store = RemoteStore::new(reader.clone());
    let write = Write { key: key("a"), fact: Fact::new(1, Kind::Observed, Status::Proposed) };
    let expected = vec![Expected { key: key("a"), version: None }];
    let error = block_on(store.commit(vec![write], expected, Author::default())).unwrap_err();
    assert!(matches!(&error, StoreError::NotAllowed(_)), "{error:?}");
    let stranger = RemoteStore::new(client(reader.address(), &format!("fk_{}", "0".repeat(64))));
    let error = block_on(stranger.get_many(&[key("a")], At::Latest)).unwrap_err();
    assert!(matches!(&error, StoreError::NotAllowed(_)) && error.to_string().contains("key"), "{error:?}");
}

#[test]
fn files_go_and_come() {
    let (client, _place) = real(TestClock::new().clock(), Role::Work);
    let bytes = vec![7; 300_000];
    // The SHA-256 of these bytes, from `shasum -a 256`.
    let hash = "08f166476de183f7a1b2874d544d37912aaf8d19b92013e1aafe233ba231024a";
    assert!(!client.has_file(hash).unwrap());
    client.send_file(hash, bytes.len() as u64, &mut &*bytes).unwrap();
    assert!(client.has_file(hash).unwrap());
    let mut back = Vec::new();
    client.fetch_file(hash, &mut back).unwrap();
    assert!(back == bytes);
    let other = "0".repeat(64);
    assert_eq!(client.send_file(&other, 3, &mut &b"abc"[..]).unwrap_err().code, "invalid");
    assert_eq!(client.fetch_file(&other, &mut back).unwrap_err().code, "not_found");
}

/// A server gives at most 1,000 keys at once. Whoever asks for more must still get one moment of the store.
#[test]
fn more_keys_than_one_question_may_have() {
    let (writer, _place) = real(TestClock::new().clock(), Role::Work);
    let store = RemoteStore::new(writer);
    let keys: Vec<_> = (0..1_500).map(|number| key(&format!("many/{number:04}"))).collect();
    for part in keys.chunks(500) {
        let write =
            |key: &Key| Write { key: key.clone(), fact: Fact::new(1, Kind::Observed, Status::Proposed) };
        let expected = part.iter().map(|key| Expected { key: key.clone(), version: None }).collect();
        block_on(store.commit(part.iter().map(write).collect(), expected, Author::default())).unwrap();
    }
    let page = Page { after: None, limit: 5_000 };
    assert_eq!(block_on(store.scan(None, page, At::Latest)).unwrap(), keys);
    let records = block_on(store.get_many(&keys, At::Latest)).unwrap();
    assert!(records.iter().flatten().map(|record| &record.key).eq(&keys));
    assert_eq!(block_on(store.history(&keys, At::Latest)).unwrap().len(), 1_500);
    let changed = block_on(store.changed(factkeep_contract::CommitId(0), 5_000)).unwrap();
    assert_eq!(changed.upto, factkeep_contract::CommitId(3));
}

/// A question in parts must not mix what the store held before and after someone else's commit.
#[test]
fn every_part_of_a_large_question_asks_about_one_moment() {
    let moments = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&moments);
    let address = small(move |asked| {
        let ask: Value = serde_json::from_slice(&asked.body).unwrap();
        let answer = if asked.line.contains("/changed") {
            json!({"records": [], "unreadable": [], "upto": 7})
        } else {
            kept.lock().unwrap().push(ask["at"].clone());
            json!({"records": vec![Value::Null; ask["keys"].as_array().unwrap().len()]})
        };
        ("200 OK".into(), serde_json::to_vec(&answer).unwrap())
    });
    let store = RemoteStore::new(client(&address, "secret"));
    let keys: Vec<Key> = (0..2_500).map(|number| key(&format!("many/{number}"))).collect();
    assert_eq!(block_on(store.get_many(&keys, At::Latest)).unwrap().len(), 2_500);
    assert_eq!(*moments.lock().unwrap(), vec![json!({"commit": 7}); 3]);
}

/// Whoever follows a server must hear of a fact that it cannot read, or they miss it for ever.
#[test]
fn a_damaged_fact_is_named_by_the_server() {
    let lost = json!({"key": "team/spend", "problem": "its row is damaged"});
    // The server answers in parts, and tells it only in the second.
    let address = small(move |asked| {
        let ask: Value = serde_json::from_slice(&asked.body).unwrap();
        let answer = match ask["after"].as_u64().unwrap() {
            0 => json!({"records": [], "unreadable": [], "upto": 7}),
            _ => json!({"records": [], "unreadable": [lost], "upto": 9}),
        };
        ("200 OK".into(), serde_json::to_vec(&answer).unwrap())
    });
    let store = RemoteStore::new(client(&address, "secret"));
    let changed = block_on(store.changed(factkeep_contract::CommitId(0), 10)).unwrap();
    assert_eq!(changed.upto, factkeep_contract::CommitId(9));
    assert_eq!((changed.unreadable.len(), &changed.unreadable[0].key), (1, &key("team/spend")));
}
