//! An agent that a person took out of the team reads nothing, whichever way it asks.

use std::io::Write as _;
use std::thread;
use std::time::{Duration, Instant};

use factkeep_app::{Address, AnyStore, system_clock};
use factkeep_contract::{Author, Expected, Key, Member, Stands, Store as _, Write};
use pollster::block_on;
use serde_json::{Value, json};

use crate::client::{Answer, Folder, HELLO, Server};
use crate::commands::Someone;
use crate::news::{Open, save};
use crate::team::send;

const WRITER: &str = "agents/writer";
/// A page that nobody who is out may hear of.
const PAGE: &str = "notes/zebra";

fn place(server: &Server, person: &str, stands: &str) {
    server.post(person, "/v1/do/member.place", &json!({"agent": WRITER, "stands": stands})).is(200);
}

/// Refused with the reason, and with no word, key or number of the space.
fn is_out(what: &str, answer: &Answer) {
    let told = answer.text();
    assert_eq!((answer.status, answer.json()["code"].as_str()), (403, Some("out")), "{what}: {told}");
    let mut names: Vec<String> = answer.json().as_object().unwrap().keys().cloned().collect();
    names.sort();
    assert_eq!(names, ["code", "message"], "{what}: {told}");
    for word in ["zebra", "Zebra", "acme", "people/ana"] {
        assert!(!told.contains(word), "{what} names `{word}`: {told}");
    }
}

fn all_good(answers: &[Answer]) {
    for answer in answers {
        assert_eq!(answer.status, 200, "{}", answer.text());
    }
}

/// Every way in that needs a key, as `docs/openapi.json` has them, and the older ones that are not there.
fn ways() -> Vec<(String, String)> {
    let all: Value = serde_json::from_str(include_str!("../../../../docs/openapi.json")).unwrap();
    // `/v1/bytes` takes no key, only a secret of its own. `bytes_once` sees that it ends with the agent.
    let open = ["/healthz", "/v1/join", "/v1/join/wait", "/v1/openapi.json", "/v1/me", "/v1/bytes"];
    let mut ways = Vec::new();
    for (path, how) in all["paths"].as_object().unwrap() {
        if !open.contains(&path.as_str()) {
            let path = path.replace("{sha}", HELLO.1);
            ways.extend(how.as_object().unwrap().keys().map(|how| (how.to_uppercase(), path.clone())));
        }
    }
    assert!(ways.len() > 70, "{ways:?}");
    for path in ["/v1/team/inbox", "/v1/team/task", "/v1/team/journal", "/v1/team/changed", "/v1/members"] {
        ways.push(("POST".into(), path.into()));
    }
    ways.push(("GET".into(), "/v1/no-such-way".into()));
    ways
}

/// Scenario: agent-page: It reads after it was taken out
#[test]
fn an_agent_that_is_out_reads_nothing() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let by_hand = folder.key("acme", WRITER, "work").1;
    let elsewhere = folder.key("beta", WRITER, "work").1;
    let server = folder.serve();
    let secret = |made: Answer| made.is(200).json()["secret"].as_str().unwrap().to_owned();
    let computer = secret(server.post(&ana, "/v1/login/computer", &json!({})));
    // The key by hand has no owner, so a person takes the agent as theirs first.
    server.post(&ana, "/v1/login/agent", &json!({"as": WRITER})).is(200);
    let login = || secret(server.post(&computer, "/v1/login/agent", &json!({"as": WRITER})));
    let by_computer = login();
    save(&server, &ana, PAGE, "Zebra");
    let (bytes, sha) = HELLO;
    server.with(&ana, "PUT", &format!("/v1/files/{sha}"), bytes).is(201);
    let desk = Someone::logged_in(&server, &by_hand);

    let keys = json!({"keys": [PAGE]});
    let reads = |key: &str| {
        let file = server.with(key, "GET", &format!("/v1/files/{sha}"), b"");
        [server.post(key, "/v1/store/get", &keys), server.post(key, "/v1/store/history", &keys), file]
    };
    // Before, each of them reads.
    for key in [&by_hand, &by_computer] {
        all_good(&reads(key));
    }
    assert!(desk.run(&["get", PAGE]).status.success());

    place(&server, &ana, "out");
    let after = login();
    for (at, key) in [&by_hand, &by_computer, &after].into_iter().enumerate() {
        reads(key).iter().for_each(|answer| is_out("a read", answer));
        for method in ["initialize", "tools/list", "tools/call"] {
            let given = json!({"name": "read", "arguments": keys});
            is_out(method, &server.rpc(key, method, &given));
        }
        // Who it is, it may still ask, so that a program can say why it stops.
        assert_eq!(server.with(key, "GET", "/v1/me", b"").is(200).json()["name"], WRITER, "login {at}");
    }
    for (how, path) in ways() {
        let body: &[u8] = if how == "POST" { b"{}" } else { b"" };
        is_out(&format!("{how} {path}"), &server.with(&by_computer, &how, &path, body));
    }
    // The commands for facts know one word for all that is not allowed, and give the reason of the server.
    for (words, code) in [
        (&["get", PAGE][..], "forbidden"),
        (&["find", "zebra"], "forbidden"),
        (&["history", PAGE], "forbidden"),
        (&["explain", PAGE], "forbidden"),
        (&["check"], "forbidden"),
        (&["inbox"], "out"),
    ] {
        let refused = desk.refused_in(&desk.work, words);
        assert_eq!(refused["code"], code, "{words:?}: {refused}");
        let why = refused["message"].as_str().unwrap();
        assert!(why.contains("a person took `agents/writer` out of the team"), "{words:?}: {why}");
        assert!(!refused.to_string().contains("Zebra"), "{words:?}: {refused}");
    }

    // It holds for this space, and as long as it is out. A person is never out.
    server.post(&elsewhere, "/v1/store/get", &keys).is(200);
    all_good(&reads(&ana));
    // Whoever takes the decision back gives it its reading at once, with the same logins. It was the first one.
    let undo = |decided: u64| {
        let ask = json!({"agent": WRITER, "undo": decided});
        server.post(&ana, "/v1/do/member.place", &ask).is(200);
    };
    undo(1);
    for key in [&by_hand, &by_computer, &after] {
        all_good(&reads(key));
    }
    // A later one too. Its own page in the trash, or out of it again, says nothing about its place.
    save(&server, &ana, WRITER, "Writer");
    place(&server, &ana, "out");
    is_out("out again", &server.post(&by_hand, "/v1/store/get", &keys));
    for (saw, way) in [(1, "trash"), (2, "restore")] {
        server.post(&ana, &format!("/v1/do/page.{way}"), &json!({"key": WRITER, "saw": saw})).is(200);
        is_out(way, &server.post(&by_hand, "/v1/store/get", &keys));
    }
    undo(3);
    for key in [&by_hand, &by_computer, &after] {
        all_good(&reads(key));
    }
}

