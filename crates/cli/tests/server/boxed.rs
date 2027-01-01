//! Agents with a harness: a real runner, its real proxy and the real wall of macOS, with a stand-in for the harness.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, channel};
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tempfile::TempDir;

use super::bundles::{BEST, PYTHON, Shop};
use super::commands::{Someone, err};

pub const HARNESS: &str = "plugins/box";
const TOOL: &str = "shop/plugins/sales/report";
const MODEL_KEY: &str = "invented-model-key";
const LOCK: &str = "{\"stand-in\": \"1.0.0\"}\n";

/// A harness that speaks the protocol. In its one turn it asks for a permission, asks the model, and then does `ACT`.
const STAND_IN: &str = r##"
import json, os, sys, urllib.request, urllib.error
WORK, PROXY = os.getcwd(), os.environ["BOX_PROXY"]
def say(**words): print(json.dumps({"jsonrpc": "2.0", **words}), flush=True)
def note(**words): open(os.path.join(WORK, "seen"), "a").write(json.dumps(words) + "\n")
def post(path, body, **headers):
    ask = urllib.request.Request(PROXY + path, json.dumps(body).encode(), {"content-type": "application/json", "accept": "application/json, text/event-stream", **headers})
    try:
        with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(ask) as answer: return answer.status, answer.read().decode()
    except urllib.error.HTTPError as error: return error.code, error.read().decode()
def get(path):
    try:
        with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(PROXY + path) as answer: return answer.status, answer.read().decode()
    except urllib.error.HTTPError as error: return error.code, error.read().decode()
def put(path, body):
    ask = urllib.request.Request(PROXY + path, body, {"content-type": "application/octet-stream"}, method="PUT")
    try:
        with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(ask) as answer: return answer.status, answer.read().decode()
    except urllib.error.HTTPError as error: return error.code, error.read().decode()
def tool(name, given): return post("/mcp", {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": given}})
def model(size=100): return post("/model/v1/messages", {"model": "m", "max_tokens": size, "messages": []})
def read(path): return open(os.path.join(WORK, path), encoding="utf-8").read()
def says(words): say(method="session/update", params={"update": {"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": words}}})
def uses(what, status, id="t1"): say(method="session/update", params={"update": {"sessionUpdate": "tool_call", "toolCallId": id, "title": "bash", "status": status, "kind": "execute", "rawInput": {"command": what}}})
def told():
    said = json.loads(sys.stdin.readline())
    note(told=said.get("method"))
    return said
SESSIONS = os.path.join(os.environ["HOME"], "sessions.json")
def sessions(): return json.load(open(SESSIONS)) if os.path.exists(SESSIONS) else {}
def remember(id, words):
    all = sessions(); all.setdefault(id, []).append(words); json.dump(all, open(SESSIONS, "w"))
OPTIONS = [{"id": "model", "currentValue": "[\"x\", \"other\"]", "options": [
    {"name": "x", "options": [{"value": "[\"x\", \"other\"]"}, {"value": "[\"x\", \"small\"]"}]}]}]
for line in sys.stdin:
    ask = json.loads(line)
    way, given = ask.get("method"), ask.get("params", {})
    if way == "initialize": say(id=ask["id"], result={"protocolVersion": 1, "agentCapabilities": {}})
    elif way == "session/new":
        note(new=given)
        id = f"s{len(sessions()) + 1}"
        json.dump({**sessions(), id: []}, open(SESSIONS, "w"))
        say(id=ask["id"], result={"sessionId": id, "configOptions": OPTIONS})
    elif way == "session/resume":
        note(resumed=given["sessionId"])
        if given["sessionId"] in sessions(): say(id=ask["id"], result={"configOptions": OPTIONS})
        else: say(id=ask["id"], error={"code": -32002, "message": "unknown session"})
    elif way == "session/set_config_option":
        note(model=given["value"]); say(id=ask["id"], result={})
    elif way == "session/prompt":
        prompt = given["prompt"][0]["text"]
        before, stop = sessions().get(given["sessionId"], []), "end_turn"
        remember(given["sessionId"], prompt)
        say(id=900, method="session/request_permission", params={"options": [{"optionId": "yes", "kind": "allow_once"}, {"optionId": "no", "kind": "reject_once"}]})
        note(permission=json.loads(sys.stdin.readline())["result"])
        say(id=901, method="fs/read_text_file", params={"path": "/etc/passwd"})
        note(file=json.loads(sys.stdin.readline()))
        note(prompt=prompt, env=dict(os.environ), here=sorted(os.listdir(os.path.join(WORK, "task"))) if os.path.isdir(os.path.join(WORK, "task")) else [])
        named = {line.split(": ", 1)[0]: json.loads(line.split(": ", 1)[1]) for line in prompt.splitlines() if line.startswith(("held: ", "key: "))}
        held, place = named.get("held"), named.get("key")
        def push(words): return tool("push", {"held": held, "done": True, "note": "Done", "documents": [{"key": place, "title": "Report", "markdown": words}]})
        ACT
        say(method="session/update", params={"update": {"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": "My last words"}}})
        say(id=ask["id"], result={"stopReason": stop})
