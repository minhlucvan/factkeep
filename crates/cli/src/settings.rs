//! What belongs to one person on this computer: their keys, and the name of their running copy.

use std::collections::BTreeMap;
use std::fs::{File, TryLockError};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{ErrorKind, Read, Seek, Write};
use std::path::{Path, PathBuf};

use factkeep_app::Error;
use factkeep_contract::{Clock, Key, Leave, Timestamp};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::problem::Problem;

const LOGINS: &str = "logins.json";
const AGENTS: &str = "agents.json";
const LOCK: &str = "logins.lock";
const INSTANCE: &str = "instance";
const STARTS: &str = "starts.json";
const CLEARED: &str = "cleared.json";
const TOLD: &str = "told.json";
const TAKEN: &str = "taken.json";
/// How many windows that took the place of others are remembered here.
const MOST_TAKEN: usize = 1_000;
/// So many milliseconds after admin was told of the tasks of an agent it hears of the same ones again: 10 minutes.
const A_PAUSE: i64 = 600_000;
/// The folder with one file for each window of an agent.
const WINDOWS: &str = "windows";
/// So many milliseconds after its old conversation begins the new one of a window.
const A_MOMENT: i64 = 60_000;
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
    /// What the approved folder of an agent says about tools. It is kept here because a hook looks before each use.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tools: BTreeMap<Key, BTreeMap<String, Leave>>,
}

impl Place {
    pub fn agent_of(&self, session: &str) -> Option<&Key> {
        self.sessions.iter().find(|(known, _)| known == session).map(|(_, agent)| agent)
    }

    pub fn forget(&mut self, session: &str) {
        self.sessions.retain(|(known, _)| known != session);
    }

    pub fn remember(&mut self, session: &str, agent: Key) {
        self.sessions.retain(|(known, _)| known != session);
        self.sessions.push((session.to_owned(), agent));
        let old = self.sessions.len().saturating_sub(MOST_SESSIONS);
        for (session, _) in self.sessions.drain(..old) {
            Mark::remove(&session);
        }
    }
}

impl Agents {
    /// Those that logged in to this server.
    pub fn at(address: &str) -> Result<Place, Error> {
        Ok(read::<Self>(AGENTS)?.0.remove(address).unwrap_or_default())
    }

    /// Which agent this session is, and on which server.
    pub fn of_session(session: &str) -> Result<Option<(String, Key)>, Error> {
        let agents = read::<Self>(AGENTS)?.0.into_iter();
        Ok(agents
            .filter_map(|(address, place)| place.agent_of(session).cloned().map(|agent| (address, agent)))
            .next())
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

/// What a window keeps for itself when it becomes an agent, beside the settings of all agents. If those are damaged, a
/// hook still knows that the window is an agent, and what it must not use.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mark {
    pub address: String,
    pub agent: Key,
    /// The tools that were set to "no" at the last start.
    pub no: Vec<String>,
    /// The name of the window, if it is not that of its session: after `/clear` it is still the same window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instance: Option<String>,
}

impl Mark {
    /// Marks the window of this session as this agent, with what the place knows of its tools.
    pub fn keep(session: &str, address: &str, agent: &Key, place: &Place) -> Result<(), Error> {
        let tools = place.tools.get(agent).into_iter().flatten();
        let no = tools.filter(|(_, leave)| **leave == Leave::No).map(|(name, _)| name.clone()).collect();
        // A mark that cannot be read holds no name either.
        let instance = Self::of(session).ok().flatten().and_then(|mark| mark.instance);
        Self { address: address.to_owned(), agent: agent.clone(), no, instance }.save(session)
    }

    pub fn save(&self, session: &str) -> Result<(), Error> {
        let Some(file) = Self::file(session)? else { return Ok(()) };
        let text = serde_json::to_vec(self).map_err(|error| Error::Invalid(error.to_string()))?;
        write_private(&file, &text)
            .map_err(|error| Error::Invalid(format!("{} cannot be kept: {error}", file.display())))
    }

