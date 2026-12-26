//! Sets up a project for agents: the settings, and the skills where Claude Code and Codex look for them. Nothing that
//! exists is replaced.

use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::Path;

use factkeep_app::{PROJECT_FILE, Project, visible};
use factkeep_contract::Clock;
use serde_json::json;

use crate::Said;
use crate::allow::{self, PERSONAL, State};
use crate::locate::no_store;
use crate::problem::Problem;
use crate::settings::Logins;

const FACTS: &str = include_str!("../../../packages/claude-code/skills/factkeep/SKILL.md");
const TEAM: &str = include_str!("../../../packages/claude-code/skills/factkeep-team/SKILL.md");
/// Claude Code looks into the first folder, and Codex into the second.
const SKILLS: [(&str, &str); 4] = [
    (".claude/skills/factkeep/SKILL.md", FACTS),
    (".claude/skills/factkeep-team/SKILL.md", TEAM),
    (".agents/skills/factkeep/SKILL.md", FACTS),
    (".agents/skills/factkeep-team/SKILL.md", TEAM),
];
/// What a person can add to a file that is theirs.
const LINES: &str = "\
This project keeps its facts, documents and tasks on Factkeep: see `.factkeep.toml`.
Use the skill `factkeep` before you state a number, a date or a decision, and `factkeep-team` for tasks.
";

/// What there is in a place where we would write.
#[derive(Clone, Copy, PartialEq)]
enum Found {
    Nothing,
    Same,
    /// Something else, and why it stays.
    Other(&'static str),
}

/// Writes what is missing, and names what is in the way.
pub fn setup(
    folder: &Path,
    named: Option<String>,
    clock: Clock,
    allows: bool,
    dry_run: bool,
) -> Result<Said, Problem> {
    let settings = folder.join(PROJECT_FILE);
    let mut found = Vec::new();
    let mut made = Vec::new();
    let store;
    if settings.symlink_metadata().is_ok() {
        let known = Project::find(folder)?.map(|project| project.store);
        let same = named.is_none() || named == known;
        store = known.unwrap_or_default();
        found.push((PROJECT_FILE, if same { Found::Same } else { Found::Other("it names another store") }));
    } else {
        store = match named {
            Some(store) => store,
            None => Logins::read()?.last.ok_or_else(no_store)?,
        };
        // Everything is looked at before anything is written.
        made = Project::init(folder, &store, clock.clone(), true)?;
        if !dry_run {
            Project::init(folder, &store, clock, false)?;
        }
    }
    let mut paths: Vec<String> = made.iter().map(|path| shown(folder, path)).collect();
    for (path, text) in SKILLS {
        let is = look(folder, path, text);
        if is != Found::Nothing {
            found.push((path, is));
            continue;
        }
        if !dry_run {
            write(&folder.join(path), text).map_err(|error| {
                Problem::new("storage", format!("{path} cannot be written: {error}. Run it again after that"))
            })?;
        }
        paths.push(path.into());
    }

    let done = if dry_run { "would make" } else { "made" };
    let mut text: String = paths.iter().map(|path| format!("{done} {}\n", visible(path))).collect();
    let mut in_the_way = Vec::new();
    for (path, is) in &found {
        match is {
            Found::Other(why) => {
                text += &format!("in the way, and left as it is: {path}: {why}\n");
                in_the_way.push(*path);
            }
            _ => text += &format!("there already: {path}\n"),
        }
    }
    if !in_the_way.is_empty() {
        text += "What is in the way may be yours. If you do not need it, delete it yourself and run this again.\n";
    }
    let mut refused = None;
    if allows {
        match allow::look(folder, &store) {
            State::Allowed => text += "allowed already: the commands for the work\n",
            State::Open(settings) => {
                if !dry_run {
                    allow::write(folder, &settings).map_err(|error| {
                        Problem::new("storage", format!("{PERSONAL} cannot be written: {error}"))
                    })?;
                }
                let done = if dry_run { "would allow" } else { "allowed" };
                let rules: Vec<_> = allow::rules().collect();
                text += &format!(
                    "{done} for you alone, in {PERSONAL}: {}\nTo take it back, delete those lines there.\n",
                    rules.join(", ")
                );
            }
            State::Cannot(why) => {
                text += &format!("nothing is allowed: {why}\n");
                refused = Some(why);
            }
        }
    }
    text +=
        &format!("AGENTS.md and CLAUDE.md are not touched. You can add these two lines to them:\n\n{LINES}");
    let json = json!({"made": paths, "in_the_way": in_the_way, "lines": LINES, "dry_run": dry_run, "not_allowed": refused});
    Ok(Said { found_problems: !in_the_way.is_empty() || refused.is_some(), ..Said::new(text, json) })
}

/// How an order has its agent set the project up. It asks for the yes only where that changes something.
pub fn steps(folder: &Path) -> Result<&'static str, Problem> {
    let store = match Project::find(folder)? {
        Some(project) => Some(project.store),
        None => Logins::read()?.last,
    };
    let in_claude_code = std::env::var_os("CLAUDECODE").is_some_and(|is| !is.is_empty());
    let asks =
        in_claude_code && store.is_some_and(|store| matches!(allow::look(folder, &store), State::Open(_)));
    Ok(if asks { include_str!("orders/setup/ask.md") } else { include_str!("orders/setup/plain.md") }
        .trim_end())
}

fn shown(folder: &Path, path: &Path) -> String {
    path.strip_prefix(folder).unwrap_or(path).display().to_string()
}

/// Looks without following a link out of the project. The project can come from someone else.
fn look(folder: &Path, path: &str, text: &str) -> Found {
    let file = folder.join(path);
    if file.symlink_metadata().is_ok() {
        // A pipe would let us wait for ever.
        let is_file = fs::metadata(&file).is_ok_and(|about| about.is_file());
        let same = is_file && fs::read_to_string(&file).is_ok_and(|own| own.replace("\r\n", "\n") == text);
        return if same { Found::Same } else { Found::Other("it has other content") };
    }
    let place = file.ancestors().skip(1).find(|place| place.symlink_metadata().is_ok());
    let inside = |place: &Path| Some(place.canonicalize().ok()?.starts_with(folder.canonicalize().ok()?));
    if place.and_then(inside) != Some(true) {
        return Found::Other("a link on the way leads out of this project");
    }
    if place.is_some_and(|place| !place.is_dir()) {
        return Found::Other("a file has the name of a folder on the way");
    }
    Found::Nothing
}

fn write(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(place) = file.parent() {
        fs::create_dir_all(place)?;
    }
    match File::create_new(file) {
        Ok(mut open) => open.write_all(text.as_bytes()),
        // Two places can be one, by a link inside the project.
        Err(error) if error.kind() == ErrorKind::AlreadyExists && fs::read(file)? == text.as_bytes() => {
            Ok(())
        }
        Err(error) => Err(error),
    }
}
