//! Reads and writes files without following links or losing what was there.

use std::fs::{self, File, TryLockError};
use std::io::{self, ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use factkeep_contract::StoreError;

use crate::git::{COMMITTING, Git, failed};

/// How long to wait for another program that uses the store. A commit runs hooks, which can be slow.
const PATIENCE: Duration = Duration::from_secs(60);

/// Reads a real file. A link, a folder or nothing gives `None`.
pub fn read(path: &Path) -> Result<Option<Vec<u8>>, StoreError> {
    let unreadable = |error| failed(format!("{} cannot be read: {error}", path.display()));
    match fs::symlink_metadata(path) {
        Ok(about) if about.is_file() => match fs::read(path) {
            Ok(content) => Ok(Some(content)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(unreadable(error)),
        },
        Ok(_) => Ok(None),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Ok(None),
        Err(error) => Err(unreadable(error)),
    }
}

/// Refuses a path that would leave the vault through a link or enter another repository.
pub fn check_folders(root: &Path, path: &str) -> Result<(), StoreError> {
    let mut folder = root.to_owned();
    for part in path.split('/').rev().skip(1).collect::<Vec<_>>().into_iter().rev() {
        folder.push(part);
        let shown = folder.display();
        match fs::symlink_metadata(&folder) {
            Ok(about) if about.is_symlink() => {
                return Err(failed(format!(
                    "{shown} is a symbolic link, and the store never writes through one: use another key"
                )));
            }
            Ok(about) if !about.is_dir() => {
                return Err(failed(format!(
                    "{shown} is a file, so no folder can be made there: use another key"
                )));
            }
            Ok(_) if folder.join(".git").exists() => {
                return Err(failed(format!(
                    "{shown} is a repository of its own: open a store there instead"
                )));
            }
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(failed(format!("{shown} cannot be used: {error}"))),
        }
    }
    Ok(())
}

fn temporary(path: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    path.with_file_name(format!(".factkeep-{}-{number}.tmp", std::process::id()))
}

/// Whether something failed because the disk is full: its words say so, or a small file cannot be written either.
pub fn is_full(reason: &str, try_room: impl FnOnce() -> io::Result<()>) -> bool {
    reason.contains("No space left on device")
        || try_room().is_err_and(|error| error.kind() == ErrorKind::StorageFull)
}

/// Writes 1 MB beside the files of Git and removes it. The standard library cannot ask how much room there is.
pub fn try_room(git: &Git) -> io::Result<()> {
    let path = temporary(&git.dir.join("room"));
    let mut file = File::options().write(true).create_new(true).open(&path)?;
    let tried = file.write_all(&vec![0; 1 << 20]).and_then(|()| file.sync_all());
    drop(file);
    fs::remove_file(&path)?;
    tried
}

/// Removes what a killed program left beside its files.
pub fn remove_temporary(folder: &Path, process: u32) {
    let begins = format!(".factkeep-{process}-");
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(&begins) && name.ends_with(".tmp") {
            fs::remove_file(entry.path()).ok();
        }
    }
}

/// Puts new content in place in one step. Without `old` the file must not exist yet; with it, it must still hold that.
pub fn write(path: &Path, old: Option<&[u8]>, new: &[u8]) -> Result<(), StoreError> {
    let shown = path.display();
    let unwritable = |error: std::io::Error| failed(format!("{shown} cannot be written: {error}"));
    let taken =
        || failed(format!("{shown} is already there and is not this fact: move it or use another key"));
    let temporary = temporary(path);
    let placed = (|| {
        let mut file = File::options().write(true).create_new(true).open(&temporary).map_err(unwritable)?;
        file.write_all(new).and_then(|()| file.sync_all()).map_err(unwritable)?;
        drop(file);
        let Some(old) = old else {
            // Linking, unlike renaming, never replaces a file that appeared meanwhile.
            return match fs::hard_link(&temporary, path) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => Err(taken()),
                // Some file systems have no hard links.
                Err(_) => match File::options().write(true).create_new(true).open(path) {
                    Ok(mut file) => file.write_all(new).and_then(|()| file.sync_all()).map_err(unwritable),
                    Err(error) if error.kind() == ErrorKind::AlreadyExists => Err(taken()),
                    Err(error) => Err(unwritable(error)),
                },
            };
        };
        let about = fs::symlink_metadata(path).map_err(unwritable)?;
        if about.permissions().readonly() {
            return Err(failed(format!("{shown} is read-only: allow writing to it first")));
        }
        fs::set_permissions(&temporary, about.permissions()).map_err(unwritable)?;
        if read(path)?.as_deref() != Some(old) {
            return Err(failed(format!("{shown} was edited just now: commit the edit, then try again")));
        }
        fs::rename(&temporary, path).map_err(unwritable)
    })();
    // After a rename there is nothing left to remove.
    fs::remove_file(&temporary).ok();
    placed
}

