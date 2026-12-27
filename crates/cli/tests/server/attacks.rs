use std::io::{Read, Write};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::client::{Answer, Folder, HELLO, Server};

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
        (
            "/v1/team/ask_page",
            json!({"page": {"key": key, "version": 1}, "for": "agents/x", "question": "x"}),
        ),
        ("/v1/team/reply", json!({"held": held, "text": "x"})),
        ("/v1/team/under", json!({"page": key})),
        ("/v1/team/keep", json!({"question": task, "saw": 1, "page": 1, "text": "x"})),
        ("/v1/team/make_work", json!({"question": task, "saw": 1, "title": "x", "goal": "x"})),
        ("/v1/team/close", json!({"question": task, "saw": 1})),
        ("/v1/team/outbox", json!({})),
        ("/v1/team/agents", json!({})),
        ("/v1/team/today", json!({})),
        ("/v1/team/seen", json!({"upto": 0})),
        ("/v1/team/journal", json!({})),
        ("/v1/team/beginning", json!({})),
        ("/v1/team/member", json!({"agent": "agents/x", "stands": "team"})),
        ("/v1/team/tips", json!({})),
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

fn begin(
    server: &crate::client::Server,
    method: &str,
    path: &str,
    more: &str,
    body: &[u8],
    now: usize,
) -> std::net::TcpStream {
    let mut stream = server.connect();
    let length = body.len();
    let head = format!(
        "{method} {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n{more}Content-Length: {length}\r\n\r\n"
    );
    stream.write_all(&[head.as_bytes(), &body[..now]].concat()).unwrap();
    stream
}

/// Scenario: server: A key ends while its request is still coming
#[test]
fn a_key_that_ends_meanwhile_writes_nothing() {
    let folder = Folder::new();
    let (id, agent) = folder.key("acme", "agents/writer", "work");
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let (bytes, sha) = HELLO;
    let fact = json!({"value": 1, "kind": "observed", "status": "proposed"});
    let commit = json!({"writes": [{"key": "team/late", "fact": fact}], "expected": [{"key": "team/late"}]});
    let commit = commit.to_string().into_bytes();
    let own = format!("Authorization: Bearer {agent}\r\n");
    let file = format!("/v1/files/{sha}");
    let asks = [("POST", "/v1/store/commit", &commit[..]), ("PUT", &file, bytes)];
    let open: Vec<_> =
        asks.iter().map(|(method, path, body)| begin(&server, method, path, &own, body, 5)).collect();
    thread::sleep(Duration::from_millis(300));
    crate::client::said(&["server", "key", "end", &id, "--dir", folder.text()]);
    thread::sleep(Duration::from_millis(1200));
    for (mut stream, (_, path, body)) in open.into_iter().zip(asks) {
        stream.write_all(&body[5..]).unwrap();
        assert_eq!(Answer::read(stream, false).unwrap().status, 401, "{path}");
    }
    let found = server.post(&person, "/v1/store/get", &json!({"keys": ["team/late"]})).json();
    assert_eq!(found["records"], json!([null]));
    server.with(&person, "GET", &file, b"").is(404);
}

/// Scenario: server: A request is cheap to send and dear to answer
#[test]
fn dear_requests_are_refused() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let tasks: Vec<_> = (0..6_000)
        .map(|number| json!({"name": format!("t{number}"), "title": "x", "goal": "x", "after": [format!("t{}", number + 1)]}))
        .collect();
    let start = Instant::now();
    server.post(&key, "/v1/team/assign", &json!({"tasks": tasks})).refused(400, "invalid");
    assert_eq!(server.tool(&key, "assign", &json!({"tasks": tasks})).unwrap_err()["code"], "invalid");
    let facts: Vec<_> = (0..1_001).map(|number| json!({"key": format!("a/{number}"), "value": 1})).collect();
    let refused = server.tool(&key, "write", &json!({"changes": facts})).unwrap_err();
    assert!(refused["code"] == "invalid" && refused["message"].to_string().contains("in parts"), "{refused}");
    assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());

    server.write(&key, "team/a", &json!(1), "supported").is(200);
    let large = json!("x".repeat(7 * 1024 * 1024));
    let keys: Vec<_> = (0..10).map(|number| format!("large/{number}")).collect();
    keys.iter().for_each(|key_of| drop(server.write(&key, key_of, &large, "supported").is(200)));
    server.post(&key, "/v1/store/get", &json!({"keys": keys})).refused(413, "too_large");
    server.post(&key, "/v1/store/history", &json!({"keys": keys})).refused(413, "too_large");
    server.post(&key, "/v1/store/get", &json!({"keys": keys[..2]})).is(200);
    let again = vec![&keys[0]; 1000];
    server.post(&key, "/v1/store/get", &json!({"keys": again})).refused(413, "too_large");
    // Whoever follows gets the rest with the next question.
    let part = server.post(&key, "/v1/store/changed", &json!({"after": 0, "limit": 1000})).is(200).json();
    let seen = part["records"].as_array().unwrap().len();
    let rest = json!({"after": part["upto"], "limit": 1000});
    let rest = server.post(&key, "/v1/store/changed", &rest).is(200).json();
    assert_eq!(seen + rest["records"].as_array().unwrap().len(), 11);
}

