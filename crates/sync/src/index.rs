//! What both sides had when they were last the same. It lies beside the settings of the person, never in the folder.
//!
//! If it is lost, nothing else is: files that equal their page are in step again, and a person is asked about others.

use std::collections::BTreeMap;
use std::fs::{self, File, TryLockError};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use factkeep_contract::{CommitId, Key, Version};
use serde::{Deserialize, Serialize};

use crate::Error;
use crate::error::failed;

const NAME: &str = "index.json";
const LOCK: &str = "lock";
/// Count it up when an older version of Factkeep could misread a newer index.
const FORMAT: u64 = 1;

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Index {
    format: u64,
    /// The folder and the space that this is about.
    pub root: String,
    pub space: String,
    /// The parts of the rule when the space was last read. With others it must be read again from the start.
    pub parts: Vec<(String, Key)>,
    /// The last commit of the space that was looked at.
    pub upto: CommitId,
    /// Each file or page, by its path in the folder.
    pub files: BTreeMap<String, Known>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Known {
    pub key: Key,
    /// What the page has now. `None` if there is none any more.
    pub page: Option<Seen>,
    /// What both had last.
    pub both: Option<Seen>,
}

/// One version of a page and the SHA-256 of the file that it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Seen {
    pub version: Version,
    pub sha256: String,
}

/// The index of one folder. No other program can use it meanwhile.
pub(crate) struct Kept {
    state: PathBuf,
    pub index: Index,
    saved: Option<String>,
    lock: File,
}

impl Kept {
    pub fn open(state: &Path, root: &str, space: &str) -> Result<Self, Error> {
        let shown = state.display().to_string();
        fs::create_dir_all(state).map_err(failed(&shown))?;
        // Windows locks no file that is open only to append.
        let lock = File::options().read(true).create(true).append(true).open(state.join(LOCK));
        let lock = lock.map_err(failed(&shown))?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                return Err(Error::Wrong(
                    "another program keeps this folder in step now: wait until it has ended".into(),
                ));
            }
            Err(TryLockError::Error(error)) => return Err(failed(&shown)(error)),
        }
        let new = Index { format: FORMAT, root: root.into(), space: space.into(), ..Index::default() };
        let (index, saved) = match fs::read_to_string(state.join(NAME)) {
            Err(error) if error.kind() == ErrorKind::NotFound => (new, None),
            Err(error) => return Err(failed(&shown)(error)),
            Ok(text) => (read(&text, &state.join(NAME))?, Some(text)),
        };
        if (&*index.root, &*index.space) != (root, space) {
            return Err(Error::Wrong(format!(
                "`{shown}` belongs to the folder `{}` and the space {}, not to `{root}` and {space}: give this \
                 folder another name",
                index.root, index.space
            )));
        }
        Ok(Self { state: state.to_owned(), index, saved, lock })
    }

    /// Writes it if it changed, in one step.
    pub fn save(&mut self) -> Result<(), Error> {
        let path = self.state.join(NAME);
        let shown = path.display().to_string();
        let text = serde_json::to_string(&self.index).map_err(|error| failed(&shown)(error.into()))?;
        if self.saved.as_ref() == Some(&text) {
            return Ok(());
        }
        let coming = self.state.join("index.tmp");
        let write = || {
            let mut file = File::create(&coming)?;
            file.write_all(text.as_bytes())?;
            file.sync_all()?;
            fs::rename(&coming, &path)
        };
        write().map_err(failed(&shown))?;
        self.saved = Some(text);
        Ok(())
    }
}

impl Drop for Kept {
    fn drop(&mut self) {
        // A program that is being started at this moment has a copy of the open file, and would hold the lock on.
        self.lock.unlock().ok();
    }
}

fn read(text: &str, path: &Path) -> Result<Index, Error> {
    let wrong = |why: String| {
        Error::Wrong(format!(
            "`{}` cannot be read: {why}. Delete it to begin again: files that equal their page are in step at once, \
             and you are asked about the others",
            path.display()
        ))
    };
    let value: serde_json::Value = serde_json::from_str(text).map_err(|error| wrong(error.to_string()))?;
    if value["format"].as_u64().is_some_and(|format| format > FORMAT) {
        return Err(Error::Wrong(format!("a newer Factkeep made `{}`: update this one", path.display())));
    }
    serde_json::from_value(value).map_err(|error| wrong(error.to_string()))
}
