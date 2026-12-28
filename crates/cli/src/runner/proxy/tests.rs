use std::sync::mpsc::{Receiver, channel};

use super::*;
use crate::runner::addresses::is_public;

const KEY: &str = "invented-model-key";
const LOGIN: &str = "Bearer fk_invented";
const ANSWER: &str = r#"{"usage": {"input_tokens": 10, "cache_read_input_tokens": 70, "output_tokens": 20}}"#;
const STREAM: &str = "event: message_start\ndata: {\"type\": \"message_start\", \"message\": {\"usage\": \
    {\"input_tokens\": 10, \"cache_read_input_tokens\": 70, \"output_tokens\": 1}}}\n\ndata: {\"type\": \
    \"message_delta\", \"usage\": {\"output_tokens\": 20}}\n\ndata: {\"type\": \"message_stop\"}\n\n";

/// A server that keeps each call it gets, and always says the same.
fn far(says: String) -> (String, Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let (tell, told) = channel();
    thread::spawn(move || {
        for caller in listener.incoming().flatten() {
            let mut from = BufReader::new(&caller);
            let (mut head, mut size) = (String::new(), 0);
            loop {
                let mut line = String::new();
                from.read_line(&mut line).unwrap();
                if let Some(length) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    size = length.trim().parse().unwrap();
                }
                head += &line;
                if line.trim().is_empty() {
                    break;
                }
            }
            let mut body = vec![0; size];
            from.read_exact(&mut body).unwrap();
            tell.send(head + &String::from_utf8(body).unwrap()).ok();
            (&caller).write_all(says.as_bytes()).ok();
        }
    });
    (address, told)
}

/// The next call that came to a server. If none comes, the test fails and does not wait.
fn next(told: &Receiver<String>) -> String {
    told.recv_timeout(Duration::from_secs(5)).unwrap()
}

