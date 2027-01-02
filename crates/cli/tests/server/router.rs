//! The model router's two doors, with stand-in providers on loopback ports.
//!
//! The vault, models, agent access and launch calls are made as a person who manages the space, and the agent token
//! comes from the launch answer, as a program gets it. The stand-in providers record every call, so a test can say which key,
//! which model and how many calls went out.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

use crate::client::{Answer, Folder, Server, factkeep};

/// A vault key for the tests only: 64 hex letters. It never touches the Keychain or a key file.
const VAULT_KEY: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const PROVIDER_KEY: &str = "invented-provider-key";
const PROMPT: &str = "invented prompt that must never be echoed";
const ANSWER: &str = r#"{"usage": {"input_tokens": 10, "cache_read_input_tokens": 70, "output_tokens": 20}}"#;
const OPENAI_ANSWER: &str =
    r#"{"choices": [], "usage": {"prompt_tokens": 12, "completion_tokens": 5, "total_tokens": 17}}"#;
const STREAM: &str = "event: message_start\ndata: {\"type\": \"message_start\", \"message\": {\"usage\": \
    {\"input_tokens\": 10, \"cache_read_input_tokens\": 70, \"output_tokens\": 1}}}\n\ndata: {\"type\": \
    \"message_delta\", \"usage\": {\"output_tokens\": 20}}\n\ndata: {\"type\": \"message_stop\"}\n\n";
const BROKEN: &str = "event: message_start\ndata: {\"type\": \"message_start\", \"message\": {\"usage\": \
    {\"input_tokens\": 10, \"output_tokens\": 1}}}\n\n";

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

/// A stand-in provider that sends the first piece of a stream and then waits for the test to let the rest come.
fn gated_stream(first: &str, rest: &str) -> (String, Heard, Sender<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let heard: Heard = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&heard);
    let (go_tx, go_rx) = channel::<()>();
    let (first, rest) = (first.to_owned(), rest.to_owned());
    thread::spawn(move || {
        let Ok((caller, _)) = listener.accept() else { return };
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
        (&caller)
            .write_all(b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n")
            .ok();
        (&caller).write_all(first.as_bytes()).ok();
        let _ = (&caller).flush();
        let _ = go_rx.recv_timeout(Duration::from_secs(15));
        (&caller).write_all(rest.as_bytes()).ok();
        let _ = (&caller).flush();
    });
    (address, heard, go_tx)
}

fn call_at(heard: &Heard, at: usize) -> String {
    heard.lock().unwrap().get(at).cloned().unwrap_or_default()
}

fn heard_count(heard: &Heard) -> usize {
    heard.lock().unwrap().len()
}

fn sent_body(call: &str) -> Value {
    serde_json::from_str(call.split("\r\n\r\n").nth(1).unwrap_or_default())
        .unwrap_or_else(|_| panic!("no JSON body in {call}"))
}

const AGENT: &str = "agents/coder";

/// A server with its folder kept alive and a person who manages the space acme.
struct World {
    _folder: Folder,
    server: Server,
    person: String,
}

impl World {
    fn start() -> Self {
        let folder = Folder::new();
        let person = folder.key("acme", "people/ana", "manage").1;
        // The agent is known by its login, and its access is set on it in each test.
        let _ = folder.key("acme", AGENT, "work");
        let server = serve(&folder);
        Self { _folder: folder, server, person }
    }

    fn provider(&self, name: &str, protocol: &str, base_url: &str, key: &str) -> String {
        let done = self.act(
            "vault.add",
            json!({
                "kind": "model", "recipe": "custom", "name": name, "protocol": protocol,
                "base_url": base_url, "value": key,
            }),
        );
        done["key"].as_str().unwrap_or_else(|| panic!("no key in vault.add: {done}")).to_owned()
    }

    fn route(&self, name: &str, door: &str, models: &[(&str, &str)]) -> String {
        let models: Vec<Value> =
            models.iter().map(|(provider, model)| json!({"provider": provider, "model": model})).collect();
        let done = self.act("route.add", json!({"name": name, "door": door, "models": models}));
        done["key"].as_str().unwrap_or_else(|| panic!("no key in route.add: {done}")).to_owned()
    }