    /// `None` if this window has no mark, and an error if it has one that cannot be read.
    pub fn of(session: &str) -> Result<Option<Self>, Error> {
        let Some(file) = Self::file(session)? else { return Ok(None) };
        let wrong = |why: String| Error::Invalid(format!("{} cannot be read: {why}", file.display()));
        match std::fs::read(&file) {
            Ok(text) => serde_json::from_slice(&text).map(Some).map_err(|error| wrong(error.to_string())),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(wrong(error.to_string())),
        }
    }

    pub fn remove(session: &str) {
        if let Ok(Some(file)) = Self::file(session) {
            std::fs::remove_file(file).ok();
        }
    }

    /// The name of a session has no dot, so no other file of a window is called like this.
    fn file(session: &str) -> Result<Option<PathBuf>, Error> {
        Ok(Waiter::place(session)?.map(|place| place.with_extension("agent")))
    }
}

/// The one program that waits for a window. Another one is kept out as long as this one runs, however it ends.
pub struct Waiter {
    file: File,
}

impl Waiter {
    /// `None` if another program waits for this session already.
    pub fn only(session: &str) -> Result<Option<Self>, Error> {
        let Some(place) = Self::place(session)? else { return Ok(None) };
        let kept = |error: &dyn std::fmt::Display| {
            Error::Invalid(format!("nobody can wait with {}: {error}", place.display()))
        };
        if let Some(folder) = place.parent() {
            std::fs::create_dir_all(folder).map_err(|error| kept(&error))?;
        }
        let file = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&place)
            .map_err(|error| kept(&error))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(Self { file })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(kept(&error)),
        }
    }

    /// Which tasks this window was told of.
    pub fn told(&mut self) -> Vec<String> {
        let mut text = String::new();
        let read = self.file.rewind().and_then(|()| self.file.read_to_string(&mut text));
        read.map(|_| text.lines().map(str::to_owned).collect()).unwrap_or_default()
    }

    /// It was told of these now. Older ones are done, or can be told again.
    pub fn tell(&mut self, tasks: &[String]) -> Result<(), Error> {
        let text = tasks.join("\n");
        let mut write = || {
            self.file.set_len(0)?;
            self.file.rewind()?;
            self.file.write_all(text.as_bytes())
        };
        write().map_err(|error: std::io::Error| Error::Invalid(format!("the task cannot be noted: {error}")))
    }

    /// The window is closed. A later one begins without it.
    pub fn remove(session: &str) {
        if let Ok(Some(place)) = Self::place(session) {
            std::fs::remove_file(place).ok();
        }
    }

    /// The name of a session comes from another program, so it must not lead out of the folder.
    fn place(session: &str) -> Result<Option<PathBuf>, Error> {
        let fits = (1..=100).contains(&session.len())
            && session.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
        fits.then(|| folder().map(|folder| folder.join(WINDOWS).join(session))).transpose()
    }
}

/// The program around this one, which is the window. A window that begins a new conversation is the same one.
#[cfg(unix)]
fn window() -> Option<String> {
    Some(std::os::unix::process::parent_id().to_string())
}

/// Windows does not say it without more tools, so an agent is started again there after `/clear`.
#[cfg(not(unix))]
fn window() -> Option<String> {
    None
}

/// The windows whose conversation was cleared: who each was, under which name, and when.
type Cleared = BTreeMap<String, (String, Key, String, Timestamp)>;

/// Keeps who this window is until its new conversation begins.
pub fn keep_cleared(address: &str, agent: &Key, instance: String, clock: &Clock) -> Result<(), Error> {
    let Some(window) = window() else { return Ok(()) };
    change_cleared(clock, |cleared, now| {
        cleared.insert(window, (address.to_owned(), agent.clone(), instance, now));
    })
}

/// Who this window was a moment ago.
pub fn take_cleared(clock: &Clock) -> Result<Option<(String, Key, String)>, Error> {
    let Some(window) = window() else { return Ok(None) };
    let found = change_cleared(clock, |cleared, _| cleared.remove(&window))?;
    Ok(found.map(|(address, agent, instance, _)| (address, agent, instance)))
}