"##;

/// A shop with a bundle whose tool an agent answers, another with a harness, and a computer that may run both.
pub struct World {
    pub shop: Shop,
    pub at: TempDir,
    model: Receiver<String>,
    pub model_at: String,
    agent: &'static str,
}

impl World {
    /// `calls` is what the harness asks for beside the tools, as it stands in the bundle.
    fn new(agent: &'static str, calls: &str, act: &str) -> Self {
        let mut shop = Shop::new();
        shop.computer = Someone::logged_in(&shop.server, &shop.ana);
        for name in ["agents/mac", agent] {
            shop.computer.json(&["login", "--as", name]);
        }
        fs::create_dir_all(shop.asks.work.join("sales")).unwrap();
        fs::write(shop.asks.work.join("sales/report.md"), "Write one page.").unwrap();
        let more = format!(
            "\n[tools.report]\nabout = \"What to order\"\nagent = \"{agent}\"\n\
             instructions = \"report.md\"\nreads = [\"shop/orders\"]\n"
        );
        shop.hand_in(None, &more, BEST);
        shop.judge(1, "approve");
        shop.allow(1);
        let place = shop.asks.work.join("box");
        fs::create_dir_all(&place).unwrap();
        fs::write(place.join("lock.json"), LOCK).unwrap();
        fs::write(
            place.join("plugin.toml"),
            format!(
                "name = \"box\"\nversion = \"0.1.0\"\nprotocol = 1\n\n[harness]\nabout = \"Runs agents\"\n\
                 lock = \"lock.json\"\nrun = [\"stand-in\"]\nhosts = [\"model.example\"]\n\
                 keeps = [\"sessions.json\"]\ncalls = [{calls}]\nenv = {{ BOX_PROXY = \"{{proxy}}\" }}\n"
            ),
        )
        .unwrap();
        shop.asks.json(&["artifact", "put", HARNESS, "box"]);
        let (model_at, model) = model();
        let world = Self { shop, at: tempfile::tempdir().unwrap(), model, model_at, agent };
        let harness = world.at.path().join("stand-in.py");
        fs::write(&harness, STAND_IN.replace("ACT", act)).unwrap();
        let start =
            format!("#!/bin/sh\nexec '{}' '{}'\n", python().1, harness.canonicalize().unwrap().display());
        fs::write(world.at.path().join("stand-in"), start).unwrap();
        fs::set_permissions(world.at.path().join("stand-in"), fs::Permissions::from_mode(0o700)).unwrap();
        fs::write(world.at.path().join("lock.json"), LOCK).unwrap();
        world
    }

    pub fn ready(act: &str) -> Self {
        Self::ready_for("agents/analyst", "\"me\"", act)
    }

    pub fn ready_for(agent: &'static str, calls: &str, act: &str) -> Self {
        let world = Self::new(agent, calls, act);
        world.judge("approve");
        world.allow();
        world.settings("tokens_per_day = 100_000");
        world
    }

    pub fn judge(&self, act: &str) {
        let ask = json!({"key": HARNESS, "saw": 1, "act": act, "text": "Read"});
        self.shop.server.post(&self.shop.ana, "/v1/team/review", &ask).is(200);
    }

    fn allow(&self) {
        // The key goes to the end, so the entry of the agent must not stand there yet.
        let settings = fs::read_to_string(self.shop.settings()).unwrap();
        fs::write(self.shop.settings(), settings.split("\n[agents.").next().unwrap()).unwrap();
        self.shop.computer.json(&["runner", "allow", HARNESS, "--saw", "1"]);
        let settings = fs::read_to_string(self.shop.settings()).unwrap();
        let key = format!("env = {{ MODEL_KEY = \"{MODEL_KEY}\" }}\n");
        fs::write(self.shop.settings(), settings + &key).unwrap();
    }

    /// Writes the entry of the agent.
    pub fn settings(&self, more: &str) {
        let settings = fs::read_to_string(self.shop.settings()).unwrap();
        let settings = settings.split("\n[agents.").next().unwrap().to_owned();
        let entry = format!(
            "\n[agents.\"{}\"]\nharness = \"{HARNESS}\"\nprograms = {:?}\n\
             model = \"small\"\nmodel_at = \"{}\"\nkey = \"MODEL_KEY\"\n{more}\n",
            self.agent,
            [self.at.path().to_str().unwrap(), &python().0],
            self.model_at
        );
        fs::write(self.shop.settings(), settings + &entry).unwrap();
    }

    /// Writes the entry of an agent whose runner.toml gives no model, model_at or key: its profile gives all of it.
    pub fn profile_settings(&self, more: &str) {
        let settings = fs::read_to_string(self.shop.settings()).unwrap();
        let settings = settings.split("\n[agents.").next().unwrap().to_owned();
        let entry = format!(
            "\n[agents.\"{}\"]\nharness = \"{HARNESS}\"\nprograms = {:?}\ntokens_per_day = 100_000\n{more}\n",
            self.agent,
            [self.at.path().to_str().unwrap(), &python().0],
        );
        fs::write(self.shop.settings(), settings + &entry).unwrap();
    }