/// Scenario: agent-page: A request was open already
#[test]
fn what_was_open_ends_when_it_is_taken_out() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let agent = folder.key("acme", WRITER, "work").1;
    let server = folder.serve();
    let now = save(&server, &ana, PAGE, "Before");
    let mut line = Open::with_key(&server, &agent);
    line.is("hello");
    // The first half of a question is here, and the rest follows.
    let body = json!({"keys": [PAGE]}).to_string();
    let mut half = server.connect();
    send(&mut half, "POST", "/v1/store/get", &agent, body.len(), &body.as_bytes()[..5]);
    let ended = |answer: Answer| (answer, Instant::now());
    thread::scope(|scope| {
        let waits = [
            scope.spawn(|| ended(server.post(&agent, "/v1/team/inbox", &json!({"wait": 50})))),
            scope.spawn(|| {
                // It knows all until now, so it waits.
                ended(server.post(&agent, "/v1/team/changed", &json!({"since": now, "wait": 50})))
            }),
            scope.spawn(|| {
                let given = json!({"name": "inbox", "arguments": {"wait": 50}});
                ended(server.rpc(&agent, "tools/call", &given))
            }),
        ];
        thread::sleep(Duration::from_millis(700));
        assert!(waits.iter().all(|wait| !wait.is_finished()), "each of them waits");
        let start = Instant::now();
        place(&server, &ana, "out");
        save(&server, &ana, PAGE, "Zebra");
        half.write_all(&body.as_bytes()[5..]).unwrap();
        is_out("a question that came in two parts", &Answer::read(half, false).unwrap());
        for wait in waits {
            let (answer, at) = wait.join().unwrap();
            let told = answer.text();
            assert!(told.contains("\"out\"") || told.contains("\\\"out\\\""), "{told}");
            assert!(!told.contains("zebra") && !told.contains("Zebra"), "{told}");
            assert!(at - start < Duration::from_secs(2), "it went on for {:?}", at - start);
        }
        let last = line.next().unwrap();
        assert_eq!(last, json!({"event": "ended", "space": "acme"}));
        assert_eq!(line.next(), None, "nothing comes after the end");
        assert!(start.elapsed() < Duration::from_secs(4), "{:?}", start.elapsed());
    });
}

/// No bell rings in this server when another program writes, and it looks at the facts again only much later.
#[test]
fn whoever_waits_hears_of_it_from_another_program_too() {
    let folder = Folder::new();
    let agent = folder.key("acme", WRITER, "work").1;
    let server = folder.serve();
    thread::scope(|scope| {
        let wait = scope.spawn(|| {
            let answer = server.post(&agent, "/v1/team/inbox", &json!({"wait": 50}));
            (answer, Instant::now())
        });
        thread::sleep(Duration::from_millis(700));
        assert!(!wait.is_finished(), "it waits");
        let store = Address::Sqlite(folder.path.join("workspaces/acme/facts.db"));
        let store = AnyStore::open(&store, system_clock().unwrap()).unwrap();
        let at = "2026-12-28T09:00:00Z".parse().unwrap();
        let out = Member { stands: Stands::Out, by: "people/ana".into(), at };
        let place = Member::key(&Key::parse(WRITER).unwrap()).unwrap();
        let write = Write::new(place.clone(), out.fact());
        let start = Instant::now();
        block_on(store.commit(vec![write], vec![Expected { key: place, version: None }], Author::default()))
            .unwrap();
        let (answer, at) = wait.join().unwrap();
        is_out("a wait", &answer);
        assert!(at - start < Duration::from_secs(3), "it went on for {:?}", at - start);
    });
}
