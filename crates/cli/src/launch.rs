//! Opens Claude Code or Codex with the environment of a profile, in this terminal.
//!
//! The command carries no secret: the server resolves the profile with this computer's login, and the program gets the
//! router and its environment only in its own environment, never in its words.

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
    pub profile: String,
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

/// `POST /v1/ask/launch`: the full environment for the program, with its model variables and the profile's grants.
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

/// A profile key is a slug: lowercase letters, digits and `-`. The same shape as the server's.
fn profile_problem(profile: &str) -> Option<String> {
    let is_first = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    let is_part = |c: char| is_first(c) || c == '-';
    (!(1..=60).contains(&profile.len()) || !profile.starts_with(is_first) || !profile.chars().all(is_part))
        .then(|| format!("`{profile}` is no profile key: use its lowercase key, such as `coder`"))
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

/// Whether an inherited variable is one that the profile's model or Factkeep replaces, and that the program must not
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

/// The environment of the program: the shell's own without the model and Factkeep variables, plus the profile's own,
/// with loopback in `NO_PROXY`.
pub fn child_env(inherited: &[(OsString, OsString)], given: &[LaunchedEnv]) -> Vec<(OsString, OsString)> {
    let mut env: Vec<(OsString, OsString)> = inherited
        .iter()
        .filter(|(name, _)| name.to_str().is_none_or(|name| !scrubbed(name)))
        .cloned()
        .collect();
    let before: Vec<OsString> = env
        .iter()
        .filter(|(name, _)| {
            name.to_str().is_some_and(|name| same(name, "NO_PROXY") || same(name, "no_proxy"))
        })
        .map(|(_, value)| value.clone())
        .collect();
    let no_proxy = with_loopback(&before);
    for entry in given {
        set(&mut env, &entry.name, OsString::from(&entry.value));
    }
    if cfg!(windows) {
        // A Windows environment has one `NO_PROXY`, whatever the case of its name: keep one entry.
        let mut kept = false;
        env.retain(|(name, _)| {
            let is_no_proxy = name.to_str().is_some_and(|name| same(name, "NO_PROXY"));
            if !is_no_proxy {
                return true;
            }
            if kept {
                return false;
            }
            kept = true;
            true
        });
        set(&mut env, "NO_PROXY", no_proxy);
    } else {
        set(&mut env, "NO_PROXY", no_proxy.clone());
        set(&mut env, "no_proxy", no_proxy);
    }
    env
}

fn preview_said(preview: &LaunchPreview) -> Said {
    let mut text = format!("{} with {} ({})\n", preview.program_name, preview.name, preview.profile);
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
    profile: &str,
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
            "only a person opens a window with a profile: an agent cannot run `factkeep launch`",
        ));
    }
    if json && !show {
        return Err(usage("`--json` with `launch` needs `--show`: the program has an output of its own"));
    }
    if let Some(problem) = profile_problem(profile) {
        return Err(usage(&problem));
    }
    let (program, executable, rest) = program_of(words)?;
    let Address::Remote(server) = address else {
        return Err(Problem::new(
            "address",
            "a profile lives on a Factkeep server: `factkeep launch` needs one, and this store is on a disk",
        ));
    };
    let instance = settings::new_instance("launch");
    let client = locate::vault_client(server, typed, &instance)?;
    if show {
        let preview: LaunchPreview =
            client.get(&format!("/v1/launch?profile={profile}&program={program}")).map_err(Problem::from)?;
        return Ok(preview_said(&preview));
    }
    let resolved: ResolvedLaunch = client
        .ask("/v1/ask/launch", &serde_json::json!({"profile": profile, "program": program}))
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
        env.iter()
            .find(|(known, _)| known.to_str().is_some_and(|known| same(known, name)))
            .and_then(|(_, value)| value.to_str())
            .map(str::to_owned)
    }

    #[test]
    fn inherited_model_and_factkeep_variables_are_removed_and_the_profile_wins() {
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
            LaunchedEnv { name: "ANTHROPIC_AUTH_TOKEN".into(), value: "fkp_token".into() },
            LaunchedEnv { name: "SHOP_DB".into(), value: "from-profile".into() },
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
        assert_eq!(value_of(&env, "ANTHROPIC_AUTH_TOKEN").as_deref(), Some("fkp_token"));
        assert_eq!(value_of(&env, "SHOP_DB").as_deref(), Some("from-profile"));
        assert_eq!(value_of(&env, "KEEP_ME").as_deref(), Some("yes"));
        assert_eq!(value_of(&env, "PATH").as_deref(), Some("/bin"));
        assert_eq!(value_of(&env, "NO_PROXY").as_deref(), Some("127.0.0.1,localhost"));
        assert_eq!(value_of(&env, "no_proxy").as_deref(), Some("127.0.0.1,localhost"));
    }

    #[test]
    fn an_existing_no_proxy_keeps_its_names_and_gains_loopback() {
        let inherited = vec![pair("NO_PROXY", "corp.example,localhost"), pair("no_proxy", "other.example")];
        let env = child_env(&inherited, &[]);
        let names = value_of(&env, "NO_PROXY").unwrap();
        for part in ["corp.example", "other.example", "localhost", "127.0.0.1"] {
            assert!(names.split(',').any(|one| one == part), "{part}: {names}");
        }
        assert_eq!(value_of(&env, "no_proxy").as_deref(), Some(names.as_str()));
    }

    #[test]
    fn the_program_is_claude_or_codex_or_the_whole_path_of_one() {
        let words = |list: &[&str]| list.iter().map(|one| (*one).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            program_of(&words(&["claude", "-p", "Hello"])).unwrap(),
            ("claude".into(), "claude".into(), vec!["-p".into(), "Hello".into()])
        );
        let whole = if cfg!(windows) { r"C:\opt\invented\bin\codex" } else { "/opt/invented/bin/codex" };
        let (program, executable, rest) = program_of(&words(&[whole, "run"])).unwrap();
        assert_eq!((program.as_str(), executable.as_str(), rest), ("codex", whole, vec!["run".into()]));
        for bad in ["sh", "/bin/sh", "/bin/claude-other", ""] {
            assert!(program_of(&words(&[bad])).is_err(), "{bad}");
        }
        assert!(program_of(&words(&[])).is_err());
    }

    #[test]
    fn a_profile_key_is_a_slug() {
        assert_eq!(profile_problem("coder"), None);
        assert_eq!(profile_problem("default"), None);
        assert_eq!(profile_problem("coder-2"), None);
        for bad in ["", "Coder", "co der", "-coder", "coder_"] {
            assert!(profile_problem(bad).is_some(), "{bad}");
        }
    }

    /// Scenario: agent-profiles: A preview has no values
    /// Scenario: agent-profiles: The launch warning says the wall is not there
    #[test]
    fn the_preview_text_has_names_and_no_values() {
        let preview = LaunchPreview {
            profile: "coder".into(),
            name: "Coder".into(),
            program: "claude".into(),
            program_name: "Claude Code".into(),
            command: "factkeep launch coder -- claude".into(),
            env: vec![
                PreviewEnv { name: "ANTHROPIC_BASE_URL".into(), about: "Factkeep's router".into() },
                PreviewEnv { name: "ANTHROPIC_AUTH_TOKEN".into(), about: "a profile key".into() },
                PreviewEnv { name: "GITHUB_TOKEN".into(), about: "GitHub service token".into() },
            ],
            may_open: false,
            why: Some(
                "The command is to be run on this Mac. A window agent runs outside Factkeep's wall and can read \
                 everything in its environment. Provider keys stay in Factkeep; only this profile's grants and a \
                 profile key go to the program."
                    .into(),
            ),
        };
        let said = preview_said(&preview);
        for part in [
            "Claude Code",
            "Coder",
            "coder",
            "ANTHROPIC_BASE_URL",
            "ANTHROPIC_AUTH_TOKEN",
            "GITHUB_TOKEN",
            "factkeep launch coder -- claude",
            "outside Factkeep's wall",
            "Provider keys stay in Factkeep",
        ] {
            assert!(said.text.contains(part), "{part}: {}", said.text);
        }
        assert!(!said.text.contains("fkp_") && !said.text.contains("invented"));
    }
}