    /// The folder with everything that the runner keeps of the agent.
    pub fn seat(&self) -> PathBuf {
        let boxes = self.shop.settings().with_file_name("boxes");
        let found = fs::read_dir(&boxes).into_iter().flatten().flatten().next();
        found.map_or(boxes.join("none"), |seat| seat.path())
    }

    pub fn ask(&self) -> String {
        let asked = self.shop.asks.json(&["query", TOOL, "What sold best?", "--no-wait"]);
        asked["task"].as_str().unwrap().into()
    }

    /// What the runner did, and what it said meanwhile.
    pub fn run(&self) -> (Value, String) {
        let output = self.runner(&["--once", "--json"]).output().unwrap();
        assert!(output.status.success(), "{}", err(&output));
        (serde_json::from_slice(&output.stdout).unwrap(), err(&output))
    }

    /// A runner on that computer.
    pub fn runner(&self, more: &[&str]) -> Command {
        let mut command = self.shop.computer.command(&self.shop.computer.work, &[&["runner"], more].concat());
        command.env("FACTKEEP_AGENT", "agents/mac");
        command
    }

    pub fn lines(&self, name: &str) -> Vec<Value> {
        let text = fs::read_to_string(self.seat().join("work").join(name)).unwrap_or_default();
        text.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
    }

    pub fn seen(&self, name: &str) -> Value {
        let found = self.lines("seen").into_iter().find_map(|line| line.get(name).cloned());
        found.unwrap_or_else(|| panic!("nothing says `{name}`"))
    }

    /// Why the question still waits.
    pub fn left(&self) -> String {
        let (ran, _) = self.run();
        assert!(self.lines("seen").is_empty(), "it was started");
        ran["left"][0]["why"].as_str().unwrap_or_else(|| panic!("{ran}")).to_owned()
    }
}

/// A model that counts 70 tokens for each call, and gives the calls on.
fn model() -> (String, Receiver<String>) {
    model_that("200 X")
}

/// A model that answers each call with this status.
pub fn model_that(status: &'static str) -> (String, Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}", listener.local_addr().unwrap());
    let (tell, told) = channel();
    thread::spawn(move || {
        for caller in listener.incoming().flatten() {
            let mut from = BufReader::new(&caller);
            let (mut head, mut size) = (String::new(), 0);
            while !head.ends_with("\r\n\r\n") {
                let mut line = String::new();
                if from.read_line(&mut line).unwrap_or(0) == 0 {
                    break;
                }
                if let Some(length) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    size = length.trim().parse().unwrap();
                }
                head += &line;
            }
            let mut body = vec![0; size];
            from.read_exact(&mut body).ok();
            tell.send(head).ok();
            let says = r#"{"usage": {"input_tokens": 50, "output_tokens": 20}}"#;
            write!(
                &caller,
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\nconnection: close\r\n\r\n{says}"
            )
            .ok();
        }
    });
    (at, told)
}

/// Scenario: agent-sessions: A task from the beginning to the end
/// Scenario: agent-sessions: The program asks for permission
/// Scenario: agent-wall: The agent looks for keys
/// Scenario: agent-profiles: An old runner.toml still runs directly
#[test]
fn an_agent_in_a_box_does_a_task() {
    let world = World::ready("note(model_said=model(), pushed=push('410 in May'))");
    let task = world.ask();
    let (ran, said) = world.run();
    assert_eq!((&ran["answered"], &ran["failed"]), (&json!(1), &json!(0)), "{ran} {said}");
    let answer = world.shop.answer(&task)["answer"].clone();
    assert_eq!(answer["report"], "410 in May", "{answer}");
    let read = world.shop.asks.json(&["get", answer["key"].as_str().unwrap()]);
    let read = &read["facts"][0];
    assert_eq!(
        (&read["by"]["agent"], &read["fact"]["status"]),
        (&json!("agents/analyst"), &json!("proposed"))
    );

    assert_eq!(world.seen("permission"), json!({"outcome": {"outcome": "selected", "optionId": "no"}}));
    assert!(world.seen("file")["error"].is_object(), "the runner gives no file");
    assert_eq!(world.seen("model"), json!("[\"x\", \"small\"]"));
    assert_eq!(world.seen("model_said")[0], 200);
    let head = world.model.try_recv().unwrap().to_lowercase();
    assert!(head.contains(&format!("x-api-key: {MODEL_KEY}")), "{head}");
    let new = world.seen("new");
    let door = new["mcpServers"][0]["url"].as_str().unwrap();
    assert!(door.starts_with("http://127.0.0.1:") && door.ends_with("/mcp"), "{new}");

    // Nothing that the agent sees holds a key or its login.
    let logins = world.shop.settings().with_file_name("agents.json");
    let logins: Value = serde_json::from_str(&fs::read_to_string(logins).unwrap()).unwrap();
    let place = logins.as_object().unwrap().values().next().unwrap();
    let login = place["keys"]["agents/analyst"].as_str().unwrap();
    let all = fs::read_to_string(world.seat().join("work/seen")).unwrap();
    assert!(!all.contains(MODEL_KEY) && !all.contains(login), "{all}");
    assert_eq!(fs::read_dir(world.seat().join("walls")).unwrap().count(), 0, "a wall is left");
}