    fn set_access(&self, agent: &str, route: &str) -> String {
        self.act("agent.access.set", json!({"agent": agent, "model": route, "grants": [], "hosts": []}));
        agent.to_owned()
    }

    fn act(&self, action: &str, body: Value) -> Value {
        let answer =
            self.server.with(&self.person, "POST", &format!("/v1/do/{action}"), body.to_string().as_bytes());
        assert_eq!(
            answer.status,
            200,
            "POST /v1/do/{action}: {}\nserver log:\n{}",
            answer.text(),
            self.server.log.lock().unwrap().join("\n")
        );
        answer.json()
    }

    fn launch(&self, agent: &str, program: &str) -> Value {
        let body = json!({"agent": agent, "program": program});
        let answer = self.server.with(&self.person, "POST", "/v1/ask/launch", body.to_string().as_bytes());
        assert_eq!(answer.status, 200, "POST /v1/ask/launch: {}", answer.text());
        answer.json()
    }

    fn usage(&self) -> Value {
        let answer = self.server.with(&self.person, "GET", "/v1/models", b"");
        assert_eq!(answer.status, 200, "GET /v1/models: {}", answer.text());
        answer.json()["usage"].clone()
    }

    fn anthropic(&self, token: &str, body: &Value) -> Answer {
        self.server.ask(
            "POST",
            "/router/anthropic/v1/messages",
            &[("x-api-key", token), ("content-type", "application/json")],
            body.to_string().as_bytes(),
        )
    }

    fn openai(&self, token: &str, body: &Value) -> Answer {
        let bearer = format!("Bearer {token}");
        let headers = [("Authorization", bearer.as_str()), ("Content-Type", "application/json")];
        self.server.ask("POST", "/router/openai/v1/chat/completions", &headers, body.to_string().as_bytes())
    }
}

/// Starts the real server on the folder, with a vault key that is only for the tests.
fn serve(folder: &Folder) -> Server {
    let mut command = factkeep(&["server", "run", folder.text(), "--listen", "127.0.0.1:0"]);
    command.env("FACTKEEP_VAULT_KEY", VAULT_KEY);
    Server::run(command)
}

fn env_value(launch: &Value, name: &str) -> Option<String> {
    launch["env"]
        .as_array()?
        .iter()
        .find_map(|one| (one["name"] == name).then(|| one["value"].as_str().map(str::to_owned)).flatten())
}

fn agent_token(launch: &Value, program: &str) -> String {
    let name = if program == "codex" { "OPENAI_API_KEY" } else { "ANTHROPIC_AUTH_TOKEN" };
    let token = env_value(launch, name).unwrap_or_else(|| panic!("no {name} in the launch env"));
    assert!(token.starts_with("fka_"), "the launch env gave no agent token");
    token
}

/// A route to one stand-in Anthropic provider, and the agent token that opens it.
struct Anthropic {
    world: World,
    heard: Heard,
    route: String,
    agent: String,
    token: String,
}

fn anthropic(replies: Vec<Reply>) -> Anthropic {
    let world = World::start();
    let (address, heard) = stand_in(replies);
    let provider = world.provider("Stand-in", "anthropic", &format!("{address}/anthropic"), PROVIDER_KEY);
    let route = world.route("Fast", "anthropic", &[(&provider, "test-model")]);
    let agent = world.set_access(AGENT, &route);
    let launch = world.launch(&agent, "claude");
    let token = agent_token(&launch, "claude");
    Anthropic { world, heard, route, agent, token }
}

fn call_body() -> Value {
    json!({"model": "whatever", "max_tokens": 20, "messages": [{"role": "user", "content": PROMPT}]})
}

