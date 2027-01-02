//! `factkeep launch` with a real server, an agent and a fake Claude Code or Codex. The fake program writes its
//! environment and its words into a file of its own, so nothing of a secret is ever in the command.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Output;

use serde_json::{Value, json};
use tempfile::TempDir;

use super::commands::{Someone, err, text};
use super::spaces::Space;
use super::starting::begun;

pub const PROVIDER_KEY: &str = "invented-provider-key-of-the-model";
const OPENAI_PROVIDER_KEY: &str = "invented-openai-key";
pub const GITHUB_TOKEN: &str = "invented-github-token";
pub const SHOP_DB: &str = "invented-shop-db";
pub const SHOP_BASE_URL: &str = "shop.example";
pub const TOOL_ONLY: &str = "invented-tool-only";

/// The keys of what an agent was given, for a test to look for.
/// Only the macOS tests of `set_up` read these fields.
#[cfg_attr(
    not(target_os = "macos"),
    allow(dead_code, reason = "the one-click runner tests run on macOS only")
)]
pub struct Seeded {
    pub agent: String,
    pub route: String,
}

fn post(space: &Space, path: &str, body: &Value) -> Value {
    space.server.post(&space.key, path, body).is(200).json()
}

/// Makes a vault, a route and an agent with grants. The model is DeepSeek for an Anthropic route and OpenAI for an
/// OpenAI route. An empty agent makes the route the default model.
pub fn seed_access(space: &Space, agent: &str, door: &str) -> Seeded {
    let (recipe, key, route_name, model_name) = if door == "openai" {
        ("openai", OPENAI_PROVIDER_KEY, "Codex", "gpt-5")
    } else {
        ("deepseek", PROVIDER_KEY, "Fast", "deepseek-flash")
    };
    let entry = post(space, "/v1/do/vault.add", &json!({"kind": "model", "recipe": recipe, "value": key}));
    let provider = entry["key"].as_str().unwrap().to_owned();
    let github = post(
        space,
        "/v1/do/vault.add",
        &json!({"kind": "service", "recipe": "github", "value": GITHUB_TOKEN}),
    )["key"]
        .as_str()
        .unwrap()
        .to_owned();
    let secret = post(
        space,
        "/v1/do/vault.add",
        &json!({"kind": "secret", "name": "SHOP_DB", "value": SHOP_DB}),
    )["key"]
        .as_str()
        .unwrap()
        .to_owned();
    let value = post(
        space,
        "/v1/do/vault.add",
        &json!({"kind": "value", "name": "SHOP_BASE_URL", "value": SHOP_BASE_URL}),
    )["key"]
        .as_str()
        .unwrap()
        .to_owned();
    let tools =
        post(space, "/v1/do/vault.add", &json!({"kind": "secret", "name": "TOOL_ONLY", "value": TOOL_ONLY}))
            ["key"]
            .as_str()
            .unwrap()
            .to_owned();
    let route = post(
        space,
        "/v1/do/route.add",
        &json!({"name": route_name, "door": door, "models": [{"provider": provider, "model": model_name}]}),
    )["key"]
        .as_str()
        .unwrap()
        .to_owned();
    if agent.is_empty() {
        post(space, "/v1/do/model.default.set", &json!({"route": route}));
    } else {
        post(
            space,
            "/v1/do/agent.access.set",
            &json!({
                "agent": agent,
                "model": route,
                "grants": [
                    {"entry": github, "how": "environment"},
                    {"entry": secret, "how": "environment"},
                    {"entry": value, "how": "environment"},
                    {"entry": tools, "how": "tools"},
                ],
                "hosts": [],
            }),
        );
    }
    Seeded { agent: agent.to_owned(), route }
}

fn all_values(env: &BTreeMap<String, String>) -> String {
    env.values().cloned().collect::<Vec<_>>().join("\n")
}

/// A space with an admin whose model and access are set, a computer logged in to it and fake programs that record what
/// they get.
pub struct World {
    pub space: Space,
    pub someone: Someone,
    pub tools: TempDir,
    pub address: String,
}

