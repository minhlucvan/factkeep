//! What an agent types, from its key to its outbox. Each way of a task is gone twice: on a server, and on a store in a
//! file without one.

use std::fs;
use std::io::Write;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use tempfile::TempDir;

use super::client::{Folder, Server, factkeep};

/// Someone with a home folder of their own.
pub struct Someone {
    _temp: TempDir,
    pub home: PathBuf,
    pub work: PathBuf,
    env: Vec<(String, String)>,
}

impl Someone {
    pub fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let (home, work) = (temp.path().join("home"), temp.path().join("work"));
        fs::create_dir(&home).unwrap();
        fs::create_dir(&work).unwrap();
        Self { _temp: temp, home, work, env: Vec::new() }
    }

    /// Where this person's settings are kept: under `APPDATA` on Windows, under `HOME` elsewhere.
    pub fn settings(&self) -> PathBuf {
        self.home.join(if cfg!(windows) { "factkeep" } else { ".config/factkeep" })
    }

    pub fn with(mut self, name: &str, value: &str) -> Self {
        self.env.push((name.into(), value.into()));
        self
    }

    pub fn logged_in(server: &Server, key: &str) -> Self {
        Self::logged_in_at(&server.address, key)
    }

    pub fn logged_in_at(address: &str, key: &str) -> Self {
        let someone = Self::new();
        let output = someone.type_in(&["login", &format!("http://{address}")], key);
        assert!(output.status.success(), "{}", err(&output));
        someone
    }

    pub fn command(&self, folder: &Path, args: &[&str]) -> std::process::Command {
        let mut command = factkeep(args);
        for name in [
            "FACTKEEP_KEY",
            "FACTKEEP_INSTANCE",
            "AI_AGENT",
            "CLAUDE_CODE_SESSION_ID",
            "CLAUDECODE",
            "XDG_CONFIG_HOME",
        ] {
            command.env_remove(name);
        }
        // As in a window of Claude Code. What still waits when the tests are over, or are killed, ends with them.
        command.env("CLAUDE_PID", std::process::id().to_string());
        command.current_dir(folder).env("HOME", &self.home).env("APPDATA", &self.home);
        command.envs(self.env.iter().map(|(name, value)| (name, value)));
        command
    }

    pub fn run_in(&self, folder: &Path, args: &[&str]) -> Output {
        self.command(folder, args).output().unwrap()
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.run_in(&self.work, args)
    }

    pub fn type_in(&self, args: &[&str], words: &str) -> Output {
        let mut child = self
            .command(&self.work, args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(format!("{words}\n").as_bytes()).unwrap();
        child.wait_with_output().unwrap()
    }

    pub fn json_in(&self, folder: &Path, args: &[&str]) -> Value {
        let output = self.run_in(folder, &[args, &["--json"]].concat());
        assert!(output.status.success(), "{args:?}: {}", err(&output));
        serde_json::from_slice(&output.stdout).unwrap()
    }

    pub fn json(&self, args: &[&str]) -> Value {
        self.json_in(&self.work, args)
    }

    /// The same for a command that ends with 1 because of what it found.
    pub fn json_or_found(&self, args: &[&str]) -> Value {
        let output = self.run(&[args, &["--json"]].concat());
        assert!(output.status.code() < Some(2), "{args:?}: {}", err(&output));
        serde_json::from_slice(&output.stdout).unwrap()
    }

    /// Runs a command that must be refused, and gives its error.
    pub fn refused_in(&self, folder: &Path, args: &[&str]) -> Value {
        let output = self.run_in(folder, &[args, &["--json"]].concat());
        assert_eq!(output.status.code(), Some(2), "{args:?}: {}", String::from_utf8_lossy(&output.stdout));
        serde_json::from_slice(&output.stderr).unwrap_or_else(|_| panic!("{}", err(&output)))
    }

    pub fn write(&self, path: &str, text: &str) {
        fs::write(self.work.join(path), text).unwrap();
    }
}

pub fn err(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Two agents and a person who work together.
pub struct Team {
    pub asks: Someone,
    pub works: Someone,
    pub person: Someone,
    /// Kept so that they last as long as the team.
    _place: (Option<(Server, Folder)>, TempDir),
}

impl Team {
    fn on_a_server(&self) -> bool {
        self._place.0.is_some()
    }
}

fn on_a_server() -> Team {
    let folder = Folder::new();
    let key = |name: &str, role: &str| folder.key("acme", name, role).1;
    let (asks, works, person) =
        (key("agents/planner", "work"), key("agents/writer", "work"), key("people/ana", "approve"));
    let server = folder.serve();
    let [asks, works, decides] = [&asks, &works, &person].map(|key| Someone::logged_in(&server, key));
    // The login of a computer decides nothing, so this person gives their own key to each command.
    let person = decides.with("FACTKEEP_KEY", &person);
    Team { asks, works, person, _place: (Some((server, folder)), tempfile::tempdir().unwrap()) }
}

fn on_a_file() -> Team {
    let temp = tempfile::tempdir().unwrap();
    let store = format!("sqlite://{}", temp.path().join("team.db").display());
    let init = Someone::new().run(&["init", "--store", &store]);
    assert!(init.status.success(), "{}", err(&init));
    let named =
        |variable: &str, name: &str| Someone::new().with("FACTKEEP_STORE", &store).with(variable, name);
    Team {
        asks: named("FACTKEEP_AGENT", "planner"),
        works: named("FACTKEEP_AGENT", "agents/writer"),
        person: named("FACTKEEP_PERSON", "Ana"),
        _place: (None, temp),
    }
}

pub fn both() -> [Team; 2] {
    [on_a_server(), on_a_file()]
}

const REPORT: &str = r#"[{"name": "report", "title": "Write the report", "goal": "Say what the spend was.",
    "inputs": [{"key": "team/plan"}]}]"#;