/// Sends a streaming call and gives the head and a reader of the chunks of its answer.
fn stream_call(server: &Server, token: &str, body: &Value) -> (String, BufReader<TcpStream>) {
    let mut stream = TcpStream::connect(&server.address).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    let body = body.to_string();
    let request = format!(
        "POST /router/anthropic/v1/messages HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nx-api-key: \
         {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
        server.address,
        body.len()
    );
    stream.write_all(request.as_bytes()).unwrap();
    stream.write_all(body.as_bytes()).unwrap();
    let mut reader = BufReader::new(stream);
    let mut head = String::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        head += &line;
    }
    (head, reader)
}

/// One chunk of a chunked answer, or None at its end.
fn chunk(reader: &mut BufReader<TcpStream>) -> Option<Vec<u8>> {
    let mut line = String::new();
    if reader.read_line(&mut line).ok()? == 0 {
        return None;
    }
    let size = usize::from_str_radix(line.trim(), 16).ok()?;
    if size == 0 {
        loop {
            let mut rest = String::new();
            if reader.read_line(&mut rest).ok()? == 0 || rest == "\r\n" {
                break;
            }
        }
        return None;
    }
    let mut data = vec![0_u8; size];
    reader.read_exact(&mut data).ok()?;
    let mut end = [0_u8; 2];
    reader.read_exact(&mut end).ok()?;
    Some(data)
}

/// All the text of a chunked answer.
fn chunks(reader: &mut BufReader<TcpStream>) -> String {
    let mut all = Vec::new();
    while let Some(piece) = chunk(reader) {
        all.extend_from_slice(&piece);
    }
    String::from_utf8_lossy(&all).into_owned()
}

/// Scenario: model-router: An agent token opens its door
#[test]
fn an_agent_token_opens_its_door() {
    let scope = anthropic(vec![Reply::json(200, ANSWER)]);
    let launch = scope.world.launch(&scope.agent, "claude");
    let expected = format!("http://{}/router/anthropic", scope.world.server.address);
    assert_eq!(env_value(&launch, "ANTHROPIC_BASE_URL").as_deref(), Some(expected.as_str()));
    let answer = scope.world.anthropic(&scope.token, &call_body());
    assert_eq!(answer.status, 200, "{}{}", answer.head, answer.text());
    assert_eq!(answer.text(), ANSWER);
    assert!(!answer.text().contains(PROVIDER_KEY) && !answer.text().contains(&scope.token));
    assert_eq!(heard_count(&scope.heard), 1);
    let got = call_at(&scope.heard, 0);
    assert!(got.starts_with("POST /anthropic/v1/messages HTTP/1.1"), "{got}");
    assert!(got.to_ascii_lowercase().contains("x-api-key: invented-provider-key"), "{got}");
    assert!(!got.contains(&scope.token), "the agent token went to the provider: {got}");
}

/// Scenario: model-router: A wrong door is refused
#[test]
fn a_wrong_door_is_refused() {
    let scope = anthropic(vec![Reply::json(200, ANSWER)]);
    let answer = scope.world.openai(&scope.token, &call_body());
    let said = answer.json();
    assert_eq!(answer.status, 404, "{said}");
    assert_eq!(said["error"]["type"], "not_found_error");
    assert!(
        said["error"]["message"].as_str().is_some_and(|message| message.to_lowercase().contains("openai")),
        "{said}"
    );
    let bearer = format!("Bearer {}", scope.token);
    let answer =
        scope.world.server.ask("GET", "/router/openai/v1/models", &[("Authorization", &bearer)], b"");
    assert_eq!(answer.status, 404, "{}", answer.text());
    assert_eq!(answer.json()["error"]["type"], "not_found_error");
    assert_eq!(heard_count(&scope.heard), 0, "a provider was called by a wrong door");
}

/// Scenario: model-router: An fk_ key cannot open the router
#[test]
fn an_fk_key_cannot_open_the_router() {
    let scope = anthropic(vec![Reply::json(200, ANSWER)]);
    let answer = scope.world.anthropic(&scope.world.person, &call_body());
    let said = answer.json();
    assert_eq!(answer.status, 401, "{said}");
    assert_eq!(said["type"], "error");
    assert_eq!(said["error"]["type"], "authentication_error");
    let answer = scope.world.openai(&scope.world.person, &call_body());
    let said = answer.json();
    assert_eq!(answer.status, 401, "{said}");
    assert_eq!(said["error"]["type"], "authentication_error");
    let bearer = format!("Bearer {}", scope.world.person);
    let answer =
        scope.world.server.ask("GET", "/router/openai/v1/models", &[("Authorization", &bearer)], b"");
    assert_eq!(answer.status, 401, "{}", answer.text());
    assert_eq!(heard_count(&scope.heard), 0, "a provider was called with an fk_ key");
}

