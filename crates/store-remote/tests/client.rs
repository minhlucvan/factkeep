//! Where a key may go, and what is said when a server does not do what it should.

#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use common::{client, real, small};
use factkeep_conformance::{TestClock, block_on};
use factkeep_contract::{
    At, Author, CommitId, Expected, Fact, Key, Kind, Page, Status, Store, StoreError, Write,
};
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
    let write = Write::new(key("a"), Fact::new(1, Kind::Observed, Status::Proposed));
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
    let write = Write::new(key("a"), Fact::new(1, Kind::Observed, Status::Proposed));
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
        let write = |key: &Key| Write::new(key.clone(), Fact::new(1, Kind::Observed, Status::Proposed));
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
            json!({"records": [], "unreadable": [], "upto": 7, "last": 7})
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

/// Scenario: store: A changed fact cannot be read
#[test]
fn what_cannot_be_read_is_named_once_over_all_parts() {
    let record = |key: &str| {
        json!({"key": key, "version": 1, "commit": 7, "recorded_at": "2026-12-26T00:00:00.000Z",
            "by": {}, "fact": Fact::new(json!(1), Kind::Asserted, Status::Proposed)})
    };
    let bad = |key: &str| json!({"key": key, "problem": "it is torn"});
    let address = small(move |asked| {
        let ask: Value = serde_json::from_slice(&asked.body).unwrap();
        let answer = match ask["after"].as_u64().unwrap() {
            0 => {
                json!({"records": [record("a")], "unreadable": [bad("bad"), bad("mended")], "upto": 5, "last": 7})
            }
            5 => json!({"records": [record("mended")], "unreadable": [bad("bad")], "upto": 7, "last": 7}),
            _ => json!({"records": [], "unreadable": [bad("bad")], "upto": 7, "last": 7}),
        };
        ("200 OK".into(), serde_json::to_vec(&answer).unwrap())
    });
    let store = RemoteStore::new(client(&address, "secret"));
    let changed = block_on(store.changed(factkeep_contract::CommitId(0), 10)).unwrap();
    let keys: Vec<&str> = changed.records.iter().map(|record| record.key.as_str()).collect();
    assert_eq!(keys, ["a", "mended"]);
    let unreadable: Vec<&str> = changed.unreadable.iter().map(|one| one.key.as_str()).collect();
    assert_eq!(unreadable, ["bad"], "once, and not what was mended meanwhile");
}

/// Scenario: remote-store: Others write while many facts are read
#[test]
fn the_moment_of_a_large_question_is_found_while_others_write() {
    let address = small(move |asked| {
        let ask: Value = serde_json::from_slice(&asked.body).unwrap();
        let answer = if let Some(after) = ask["after"].as_u64() {
            assert!(after < 50, "it follows the writers without an end");
            json!({"records": [], "unreadable": [], "upto": after + 1, "last": after + 7})
        } else {
            assert_eq!(ask["at"], json!({"commit": 7}));
            json!({"records": vec![Value::Null; ask["keys"].as_array().unwrap().len()]})
        };
        ("200 OK".into(), serde_json::to_vec(&answer).unwrap())
    });
    let store = RemoteStore::new(client(&address, "secret"));
    let keys: Vec<Key> = (0..2_500).map(|number| key(&format!("many/{number}"))).collect();
    assert_eq!(block_on(store.get_many(&keys, At::Latest)).unwrap().len(), 2_500);
}

/// Scenario: remote-store: An answer would be too large
#[test]
fn an_answer_that_is_too_large_is_asked_for_in_parts() {
    let moments = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&moments);
    // It gives three facts at most, and never the one called `huge`.
    let address = small(move |asked| {
        let ask: Value = serde_json::from_slice(&asked.body).unwrap();
        let (status, answer) = if asked.line.contains("/changed") {
            ("200 OK", json!({"records": [], "unreadable": [], "upto": 7, "last": 7}))
        } else {
            let keys = ask["keys"].as_array().unwrap();
            if keys.len() > 3 || keys.contains(&json!("huge")) {
                ("413 Content Too Large", json!({"code": "too_large", "message": "ask for fewer keys"}))
            } else {
                kept.lock().unwrap().push(ask["at"].clone());
                let record = |key: &Value| {
                    json!({"key": key, "version": 1, "commit": 7, "recorded_at": "2026-12-26T00:00:00.000Z",
                        "by": {}, "fact": Fact::new(json!(1), Kind::Asserted, Status::Proposed)})
                };
                ("200 OK", json!({"records": keys.iter().map(record).collect::<Vec<_>>()}))
            }
        };
        (status.into(), serde_json::to_vec(&answer).unwrap())
    });
    let store = RemoteStore::new(client(&address, "secret"));
    let mut keys: Vec<Key> = (0..10).map(|number| key(&format!("many/{number}"))).collect();
    let found = block_on(store.get_many(&keys, At::Latest)).unwrap();
    let found: Vec<Key> = found.into_iter().map(|record| record.unwrap().key).collect();
    assert_eq!(found, keys, "each answer in its place");
    let moments = std::mem::take(&mut *moments.lock().unwrap());
    assert!(moments.len() >= 4 && moments.iter().all(|at| *at == json!({"commit": 7})), "{moments:?}");
    keys.push(key("huge"));
    let error = block_on(store.get_many(&keys, At::Latest)).unwrap_err().to_string();
    assert!(error.contains("fewer keys"), "{error}");
}