/// Scenario: team-commands: An agent starts on a new computer
#[test]
fn a_key_is_enough() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let address = format!("http://{}", server.address);
    let someone = Someone::new();
    let output = someone.type_in(&["login", &address, "--json"], &key);
    assert!(output.status.success(), "{}", err(&output));
    let me: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!((&me["name"], &me["workspace"]), (&json!("agents/writer"), &json!("acme")));
    let said = [output.stdout, output.stderr].concat();
    assert!(!String::from_utf8_lossy(&said).contains(&key), "the key is shown");

    let inbox = someone.json(&["inbox"]);
    assert_eq!((&inbox["you"]["name"], &inbox["ready_total"]), (&json!("agents/writer"), &json!(0)));
    // The commands for facts need nothing more either.
    someone.json(&["add", "team/spend", "--value", "5", "--kind", "asserted"]);
    assert_eq!(someone.json(&["find"])["total"], 1);

    let saved = someone.settings();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let with_key: Vec<_> = fs::read_dir(&saved)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| fs::read_to_string(path).unwrap().contains(&key))
            .collect();
        assert_eq!(with_key.len(), 1);
        assert_eq!(fs::metadata(&with_key[0]).unwrap().permissions().mode() & 0o777, 0o600);
        // A file that others can read is made private again before a key goes into it.
        fs::set_permissions(&with_key[0], fs::Permissions::from_mode(0o644)).unwrap();
        assert!(someone.type_in(&["login", &address], &key).status.success());
        assert_eq!(fs::metadata(&with_key[0]).unwrap().permissions().mode() & 0o777, 0o600);
    }
    assert!(saved.is_dir());

    // A key that the server does not know is not kept.
    let output = someone.type_in(&["login", &address], "fk_wrong");
    assert_eq!(output.status.code(), Some(2));
    assert!(!err(&output).contains("fk_wrong"), "{}", err(&output));
    someone.json(&["inbox"]);

    let in_env = Someone::new().with("FACTKEEP_KEY", &key).with("FACTKEEP_STORE", &address);
    assert_eq!(in_env.json(&["inbox"])["you"]["name"], "agents/writer");
    assert!(in_env.run(&["login", &address]).status.success());
    assert!(!in_env.home.join("instance.db").exists());
}

/// Scenario: team-commands: A key as an argument
#[test]
fn a_key_on_the_command_line_is_refused() {
    let someone = Someone::new();
    for args in [
        &["login", "http://127.0.0.1:1", "fk_secret"][..],
        &["login", "http://127.0.0.1:1", "--key", "fk_secret"],
        &["login", "fk_secret"],
    ] {
        let error = someone.refused_in(&someone.work, args);
        let message = error["message"].as_str().unwrap();
        assert!(message.contains("standard input") && message.contains("FACTKEEP_KEY"), "{message}");
        assert!(message.contains("history of the shell"), "it must say why: {message}");
        assert!(!message.contains("fk_secret"), "{message}");
    }
    assert!(!someone.settings().exists());
}

/// A listener that notes whether anyone sent it a key.
fn stranger() -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    listener.set_nonblocking(true).unwrap();
    let heard = thread::spawn(move || {
        for _ in 0..60 {
            if let Ok((mut stream, _)) = listener.accept() {
                stream.set_nonblocking(false).unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
                let mut buffer = [0; 4096];
                let count = std::io::Read::read(&mut stream, &mut buffer).unwrap_or(0);
                return String::from_utf8_lossy(&buffer[..count]).into_owned();
            }
            thread::sleep(Duration::from_millis(25));
        }
        String::new()
    });
    (address, heard)
}

/// Scenario: remote-store: A project names another server
#[test]
fn a_cloned_project_gets_no_key() {
    let (address, heard) = stranger();
    let someone = Someone::new().with("FACTKEEP_KEY", "fk_mine");
    someone.write(".factkeep.toml", &format!("store = \"{address}\"\n"));
    let error = someone.refused_in(&someone.work, &["find"]);
    assert!(error["message"].as_str().unwrap().contains(&format!("factkeep login {address}")), "{error}");
    // The folder of a task may come from someone else too.
    let folder = Folder::new();
    let mine = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let works = Someone::logged_in(&server, &mine).with("FACTKEEP_KEY", &mine);
    works.write("tasks.json", r#"[{"name": "x", "title": "X", "goal": "Do it."}]"#);
    works.json(&["assign", "tasks.json"]);
    works.json(&["pull"]);
    let list = works.work.join("x/.factkeep.task.json");
    let text = fs::read_to_string(&list).unwrap();
    fs::write(&list, text.replace(&format!("http://{}", server.address), &address)).unwrap();
    for args in [&["push", "--done"][..], &["pull"], &["get", "team/x"], &["renew"]] {
        assert_eq!(works.refused_in(&works.work.join("x"), args)["code"], "no_key", "{args:?}");
    }
    assert_eq!(heard.join().unwrap(), "");
}

/// Scenario: remote-store: The server is not there
#[test]
fn a_server_that_is_not_there_is_no_empty_store() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let address = server.address.clone();
    let someone = Someone::logged_in(&server, &key);
    drop(server);
    for args in [&["find"][..], &["inbox"], &["pull"], &["outbox"]] {
        let error = someone.refused_in(&someone.work, args);
        assert!(error["message"].as_str().unwrap().contains(&address), "{args:?}: {error}");
    }
}