fn change_cleared<T>(clock: &Clock, change: impl FnOnce(&mut Cleared, Timestamp) -> T) -> Result<T, Error> {
    let lock =
        lock().map_err(|(folder, error)| Error::Invalid(format!("{folder} cannot be used: {error}")))?;
    // It counts for a minute only, so what an older program left there is no loss.
    let mut cleared: Cleared = read(CLEARED).unwrap_or_default();
    let now = clock();
    // The system gives the number of a program to another one later.
    cleared.retain(|_, (_, _, _, at)| (0..A_MOMENT).contains(&(now.as_millis() - at.as_millis())));
    let done = change(&mut cleared, now);
    save(CLEARED, &cleared)?;
    drop(lock);
    Ok(done)
}

/// Which window took the place of which, by the server, the agent and the name of the old one. The folder of a task keeps
/// the old name, and only the window that took its place may go on there.
type Taken = BTreeMap<String, (String, Timestamp)>;

fn taken_key(server: &str, agent: &Key, old: &str) -> String {
    format!("{server} {agent} {old}")
}

/// Remembers that the window `new` took the place of `old`.
pub fn take_place(server: &str, agent: &Key, old: &str, new: &str, now: Timestamp) -> Result<(), Error> {
    let lock =
        lock().map_err(|(folder, error)| Error::Invalid(format!("{folder} cannot be used: {error}")))?;
    let mut taken: Taken = read(TAKEN)?;
    taken.insert(taken_key(server, agent, old), (new.to_owned(), now));
    while taken.len() > MOST_TAKEN {
        let oldest = taken.iter().min_by_key(|(_, (_, at))| *at).map(|(key, _)| key.clone());
        oldest.and_then(|oldest| taken.remove(&oldest));
    }
    save(TAKEN, &taken)?;
    drop(lock);
    Ok(())
}

/// Whether the window `own` took the place of `old`, or of one that did.
pub fn has_place_of(server: &str, agent: &Key, old: &str, own: &str) -> Result<bool, Error> {
    let taken: Taken = read(TAKEN)?;
    let mut name = old;
    // As many steps as there are lines, in case two lines lead to each other.
    for _ in 0..taken.len() {
        let Some((next, _)) = taken.get(&taken_key(server, agent, name)) else { return Ok(false) };
        if next == own {
            return Ok(true);
        }
        name = next;
    }
    Ok(false)
}

/// For each agent without a window, of which tasks admin was told last, and when.
type Told = BTreeMap<String, (Vec<String>, Timestamp)>;

/// Whether admin was told of exactly these tasks a short time ago. Another task, or a new version of one, is news.
pub fn was_told(who: &str, tasks: &[String], now: Timestamp) -> Result<bool, Error> {
    let told: Told = read(TOLD)?;
    Ok(told.get(who).is_some_and(|(then, at)| then == tasks && is_lately(*at, now)))
}

/// Admin is told of these agents and their tasks now.
pub fn tell(all: impl Iterator<Item = (String, Vec<String>)>, now: Timestamp) -> Result<(), Error> {
    let lock =
        lock().map_err(|(folder, error)| Error::Invalid(format!("{folder} cannot be used: {error}")))?;
    let mut told: Told = read(TOLD)?;
    told.retain(|_, (_, at)| is_lately(*at, now));
    told.extend(all.map(|(who, tasks)| (who, (tasks, now))));
    save(TOLD, &told)?;
    drop(lock);
    Ok(())
}

/// A clock that was set back must not make the pause longer.
fn is_lately(at: Timestamp, now: Timestamp) -> bool {
    (0..A_PAUSE).contains(&(now.as_millis() - at.as_millis()))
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
        // Windows locks no file that is open only to append.
        .and_then(|()| File::options().create(true).truncate(false).write(true).open(folder.join(LOCK)))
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
