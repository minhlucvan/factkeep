//! Lets Claude Code run the commands for the work without asking, after its person said yes once. What it writes is
//! the person's own file for this project, which nobody else gets.

use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use serde_json::{Map, Value, json};

/// Where Claude Code keeps what one person allows in one project.
pub const PERSONAL: &str = ".claude/settings.local.json";

/// Only work that a server checks. What makes keys, lets a computer in, ends a login or decides is not here, and
/// neither is this command itself.
const WORK: [&str; 26] = [
    "start *",
    "login --as *",
    "init --skills",
    "init --skills --dry-run",
    "inbox *",
    "outbox *",
    "claim *",
    "pull *",
    "push *",
    "renew *",
    "ask *",
    "give-up *",
    "reply *",
    "assign *",
    "artifact read *",
    "artifact put *",
    "artifact edit *",
    "find *",
    "get *",
    "explain *",
    "history *",
    "due *",
    "check *",
    "add *",
    "set *",
    "link *",
];

pub enum State {
    /// All of it is allowed already.
    Allowed,
    /// The settings as they will be.
    Open(Value),
    Cannot(String),
}

pub fn rules() -> impl Iterator<Item = String> {
    WORK.iter().map(|work| format!("Bash(factkeep {work})"))
}

/// Looks, and changes nothing.
pub fn look(folder: &Path, store: &str) -> State {
    if !store.starts_with("https://") && !store.starts_with("http://") {
        return State::Cannot(
            "this project does not use a server, so nobody but you would check what an agent accepts".into(),
        );
    }
    if !is_top(folder) {
        return State::Cannot(
            "Claude Code keeps it in the top folder of a Git repository, and not in a worktree. Run this there"
                .into(),
        );
    }
    let file = folder.join(PERSONAL);
    let place = folder.join(".claude");
    let inside = || Some(place.canonicalize().ok()?.starts_with(folder.canonicalize().ok()?));
    if place.symlink_metadata().is_ok() && inside() != Some(true) {
        return State::Cannot("a link on the way leads out of this project".into());
    }
    let mut settings = match file.symlink_metadata() {
        Err(error) if error.kind() == ErrorKind::NotFound => json!({}),
        Ok(about) if about.is_file() => {
            match fs::read(&file).ok().and_then(|text| serde_json::from_slice(&text).ok()) {
                Some(settings) => settings,
                None => return State::Cannot(format!("{PERSONAL} is not JSON that can be read")),
            }
        }
        _ => return State::Cannot(format!("{PERSONAL} is not a file that can be read")),
    };
    let Some(allowed) = allowed(&mut settings) else {
        return State::Cannot(format!("{PERSONAL} has another form than Claude Code gives it"));
    };
    let missing: Vec<Value> =
        rules().map(Value::from).filter(|rule| !allowed.iter().any(|known| known == rule)).collect();
    if missing.is_empty() {
        return State::Allowed;
    }
    allowed.extend(missing);
    State::Open(settings)
}

fn allowed(settings: &mut Value) -> Option<&mut Vec<Value>> {
    let permissions = settings.as_object_mut()?.entry("permissions").or_insert_with(|| Map::new().into());
    permissions.as_object_mut()?.entry("allow").or_insert_with(|| json!([])).as_array_mut()
}

/// Whether Claude Code would look for the file here.
fn is_top(folder: &Path) -> bool {
    match folder.join(".git").symlink_metadata() {
        // In a worktree it is a file.
        Ok(git) => git.is_dir(),
        Err(_) => folder.ancestors().skip(1).all(|above| above.join(".git").symlink_metadata().is_err()),
    }
}

/// Hides the file from Git first, so that the yes of one person never reaches another.
pub fn write(folder: &Path, settings: &Value) -> io::Result<()> {
    hide(folder)?;
    let file = folder.join(PERSONAL);
    fs::create_dir_all(folder.join(".claude"))?;
    // Claude Code reads the file whenever it changes, and must not see half of it.
    let new = folder.join(format!("{PERSONAL}.{}", std::process::id()));
    let mut open = File::create_new(&new)?;
    let written = open.write_all(format!("{settings:#}\n").as_bytes()).and_then(|()| {
        if let Ok(about) = fs::metadata(&file) {
            fs::set_permissions(&new, about.permissions())?;
        }
        fs::rename(&new, &file)
    });
    if written.is_err() {
        let _ = fs::remove_file(&new);
    }
    written
}

fn hide(folder: &Path) -> io::Result<()> {
    if !folder.join(".git").is_dir() {
        return Ok(());
    }
    let list = folder.join(".git/info/exclude");
    let mut text = match fs::read_to_string(&list) {
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        read => read?,
    };
    let line = format!("/{PERSONAL}");
    if text.lines().any(|known| known == line) {
        return Ok(());
    }
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    fs::create_dir_all(folder.join(".git/info"))?;
    fs::write(list, format!("{text}{line}\n"))
}