fn said(status: u16, kind: &str, body: &str) -> String {
    format!("HTTP/1.1 {status} X\r\ncontent-type: {kind}\r\nconnection: close\r\n\r\n{body}")
}

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, part: &[u8]) -> io::Result<usize> {
        held(&self.0).extend_from_slice(part);
        Ok(part.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A proxy between the test, which is the agent, and two servers of its own.
struct World {
    place: tempfile::TempDir,
    at: SocketAddr,
    model: Receiver<String>,
    facts: Receiver<String>,
    log: Log,
}

const NOTHING: &str = "";

fn world(limit: u64, model_says: &str) -> World {
    world_in(tempfile::tempdir().unwrap(), limit, model_says, |_| true)
}

fn world_in(place: tempfile::TempDir, limit: u64, model_says: &str, may: May) -> World {
    let (model_at, model) = far(model_says.into());
    let facts_say =
        "HTTP/1.1 200 X\r\nmcp-session-id: s1\r\nset-cookie: a=b\r\nconnection: close\r\n\r\nfacts";
    let (facts_at, facts) = far(facts_say.into());
    let log = Log::default();
    let door = Door {
        hosts: vec!["localhost".into(), "a.example".into()],
        may,
        model: Forward::new(&format!("{model_at}/anthropic"), |_| true, vec![("x-api-key", KEY.into())])
            .unwrap(),
        facts: Forward::new(&facts_at, |_| true, vec![("authorization", LOGIN.into())]).unwrap(),
        limit,
        most_written: 100,
        used: place.path().join("used.json"),
        today: || "2026-12-28".into(),
        log: Mutex::new(Box::new(log.clone())),
        counting: Mutex::new(()),
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = listener.local_addr().unwrap();
    thread::spawn(move || serve(&listener, &Arc::new(door)));
    World { place, at, model, facts, log }
}

fn say_to(at: SocketAddr, bytes: &str) -> String {
    let mut to = TcpStream::connect(at).unwrap();
    to.write_all(bytes.as_bytes()).unwrap();
    let mut all = Vec::new();
    to.read_to_end(&mut all).ok();
    String::from_utf8_lossy(&all).into_owned()
}

fn written(line: &str, headers: &str, body: &str) -> String {
    format!("{line} HTTP/1.1\r\nhost: proxy\r\n{headers}content-length: {}\r\n\r\n{body}", body.len())
}

impl World {
    /// Says these bytes, and gives all that comes back.
    fn say(&self, bytes: &str) -> String {
        say_to(self.at, bytes)
    }

    fn call(&self, line: &str, headers: &str, body: &str) -> String {
        self.say(&written(line, headers, body))
    }

    fn ask(&self) -> String {
        self.call("POST /model/v1/messages", NOTHING, r#"{"max_tokens": 50}"#)
    }

    fn used(&self) -> u64 {
        // The answer is with the agent a moment before the count is written.
        let read = || read_used(&std::fs::read(self.place.path().join("used.json")).ok()?);
        let mut last = None;
        for _ in 0..20 {
            thread::sleep(Duration::from_millis(10));
            last = read();
        }
        last.unwrap().tokens
    }
}

/// `{"max_tokens":50}` has 17 bytes, and 50 tokens may be written.
const ASIDE: u64 = 67;

#[test]
fn the_key_is_added_here_and_comes_back_nowhere() {
    let world = world(1000, &said(200, "application/json", ANSWER));
    let headers = "X-Api-Key: mine\r\nAuthorization: Bearer mine\r\nCookie: a=b\r\nanthropic-version: 1\r\n";
    let answer = world.call("POST /model/v1/messages", headers, r#"{"max_tokens": 50, "secret": "prompt"}"#);
    assert!(answer.starts_with("HTTP/1.1 200") && answer.ends_with(ANSWER), "{answer}");
    let got = next(&world.model);
    assert!(got.starts_with("POST /anthropic/v1/messages HTTP/1.1"), "{got}");
    assert!(got.contains(KEY) && got.contains("anthropic-version: 1"), "{got}");
    assert!(!got.contains("mine") && !got.to_lowercase().contains("cookie"), "{got}");
    world.used();
    let log = String::from_utf8(held(&world.log.0).clone()).unwrap();
    assert!(log.contains(r#""tokens":100"#), "{log}");
    assert!(!answer.contains(KEY) && !log.contains(KEY) && !log.contains("prompt"), "{log}");
}

#[test]
fn a_wrong_key_is_not_repeated() {
    let world =
        world(1000, &said(401, "application/json", r#"{"error": "key invented-model-key is wrong"}"#));
    let answer = world.ask();
    assert!(answer.starts_with("HTTP/1.1 401") && !answer.contains(KEY), "{answer}");
}

#[test]
fn the_login_is_added_here_and_only_one_place_answers() {
    let world = world(1000, NOTHING);
    let headers = "authorization: Bearer mine\r\nmcp-session-id: s0\r\nx-factkeep-instance: other\r\n";
    let answer = world.call("POST /mcp", headers, "{}");
    assert!(answer.contains("mcp-session-id: s1") && answer.ends_with("facts"), "{answer}");
    assert!(!answer.contains("cookie") && !answer.contains("fk_invented"), "{answer}");
    let got = next(&world.facts);
    assert!(got.contains(LOGIN) && got.contains("mcp-session-id: s0"), "{got}");
    assert!(!got.contains("mine") && !got.contains("other"), "{got}");
    for line in [
        "GET /v1/find",
        "POST /mcp/../v1/store/commit",
        "POST /mcp?space=other",
        "POST /mcp/",
        "PUT /mcp",
        "GET http://a.example/",
        "POST http://proxy/mcp",
        "GET /model/v1/messages",
        "POST /model/v1/files",
        "POST /model/v1/messages?a=b",
        "GET /",
    ] {
        let answer = world.call(line, NOTHING, NOTHING);
        assert!(answer.starts_with("HTTP/1.1 403"), "{line}: {answer}");
    }
    assert!(world.facts.try_recv().is_err() && world.model.try_recv().is_err());
}

#[test]
fn nothing_goes_on_that_is_hidden_in_a_call() {
    let world = world(1000, NOTHING);
    let second = "GET /v1/find HTTP/1.1\r\n\r\n";
    let answer = world.say(&format!("POST /mcp HTTP/1.1\r\ncontent-length: 2\r\n\r\n{{}}{second}"));
    assert_eq!(answer.matches("HTTP/1.1").count(), 1, "{answer}");
    assert!(!next(&world.facts).contains("/v1/find"));
    for (head, status) in [
        ("POST /mcp HTTP/1.1\r\ntransfer-encoding: chunked\r\n\r\n0\r\n\r\n", 411),
        ("POST /mcp HTTP/1.1\r\ncontent-length: 2\r\ncontent-length: 0\r\n\r\n{}", 400),
        ("POST /mcp HTTP/1.1\r\ncontent-length: -1\r\n\r\n", 400),
        ("POST /mcp HTTP/1.1\r\ncontent-length: 20971521\r\n\r\n", 413),
        ("POST  /mcp HTTP/1.1\r\n\r\n", 400),
        ("POST /mcp HTTP/1.1\nx: y\n\n", 400),
        ("POST /mcp HTTP/1.1\r\nno header\r\n\r\n", 400),
        ("hello\r\n\r\n", 400),
    ] {
        let answer = world.say(head);
        assert!(answer.starts_with(&format!("HTTP/1.1 {status}")), "{head:?}: {answer}");
    }
    assert!(world.facts.try_recv().is_err());
}

#[test]
fn only_a_named_host_on_the_open_internet_is_connected() {
    let place = tempfile::tempdir().unwrap();
    // `localhost` stands here for any allowed name that leads to an address of the own network.
    let world = world_in(place, 1000, NOTHING, is_public);
    for (to, words) in [
        ("b.example:443", "not allowed"),
        ("a.example:80", "not allowed"),
        ("a.example", "not allowed"),
        ("127.0.0.1:443", "not allowed"),
        ("localhost:443", "not on the open internet"),
    ] {
        let answer = world.say(&format!("CONNECT {to} HTTP/1.1\r\n\r\n"));
        assert!(answer.starts_with("HTTP/1.1 403") && answer.contains(words), "{to}: {answer}");
    }
    let log = String::from_utf8(held(&world.log.0).clone()).unwrap();
    assert!(log.contains("b.example:443"), "a refused host is named in the log: {log}");
}

#[test]
fn a_model_at_a_local_address_is_not_called() {
    let (address, told) = far(said(200, "application/json", ANSWER));
    let model = Forward::new(&address, is_public, vec![("x-api-key", KEY.into())]).unwrap();
    let Err(why) = model.pass("POST", "/v1/messages", &[], Some(b"{}")) else { panic!("it was called") };
    assert!(!why.contains(KEY) && told.try_recv().is_err(), "{why}");
    for bad in ["http://a.example", "ftp://a.example", "https://", "https://a@b.example", "a.example"] {
        assert!(Forward::new(bad, is_public, vec![]).is_err(), "{bad}");
    }
}

#[test]
fn both_sides_of_a_tunnel_are_heard_to_their_end() {
    let pair = || {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let one = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        (one, listener.accept().unwrap().0)
    };
    let ((mut agent, inner), (outer, mut host)) = (pair(), pair());
    let joined = thread::spawn(move || join(&mut BufReader::new(&inner), &inner, &outer));
    agent.write_all(b"question").unwrap();
    agent.shutdown(Shutdown::Write).unwrap();
    let mut text = String::new();
    host.read_to_string(&mut text).unwrap();
    assert_eq!(text, "question");
    host.write_all(b"answer").unwrap();
    drop(host);
    text.clear();
    agent.read_to_string(&mut text).unwrap();
    assert_eq!(text, "answer");
    joined.join().unwrap();
}

#[test]
fn what_the_model_counted_replaces_what_was_set_aside() {
    for (kind, body) in [("application/json", ANSWER), ("text/event-stream", STREAM)] {
        let world = world(1000, &said(200, kind, body));
        assert!(world.ask().ends_with(body));
        assert_eq!(world.used(), 100, "{kind}");
    }
}

#[test]
fn an_answer_without_a_whole_count_costs_all_that_was_set_aside() {
    let broken = STREAM.split("data: {\"type\": \"message_stop\"").next().unwrap();
    for (status, kind, body, used) in [
        (200, "application/json", "{}", ASIDE),
        (200, "application/json", "no json", ASIDE),
        (200, "text/event-stream", broken, ASIDE),
        (500, "application/json", "{}", ASIDE),
        // It refused before it began.
        (429, "application/json", "{}", 0),
        (400, "application/json", "{}", 0),
    ] {
        let world = world(1000, &said(status, kind, body));
        world.ask();
        assert_eq!(world.used(), used, "{status} {body}");
    }
    // The model said that more would come, and was cut off.
    let cut = "HTTP/1.1 200 X\r\ncontent-type: application/json\r\ncontent-length: 5000\r\nconnection: close\r\n\r\n{";
    let world = world(1000, cut);
    world.ask();
    assert_eq!(world.used(), ASIDE);
}

#[test]
fn a_call_that_could_go_over_the_limit_does_not_go_out() {
    let world = world(ASIDE - 1, &said(200, "application/json", ANSWER));
    let answer = world.ask();
    assert!(answer.starts_with("HTTP/1.1 402") && answer.contains("limit"), "{answer}");
    assert!(world.model.try_recv().is_err());
    assert!(String::from_utf8(held(&world.log.0).clone()).unwrap().contains(r#""no":"limit""#));
}

#[test]
fn the_most_that_a_model_writes_is_held_here() {
    let world = world(1000, &said(200, "application/json", ANSWER));
    for body in [
        r#"{"max_tokens": 9000}"#,
        "{}",
        r#"{"max_tokens": "many"}"#,
        r#"{"max_tokens":1,"max_tokens":9000}"#,
    ] {
        world.call("POST /model/v1/messages", NOTHING, body);
        let got = next(&world.model);
        assert!(got.ends_with(r#"{"max_tokens":100}"#), "{got}");
    }
}

#[test]
fn of_five_calls_at_once_one_goes_out_if_there_is_room_for_one() {
    let world = world(ASIDE, &said(200, "application/json", "{}"));
    let (at, call) = (world.at, written("POST /model/v1/messages", NOTHING, r#"{"max_tokens": 50}"#));
    let good = thread::scope(|scope| {
        let all: Vec<_> = (0..5).map(|_| scope.spawn(|| say_to(at, &call))).collect();
        let answers = all.into_iter().map(|one| one.join().unwrap());
        answers.filter(|answer| answer.starts_with("HTTP/1.1 200")).count()
    });
    assert_eq!((good, world.model.try_iter().count()), (1, 1));
}

#[test]
fn a_new_start_forgets_nothing_and_a_damaged_count_is_not_nothing() {
    let first = world(ASIDE, &said(200, "application/json", "{}"));
    first.ask();
    assert_eq!(first.used(), ASIDE);
    let again = world_in(first.place, ASIDE, &said(200, "application/json", "{}"), |_| true);
    assert!(again.ask().starts_with("HTTP/1.1 402"));
    std::fs::write(again.place.path().join("used.json"), "{").unwrap();
    assert!(again.ask().starts_with("HTTP/1.1 503"));
    assert!(again.model.try_recv().is_err());
}