/// Someone without a key can send only a small form, and only for a moment.
#[test]
fn a_form_is_small_and_quick() {
    let folder = Folder::new();
    let server = folder.serve();
    let origin = "Origin: http://x\r\n";
    let body = [b'x'; 5_000];
    let huge = begin(&server, "POST", "/sign-in", origin, &body, 0);
    assert_eq!(Answer::read(huge, false).unwrap().status, 413);
    let start = Instant::now();
    let slow = begin(&server, "POST", "/sign-in", origin, &body[..100], 10);
    assert_eq!(Answer::read(slow, false).unwrap().status, 429);
    assert!(start.elapsed() < Duration::from_secs(8), "{:?}", start.elapsed());
}

/// Downloads that nobody takes hold no more than the places of their own key.
#[test]
fn downloads_have_a_limit_for_each_key() {
    let folder = Folder::new();
    let reader = folder.key("acme", "people/ana", "work").1;
    let other = folder.key("acme", "people/bo", "work").1;
    let server = folder.serve();
    let bytes = vec![7_u8; 20 * 1024 * 1024];
    let sha = "92bfec7ec8cf2f28a714e46dcce73e643a632e5613aea37245cf56c9689f9ff9";
    let path = format!("/v1/files/{sha}");
    server.with(&reader, "PUT", &path, &bytes).is(201);
    let own = format!("Authorization: Bearer {reader}\r\n");
    let held: Vec<_> = (0..64).map(|_| begin(&server, "GET", &path, &own, b"", 0)).collect();
    thread::sleep(Duration::from_millis(1500));
    server.with(&reader, "GET", &path, b"").refused(429, "busy");
    assert_eq!(server.with(&other, "GET", &path, b"").is(200).body.len(), bytes.len());
    drop(held);
}

/// One document that names a file again and again does not make the server read it again and again.
#[test]
fn a_document_shows_only_its_first_files() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let (bytes, sha) = HELLO;
    server.with(&key, "PUT", &format!("/v1/files/{sha}"), bytes).is(201);
    let file = |number: usize| (format!("{number}.txt"), json!({"sha256": sha, "size": 10}));
    let files: serde_json::Map<_, _> = (0..50).map(file).collect();
    let made = |body: Value| json!({"_artifact": {"title": "x", "body": body}});
    server.write(&key, "sources/many", &made(json!({"folder": files})), "supported").is(200);
    // What is no artifact, though it says so, is not kept.
    server.write(&key, "sources/odd", &made(json!({"files": files})), "supported").refused(403, "forbidden");
    let read = server.tool(&key, "read", &json!({"key": "sources/many"})).unwrap();
    let shown = read["files"].as_array().unwrap();
    let texts = shown.iter().filter(|file| file["text"].is_string()).count();
    assert_eq!((shown.len(), texts), (50, 20), "{read}");
}

/// Scenario: server: Clients without a key take every place
#[cfg(unix)]
#[test]
fn clients_without_a_key_keep_nobody_out() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = Server::small(&folder.path);
    let quick = |ask: &dyn Fn()| {
        let start = Instant::now();
        ask();
        assert!(start.elapsed() < Duration::from_secs(2), "{:?}", start.elapsed());
    };
    thread::scope(|scope| {
        // Whoever has shown a good key keeps their place, however long they wait.
        let wait = scope.spawn(|| server.post(&agent, "/v1/team/inbox", &json!({"wait": 50})).is(200).json());
        thread::sleep(Duration::from_millis(500));
        let mut half = Vec::new();
        for _ in 0..3 {
            for _ in 0..40 {
                let mut stream = server.connect();
                let _ = stream.write_all(b"GET /healthz HTTP/1.1\r\nHost: x\r\n");
                half.push(stream);
            }
            quick(&|| drop(server.ask("GET", "/healthz", &[], b"").is(200)));
            quick(&|| drop(server.with(&person, "GET", "/v1/me", b"").is(200)));
        }
        assert!(!wait.is_finished());
        let task = json!({"tasks": [{"name": "one", "title": "One", "goal": "Do it"}]});
        server.post(&person, "/v1/team/assign", &task).is(200);
        assert_eq!(wait.join().unwrap()["ready_total"], 1);
    });
}

