//! `factkeep runner setup` in a real terminal, with a home of its own and stand-ins for `npm`, Node.js and `launchctl`.
//! Nothing is downloaded, and nothing is given to the real macOS.

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Stdio;

use serde_json::{Value, json};
use tempfile::TempDir;

use super::bundles::PYTHON;
use super::client::{contains, everything};
use super::commands::{Someone, err, text};
use super::launch::{PROVIDER_KEY, seed_profile};
use super::spaces::Space;
use super::starting::{begun, give};

const SECRET: &str = "invented-key-of-the-model";
const ASKS: [&str; 4] = [
    "sent to DeepSeek and worked on there",
    "Download it?",
    "Your key of DeepSeek",
    "How many tokens may admin use in a day?",
];

/// Types each answer when the words before it are there, and gives back all that the terminal showed.
const TERMINAL: &str = r#"
import json, os, pty, select, sys, time
told = json.load(sys.stdin)
child, terminal = pty.fork()
if child == 0: os.execvp(told["run"][0], told["run"])
shown, seen, until = b"", 0, time.time() + 90
answers = told["answers"]
while time.time() < until:
    if answers and answers[0][0].encode() in shown[seen:]:
        seen = len(shown)
        # The terminal needs a moment to hide what is typed.
        time.sleep(0.4)
        os.write(terminal, answers.pop(0)[1].encode() + b"\n")
    if select.select([terminal], [], [], 0.2)[0]:
        try: more = os.read(terminal, 65536)
        except OSError: break
        if not more: break
        shown += more
else: os.kill(child, 9)
code = os.waitstatus_to_exitcode(os.waitpid(child, 0)[1])
json.dump({"code": code, "shown": shown.decode("utf-8", "replace").replace("\r\n", "\n"), "left": answers}, sys.stdout)
"#;

/// The computer of a person, with programs that only write down how they were called.
struct Mac {
    space: Space,
    someone: Someone,
    tools: TempDir,
}

