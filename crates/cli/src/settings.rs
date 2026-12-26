//! What belongs to one person on this computer: their keys, and the name of their running copy.

use std::collections::BTreeMap;
use std::fs::File;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use factkeep_app::Error;
use factkeep_contract::Key;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::problem::Problem;

const LOGINS: &str = "logins.json";
const AGENTS: &str = "agents.json";
const LOCK: &str = "logins.lock";
const INSTANCE: &str = "instance";
const STARTS: &str = "starts.json";
/// How many sessions of agents are remembered for one server.
const MOST_SESSIONS: usize = 1_000;

/// The person's own folder for Factkeep, which is in no store and no repository.
pub fn folder() -> Result<PathBuf, Error> {
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|folder| folder.is_absolute());
    let found = if cfg!(windows) {
        folder("APPDATA")
    } else {
        folder("XDG_CONFIG_HOME").or_else(|| Some(folder("HOME")?.join(".config")))
    };
    let missing = if cfg!(windows) { "APPDATA" } else { "HOME" };
    found.map(|folder| folder.join("factkeep")).ok_or_else(|| {
        Error::Invalid(format!("there is no place for your own settings: set {missing} to your folder"))
    })
}

/// The keys that `login` kept, each for one address.
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Logins {
    /// The address that is used where nothing else names a store.
    pub last: Option<String>,
    pub keys: BTreeMap<String, String>,
}

impl Logins {
    pub fn read() -> Result<Self, Error> {
        read(LOGINS)
    }

    pub fn save(&self) -> Result<PathBuf, Error> {
        save(LOGINS, self)
    }
}

/// The agents that logged in through a person, for each address. They are apart from the login of the person.
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Agents(BTreeMap<String, Place>);

/// Who logged in to one server from this computer.
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    /// Whose key `logins.json` has. A program from before did not say.
    pub login: Option<Key>,
    /// The key of each agent.
    pub keys: BTreeMap<Key, String>,
    /// Which agent a session is, with the newest last.
    sessions: Vec<(String, Key)>,
}

impl Place {
    pub fn agent_of(&self, session: &str) -> Option<&Key> {
        self.sessions.iter().find(|(known, _)| known == session).map(|(_, agent)| agent)
    }

    pub fn remember(&mut self, session: &str, agent: Key) {
        self.sessions.retain(|(known, _)| known != session);
        self.sessions.push((session.to_owned(), agent));
        let old = self.sessions.len().saturating_sub(MOST_SESSIONS);
        self.sessions.drain(..old);
    }
}

impl Agents {
    /// Those that logged in to this server.
    pub fn at(address: &str) -> Result<Place, Error> {
        Ok(read::<Self>(AGENTS)?.0.remove(address).unwrap_or_default())
    }

    /// Changes who is logged in to this server. Everyone else on this computer waits meanwhile, or two agents that
    /// log in at once would lose one of their keys.
    pub fn change<T>(
        address: &str,
        change: impl FnOnce(&mut Place) -> Result<T, Problem>,
    ) -> Result<T, Problem> {
        let lock = lock().map_err(|(folder, error)| {
            Problem::new("storage", format!("no login can be kept in {folder}: {error}"))
        })?;
        let mut agents: Self = read(AGENTS)?;
        let done = change(agents.0.entry(address.to_owned()).or_default())?;
        save(AGENTS, &agents)?;
        drop(lock);
        Ok(done)
    }
}

/// Counts one more start of an agent on this day, or one less if it did not start after all. It gives `false`, and
/// counts nothing, if there were that many already. It is kept, so that a new start of the runner forgets nothing.
pub fn count(who: &str, day: &str, most: u32, up: bool) -> Result<bool, Error> {
    let kept = |(folder, error)| {
        Error::Invalid(format!(
            "nobody can count in {folder} how often an agent starts, so none starts: {error}"
        ))
    };
    let lock = lock().map_err(kept)?;
    let mut starts: BTreeMap<String, (String, u32)> = read(STARTS)?;
    // Only this day counts.
    starts.retain(|_, (known, _)| known == day);
    let (_, count) = starts.entry(who.to_owned()).or_insert_with(|| (day.to_owned(), 0));
    if up && *count >= most {
        return Ok(false);
    }
    *count = if up { *count + 1 } else { count.saturating_sub(1) };
    save(STARTS, &starts)?;
    drop(lock);
    Ok(true)
}

/// Keeps every other program out as long as the file that it gives is open.
fn lock() -> Result<File, (String, String)> {
    let folder = folder().map_err(|error| ("your settings".to_owned(), error.to_string()))?;
    std::fs::create_dir_all(&folder)
        .and_then(|()| File::options().create(true).append(true).open(folder.join(LOCK)))
        .and_then(|file| file.lock().map(|()| file))
        .map_err(|error| (folder.display().to_string(), error.to_string()))
}

fn read<T: Default + DeserializeOwned>(name: &str) -> Result<T, Error> {
    // Without a place for them there are none.
    let Ok(file) = folder().map(|folder| folder.join(name)) else { return Ok(T::default()) };
    let wrong = |problem: String| {
        Error::Invalid(format!("{} {problem}: correct it, or delete it and log in again", file.display()))
    };
    let text = match std::fs::read(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(T::default()),
        Err(error) => return Err(wrong(format!("cannot be read: {error}"))),
    };
    // The words of the error could repeat a key.
    serde_json::from_slice(&text).map_err(|error| wrong(format!("has a mistake in line {}", error.line())))
}

fn save(name: &str, what: &impl Serialize) -> Result<PathBuf, Error> {
    let folder = folder()?;
    let text = serde_json::to_vec_pretty(what).map_err(|error| Error::Invalid(error.to_string()))?;
    write(&folder, name, &text, true)
        .map_err(|error| Error::Invalid(format!("{name} cannot be kept in {}: {error}", folder.display())))?;
    Ok(folder.join(name))
}

/// Writes a file of this person at any place. Nobody else can read it.
pub fn write_private(file: &Path, text: &[u8]) -> std::io::Result<()> {
    let folder = file.parent().filter(|folder| !folder.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let name = file.file_name().and_then(|name| name.to_str()).ok_or(ErrorKind::InvalidInput)?;
    write(folder, name, text, true)
}

/// Writes a file that only its owner can read, all of it or nothing.
fn write(folder: &Path, name: &str, text: &[u8], over: bool) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    // It begins private, so there is no moment in which others can read it.
    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    file.write_all(text)?;
    file.as_file().sync_all()?;
    let place = folder.join(name);
    let named = if over { file.persist(place) } else { file.persist_noclobber(place) };
    named.map(|_| ()).map_err(|failed| failed.error)
}

/// A name for a running copy that no other one has.
pub fn new_instance(what: &str) -> String {
    format!("{what}-{:016x}", RandomState::new().build_hasher().finish())
}

/// The name of the running copy where the caller gave none: the same one each time for this person here.
pub fn instance() -> String {
    let new = || new_instance("cli");
    let Ok(folder) = folder() else { return new() };
    let read = || {
        let kept = std::fs::read_to_string(folder.join(INSTANCE)).ok()?;
        Some(kept.trim().to_owned()).filter(|kept| kept.starts_with("cli-") && kept.len() < 40)
    };
    read().unwrap_or_else(|| {
        let name = new();
        // Another program may be first. Where nothing can be kept, a folder with a task still knows its copy.
        write(&folder, INSTANCE, name.as_bytes(), false).ok();
        read().unwrap_or(name)
    })
}
