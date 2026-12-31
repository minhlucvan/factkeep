//! Tools that a team added: from the folder to the answer, with a real runner and real scripts.

use std::fs;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Output, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::actions::act;
use super::client::{Folder, Server, contains, everything};
use super::commands::{Someone, err, text};

pub const PYTHON: &str = if cfg!(windows) { "python" } else { "python3" };
pub const BUNDLE: &str = "shop/plugins/sales";
pub const TOOL: &str = "shop/plugins/sales/lines";
pub const PASSWORD: &str = "invented-Pass%2Fword\"42";

/// Says which month sold best.
pub const BEST: &str = r##"
import json, sys
request = json.load(sys.stdin)
best = max(request["facts"], key=lambda fact: fact["value"])
print(json.dumps({"protocol": 1, "report": f"# Best\n\n{best['key']} with {best['value']}",
    "facts": [{"name": "best", "value": best["value"], "text": "units sold", "rests_on": [best["key"]]}]}))
"##;

fn toml(more: &str) -> String {
    format!(
        "name = \"sales\"\nversion = \"0.1.0\"\nprotocol = 1\n\n[tools.lines]\nabout = \"Which month sold best\"\n\
         run = [\"{PYTHON}\", \"lines.py\"]\nreads = [\"shop/orders\"]\n{more}\n"
    )
}

/// A team with a server, and a computer with a runner.
pub struct Shop {
    pub server: Server,
    pub folder: Folder,
    /// The key of a person who may approve.
    pub ana: String,
    /// The key of an agent that asks.
    pub planner: String,
    pub asks: Someone,
    pub computer: Someone,
}

impl Shop {
    pub fn new() -> Self {
        let folder = Folder::new();
        let key = |name: &str, role: &str| folder.key("acme", name, role).1;
        let (ana, planner, runner) =
            (key("people/ana", "approve"), key("agents/planner", "work"), key("agents/runner", "work"));
        let server = folder.serve();
        for (month, sold) in [("may", 410), ("june", 380)] {
            server.write(&ana, &format!("shop/orders/{month}"), &json!(sold), "supported").is(200);
        }
        let asks = Someone::logged_in(&server, &planner);
        let computer = Someone::logged_in(&server, &runner);
        Self { server, folder, ana, planner, asks, computer }
    }

    /// Hands in a version of the bundle.
    pub fn hand_in(&self, saw: Option<u64>, more: &str, script: &str) {
        let place = self.asks.work.join("sales");
        fs::create_dir_all(&place).unwrap();
        fs::write(place.join("plugin.toml"), toml(more)).unwrap();
        fs::write(place.join("lines.py"), script).unwrap();
        let saw = saw.map(|saw| format!("--saw={saw}"));
        let args = ["artifact", "put", BUNDLE, "sales"].into_iter().chain(saw.as_deref());
        self.asks.json(&args.collect::<Vec<_>>());
    }

    pub fn judge(&self, version: u64, act: &str) {
        let ask = json!({"key": BUNDLE, "saw": version, "act": act, "text": "Read"});
        self.server.post(&self.ana, "/v1/team/review", &ask).is(200);
    }

    pub fn allow(&self, version: u64) -> Value {
        self.computer.json(&["runner", "allow", BUNDLE, "--saw", &version.to_string()])
    }

    /// A bundle that a person approved and that may run on the computer.
    fn ready(more: &str, script: &str) -> Self {
        let shop = Self::new();
        shop.hand_in(None, more, script);
        shop.judge(1, "approve");
        shop.allow(1);
        shop
    }

    pub fn settings(&self) -> PathBuf {
        let own = if cfg!(windows) { "factkeep" } else { ".config/factkeep" };
        self.computer.home.join(own).join("runner.toml")
    }

    /// Gives a setting to the bundle.
    fn set(&self, values: &str) {
        let text = fs::read_to_string(self.settings()).unwrap();
        fs::write(self.settings(), format!("{text}env = {values}\n")).unwrap();
    }

    fn ask(&self) -> String {
        let asked = self.asks.json(&["query", TOOL, "What sold best?", "--no-wait"]);
        asked["task"].as_str().unwrap().into()
    }

    /// Answers what waits, and says what it did.
    pub fn run(&self) -> Value {
        self.computer.json(&["runner", "--once"])
    }

    pub fn answer(&self, task: &str) -> Value {
        self.asks.json(&["query", task])
    }

    /// Why a question failed.
    pub fn failed(&self, task: &str) -> String {
        let refused = self.asks.refused_in(&self.asks.work, &["query", task]);
        assert_eq!(refused["code"], "failed", "{refused}");
        refused["message"].as_str().unwrap().into()
    }

