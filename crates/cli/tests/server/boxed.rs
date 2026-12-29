//! Agents with a harness: a real runner and its real proxy, with a stand-in for the container program. What a container
//! holds back is tried with a real one, by `factkeep runner check`.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::process::Command;
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use serde_json::{Value, json};
use tempfile::TempDir;

use super::bundles::{BEST, PYTHON, Shop};
use super::commands::{Someone, err};

pub const HARNESS: &str = "plugins/box";
const TOOL: &str = "shop/plugins/sales/report";
const MODEL_KEY: &str = "invented-model-key";
const IMAGE: &str = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
const PROXY: &str = "sha256:2222222222222222222222222222222222222222222222222222222222222222";

/// Does what the runner asks of the container program, with ordinary programs of this computer. It keeps every line that
/// it was called with.
const DOCKER: &str = r##"#!PYTHON
import json, os, subprocess, sys
AT, FACTKEEP, HARNESS = PLACES
words = sys.argv[1:]
with open(os.path.join(AT, "calls"), "a") as calls: calls.write(json.dumps(words) + "\n")
def after(flag): return [words[n + 1] for n, word in enumerate(words) if word == flag]
def place(name): return os.path.join(AT, "box-" + name)
if words[0] == "info": print('["name=rootless"]')
elif words[:2] == ["image", "inspect"]:
    if words[-1] not in IMAGES: sys.exit("no such image")
    print(words[-1])
elif words[0] == "create":
    image = next(n for n, word in enumerate(words) if word in IMAGES)
    json.dump({"image": words[image], "run": words[image + 1:], "mounts": dict(m.split(":")[1::-1] for m in after("-v"))}, open(place(after("--name")[0]), "w"))
elif words[0] == "rm":
    if os.path.exists(os.path.join(AT, "stuck")): sys.exit("the daemon is stuck")
    for name in words[2:]:
        if os.path.exists(place(name)): os.remove(place(name))
        elif os.path.exists(os.path.join(AT, name)): os.remove(os.path.join(AT, name))
elif words[0] == "ps":
    # A container that a killed runner left behind.
    if os.path.exists(os.path.join(AT, "left-behind")): print("left-behind")
elif words[0] == "start":
    box = json.load(open(place(words[-1])))
    run = box["run"]
    if run[-1] == "proxy":
        plan = json.loads(sys.stdin.readline())
        open(os.path.join(AT, "listens"), "w").write(plan["listen"])
        plan["place"], plan["listen"] = box["mounts"][plan["place"]], "127.0.0.1:0"
        plan["facts"] = plan["facts"].replace("host.docker.internal", "127.0.0.1")
        plan["model"] = plan["model"].replace("host.docker.internal", "127.0.0.1")
        proxy = subprocess.Popen([FACTKEEP, *run], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        proxy.stdin.write(json.dumps(plan) + "\n"); proxy.stdin.flush()
        ready = proxy.stdout.readline()
        open(os.path.join(AT, "proxy"), "w").write(ready.split()[1])
        print(ready, end="", flush=True)
        sys.stdin.read()
        proxy.stdin.close(); proxy.wait()
    elif run[-1] == "probe":
        sys.stdin.read()
        for wall in ["the files of this computer", "the internet"]:
            print(json.dumps({"wall": wall, "held": wall not in OPEN, "seen": "tried"}))
    else:
        env = {"PATH": os.environ["PATH"], "HOME": box["mounts"]["/box"], "PROXY": open(os.path.join(AT, "proxy")).read(), "WORK": box["mounts"]["/work"], "AT": AT}
        sys.exit(subprocess.run([sys.executable, HARNESS], env=env).returncode)
"##;

/// A harness that speaks the protocol. In its one turn it asks for a permission, asks the model, and then does `ACT`.
const STAND_IN: &str = r##"
import json, os, sys, urllib.request, urllib.error
AT, WORK, PROXY = os.environ["AT"], os.environ["WORK"], "http://" + os.environ["PROXY"]
def say(**words): print(json.dumps({"jsonrpc": "2.0", **words}), flush=True)
def note(**words): open(os.path.join(AT, "seen"), "a").write(json.dumps(words) + "\n")
def post(path, body, **headers):
    ask = urllib.request.Request(PROXY + path, json.dumps(body).encode(), {"content-type": "application/json", "accept": "application/json, text/event-stream", **headers})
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
    model_at: String,
}