/// Scenario: server: A client is slow
#[test]
fn a_new_client_must_say_soon_what_it_wants() {
    let folder = Folder::new();
    let server = folder.serve();
    let start = Instant::now();
    let mut stream = server.connect();
    stream.write_all(b"GET /healthz HTTP/1.1\r\n").unwrap();
    let mut rest = Vec::new();
    let _ = stream.read_to_end(&mut rest);
    assert!((4..8).contains(&start.elapsed().as_secs()), "{:?}", start.elapsed());
}

/// The first request has a limit of its own, so this one asks something first.
///
/// Scenario: server: A client is slow
#[test]
fn a_known_client_must_go_on_soon_too() {
    let folder = Folder::new();
    let server = folder.serve();
    let mut stream = server.connect();
    stream.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
    stream.write_all(b"GET /healthz HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
    assert!(stream.read(&mut [0; 1024]).unwrap() > 0);
    let start = Instant::now();
    stream.write_all(b"GET /healthz HTTP/1.1\r\n").unwrap();
    let ended = stream.read_to_end(&mut Vec::new());
    assert!(ended.is_ok() && (8..15).contains(&start.elapsed().as_secs()), "{ended:?} {:?}", start.elapsed());
}

/// Scenario: server: Clients without a key take every place
#[cfg(unix)]
#[test]
fn the_oldest_client_without_a_key_makes_room() {
    let folder = Folder::new();
    let server = Server::small(&folder.path);
    let silent: Vec<_> = (0..16).map(|_| server.connect()).collect();
    let mut honest = server.connect();
    honest.write_all(b"GET /healthz HTTP/1.1\r\nHost: x\r\n").unwrap();
    let more: Vec<_> = (0..5).map(|_| server.connect()).collect();
    server.ask("GET", "/healthz", &[], b"").is(200);
    honest.write_all(b"Connection: close\r\n\r\n").unwrap();
    Answer::read(honest, false).expect("a client that came after the silent ones was cut off").is(200);
    drop((silent, more));
}

/// Scenario: server: A request is cheap to send and dear to answer
#[test]
fn a_long_list_in_a_task_is_refused_at_once() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let many = |number: usize| (0..number).map(|number| json!(format!("t{number}"))).collect::<Vec<_>>();
    let task =
        |field: &str, list: Vec<Value>| json!({"name": "a", "title": "A", "goal": "Do it", field: list});
    let inputs = (0..100_000).map(|number| json!({"key": format!("a/t{number}")})).collect();
    for task in [task("after", many(100_000)), task("locks", many(100_000)), task("inputs", inputs)] {
        let time = |asks: Value| {
            let start = Instant::now();
            server.post(&key, "/v1/team/assign", &asks).refused(400, "invalid");
            start.elapsed()
        };
        // Sending and reading some megabytes takes as long as the computer is busy. This one ends right after that.
        let only_read = time(json!({"tasks": [task], "unknown": 1}));
        let took = time(json!({"tasks": [task]}));
        assert!(took < only_read + Duration::from_millis(1_000), "{took:?}, and {only_read:?} to read it");
    }
}