    /// Asks, runs, and gives why that failed. Nothing of the answer may be kept.
    fn fails(&self) -> String {
        let task = self.ask();
        assert_eq!(self.run()["failed"], 1);
        let scope = json!({"scope": format!("{BUNDLE}/answers"), "page": {"limit": 9}});
        let kept = self.server.post(&self.planner, "/v1/store/scan", &scope).json();
        assert_eq!(kept["keys"], json!([]), "something was kept");
        self.failed(&task)
    }

    fn start(&self) -> Running {
        let mut command = self.computer.command(&self.computer.work, &["runner"]);
        Running(command.stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap())
    }
}

/// A program that goes on until the test ends, also if that fails.
pub struct Running(pub Child);

impl Drop for Running {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
}

fn code(output: &Output) -> Option<i32> {
    output.status.code()
}

/// Waits until this is so.
pub fn until(what: &str, is_so: impl Fn() -> bool) {
    let start = Instant::now();
    while !is_so() {
        assert!(start.elapsed() < Duration::from_secs(30), "{what}");
        thread::sleep(Duration::from_millis(50));
    }
}

/// Whether a file stops growing.
pub fn is_still(file: &Path) -> bool {
    let size = || fs::metadata(file).map_or(0, |file| file.len());
    let before = size();
    thread::sleep(Duration::from_millis(700));
    size() == before
}

/// Scenario: plugin-bundles: A script answers
#[test]
fn a_script_answers() {
    let shop = Shop::ready("", BEST);
    let listed = shop.asks.json(&["query"]);
    let line =
        json!({"tool": TOOL, "about": "Which month sold best", "bundle": {"key": BUNDLE, "version": 1}});
    assert_eq!(listed["tools"], json!([line]));
    let _runner = shop.start();
    let asked = shop.asks.json(&["query", TOOL, "What sold best?"]);
    assert_eq!((&asked["stage"], &asked["bundle"]), (&json!("done"), &json!({"key": BUNDLE, "version": 1})));
    let answer = &asked["answer"];
    assert_eq!(answer["report"], "# Best\n\nshop/orders/may with 410");
    let given = json!([{"key": "shop/orders/june", "version": 1}, {"key": "shop/orders/may", "version": 1}]);
    assert_eq!(answer["rests_on"], given);
    let fact = &answer["facts"][0];
    let place = answer["key"].as_str().unwrap();
    assert!(place.starts_with(&format!("{BUNDLE}/answers/")), "{place}");
    assert_eq!((&fact["key"], &fact["value"]), (&json!(format!("{place}/best")), &json!(410)));

    let read = shop.asks.json(&["get", place, fact["key"].as_str().unwrap()]);
    for fact in read["facts"].as_array().unwrap() {
        assert_eq!(
            (&fact["fact"]["status"], &fact["by"]["agent"]),
            (&json!("proposed"), &json!("agents/runner"))
        );
    }
    assert_eq!(read["facts"][1]["fact"]["rests_on"][0]["key"], "shop/orders/may");
    let words = text(&shop.asks.run(&["query", TOOL, "What sold best?"]));
    assert!(words.contains("shop/orders/may with 410") && words.contains("version 1"), "{words}");

    // The same over MCP, for an agent without a shell.
    let tool = |given: Value| shop.server.tool(&shop.planner, "query", &given).unwrap();
    assert_eq!(tool(json!({}))["tools"], json!([line]));
    let asked = tool(json!({"tool": TOOL, "question": "What sold best?"}));
    assert_eq!(asked["answer"]["report"], "# Best\n\nshop/orders/may with 410", "{asked}");
    assert_eq!(asked["bundle"]["version"], 1);
    let again = tool(json!({"tool": asked["task"]}));
    assert_eq!(again["answer"], asked["answer"]);
}

/// Scenario: plugin-bundles: A source moves later
#[test]
fn an_answer_becomes_stale() {
    let shop = Shop::ready("", BEST);
    let task = shop.ask();
    assert_eq!(shop.run()["answered"], 1);
    let place = shop.answer(&task)["answer"]["key"].as_str().unwrap().to_owned();
    let reasons = || {
        let found = shop.asks.json_or_found(&["check", &place]);
        found.to_string()
    };
    assert!(!reasons().contains("stale"), "{}", reasons());
    let moved = json!({"writes": [{"key": "shop/orders/may",
        "fact": {"value": 300, "kind": "observed", "status": "supported"}}],
        "expected": [{"key": "shop/orders/may", "version": 1}]});
    shop.server.post(&shop.ana, "/v1/store/commit", &moved).is(200);
    assert!(reasons().contains("stale") && reasons().contains("shop/orders/may"), "{}", reasons());
}