impl World {
    fn new(act: &str) -> Self {
        let mut shop = Shop::new();
        shop.computer = Someone::logged_in(&shop.server, &shop.ana);
        for name in ["agents/mac", "agents/analyst"] {
            shop.computer.json(&["login", "--as", name]);
        }
        fs::create_dir_all(shop.asks.work.join("sales")).unwrap();
        fs::write(shop.asks.work.join("sales/report.md"), "Write one page.").unwrap();
        let more = "\n[tools.report]\nabout = \"What to order\"\nagent = \"agents/analyst\"\n\
                    instructions = \"report.md\"\nreads = [\"shop/orders\"]\n";
        shop.hand_in(None, more, BEST);
        shop.judge(1, "approve");
        shop.allow(1);
        let place = shop.asks.work.join("box");
        fs::create_dir_all(&place).unwrap();
        fs::write(place.join("Containerfile"), "FROM scratch\n").unwrap();
        fs::write(
            place.join("plugin.toml"),
            "name = \"box\"\nversion = \"0.1.0\"\nprotocol = 1\n\n[harness]\nabout = \"Runs agents\"\n\
             image = \"Containerfile\"\nrun = [\"stand-in\"]\nhosts = [\"model.example\"]\n\
             keeps = [\"sessions.json\"]\n",
        )
        .unwrap();
        shop.asks.json(&["artifact", "put", HARNESS, "box"]);
        let (model_at, model) = model();
        let world = Self { shop, at: tempfile::tempdir().unwrap(), model, model_at };
        world.docker("[]");
        fs::write(world.at.path().join("stand-in.py"), STAND_IN.replace("ACT", act)).unwrap();
        world
    }

    pub fn ready(act: &str) -> Self {
        let world = Self::new(act);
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
            "\n[agents.\"agents/analyst\"]\nharness = \"{HARNESS}\"\nimage = \"{IMAGE}\"\nproxy = \"{PROXY}\"\n\
             model = \"small\"\nmodel_at = \"{}\"\nkey = \"MODEL_KEY\"\n{more}\n",
            self.model_at
        );
        fs::write(self.shop.settings(), settings + &entry).unwrap();
    }

    /// Lays out the container program. `open` are the walls that do not hold.
    fn docker(&self, open: &str) {
        let at = self.at.path();
        let places = json!([at, env!("CARGO_BIN_EXE_factkeep"), at.join("stand-in.py")]).to_string();
        let program = DOCKER
            .replace("PLACES", &places)
            .replace("IMAGES", &format!("{:?}", [IMAGE, PROXY]))
            .replace("OPEN", open);
        fs::write(at.join("docker.py"), program).unwrap();
        let start = format!("#!/bin/sh\nexec {PYTHON} '{}' \"$@\"\n", at.join("docker.py").display());
        fs::write(at.join("docker"), start).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(at.join("docker"), fs::Permissions::from_mode(0o700)).unwrap();
        }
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
        let path = format!("{}:{}", self.at.path().display(), std::env::var("PATH").unwrap());
        command.env("FACTKEEP_AGENT", "agents/mac").env("PATH", path);
        command
    }

    pub fn lines(&self, name: &str) -> Vec<Value> {
        let text = fs::read_to_string(self.at.path().join(name)).unwrap_or_default();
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
                "HTTP/1.1 200 X\r\ncontent-type: application/json\r\nconnection: close\r\n\r\n{says}"
            )
            .ok();
        }
    });
    (at, told)
}

/// Scenario: agent-sessions: A task from the beginning to the end
/// Scenario: agent-sessions: The program asks for permission
/// Scenario: agent-container: The agent looks for keys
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
    assert_eq!(new["mcpServers"][0]["url"], "http://proxy:8080/mcp", "{new}");

    // Neither the words of the containers nor what the agent sees hold a key or its login.
    let logins = world.shop.settings().with_file_name("agents.json");
    let logins: Value = serde_json::from_str(&fs::read_to_string(logins).unwrap()).unwrap();
    let place = logins.as_object().unwrap().values().next().unwrap();
    let login = place["keys"]["agents/analyst"].as_str().unwrap();
    for name in ["calls", "seen"] {
        let all = fs::read_to_string(world.at.path().join(name)).unwrap();
        assert!(!all.contains(MODEL_KEY) && !all.contains(login), "{name}: {all}");
    }
    let left = fs::read_dir(world.at.path()).unwrap().flatten();
    assert!(
        !left.into_iter().any(|file| file.file_name().to_string_lossy().starts_with("box-")),
        "one is left"
    );
}

