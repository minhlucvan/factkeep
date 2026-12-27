//! A program and a server that were not made at the same time.

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::TcpListener;
use std::thread;

use serde_json::{Value, json};

use crate::client::{Folder, commit};
use crate::commands::{Someone, err};

const NUMBER: &str = "X-Factkeep-Protocol";

/// Scenario: one-interface: An old program comes
/// Scenario: one-interface: The server is older than the program
#[test]
fn a_number_that_the_server_does_not_speak() {
    let folder = Folder::new();
    let key = format!("Bearer {}", folder.key("acme", "people/ana", "approve").1);
    let server = folder.serve();
    let write = |number: Option<&str>| {
        let mut headers = vec![("Authorization", &*key)];
        headers.extend(number.map(|number| (NUMBER, number)));
        let body = commit("a", &json!(1), "proposed").to_string();
        server.ask("POST", "/v1/store/commit", &headers, body.as_bytes())
    };
    for (number, code, words) in [
        ("0", "old_client", "update"),
        ("2", "old_server", "the person who runs"),
        ("new", "invalid", "number"),
        ("", "invalid", "number"),
    ] {
        let refused = write(Some(number));
        refused.refused(400, code);
        assert!(refused.json()["message"].as_str().unwrap().contains(words), "{}", refused.text());
        if code != "invalid" {
            assert_eq!(refused.json()["protocols"], json!([1]));
        }
        assert_eq!(refused.header(NUMBER), Some("1"));
    }
    // Nothing was written, or the last of these would be a conflict. One without a number is served like the newest.
    write(None).is(200);
    // It is refused before anything else is looked at, so also where no key is needed.
    server.ask("POST", "/v1/join", &[(NUMBER, "0")], b"").refused(400, "old_client");
    server.ask("GET", "/", &[(NUMBER, "0")], b"").refused(400, "old_client");
}

#[test]
fn each_answer_has_the_number() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let health = server.ask("GET", "/healthz", &[], b"").is(200);
    assert_eq!(health.json(), json!({"ok": true, "protocol": 1}));
    let me = server.with(&key, "GET", "/v1/me", b"").is(200);
    assert_eq!(me.json()["protocol"], 1);
    for answer in [
        health,
        me,
        server.ask("GET", "/v1/me", &[], b"").is(401),
        server.with(&key, "GET", "/v1/nothing", b"").is(404),
        server.ask("GET", "/", &[("Accept", "text/html")], b"").is(200),
    ] {
        assert_eq!(answer.header(NUMBER), Some("1"), "{}", answer.head);
    }
}

/// Answers every request with this, and gives the head of the first one.
fn a_server_that_says(said: Value) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let served = thread::spawn(move || {
        let stream = listener.accept().unwrap().0;
        let mut reader = BufReader::new(&stream);
        let lines = reader.by_ref().lines().map(Result::unwrap);
        let asked: Vec<String> = lines.take_while(|line| !line.is_empty()).collect();
        // Whoever closes before all is read cuts the line, and the answer can be lost with it.
        let length = asked.iter().find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length").then(|| value.trim().parse().unwrap())
        });
        std::io::copy(&mut reader.take(length.unwrap_or(0)), &mut std::io::sink()).unwrap();
        let body = said.to_string();
        let head = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n";
        write!(&stream, "{head}Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        asked.join("\n").to_ascii_lowercase()
    });
    (address, served)
}

/// Scenario: one-interface: Something was only added
#[test]
fn a_new_field_disturbs_nobody() {
    let you = json!({"name": "agents/writer", "role": "work", "instance": "one", "chosen": true, "new": 1});
    let line = json!({
        "key": "sys/tasks/1", "version": 1, "title": "Count", "asked_by": "people/ana",
        "state": {"claimed": {"by": "agents/writer", "instance": "one", "until": "2026-03-01T09:30:00Z", "new": 1}},
        "changed_at": "2026-03-01T09:00:00Z", "new": {"more": []},
    });
    let (address, served) =
        a_server_that_says(json!({"you": you, "holds": [line], "ready": [], "ready_total": 0, "new": "x"}));
    let someone = Someone::new()
        .with("FACTKEEP_STORE", &address)
        .with("FACTKEEP_KEY", "fk_test")
        .with("FACTKEEP_INSTANCE", "one");
    let output = someone.run(&["inbox"]);
    assert!(output.status.success(), "{}", err(&output));
    let said = String::from_utf8(output.stdout).unwrap();
    assert!(said.contains("claimed by agents/writer until 2026-03-01T09:30:00Z"), "{said}");
    let asked = served.join().unwrap();
    assert!(asked.contains("x-factkeep-protocol: 1"), "{asked}");
}