/// Scenario: model-router: A tampered token is refused
#[test]
fn a_tampered_token_is_refused() {
    let scope = anthropic(vec![Reply::json(200, ANSWER)]);
    let mut tampered = scope.token.clone();
    let last = tampered.pop().unwrap_or('A');
    tampered.push(if last == 'A' { 'B' } else { 'A' });
    let answer = scope.world.anthropic(&tampered, &call_body());
    let said = answer.json();
    assert_eq!(answer.status, 401, "{said}");
    assert_eq!(said["type"], "error");
    assert_eq!(said["error"]["type"], "authentication_error");
    assert!(!answer.text().contains(&tampered), "{said}");
    assert_eq!(heard_count(&scope.heard), 0, "a provider was called with a tampered token");
}

/// Scenario: model-router: A removed model stops its token
#[test]
fn a_removed_model_stops_its_token() {
    let scope = anthropic(vec![Reply::json(200, ANSWER)]);
    assert_eq!(scope.world.anthropic(&scope.token, &call_body()).status, 200);
    scope
        .world
        .act("agent.access.set", json!({"agent": &scope.agent, "model": "none", "grants": [], "hosts": []}));
    let answer = scope.world.anthropic(&scope.token, &call_body());
    let said = answer.json();
    assert_eq!(answer.status, 404, "{said}");
    assert_eq!(said["type"], "error");
    assert_eq!(said["error"]["type"], "not_found_error");
    assert_eq!(heard_count(&scope.heard), 1, "a provider was called after the agent's model was removed");
}

/// Scenario: agent-profiles: A change applies at the next start
#[test]
fn a_change_applies_at_the_next_start() {
    let world = World::start();
    let (fast_at, fast_heard) = stand_in(vec![Reply::json(200, ANSWER)]);
    let (slow_at, slow_heard) = stand_in(vec![Reply::json(200, ANSWER)]);
    let fast_one =
        world.provider("FastOne", "anthropic", &format!("{fast_at}/anthropic"), "invented-fast-key");
    let slow_one =
        world.provider("SlowOne", "anthropic", &format!("{slow_at}/anthropic"), "invented-slow-key");
    let fast = world.route("Fast", "anthropic", &[(&fast_one, "fast-model")]);
    let slow = world.route("Slow", "anthropic", &[(&slow_one, "slow-model")]);
    let agent = world.set_access(AGENT, &fast);
    // A token minted while the agent is on Fast.
    let launch = world.launch(&agent, "claude");
    let token = agent_token(&launch, "claude");
    assert_eq!(world.anthropic(&token, &call_body()).status, 200);
    assert_eq!((heard_count(&fast_heard), heard_count(&slow_heard)), (1, 0));
    // The manager moves the agent to another route: the next run names it, and the token minted before resolves it on
    // its next call.
    world.set_access(AGENT, &slow);
    let run = world
        .server
        .with(&world.person, "POST", "/v1/ask/runner", json!({"agent": AGENT}).to_string().as_bytes())
        .is(200)
        .json();
    assert_eq!(run["route"], "slow");
    assert_eq!(run["model"]["model"], "slow-model");
    let call = world.anthropic(&token, &call_body());
    assert_eq!(call.status, 200, "{}", call.text());
    assert_eq!((heard_count(&fast_heard), heard_count(&slow_heard)), (1, 1));
    // With no model, the next run is not ready and the old token is refused, with no provider called.
    world.set_access(AGENT, "none");
    let run = world.server.with(
        &world.person,
        "POST",
        "/v1/ask/runner",
        json!({"agent": AGENT}).to_string().as_bytes(),
    );
    run.refused(503, "not_ready");
    assert_eq!(world.anthropic(&token, &call_body()).status, 404);
    assert_eq!((heard_count(&fast_heard), heard_count(&slow_heard)), (1, 1));
}

