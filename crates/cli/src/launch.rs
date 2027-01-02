//! Opens Claude Code or Codex with an agent's environment, in this terminal.
//!
//! The command carries no secret: the server resolves the agent's access with this computer's login, and the program
//! gets the router and the agent's grants only in its own environment, never in its words.

use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::Path;
use std::process::Command;

use factkeep_app::{Address, visible};
use factkeep_contract::Author;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Said;
use crate::locate;
use crate::problem::Problem;
use crate::settings;

/// What a person reads before a window agent starts. A window is outside the wall of Factkeep.
const OUTSIDE_WALL: &str = "runs outside Factkeep's wall: it can read these environment values and reach the network. \
                            Provider keys stay in Factkeep, so the router adds them to its model calls.";

/// `GET /v1/launch`: the names and the command, never a value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchPreview {
    pub agent: String,
    pub name: String,
    pub program: String,
    pub program_name: String,
    pub command: String,
    #[serde(default)]
    pub env: Vec<PreviewEnv>,
    #[serde(default)]
    pub may_open: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// One name shown in the dialog and what it is, without its value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewEnv {
    pub name: String,
    pub about: String,
}

/// One environment variable that the server gives the program.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchedEnv {
    pub name: String,
    pub value: String,
}

/// `POST /v1/ask/launch`: the full environment for the program, with its model variables and the agent's grants.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct ResolvedLaunch {
    #[serde(default)]
    env: Vec<LaunchedEnv>,
    #[serde(default)]
    warning: Option<String>,
}

fn usage(why: &str) -> Problem {
    Problem::new("usage", why)
}

/// The key of an agent, from the name that a person writes: `researcher` or `agents/researcher`.
fn agent_key_of(word: &str) -> Result<String, Problem> {
    let short = word.strip_prefix("agents/").unwrap_or(word);
    let is_first = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    let is_part = |c: char| is_first(c) || c == '-';
    if !(1..=60).contains(&short.len()) || !short.starts_with(is_first) || !short.chars().all(is_part) {
        return Err(usage(&format!(
            "`{word}` is no agent name: use its lowercase name, such as `researcher`"
        )));
    }
    Ok(format!("agents/{short}"))
}

/// Starts `claude` or `codex`, or a whole path to a file of that name. Says which program the server shall prepare, the
/// program to start and its own words.
fn program_of(words: &[String]) -> Result<(String, String, Vec<String>), Problem> {
    let first = words.first().ok_or_else(|| usage("name the program after `--`: claude or codex"))?;
    let named = |name: &str| name == "claude" || name == "codex";
    let (name, executable) = if named(first) {
        (first.clone(), first.clone())
    } else {
        let path = Path::new(first);
        let file = path.file_name().and_then(OsStr::to_str).unwrap_or_default();
        if path.is_absolute() && named(file) {
            (file.to_owned(), first.clone())
        } else {
            return Err(usage(
                "factkeep launch starts `claude` or `codex`: name one, or write the whole path of that program",
            ));
        }
    };
    Ok((name, executable, words[1..].to_vec()))
}

/// Whether an inherited variable is one that the agent's model or Factkeep replaces, and that the program must not
/// keep from the shell that started it.
fn scrubbed(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    upper.starts_with("FACTKEEP_")
        || upper.starts_with("DEEPSEEK_")
        || matches!(
            upper.as_str(),
            "ANTHROPIC_API_KEY"
                | "ANTHROPIC_AUTH_TOKEN"
                | "ANTHROPIC_BASE_URL"
                | "OPENAI_API_KEY"
                | "OPENAI_BASE_URL"
                | "OPENAI_ORG_ID"
                | "AI_AGENT"
                | "CLAUDECODE"
                | "CLAUDE_CODE_SESSION_ID"
        )
}

fn same(a: &str, b: &str) -> bool {
    if cfg!(windows) { a.eq_ignore_ascii_case(b) } else { a == b }
}

fn get(env: &[(OsString, OsString)], name: &str) -> Option<OsString> {
    env.iter()
        .find(|(known, _)| known.to_str().is_some_and(|known| same(known, name)))
        .map(|(_, value)| value.clone())
}