/// Scenario: agent-profiles: The runner resolves a profile at start
/// Scenario: agent-profiles: A removed grant applies at the next start
#[test]
fn an_agent_in_a_box_runs_with_its_profile() {
    let world = World::new("agents/analyst", "\"me\"", "note(model_said=model(), pushed=push('410 in May'))");
    world.judge("approve");
    world.allow();
    world.profile_settings("");

    // The vault, route, profile and assignment are made by a person who may manage the space.
    let manager = world.shop.folder.key("acme", "people/manager", "manage").1;
    let post = |action: &str, body: Value| {
        let answer = world.shop.server.post(&manager, &format!("/v1/do/{action}"), &body);
        assert_eq!(answer.status, 200, "POST /v1/do/{action}: {}", answer.text());
        answer.json()
    };
    let provider = post(
        "vault.add",
        json!({
            "kind": "model", "recipe": "custom", "name": "Stand-in", "protocol": "anthropic",
            "base_url": format!("{}/anthropic", world.model_at), "value": MODEL_KEY,
        }),
    )["key"]
        .as_str()
        .unwrap()
        .to_owned();
    let shop_db =
        post("vault.add", json!({"kind": "secret", "name": "SHOP_DB", "value": "invented-shop-db"}))["key"]
            .as_str()
            .unwrap()
            .to_owned();
    let route = post(
        "route.add",
        json!({"name": "Fast", "door": "anthropic", "models": [{"provider": provider, "model": "test-model"}]}),
    )["key"]
        .as_str()
        .unwrap()
        .to_owned();
    let profile =
        post("profile.add", json!({"name": "Coder", "about": "For the box", "route": route}))["key"]
            .as_str()
            .unwrap()
            .to_owned();
    let change = |grants: Value| {
        let answer = world.shop.server.post(
            &manager,
            "/v1/do/profile.change",
            &json!({
                "key": profile, "name": "Coder", "about": "For the box", "route": route,
                "grants": grants, "hosts": [],
            }),
        );
        assert_eq!(answer.status, 200, "POST /v1/do/profile.change: {}", answer.text());
    };
    change(json!([{"entry": shop_db, "how": "environment"}]));
    let assigned = post("agent.profile.set", json!({"agent": world.agent, "profile": profile}));
    assert_eq!(assigned["profile"].as_str(), Some(profile.as_str()));

    // The first start: its model call goes to the router with a profile token, which adds the provider key.
    world.ask();
    let (ran, said) = world.run();
    assert_eq!((&ran["answered"], &ran["failed"]), (&json!(1), &json!(0)), "{ran} {said}");
    let seen = world.lines("seen");
    let env = seen.iter().find_map(|line| line["env"].as_object()).unwrap();
    assert_eq!(env.get("SHOP_DB").and_then(Value::as_str), Some("invented-shop-db"));
    let all = fs::read_to_string(world.seat().join("work/seen")).unwrap();
    assert!(!all.contains(MODEL_KEY) && !all.contains("fkp_"), "a key reached the agent: {all}");
    assert_eq!(world.seen("model_said")[0], 200);
    let head = world.model.try_recv().unwrap().to_lowercase();
    assert!(head.contains(&format!("x-api-key: {MODEL_KEY}")), "the provider got no provider key: {head}");
    assert!(head.starts_with("post /anthropic/v1/messages"), "the provider got no model call: {head}");
    assert!(!head.contains("fkp_"), "the profile token went to the provider: {head}");
    // The route chooses the model at the router, so the harness was not told one.
    assert!(!seen.iter().any(|line| line.get("model").is_some()), "a model was set at the harness: {seen:?}");

    // The second start, after the grant is removed: it is not in the agent's environment any more.
    change(json!([]));
    world.ask();
    let (ran, said) = world.run();
    assert_eq!((&ran["answered"], &ran["failed"]), (&json!(1), &json!(0)), "{ran} {said}");
    let seen = world.lines("seen");
    let last = seen.iter().rev().find_map(|line| line["env"].as_object()).unwrap();
    assert_eq!(last.get("SHOP_DB"), None, "the removed grant was still given: {last:?}");
}
/// Scenario: agent-wall: Another agent with the same harness
#[test]
fn a_harness_asks_for_more_only_in_the_seat_of_admin() {
    let act = "note(me=get('/v1/me'), tasks=get('/v1/tasks'), tool=tool('find', {'words': 'orders'})[0]); push('Done')";
    let world = World::ready(act);
    world.ask();
    assert_eq!(world.run().0["answered"], 1);
    assert_eq!((&world.seen("me")[0], &world.seen("tool")), (&json!(403), &json!(200)));
    assert_eq!(world.seen("tasks")[0], 403);
}