/// Scenario: model-router: The router adds the provider key
#[test]
fn the_router_adds_the_provider_key() {
    let scope = anthropic(vec![Reply::json(200, ANSWER)]);
    let body = json!({"model": "the-client-named-this", "max_tokens": 20, "messages": [{"role": "user", "content": "hi"}]});
    let answer = scope.world.anthropic(&scope.token, &body);
    assert_eq!(answer.status, 200, "{}", answer.text());
    let got = call_at(&scope.heard, 0);
    let lower = got.to_ascii_lowercase();
    assert!(got.starts_with("POST /anthropic/v1/messages HTTP/1.1"), "{got}");
    assert!(lower.contains("x-api-key: invented-provider-key"), "{got}");
    assert!(!lower.contains("fka_"), "{got}");
    assert!(!lower.contains("the-client-named-this"), "{got}");
    let sent = sent_body(&got);
    assert_eq!(sent["model"], "test-model");
    assert_eq!(sent["messages"][0]["content"], "hi");
}

/// Scenario: model-router: The first model fails and the next answers
#[test]
fn the_first_model_fails_and_the_next_answers() {
    let world = World::start();
    let (address, heard) = stand_in(vec![Reply::json(500, "upstream broke"), Reply::json(200, ANSWER)]);
    let first = world.provider("First", "anthropic", &format!("{address}/anthropic"), "key-one");
    let second = world.provider("Second", "anthropic", &format!("{address}/anthropic"), "key-two");
    let route = world.route("Smart", "anthropic", &[(&first, "first-model"), (&second, "second-model")]);
    let agent = world.set_access(AGENT, &route);
    let token = agent_token(&world.launch(&agent, "claude"), "claude");
    let answer = world.anthropic(&token, &call_body());
    assert_eq!(answer.status, 200, "{}{}", answer.head, answer.text());
    assert_eq!(answer.text(), ANSWER);
    assert_eq!(heard_count(&heard), 2, "the second model was not tried");
    let one = call_at(&heard, 0);
    let two = call_at(&heard, 1);
    assert!(one.to_ascii_lowercase().contains("x-api-key: key-one"), "{one}");
    assert!(two.to_ascii_lowercase().contains("x-api-key: key-two"), "{two}");
    assert_eq!(sent_body(&one)["model"], "first-model");
    assert_eq!(sent_body(&two)["model"], "second-model");
}

/// Scenario: model-router: A 400 does not fall back
#[test]
fn a_400_does_not_fall_back() {
    let world = World::start();
    let (address, heard) = stand_in(vec![Reply::json(
        400,
        r#"{"error": "a bad call with invented-provider-key and invented prompt that must never be echoed"}"#,
    )]);
    let first = world.provider("First", "anthropic", &format!("{address}/anthropic"), "key-one");
    let second = world.provider("Second", "anthropic", &format!("{address}/anthropic"), "key-two");
    let route = world.route("Smart", "anthropic", &[(&first, "first-model"), (&second, "second-model")]);
    let agent = world.set_access(AGENT, &route);
    let token = agent_token(&world.launch(&agent, "claude"), "claude");
    let answer = world.anthropic(&token, &call_body());
    let said = answer.json();
    assert_eq!(answer.status, 400, "{said}");
    assert_eq!(said["type"], "error");
    assert_eq!(said["error"]["type"], "invalid_request_error");
    assert!(!answer.text().contains(PROVIDER_KEY), "{said}");
    assert!(!answer.text().contains(PROMPT), "{said}");
    assert_eq!(heard_count(&heard), 1, "a 400 was tried against the second model");
}

