use std::io::{Read, Write};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::client::{Answer, Folder, HELLO};

/// Scenario: server: Two teams use one server
#[test]
fn no_way_leads_to_another_workspace() {
    let folder = Folder::new();
    let ours = folder.key("acme", "people/ana", "manage").1;
    let theirs = folder.key("beta", "people/bo", "manage").1;
    let server = folder.serve();
    let (bytes, sha) = HELLO;
    server.with(&theirs, "PUT", &format!("/v1/files/{sha}"), bytes).is(201);
    server.write(&theirs, "plan/zebra", &json!("zebra price 7311"), "supported").is(200);
    server.write(&theirs, "sys/reviews/zebra", &json!("zebra"), "supported").is(200);
    // They have a task that someone works on, and one that anyone may claim.
    let task = |name: &str| json!({"name": name, "title": "zebra", "goal": "zebra", "inputs": [{"key": "plan/zebra"}]});
    let asked =
        server.post(&theirs, "/v1/team/assign", &json!({"tasks": [task("one"), task("two")]})).is(200);
    let task = asked.json()["tasks"][0].clone();
    let held = server.post(&theirs, "/v1/team/claim", &json!({"task": task})).is(200).json()["held"].clone();
    let all = json!({"page": {"limit": 1000}});
    let state = |key: &str| server.post(key, "/v1/store/changed", &json!({"after": 0, "limit": 1000})).json();
    let before = state(&theirs);

    let key = json!("plan/zebra");
    let asks = [
        ("/v1/store/get", json!({"keys": [key]})),
        ("/v1/store/history", json!({"keys": [key]})),
        ("/v1/store/scan", all.clone()),
        ("/v1/store/changed", json!({"after": 0, "limit": 1000})),
        ("/v1/store/scan", json!({"scope": "../beta", "page": {"limit": 9}})),
        ("/v1/store/scan", json!({"workspace": "beta", "page": {"limit": 9}})),
        ("/v1/team/inbox", json!({})),
        ("/v1/team/claim", json!({"task": task})),
        ("/v1/team/claim", json!({})),
        ("/v1/team/renew", json!({"held": held})),
        ("/v1/team/push", json!({"held": held, "note": "x"})),
        ("/v1/team/ask", json!({"held": held, "question": "x"})),
        ("/v1/team/answer", json!({"task": task, "saw": 2, "text": "x", "drop": true})),
        ("/v1/team/give_up", json!({"held": held, "note": "x"})),
        ("/v1/team/outbox", json!({})),
        ("/v1/team/task", json!({"task": task})),
        ("/v1/team/board", json!({})),
        ("/v1/team/changed", json!({"since": 0})),
    ];
    let clean = |what: &str, text: &str| {
        // What we sent may come back in a refusal. Anything more is theirs.
        assert!(
            !text.contains("7311") && !text.contains("hello") && !text.contains("people/bo"),
            "{what}: {text}"
        );
    };
    for (path, ask) in &asks {
        let answer = server.post(&ours, path, ask);
        clean(path, &answer.text());
        assert!(answer.status != 200 || !answer.text().contains("zebra"), "{path}: {}", answer.text());
    }
    let named = [("Authorization", format!("Bearer {ours}"))];
    for (name, value) in [("X-Factkeep-Workspace", "beta"), ("X-Workspace", "beta"), ("Host", "beta")] {
        let headers = [(named[0].0, named[0].1.as_str()), (name, value)];
        assert_eq!(server.ask("GET", "/v1/me?workspace=beta", &headers, b"").json()["workspace"], "acme");
    }
    for method in ["GET", "HEAD"] {
        server.with(&ours, method, &format!("/v1/files/{sha}"), b"").is(404);
    }

    let tools = server.rpc(&ours, "tools/list", &json!({})).json();
    let tools: Vec<String> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().into())
        .collect();
    assert!(tools.len() >= 12, "{tools:?}");
    for tool in &tools {
        for given in [
            json!({}),
            json!({"key": key}),
            json!({"keys": [key]}),
            json!({"words": "zebra"}),
            json!({"scope": "plan"}),
            json!({"key": key, "version": 1}),
            json!({"key": key, "file": sha}),
            json!({"task": task}),
            json!({"key": task}),
            json!({"tasks": [{"name": "x", "title": "x", "goal": "x", "after": [task]}]}),
            json!({"held": held, "note": "x", "done": true}),
            json!({"held": held, "do": "renew"}),
        ] {
            let said = server.tool(&ours, tool, &given);
            clean(tool, &format!("{said:?}"));
        }
    }
    assert_eq!(server.tool(&ours, "find", &json!({})).unwrap()["facts"], json!([]));

    // The same name in both is two facts, and naming a file of theirs is refused.
    server.write(&ours, "plan/zebra", &json!("ours"), "supported").is(200);
    let file = json!({"name": "a", "media": "b", "bytes": {"outside": {"sha256": sha, "size": 10}}});
    let value = json!({"_artifact": {"title": "A", "body": {"file": file}}});
    server.write(&ours, "reports/a", &value, "supported").refused(403, "forbidden");
    assert_eq!(state(&theirs), before);
}

