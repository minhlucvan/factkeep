//! A task as a folder of plain files, so that any agent program can work on it.

mod disk;
mod list;
mod pull;
mod push;
mod single;
mod words;

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use factkeep_contract::wire::Refusal;
use factkeep_contract::{Key, Record, Version};

pub use disk::Trouble;
pub use list::{From, List};
pub use pull::Pulled;
pub use push::{Changes, Sent, Stray};
pub use single::{made, save};

use crate::files::Hash;
use crate::shapes::{Held, Push, Pushed};

/// The largest file that is brought or sent.
pub const LARGEST: u64 = 100 * 1024 * 1024;

/// What a workspace needs from the place where the tasks are, here or on a server.
pub trait Desk {
    /// These versions, or the newest where none is given. `None` where there is nothing.
    fn records(&self, wanted: &[(Key, Option<Version>)]) -> Result<Vec<Option<Record>>, Box<Refusal>>;
    /// Whether this file is there.
    fn has(&self, file: &Hash) -> Result<bool, Box<Refusal>>;
    /// Gives a file. Its bytes are checked against its hash there.
    fn send(&self, file: &Hash, size: u64, from: &mut dyn Read) -> Result<(), Box<Refusal>>;
    /// Brings a file. Its bytes are checked against its hash here.
    fn fetch(&self, file: &Hash, into: &mut dyn Write) -> Result<(), Box<Refusal>>;
    /// Writes everything in one commit, or nothing.
    fn push(&self, push: &Push) -> Result<Pushed, Box<Refusal>>;
}

/// Why a pull or a push stopped.
#[derive(Debug, thiserror::Error)]
pub enum Stopped {
    /// Something in the folder must be put right first.
    #[error("{0}")]
    Folder(String),
    /// A file could not be read or written.
    #[error(transparent)]
    Disk(#[from] Trouble),
    /// Artifacts moved since they were pulled. Nothing was written, and the other versions are in the folder.
    #[error("someone else was first, and nothing was written. {}", asides(.0))]
    Moved(Vec<Aside>),
    /// The place where the tasks are refused.
    #[error("{}", .0.message)]
    Desk(Box<Refusal>),
}

/// The version of someone else, beside the file of the agent.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aside {
    /// The artifact.
    pub key: Key,
    /// The version that is there now.
    pub version: Version,
    /// Where it was put.
    pub path: String,
    /// The file of the agent.
    pub beside: String,
}

fn asides(all: &[Aside]) -> String {
    let one = |aside: &Aside| {
        let Aside { key, version, path, beside } = aside;
        format!(
            "Version {} of `{key}` is in `{path}`: put what matters from it into `{beside}`, move it into \
             `scratch/` or delete it, and push again",
            version.0
        )
    };
    all.iter().map(one).collect::<Vec<_>>().join(". ")
}

impl Stopped {
    /// A word that does not change between releases.
    pub fn code(&self) -> &str {
        match self {
            Self::Folder(_) => "folder",
            Self::Disk(_) => "disk",
            Self::Moved(_) => "conflict",
            Self::Desk(refusal) => &refusal.code,
        }
    }
}

impl std::convert::From<Box<Refusal>> for Stopped {
    fn from(refusal: Box<Refusal>) -> Self {
        Self::Desk(refusal)
    }
}

/// A folder with a task. While one is open, no other program can open it.
#[derive(Debug)]
pub struct Workspace {
    disk: disk::Disk,
    list: List,
    /// The version of the task that the work follows, if a person changed it since the claim.
    words: Option<Version>,
    /// The version of the page of the task that it follows, if a person changed that since the claim.
    order: Option<Version>,
}

impl Workspace {
    /// Opens a folder that was pulled before.
    pub fn open(root: &Path) -> Result<Self, Stopped> {
        let disk = disk::Disk::open(root)?;
        let list = disk.list()?.ok_or_else(|| {
            Stopped::Folder(format!("`{}` holds no task: go to the folder that `pull` made", root.display()))
        })?;
        Ok(Self { disk, list, words: None, order: None })
    }

    /// Says that the work follows this version of the task, and of its page, which a person changed since the claim.
    pub fn follow(&mut self, words: Option<Version>, order: Option<Version>) {
        (self.words, self.order) = (words, order);
    }

    /// The folder of a task that holds this one, if there is one, and where its task came from. It asks for no
    /// lock, so it also answers while another program works there.
    pub fn around(folder: &Path) -> Result<Option<(PathBuf, List)>, Stopped> {
        for folder in folder.ancestors() {
            if let Some(list) = disk::Disk::unlocked(folder).list()? {
                return Ok(Some((folder.to_owned(), list)));
            }
        }
        Ok(None)
    }

    /// Where it is.
    pub fn root(&self) -> PathBuf {
        self.disk.root().to_owned()
    }

    /// The task, and the claim to name in requests about it.
    pub fn held(&self) -> &Held {
        &self.list.held
    }

    /// Whether the task was finished from here.
    pub fn is_finished(&self) -> bool {
        self.list.finished
    }

    /// Notes a new claim of the same task, such as after `renew`.
    pub fn hold(&mut self, held: Held) -> Result<(), Stopped> {
        self.list.held = held;
        self.disk.save(&self.list)
    }
}