/// Scenario: team-commands: One task from asking to done
#[test]
fn one_task_from_asking_to_done() {
    for Team { asks, works, person, _place } in both() {
        asks.write("plan.md", "# The plan\n\nSpend less.\n");
        let put = asks.json(&["artifact", "put", "team/plan", "plan.md"]);
        assert_eq!(put["written"], json!([{"key": "team/plan", "version": 1}]));
        asks.write("tasks.json", REPORT);
        let task = asks.json(&["assign", "tasks.json"])["tasks"][0].as_str().unwrap().to_owned();

        let inbox = works.json(&["inbox"]);
        assert_eq!((&inbox["ready"][0]["key"], &inbox["ready_total"]), (&json!(task), &json!(1)));
        // A folder with something in it is refused before the claim, so nothing is held for nothing.
        fs::create_dir(works.work.join("full")).unwrap();
        works.write("full/mine.md", "Mine\n");
        assert_eq!(works.refused_in(&works.work, &["pull", "--into", "full"])["code"], "folder");
        assert_eq!(works.json(&["inbox"])["ready_total"], 1);
        let pulled = works.json(&["pull"]);
        let folder = PathBuf::from(pulled["folder"].as_str().unwrap());
        assert!(folder.ends_with("report"), "{pulled}");
        assert_eq!(pulled["held"]["task"], json!(task));
        assert_eq!(works.json(&["inbox"])["holds"][0]["key"], json!(task));
        assert_eq!(
            fs::read_to_string(folder.join("inputs/team/plan.md")).unwrap(),
            "# The plan\n\nSpend less.\n"
        );

        // Any program may work there, also one with another session.
        let mut another = Someone::new().with("FACTKEEP_SESSION", "another-session");
        another.env.extend(works.env.iter().filter(|(name, _)| name != "FACTKEEP_SESSION").cloned());
        another.home.clone_from(&works.home);
        let below = folder.join("outputs/reports");
        fs::create_dir_all(&below).unwrap();
        fs::write(below.join("weekly.md"), "# Week 1\n\nWe spent 5.\n").unwrap();
        fs::write(below.join("raw.bin"), [0, 159, 146, 150]).unwrap();
        fs::write(
            folder.join("facts.json"),
            r#"[{"key": "team/spend", "set": {"value": 5, "kind": "asserted"}}]"#,
        )
        .unwrap();
        let dry = another.json_in(&below, &["push", "--dry-run"]);
        assert_eq!(dry["new"].as_array().unwrap().len(), 2, "{dry}");
        assert_eq!(works.run(&["get", "reports/weekly"]).status.code(), Some(2), "a dry run wrote something");
        another.json_in(&below, &["renew", "--minutes", "45"]);
        let sent = another.json_in(&below, &["push", "--done", "--note", "One week is in."]);
        assert_eq!(
            (sent["written"].as_array().unwrap().len(), &sent["finished"]),
            (3, &json!(true)),
            "{sent}"
        );
        let again = another.json_in(&folder, &["push"]);
        assert_eq!(again["written"], json!([]));

        let outbox = asks.json(&["outbox"]);
        assert_eq!(
            (&outbox["asked"][0]["key"], &outbox["asked"][0]["state"]),
            (&json!(task), &json!("done"))
        );
        let made = asks.json(&["get", "reports/weekly"])["facts"][0].clone();
        assert_eq!(made["fact"]["evidence"], json!([{"source": task}]));
        assert_eq!(made["fact"]["rests_on"], json!([{"key": "team/plan", "version": 1}]));
        assert_eq!(made["fact"]["status"], "proposed");

        // The one who asked, or a person, gets it as files.
        let got = person.json(&["artifact", "get", "reports/raw"]);
        assert_eq!(fs::read(person.work.join("raw.bin")).unwrap(), [0, 159, 146, 150], "{got}");
        person.json(&["artifact", "get", "reports/weekly@1", "--into", "here.md"]);
        assert_eq!(fs::read_to_string(person.work.join("here.md")).unwrap(), "# Week 1\n\nWe spent 5.\n");
        let twice =
            person.refused_in(&person.work, &["artifact", "get", "reports/weekly", "--into", "here.md"]);
        assert_eq!(twice["code"], "folder", "{twice}");
    }
}

/// Scenario: team-commands: Tasks in a sequence and in a fan-out
#[test]
fn three_at_once_and_then_one() {
    let tasks = r#"{"tasks": [
        {"name": "a", "title": "A", "goal": "Do A."}, {"name": "b", "title": "B", "goal": "Do B."},
        {"name": "c", "title": "C", "goal": "Do C."},
        {"name": "sum", "title": "Sum", "goal": "Put them together.", "after": ["a", "b", "c"]}]}"#;
    for Team { asks, works, _place, .. } in both() {
        let output = asks.type_in(&["assign", "-", "--json"], tasks);
        assert!(output.status.success(), "{}", err(&output));
        let titles = |inbox: &Value| -> Vec<String> {
            let lines = inbox["ready"].as_array().unwrap().iter();
            lines.map(|line| line["title"].as_str().unwrap().to_owned()).collect()
        };
        assert_eq!(titles(&works.json(&["inbox"])), ["A", "B", "C"]);
        for name in ["a", "b", "c"] {
            assert!(!titles(&works.json(&["inbox"])).contains(&"Sum".into()));
            works.json(&["pull", "--into", name]);
            let folder = works.work.join(name);
            fs::write(folder.join(format!("outputs/part-{name}.md")), format!("# Part {name}\n")).unwrap();
            works.json_in(&folder, &["push", "--done"]);
        }
        assert_eq!(titles(&works.json(&["inbox"])), ["Sum"]);
        works.json(&["pull", "--into", "sum"]);
        for name in ["a", "b", "c"] {
            assert!(
                works.work.join(format!("sum/inputs/part-{name}.md")).is_file(),
                "part {name} did not come"
            );
        }
        assert_eq!(works.json(&["claim"]), json!({"claimed": null}));
        assert_eq!(works.json(&["pull"]), json!({"folder": null}));
    }
}