/// Scenario: server: A client is slow
#[test]
fn slow_clients_are_cut_off() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let start = Instant::now();
    // More than the turns of one key, and only one byte a second.
    let heads: Vec<_> = (0..150).map(|_| server.connect()).collect();
    let bodies: Vec<_> = (0..20)
        .map(|_| {
            let mut stream = server.connect();
            let head = format!(
                "POST /v1/store/get HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {key}\r\nContent-Length: 1000\r\n\r\n"
            );
            stream.write_all(head.as_bytes()).unwrap();
            stream
        })
        .collect();
    let drip = |streams: Vec<std::net::TcpStream>, byte: &'static [u8]| {
        thread::spawn(move || {
            let mut open: Vec<_> =
                streams.into_iter().inspect(|stream| stream.set_nonblocking(true).unwrap()).collect();
            while !open.is_empty() && start.elapsed() < Duration::from_secs(50) {
                open.retain_mut(|stream| {
                    let _ = stream.write(byte);
                    // The end, or an answer that says it was too slow.
                    matches!(stream.read(&mut [0; 64]), Err(error) if error.kind() == std::io::ErrorKind::WouldBlock)
                });
                thread::sleep(Duration::from_secs(1));
            }
            (open.len(), start.elapsed())
        })
    };
    let drips = [drip(heads, b"G"), drip(bodies, b" ")];
    while drips.iter().any(|drip| !drip.is_finished()) {
        let asked = Instant::now();
        server.with(&key, "GET", "/v1/me", b"").is(200);
        assert!(asked.elapsed() < Duration::from_secs(2), "others wait: {:?}", asked.elapsed());
        thread::sleep(Duration::from_millis(500));
    }
    for drip in drips {
        let (open, took) = drip.join().unwrap();
        assert!(open == 0 && took < Duration::from_secs(40), "{open} are still open after {took:?}");
    }
}

/// Scenario: server: A body is huge
#[test]
fn a_huge_body_is_refused() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let start = |path: &str, more: &str| {
        let mut stream = server.connect();
        let head = format!(
            "POST {path} HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {key}\r\nContent-Type: application/json\r\n\
             Accept: application/json, text/event-stream\r\n{more}\r\n"
        );
        stream.write_all(head.as_bytes()).unwrap();
        stream
    };
    for path in ["/v1/store/commit", "/v1/team/push", "/mcp"] {
        // It says 8 GB and sends nothing, and still hears at once.
        Answer::read(start(path, "Content-Length: 8000000000\r\n"), false).unwrap().refused(413, "too_large");
        let mut stream = start(path, "Transfer-Encoding: chunked\r\n");
        let piece = [b"100000\r\n".as_slice(), &vec![b' '; 0x10_0000], b"\r\n"].concat();
        let sent = (0..64).take_while(|_| stream.write_all(&piece).is_ok()).count();
        assert!(sent < 64, "{path}: the server took 64 MB");
        if let Some(answer) = Answer::read(stream, false) {
            answer.refused(413, "too_large");
        }
    }
    let mut deep = String::new();
    (0..100_000).for_each(|_| deep.push('['));
    server.with(&key, "POST", "/v1/store/get", deep.as_bytes()).refused(400, "invalid");
    let many: Vec<Value> = (0..1001).map(|number| json!(format!("a/{number}"))).collect();
    server.post(&key, "/v1/store/get", &json!({"keys": many})).refused(400, "invalid");
    server.post(&key, "/v1/store/scan", &json!({"page": {"limit": 1001}})).refused(400, "invalid");
    let long = "x".repeat(200_000);
    let answer = server.ask("GET", "/v1/me", &[("X-Long", &long)], b"");
    assert_eq!(answer.status, 431);
}