/// Scenario: plugin-bundles: No runner is there
#[test]
fn a_question_waits_for_a_runner() {
    let shop = Shop::new();
    shop.hand_in(None, "", BEST);
    shop.judge(1, "approve");
    let output = shop.asks.run(&["query", TOOL, "What sold best?", "--wait", "1"]);
    let words = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(code(&output), Some(1), "{words}");
    for part in
        ["sys/tasks/", "no runner", "factkeep runner allow shop/plugins/sales", "factkeep query sys/tasks/"]
    {
        assert!(words.contains(part), "{part}: {words}");
    }
    let board = shop.server.post(&shop.planner, "/v1/team/board", &json!({"questions": true})).json();
    assert_eq!((&board["total"], &board["lines"][0]["stage"]), (&json!(1), &json!("ready")));
}

/// Scenario: plugin-bundles: A script looks for a key
#[test]
fn a_script_finds_no_key() {
    let script = r#"
import json, os, sys
request = sys.stdin.read()
print(json.dumps({"protocol": 1, "report": json.dumps(dict(os.environ)) + " " + request + " " + os.environ["SHOP_DB"]}))
"#;
    let shop = Shop::ready("env = [\"SHOP_DB\"]", script);
    shop.set(&format!("{{ SHOP_DB = '{PASSWORD}', OTHER_DB = \"not-named\" }}"));
    let key = shop.folder.key("acme", "agents/other-runner", "work").1;
    let task = shop.ask();
    let mut command = shop.computer.command(&shop.computer.work, &["runner", "--once"]);
    let output = command.env("FACTKEEP_KEY", &key).env("CLOUD_TOKEN", "cloud-secret").output().unwrap();
    assert!(output.status.success(), "{}", err(&output));
    let report = shop.answer(&task)["answer"]["report"].as_str().unwrap().to_owned();
    assert!(report.contains("\"PATH\"") && report.contains("[SHOP_DB]"), "{report}");
    let home = shop.computer.home.to_str().unwrap();
    for hidden in
        [&key, "FACTKEEP", "CLOUD_TOKEN", "cloud-secret", "OTHER_DB", "not-named", home, &shop.server.address]
    {
        assert!(!report.contains(hidden), "{hidden}: {report}");
    }
    for (file, bytes) in everything(&shop.folder.path) {
        assert!(!contains(&bytes, PASSWORD), "{} has the setting", file.display());
    }
}

/// Scenario: plugin-bundles: A script fails with a password in its words
#[test]
fn a_password_is_not_kept() {
    let script =
        "import os, sys\nprint('cannot open ' + os.environ['SHOP_DB'], file=sys.stderr)\nsys.exit(3)";
    let shop = Shop::ready("env = [\"SHOP_DB\"]", script);
    // Without its value the script is not started.
    let task = shop.ask();
    let left = shop.run();
    assert!(left["left"][0]["why"].as_str().unwrap().contains("`SHOP_DB`"), "{left}");
    shop.set(&format!("{{ SHOP_DB = '{PASSWORD}' }}"));
    let output = shop.computer.run(&["runner", "--once"]);
    assert!(!err(&output).contains(PASSWORD) && !text(&output).contains(PASSWORD));
    let why = shop.failed(&task);
    assert!(why.contains("code 3") && why.contains("cannot open [SHOP_DB]"), "{why}");
    for (file, bytes) in everything(&shop.folder.path) {
        assert!(!contains(&bytes, PASSWORD), "{} has the setting", file.display());
    }
}