/// Scenario: team-commands: Waiting for work
#[test]
fn waiting_ends_when_there_is_work() {
    for Team { asks, works, _place, .. } in both() {
        assert_eq!(works.json(&["inbox", "--wait=1"])["ready_total"], 0);
        let waits = works
            .command(&works.work, &["inbox", "--wait", "--json"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        thread::sleep(Duration::from_millis(700));
        asks.write("tasks.json", r#"[{"name": "now", "title": "Now", "goal": "Do it."}]"#);
        asks.json(&["assign", "tasks.json"]);
        let output = waits.wait_with_output().unwrap();
        let inbox: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(inbox["ready"][0]["title"], "Now");
    }
}

/// Scenario: team-commands: Only a person can decide
#[test]
fn a_question_and_its_answer() {
    for Team { asks, works, person, _place } in both() {
        asks.write("tasks.json", r#"[{"name": "price", "title": "Set the price", "goal": "Set it."}]"#);
        let task = asks.json(&["assign", "tasks.json"])["tasks"][0].as_str().unwrap().to_owned();
        works.json(&["pull", "--into", "price"]);
        let folder = works.work.join("price");
        works.json_in(&folder, &["ask", "Ten or twelve?"]);
        assert_eq!(works.refused_in(&folder, &["push", "--done"])["code"], "lost");
        let line = asks.json(&["outbox"])["asked"][0].clone();
        assert_eq!(line["state"], json!({"waiting": "Ten or twelve?"}), "{line}");
        let saw = line["version"].to_string();
        assert_eq!(
            asks.refused_in(&asks.work, &["answer", &task, "Ten", "--saw", &saw])["code"],
            "forbidden"
        );
        person.json(&["answer", &task, "Ten", "--saw", &saw]);
        works.json_in(&folder, &["pull"]);
        assert!(fs::read_to_string(folder.join("TASK.md")).unwrap().contains("Ten"));
        works.json_in(&folder, &["give-up", "The price list is missing."]);

        // Without a folder, the claim is named.
        let claimed = works.json(&["claim", &task])["claimed"]["held"].clone();
        let held = format!("{}@{}", claimed["task"].as_str().unwrap(), claimed["claim"]);
        let error = works.refused_in(&works.work, &["give-up", "No list."]);
        assert!(error["message"].as_str().unwrap().contains("--claim"), "{error}");
        works.json(&["give-up", "Nobody needs it.", "--drop", "--claim", &held]);
        assert!(asks.json(&["outbox"])["asked"][0]["state"]["dropped"].is_string());
    }
}

/// Scenario: team-commands: An agent is a folder
/// Scenario: team-commands: A person approves a version
#[test]
fn an_agent_is_a_folder() {
    for Team { asks, works, person, _place } in both() {
        fs::create_dir_all(person.work.join("editor/skills")).unwrap();
        person.write("editor/AGENTS.md", "# Editor\n");
        person.write("editor/skills/cut.md", "Cut every second word.\n");
        person.json(&["artifact", "put", "agents/editor", "editor"]);
        works.write("other.md", "# Other\n");
        // Who put it there does not matter. Only a decision about this version counts.
        let error = asks.refused_in(&asks.work, &["agent", "pull", "editor"]);
        assert!(
            error["message"].as_str().unwrap().contains("factkeep approve agents/editor --saw 1"),
            "{error}"
        );
        assert_eq!(
            works.refused_in(&works.work, &["approve", "agents/editor", "--saw", "1"])["code"],
            "forbidden"
        );
        let approved = person.json(&["approve", "agents/editor", "--saw", "1"]);
        assert_eq!((&approved["key"], &approved["version"]), (&json!("agents/editor"), &json!(1)));
        let proposed = works.refused_in(&works.work, &["artifact", "put", "agents/editor", "other.md"]);
        assert_eq!(proposed["code"], "conflict");
        works.json(&["artifact", "put", "agents/editor", "other.md", "--saw", "1"]);

        // Each version can still be had, also when it is not the newest.
        works.json(&["artifact", "get", "agents/editor@1", "--into", "first"]);
        assert_eq!(fs::read_to_string(works.work.join("first/AGENTS.md")).unwrap(), "# Editor\n");
        works.json(&["artifact", "get", "agents/editor", "--into", "newest.md"]);
        assert_eq!(fs::read_to_string(works.work.join("newest.md")).unwrap(), "# Other\n");

        // Only what a person accepted starts as this agent.
        let got = asks.json(&["agent", "pull", "editor"]);
        assert_eq!((&got["version"], &got["key"]), (&json!(1), &json!("agents/editor")));
        assert_eq!(
            fs::read_to_string(asks.work.join("editor/skills/cut.md")).unwrap(),
            "Cut every second word.\n"
        );
        let again = asks.refused_in(&asks.work, &["agent", "pull", "editor"]);
        assert!(again["message"].as_str().unwrap().contains("--into"), "{again}");
        asks.write("new.md", "# New\n");
        asks.json(&["artifact", "put", "agents/new", "new.md"]);
        let error = asks.refused_in(&asks.work, &["agent", "pull", "new"]);
        assert!(error["message"].as_str().unwrap().contains("person"), "{error}");

        // A person takes the approval back, and says why.
        let silent = person.refused_in(&person.work, &["refuse", "agents/editor", " ", "--saw", "1"]);
        assert_eq!(silent["code"], "invalid", "{silent}");
        person.json(&["refuse", "agents/editor", "Too short.", "--saw", "1"]);
        let error = asks.refused_in(&asks.work, &["agent", "pull", "editor", "--into", "again"]);
        assert_eq!(error["code"], "not_found", "{error}");
    }
}

/// Scenario: agent-workspace: The disk is full
#[cfg(unix)]
#[test]
fn a_full_disk_leaves_no_half_file() {
    let Team { asks, works, _place, .. } = on_a_server();
    let large = vec![7_u8; 3 << 20];
    fs::write(asks.work.join("large.bin"), &large).unwrap();
    asks.json(&["artifact", "put", "team/plan", "large.bin"]);
    asks.write("tasks.json", REPORT);
    asks.json(&["assign", "tasks.json"]);
    // The shell limits how large a file may grow, which fails a write as a full disk does.
    let program = env!("CARGO_BIN_EXE_factkeep");
    let output = std::process::Command::new("sh")
        .args(["-c", &format!("trap '' XFSZ; ulimit -f 2048; '{program}' pull --into task --json")])
        .current_dir(&works.work)
        .env("HOME", &works.home)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("FACTKEEP_STORE")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["code"], "disk", "{error}");
    let folder = works.work.join("task");
    assert!(!folder.join("inputs/team/plan.bin").exists());
    assert_eq!(works.refused_in(&folder, &["push", "--done"])["code"], "folder");
    works.json_in(&folder, &["pull"]);
    assert_eq!(fs::read(folder.join("inputs/team/plan.bin")).unwrap(), large);
}

/// A person at a terminal reads words, and stored words cannot pass for a line of ours.
#[test]
fn what_a_person_reads() {
    let Team { asks, works, _place, .. } = on_a_file();
    let nobody = Someone::new().with("FACTKEEP_STORE", &asks.env[0].1);
    let error = nobody.refused_in(&nobody.work, &["inbox"]);
    assert!(error["message"].as_str().unwrap().contains("FACTKEEP_AGENT"), "{error}");
    asks.write("tasks.json", "[{\"name\": \"x\", \"title\": \"Red \\u202e text\", \"goal\": \"Do it.\"}]");
    assert!(asks.run(&["assign", "tasks.json"]).status.success());
    let out = |args: &[&str]| String::from_utf8(works.run(args).stdout).unwrap();
    let inbox = out(&["inbox"]);
    assert!(inbox.contains("agents/writer") && inbox.contains("1 task is ready"), "{inbox}");
    assert!(inbox.contains("Red \\u{202e} text") && inbox.contains("factkeep pull"), "{inbox}");
    let pulled = out(&["pull"]);
    assert!(pulled.contains("TASK.md"), "{pulled}");
    assert!(out(&["inbox"]).contains("You hold"));
    assert!(out(&["outbox"]).contains("You asked for nothing"));
}

const TWO: &str = r#"[{"name": "may", "title": "Report on May", "goal": "Write reports/may.md."},
    {"name": "sum", "title": "Sum up", "goal": "Compare.", "after": ["may"]}]"#;

/// Asks for two tasks, the second after the first, and pulls the first.
fn pulled(team: &Team) -> PathBuf {
    team.asks.write("tasks.json", TWO);
    team.asks.json(&["assign", "tasks.json"]);
    team.works.json(&["pull", "--into", "may"]);
    team.works.work.join("may")
}

/// Someone who decides, with their own key.
pub fn person(server: &Server, key: &str) -> Someone {
    Someone::logged_in(server, key).with("FACTKEEP_KEY", key)
}

pub fn text(output: &Output) -> String {
    assert!(output.status.success(), "{}", err(output));
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Scenario: agent-workspace: Work in the wrong place
#[test]
fn work_in_the_wrong_place_is_not_lost() {
    for team in both() {
        let folder = pulled(&team);
        let works = &team.works;
        fs::create_dir(folder.join("reports")).unwrap();
        fs::write(folder.join("reports/may.md"), "# May\n").unwrap();
        fs::write(folder.join("inputs.txt"), "Mine\n").unwrap();
        fs::create_dir_all(folder.join("scratch/deep")).unwrap();
        fs::write(folder.join("scratch/deep/notes.txt"), "Only for me\n").unwrap();
        fs::create_dir(folder.join(".tool")).unwrap();
        fs::write(folder.join(".tool/settings"), "x").unwrap();
        let dry = works.json_in(&folder, &["push", "--dry-run"]);
        assert_eq!(
            dry["not_sent"],
            json!([{"path": "inputs.txt", "instead": "outputs/inputs.txt"},
                {"path": "reports/may.md", "instead": "outputs/reports/may.md"}])
        );
        let words = text(&works.run_in(&folder, &["push", "--dry-run"]));
        assert!(words.contains("reports/may.md") && words.contains("outputs/reports/may.md"), "{words}");
        for args in [&["push"][..], &["push", "--done"], &["push", "--done", "--note", "All is there."]] {
            let error = works.refused_in(&folder, args);
            let message = error["message"].as_str().unwrap();
            assert_eq!(error["code"], "folder", "{message}");
            assert!(message.contains("`reports/may.md`") && message.contains("`outputs/reports/may.md`"));
            assert!(message.contains("scratch/") && !message.contains("notes.txt"), "{message}");
        }
        assert_eq!(works.json(&["inbox"])["holds"].as_array().unwrap().len(), 1, "it is still held");
        fs::create_dir(folder.join("outputs/reports")).unwrap();
        fs::rename(folder.join("reports/may.md"), folder.join("outputs/reports/may.md")).unwrap();
        fs::remove_file(folder.join("inputs.txt")).unwrap();
        let sent = works.json_in(&folder, &["push", "--done"]);
        assert_eq!(sent["written"], json!([{"key": "reports/may", "version": 1}]));
    }
}

/// Scenario: agent-workspace: Finished without a result
#[test]
fn no_task_ends_with_nothing_in_silence() {
    for team in both() {
        let folder = pulled(&team);
        let error = team.works.refused_in(&folder, &["push", "--done"]);
        assert!(error["message"].as_str().unwrap().contains("--note"), "{error}");
        assert_eq!(team.works.json(&["inbox"])["holds"].as_array().unwrap().len(), 1);
        // What was sent before counts.
        fs::write(folder.join("outputs/may.md"), "# May\n").unwrap();
        team.works.json_in(&folder, &["push"]);
        assert_eq!(team.works.json_in(&folder, &["push", "--done"])["finished"], true);
        team.works.json(&["pull", "--into", "sum"]);
        let folder = team.works.work.join("sum");
        let sent = team.works.json_in(&folder, &["push", "--done", "--note", "There is only one month."]);
        assert_eq!(sent["finished"], true);
    }
}

/// Scenario: agent-workspace: The examples in the task are followed
#[test]
fn the_examples_in_the_task_go_through() {
    for team in both() {
        let folder = pulled(&team);
        let task = fs::read_to_string(folder.join("TASK.md")).unwrap();
        let goal = task.split("\n## ").next().unwrap();
        assert!(goal.contains("Write reports/may.md.") && goal.contains("`outputs/`"), "{goal}");
        for file in ["facts.json", "next.json"] {
            let line = task.lines().find(|line| line.contains(file)).unwrap();
            let example = line.split('`').find(|part| part.starts_with('[')).unwrap();
            fs::write(folder.join(file), example).unwrap();
        }
        let sent = team.works.json_in(&folder, &["push", "--done"]);
        assert_eq!((sent["written"].as_array().unwrap().len(), &sent["finished"]), (1, &json!(true)));
        assert_eq!(sent["tasks"].as_array().unwrap().len(), 1, "{sent}");
        let key = sent["written"][0]["key"].as_str().unwrap();
        let fact = team.asks.json(&["get", key])["facts"][0]["fact"].clone();
        assert!(fact["evidence"][0]["source"].is_string(), "{fact}");
    }
}

/// Scenario: team-commands: A person looks into the inbox
#[test]
fn a_person_sees_what_waits() {
    for team in both() {
        let folder = pulled(&team);
        fs::write(folder.join("outputs/may.md"), "# May\n").unwrap();
        let facts = r#"[{"key": "team/may", "set": {"value": 5, "kind": "extracted", "source": "may.md"}}]"#;
        fs::write(folder.join("facts.json"), facts).unwrap();
        team.works.json_in(&folder, &["push"]);
        team.works.json_in(&folder, &["ask", "With or without tax?"]);

        let inbox = team.person.json(&["inbox"]);
        let waits = &inbox["person"];
        assert_eq!(waits["questions"][0]["state"], json!({"waiting": "With or without tax?"}), "{inbox}");
        assert_eq!(
            (&waits["questions_total"], &waits["artifacts_total"], &waits["facts_total"]),
            (&json!(1), &json!(1), &json!(1))
        );
        assert_eq!(waits["artifacts"], json!([{"key": "may", "version": 1}]));
        assert_eq!(waits["facts"], json!([{"key": "team/may", "version": 1}]));
        assert!(team.asks.json(&["inbox"])["person"].is_null(), "an agent cannot decide");

        let words = text(&team.person.run(&["inbox"]));
        assert!(words.contains("With or without tax?"), "{words}");
        let (question, task) = (words.find("factkeep answer").unwrap(), words.find("ready").unwrap());
        assert!(question < task, "what waits comes first: {words}");
        let commands: Vec<&str> = words
            .lines()
            .map(str::trim)
            .filter(|line| {
                ["factkeep answer", "factkeep approve"].iter().any(|start| line.starts_with(start))
            })
            .collect();
        assert_eq!(commands.len(), 3, "{words}");
        for command in commands {
            let args: Vec<String> = command
                .split('\'')
                .enumerate()
                .flat_map(|(at, part)| match at % 2 {
                    0 => part.split_whitespace().map(str::to_owned).collect::<Vec<_>>(),
                    _ => vec![part.to_owned()],
                })
                .collect();
            let args: Vec<&str> = args.iter().skip(1).map(|arg| &**arg).collect();
            text(&team.person.run(&args));
        }
        let after = team.person.json(&["inbox"])["person"].clone();
        for what in ["questions_total", "artifacts_total", "facts_total"] {
            assert_eq!(after[what], 0, "{after}");
        }
        // An approval is no new version, so nothing that rests on it goes stale.
        assert_eq!(team.asks.json(&["get", "may"])["facts"][0]["version"], 1);
        for key in ["may", "team/may"] {
            let output = team.asks.run(&["check", key]);
            assert_eq!(output.status.code(), Some(0), "{key}: {}", String::from_utf8_lossy(&output.stdout));
        }
        assert_eq!(team.works.json(&["inbox"])["ready_total"], 1);
    }
}

/// Scenario: team-commands: A person forgets the version
#[test]
fn a_decision_without_a_version_names_it() {
    for team in both() {
        let Team { person, .. } = &team;
        person.write("may.md", "# May\n");
        person.json(&["artifact", "put", "reports/may", "may.md"]);
        person.json(&["add", "price/may", "--value", "5", "--kind", "asserted"]);
        for (args, read, next) in [
            (
                &["approve", "reports/may"][..],
                "artifact get reports/may",
                "factkeep approve reports/may --saw 1",
            ),
            (&["refuse", "price/may", "Too low."], "get price/may", "factkeep refuse price/may WHY --saw 1"),
        ] {
            let error = person.refused_in(&person.work, args);
            let message = error["message"].as_str().unwrap();
            assert_eq!(error["code"], "invalid", "{message}");
            assert!(message.contains(&format!("factkeep {read}")) && message.contains(next), "{message}");
        }
        let error = person.refused_in(&person.work, &["approve", "reports/june"]);
        assert_eq!(error["code"], "not_found", "{error}");
        assert_eq!(person.json(&["inbox"])["person"]["artifacts_total"], 1, "nothing was decided");
    }
}

/// Scenario: review: Someone reads what was approved
/// Scenario: review: Someone reads what was refused
#[test]
fn a_decision_can_be_seen_afterwards() {
    for team in both() {
        let Team { asks, person, .. } = &team;
        person.json(&["add", "price/may", "--value", "5", "--kind", "asserted"]);
        person.json(&["refuse", "price/may", "Without tax.", "--saw", "1"]);
        let refused = "refused by people/ana: Without tax.";
        for args in [&["get", "price/may"][..], &["find", "price"], &["check", "price"], &["check"]] {
            let output = asks.run(args);
            let words = String::from_utf8_lossy(&output.stdout).to_lowercase();
            assert!(words.contains(&refused.to_lowercase()), "{args:?}: {words}");
            assert!(!words.contains("someone must"), "{args:?}: {words}");
        }
        let json = asks.json(&["get", "price/may"])["facts"][0].clone();
        assert_eq!(json["decision"]["act"], "refuse", "{json}");
        assert_eq!(json["reasons"][0]["reason"], "refused", "{json}");

        person.json(&["approve", "price/may", "--saw", "1"]);
        for args in [&["get", "price/may"][..], &["find", "--status", "proposed"]] {
            let words = text(&asks.run(args)).to_lowercase();
            assert!(
                words.contains("approved by people/ana") && !words.contains("refused"),
                "{args:?}: {words}"
            );
        }
        assert_eq!(asks.run(&["check"]).status.code(), Some(0));
    }
}

/// Scenario: team-commands: A person puts up an agent of their own
#[test]
fn a_person_writes_and_approves_at_once() {
    for team in both() {
        let Team { asks, works, person, .. } = &team;
        for desk in [works, person] {
            desk.write("editor.md", "# Editor\n");
        }
        let put = ["artifact", "put", "agents/editor", "editor.md", "--approve"];
        assert_eq!(works.refused_in(&works.work, &put)["code"], "forbidden");
        let error = asks.refused_in(&asks.work, &["artifact", "get", "agents/editor"]);
        assert_eq!(error["code"], "not_found", "refused before anything is written: {error}");

        let words = text(&person.run(&put));
        assert_eq!(words, "agents/editor  version 1  written\nagents/editor  version 1  approved\n");
        asks.json(&["agent", "pull", "editor"]);
        assert_eq!(person.json(&["inbox"])["person"]["artifacts_total"], 0);

        person.write("editor.md", "# Editor\nShort words.\n");
        let again =
            person.json(&["artifact", "put", "agents/editor", "editor.md", "--saw", "1", "--approve"]);
        assert_eq!(again["written"], json!([{"key": "agents/editor", "version": 2}]));
        assert_eq!(asks.json(&["agent", "pull", "editor", "--into", "new"])["version"], 2);
    }
}

/// Scenario: agent-tasks: A person takes an approval back
#[test]
fn an_agent_that_was_taken_back_hears_it() {
    for team in both() {
        team.asks.write("tasks.json", TWO);
        team.asks.json(&["assign", "tasks.json"]);
        team.works.write("writer.md", "# Writer\n");
        team.works.json(&["artifact", "put", "agents/writer", "writer.md"]);
        team.person.json(&["approve", "agents/writer", "--saw", "1"]);
        team.person.json(&["refuse", "agents/writer", "It invents numbers.", "--saw", "1"]);

        let error = team.works.refused_in(&team.works.work, &["pull", "--into", "may"]);
        assert_eq!(error["code"], "withdrawn", "{error}");
        assert!(!team.works.work.join("may").exists(), "no folder without a task");

        team.person.json(&["approve", "agents/writer", "--saw", "1"]);
        team.works.json(&["pull", "--into", "may"]);
        let instructions = fs::read_to_string(team.works.work.join("may/agent/writer.md"));
        assert!(instructions.is_ok_and(|text| text == "# Writer\n"));
    }
}

/// Scenario: team-commands: Another task holds the key
#[test]
fn a_locked_key_names_the_task_that_holds_it() {
    for team in both() {
        let tasks =
            r#"[{"name": "may", "title": "May", "goal": "Write reports/may.", "locks": ["reports/may"]}]"#;
        team.asks.write("tasks.json", tasks);
        team.asks.json(&["assign", "tasks.json"]);
        team.works.json(&["pull", "--into", "may"]);

        team.asks.write("may.md", "# Mine\n");
        let error = team.asks.refused_in(&team.asks.work, &["artifact", "put", "reports/may", "may.md"]);
        assert_eq!(error["code"], "locked", "{error}");
        assert!(error["message"].as_str().unwrap().contains("/may` until"), "{error}");
        assert_eq!(team.asks.refused_in(&team.asks.work, &["get", "reports/may"])["code"], "not_found");

        let folder = team.works.work.join("may");
        fs::create_dir_all(folder.join("outputs/reports")).unwrap();
        fs::write(folder.join("outputs/reports/may.md"), "# May\n").unwrap();
        team.works.json_in(&folder, &["push", "--done"]);
        let error = team.asks.refused_in(&team.asks.work, &["artifact", "put", "reports/may", "may.md"]);
        assert_eq!(error["code"], "conflict", "the lock is over, and the version counts again: {error}");
    }
}

/// Scenario: team-commands: An agent pushes after its question
#[test]
fn a_push_after_a_question_says_what_it_waits_for() {
    for team in both() {
        let folder = pulled(&team);
        team.works.json_in(&folder, &["ask", "With or without tax?"]);
        for args in [&["push"][..], &["push", "--note", "Half."], &["push", "--done"]] {
            let error = team.works.refused_in(&folder, args);
            let message = error["message"].as_str().unwrap();
            assert_eq!(error["code"], "lost", "{message}");
            assert!(
                message.contains("With or without tax?") && message.contains("factkeep pull"),
                "{message}"
            );
        }
    }
}

#[test]
fn what_waits_for_others_is_blocked() {
    for team in both() {
        pulled(&team);
        let words = text(&team.asks.run(&["outbox"]));
        let line = words.lines().find(|line| line.contains("/sum ")).unwrap();
        assert!(line.contains("blocked") && !line.contains("open"), "{words}");
    }
}

#[test]
fn a_key_and_a_path_that_are_swapped_are_named() {
    for team in both() {
        fs::create_dir(team.works.work.join("reader")).unwrap();
        team.works.write("reader/AGENTS.md", "# Reader\n");
        let error = team.works.refused_in(&team.works.work, &["artifact", "put", "reader", "agents/reader"]);
        let message = error["message"].as_str().unwrap();
        assert!(message.contains("no file or folder `agents/reader`"), "{message}");
        assert!(message.contains("factkeep artifact put agents/reader reader"), "{message}");
        assert!(!message.contains("free space"), "{message}");
        let error = team.works.refused_in(&team.works.work, &["artifact", "put", "reader", "gone.md"]);
        assert!(error["message"].as_str().unwrap().contains("key comes first"), "{error}");
    }
}

/// Scenario: agent-workspace: Work in the wrong place
#[test]
fn work_beside_the_agent_or_behind_a_dot_is_not_lost() {
    for team in both() {
        team.person.write("writer.md", "# Writer\n");
        team.person.json(&["artifact", "put", "agents/writer", "writer.md"]);
        team.person.json(&["approve", "agents/writer", "--saw", "1"]);
        let folder = pulled(&team);
        assert!(folder.join("agent").is_dir());
        fs::write(folder.join("agent/may.md"), "# May\n").unwrap();
        fs::write(folder.join("outputs/.may.md"), "# May\n").unwrap();
        let dry = team.works.json_in(&folder, &["push", "--dry-run"]);
        assert_eq!(
            dry["not_sent"],
            json!([{"path": "agent/may.md", "instead": "outputs/may.md"},
                {"path": "outputs/.may.md", "instead": "outputs/may.md"}])
        );
        assert_eq!(team.works.refused_in(&folder, &["push"])["code"], "folder");
    }
}

const SCOPED: &str = r#"[{"name": "may", "title": "May", "goal": "Write prices/may.", "scope": "prices"}]"#;

/// Every command that writes. None of them names the claim, except for the push in the folder.
///
/// Scenario: agent-tasks: An agent leaves out its claim
/// Scenario: agent-workspace: A result lies outside
#[test]
fn an_agent_stays_in_the_scope_of_its_task() {
    for team in both() {
        let works = &team.works;
        for name in ["reports/old", "prices/old"] {
            works.json(&["add", name, "--value", "1", "--kind", "observed"]);
        }
        team.person.write("rules.md", "Prices are in EUR.\n");
        let page = ["artifact", "put", "prices/how-we-work", "rules.md", "--approve"];
        team.person.json(&page);
        team.asks.write("tasks.json", SCOPED);
        team.asks.json(&["assign", "tasks.json"]);
        assert_eq!(works.json(&["inbox"])["ready"][0]["scope"], "prices");
        assert!(text(&works.run(&["inbox"])).contains("scope prices"));
        works.json(&["pull", "--into", "may"]);
        let folder = works.work.join("may");
        let rules = fs::read_to_string(folder.join("how-we-work.md")).unwrap();
        assert!(rules.contains("> Prices are in EUR.") && rules.contains("version 1, approved"), "{rules}");

        works.write("may.md", "# May\n");
        works.write(
            "batch.json",
            r#"[{"key": "prices/x", "set": {"value": 1, "kind": "observed"}},
            {"key": "reports/may", "set": {"value": 1, "kind": "observed"}}]"#,
        );
        let add = ["add", "reports/may", "--value", "1", "--kind", "observed"];
        let commands: [&[&str]; 7] = [
            &add,
            &[&add[..], &["--dry-run"]].concat(),
            &["set", "reports/old", "--saw", "1", "--value", "2"],
            &["link", "reports/old", "prices/old"],
            &["mv", "prices/old", "reports/may"],
            &["apply", "batch.json"],
            &["artifact", "put", "reports/may", "may.md"],
        ];
        for args in commands {
            // A dry run against a server never gets there, and there an agent may not move anything.
            if (args.contains(&"--dry-run") || args[0] == "mv") && team.on_a_server() {
                continue;
            }
            let error = works.refused_in(&works.work, args);
            let message = error["message"].as_str().unwrap();
            assert!(message.contains("`reports/") && message.contains("`prices`"), "{args:?}: {message}");
            assert!(message.contains("\"scope\": \"reports\""), "{args:?}: {message}");
        }
        assert_eq!(works.refused_in(&works.work, &["get", "prices/x"])["code"], "not_found");
        works.json(&["add", "prices/new", "--value", "1", "--kind", "observed"]);
        // Others are free: a person, another agent and another copy of this one.
        team.person.json(&["add", "reports/ana", "--value", "1", "--kind", "observed"]);
        team.asks.json(&["add", "reports/planner", "--value", "1", "--kind", "observed"]);

        // A new session in the folder of the task works on that task. Elsewhere it is another copy.
        for (place, is_free) in [(&folder, false), (&works.work, true)] {
            let key = if is_free { "reports/other" } else { "reports/may" };
            let page = format!("{key}-page");
            let file = works.work.join("may.md");
            for args in [
                &["add", key, "--value", "1", "--kind", "observed"][..],
                &["artifact", "put", &page, file.to_str().unwrap()],
            ] {
                let done = works.command(place, args).env("FACTKEEP_INSTANCE", "new").output().unwrap();
                assert_eq!(done.status.success(), is_free, "{args:?}: {}", err(&done));
            }
        }

        fs::create_dir_all(folder.join("outputs/reports")).unwrap();
        fs::write(folder.join("outputs/reports/may.md"), "# May\n").unwrap();
        let error = works.refused_in(&folder, &["push", "--done"]);
        assert_eq!(error["code"], "outside_scope", "{error}");
        assert!(error["message"].as_str().unwrap().contains("`reports/may`"), "{error}");
        assert_eq!(fs::read_to_string(folder.join("outputs/reports/may.md")).unwrap(), "# May\n");
        fs::create_dir_all(folder.join("outputs/prices")).unwrap();
        fs::rename(folder.join("outputs/reports/may.md"), folder.join("outputs/prices/may.md")).unwrap();
        works.json_in(&folder, &["push", "--done"]);
        works.json(&add);
    }
}

const LEARNED: &str = r#"[{"key": "prices/tips/ask-first", "title": "Ask first", "when": "Two bills differ",
    "do": "Ask which one counts", "why": "The older one was wrong", "ends_if": "There is one bill"}]"#;

