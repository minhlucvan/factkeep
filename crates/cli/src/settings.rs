//! What belongs to one person on this computer: their keys, and the name of their running copy.

use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use factkeep_app::Error;
use serde::{Deserialize, Serialize};

const LOGINS: &str = "logins.json";
const INSTANCE: &str = "instance";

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
        // Without a place for them there are none.
        let Ok(file) = folder().map(|folder| folder.join(LOGINS)) else { return Ok(Self::default()) };
        let wrong = |problem: String| {
            Error::Invalid(format!("{} {problem}: correct it, or delete it and log in again", file.display()))
        };
        let text = match std::fs::read(&file) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(wrong(format!("cannot be read: {error}"))),
        };
        // The words of the error could repeat a key.
        serde_json::from_slice(&text)
            .map_err(|error| wrong(format!("has a mistake in line {}", error.line())))
    }

    pub fn save(&self) -> Result<PathBuf, Error> {
        let folder = folder()?;
        let text = serde_json::to_vec_pretty(self).map_err(|error| Error::Invalid(error.to_string()))?;
        write(&folder, LOGINS, &text, true).map_err(|error| {
            Error::Invalid(format!("your key cannot be kept in {}: {error}", folder.display()))
        })?;
        Ok(folder.join(LOGINS))
    }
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

/// The name of the running copy where the caller gave none: the same one each time for this person here.
pub fn instance() -> String {
    let new = || format!("cli-{:016x}", RandomState::new().build_hasher().finish());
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