/// Scenario: model-router: A stream is not fallen back after it begins
#[test]
fn a_stream_is_not_fallen_back_after_it_begins() {
    let world = World::start();
    let (address, heard) = stand_in(vec![Reply::new(200, "text/event-stream", BROKEN)]);
    let first = world.provider("First", "anthropic", &format!("{address}/anthropic"), "key-one");
    let second = world.provider("Second", "anthropic", &format!("{address}/anthropic"), "key-two");
    let route = world.route("Smart", "anthropic", &[(&first, "first-model"), (&second, "second-model")]);
    let agent = world.set_access(AGENT, &route);
    let token = agent_token(&world.launch(&agent, "claude"), "claude");
    let (head, mut reader) = stream_call(&world.server, &token, &call_body());
    assert!(head.starts_with("HTTP/1.1 200"), "{head}");
    assert!(head.to_ascii_lowercase().contains("text/event-stream"), "{head}");
    let text = chunks(&mut reader);
    assert!(text.contains("message_start"), "{text}");
    assert!(!text.contains("message_stop"), "{text}");
    assert_eq!(heard_count(&heard), 1, "the second model was tried after the stream began");
}

/// Scenario: model-router: A stream is passed as it arrives
#[test]
fn a_stream_is_passed_as_it_arrives() {
    let first = "event: message_start\ndata: {\"type\": \"message_start\", \"message\": {\"usage\": \
                 {\"input_tokens\": 10, \"output_tokens\": 1}}}\n\n";
    let rest = "data: {\"type\": \"message_delta\", \"usage\": {\"output_tokens\": 20}}\n\ndata: \
                {\"type\": \"message_stop\"}\n\n";
    let world = World::start();
    let (address, heard, go) = gated_stream(first, rest);
    let provider = world.provider("Stand-in", "anthropic", &format!("{address}/anthropic"), PROVIDER_KEY);
    let route = world.route("Fast", "anthropic", &[(&provider, "test-model")]);
    let agent = world.set_access(AGENT, &route);
    let token = agent_token(&world.launch(&agent, "claude"), "claude");
    let (head, mut reader) = stream_call(&world.server, &token, &call_body());
    assert!(head.starts_with("HTTP/1.1 200"), "{head}");
    assert!(head.to_ascii_lowercase().contains("text/event-stream"), "{head}");
    let mut got = Vec::new();
    loop {
        let piece = chunk(&mut reader).unwrap_or_else(|| {
            panic!("the stream ended before its first piece: {}", String::from_utf8_lossy(&got))
        });
        got.extend_from_slice(&piece);
        if String::from_utf8_lossy(&got).contains("message_start") {
            break;
        }
    }
    // The provider is still holding the rest back, so the first piece came through the router before the last.
    go.send(()).unwrap();
    while let Some(piece) = chunk(&mut reader) {
        got.extend_from_slice(&piece);
    }
    let text = String::from_utf8_lossy(&got);
    assert!(text.contains("message_delta") && text.contains("message_stop"), "{text}");
    assert_eq!(heard_count(&heard), 1);
}

