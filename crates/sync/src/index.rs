//! What both sides had when they were last the same. It lies beside the settings of the person, never in the folder.
//!
//! If it is lost, nothing else is: files that equal their page are in step again, and a person is asked about others.

use std::collections::BTreeMap;
use std::fs::{self, File, TryLockError};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant, UNIX_EPOCH};

use factkeep_contract::{CommitId, Key, Record, Timestamp, Version};
use serde::{Deserialize, Serialize};

use crate::Error;
use crate::disk::{Disk, hash};
use crate::error::failed;

const NAME: &str = "index.json";
const LOCK: &str = "lock";
/// Count it up when an older version of Factkeep could misread a newer index.
const FORMAT: u64 = 1;
/// How long to wait for another round to end. Most take less.
const PATIENCE: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Index {
    format: u64,
    /// The folder and the space that this is about.
    pub root: String,
    pub space: String,
    /// The version of the rule when the space was last read. With another it must be read again from the start.
    pub rule: Option<Version>,
    /// The last commit of the space that was looked at.
    pub upto: CommitId,
    /// The newest thing that it saw there. If that is not there any more, the space has another history, and nothing else
    /// in this index is about it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stood: Option<Stood>,
    /// Each file or page, by its path in the folder.
    pub files: BTreeMap<String, Known>,
    /// Each page that gets no file, with the path that it says it has, and why. It is said again until the page changes.
    #[serde(default)]
    pub refused: BTreeMap<Key, (String, String)>,
    /// What was taken away or got another text not long ago, so that many small steps count as one large one.
    #[serde(default)]
    pub recent: Vec<Recent>,
    /// The mark of the folder that this file was made in. A copy elsewhere is not about the files there.
    #[serde(default)]
    pub mark: String,
}

/// One version or move of a fact, so that it is known again. A number alone is not enough: after a backup was brought back,
/// the space counts on from there, and gives the same numbers to other work.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Stood {
    /// Where the fact is read by its id, wherever it stands.
    pub fact: Key,
    pub commit: CommitId,
    /// When the space recorded that commit.
    pub at: Timestamp,
}

impl Stood {
    /// The last thing that happened to a fact. `None` if the store has not recorded it, as an open change in a vault.
    pub fn of(record: &Record) -> Option<Self> {
        let moved = record.addresses.iter().map(|address| (address.commit, address.moved_at));
        let (commit, at) = moved.fold((record.commit, record.recorded_at), Ord::max);
        Some(Self { fact: record.id.as_ref()?.address(), commit, at })
    }

    /// Whether it is in the history of its fact.
    pub fn is_in(&self, history: &[Record]) -> bool {
        let is_it = |commit, at| (commit, at) == (self.commit, self.at);
        history.iter().any(|record| {
            is_it(record.commit, record.recorded_at)
                || record.addresses.iter().any(|address| is_it(address.commit, address.moved_at))
        })
    }
}

/// One thing that was about to happen to a file or its page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Recent {
    pub what: What,
    pub path: String,
    /// In milliseconds.
    pub at: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum What {
    /// The page goes to the trash of the space.
    PageAway,
    /// The file goes to the trash of this computer.
    FileAway,
    /// The file gets another text from the space.
    Text,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Known {
    pub key: Key,
    /// The newest version, also if the page is in the trash.
    pub version: Option<Version>,
    /// What the page has now. `None` if it is in the trash.
    pub page: Option<Seen>,
    /// What both had last. Only this program writes it, so nobody in the space can make a file look unchanged.
    pub both: Option<Seen>,
    /// Two texts were joined and are about to become a new version: its SHA-256, and that of the file that is in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joining: Option<(String, String)>,
    /// Why nothing of this page may touch the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trouble: Option<String>,
    /// Where the page stands now, if that is no place of this part of the folder. Nothing goes from one to the other then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out: Option<Key>,
}

impl Known {
    pub fn new(key: Key, version: Option<Version>) -> Self {
        Self { key, version, page: None, both: None, joining: None, trouble: None, out: None }
    }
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
    pub fn open(state: &Path, disk: &Disk, space: &str) -> Result<Self, Error> {
        let root = &*disk.root().display().to_string();
        let shown = state.display().to_string();
        fs::create_dir_all(state).map_err(failed(&shown))?;
        if state.canonicalize().map_err(failed(&shown))?.starts_with(disk.root()) {
            return Err(Error::Wrong(
                "the index would lie in the folder itself: keep it somewhere else".into(),
            ));
        }
        // Windows locks no file that is open only to append.
        let lock = File::options().read(true).create(true).append(true).open(state.join(LOCK));
        let lock = lock.map_err(failed(&shown))?;
        let begun = Instant::now();
        loop {
            match lock.try_lock() {
                Ok(()) => break,
                Err(TryLockError::WouldBlock) if begun.elapsed() < PATIENCE => sleep(PATIENCE / 50),
                Err(TryLockError::WouldBlock) => {
                    return Err(Error::Wrong(
                        "another program keeps this folder in step now: wait until it has ended".into(),
                    ));
                }
                Err(TryLockError::Error(error)) => return Err(failed(&shown)(error)),
            }
        }
        let mark = mark_of(state).map_err(failed(&shown))?;
        let new = Index {
            format: FORMAT,
            root: root.into(),
            space: space.into(),
            mark: mark.clone(),
            ..Index::default()
        };
        let (index, saved) =
            read_from(state)?.map_or((new.clone(), None), |(index, text)| (index, Some(text)));
        if (&*index.root, &*index.space) != (root, space) {
            return Err(Error::Wrong(format!(
                "`{shown}` belongs to the folder `{}` and the space {}, not to `{root}` and {space}: give this \
                 folder another name",
                index.root, index.space
            )));
        }
        // The files beside a copy can be older than it. Then an old text would look like a change of a person.
        let index = if index.mark == mark { index } else { Index { recent: index.recent, ..new } };
        Ok(Self { state: state.to_owned(), index, saved, lock })
    }

    /// Forgets what both sides had, as if there was no index yet. What was taken away not long ago still counts.
    pub fn begin_anew(&mut self) {
        let Index { format, root, space, rule, recent, mark, .. } = std::mem::take(&mut self.index);
        self.index = Index { format, root, space, rule, recent, mark, ..Index::default() };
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

/// A text that a copy of this folder does not have.
fn mark_of(state: &Path) -> io::Result<String> {
    let is = fs::metadata(state)?;
    let made = is.created().ok().and_then(|made| made.duration_since(UNIX_EPOCH).ok());
    let made = made.map_or(0, |made| made.as_nanos());
    #[cfg(unix)]
    let number = std::os::unix::fs::MetadataExt::ino(&is);
    #[cfg(not(unix))]
    let number = 0;
    Ok(hash(format!("{number} {made}").as_bytes())[..16].to_owned())
}

impl Drop for Kept {
    fn drop(&mut self) {
        // A program that is being started at this moment has a copy of the open file, and would hold the lock on.
        self.lock.unlock().ok();
    }
}

/// The index in this folder of ours and its text, if there is one.
pub(crate) fn read_from(state: &Path) -> Result<Option<(Index, String)>, Error> {
    let path = state.join(NAME);
    match fs::read_to_string(&path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(failed(path.display().to_string())(error)),
        Ok(text) => Ok(Some((read(&text, &path)?, text))),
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