/// Scenario: identity: An agent takes a rule away
/// Scenario: identity: A page would leave its space
#[test]
fn a_move_goes_around_no_right() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "approve").1;
    let agent = folder.key("acme", "agents/writer", "work").1;
    let other = folder.key("beta", "people/bo", "approve").1;
    let server = folder.serve();
    for name in ["handbook/prices", "plan", "good", "bad"] {
        server.write(&person, name, &json!(name), "proposed").is(200);
    }
    server.write(&other, "secret", &json!("zebra"), "proposed").is(200);
    let judge = |name: &str, act: &str| {
        let ask = json!({"key": name, "saw": 1, "act": act, "text": "I looked"});
        server.post(&person, "/v1/team/review", &ask).is(200);
    };
    judge("plan", "comment");
    judge("good", "approve");
    judge("bad", "refuse");
    let fact = |key: &str, name: &str| {
        let found = server.post(key, "/v1/store/get", &json!({"keys": [name]})).is(200).json();
        let fact = found["records"][0]["fact"].clone();
        // Of a page that is not there, someone can only guess what it says.
        if fact.is_null() { json!({"value": 1, "kind": "asserted", "status": "proposed"}) } else { fact }
    };
    let commit = |key: &str, moves: &[(&str, &str)]| {
        let write = |(from, to): &(&str, &str)| json!({"key": to, "from": from, "fact": fact(&person, from)});
        let seen = |(from, to): &(&str, &str)| [json!({"key": from, "version": 1}), json!({"key": to})];
        let writes: Vec<Value> = moves.iter().map(write).collect();
        let expected: Vec<Value> = moves.iter().flat_map(seen).collect();
        server.post(key, "/v1/store/commit", &json!({"writes": writes, "expected": expected}))
    };
    let state = || server.post(&person, "/v1/store/changed", &json!({"after": 0, "limit": 1000})).json();
    let before = state();
    let said = "sys/reviews/plan/c1";
    for moves in [
        &[("handbook/prices", "prices")][..],
        &[("good", "best"), ("sys/reviews/good/decision", "sys/reviews/best/decision")],
        &[("plan", "handbook/plan"), (said, "sys/reviews/handbook/plan/c1")],
        &[("plan", "agents/seller/plan"), (said, "sys/reviews/agents/seller/plan/c1")],
        &[("sys/reviews/good/decision", "sys/reviews/plan/decision")],
        &[("sys/reviews/good/decision", "mine")],
        &[("plan", "sys/reviews/good/c2")],
    ] {
        commit(&agent, moves).refused(403, "forbidden");
        assert_eq!(state(), before, "{moves:?}");
    }
    // What was said cannot say something else on the way, whoever carries it.
    let changed = |key: &str, from: &str, to: &str, last: &str, change: &dyn Fn(&mut Value)| {
        let mut said = fact(&person, &format!("sys/reviews/{from}/{last}"));
        change(&mut said);
        let (old, new) = (format!("sys/reviews/{from}/{last}"), format!("sys/reviews/{to}/{last}"));
        let writes = json!([{"key": to, "from": from, "fact": fact(&person, from)},
            {"key": new, "from": old, "fact": said}]);
        let expected =
            json!([{"key": from, "version": 1}, {"key": to}, {"key": old, "version": 1}, {"key": new}]);
        server.post(key, "/v1/store/commit", &json!({"writes": writes, "expected": expected}))
    };
    let approves = |said: &mut Value| said["value"]["_review"]["act"] = json!("approve");
    let speaks = |said: &mut Value| said["text"] = json!("I agree");
    for key in [&agent, &person] {
        for refused in [
            changed(key, "plan", "old/plan", "c1", &speaks),
            changed(key, "plan", "old/plan", "c1", &approves),
            changed(key, "bad", "fine", "decision", &approves),
        ] {
            assert!(
                refused.status >= 400 && refused.text().contains("must say what it said"),
                "{}",
                refused.text()
            );
        }
        assert_eq!(state(), before);
    }
    // Nobody leaves behind what was said.
    for key in [&agent, &person] {
        let left = commit(key, &[("plan", "old/plan")]);
        assert!(left.status >= 400 && left.text().contains(said), "{}", left.text());
    }
    assert_eq!(state(), before);
    // Another space has a page there, and nobody hears of it.
    let theirs = commit(&person, &[("secret", "found")]);
    let nowhere = commit(&person, &[("nothing", "found")]);
    assert_eq!(theirs.status, nowhere.status);
    assert_eq!(theirs.text().replace("secret", "nothing"), nowhere.text());

    commit(&agent, &[("plan", "old/plan"), (said, "sys/reviews/old/plan/c1")]).is(200);
    commit(&person, &[("handbook/prices", "prices")]).is(200);
    let found =
        server.post(&agent, "/v1/store/get", &json!({"keys": ["plan", "sys/reviews/old/plan/c1"]})).json();
    assert_eq!(found["records"][0]["key"], "old/plan");
    assert_eq!(found["records"][1]["fact"]["text"], "I looked");
}
