use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use factkeep_contract::{Clock, Key, Timestamp};
use factkeep_core::Surface;

use serde::{Deserialize, Serialize};

use crate::{Address, AnyStore, Error};

/// Reads settings from TOML. The error says in which line the mistake is.
pub fn from_toml<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, String> {
    toml::from_str(text).map_err(|error| {
        // Its own words would repeat the line, and that can hold a password.
        let line = error.span().map(|span| 1 + text[..span.start.min(text.len())].matches('\n').count());
        let line = line.map(|line| format!("line {line}: ")).unwrap_or_default();
        format!("{line}{}", error.message())
    })
}

/// The settings of the nearest `.factkeep.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    /// The folder that holds the file. Relative addresses in it count from here.
    pub folder: PathBuf,
    /// The address of the store.
    pub store: String,
    /// How far days are ahead of UTC, in minutes.
    pub utc_offset: i32,
    /// Where facts stand as files.
    pub surfaces: Vec<Surface>,
}

/// The name of the project file. A vault keeps its own settings in `factkeep.toml`, without the dot.
pub const PROJECT_FILE: &str = ".factkeep.toml";

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    store: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    utc_offset: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    surface: Vec<Named>,
}

/// A surface as it is typed.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Named {
    path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scope: Option<Key>,
}

/// Reads the surfaces, and refuses two that could write the same file.
fn surfaces(named: Vec<Named>) -> Result<Vec<Surface>, String> {
    let mut surfaces: Vec<Surface> = Vec::new();
    for Named { path, scope } in named {
        let surface = Surface::new(&path, scope)?;
        if let Some(other) = surfaces.iter().find(|other| other.meets(&surface)) {
            return Err(format!(
                "the surfaces `{}` and `{path}` would write in the same place: give one another path",
                other.path()
            ));
        }
        surfaces.push(surface);
    }
    Ok(surfaces)
}

impl Project {
    /// Looks for the project file in `folder` and every folder above it.
    pub fn find(folder: &Path) -> Result<Option<Self>, Error> {
        for folder in folder.ancestors() {
            let file = folder.join(PROJECT_FILE);
            let wrong = |problem: String| Error::Project(format!("{}: {problem}", file.display()));
            let text = match std::fs::read_to_string(&file) {
                Ok(text) => text,
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => return Err(wrong(format!("it cannot be read: {error}"))),
            };
            let settings: Settings = toml::from_str(&text).map_err(|error| {
                wrong(format!(
                    "{}. It needs `store`, and may have `utc_offset` and `[[surface]]` with a `path` \
                     and a `scope`",
                    error.message()
                ))
            })?;
            let utc_offset = settings.utc_offset.as_deref().map_or(Some(0), minutes).ok_or_else(|| {
                wrong("`utc_offset` is not an offset: write it like \"+07:00\", or \"Z\"".into())
            })?;
            let surfaces = surfaces(settings.surface).map_err(wrong)?;
            return Ok(Some(Self { folder: folder.to_owned(), store: settings.store, utc_offset, surfaces }));
        }
        Ok(None)
    }