/// Gives a file a second name, without another copy of what is in it. `false` if this file system cannot.
fn link(from: &Path, to: &Path) -> Result<bool, StoreError> {
    match fs::hard_link(from, to) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Err(failed(format!(
            "{} is already there and is not this fact: move it or use another key",
            to.display()
        ))),
        Err(_) => Ok(false),
    }
}

/// Removes a file if it still holds this. It is taken aside first, so an edit at the same moment is not lost.
fn take_away(path: &Path, content: &[u8]) -> Result<(), StoreError> {
    let shown = path.display();
    let stuck = |error: std::io::Error| failed(format!("{shown} cannot be moved: {error}"));
    let aside = temporary(path);
    fs::rename(path, &aside).map_err(stuck)?;
    if read(&aside)?.as_deref() == Some(content) {
        return fs::remove_file(&aside).map_err(stuck);
    }
    // Linking never replaces a file that appeared meanwhile. Then both stay.
    if link(&aside, path).is_ok_and(|linked| linked) {
        fs::remove_file(&aside).ok();
    } else if !path.exists() {
        fs::rename(&aside, path).map_err(stuck)?;
    }
    Err(failed(format!("{shown} was edited just now: commit the edit, then try again")))
}

/// A file as a commit found it and as it left it. `None` where there was none.
struct Done {
    path: PathBuf,
    old: Option<Vec<u8>>,
    new: Option<Vec<u8>>,
    /// Who may do what with a file that was taken away.
    permissions: Option<fs::Permissions>,
}

/// Remembers what a commit did to the files, so that all of it can be undone.
#[derive(Default)]
pub struct Undo {
    files: Vec<Done>,
    folders: Vec<PathBuf>,
}

impl Undo {
    pub fn write(
        &mut self,
        root: &Path,
        path: &str,
        old: Option<&[u8]>,
        new: &[u8],
    ) -> Result<(), StoreError> {
        let full = root.join(path);
        self.make_folders(root, &full)?;
        write(&full, old, new)?;
        self.files.push(Done {
            path: full,
            old: old.map(<[u8]>::to_vec),
            new: Some(new.to_vec()),
            permissions: None,
        });
        Ok(())
    }

    /// Gives the file with a note another name, and never writes over one that is there.
    pub fn rename(
        &mut self,
        root: &Path,
        (from, to): (&str, &str),
        old: &[u8],
        new: &[u8],
    ) -> Result<(), StoreError> {
        let (from, full) = (root.join(from), root.join(to));
        self.make_folders(root, &full)?;
        let about = fs::symlink_metadata(&from)
            .map_err(|error| failed(format!("{} cannot be moved: {error}", from.display())))?;
        let permissions = about.permissions();
        if old != new && permissions.readonly() {
            return Err(failed(format!("{} is read-only: allow writing to it first", from.display())));
        }
        if old != new || !link(&from, &full)? {
            write(&full, None, new)?;
            // Who may read it is no part of the words, so a system without it goes on.
            fs::set_permissions(&full, permissions.clone()).ok();
        }
        self.files.push(Done { path: full, old: None, new: Some(new.to_vec()), permissions: None });
        take_away(&from, old)?;
        let permissions = Some(permissions);
        self.files.push(Done { path: from, old: Some(old.to_vec()), new: None, permissions });
        Ok(())
    }

    /// The commit is made. A folder that a note left goes if nothing else is in it.
    pub fn keep(self, root: &Path) {
        for file in self.files.iter().filter(|file| file.new.is_none()) {
            let above = file.path.ancestors().skip(1).take_while(|folder| *folder != root);
            above.take_while(|folder| fs::remove_dir(folder).is_ok()).for_each(drop);
        }
    }

    fn make_folders(&mut self, root: &Path, full: &Path) -> Result<(), StoreError> {
        let missing: Vec<_> =
            full.ancestors().skip(1).take_while(|folder| *folder != root && !folder.exists()).collect();
        for folder in missing.into_iter().rev() {
            match fs::create_dir(folder) {
                Ok(()) => self.folders.push(folder.to_owned()),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(failed(format!("{} cannot be made: {error}", folder.display()))),
            }
        }
        Ok(())
    }