fn set(env: &mut Vec<(OsString, OsString)>, name: &str, value: OsString) {
    match env.iter_mut().find(|(known, _)| known.to_str().is_some_and(|known| same(known, name))) {
        Some((_, old)) => *old = value,
        None => env.push((OsString::from(name), value)),
    }
}

/// The list of `NO_PROXY` names, with loopback added so that a person's proxy does not take the local router.
fn with_loopback(current: &[OsString]) -> OsString {
    let mut parts: Vec<String> = current
        .iter()
        .filter_map(|value| value.to_str())
        .flat_map(|value| value.split(','))
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect();
    for add in ["127.0.0.1", "localhost"] {
        if !parts.iter().any(|part| part.eq_ignore_ascii_case(add)) {
            parts.push(add.to_owned());
        }
    }
    OsString::from(parts.join(","))
}

/// The environment of the program: the shell's own without the model and Factkeep variables, plus the agent's own,
/// with loopback in `NO_PROXY`.
pub fn child_env(inherited: &[(OsString, OsString)], given: &[LaunchedEnv]) -> Vec<(OsString, OsString)> {
    let mut env: Vec<(OsString, OsString)> = inherited
        .iter()
        .filter(|(name, _)| name.to_str().is_none_or(|name| !scrubbed(name)))
        .cloned()
        .collect();
    let before: Vec<OsString> =
        ["NO_PROXY", "no_proxy"].into_iter().filter_map(|name| get(&env, name)).collect();
    let no_proxy = with_loopback(&before);
    for entry in given {
        set(&mut env, &entry.name, OsString::from(&entry.value));
    }
    set(&mut env, "NO_PROXY", no_proxy.clone());
    set(&mut env, "no_proxy", no_proxy);
    env
}

fn preview_said(preview: &LaunchPreview) -> Said {
    let mut text = format!("{} for {} ({})\n", preview.program_name, preview.name, preview.agent);
    if !preview.env.is_empty() {
        text += "\nEnvironment:\n";
        for entry in &preview.env {
            text += &format!("  {}\t{}\n", entry.name, entry.about);
        }
    }
    text += &format!("\nCommand:\n  {}\n", preview.command);
    let warning = preview.why.clone().unwrap_or_else(|| format!("{} {OUTSIDE_WALL}", preview.program_name));
    text += &format!("\n{}\n", warning.trim());
    Said::new(text, serde_json::to_value(preview).unwrap_or(Value::Null))
}

