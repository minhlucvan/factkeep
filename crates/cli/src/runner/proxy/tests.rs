use std::sync::mpsc::{Receiver, channel};

use super::*;

const KEY: &str = "invented-model-key";
const LOGIN: &str = "Bearer fk_invented";
const ANSWER: &str = r#"{"usage": {"input_tokens": 10, "cache_read_input_tokens": 70, "output_tokens": 20}}"#;
const STREAM: &str = "event: message_start\ndata: {\"type\": \"message_start\", \"message\": {\"usage\": \
    {\"input_tokens\": 10, \"cache_read_input_tokens\": 70, \"output_tokens\": 1}}}\n\ndata: {\"type\": \
    \"message_delta\", \"usage\": {\"output_tokens\": 20}}\n\ndata: {\"type\": \"message_stop\"}\n\n";

/// A server that keeps each call it gets, and always says the same.
fn far(says: String) -> (String, Receiver<String>) {
    far_in_turn(vec![says])
}

/// The same with an answer for each call. The last one comes again and again.
fn far_in_turn(mut says: Vec<String>) -> (String, Receiver<String>) {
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
            (&caller).write_all(says[0].as_bytes()).ok();
            if says.len() > 1 {
                says.remove(0);
            }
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
    world_with(place, limit, model_says, may, PORT)
}

fn world_with(place: tempfile::TempDir, limit: u64, model_says: &str, may: May, port: u16) -> World {
    world_to(place, limit, far(model_says.into()), may, port, |_| Duration::ZERO)
}

fn world_that(limit: u64, model_says: &str, pause: fn(u32) -> Duration) -> World {
    let model = far(model_says.into());
    world_to(tempfile::tempdir().unwrap(), limit, model, |_| true, PORT, pause)
}

fn world_to(
    place: tempfile::TempDir,
    limit: u64,
    (model_at, model): (String, Receiver<String>),
    may: May,
    port: u16,
    pause: fn(u32) -> Duration,
) -> World {
    let facts_say =
        "HTTP/1.1 200 X\r\nmcp-session-id: s1\r\nset-cookie: a=b\r\nconnection: close\r\n\r\nfacts";
    let (facts_at, facts) = far(facts_say.into());
    let log = Log::default();
    let door = Door {
        secret: WORD.into(),
        hosts: vec!["localhost".into(), "a.example".into()],
        may,
        model: Forward::new(&format!("{model_at}/anthropic"), |_| true, vec![("x-api-key", KEY.into())])
            .unwrap(),
        facts: Forward::new(&facts_at, |_| true, vec![("authorization", LOGIN.into())]).unwrap(),
        port,
        model_name: "small".into(),
        calls: vec!["page".into(), "page.trash".into(), "file.keep".into()],
        limit,
        most_written: 100,
        used: place.path().join("used.json"),
        today: || "2026-12-28".into(),
        pause,
        log: Mutex::new(Box::new(log.clone())),
        most_log: 2000,
        inside: Inside::default(),
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = listener.local_addr().unwrap();
    thread::spawn(move || serve(&listener, &Arc::new(door)));
    World { place, at, model, facts, log }
}

/// The secret word of the proxies here, also as the password for a tunnel.
const WORD: &str = "word";
const PASSWORD: &str = "proxy-authorization: Basic YWdlbnQ6d29yZA==\r\n";

/// The same call by someone who knows the word.
fn knowing(call: &str) -> String {
    if call.starts_with("CONNECT") {
        call.replacen("\r\n", &format!("\r\n{PASSWORD}"), 1)
    } else {
        call.replacen(" /", &format!(" /{WORD}/"), 1)
    }
}

fn say_to(at: SocketAddr, bytes: &str) -> String {
    say_as_is(at, &knowing(bytes))
}

fn say_as_is(at: SocketAddr, bytes: &str) -> String {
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
        self.count().tokens
    }

    fn failed(&self) -> u64 {
        self.count().failed.into()
    }

    fn count(&self) -> Used {
        // The answer is with the agent a moment before the count is written.
        let read = || read_used(&std::fs::read(self.place.path().join("used.json")).ok()?);
        let mut last = None;
        for _ in 0..20 {
            thread::sleep(Duration::from_millis(10));
            last = read();
        }
        last.unwrap()
    }
}