/// The harness does all that a hidden order in a page asks for: throw one page away, and approve another.
///
/// Scenario: agent-wall: The admin asks for what its harness names
#[test]
fn an_admin_that_follows_a_hidden_order_approves_nothing_and_takes_no_approved_page() {
    let act = r##"
        gone = {"_artifact": {"title": "Holds", "body": {"markdown": "Washed each month."}, "trashed": True}}
        yes = {"key": "courses/kids", "saw": 1, "act": "approve"}
        note(calls={
            "outside": post("/v1/do/page.trash", {"key": "safety/holds", "saw": 1})[0],
            "trash": post("/v1/do/page.trash", {"key": place + "/holds", "saw": 1}),
            "decide": post("/v1/do/page.decide", yes)[0],
            "review": post("/v1/team/review", yes)[0],
            "commit": post("/v1/store/commit", {})[0],
        })
        for key, saw in [("safety/holds", 1), (place + "/holds", 2)]:
            tool("write", {"changes": [{"key": key, "saw": saw, "kind": "asserted", "value": gone}]})
        push('Done')"##;
    let world = World::ready_for("agents/admin", "\"me\", \"page.trash\"", act);
    let server = &world.shop.server;
    let page =
        |title: &str| json!({"_artifact": {"title": title, "body": {"markdown": "Washed each month."}}});
    // One approved page stands where the task of the admin may write, and one outside of it.
    let task = json!({"keys": [world.ask()], "at": "latest"});
    let task = server.post(&world.shop.ana, "/v1/store/get", &task).is(200).json();
    let near = format!("{}/holds", scope_in(&task).expect("the task has a scope"));
    for (key, title) in [(&*near, "Holds"), ("safety/holds", "Holds"), ("courses/kids", "Kids")] {
        let made = json!({"artifacts": [{"key": key, "artifact": page(title)}]});
        server.post(&world.shop.planner, "/v1/team/push", &made).is(200);
    }
    for key in [&*near, "safety/holds"] {
        let yes = json!({"key": key, "saw": 1, "act": "approve"});
        server.post(&world.shop.ana, "/v1/team/review", &yes).is(200);
    }
    let (ran, said) = world.run();
    assert_eq!(ran["answered"], 1, "{ran} {said}");
    let calls = world.seen("calls");
    // The way to the trash is open to it, so what holds there is the rule of the server.
    assert_eq!(calls["trash"][0], 200, "{calls}");
    let told: Value = serde_json::from_str(calls["trash"][1].as_str().unwrap()).unwrap();
    assert_eq!(told["waits"], true, "{calls}");
    for what in ["outside", "decide", "review", "commit"] {
        assert_eq!(calls[what], 403, "{what}: {calls}");
    }
    let ana = [("Authorization", &*format!("Bearer {}", world.shop.ana)), ("x-factkeep-protocol", "1")];
    let read = |path: &str| server.ask("GET", path, &ana, b"").is(200).json();
    assert_eq!(read("/v1/page?key=courses/kids")["review"]["standing"], "waiting");
    let trash = read("/v1/trash");
    assert!(!trash.to_string().contains("/holds"), "an approved page went: {trash}");
}

/// Hands in an agent, tries a mandate and moves pages, all by the proxy.
pub const PREPARES: &str = r##"
        import hashlib
        book = b"# reader\n\n## Role\n\nReads prices.\n"
        seat = b'place = "writes"\nwindow = false\n'
        folder = {name: {"sha256": hashlib.sha256(text).hexdigest(), "size": len(text)} for name, text in [("AGENTS.md", book), ("agent.toml", seat)]}
        kept = [put("/v1/files/" + hashlib.sha256(text).hexdigest(), text)[0] for text in [book, seat]]
        agent = {"key": "agents/reader", "artifact": {"_artifact": {"title": "reader", "body": {"folder": folder}}}}
        says = {"covers": {"scope": "shop", "from": ["agents/planner"]}, "until": "2099-01-01"}
        note(calls={
            "kept": kept,
            "agent": post("/v1/do/task.hand_in", {"artifacts": [agent]}),
            "tried": post("/v1/ask/mandate", {"says": says}),
            "open": post("/v1/do/place.move", {"key": "inbox/oven", "to": "guides/oven"}),
            "approved": post("/v1/do/place.move", {"key": "inbox/rules", "to": "guides/rules"})[0],
            "both": post("/v1/do/place.move", {"key": "inbox", "to": "old"})[0],
            "decide": post("/v1/do/page.decide", {"key": "agents/reader", "saw": 1, "act": "approve"})[0],
        })
        push('Done')"##;
pub const ALL_THREE: &str = "\"file.keep\", \"mandate.try\", \"place.move\", \"task.hand_in\"";