/// Does what `factkeep launch` asks. `--show` reads only the preview; otherwise the program takes the place of this
/// process on a Unix computer.
pub fn launch(
    agent_word: &str,
    show: bool,
    words: &[String],
    address: &Address,
    typed: Option<&str>,
    author: &Author,
    json: bool,
) -> Result<Said, Problem> {
    if author.agent.is_some()
        || author.session.is_some()
        || locate::named_agent()?.is_some()
        || std::env::var_os("CLAUDECODE").is_some_and(|value| !value.is_empty())
    {
        return Err(Problem::new(
            "forbidden",
            "only a person opens a window with an agent: an agent cannot run `factkeep launch`",
        ));
    }
    if json && !show {
        return Err(usage("`--json` with `launch` needs `--show`: the program has an output of its own"));
    }
    let agent = agent_key_of(agent_word)?;
    let (program, executable, rest) = program_of(words)?;
    let Address::Remote(server) = address else {
        return Err(Problem::new(
            "address",
            "an agent lives on a Factkeep server: `factkeep launch` needs one, and this store is on a disk",
        ));
    };
    let instance = settings::new_instance("launch");
    let client = locate::vault_client(server, typed, &instance)?;
    if show {
        let preview: LaunchPreview =
            client.get(&format!("/v1/launch?agent={agent}&program={program}")).map_err(Problem::from)?;
        return Ok(preview_said(&preview));
    }
    let resolved: ResolvedLaunch = client
        .ask("/v1/ask/launch", &serde_json::json!({"agent": agent, "program": program}))
        .map_err(Problem::from)?;
    let name = if program == "codex" { "Codex" } else { "Claude Code" };
    let warning = resolved.warning.clone().unwrap_or_else(|| format!("{name} {OUTSIDE_WALL}"));
    {
        let mut out = std::io::stderr().lock();
        let _ = writeln!(out, "{}", visible(warning.trim()));
        let _ = out.flush();
    }
    let inherited: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let env = child_env(&inherited, &resolved.env);
    let mut command = Command::new(&executable);
    command.args(&rest).env_clear();
    for (name, value) in env {
        command.env(name, value);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let error = command.exec();
        Err(Problem::new("io", format!("`{executable}` cannot be started: {error}")))
    }
    #[cfg(not(unix))]
    {
        let status = command
            .status()
            .map_err(|error| Problem::new("io", format!("`{executable}` cannot be started: {error}")))?;
        std::process::exit(status.code().unwrap_or(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(name: &str, value: &str) -> (OsString, OsString) {
        (OsString::from(name), OsString::from(value))
    }

    fn value_of(env: &[(OsString, OsString)], name: &str) -> Option<String> {
        // On Windows an environment name is not case-sensitive, as `get` and `set` already know.
        get(env, name).and_then(|value| value.to_str().map(str::to_owned))
    }

    #[test]
    fn inherited_model_and_factkeep_variables_are_removed_and_the_agent_wins() {
        let inherited = vec![
            pair("PATH", "/bin"),
            pair("HOME", "/invented"),
            pair("ANTHROPIC_API_KEY", "invented-old"),
            pair("ANTHROPIC_BASE_URL", "https://old.example"),
            pair("OPENAI_API_KEY", "invented-old"),
            pair("DEEPSEEK_KEY", "invented-old"),
            pair("DEEPSEEK_BASE_URL", "https://old.example"),
            pair("FACTKEEP_KEY", "fk_invented"),
            pair("FACTKEEP_AGENT", "agents/x"),
            pair("AI_AGENT", "x"),
            pair("CLAUDECODE", "1"),
            pair("CLAUDE_CODE_SESSION_ID", "s1"),
            pair("SHOP_DB", "from-shell"),
            pair("KEEP_ME", "yes"),
        ];
        let given = vec![
            LaunchedEnv {
                name: "ANTHROPIC_BASE_URL".into(),
                value: "http://127.0.0.1:4720/router/anthropic".into(),
            },
            LaunchedEnv { name: "ANTHROPIC_AUTH_TOKEN".into(), value: "fka_token".into() },
            LaunchedEnv { name: "SHOP_DB".into(), value: "from-agent".into() },
        ];
        let env = child_env(&inherited, &given);
        for gone in [
            "ANTHROPIC_API_KEY",
            "OPENAI_API_KEY",
            "DEEPSEEK_KEY",
            "DEEPSEEK_BASE_URL",
            "FACTKEEP_KEY",
            "FACTKEEP_AGENT",
            "AI_AGENT",
            "CLAUDECODE",
            "CLAUDE_CODE_SESSION_ID",
        ] {
            assert_eq!(value_of(&env, gone), None, "{gone} was kept");
        }
        assert_eq!(
            value_of(&env, "ANTHROPIC_BASE_URL").as_deref(),
            Some("http://127.0.0.1:4720/router/anthropic")
        );
        assert_eq!(value_of(&env, "ANTHROPIC_AUTH_TOKEN").as_deref(), Some("fka_token"));
        assert_eq!(value_of(&env, "SHOP_DB").as_deref(), Some("from-agent"));
        assert_eq!(value_of(&env, "KEEP_ME").as_deref(), Some("yes"));
        assert_eq!(value_of(&env, "PATH").as_deref(), Some("/bin"));
        assert_eq!(value_of(&env, "NO_PROXY").as_deref(), Some("127.0.0.1,localhost"));
        assert_eq!(value_of(&env, "no_proxy").as_deref(), Some("127.0.0.1,localhost"));
    }

    #[test]
    fn an_existing_no_proxy_keeps_its_names_and_gains_loopback() {
        // On Windows a computer keeps one variable for both spellings; elsewhere a shell may hold both.
        let inherited = if cfg!(windows) {
            vec![pair("NO_PROXY", "corp.example,localhost")]
        } else {
            vec![pair("NO_PROXY", "corp.example,localhost"), pair("no_proxy", "other.example")]
        };
        let env = child_env(&inherited, &[]);
        let names = value_of(&env, "NO_PROXY").unwrap();
        let mut wanted = vec!["corp.example", "localhost", "127.0.0.1"];
        if !cfg!(windows) {
            wanted.push("other.example");
        }
        for part in wanted {
            assert!(names.split(',').any(|one| one == part), "{part}: {names}");
        }
        // One spelling is enough on Windows; on a Unix computer both names carry the same list.
        assert_eq!(value_of(&env, "no_proxy").as_deref(), Some(names.as_str()));
    }

    #[test]
    fn the_program_is_claude_or_codex_or_the_whole_path_of_one() {
        let words = |list: &[&str]| list.iter().map(|one| (*one).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            program_of(&words(&["claude", "-p", "Hello"])).unwrap(),
            ("claude".into(), "claude".into(), vec!["-p".into(), "Hello".into()])
        );
        let codex = if cfg!(windows) { r"C:\invented\bin\codex" } else { "/opt/invented/bin/codex" };
        let (program, executable, rest) = program_of(&words(&[codex, "run"])).unwrap();
        assert_eq!((program.as_str(), executable.as_str(), rest), ("codex", codex, vec!["run".into()]));
        for bad in ["sh", "/bin/sh", "/bin/claude-other", ""] {
            assert!(program_of(&words(&[bad])).is_err(), "{bad}");
        }
        assert!(program_of(&words(&[])).is_err());
    }

    #[test]
    fn an_agent_name_is_a_slug_and_its_key_has_the_folder() {
        assert_eq!(agent_key_of("coder").unwrap(), "agents/coder");
        assert_eq!(agent_key_of("agents/coder").unwrap(), "agents/coder");
        assert_eq!(agent_key_of("coder-2").unwrap(), "agents/coder-2");
        for bad in ["", "Coder", "co der", "-coder", "coder_", "agents/"] {
            assert!(agent_key_of(bad).is_err(), "{bad}");
        }
    }

    /// Scenario: agent-profiles: A preview has no values
    /// Scenario: agent-profiles: The launch warning says the wall is not there
    #[test]
    fn the_preview_text_has_names_and_no_values() {
        let preview = LaunchPreview {
            agent: "agents/researcher".into(),
            name: "researcher".into(),
            program: "claude".into(),
            program_name: "Claude Code".into(),
            command: "factkeep launch researcher -- claude".into(),
            env: vec![
                PreviewEnv { name: "ANTHROPIC_BASE_URL".into(), about: "The Factkeep router for this agent".into() },
                PreviewEnv { name: "ANTHROPIC_AUTH_TOKEN".into(), about: "A key for this agent, not a provider key".into() },
                PreviewEnv { name: "GITHUB_TOKEN".into(), about: "GitHub service token".into() },
            ],
            may_open: false,
            why: Some(
                "The command is to be run on this Mac. A window agent runs outside Factkeep's wall and can read \
                 everything in its environment. Provider keys stay in Factkeep; only this agent's grants and an \
                 agent key go to the program."
                    .into(),
            ),
        };
        let said = preview_said(&preview);
        for part in [
            "Claude Code",
            "researcher",
            "agents/researcher",
            "ANTHROPIC_BASE_URL",
            "ANTHROPIC_AUTH_TOKEN",
            "GITHUB_TOKEN",
            "factkeep launch researcher -- claude",
            "outside Factkeep's wall",
            "Provider keys stay in Factkeep",
        ] {
            assert!(said.text.contains(part), "{part}: {}", said.text);
        }
        assert!(!said.text.contains("fka_") && !said.text.contains("invented"));
        assert!(!said.text.to_lowercase().contains("profile"));
    }
}