impl World {
    pub fn new(program: &str) -> Self {
        let (space, someone) = begun();
        let door = if program == "codex" { "openai" } else { "anthropic" };
        let _ = seed_access(&space, "agents/admin", door);
        let tools = tempfile::tempdir().unwrap();
        let bin = tools.path().join("bin");
        fs::create_dir(&bin).unwrap();
        let record = tools.path().join("seen");
        for name in ["claude", "codex"] {
            let script = format!(
                "#!/bin/sh\nif [ $# -gt 0 ]; then printf '%s\\n' \"$@\" > \"{0}.argv\"; else : > \"{0}.argv\"; fi\nenv > \"{0}.env\"\n",
                record.display()
            );
            let file = bin.join(name);
            fs::write(&file, script).unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
        let record_text = record.to_str().unwrap().to_owned();
        let someone = someone.with("PATH", &path).with("RECORD", &record_text);
        let address = format!("http://{}{}", space.server.address, space.place);
        Self { space, someone, tools, address }
    }

    pub fn with(mut self, name: &str, value: &str) -> Self {
        self.someone = self.someone.with(name, value);
        self
    }

    pub fn run(&self, more: &[&str]) -> Output {
        let all: Vec<&str> =
            ["--store", self.address.as_str()].into_iter().chain(more.iter().copied()).collect();
        self.someone.command(&self.someone.work, &all).output().unwrap()
    }

    /// What the fake program saw: its words and its environment. Nothing if it did not start.
    fn seen(&self) -> Option<(Vec<String>, BTreeMap<String, String>)> {
        let base = self.tools.path().join("seen");
        let words = fs::read_to_string(base.with_extension("argv")).ok()?;
        let env = fs::read_to_string(base.with_extension("env")).ok()?;
        let env = env
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect();
        Some((words.lines().map(str::to_owned).collect(), env))
    }

    /// The same with no value in it.
    fn no_value_in(&self, output: &Output, values: &[&str]) {
        let said = format!("{}{}", text(output), err(output));
        for value in values {
            assert!(!said.contains(value), "`{value}` was printed: {said}");
        }
    }
}

/// Scenario: agent-profiles: A window launch env carries the agent token, not the provider key
#[test]
fn a_window_launch_gets_the_agent_token_and_the_grants() {
    let world = World::new("claude");
    // A key of the person in the shell still opens the launch; no Factkeep variable reaches the program.
    let person = world.space.key.clone();
    let world = world
        .with("ANTHROPIC_API_KEY", "invented-inherited-model-key")
        .with("ANTHROPIC_BASE_URL", "https://old.example")
        .with("DEEPSEEK_KEY", "invented-inherited-deepseek")
        .with("FACTKEEP_KEY", &person);
    let output = world.run(&["launch", "admin", "--", "claude"]);
    assert!(output.status.success(), "{}", err(&output));
    let (words, env) = world.seen().expect("the program did not start");
    assert!(words.is_empty(), "the program got words of ours: {words:?}");
    let base = env.get("ANTHROPIC_BASE_URL").expect("no base url");
    assert!(base.starts_with(&format!("http://{}", world.space.server.address)), "{base}");
    assert!(base.ends_with("/router/anthropic"), "{base}");
    let token = env.get("ANTHROPIC_AUTH_TOKEN").expect("no agent token");
    assert!(token.starts_with("fka_"), "not an agent token: {token}");
    assert_ne!(token, PROVIDER_KEY);
    assert_eq!(env.get("GITHUB_TOKEN").map(String::as_str), Some(GITHUB_TOKEN));
    assert_eq!(env.get("SHOP_DB").map(String::as_str), Some(SHOP_DB));
    assert_eq!(env.get("SHOP_BASE_URL").map(String::as_str), Some(SHOP_BASE_URL));
    assert_eq!(env.get("TOOL_ONLY"), None, "a tools-only secret reached the window agent");
    for gone in ["ANTHROPIC_API_KEY", "DEEPSEEK_KEY", "FACTKEEP_KEY"] {
        assert_eq!(env.get(gone), None, "{gone} was inherited");
    }
    assert!(!all_values(&env).contains("invented-inherited"));
    assert!(env.get("NO_PROXY").is_some_and(|value| value.contains("127.0.0.1")), "no loopback in NO_PROXY");
    let expected_path =
        format!("{}:{}", world.tools.path().join("bin").display(), std::env::var("PATH").unwrap());
    assert_eq!(env.get("PATH").map(String::as_str), Some(expected_path.as_str()));
    let all = all_values(&env);
    assert!(!all.contains(PROVIDER_KEY), "the provider key reached the program");
    assert!(!all.contains("invented-inherited-model-key"));
    world.no_value_in(&output, &[PROVIDER_KEY, "fka_"]);
    // The command carries no secret, and no profile is named in what it prints.
    assert!(!format!("{:?}", output).contains(PROVIDER_KEY));
    assert!(!format!("{}{}", text(&output), err(&output)).to_lowercase().contains("profile"));
}

/// Scenario: agent-profiles: A preview has no values
/// Scenario: agent-profiles: The launch warning says the wall is not there
#[test]
fn a_preview_has_names_the_command_and_the_warning_and_no_values() {
    let world = World::new("claude");
    let output = world.run(&["launch", "--show", "--json", "admin", "--", "claude"]);
    assert!(output.status.success(), "{}", err(&output));
    let shown = text(&output);
    let preview: Value = serde_json::from_str(&shown).expect("no preview JSON");
    assert_eq!(preview["agent"], "agents/admin");
    assert_eq!(preview["name"], "admin");
    assert_eq!(preview["program"], "claude");
    assert_eq!(preview["command"], "factkeep launch admin -- claude");
    let names: Vec<&str> =
        preview["env"].as_array().unwrap().iter().filter_map(|one| one["name"].as_str()).collect();
    for name in ["ANTHROPIC_BASE_URL", "ANTHROPIC_AUTH_TOKEN", "GITHUB_TOKEN", "SHOP_DB", "SHOP_BASE_URL"] {
        assert!(names.contains(&name), "no {name}: {names:?}");
    }
    let why = preview["why"].as_str().unwrap_or_default();
    assert!(why.contains("outside Factkeep's wall"), "{why}");
    assert!(why.contains("Provider keys stay in Factkeep"), "{why}");
    assert_eq!(preview["may_open"], false);
    for value in [PROVIDER_KEY, GITHUB_TOKEN, SHOP_DB, SHOP_BASE_URL, TOOL_ONLY, "fka_"] {
        assert!(!shown.contains(value), "`{value}` is in the preview: {shown}");
    }
    assert!(!shown.to_lowercase().contains("profile"), "a profile is named: {shown}");
    assert!(world.seen().is_none(), "--show started the program");
    // The same for a person who reads it as words.
    let output = world.run(&["launch", "--show", "admin", "--", "claude"]);
    assert!(output.status.success(), "{}", err(&output));
    let shown = text(&output);
    for part in [
        "admin",
        "agents/admin",
        "ANTHROPIC_BASE_URL",
        "ANTHROPIC_AUTH_TOKEN",
        "GITHUB_TOKEN",
        "SHOP_DB",
        "factkeep launch admin -- claude",
        "outside Factkeep's wall",
    ] {
        assert!(shown.contains(part), "no `{part}`: {shown}");
    }
    for value in [PROVIDER_KEY, GITHUB_TOKEN, SHOP_DB, SHOP_BASE_URL, TOOL_ONLY, "fka_"] {
        assert!(!shown.contains(value), "`{value}` is in the preview: {shown}");
    }
    assert!(!shown.to_lowercase().contains("profile"), "a profile is named: {shown}");
    assert!(world.seen().is_none(), "--show started the program");
}

/// Scenario: agent-profiles: A window launch env carries the agent token, not the provider key
#[test]
fn codex_gets_the_openai_door() {
    let world = World::new("codex").with("OPENAI_API_KEY", "invented-inherited-openai");
    let output = world.run(&["launch", "admin", "--", "codex"]);
    assert!(output.status.success(), "{}", err(&output));
    let (_words, env) = world.seen().expect("the program did not start");
    let base = env.get("OPENAI_BASE_URL").expect("no base url");
    assert!(base.ends_with("/router/openai/v1"), "{base}");
    let token = env.get("OPENAI_API_KEY").expect("no agent token");
    assert!(token.starts_with("fka_"), "not an agent token: {token}");
    assert_ne!(token, OPENAI_PROVIDER_KEY);
    assert_eq!(env.get("ANTHROPIC_BASE_URL"), None);
    assert_eq!(env.get("ANTHROPIC_AUTH_TOKEN"), None);
    assert_eq!(env.get("GITHUB_TOKEN").map(String::as_str), Some(GITHUB_TOKEN));
    assert!(!env.values().any(|value| value.contains(OPENAI_PROVIDER_KEY)));
}

/// Scenario: agent-profiles: Launch refuses an agent login
#[test]
fn launch_refuses_an_agent_who_runs_it_or_an_agent_key() {
    let world = World::new("claude");
    // An agent's window has these in its environment.
    let agent = world
        .someone
        .command(&world.someone.work, &["--store", &world.address, "launch", "admin", "--", "claude"])
        .env("FACTKEEP_AGENT", "agents/admin")
        .output()
        .unwrap();
    assert!(!agent.status.success(), "an agent started a window agent");
    assert!(err(&agent).contains("only a person"), "{}", err(&agent));
    assert!(world.seen().is_none(), "the program started for an agent");
    // An agent's key on the command line is refused by the server, which knows its kind.
    let made = world
        .space
        .server
        .post(&world.space.key, "/v1/login/agent", &json!({"as": "agents/admin"}))
        .is(200)
        .json();
    let agent_key = made["secret"].as_str().expect("no agent key");
    let keyed = world
        .someone
        .command(&world.someone.work, &["--store", &world.address, "launch", "admin", "--", "claude"])
        .env("FACTKEEP_KEY", agent_key)
        .output()
        .unwrap();
    assert!(!keyed.status.success(), "an agent key launched a window agent");
    assert!(err(&keyed).contains("forbidden") || err(&keyed).contains("agent"), "{}", err(&keyed));
    assert!(world.seen().is_none(), "the program started with an agent key");
}

/// Scenario: agent-profiles: Launch refuses an agent login
#[test]
fn a_program_is_claude_or_codex_and_json_needs_show() {
    let world = World::new("claude");
    for bad in ["sh", "/bin/sh", "/bin/claude-other"] {
        let output = world.run(&["launch", "admin", "--", bad]);
        assert_eq!(output.status.code(), Some(2), "{bad}");
        assert!(err(&output).contains("claude") && err(&output).contains("codex"), "{}", err(&output));
    }
    let output = world.run(&["launch", "admin", "--json", "--", "claude"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(err(&output).contains("needs `--show`"), "{}", err(&output));
    assert!(world.seen().is_none());
}

#[test]
fn a_launch_needs_a_server() {
    let (_space, someone) = begun();
    let output = someone
        .command(&someone.work, &["--store", "memory://", "launch", "admin", "--", "claude"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{}", err(&output));
    assert!(err(&output).contains("needs one") || err(&output).contains("server"), "{}", err(&output));
}
