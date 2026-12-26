use std::fs::{self, File, Metadata, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use tempfile::NamedTempFile;

use super::{List, Stopped};
use crate::files::{FilesError, Hash, Kept};

const LIST: &str = ".factkeep.task.json";
const LOCK: &str = ".factkeep.lock";
/// Where files wait until they are whole.
const COMING: &str = ".factkeep.tmp";

/// A file of the folder that could not be read or written.
#[derive(Debug, thiserror::Error)]
#[error("`{path}`: {error}. Look at its rights and the free space, then try again")]
pub struct Trouble {
    path: String,
    error: io::Error,
}

/// A folder that this program alone uses. Every path is relative and has `/`, and none is followed through a link.
#[derive(Debug)]
pub(super) struct Disk {
    root: PathBuf,
    _lock: Option<File>,
}

pub(super) fn trouble(path: &str) -> impl Fn(io::Error) -> Stopped + '_ {
    move |error| Stopped::Disk(Trouble { path: path.to_owned(), error })
}

fn missing(error: &io::Error) -> bool {
    matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory)
}

/// Remembers why a write failed, because whoever fetches a file sees only that it did.
pub(super) struct Watched<'a> {
    pub into: &'a mut dyn Write,
    pub room: u64,
    pub failed: Option<io::Error>,
}

impl Write for Watched<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() as u64 > self.room {
            return Err(io::Error::other("there are more bytes than were announced"));
        }
        let result = self.into.write(bytes);
        match &result {
            Ok(count) => self.room -= *count as u64,
            Err(error) if error.kind() != io::ErrorKind::Interrupted => {
                self.failed = Some(io::Error::new(error.kind(), error.to_string()));
            }
            Err(_) => {}
        }
        result
    }

    fn flush(&mut self) -> io::Result<()> {
        self.into.flush()
    }
}

impl Disk {
    pub fn open(root: &Path) -> Result<Self, Stopped> {
        let shown = root.display().to_string();
        let lock = root.join(LOCK);
        if fs::symlink_metadata(&lock).is_ok_and(|lock| !lock.is_file()) {
            return Err(Stopped::Folder(format!("`{LOCK}` is not a file: delete it")));
        }
        // Windows locks no file that is open only to append.
        let lock =
            File::options().read(true).create(true).append(true).open(lock).map_err(trouble(&shown))?;
        match lock.try_lock() {
            Ok(()) => Ok(Self { root: root.to_owned(), _lock: Some(lock) }),
            Err(TryLockError::WouldBlock) => Err(Stopped::Folder(format!(
                "another program pulls or pushes in `{shown}` now: wait until it has ended"
            ))),
            Err(TryLockError::Error(error)) => Err(trouble(&shown)(error)),
        }
    }

    /// A folder that others may use too: only to read, or to write what gets its name at once.
    pub fn unlocked(root: &Path) -> Self {
        Self { root: root.to_owned(), _lock: None }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Whether there is nothing in it but what this module put there.
    pub fn is_empty(&self) -> Result<bool, Stopped> {
        Ok(self.names("")?.iter().all(|name| name == LOCK || name == COMING))
    }

    pub fn list(&self) -> Result<Option<List>, Stopped> {
        let Some(text) = self.read(LIST)? else { return Ok(None) };
        let list = serde_json::from_slice(&text);
        list.map(Some).map_err(|error| {
            Stopped::Folder(format!("`{LIST}` cannot be read: {error}. Pull the task into another folder"))
        })
    }

    pub fn save(&self, list: &List) -> Result<(), Stopped> {
        let text = serde_json::to_vec_pretty(list).map_err(|error| trouble(LIST)(error.into()))?;
        self.write(LIST, true, &mut |into| into.write_all(&text).map_err(trouble(LIST)))
    }

    /// What is at a path, or nothing. A link anywhere on the way is refused.
    pub fn at(&self, path: &str) -> Result<Option<Metadata>, Stopped> {
        let mut place = self.root.clone();
        let mut found = None;
        let mut walked = String::new();
        for part in path.split('/') {
            place.push(part);
            walked = if walked.is_empty() { part.to_owned() } else { format!("{walked}/{part}") };
            match fs::symlink_metadata(&place) {
                Ok(is) if is.is_symlink() => return Err(linked(&walked)),
                Ok(is) => found = Some(is),
                Err(error) if missing(&error) => return Ok(None),
                Err(error) => return Err(trouble(&walked)(error)),
            }
        }
        Ok(found)
    }

    /// Opens a file. `None` where there is none.
    pub fn file(&self, path: &str) -> Result<Option<File>, Stopped> {
        let Some(seen) = self.at(path)? else { return Ok(None) };
        if !seen.is_file() {
            return Err(Stopped::Folder(format!("`{path}` is not a file: move it out of the folder")));
        }
        let file = match File::open(self.root.join(path)) {
            Err(error) if missing(&error) => return Ok(None),
            file => file.map_err(trouble(path))?,
        };
        // A link may have been put there since it was looked at.
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let open = file.metadata().map_err(trouble(path))?;
            if (open.dev(), open.ino()) != (seen.dev(), seen.ino()) {
                return Err(Stopped::Folder(format!("`{path}` changed at this moment: try again")));
            }
        }
        Ok(Some(file))
    }