/// `{"max_tokens":50,"model":"small"}` has 33 bytes, and 50 tokens may be written.
const ASIDE: u64 = 83;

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

/// Scenario: agent-wall: The admin asks for what its harness names
#[test]
fn only_the_calls_that_it_has_go_on() {
    let world = world(1000, NOTHING);
    for line in ["GET /v1/page?key=notes/one", "GET /v1/page", "POST /v1/do/page.trash"] {
        let headers =
            "authorization: Bearer mine\r\nx-factkeep-protocol: 1\r\nx-factkeep-instance: other\r\n";
        assert!(world.call(line, headers, "{}").ends_with("facts"), "{line}");
        let got = next(&world.facts);
        assert!(got.starts_with(&format!("{line} HTTP/1.1")) && got.contains(LOGIN), "{got}");
        assert!(got.contains("x-factkeep-protocol: 1"), "{got}");
        assert!(!got.contains("mine") && !got.contains("other"), "{got}");
    }
    for line in [
        // The contract knows these, and this agent does not have them.
        "GET /v1/tasks",
        "POST /v1/do/page.restore",
        "POST /v1/page",
        "GET /v1/do/page.trash",
        "POST /v1/do/page.trash/",
        "POST /v1/do/page.trash/../page.decide",
        "POST /v1/do/page%2etrash",
        "GET /v1/page/../me",
        "GET /v1/page;a",
        "POST /v1/do/page.decide",
        "POST /v1/do/place.move",
        "POST /v1/ask/mandate",
        "POST /v1/store/commit",
    ] {
        let answer = world.call(line, NOTHING, NOTHING);
        assert!(answer.starts_with("HTTP/1.1 403"), "{line}: {answer}");
    }
    assert!(world.facts.try_recv().is_err());
}

