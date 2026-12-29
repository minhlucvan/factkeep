//! What stood in each file when a round last left it, and which version of its page it follows. It lies beside the settings of the person, never in the folder.
//!
//! If it is lost, nothing else is: files that equal their page are in step again, and a person is asked about others.

use std::collections::BTreeMap;
use std::fs::{self, File, TryLockError};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant, UNIX_EPOCH};

use factkeep_contract::{CommitId, Key, Record, Timestamp, Version};
use factkeep_core::{Counting, LeftIn};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Error;
use crate::disk::{Disk, hash};
use crate::error::failed;
use crate::looked::Looked;

const NAME: &str = "index.json";
const LOCK: &str = "lock";
/// Count it up when an older version of Factkeep could misread a newer index.
const FORMAT: u64 = 2;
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
    /// What was found in Office files.
    #[serde(default, skip_serializing_if = "Looked::is_empty")]
    pub looked: Looked,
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
    /// What the newest version says. `None` if it is in the trash.
    pub page: Option<Seen>,
    /// What stood in the file when a round last left it. Only this program writes it, so nobody in the space can make a
    /// file look unchanged.
    pub both: Option<Last>,
    /// The version that the file follows. `None` if there is news about the page, so that it must be found out again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follows: Option<Follows>,
    /// What this program is about to leave in the file. If a round is stopped between the file and the record, the next one
    /// knows by it that no person typed that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coming: Option<Last>,
    /// Two texts were joined and are about to become a new version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joining: Option<Joining>,
    /// Why nothing of this page may touch the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trouble: Option<String>,
    /// Where the page stands now, if that is no place of this part of the folder. Nothing goes from one to the other then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out: Option<Key>,
}

impl Known {
    pub fn new(key: Key, version: Option<Version>) -> Self {
        Self {
            key,
            version,
            page: None,
            both: None,
            follows: None,
            coming: None,
            joining: None,
            trouble: None,
            out: None,
        }
    }

    /// Whether a round left a file there.
    pub fn has_file(&self) -> bool {
        self.last().is_some()
    }

    /// The SHA-256 of what a round last left in the file.
    pub fn last(&self) -> Option<&String> {
        self.both.as_ref()?.sha256.as_ref()
    }

    /// What the newest version has.
    pub fn newest(&self) -> Option<&String> {
        self.page.as_ref().map(|page| &page.sha256)
    }

    /// The version that the file follows, with its text. `None` if it follows none, or if that is not known yet.
    pub fn counts(&self) -> Option<Counting<&String>> {
        match self.follows.as_ref()? {
            Follows::Newest => Some(Counting { text: self.newest(), version: self.version? }),
            Follows::Approved { version, sha256 } => {
                Some(Counting { text: sha256.as_ref(), version: *version })
            }
            Follows::Nothing => None,
        }
    }

    /// The same as [`Known::both`], for the rule of one file.
    pub fn left(&self) -> Option<LeftIn<&String>> {
        let last = self.both.as_ref()?;
        // If nobody knows who wrote it, it counts as typed.
        let is_ours = last.is_ours == Some(true);
        Some(LeftIn { text: last.sha256.as_ref(), version: last.version, is_ours })
    }
}

/// One version of a page and the SHA-256 of the file that it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Seen {
    pub version: Version,
    pub sha256: String,
}

/// What stood in a file when a round last left it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Last {
    /// The newest version of the page that has nothing which is missing in the file.
    pub version: Version,
    /// `None` if there was no file any more.
    pub sha256: Option<String>,
    /// Whether this program wrote it, or took the file away. A person or another computer did if not. An index of an
    /// older program does not say, and then the versions of the page are asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_ours: Option<bool>,
    /// The text itself, if it is no version of the page: a person typed it, and the page has it joined with something that
    /// waits. The next change is compared with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl Last {
    /// What a person typed, and what is a version of the page now. Or nobody knows who wrote it.
    pub fn typed(version: Version, sha256: Option<String>) -> Self {
        Self { version, sha256, is_ours: Some(false), text: None }
    }

    /// What this program wrote.
    pub fn ours(version: Version, sha256: Option<String>) -> Self {
        Self { is_ours: Some(true), ..Self::typed(version, sha256) }
    }
}

/// Which version of its page a file follows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Follows {
    /// Nobody ever approved the page, so it is the newest one.
    Newest,
    /// The newest version with a yes of a person or a mandate. Without a text it goes to the trash.
    Approved { version: Version, sha256: Option<String> },
    /// Every yes was taken back, or does not count where the page stands now.
    Nothing,
}

/// A text that is made of a file and its page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Joining {
    /// The SHA-256 of the text.
    pub page: String,
    /// That of the file that is in it.
    pub file: String,
    /// What stands in the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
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
    let mut value: Value = serde_json::from_str(text).map_err(|error| wrong(error.to_string()))?;
    if value["format"].as_u64().is_some_and(|format| format > FORMAT) {
        return Err(Error::Wrong(format!("a newer Factkeep made `{}`: update this one", path.display())));
    }
    if value["format"] == 1 {
        renew(&mut value);
    }
    serde_json::from_value(value).map_err(|error| wrong(error.to_string()))
}

/// Brings an index of format 1 to this one. It does not say which version a file follows, nor who wrote what stands in it,
/// so the first round finds out both.
fn renew(index: &mut Value) {
    index["format"] = FORMAT.into();
    for known in index["files"].as_object_mut().into_iter().flat_map(serde_json::Map::values_mut) {
        if let Some([page, file]) = known["joining"].as_array().map(Vec::as_slice) {
            known["joining"] = json!({"page": page, "file": file});
        }
        // Both sides were gone. Now it says by which version.
        if known["both"].is_null() && known["page"].is_null() && !known["version"].is_null() {
            known["both"] = json!({"version": known["version"], "sha256": null});
        }
    }
}