/// Scenario: model-router: An error does not echo a key
#[test]
fn an_error_does_not_echo_a_key() {
    let body = format!(r#"{{"error": {{"message": "the key {PROVIDER_KEY} is wrong for {PROMPT}"}}}}"#);
    let scope = anthropic(vec![Reply::json(401, &body)]);
    let answer = scope.world.anthropic(&scope.token, &call_body());
    let said = answer.json();
    assert_eq!(answer.status, 401, "{said}");
    assert_eq!(said["type"], "error");
    assert_eq!(said["error"]["type"], "authentication_error");
    assert!(!answer.text().contains(PROVIDER_KEY), "{said}");
    assert!(!answer.text().contains(PROMPT), "{said}");
    assert!(!answer.text().contains(&scope.token), "{said}");
    assert_eq!(heard_count(&scope.heard), 1);
}

/// Scenario: model-router: Usage is counted per route and agent
#[test]
fn usage_is_counted_per_route_and_agent() {
    let scope = anthropic(vec![Reply::json(200, ANSWER)]);
    let answer = scope.world.anthropic(&scope.token, &call_body());
    assert_eq!(answer.status, 200, "{}", answer.text());
    let usage = scope.world.usage();
    assert_eq!(usage["tokens"], 100, "{usage}");
    assert_eq!(usage["calls"], 1, "{usage}");
    let named = |list: &str, key: &str, name: &str| {
        usage[list]
            .as_array()
            .and_then(|all| all.iter().find(|one| one["name"] == key || one["name"] == name).cloned())
            .unwrap_or_else(|| panic!("no {name} in {list} of {usage}"))
    };
    let and_route = named("by_route", &scope.route, "Fast");
    assert_eq!((and_route["tokens"].as_u64(), and_route["calls"].as_u64()), (Some(100), Some(1)), "{usage}");
    let and_agent = named("by_agent", &scope.agent, "coder");
    assert_eq!((and_agent["tokens"].as_u64(), and_agent["calls"].as_u64()), (Some(100), Some(1)), "{usage}");
}

/// Scenario: model-router: A stream counts its tokens
#[test]
fn a_stream_counts_its_tokens() {
    let scope = anthropic(vec![Reply::new(200, "text/event-stream", STREAM)]);
    let (head, mut reader) = stream_call(&scope.world.server, &scope.token, &call_body());
    assert!(head.starts_with("HTTP/1.1 200"), "{head}");
    let text = chunks(&mut reader);
    assert!(text.contains("message_stop"), "{text}");
    let usage = scope.world.usage();
    assert_eq!(usage["tokens"], 100, "{usage}");
    assert_eq!(usage["calls"], 1, "{usage}");
    let by_route = usage["by_route"]
        .as_array()
        .and_then(|all| all.iter().find(|one| one["name"] == scope.route || one["name"] == "Fast").cloned());
    assert!(by_route.is_some_and(|one| one["tokens"] == 100), "{usage}");
}

#[test]
fn the_openai_door_lists_the_route_and_rewrites_the_model() {
    let world = World::start();
    let (address, heard) = stand_in(vec![Reply::json(200, OPENAI_ANSWER)]);
    let provider =
        world.provider("OpenAI Stand-in", "openai", &format!("{address}/v1"), "invented-openai-key");
    let route = world.route("Fast", "openai", &[(&provider, "gpt-test")]);
    let agent = world.set_access(AGENT, &route);
    let launch = world.launch(&agent, "codex");
    let expected = format!("http://{}/router/openai/v1", world.server.address);
    assert_eq!(env_value(&launch, "OPENAI_BASE_URL").as_deref(), Some(expected.as_str()));
    let token = agent_token(&launch, "codex");

    let bearer = format!("Bearer {token}");
    let answer = world.server.ask("GET", "/router/openai/v1/models", &[("Authorization", &bearer)], b"");
    let list = answer.is(200).json();
    assert_eq!(list["object"], "list");
    let ids: Vec<&str> =
        list["data"].as_array().unwrap().iter().filter_map(|one| one["id"].as_str()).collect();
    assert!(ids.contains(&route.as_str()), "{list}");
    assert!(ids.contains(&"gpt-test"), "{list}");
    assert!(list["data"].as_array().unwrap().iter().all(|one| one["object"] == "model"), "{list}");

    let body = json!({"model": "whatever", "messages": [{"role": "user", "content": PROMPT}]});
    let answer = world.openai(&token, &body);
    assert_eq!(answer.status, 200, "{}{}", answer.head, answer.text());
    assert!(answer.text().contains(r#""prompt_tokens": 12"#), "{}", answer.text());
    let got = call_at(&heard, 0);
    assert!(got.starts_with("POST /v1/chat/completions HTTP/1.1"), "{got}");
    let lower = got.to_ascii_lowercase();
    assert!(lower.contains("authorization: bearer invented-openai-key"), "{got}");
    assert!(!lower.contains("fka_"), "{got}");
    assert_eq!(sent_body(&got)["model"], "gpt-test");

    let usage = world.usage();
    assert_eq!(usage["tokens"], 17, "{usage}");
    assert_eq!(usage["calls"], 1, "{usage}");

    let answer = world.server.ask("GET", "/router/openai/v1/models", &[], b"");
    let said = answer.is(401).json();
    assert_eq!(said["error"]["type"], "authentication_error");
}