    /// Makes a store and a project file that names it. Returns what was made, or would be if `dry_run`.
    pub fn init(folder: &Path, store: &str, clock: Clock, dry_run: bool) -> Result<Vec<PathBuf>, Error> {
        let file = folder.join(PROJECT_FILE);
        let taken = || {
            Error::Project(format!("{} is already there: change it by hand if you need to", file.display()))
        };
        if file.symlink_metadata().is_ok() {
            return Err(taken());
        }
        let address = Address::parse(store, folder)?;
        let place = match &address {
            Address::Memory => {
                let problem =
                    "`memory://` forgets everything when the command ends: use `vault://` or `sqlite://`";
                return Err(Error::Address(problem.into()));
            }
            Address::Sqlite(place) | Address::Vault(place) => Some(place.clone()),
            // A server is there already, and only its people make a store in it.
            Address::Remote(_) => None,
        };
        // Only in a new vault. In one with a past, old links would mean something else from then on.
        let settings = match &address {
            Address::Vault(place) if is_empty(place) => Some(place.join("factkeep.toml")),
            _ => None,
        };
        let mut made: Vec<PathBuf> = place.into_iter().filter(|place| !place.exists()).collect();
        made.extend(settings.clone());
        made.push(file.clone());
        if dry_run {
            return Ok(made);
        }
        let failed = |error: String| Error::Project(format!("{} cannot be written: {error}", file.display()));
        let today = clock().to_string();
        let project = Settings { store: store.to_owned(), utc_offset: None, surface: Vec::new() };
        let text = toml::to_string(&project).map_err(|error| failed(error.to_string()))?;
        // The store comes first, so a project file never names one that could not be made.
        let missing: Vec<_> = made[0].ancestors().take_while(|folder| !folder.exists()).collect();
        let ready = match address {
            Address::Remote(_) => Ok(()),
            _ => AnyStore::create(&address, clock).map(|_| ()),
        };
        if let Err(error) = ready {
            for folder in missing {
                // Only an empty folder goes, so nothing that someone else put there is lost.
                std::fs::remove_dir(folder).ok();
            }
            return Err(error);
        }
        if let Some(settings) = settings {
            let day = today.split('T').next().unwrap_or_default();
            let text = format!(
                "# From this day on, a note that you rename or move by hand stays the same fact.\n\
                 follow_renames_from = \"{day}\"\n"
            );
            std::fs::File::create_new(&settings)
                .and_then(|mut open| open.write_all(text.as_bytes()))
                .map_err(|error| {
                    Error::Project(format!("{} cannot be written: {error}", settings.display()))
                })?;
        }
        let mut open = std::fs::File::create_new(&file).map_err(|error| match error.kind() {
            ErrorKind::AlreadyExists => taken(),
            _ => failed(error.to_string()),
        })?;
        open.write_all(text.as_bytes()).map_err(|error| failed(error.to_string()))?;
        Ok(made)
    }
}

/// Whether a folder is not there yet, or holds nothing but hidden files such as those of Git.
fn is_empty(folder: &Path) -> bool {
    match std::fs::read_dir(folder) {
        Ok(entries) => entries
            .into_iter()
            .all(|entry| entry.is_ok_and(|entry| entry.file_name().to_string_lossy().starts_with('.'))),
        Err(error) => error.kind() == ErrorKind::NotFound,
    }
}

/// Reads an offset such as `+07:00` or `Z` as minutes.
fn minutes(offset: &str) -> Option<i32> {
    if offset == "Z" {
        return Some(0);
    }
    let (sign, rest) = match offset.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, offset.strip_prefix('+')?),
    };
    let (hours, minutes) = rest.split_once(':')?;
    let part = |text: &str, below: i32| {
        let digits = text.len() == 2 && text.bytes().all(|byte| byte.is_ascii_digit());
        text.parse::<i32>().ok().filter(|number| digits && *number < below)
    };
    Some(sign * (part(hours, 24)? * 60 + part(minutes, 60)?))
}

const LENGTH_OF_A_DAY: i64 = 86_400_000;

/// Reads a day, which counts until its end in a place this many minutes ahead of UTC, or an RFC 3339 moment.
pub fn moment(text: &str, utc_offset: i32) -> Result<Timestamp, Error> {
    let read = if text.contains('T') { text.parse() } else { Timestamp::end_of_day(text, utc_offset) };
    read.map_err(|error| Error::Invalid(error.to_string()))
}

/// Like [`moment`], but a day counts from its start. Use it where a period begins.
pub fn first_moment(text: &str, utc_offset: i32) -> Result<Timestamp, Error> {
    let end = moment(text, utc_offset)?;
    if text.contains('T') {
        return Ok(end);
    }
    Timestamp::from_millis(end.as_millis() - LENGTH_OF_A_DAY + 1)
        .map_err(|error| Error::Invalid(error.to_string()))
}

/// The clock of this machine.
pub fn system_clock() -> Result<Clock, Error> {
    fn now() -> Option<Timestamp> {
        let since = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
        Timestamp::from_millis(i64::try_from(since.as_millis()).ok()?).ok()
    }
    let start =
        now().ok_or_else(|| Error::Invalid("the clock of this machine is wrong: set its date".into()))?;
    Ok(Arc::new(move || now().unwrap_or(start)))
}