    /// Puts everything back. If someone changed a file meanwhile, their content is kept in the Git folder.
    pub fn back(self, git: &Git) -> Result<Vec<PathBuf>, StoreError> {
        let mut kept = Vec::new();
        let mut failure = None;
        for Done { path, old, new, permissions } in self.files.into_iter().rev() {
            let restore = || {
                let now = read(&path)?;
                if let Some(now) = now.as_ref().filter(|now| new.as_ref() != Some(*now)) {
                    kept.push(keep(git, &path, now)?);
                }
                let failure = |error| failed(format!("{} could not be put back: {error}", path.display()));
                match (&old, &now) {
                    (None, None) => Ok(()),
                    (None, Some(_)) => fs::remove_file(&path).map_err(failure),
                    (Some(old), now) => {
                        write(&path, now.as_deref(), old)?;
                        permissions.map_or(Ok(()), |old| fs::set_permissions(&path, old).map_err(failure))
                    }
                }
            };
            if let Err(error) = restore() {
                failure = Some(error);
            }
        }
        for folder in self.folders.into_iter().rev() {
            // A folder that someone else has used meanwhile is not empty, and stays.
            fs::remove_dir(folder).ok();
        }
        failure.map_or(Ok(kept), Err)
    }
}

fn keep(git: &Git, path: &Path, content: &[u8]) -> Result<PathBuf, StoreError> {
    let folder = git.dir.join("factkeep-kept");
    let unkept = |error: std::io::Error| failed(format!("{} cannot be used: {error}", folder.display()));
    fs::create_dir_all(&folder).map_err(unkept)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    for number in 1.. {
        let copy = folder.join(format!("{number}-{name}"));
        match File::options().write(true).create_new(true).open(&copy) {
            Ok(mut file) => {
                file.write_all(content).map_err(unkept)?;
                return Ok(copy);
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(unkept(error)),
        }
    }
    Err(failed(format!("{} is full", folder.display())))
}

/// Whether this is a hook that Git runs for a commit of ours.
pub fn inside_own_commit(git: &Git) -> bool {
    std::env::var_os(COMMITTING).is_some_and(|dir| Path::new(&dir) == git.dir)
}

/// Lets several programs read, as long as none writes. `None` if there is nothing to hold.
pub fn lock_shared(git: &Git) -> Result<Option<File>, StoreError> {
    if inside_own_commit(git) {
        return Ok(None);
    }
    let path = git.dir.join("factkeep.lock");
    let file = File::options().read(true).write(true).create(true).truncate(false).open(&path);
    // A folder we may only read has no writers of ours either.
    let Ok(file) = file.or_else(|_| File::open(&path)) else { return Ok(None) };
    wait(&path, || file.try_lock_shared())?;
    Ok(Some(file))
}

/// Keeps every other program out until the file is dropped.
pub fn lock(git: &Git) -> Result<File, StoreError> {
    if inside_own_commit(git) {
        return Err(failed(
            "a Git hook cannot write to the store while the store commits: write after the commit",
        ));
    }
    let path = git.dir.join("factkeep.lock");
    let file = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(|error| failed(format!("{} cannot be used: {error}", path.display())))?;
    wait(&path, || file.try_lock())?;
    Ok(file)
}

fn wait(path: &Path, mut attempt: impl FnMut() -> Result<(), TryLockError>) -> Result<(), StoreError> {
    let started = Instant::now();
    loop {
        match attempt() {
            Ok(()) => return Ok(()),
            Err(TryLockError::WouldBlock) if started.elapsed() < PATIENCE => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(TryLockError::WouldBlock) => {
                return Err(failed(
                    "another program is still writing to this store: try again when it is done",
                ));
            }
            Err(TryLockError::Error(error)) => {
                return Err(failed(format!("{} cannot be locked: {error}", path.display())));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_disk_is_told_by_the_words_or_by_trying() {
        let silent = "error: update_ref failed for ref 'HEAD': couldn't set 'refs/heads/main'";
        assert!(is_full(silent, || Err(ErrorKind::StorageFull.into())));
        assert!(!is_full(silent, || Err(ErrorKind::PermissionDenied.into())));
        assert!(!is_full(silent, || Ok(())));
        assert!(is_full("fatal: unable to write: No space left on device", || Ok(())));
    }
}