impl Mac {
    /// `after` is what the stand-in for npm does at the end.
    fn new(after: &str) -> Self {
        let (space, someone) = begun();
        let tools = tempfile::tempdir().unwrap();
        let bin = tools.path().join("bin");
        fs::create_dir(&bin).unwrap();
        let log = tools.path().join("calls").display().to_string();
        for (name, does) in [
            ("node", "echo v24.99.0".to_owned()),
            (
                "npm",
                format!(
                    "echo \"npm $*\" >> '{log}'; env > '{log}.env'\nmkdir -p node_modules/.bin && echo x > \
                     node_modules/.bin/dsh\n{after}"
                ),
            ),
            ("launchctl", format!("echo \"launchctl $*\" >> '{log}'")),
        ] {
            let file = bin.join(name);
            fs::write(&file, format!("#!/bin/sh\n{does}\n")).unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
        Self { space, someone: someone.with("PATH", &path), tools }
    }

    fn address(&self) -> String {
        format!("http://{}{}", self.space.server.address, self.space.place)
    }

    /// Runs the setup in a terminal with these answers, and gives its code and what it showed.
    fn answers(&self, answers: &[(&str, &str)]) -> (i64, String) {
        self.answers_with(&[], answers)
    }

    /// The same with more words after the address, such as `--json`.
    fn answers_with(&self, extra: &[&str], answers: &[(&str, &str)]) -> (i64, String) {
        let program = env!("CARGO_BIN_EXE_factkeep");
        let mut run = vec![
            program.to_owned(),
            "runner".to_owned(),
            "setup".to_owned(),
            "agents/admin".to_owned(),
            self.address(),
        ];
        run.extend(extra.iter().map(|word| (*word).to_owned()));
        let told = json!({"run": run, "answers": answers});
        let mut command = self.someone.command(&self.someone.work, &[]);
        let env: Vec<_> =
            command.get_envs().map(|(name, value)| (name.to_owned(), value.map(ToOwned::to_owned))).collect();
        command = std::process::Command::new(PYTHON);
        for (name, value) in env {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        command.args(["-c", TERMINAL]).current_dir(&self.someone.work);
        let mut child =
            command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(told.to_string().as_bytes()).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{}", err(&output));
        let said: Value = serde_json::from_slice(&output.stdout).unwrap();
        let shown = said["shown"].as_str().unwrap().to_owned();
        assert_eq!(said["left"], json!([]), "not everything was asked: {shown}");
        (said["code"].as_i64().unwrap(), shown)
    }

    /// The four questions with a yes to all.
    fn whole(&self) -> (i64, String) {
        self.answers(&[(ASKS[0], "yes"), (ASKS[1], "yes"), (ASKS[2], SECRET), (ASKS[3], "")])
    }

    fn calls(&self) -> String {
        fs::read_to_string(self.tools.path().join("calls")).unwrap_or_default()
    }

    fn settings(&self) -> PathBuf {
        self.someone.settings().join("runner.toml")
    }

    fn starts(&self) -> PathBuf {
        self.someone.home.join("Library/LaunchAgents/dev.factkeep.runner.plist")
    }
}

/// Scenario: built-in-agents: The questions
/// Scenario: built-in-agents: The first setup
/// Scenario: built-in-agents: Where the key is
/// Scenario: built-in-agents: The Mac starts again
/// Scenario: agent-profiles: Setup keeps the legacy path without one
#[test]
fn four_answers_make_a_mac_ready() {
    let mac = Mac::new("");
    let (code, shown) = mac.whole();
    assert_eq!(code, 0, "{shown}");
    let mut from = 0;
    for part in [
        ASKS[0],
        ASKS[1],
        ASKS[2],
        ASKS[3],
        "Trying the walls",
        "All walls hold",
        "Say yes to admin in the app",
    ] {
        from += shown[from..].find(part).unwrap_or_else(|| panic!("no `{part}` in its place: {shown}"));
    }
    for part in ["740 MB from registry.npmjs.org", "at most 6 USD", "launchctl bootout"] {
        assert!(shown.contains(part), "no `{part}`: {shown}");
    }
    let calls = mac.calls();
    for part in [
        "npm ci --ignore-scripts",
        "--no-update-notifier",
        "--registry=https://registry.npmjs.org/",
        "launchctl bootstrap gui/",
    ] {
        assert!(calls.contains(part), "no `{part}`: {calls}");
    }
    let settings = fs::read_to_string(mac.settings()).unwrap();
    assert!(settings.contains("tokens_per_day = 5000000") && settings.contains(SECRET), "{settings}");
    assert_eq!(fs::metadata(mac.settings()).unwrap().permissions().mode() & 0o077, 0);

    // The key is in this one file, and nowhere on the server.
    assert!(!shown.contains(SECRET));
    for (file, bytes) in
        [everything(&mac.someone.home), everything(mac.space.temp.path()), everything(mac.tools.path())]
            .concat()
    {
        assert!(!contains(&bytes, SECRET) || file.ends_with("runner.toml"), "{}", file.display());
    }

    let starts = fs::read_to_string(mac.starts()).unwrap();
    for part in ["<key>RunAtLoad</key>", "<string>agents/admin</string>", &mac.address()] {
        assert!(starts.contains(part), "no `{part}`: {starts}");
    }

    // The page in the app sees that the Mac is ready, and still nobody said yes to anything.
    let path = "/v1/agent/setup?agent=agents/admin";
    let how = mac.space.server.with(&mac.space.key, "GET", path, b"").is(200).json();
    assert_eq!((&how["uses"]["tokens_per_day"], &how["runs"]), (&json!(5_000_000), &json!(false)), "{how}");
}

/// Scenario: agent-profiles: Setup asks no key with a profile
#[test]
fn three_answers_with_a_profile_ask_no_key() {
    let mac = Mac::new("");
    let seeded = seed_profile(&mac.space, "agents/admin", "anthropic");
    let (code, shown) = mac.answers_with(
        &["--json"],
        &[
            ("sent to the models of the route", "yes"),
            ("Download it?", "yes"),
            ("How many tokens may admin use in a day?", ""),
        ],
    );
    assert_eq!(code, 0, "{shown}");
    for part in [
        seeded.profile.as_str(),
        seeded.route.as_str(),
        "sent to the models of the route",
        "Trying the walls",
        "All walls hold",
    ] {
        assert!(shown.contains(part), "no `{part}`: {shown}");
    }
    assert!(!shown.contains("Your key of DeepSeek"), "the key was asked: {shown}");
    assert!(!shown.contains("fkp_"), "a profile token reached the terminal: {shown}");
    let profile_json = format!("\"profile\":\"{}\"", seeded.profile);
    let route_json = format!("\"route\":\"{}\"", seeded.route);
    assert!(shown.contains(&profile_json), "--json has no profile: {shown}");
    assert!(shown.contains(&route_json), "--json has no route: {shown}");
    assert!(shown.contains("\"ready\":true") && shown.contains("\"tokens_per_day\":5000000"));
    // The same command without --json says in words what the Mac now uses.
    let (code, shown) = mac.answers(&[
        ("sent to the models of the route", "yes"),
        ("How many tokens may admin use in a day?", ""),
    ]);
    assert_eq!(code, 0, "{shown}");
    for part in [
        seeded.profile.as_str(),
        seeded.route.as_str(),
        "works with the profile",
        "Say yes to admin in the app",
    ] {
        assert!(shown.contains(part), "no `{part}`: {shown}");
    }
    assert!(!shown.contains("Your key of DeepSeek"), "the key was asked: {shown}");
    let settings = fs::read_to_string(mac.settings()).unwrap();
    for gone in ["DEEPSEEK_KEY", "model =", "model_at", "key =", "env ="] {
        assert!(!settings.contains(gone), "`{gone}` stayed in runner.toml: {settings}");
    }
    for kept in
        ["sha256", "harness = \"plugins/dsh\"", "tokens_per_day = 5000000", "takes = \"every task for it\""]
    {
        assert!(settings.contains(kept), "`{kept}` is missing: {settings}");
    }
    assert_eq!(fs::metadata(mac.settings()).unwrap().permissions().mode() & 0o077, 0);
    // No provider key is in any file of this Mac, of the tools or of the server folder.
    for (file, bytes) in
        [everything(&mac.someone.home), everything(mac.space.temp.path()), everything(mac.tools.path())]
            .concat()
    {
        assert!(!contains(&bytes, PROVIDER_KEY), "{}", file.display());
    }
    assert!(!shown.contains(PROVIDER_KEY));
    let path = "/v1/agent/setup?agent=agents/admin";
    let how = mac.space.server.with(&mac.space.key, "GET", path, b"").is(200).json();
    assert_eq!((&how["uses"]["tokens_per_day"], &how["runs"]), (&json!(5_000_000), &json!(false)), "{how}");
}
/// Scenario: built-in-agents: The default
/// Scenario: built-in-agents: Without a yes
#[test]
fn after_the_yes_its_first_round_starts_without_a_window() {
    // The stand-in ends at once, so the round fails. That it was started is what counts here.
    let mac = Mac::new(
        "printf '#!/bin/sh\\necho started >&2\\nexit 3\\n' > node_modules/.bin/dsh; chmod +x node_modules/.bin/dsh",
    );
    assert_eq!(mac.whole().0, 0);
    let run = || {
        let mut command = mac.someone.command(&mac.someone.work, &["runner", "--once", "--json"]);
        command.env("FACTKEEP_AGENT", "agents/admin").output().unwrap()
    };
    let before: Value = serde_json::from_str(&text(&run())).unwrap();
    assert_eq!((&before["answered"], &before["failed"]), (&json!(0), &json!(0)), "{before}");
    let yes = json!({"agent": "agents/admin", "saw": 1});
    mac.space.server.post(&mac.space.key, "/v1/do/agent.begin", &yes).is(200);
    let after = run();
    let said: Value = serde_json::from_slice(&after.stdout).unwrap();
    assert_eq!(said["failed"], 1, "{said} {}", err(&after));
}

/// Scenario: built-in-agents: An agent from before
#[test]
fn a_runner_leaves_an_agent_that_works_in_a_window_alone() {
    let mac = Mac::new(
        "printf '#!/bin/sh\\necho started >&2\\nexit 3\\n' > node_modules/.bin/dsh; chmod +x node_modules/.bin/dsh",
    );
    assert_eq!(mac.whole().0, 0);
    give(&mac.space.server, &mac.space.key, "count", "agents/admin");
    let run = || {
        let mut command = mac.someone.command(&mac.someone.work, &["runner", "--once", "--json"]);
        let output = command.env("FACTKEEP_AGENT", "agents/admin").output().unwrap();
        assert!(!err(&output).contains("started"), "{}", err(&output));
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    // The runner may use the harness, and a task waits. But nobody said that this agent works by itself.
    let said = run();
    assert_eq!((&said["answered"], &said["failed"]), (&json!(0), &json!(0)), "{said}");
    let board = mac.space.server.post(&mac.space.key, "/v1/team/board", &json!({})).is(200).json();
    assert_eq!(board["counts"]["ready"], 1, "{board}");
}

/// Scenario: built-in-agents: A no
#[test]
fn a_no_changes_nothing() {
    for no in 0..2 {
        let mac = Mac::new("");
        let answers: Vec<_> = (0..=no).map(|at| (ASKS[at], if at == no { "no" } else { "yes" })).collect();
        let (_, shown) = mac.answers(&answers);
        assert!(shown.contains("Nothing was downloaded") && shown.contains("window of your own"), "{shown}");
        assert_eq!(mac.calls(), "");
        assert!(!mac.settings().exists() && !mac.starts().exists());
        assert!(!mac.someone.home.join("Library").exists());
    }
}

/// Scenario: built-in-agents: No key yet
#[test]
fn without_a_key_it_goes_on_later() {
    let mac = Mac::new("");
    let (_, shown) = mac.answers(&[(ASKS[0], "yes"), (ASKS[1], "yes"), (ASKS[2], "")]);
    assert!(
        shown.contains("Nothing was sent to DeepSeek") && shown.contains("It goes on from here"),
        "{shown}"
    );
    assert!(!mac.settings().exists() && !mac.starts().exists());
    // The harness is there, so it does not ask for it again.
    let (code, shown) = mac.answers(&[(ASKS[0], "yes"), (ASKS[2], SECRET), (ASKS[3], "2 million")]);
    assert!(code == 0 && !shown.contains(ASKS[1]) && shown.contains("2.40 USD"), "{shown}");
    assert_eq!(mac.calls().matches("npm ci").count(), 1);
    // And the third time the key is there too.
    let (code, shown) = mac.answers(&[(ASKS[0], "yes"), (ASKS[3], "")]);
    assert!(code == 0 && shown.contains("is here already"), "{shown}");
}

/// Scenario: built-in-agents: An agent runs the command
#[test]
fn an_agent_sets_up_nothing() {
    let mac = Mac::new("");
    for (name, value) in [("CLAUDE_CODE_SESSION_ID", "one"), ("FACTKEEP_AGENT", "agents/admin")] {
        let mut command = mac
            .someone
            .command(&mac.someone.work, &["runner", "setup", "agents/admin", &mac.address(), "--json"]);
        let refused = command.env(name, value).stdin(Stdio::null()).output().unwrap();
        assert!(!refused.status.success());
        let words = err(&refused);
        assert!(words.contains("only a person sets up a computer") && !words.contains(ASKS[0]), "{words}");
    }
    // Without a terminal nobody can be asked.
    let mut command =
        mac.someone.command(&mac.someone.work, &["runner", "setup", "agents/admin", &mac.address()]);
    let refused = command.stdin(Stdio::null()).output().unwrap();
    assert!(err(&refused).contains("your own terminal"), "{}", err(&refused));
    assert!(!mac.settings().exists() && mac.calls().is_empty());
}

/// Scenario: built-in-agents: Another harness than the approved one
#[test]
fn another_harness_is_thrown_away() {
    let mac = Mac::new("echo '{}' > package-lock.json");
    let (code, shown) = mac.answers(&[(ASKS[0], "yes"), (ASKS[1], "yes")]);
    assert_ne!(code, 0);
    assert!(
        shown.contains("not the version that Factkeep names") && !shown.contains("Trying the walls"),
        "{shown}"
    );
    assert!(!mac.settings().exists() && !mac.starts().exists());
    let left = fs::read_dir(mac.someone.home.join("Library/Application Support/Factkeep")).unwrap().count();
    assert_eq!(left, 0, "something of it was kept");
}