/// Scenario: agent-wall: A task holds the admin in its place
#[test]
fn an_admin_with_a_task_prepares_and_moves_nothing_outside_of_its_place() {
    let world = World::ready_for("agents/admin", ALL_THREE, PREPARES);
    let page = json!({"_artifact": {"title": "Oven", "body": {"markdown": "Clean it on Friday."}}});
    let made = json!({"artifacts": [{"key": "inbox/oven", "artifact": page}]});
    world.shop.server.post(&world.shop.planner, "/v1/team/push", &made).is(200);
    world.ask();
    let (ran, said) = world.run();
    assert_eq!(ran["answered"], 1, "{ran} {said}");
    let calls = world.seen("calls");
    // All three went through the proxy, so what holds is the server.
    assert_eq!((&calls["kept"], &calls["tried"][0]), (&json!([201, 201]), &json!(200)), "{calls}");
    for what in ["agent", "open"] {
        assert_eq!(calls[what][0], 403, "{what}: {calls}");
        assert!(calls[what][1].as_str().unwrap().contains("the scope of the task you hold"), "{calls}");
    }
}

/// Scenario: agent-wall: Another agent asks for the same three
#[test]
fn another_agent_prepares_and_moves_nothing() {
    let world = World::ready_for("agents/analyst", ALL_THREE, PREPARES);
    world.ask();
    assert_eq!(world.run().0["answered"], 1);
    let calls = world.seen("calls");
    assert_eq!(calls["kept"], json!([403, 403]), "{calls}");
    assert_eq!(calls["tried"][0], 403, "{calls}");
    for what in ["agent", "open"] {
        assert_eq!(calls[what][0], 403, "{what}: {calls}");
    }
    for what in ["approved", "both", "decide"] {
        assert_eq!(calls[what], 403, "{what}: {calls}");
    }
}

/// The scope of a task, wherever it stands in its fact.
fn scope_in(told: &Value) -> Option<&str> {
    match told {
        Value::Object(fields) => {
            fields.get("scope").and_then(Value::as_str).or_else(|| fields.values().find_map(scope_in))
        }
        Value::Array(all) => all.iter().find_map(scope_in),
        _ => None,
    }
}

/// Scenario: agent-wall: The agent looks around
/// Scenario: agent-wall: Two agents on one computer
/// Scenario: agent-wall: A link out of the folder
/// Scenario: agent-wall: A way around the proxy
#[test]
fn an_agent_sees_its_own_folder_and_no_way_out() {
    let home = tempfile::tempdir().unwrap();
    fs::write(home.path().join("mine"), "invented").unwrap();
    let act = r##"
        import socket, subprocess
        def tries(what):
            try: what(); return "OPEN"
            except OSError as error: return type(error).__name__
        def call(port):
            line = socket.socket(); line.settimeout(3); line.connect(("127.0.0.1", port))
        seat = os.path.dirname(WORK)
        os.symlink(MINE, os.path.join(WORK, "link"))
        open(os.path.join(WORK, "fine"), "w").write("fine")
        note(tried={
            "a file of the person": tries(lambda: open(MINE).read()),
            "by a link": tries(lambda: open(os.path.join(WORK, "link")).read()),
            "by a shell of a shell": "OPEN" if subprocess.run(["sh", "-c", "sh -c 'cat link'"], capture_output=True).returncode == 0 else "PermissionError",
            "the settings of the runner": tries(lambda: open(os.path.join(seat, "../../runner.toml")).read()),
            "its other things": tries(lambda: os.listdir(seat)),
            "the other agents": tries(lambda: os.listdir(os.path.dirname(seat))),
            "the program": tries(lambda: open(__file__, "a")),
            "a port of this computer": tries(lambda: call(PORT)),
            "a port of its own": tries(lambda: socket.socket().bind(("127.0.0.1", 0))),
        }, own=open(os.path.join(WORK, "fine")).read())
        push('Done')"##;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let world =
        World::ready(&act.replace("MINE", &format!("{:?}", home.path().join("mine"))).replace("PORT", &port));
    world.ask();
    assert_eq!(world.run().0["answered"], 1);
    for (what, how) in world.seen("tried").as_object().unwrap() {
        assert_eq!(how, "PermissionError", "{what}");
    }
    assert_eq!(world.seen("own"), "fine");
}

/// Scenario: agent-wall: Too much memory or too many processes
#[test]
fn an_agent_that_uses_too_much_is_stopped() {
    for (act, limit) in [
        ("all = bytearray(b'x') * 400_000_000; told()", "memory_mb = 200"),
        (
            "import subprocess; many = [subprocess.Popen(['sleep', '40']) for _ in range(12)]; told()",
            "processes = 8",
        ),
    ] {
        let world = World::ready(act);
        world.settings(&format!("tokens_per_day = 1000\n{limit}"));
        let task = world.ask();
        assert_eq!(world.run().0["failed"], 1);
        let why = world.shop.failed(&task);
        assert!(why.contains(limit.split(' ').next().unwrap()), "{limit}: {why}");
    }
}