/// Scenario: tips: A task demands a tip
/// Scenario: tips: An agent comes back
/// Scenario: tips: A tip was wrong
#[test]
fn an_agent_learns_for_the_next_task() {
    for team in both() {
        let ask = |name: &str| {
            let task =
                json!([{"name": name, "title": "Bill", "goal": "Pay", "scope": "prices", "needs_tip": true}]);
            team.asks.write("tasks.json", &task.to_string());
            team.asks.json(&["assign", "tasks.json"]);
            team.works.json(&["pull", "--into", name]);
            team.works.work.join(name)
        };
        let folder = ask("may");
        fs::create_dir_all(folder.join("outputs/prices")).unwrap();
        fs::write(folder.join("outputs/prices/may.md"), "# May\n").unwrap();
        let error = team.works.refused_in(&folder, &["push", "--done"]);
        assert!(error["message"].as_str().unwrap().contains("needs a tip"), "{error}");
        fs::write(folder.join("tips.json"), LEARNED).unwrap();
        assert!(text(&team.works.run_in(&folder, &["push", "--dry-run"])).contains("tips.json: 1"));
        team.works.json_in(&folder, &["push", "--done"]);

        let folder = ask("june");
        let file = fs::read_to_string(folder.join("tips.md")).unwrap();
        assert!(file.contains("prices/tips/ask-first@1") && file.contains("Two bills differ"), "{file}");
        fs::write(folder.join("tips.json"), r#"[{"used": "prices/tips/ask-first@1"}]"#).unwrap();
        fs::create_dir_all(folder.join("outputs/prices")).unwrap();
        fs::write(folder.join("outputs/prices/june.md"), "# June\n").unwrap();
        team.works.json_in(&folder, &["push", "--done"]);

        let listed = |more: &[&str]| team.person.json(&[&["tips"], more].concat())["tips"].clone();
        assert_eq!(listed(&["prices"])[0]["reach"], "shadow");
        assert_eq!(listed(&["reports"]), json!([]));
        team.person.json(&["approve", "prices/june", "--saw", "1"]);
        team.person.json(&["refuse", "prices/tips/ask-first", "Nobody knows.", "--saw", "1"]);
        let line = listed(&[])[0].clone();
        assert_eq!(
            (&line["reach"], &line["helped"], &line["judged"]),
            (&json!("retired"), &json!(1), &json!(1))
        );
        let words = text(&team.person.run(&["tips"]));
        for part in ["prices/tips/ask-first  version 1", "refused version 1", "helped 1 of 1"] {
            assert!(words.contains(part), "{part} is not in {words}");
        }
        let words = text(&team.person.run(&["inbox"]));
        assert!(words.contains("prices/june  version 1") && words.contains("ask-first@1"), "{words}");
    }
}