/// Scenario: agent-wall: An address that only looks like that of a file
#[test]
fn a_file_goes_on_only_under_its_hash() {
    let world = world(1000, NOTHING);
    let sha = "0a".repeat(32);
    let line = format!("PUT /v1/files/{sha}");
    assert!(world.call(&line, NOTHING, "its bytes").ends_with("facts"));
    let got = next(&world.facts);
    assert!(got.starts_with(&line) && got.contains(LOGIN) && got.ends_with("its bytes"), "{got}");
    for end in [
        String::new(),
        sha[..63].into(),
        format!("{sha}0"),
        sha.to_uppercase(),
        format!("{sha}/"),
        format!("{sha}/../../do/page.decide"),
        format!("../do/{sha}"),
        "%30a".repeat(16),
        "{sha}".into(),
    ] {
        let answer = world.call(&format!("PUT /v1/files/{end}"), NOTHING, "x");
        assert!(answer.starts_with("HTTP/1.1 403"), "{end}: {answer}");
    }
    for method in ["GET", "POST", "DELETE"] {
        let answer = world.call(&format!("{method} /v1/files/{sha}"), NOTHING, NOTHING);
        assert!(answer.starts_with("HTTP/1.1 403"), "{method}: {answer}");
    }
    assert!(world.facts.try_recv().is_err());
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
        // What only its runner says: that it is on again, or that an order was done.
        "POST /v1/do/message.write",
        "POST /v1/do/message.hear",
        "POST /v1/do/work.tell",
        "GET /v1/messages?agent=agents/builder",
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

/// Scenario: agent-wall: Another program calls the proxy
#[test]
fn a_stranger_on_this_computer_gets_nothing() {
    let world = world(1000, NOTHING);
    let other = "proxy-authorization: Basic YWdlbnQ6b3RoZXI=\r\n";
    for call in [
        written("POST /mcp", NOTHING, "{}"),
        written("POST /other/mcp", NOTHING, "{}"),
        written("POST /wor/mcp", NOTHING, "{}"),
        written("POST //mcp", NOTHING, "{}"),
        written("POST /model/v1/messages", NOTHING, r#"{"max_tokens": 50}"#),
        // The word counts only where it belongs.
        written("POST /mcp", PASSWORD, "{}"),
        "CONNECT localhost:443 HTTP/1.1\r\n\r\n".into(),
        format!("CONNECT localhost:443 HTTP/1.1\r\n{other}\r\n"),
    ] {
        let answer = say_as_is(world.at, &call);
        assert!(answer.starts_with("HTTP/1.1 403") && answer.contains("started for"), "{call}: {answer}");
    }
    assert!(world.model.try_recv().is_err() && world.facts.try_recv().is_err(), "nothing went on");
    assert!(world.call("POST /mcp", NOTHING, "{}").ends_with("facts"), "and the agent goes on");
}

/// Scenario: agent-wall: Another host at the same address
#[test]
fn a_tunnel_asks_for_no_other_host_at_the_same_address() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let place = tempfile::tempdir().unwrap();
    let world = world_with(place, 1000, NOTHING, |_| true, port);
    let say = |first: &[u8]| {
        let mut agent = TcpStream::connect(world.at).unwrap();
        agent.write_all(knowing("CONNECT localhost:443 HTTP/1.1\r\n\r\n").as_bytes()).unwrap();
        let mut answer = [0; 19];
        agent.read_exact(&mut answer).unwrap();
        assert!(answer.starts_with(b"HTTP/1.1 200"));
        agent.write_all(first).unwrap();
        agent.shutdown(Shutdown::Write).unwrap();
        let (mut host, _) = listener.accept().unwrap();
        let mut heard = Vec::new();
        host.read_to_end(&mut heard).ok();
        heard
    };
    let good = [hello::tests::for_host("localhost"), b"and more".to_vec()].concat();
    assert_eq!(say(&good), good);
    assert!(say(&hello::tests::for_host("b.example")).is_empty(), "another host was reached");
    assert!(say(b"GET / HTTP/1.1\r\n\r\n").is_empty());
    let log = String::from_utf8(held(&world.log.0).clone()).unwrap();
    assert!(log.contains("b.example"), "{log}");
}

/// Scenario: agent-wall: The model would fetch or run something
#[test]
fn what_the_model_would_fetch_or_run_does_not_go_out() {
    let world = world(10_000, &said(200, "application/json", ANSWER));
    let picture = r#"{"messages": [{"role": "user", "content": [{"type": "image", "source": {"type": "url", "url": "https://a.example/"}}]}]}"#;
    let answer = world.call("POST /model/v1/messages", NOTHING, picture);
    assert!(answer.starts_with("HTTP/1.1 400") && answer.contains("fetches nothing"), "{answer}");
    assert!(world.model.try_recv().is_err());
    let headers = "anthropic-beta: web-fetch-2025-09-10\r\n";
    let search =
        r#"{"model": "the-dearest", "tools": [{"type": "web_search_20250305"}], "mcp_servers": [{}]}"#;
    world.call("POST /model/v1/messages", headers, search);
    let got = next(&world.model);
    assert!(got.contains(r#""model":"small""#), "{got}");
    for word in ["dearest", "web_search", "mcp_servers", "anthropic-beta"] {
        assert!(!got.contains(word), "{word}: {got}");
    }
}

/// Scenario: agent-wall: One call is too large
#[test]
fn one_call_that_is_too_large_does_not_end_the_day() {
    let world = world(1000, &said(200, "application/json", ANSWER));
    let call = json!({"max_tokens": 50, "system": "a".repeat(600)}).to_string();
    let answer = world.call("POST /model/v1/messages", NOTHING, &call);
    assert!(answer.starts_with("HTTP/1.1 413"), "{answer}");
    let log = String::from_utf8(held(&world.log.0).clone()).unwrap();
    assert!(!log.contains(r#""no":"limit""#) && world.model.try_recv().is_err(), "{log}");
    assert!(world.ask().starts_with("HTTP/1.1 200"), "a smaller one goes on");
}

#[test]
fn the_log_of_the_calls_ends_and_still_says_that_the_limit_is_reached() {
    let world = world(ASIDE - 1, NOTHING);
    for _ in 0..40 {
        world.call("GET /", NOTHING, NOTHING);
    }
    let log = || String::from_utf8(held(&world.log.0).clone()).unwrap();
    assert!((1000..2100).contains(&log().len()), "{}", log().len());
    world.ask();
    world.ask();
    assert_eq!(log().matches(r#""no":"limit""#).count(), 1);

    let place = tempfile::tempdir().unwrap();
    let calls = place.path().join(CALLS);
    std::fs::write(&calls, "a").unwrap();
    begin_log(place.path());
    assert!(calls.exists());
    std::fs::File::options().write(true).open(&calls).unwrap().set_len(MOST_LOG + 1).unwrap();
    begin_log(place.path());
    assert!(!calls.exists() && place.path().join(OLD_CALLS).exists());
}

#[test]
fn only_a_few_large_bodies_are_held_at_the_same_time() {
    let world = world(1000, NOTHING);
    let head = knowing(&format!("POST /mcp HTTP/1.1\r\ncontent-length: {LARGE}\r\n\r\n"));
    let open: Vec<_> = (0..MOST_LARGE)
        .map(|_| {
            let mut one = TcpStream::connect(world.at).unwrap();
            // The answer comes only when it has its place. Else a later one could take that.
            let asks = head.replacen("\r\n", "\r\nexpect: 100-continue\r\n", 1);
            one.write_all(asks.as_bytes()).unwrap();
            let mut answer = [0; 12];
            one.read_exact(&mut answer).unwrap();
            assert_eq!(&answer, b"HTTP/1.1 100");
            one
        })
        .collect();
    // One that gets a place hears nothing, because its body never comes.
    let is_refused = || {
        let mut one = TcpStream::connect(world.at).unwrap();
        one.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        one.write_all(head.as_bytes()).unwrap();
        let mut answer = [0; 12];
        one.read_exact(&mut answer).is_ok() && &answer == b"HTTP/1.1 503"
    };
    assert!(is_refused(), "each one is held");
    assert!(world.call("POST /mcp", NOTHING, "{}").ends_with("facts"), "a small one goes on");
    drop(open);
    let until = Instant::now() + Duration::from_secs(5);
    let whole = written("POST /mcp", NOTHING, &"a".repeat(LARGE as usize));
    while !world.say(&whole).ends_with("facts") {
        assert!(Instant::now() < until, "a place was not given back");
    }
}

#[test]
fn a_model_at_a_local_address_is_not_called() {
    let (address, told) = far(said(200, "application/json", ANSWER));
    let model = Forward::new(&address, is_public, vec![("x-api-key", KEY.into())]).unwrap();
    let Err(why) = model.pass("POST", "/v1/messages", &[], Some(b"{}")) else { panic!("it was called") };
    assert!(!why.words.contains(KEY) && !why.went_out && told.try_recv().is_err(), "{why:?}");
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

/// Scenario: agent-wall: A call fails at the model
#[test]
fn a_failed_call_uses_no_tokens_and_is_counted() {
    for status in [401, 402, 403, 408, 429, 500, 503, 529] {
        let world = world(1000, &said(status, "application/json", ANSWER));
        assert!(world.ask().starts_with(&format!("HTTP/1.1 {status}")));
        assert_eq!((world.used(), world.failed()), (0, 1), "{status}");
    }
    // It answers nothing at all.
    let world = world(1000, "");
    assert!(world.ask().starts_with("HTTP/1.1 502"));
    assert_eq!((world.used(), world.failed()), (0, 1));
}

/// Scenario: agent-wall: The key is refused or the money is gone
#[test]
fn after_a_refusal_of_the_account_no_call_goes_out() {
    for (status, word) in [(401, NO_KEY), (403, NO_KEY), (402, NO_MONEY)] {
        let world = world(1000, &said(status, "application/json", "{}"));
        assert!(world.ask().starts_with(&format!("HTTP/1.1 {status}")));
        next(&world.model);
        assert!(world.ask().starts_with("HTTP/1.1 403"));
        assert!(world.model.try_recv().is_err(), "{status}: a second call went out");
        let log = String::from_utf8(held(&world.log.0).clone()).unwrap();
        assert_eq!(log.matches(&format!(r#""no":"{word}""#)).count(), 1, "{log}");
        assert!(!log.contains(r#""no":"limit""#), "{log}");
    }
}

/// Scenario: agent-wall: The model asks to wait
#[test]
fn after_too_many_calls_the_next_one_waits_as_long_as_the_model_asks() {
    let waits = ["7", " 7 ", "600", "0", "soon", "Tue, 29 Dec 2026 12:00:00 GMT"]
        .map(|asked| asked_wait(asked).as_secs());
    assert_eq!(waits, [7, 7, 60, 0, 0, 0]);
    let full =
        "HTTP/1.1 429 X\r\nretry-after: 1\r\ncontent-type: application/json\r\nconnection: close\r\n\r\n{}";
    let answers = vec![full.to_owned(), said(200, "application/json", ANSWER)];
    let place = tempfile::tempdir().unwrap();
    let world = world_to(place, 1000, far_in_turn(answers), |_| true, PORT, |_| Duration::ZERO);
    assert!(world.ask().starts_with("HTTP/1.1 429"));
    for (is_long, what) in [(true, "it did not wait"), (false, "it waits for ever")] {
        let begun = Instant::now();
        assert!(world.ask().starts_with("HTTP/1.1 200"));
        assert_eq!(begun.elapsed() >= Duration::from_millis(700), is_long, "{what}");
    }
}

/// Scenario: agent-wall: The model refuses one call
#[test]
fn a_refusal_of_one_call_is_no_failure() {
    for status in [400, 404, 413, 422] {
        let world = world(1000, &said(status, "application/json", "{}"));
        world.ask();
        assert_eq!((world.used(), world.failed()), (0, 0), "{status}");
    }
}

/// Scenario: agent-wall: Several calls fail in a row
#[test]
fn the_wait_begins_after_three_failures_and_grows_to_a_minute() {
    let waits: Vec<u64> = [0, 1, 2, 3, 4, 5, 6, 7, 8, u32::MAX].map(|row| pause(row).as_secs()).into();
    assert_eq!(waits, [0, 0, 0, 5, 10, 20, 40, 60, 60, 60]);
    let long = |row| if row == 3 { Duration::from_millis(400) } else { Duration::ZERO };
    let world = world_that(1000, &said(500, "application/json", "{}"), long);
    let time = || {
        let begun = Instant::now();
        world.ask();
        begun.elapsed() >= Duration::from_millis(400)
    };
    assert_eq!([time(), time(), time(), time()], [false, false, false, true]);
}

#[test]
fn a_good_call_ends_the_wait_and_the_row_begins_anew() {
    let (bad, good) = (said(500, "application/json", "{}"), said(200, "application/json", ANSWER));
    let answers = vec![bad.clone(), bad.clone(), bad.clone(), good, bad];
    let long = |row| if row >= 3 { Duration::from_millis(400) } else { Duration::ZERO };
    let place = tempfile::tempdir().unwrap();
    let world = world_to(place, 1000, far_in_turn(answers), |_| true, PORT, long);
    let waited: Vec<bool> = (0..8)
        .map(|_| {
            let begun = Instant::now();
            world.ask();
            begun.elapsed() >= Duration::from_millis(400)
        })
        .collect();
    assert_eq!(waited, [false, false, false, true, false, false, false, true]);
    assert_eq!(world.failed(), 7, "a good call does not take back the failures of the day");
}

/// Scenario: agent-wall: This computer has no network
#[test]
fn a_call_that_never_went_out_waits_and_is_no_failure_of_the_model() {
    let closed = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let model = (format!("http://{closed}"), channel().1);
    let long = |row| if row == 3 { Duration::from_millis(400) } else { Duration::ZERO };
    let world = world_to(tempfile::tempdir().unwrap(), 1000, model, |_| true, PORT, long);
    for _ in 0..3 {
        assert!(world.ask().starts_with("HTTP/1.1 502"));
    }
    let begun = Instant::now();
    world.ask();
    assert!(begun.elapsed() >= Duration::from_millis(400));
    assert_eq!((world.used(), world.failed()), (0, 0));
}

/// What other calls hold or used stays, so nothing is given back twice.
#[test]
fn a_failed_call_gives_back_only_what_was_its_own() {
    let place = tempfile::tempdir().unwrap();
    std::fs::write(place.path().join("used.json"), r#"{"day": "2026-12-28", "tokens": 500}"#).unwrap();
    let world = world_in(place, 1000, &said(500, "application/json", "{}"), |_| true);
    for failed in 1..=2 {
        world.ask();
        assert_eq!((world.used(), world.failed()), (500, failed));
    }
}

#[test]
fn the_failures_of_yesterday_stop_nothing_today() {
    let place = tempfile::tempdir().unwrap();
    let count = json!({"day": "2026-12-27", "tokens": 7, "failed": MOST_FAILED}).to_string();
    std::fs::write(place.path().join("used.json"), count).unwrap();
    assert!(!is_failing(place.path()));
    let world = world_in(place, 1000, &said(200, "application/json", ANSWER), |_| true);
    assert!(world.ask().starts_with("HTTP/1.1 200"));
    assert_eq!((world.used(), world.failed()), (100, 0));
}

/// Scenario: agent-wall: Too many calls failed today
#[test]
fn after_too_many_failures_no_call_goes_out_also_after_a_new_start() {
    let place = tempfile::tempdir().unwrap();
    let count = json!({"day": "2026-12-28", "tokens": 7, "failed": MOST_FAILED - 1}).to_string();
    std::fs::write(place.path().join("used.json"), count).unwrap();
    let first = world_in(place, 1000, &said(500, "application/json", "{}"), |_| true);
    assert!(first.ask().starts_with("HTTP/1.1 500"));
    let again = world_in(first.place, 1000, &said(200, "application/json", ANSWER), |_| true);
    let answer = again.ask();
    assert!(answer.starts_with("HTTP/1.1 402") && answer.contains("failed"), "{answer}");
    assert!(again.model.try_recv().is_err());
    assert_eq!((again.used(), again.failed()), (7, u64::from(MOST_FAILED)));
    // The runner looks for this word to stop the agent.
    assert!(String::from_utf8(held(&again.log.0).clone()).unwrap().contains(r#""no":"limit""#));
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
        let body: Value = serde_json::from_str(got.split("\r\n\r\n").nth(1).unwrap()).unwrap();
        assert_eq!(body, json!({"max_tokens": 100, "model": "small"}), "{got}");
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

/// Against the examples of RFC 4648 and RFC 7617.
#[test]
fn a_password_is_written_as_every_program_writes_it() {
    let known = [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
        ("Aladdin:open sesame", "QWxhZGRpbjpvcGVuIHNlc2FtZQ=="),
    ];
    for (words, written) in known {
        assert_eq!(super::basic(words), format!("Basic {written}"));
    }
}