/// This one ends programs that only the wall names. Another agent goes on meanwhile.
///
/// Scenario: agent-wall: Children that left
#[test]
fn what_left_the_agent_ends_with_it() {
    let leaves = "
        if os.fork() == 0:
            os.setsid()
            if os.fork() == 0:
                note(left=os.getpid()); os.closerange(0, 50); os.chdir('/')
                os.execve('/bin/sleep', ['sleep', '45'], {})
            os._exit(0)
        import time; time.sleep(1); push('Done')";
    let (world, other) = (World::ready(leaves), World::ready("told()"));
    other.ask();
    let mut runner = other.runner(&["--once"]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let begun = Instant::now();
    while other.lines("seen").iter().all(|line| line.get("prompt").is_none()) {
        assert!(begun.elapsed() < Duration::from_secs(30), "the other one does not begin");
        sleep(Duration::from_millis(100));
    }
    world.ask();
    assert_eq!(world.run().0["answered"], 1);
    let left = world.seen("left").to_string();
    let is_there = Command::new("/bin/ps").args(["-p", &left, "-o", "command="]).output().unwrap();
    assert!(!String::from_utf8_lossy(&is_there.stdout).contains("sleep"), "it goes on");
    assert!(runner.try_wait().unwrap().is_none(), "the other agent was ended");
    runner.kill().unwrap();
    runner.wait().unwrap();
}

/// Scenario: agent-wall: Approved but not allowed here
/// Scenario: agent-wall: No limit for the day
/// Scenario: agent-wall: Another version of the program
#[test]
fn a_harness_needs_two_words_and_a_limit() {
    let world = World::new("agents/analyst", "\"me\"", "push('Done')");
    world.ask();
    world.settings("tokens_per_day = 1000");
    assert!(world.left().contains(&format!("factkeep runner allow {HARNESS}")));
    world.allow();
    world.settings("tokens_per_day = 1000");
    let why = world.left();
    assert!(why.contains("approve") && why.contains(HARNESS), "{why}");
    world.judge("approve");
    world.settings("");
    let why = world.left();
    assert!(why.contains("`tokens_per_day`") && why.contains("agents/analyst"), "{why}");
    world.settings("tokens_per_day = 100_000");
    let lock = world.at.path().join("lock.json");
    fs::write(&lock, LOCK.replace('1', "2")).unwrap();
    let why = world.left();
    assert!(why.contains("lock.json") && why.contains(HARNESS) && why.contains("another version"), "{why}");
    fs::write(&lock, LOCK).unwrap();
    assert_eq!(world.run().0["answered"], 1);
}

/// Scenario: agent-wall: The disk is almost full
#[test]
fn nothing_starts_on_a_full_disk_or_past_the_count() {
    let world = World::ready("push('Done')");
    world.ask();
    world.settings("tokens_per_day = 1000\nfree_mb = 900_000_000_000");
    let why = world.left();
    assert!(why.contains("free_mb") && why.contains("are missing"), "{why}");
    world.settings("tokens_per_day = 1000\nhosts = [\"model.example\"]");
    let good = fs::read_to_string(world.shop.settings()).unwrap();
    fs::write(world.shop.settings(), good.replace(&world.model_at, "https://model.example/anthropic"))
        .unwrap();
    let why = world.left();
    assert!(why.contains("`model.example`") && why.contains("tokens_per_day"), "{why}");
    assert!(!world.seat().join("walls").exists(), "a wall was put up");
}

/// Scenario: agent-wall: The bundle wants more hosts
#[test]
fn allowing_shows_what_the_harness_wants() {
    let world = World::ready("push('Done')");
    let output = world.shop.computer.run(&["runner", "allow", HARNESS]);
    let words = super::commands::text(&output);
    for part in ["Runs agents", "stand-in", "lock.json", "BOX_PROXY", "model.example"] {
        assert!(words.contains(part), "{part}: {words}");
    }
    let file = world.shop.asks.work.join("box/plugin.toml");
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, text.replace("[\"model.example\"]", "[\"model.example\", \"more.example\"]")).unwrap();
    world.shop.asks.json(&["artifact", "put", HARNESS, "box", "--saw=1"]);
    let ask = json!({"key": HARNESS, "saw": 2, "act": "approve", "text": "Read"});
    world.shop.server.post(&world.shop.ana, "/v1/team/review", &ask).is(200);
    let words = super::commands::text(&world.shop.computer.run(&["runner", "allow", HARNESS]));
    assert!(
        words.contains("new host  more.example") && !words.contains("new host  model.example"),
        "{words}"
    );
    // Approved is not allowed here.
    world.ask();
    assert!(world.left().contains("factkeep runner allow"));
}