/// Scenario: one-interface: Something was only added
#[test]
fn a_new_field_in_a_stored_shape_disturbs_nobody() {
    let fact = json!({"value": {"new": 1}, "kind": "observed", "status": "proposed", "new": 1,
                      "evidence": [{"source": "a", "new": 1}]});
    let record = json!({"key": "a", "version": 1, "commit": 1, "recorded_at": "2026-03-01T09:00:00Z",
                        "by": {"agent": "b", "new": 1}, "fact": fact, "new": {}});
    let address = small(move |asked| {
        let answer = if asked.line.contains("/v1/store/get") {
            ("200 OK", json!({"records": [record], "new": 1}))
        } else {
            let conflict = json!({"key": "a", "expected": 1, "actual": 2, "new": 1});
            (
                "409 Conflict",
                json!({"code": "conflict", "message": "m", "store": {"conflict": conflict}, "new": 1}),
            )
        };
        (answer.0.into(), answer.1.to_string().into_bytes())
    });
    let store = RemoteStore::new(client(&address, "secret"));
    let read = block_on(store.get_many(&[key("a")], At::Latest)).unwrap().remove(0).unwrap();
    assert_eq!(read.fact.value, json!({"new": 1}), "what someone wrote stays as it is");
    let write = Write::new(key("a"), Fact::new(json!(1), Kind::Observed, Status::Proposed));
    let refused = block_on(store.commit(vec![write], vec![], Author::default())).unwrap_err();
    assert!(matches!(refused, StoreError::Conflict { .. }), "{refused:?}");
}

/// What a server from before moves says, word for word.
///
/// Scenario: one-interface: Something was only added
/// A guess where the fact went could give a yes to another page.
#[test]
fn a_move_that_does_not_say_where_to_is_an_error() {
    let answer = |to: Option<&str>| {
        let mut left = json!({"key": "a", "version": 1, "commit": 2, "moved_at": "2026-12-27T09:00:00.000Z"});
        left.as_object_mut().unwrap().extend(to.map(|to| ("to".to_owned(), json!(to))));
        let record = json!({"key": "a", "version": 1, "commit": 1, "recorded_at": "2026-12-27T08:00:00.000Z",
            "fact": {"value": 1, "kind": "asserted", "status": "proposed"}, "addresses": [left]});
        let body = json!({"histories": [[record]]}).to_string().into_bytes();
        let address = small(move |_| ("200 OK".into(), body.clone()));
        let store = RemoteStore::new(client(&address, "secret"));
        block_on(store.history(&[key("a")], At::Latest))
    };
    assert_eq!(answer(Some("b")).unwrap()[0][0].now(), &key("b"));
    let error = answer(None).unwrap_err().to_string();
    assert!(error.contains("missing field `to`") && error.contains("of this version"), "{error}");
}

#[test]
fn an_older_server_refuses_a_move_and_says_why() {
    let address = small(|asked| {
        let ask: Value = serde_json::from_slice(&asked.body).unwrap();
        let write = ask["writes"][0].as_object().unwrap();
        let known = write.keys().all(|name| name == "key" || name == "fact");
        let (status, answer) = if known {
            ("200 OK", json!({"commit": 1, "recorded_at": "2026-12-26T00:00:00.000Z", "versions": [1]}))
        } else {
            let message = "the request is not right: unknown field `from`, expected `key` or `fact` at line 1 column 148";
            ("400 Bad Request", json!({"code": "invalid", "message": message}))
        };
        (status.into(), serde_json::to_vec(&answer).unwrap())
    });
    let store = RemoteStore::new(client(&address, "secret"));
    let fact = || Fact::new(json!(1), Kind::Asserted, Status::Proposed);
    let commit = |write: Write| {
        let seen = [Some(key("a")), Some(key("b"))].into_iter().flatten();
        let seen = seen.map(|key| Expected { key, version: None }).collect();
        block_on(store.commit(vec![write], seen, Author::default()))
    };
    // A write that uses nothing new looks as it always did, so both still work together.
    commit(Write::new(key("a"), fact())).unwrap();
    for write in [Write::new(key("b"), fact()).moved_from(key("a")), Write::new(key("b"), fact()).anew()] {
        let error = commit(write).unwrap_err().to_string();
        assert!(error.contains("update it first") && error.contains("wrote nothing"), "{error}");
    }
}

/// The news come in parts, and between two of them a fact moves.
#[test]
fn a_fact_that_moves_between_two_parts_is_told_once() {
    let address = small(|asked| {
        let ask: Value = serde_json::from_slice(&asked.body).unwrap();
        let record = |key: &str, commit: u64| {
            json!({"id": "F1-1-K9F2", "key": key, "version": 1, "commit": commit, "by": {},
                "recorded_at": "2026-12-26T00:00:00.000Z", "fact": Fact::new(json!(1), Kind::Asserted, Status::Proposed)})
        };
        let answer = match ask["after"].as_u64().unwrap() {
            0 => json!({"records": [record("old", 1)], "unreadable": [], "upto": 1, "last": 2}),
            1 => json!({"records": [record("new", 1)], "unreadable": [], "upto": 2, "last": 2}),
            _ => json!({"records": [], "unreadable": [], "upto": 2, "last": 2}),
        };
        ("200 OK".into(), serde_json::to_vec(&answer).unwrap())
    });
    let store = RemoteStore::new(client(&address, "secret"));
    let found = block_on(store.changed(CommitId(0), 10)).unwrap();
    let found: Vec<Key> = found.records.into_iter().map(|record| record.key).collect();
    assert_eq!(found, [key("new")]);
}