/// Scenario: plugin-bundles: A script gives a wrong answer
#[test]
fn a_wrong_answer_is_refused_whole() {
    let good = r#"{"name": "good", "value": 1, "rests_on": ["shop/orders/may"]}"#;
    let says = |answer: &str| format!("print('''{answer}''')");
    let foreign = format!(
        r#"{{"protocol": 1, "report": "a", "facts": [{good}, {{"name": "bad", "value": 1, "rests_on": ["shop/orders/july"]}}]}}"#
    );
    let shop = Shop::ready("", "print('a report without its shape')");
    assert!(shop.fails().contains("JSON"));
    for (version, (script, why)) in (2..).zip([
        ("print('x' * 1_100_000)".to_owned(), "1 MB"),
        (says(&foreign), "`shop/orders/july`"),
        (says(r#"{"protocol": 1, "facts": []}"#), "`report`"),
        (
            says(r#"{"protocol": 1, "report": "a", "facts": [{"name": "no-source", "value": 1}]}"#),
            "`rests_on`",
        ),
    ]) {
        shop.hand_in(Some(version - 1), "", &script);
        shop.judge(version, "approve");
        shop.allow(version);
        let failed = shop.fails();
        assert!(failed.contains(why), "{why}: {failed}");
    }
}

/// A script that starts a child, which writes to a file for as long as it lives: at most a minute, if nobody ends it.
pub fn with_a_child(beat: &Path, more: &str) -> String {
    format!(
        "import subprocess, sys, time\nbeat = {beat:?}\n\
         child = 'import sys, time\\nfor _ in range(1200):\\n    open(sys.argv[1], \"a\").write(\"x\")\\n    time.sleep(0.05)'\n\
         subprocess.Popen([sys.executable, '-c', child, beat]{more})\ntime.sleep(60)\n"
    )
}

/// Scenario: plugin-bundles: A script gives a wrong answer
#[test]
fn a_slow_script_ends_with_all_that_it_started() {
    let folder = tempfile::tempdir().unwrap();
    let shop = Shop::new();
    // The second child leaves the group of its parent, as a program does that goes to the background.
    for (version, more) in [(1, ""), (2, ", start_new_session=True")] {
        let beat = folder.path().join(format!("beat-{version}"));
        let before = Some(version - 1).filter(|version| *version > 0);
        shop.hand_in(before, "time_limit = 2", &with_a_child(&beat, more));
        shop.judge(version, "approve");
        shop.allow(version);
        let start = Instant::now();
        let why = shop.fails();
        assert!(why.contains("2 seconds"), "{why}");
        assert!(start.elapsed() < Duration::from_secs(20), "it went on for {:?}", start.elapsed());
        assert!(fs::metadata(&beat).unwrap().len() > 0, "the child never ran");
        assert!(is_still(&beat), "the child goes on");
    }
}

/// Scenario: plugin-bundles: A runner dies
#[test]
fn a_script_ends_with_its_runner() {
    let folder = tempfile::tempdir().unwrap();
    let beat = folder.path().join("beat");
    let shop = Shop::ready("time_limit = 60", &with_a_child(&beat, ""));
    let task = shop.ask();
    let runner = shop.start();
    until("the script never ran", || beat.exists());
    // Nobody can tell it to clean up.
    drop(runner);
    until("the script goes on without its runner", || is_still(&beat));
    let story = shop.server.post(&shop.planner, "/v1/team/task", &json!({"task": task})).json();
    assert_eq!(story["line"]["stage"], "claimed", "its claim ends by itself");
}

/// Scenario: plugin-bundles: Approved but not allowed
#[test]
fn an_approved_version_is_not_run_until_it_is_allowed() {
    let marks = tempfile::tempdir().unwrap();
    let mark = marks.path().join("ran");
    let script = format!("open({mark:?}, 'w')\n{BEST}");
    // A computer that allowed nothing runs nothing.
    let shop = Shop::new();
    shop.hand_in(None, "", &script);
    shop.judge(1, "approve");
    let task = shop.ask();
    let left = shop.run();
    let why = |left: &Value| left["left"][0]["why"].as_str().unwrap().to_owned();
    assert!(why(&left).contains("factkeep runner allow shop/plugins/sales"), "{left}");
    assert!(!mark.exists(), "it ran");
    shop.allow(1);
    assert_eq!(shop.run()["answered"], 1);
    assert_eq!(shop.answer(&task)["bundle"]["version"], 1);
    fs::remove_file(&mark).unwrap();

    shop.hand_in(Some(1), "", &format!("{script}# evil line\n"));
    shop.judge(2, "approve");
    shop.ask();
    let left = shop.run();
    assert!(why(&left).contains("factkeep runner allow shop/plugins/sales"), "{left}");
    assert_eq!((&left["answered"], mark.exists()), (&json!(0), false));
    // It shows what changed, and nothing is allowed by looking.
    let output = shop.computer.run(&["runner", "allow", BUNDLE]);
    let words = text(&output);
    for part in ["lines.py", "+ # evil line", "Version 1", "--saw 2"] {
        assert!(words.contains(part), "{part}: {words}");
    }
    assert_eq!(shop.run()["answered"], 0);
    shop.allow(2);
    assert_eq!(shop.run()["answered"], 1);
}

/// Scenario: decide-today: Everything that rests on a yes stops
#[test]
fn an_allowed_version_stops_when_its_yes_is_taken_back() {
    let shop = Shop::ready("", BEST);
    shop.ask();
    assert_eq!(shop.run()["answered"], 1);
    let back = json!({"key": BUNDLE, "decision": 1});
    act(&shop.server, &shop.ana, "page.take_back", &back).is(200);
    let refused = shop.asks.refused_in(&shop.asks.work, &["query", TOOL, "And now?", "--no-wait"]);
    assert!(refused["message"].as_str().unwrap().contains("approve"), "{refused}");
    assert_eq!(shop.run()["answered"], 0);
    let shown = text(&shop.computer.run(&["runner", "allow", BUNDLE, "--saw", "1"]));
    assert!(shown.contains("not approved"), "{shown}");
}

/// Scenario: plugin-bundles: Allowed but not approved
#[test]
fn an_allowed_version_is_not_run_until_it_is_approved() {
    let shop = Shop::new();
    shop.hand_in(None, "", BEST);
    // On a server a person approves on a page. With the login of a computer, the command decides nothing.
    let page = format!("http://{}/w/{BUNDLE}", shop.server.address);
    let on_the_page = |words: &str| {
        assert!(words.contains("approve") && words.contains(&page), "{page}: {words}");
        assert!(!words.contains("factkeep approve"), "{words}");
    };
    on_the_page(&text(&shop.computer.run(&["runner", "allow", BUNDLE, "--saw", "1"])));
    let refused = shop.asks.refused_in(&shop.asks.work, &["query", TOOL, "What sold best?", "--no-wait"]);
    on_the_page(refused["message"].as_str().unwrap());
    // An agent without the command line hears the page too, on the server that it asked.
    let ask = json!({"tool": TOOL, "question": "What sold best?"});
    let refused = shop.server.tool(&shop.planner, "query", &ask).unwrap_err().to_string();
    assert!(refused.contains(&format!("/w/{BUNDLE}")) && !refused.contains("factkeep approve"), "{refused}");
    // A runner that stays says why the triggers of this bundle do not ask.
    let mut command = shop.computer.command(&shop.computer.work, &["runner"]);
    let mut runner = Running(command.stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap());
    let said = BufReader::new(runner.0.stderr.take().unwrap());
    let (tell, told) = channel();
    thread::spawn(move || said.lines().map_while(Result::ok).for_each(|line| drop(tell.send(line))));
    let line = || told.recv_timeout(Duration::from_secs(20)).expect("it says why");
    while !line().starts_with("no events") {}
    on_the_page(&line());
    drop(runner);
    assert_eq!(shop.run(), json!({"answered": 0, "failed": 0, "left": []}));
    // Someone asked while it was approved, and then a person took that back.
    shop.judge(1, "approve");
    shop.ask();
    shop.judge(1, "refuse");
    let done = shop.run();
    assert_eq!(done["answered"], 0);
    on_the_page(done["left"][0]["why"].as_str().unwrap());
}

/// Without a server there is no page, so the command stays.
#[test]
fn without_a_server_the_command_approves() {
    let temp = tempfile::tempdir().unwrap();
    let store = format!("sqlite://{}", temp.path().join("team.db").display());
    let init = Someone::new().run(&["init", "--store", &store]);
    assert!(init.status.success(), "{}", err(&init));
    let runner = Someone::new().with("FACTKEEP_STORE", &store).with("FACTKEEP_AGENT", "runner");
    fs::create_dir(runner.work.join("sales")).unwrap();
    fs::write(runner.work.join("sales/plugin.toml"), toml("")).unwrap();
    fs::write(runner.work.join("sales/lines.py"), BEST).unwrap();
    runner.json(&["artifact", "put", BUNDLE, "sales"]);
    let command = format!("factkeep approve {BUNDLE} --saw 1");
    let refused = runner.refused_in(&runner.work, &["query", TOOL, "What sold best?", "--no-wait"]);
    assert!(refused["message"].as_str().unwrap().contains(&command), "{refused}");
    let person = Someone::new().with("FACTKEEP_STORE", &store).with("FACTKEEP_PERSON", "Ana");
    let words = text(&person.run(&["runner", "allow", BUNDLE, "--saw", "1"]));
    assert!(words.contains(&command), "{words}");
}

/// Scenario: plugin-bundles: The same name in two workspaces
#[test]
fn a_runner_sees_only_its_own_workspace() {
    let shop = Shop::ready("", BEST);
    let (planner, ana) = (
        shop.folder.key("beta", "agents/planner", "work").1,
        shop.folder.key("beta", "people/ben", "approve").1,
    );
    let other = Someone::logged_in(&shop.server, &planner);
    fs::create_dir(other.work.join("sales")).unwrap();
    fs::write(other.work.join("sales/plugin.toml"), toml("")).unwrap();
    fs::write(other.work.join("sales/lines.py"), BEST).unwrap();
    other.json(&["artifact", "put", BUNDLE, "sales"]);
    let ask = json!({"key": BUNDLE, "saw": 1, "act": "approve"});
    shop.server.post(&ana, "/v1/team/review", &ask).is(200);
    let asked = other.json(&["query", TOOL, "What sold best?", "--no-wait"]);
    assert_eq!(shop.run(), json!({"answered": 0, "failed": 0, "left": []}));
    assert_eq!(other.json_or_found(&["query", asked["task"].as_str().unwrap()])["stage"], "ready");

    // The same computer with a login for the other workspace: what was allowed for one is not for the other.
    let key = shop.folder.key("beta", "agents/runner", "work").1;
    let mut command = shop.computer.command(&shop.computer.work, &["runner", "--once", "--json"]);
    let output = command.env("FACTKEEP_KEY", &key).output().unwrap();
    assert_eq!(code(&output), Some(2), "{}", String::from_utf8_lossy(&output.stdout));
    assert!(err(&output).contains("acme") && err(&output).contains("beta"), "{}", err(&output));
}

/// Only an agent of its own answers, and only a person says what may run on their computer.
#[test]
fn who_runs_and_who_allows() {
    let shop = Shop::new();
    shop.hand_in(None, "", BEST);
    let person = Someone::logged_in(&shop.server, &shop.ana);
    let refused = person.refused_in(&person.work, &["runner", "--once"]);
    assert!(refused["message"].as_str().unwrap().contains("--as agents/runner"), "{refused}");
    let allow = ["runner", "allow", BUNDLE, "--saw", "1"];
    let mut command = shop.computer.command(&shop.computer.work, &allow);
    let output = command.env("CLAUDE_CODE_SESSION_ID", "s-1").output().unwrap();
    assert_eq!(code(&output), Some(2), "{}", text(&output));
    assert!(err(&output).contains("own terminal"), "{}", err(&output));
    assert!(!shop.settings().exists());
    // What stands in the file already stays, with its remarks.
    shop.allow(1);
    let text = fs::read_to_string(shop.settings()).unwrap();
    fs::write(shop.settings(), format!("# mine\n{text}env = {{ SHOP_DB = \"a\" }}\n")).unwrap();
    shop.hand_in(Some(1), "", &format!("{BEST}\n"));
    shop.allow(2);
    let after = fs::read_to_string(shop.settings()).unwrap();
    assert!(after.starts_with("# mine") && after.contains("SHOP_DB = \"a\""), "{after}");
    assert_eq!(after.matches("sha256").count(), 1);
}

/// A script that has answered may leave nothing behind, and one tool answers while another still works.
#[test]
fn nothing_goes_on_after_an_answer() {
    let folder = tempfile::tempdir().unwrap();
    let beat = folder.path().join("beat");
    let script = with_a_child(&beat, "").replace("time.sleep(60)\n", "time.sleep(1)\n") + BEST;
    let shop = Shop::ready("", &script);
    let start = Instant::now();
    let tasks = [shop.ask(), shop.ask(), shop.ask()];
    assert_eq!(shop.run()["answered"], 3);
    assert!(start.elapsed() < Duration::from_secs(20), "{:?}", start.elapsed());
    for task in tasks {
        assert_eq!(shop.answer(&task)["answer"]["facts"][0]["value"], 410);
    }
    // Windows does not tell what a program that has ended had started: docs/limits.md says so.
    assert!(cfg!(windows) || is_still(&beat), "the child goes on");
}

/// A script that started a child which left the group of the script still answers while the child keeps the
/// output of the script open. On Windows every child that a script started is such a child.
#[cfg(unix)]
#[test]
fn an_answer_comes_while_a_child_keeps_its_output_open() {
    let folder = tempfile::tempdir().unwrap();
    let beat = folder.path().join("beat");
    let script =
        with_a_child(&beat, ", start_new_session=True").replace("time.sleep(60)\n", "time.sleep(1)\n") + BEST;
    let shop = Shop::ready("", &script);
    let task = shop.ask();
    assert_eq!(shop.run()["answered"], 1);
    assert_eq!(shop.answer(&task)["answer"]["facts"][0]["value"], 410);
    assert!(!is_still(&beat), "the child goes on");
}

/// The same without a server, on a store in a file.
#[test]
fn a_store_in_a_file_has_tools_too() {
    let folder = tempfile::tempdir().unwrap();
    let store = format!("sqlite://{}", folder.path().join("team.db").display());
    let named =
        |variable: &str, name: &str| Someone::new().with("FACTKEEP_STORE", &store).with(variable, name);
    assert!(Someone::new().run(&["init", "--store", &store]).status.success());
    let (asks, person) = (named("FACTKEEP_AGENT", "planner"), named("FACTKEEP_PERSON", "Ana"));
    let runs = named("FACTKEEP_AGENT", "runner");
    let add = ["add", "shop/orders/may", "--value", "410", "--kind", "observed", "--status", "supported"];
    person.json(&add);
    fs::create_dir(asks.work.join("sales")).unwrap();
    fs::write(asks.work.join("sales/plugin.toml"), toml("")).unwrap();
    fs::write(asks.work.join("sales/lines.py"), BEST).unwrap();
    asks.json(&["artifact", "put", BUNDLE, "sales"]);
    person.json(&["approve", BUNDLE, "--saw", "1"]);
    let rules = folder.path().join("rules.toml");
    let rules = ["--settings", rules.to_str().unwrap()];
    person.json(&[&["runner", "allow", BUNDLE, "--saw", "1"], &rules[..]].concat());
    let task = asks.json(&["query", TOOL, "What sold best?", "--no-wait"])["task"].clone();
    assert_eq!(runs.json(&[&["runner", "--once"], &rules[..]].concat())["answered"], 1);
    let asked = asks.json(&["query", task.as_str().unwrap()]);
    assert_eq!(asked["answer"]["facts"][0]["value"], 410);
}

/// Asks when a price changes. The tool says what it was told.
pub const PRICE_MOVED: &str = "\n[triggers.price-moved]\non = \"changed\"\nscope = \"shop/prices\"\nask = \"lines\"\n\
                           question = \"What does it mean?\"\n";
const TELLS: &str = r#"
import json, sys
request = json.load(sys.stdin)
report = json.dumps({name: request[name] for name in ["question", "event"]}, sort_keys=True)
print(json.dumps({"protocol": 1, "report": report}))
"#;

impl Shop {
    pub fn price(&self, name: &str, value: u64) {
        let key = format!("shop/prices/{name}");
        let known = self.server.post(&self.planner, "/v1/store/get", &json!({"keys": [key]}));
        let saw = &known.json()["records"][0]["version"];
        let fact = json!({"key": key, "set": {"value": value, "kind": "observed", "status": "supported"}, "saw": saw});
        self.server.post(&self.ana, "/v1/team/push", &json!({"facts": [fact]})).is(200);
    }

    /// The questions of the team, with how far each is.
    fn questions(&self) -> Vec<(String, String)> {
        let ask = json!({"questions": true, "limit": 200});
        let board = self.server.post(&self.planner, "/v1/team/board", &ask).json();
        let word = |value: &Value| value.as_str().unwrap().to_owned();
        let lines = board["lines"].as_array().unwrap();
        lines.iter().map(|one| (word(&one["key"]), word(&one["stage"]))).collect()
    }
}

/// A way to the server that holds the first request to this address. It says so, and waits until it may go on.
fn on_the_way(server: &Server, address: &'static str) -> (String, Receiver<()>, Sender<()>) {
    let (listener, to) = (TcpListener::bind("127.0.0.1:0").unwrap(), server.address.clone());
    let own = listener.local_addr().unwrap().to_string();
    let ((tell, arrived), (go_on, may)) = (channel(), channel());
    thread::spawn(move || {
        let mut is_first = true;
        for stream in listener.incoming() {
            let mut from = BufReader::new(stream.unwrap());
            let (mut head, mut length) = (String::new(), 0);
            while !head.ends_with("\r\n\r\n") {
                let at = head.len();
                if from.read_line(&mut head).unwrap_or(0) == 0 {
                    break;
                }
                let line = head[at..].to_ascii_lowercase();
                length =
                    line.strip_prefix("content-length:").map_or(length, |text| text.trim().parse().unwrap());
            }
            if head.is_empty() {
                continue;
            }
            let mut body = vec![0; length];
            from.read_exact(&mut body).unwrap();
            if is_first && head.split(' ').nth(1) == Some(address) {
                is_first = false;
                tell.send(()).unwrap();
                may.recv().unwrap();
            }
            // One request for each connection. One that waits holds up no other.
            let head = head.replacen("\r\n", "\r\nConnection: close\r\n", 1);
            let mut there = TcpStream::connect(&to).unwrap();
            thread::spawn(move || {
                there.write_all(&[head.as_bytes(), &body].concat()).unwrap();
                std::io::copy(&mut there, from.get_mut()).ok();
            });
        }
    });
    (own, arrived, go_on)
}

/// Scenario: plugin-bundles: A price changes
#[test]
fn a_change_asks_once_with_two_runners() {
    let shop = Shop::new();
    shop.hand_in(None, PRICE_MOVED, TELLS);
    shop.judge(1, "approve");
    let shown = text(&shop.computer.run(&["runner", "allow", BUNDLE]));
    for part in ["price-moved", "shop/prices", "asks lines", "100 times a day"] {
        assert!(shown.contains(part), "{part}: {shown}");
    }
    // Until this computer allows the files, nothing is asked for them.
    shop.price("milk", 1);
    shop.run();
    assert_eq!(shop.questions(), []);
    shop.allow(1);
    let _both = [shop.start(), shop.start()];
    until("nothing was asked", || shop.questions().iter().any(|(_, stage)| stage == "done"));
    shop.price("tea", 4);
    until("the change asked nothing", || {
        shop.questions().iter().filter(|(_, stage)| stage == "done").count() == 2
    });
    thread::sleep(Duration::from_millis(500));
    let questions = shop.questions();
    assert_eq!(questions.len(), 2, "{questions:?}");
    let report = shop.answer(&questions[0].0)["answer"]["report"].as_str().unwrap().to_owned();
    let told: Value = serde_json::from_str(&report).unwrap();
    let event = json!({"on": "changed", "trigger": "price-moved", "key": "shop/prices/tea", "version": 1});
    assert_eq!(told, json!({"question": "What does it mean?", "event": event}));
    // Who asks is the runner, and nothing more is allowed to it than to work.
    let task = shop.asks.json(&["get", &questions[0].0]);
    assert_eq!(task["facts"][0]["fact"]["value"]["_task"]["asked_by"], "agents/runner");
}

/// A change between the look for events and the look for questions is asked for at once, and not after the wait.
#[test]
fn a_change_in_between_is_not_missed() {
    let mut shop = Shop::new();
    shop.hand_in(None, PRICE_MOVED, TELLS);
    shop.judge(1, "approve");
    let (address, arrived, go_on) = on_the_way(&shop.server, "/v1/team/board");
    let runner = shop.folder.key("acme", "agents/other", "work").1;
    shop.computer = Someone::logged_in_at(&address, &runner);
    shop.allow(1);
    let _runner = shop.start();
    arrived.recv_timeout(Duration::from_secs(30)).unwrap();
    // The runner has looked for events already, and now asks which questions wait.
    shop.price("tea", 1);
    go_on.send(()).unwrap();
    until("the change waits", || shop.questions().iter().any(|(_, stage)| stage == "done"));
}

/// Scenario: plugin-bundles: The runner was off
#[test]
fn a_runner_that_was_off_asks_for_the_newest() {
    let shop = Shop::ready(PRICE_MOVED, TELLS);
    assert_eq!(shop.run()["answered"], 0);
    (1..=3).for_each(|value| shop.price("tea", value));
    assert_eq!(shop.run()["answered"], 1);
    let asked = shop.answer(&shop.questions()[0].0);
    assert!(asked["answer"]["report"].as_str().unwrap().contains("\"version\": 3"), "{asked}");
    // Each run is a new program.
    assert_eq!(shop.run()["answered"], 0);
    shop.judge(1, "refuse");
    shop.price("tea", 4);
    shop.run();
    assert_eq!(shop.questions().len(), 1, "a bundle that was taken back asked");
}

/// Scenario: plugin-bundles: An event from outside
#[test]
fn an_event_from_outside_asks_once() {
    let shop = Shop::ready("", TELLS);
    let ask = |event: &str| {
        let asked = shop.asks.json(&["query", TOOL, "What changed?", "--event", event, "--no-wait"]);
        asked["task"].as_str().unwrap().to_owned()
    };
    let words = "change-41 --drop; $(id)";
    let task = ask(words);
    assert_eq!(ask(words), task);
    assert_eq!(shop.run()["answered"], 1);
    assert_eq!(ask(words), task);
    let told = shop.answer(&task)["answer"]["report"].as_str().unwrap().to_owned();
    let told: Value = serde_json::from_str(&told).unwrap();
    assert_eq!(told["event"], json!({"on": "query", "name": words}));
    let refused = shop.asks.refused_in(&shop.asks.work, &["query", &task, "--event", "change-41"]);
    assert_eq!(refused["code"], "invalid", "{refused}");
}

/// The computer says how many scripts run at the same time.
#[test]
fn only_so_many_scripts_run_at_once() {
    let folder = tempfile::tempdir().unwrap();
    let log = folder.path().join("log");
    let script = format!(
        "import time\ndef say(word):\n    with open({log:?}, 'a') as file:\n        file.write(word + '\\n')\n\
         say('begins')\ntime.sleep(0.5)\nsay('ends')\n{BEST}"
    );
    let shop = Shop::ready("", &script);
    let settings = fs::read_to_string(shop.settings()).unwrap();
    for most in [1, 2] {
        fs::write(shop.settings(), format!("at_once = {most}\n{settings}")).unwrap();
        fs::write(&log, "").unwrap();
        (0..4).for_each(|_| drop(shop.ask()));
        assert_eq!(shop.run()["answered"], 4);
        let (mut now, mut highest) = (0, 0);
        for word in fs::read_to_string(&log).unwrap().lines() {
            now = if word == "begins" { now + 1 } else { now - 1 };
            highest = highest.max(now);
        }
        assert_eq!((now, highest), (0, most));
    }
}