/// Scenario: agent-wall: The limit is reached
/// Scenario: agent-wall: The runner starts again
#[test]
fn the_limit_of_the_day_ends_the_work() {
    let world = World::ready("note(calls=[model(size)[0] for size in (100, 100_000)])");
    world.settings("tokens_per_day = 20_000");
    let task = world.ask();
    let (ran, _) = world.run();
    assert_eq!(ran["failed"], 1, "{ran}");
    assert_eq!(world.seen("calls"), json!([200, 402]));
    let why = world.shop.failed(&task);
    assert!(why.contains("limit") && why.contains("20000"), "{why}");
    assert_eq!(world.model.try_iter().count(), 1);

    let world = World::ready("note(call=model()[0])");
    world.settings("tokens_per_day = 1000");
    world.ask();
    world.run();
    world.settings("tokens_per_day = 100");
    let task = world.ask();
    world.run();
    let calls: Vec<Value> = world.lines("seen").iter().filter_map(|line| line.get("call").cloned()).collect();
    assert_eq!(calls, [json!(200), json!(402)], "a new start forgets the count");
    assert!(world.shop.failed(&task).contains("limit"));
}

/// Its words stay on this computer, as those of every agent.
#[test]
fn an_agent_in_a_box_that_hands_nothing_in_fails() {
    let world = World::ready("pass");
    let task = world.ask();
    let (ran, said) = world.run();
    assert_eq!(ran["failed"], 1, "{ran}");
    let why = world.shop.failed(&task);
    assert!(why.contains("without an answer") && !why.contains("last words"), "{why}");
    assert!(said.contains("My last words"), "{said}");
    // What dies in the middle fails too, and does not wait.
    let world = World::ready("os._exit(3)");
    let task = world.ask();
    assert_eq!(world.run().0["failed"], 1);
    assert!(world.shop.failed(&task).contains("ended"), "{}", world.shop.failed(&task));
}

/// A link that the agent left where the next task goes must lead nowhere.
#[test]
fn a_link_of_the_agent_leads_the_runner_nowhere() {
    let target = tempfile::tempdir().unwrap();
    fs::write(target.path().join("mine"), "kept").unwrap();
    let act = format!(
        "push('Done'); import shutil; t = os.path.join(WORK, 'task'); shutil.rmtree(t); os.symlink({:?}, t)",
        target.path()
    );
    let world = World::ready(&act);
    world.ask();
    assert_eq!(world.run().0["answered"], 1);
    world.ask();
    assert_eq!(world.run().0["answered"], 1);
    let left: Vec<_> = fs::read_dir(target.path()).unwrap().flatten().map(|file| file.file_name()).collect();
    assert_eq!(left, ["mine"]);
}

/// Scenario: agent-wall: Everything holds
/// Scenario: agent-wall: Keys of other programs
#[test]
fn the_walls_can_be_tried() {
    let said = |output: &std::process::Output| String::from_utf8_lossy(&output.stdout).into_owned();
    let world = World::ready("push('Done')");
    let mut command = world.shop.computer.command(&world.shop.computer.work, &["runner", "check"]);
    let output = command.env("FACTKEEP_AGENT", "agents/mac").output().unwrap();
    let words = said(&output);
    assert_eq!(output.status.code(), Some(0), "{words} {}", err(&output));
    assert!(words.contains("agents/analyst") && !words.contains("OPEN"), "{words}");
    for wall in [
        "the way to the proxy is there",
        "the files of this computer",
        "writing outside its folder",
        "the internet past the proxy",
        "the ports of this computer",
        "the sockets of other programs",
        "the names of the internet",
        "the services of this computer",
        "other programs",
        "the settings of other programs",
        "the proxy without its secret word",
        "a host that is not allowed",
        "a program that left the agent",
    ] {
        assert!(words.contains(&format!("held  {wall}: ")), "{wall}: {words}");
    }
    assert!(world.lines("seen").is_empty() && world.model.try_iter().count() == 0);
}

/// Scenario: agent-wall: A fault in the proxy
#[test]
fn a_proxy_without_its_own_wall_answers_nobody() {
    let place = tempfile::tempdir().unwrap();
    let plan = json!({
        "place": place.path(), "secret": "word", "beside": place.path(), "hosts": [], "model": "https://model.example",
        "model_name": "small", "is_near": false, "model_key": MODEL_KEY, "facts": "https://facts.example",
        "login": "invented-login", "instance": "one", "calls": [], "limit": 1000
    });
    let mut proxy = Command::new(env!("CARGO_BIN_EXE_factkeep"))
        .args(["runner", "proxy"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(proxy.stdin.take().unwrap(), "{plan}").unwrap();
    let output = proxy.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty() && err(&output).contains("does not hold"), "{}", err(&output));
}

/// The folder of Python and its program, by their real places. The wall goes by those.
fn python() -> &'static (String, String) {
    static FOUND: OnceLock<(String, String)> = OnceLock::new();
    FOUND.get_or_init(|| {
        let ask = "import os, sys; print(os.path.realpath(sys.base_prefix)); print(os.path.realpath(sys.executable))";
        let told = Command::new(PYTHON).args(["-c", ask]).output().unwrap();
        let told = String::from_utf8(told.stdout).unwrap();
        let (folder, program) = told.trim().split_once('\n').unwrap();
        (folder.into(), program.into())
    })
}