    pub fn read(&self, path: &str) -> Result<Option<Vec<u8>>, Stopped> {
        let Some(mut file) = self.file(path)? else { return Ok(None) };
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(trouble(path))?;
        Ok(Some(bytes))
    }

    /// The hash of a file, or `None` where there is none.
    pub fn hash(&self, path: &str, limit: u64) -> Result<Option<Kept>, Stopped> {
        let Some(mut file) = self.file(path)? else { return Ok(None) };
        match Hash::copy(&mut file, &mut io::sink(), limit) {
            Ok(kept) => Ok(Some(kept)),
            Err(FilesError::Reading(error) | FilesError::Writing(error)) => Err(trouble(path)(error)),
            Err(error) => Err(Stopped::Folder(format!("`{path}`: {error}"))),
        }
    }

    /// The names in a folder, in order. One that is no text is refused.
    pub fn names(&self, folder: &str) -> Result<Vec<String>, Stopped> {
        let place = if folder.is_empty() { self.root.clone() } else { self.root.join(folder) };
        let mut names = Vec::new();
        for one in fs::read_dir(place).map_err(trouble(folder))? {
            let name = one.map_err(trouble(folder))?.file_name();
            names.push(name.into_string().map_err(|name| {
                Stopped::Folder(format!("the name of `{folder}/{}` is no text: rename it", name.display()))
            })?);
        }
        names.sort();
        Ok(names)
    }

    /// Every file below a folder, by its path from there. Links and devices are refused.
    pub fn files(&self, folder: &str) -> Result<Vec<String>, Stopped> {
        let mut found = Vec::new();
        let mut open = vec![String::new()];
        while let Some(inner) = open.pop() {
            for name in self.names(format!("{folder}/{inner}").trim_end_matches('/'))? {
                let path = format!("{inner}{name}");
                match self.at(&format!("{folder}/{path}"))? {
                    Some(is) if is.is_dir() => open.push(path + "/"),
                    Some(is) if is.is_file() => found.push(path),
                    Some(_) => {
                        return Err(Stopped::Folder(format!("`{folder}/{path}` is not a file: remove it")));
                    }
                    None => {}
                }
            }
        }
        found.sort();
        Ok(found)
    }

    /// Makes a folder and those above it.
    pub fn folder(&self, path: &str) -> Result<(), Stopped> {
        for end in path.match_indices('/').map(|(end, _)| end).chain([path.len()]) {
            let folder = &path[..end];
            match self.at(folder)? {
                Some(is) if is.is_dir() => {}
                Some(_) => {
                    return Err(Stopped::Folder(format!(
                        "`{folder}` is a file, and a folder must be there: move it"
                    )));
                }
                None => fs::create_dir(self.root.join(folder)).map_err(trouble(folder))?,
            }
        }
        Ok(())
    }

    /// Writes a file, which gets its name only when it is whole. Without `over`, nothing may be there.
    pub fn write(
        &self,
        path: &str,
        over: bool,
        fill: &mut dyn FnMut(&mut dyn Write) -> Result<(), Stopped>,
    ) -> Result<(), Stopped> {
        self.folder(COMING)?;
        let mut coming = NamedTempFile::new_in(self.root.join(COMING)).map_err(trouble(path))?;
        fill(&mut coming)?;
        coming.as_file().sync_all().map_err(trouble(path))?;
        if let Some((folder, _)) = path.rsplit_once('/') {
            self.folder(folder)?;
        }
        self.at(path)?;
        let place = self.root.join(path);
        let named = if over { coming.persist(place) } else { coming.persist_noclobber(place) };
        named.map(|_| ()).map_err(|failed| trouble(path)(failed.error))
    }

    /// Removes a file, and the folders above it that are then empty.
    pub fn remove(&self, path: &str) -> Result<(), Stopped> {
        fs::remove_file(self.root.join(path)).map_err(trouble(path))?;
        let mut folder = path;
        while let Some((above, _)) = folder.rsplit_once('/') {
            // It fails if something is in it, and then it stays.
            if fs::remove_dir(self.root.join(above)).is_err() {
                break;
            }
            folder = above;
        }
        Ok(())
    }

    /// Clears what a stopped program left half written.
    pub fn tidy(&self) {
        fs::remove_dir_all(self.root.join(COMING)).ok();
    }
}

fn linked(path: &str) -> Stopped {
    Stopped::Folder(format!("`{path}` is a link, and links are not followed: put the file itself there"))
}