/// The words that make the walls. What they hold is tried with a real container.
#[test]
fn the_box_has_all_its_walls() {
    let world = World::ready("push('Done')");
    world.ask();
    world.run();
    let calls: Vec<Vec<String>> =
        world.lines("calls").into_iter().map(|line| serde_json::from_value(line).unwrap()).collect();
    let agent =
        calls.iter().find(|words| words[0] == "create" && words.last().unwrap() == "stand-in").unwrap();
    let all = agent.join(" ");
    for part in [
        "--read-only",
        "--cap-drop ALL",
        "--security-opt no-new-privileges",
        "--cpus 2",
        "--memory 2048m --memory-swap 2048m",
        "--pids-limit 256",
        "http_proxy=http://proxy:8080",
        // What the container program would add from its own settings.
        "ALL_PROXY=http://proxy:8080",
        "FTP_PROXY=http://proxy:8080",
        "--log-driver none",
        "--dns 127.0.0.1",
    ] {
        assert!(all.contains(part), "{part}: {all}");
    }
    assert!(
        !all.contains("docker.sock") && !all.contains("--privileged") && !all.contains("host.docker"),
        "{all}"
    );
    assert_eq!(agent.iter().filter(|word| *word == "-v").count(), 2, "{all}");
    let proxy = calls.iter().find(|words| words[0] == "create" && words.last().unwrap() == "proxy").unwrap();
    let words = proxy.join(" ");
    for part in
        ["--read-only", "--memory 1g --memory-swap 1g", "--cpus 1", "--log-driver none", "ALL_PROXY= "]
    {
        assert!(words.contains(part), "{part}: {words}");
    }
    // Only in the closed network. In the open one, others on this computer could use the keys.
    assert_eq!(fs::read_to_string(world.at.path().join("listens")).unwrap(), "proxy:8080");
    // The walls were tried in others before.
    let closed = calls
        .iter()
        .rfind(|words| words[..2] == ["network", "create"] && words.contains(&"--internal".into()));
    let closed = closed.unwrap().last().unwrap();
    assert!(all.contains(&format!("--network {closed}")), "{all}");
    let joins = calls.iter().filter(|words| words[..2] == ["network", "connect"]).count();
    assert_eq!(joins, 2, "only the proxy stands in two networks, once for the walls and once for the work");
}

/// Scenario: agent-container: Approved but not allowed here
/// Scenario: agent-container: No limit for the day
/// Scenario: agent-container: Another image
#[test]
fn a_harness_needs_two_words_and_a_limit() {
    let world = World::new("push('Done')");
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
    let good = fs::read_to_string(world.shop.settings()).unwrap();
    let other = IMAGE.replace('1', "3");
    fs::write(world.shop.settings(), good.replace(IMAGE, &other)).unwrap();
    let why = world.left();
    assert!(why.contains(&other), "{why}");
    fs::write(world.shop.settings(), good).unwrap();
    assert_eq!(world.run().0["answered"], 1);
}

/// Scenario: agent-container: The disk is almost full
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
    let creates = world.lines("calls").iter().filter(|words| words[0] == "create").count();
    assert_eq!(creates, 0, "a container was made");
}

/// Scenario: agent-container: The bundle wants more hosts
#[test]
fn allowing_shows_what_the_harness_wants() {
    let world = World::ready("push('Done')");
    let output = world.shop.computer.run(&["runner", "allow", HARNESS]);
    let words = super::commands::text(&output);
    for part in ["Runs agents", "stand-in", "Containerfile", "model.example"] {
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

/// Scenario: agent-container: The limit is reached
/// Scenario: agent-container: The runner starts again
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

/// Scenario: agent-container: The network is open
#[test]
fn an_open_wall_keeps_the_agent_from_starting() {
    let world = World::ready("push('Done')");
    world.docker("[\"the internet\"]");
    world.ask();
    let why = world.left();
    assert!(why.contains("the internet") && why.contains("factkeep runner check"), "{why}");
    world.docker("[]");
    assert_eq!(world.run().0["answered"], 1);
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
#[cfg(unix)]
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

/// Scenario: agent-container: Everything holds
#[test]
fn the_walls_can_be_tried() {
    let said = |output: &std::process::Output| String::from_utf8_lossy(&output.stdout).into_owned();
    let world = World::ready("push('Done')");
    let path = format!("{}:{}", world.at.path().display(), std::env::var("PATH").unwrap());
    let check = || {
        let mut command = world.shop.computer.command(&world.shop.computer.work, &["runner", "check"]);
        command.env("FACTKEEP_AGENT", "agents/mac").env("PATH", &path).output().unwrap()
    };
    let output = check();
    assert_eq!(output.status.code(), Some(0), "{}", err(&output));
    let words = said(&output);
    assert!(
        words.contains("agents/analyst") && words.contains("the internet") && words.contains("held"),
        "{words}"
    );
    world.docker("[\"the internet\"]");
    let output = check();
    assert_eq!(output.status.code(), Some(1), "{}", said(&output));
    assert!(said(&output).contains("OPEN"), "{}", said(&output));
    assert!(world.lines("seen").is_empty() && world.model.try_iter().count() == 0);
}
