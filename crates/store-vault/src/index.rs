//! Holds Git's index while a commit is made, so that no one can commit from an old one.
//!
//! `git commit` moves the branch first and replaces the index second. A person who starts a commit in between has
//! our commit as the last one and an index without our notes, and so takes the notes out again. Here the index has
//! the notes before the branch does, and Git's own lock is held until both agree.

use std::fs::{self, File};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use factkeep_contract::StoreError;

use crate::git::{Git, failed};

/// What our lock holds, so that one left by a program that was stopped can be told from Git's.
const MARK: &[u8] = b"factkeep\n";

pub struct Index {
    /// The one that everyone reads.
    shown: PathBuf,
    /// Where our own commit works. Git locks this one itself.
    pub ours: PathBuf,
    /// The index as it was, if there was one.
    old: PathBuf,
    lock: PathBuf,
    is_shown: bool,
    held: bool,
}

impl Index {
    /// Takes Git's lock. `None` while someone else has it. Only call this with the lock of the store.
    pub fn hold(git: &Git) -> Result<Option<Self>, StoreError> {
        let at = |name: &str| git.dir.join(name);
        let lock = at("index.lock");
        Self::forget(git)?;
        let marked = at("factkeep-index-mark");
        fs::write(&marked, MARK).map_err(|error| broken(&marked, &error))?;
        // A link has our mark from the start, so a kill never leaves a lock that nobody knows as ours.
        match fs::hard_link(&marked, &lock) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::AlreadyExists => return Ok(None),
            // Some file systems have no hard links.
            Err(_) => match File::options().write(true).create_new(true).open(&lock) {
                Ok(mut file) => file.write_all(MARK).map_err(|error| broken(&lock, &error))?,
                Err(error) if error.kind() == ErrorKind::AlreadyExists => return Ok(None),
                Err(error) => return Err(broken(&lock, &error)),
            },
        }
        let index = Self {
            shown: at("index"),
            ours: at("factkeep-index"),
            old: at("factkeep-index-old"),
            lock,
            is_shown: false,
            held: true,
        };
        remove(&at("factkeep-index.lock"))?;
        copy(&index.shown, &index.ours)?;
        copy(&index.shown, &index.old)?;
        Ok(Some(index))
    }

    /// Takes away a lock of ours whose program is gone. Only call this with the lock of the store.
    pub fn forget(git: &Git) -> Result<(), StoreError> {
        let lock = git.dir.join("index.lock");
        if fs::read(&lock).is_ok_and(|content| content == MARK) { remove(&lock) } else { Ok(()) }
    }

    /// Lets everyone see what is in ours. Nobody can commit it, because we hold the lock.
    pub fn show(&mut self) -> Result<(), StoreError> {
        let next = self.ours.with_extension("next");
        copy(&self.ours, &next)?;
        fs::rename(&next, &self.shown).map_err(|error| broken(&self.shown, &error))?;
        self.is_shown = true;
        Ok(())
    }

    /// The commit was made: a hook may have changed more in ours.
    pub fn keep(mut self) -> Result<(), StoreError> {
        self.show()?;
        self.release()
    }

    /// The commit was not made.
    pub fn back(mut self) -> Result<(), StoreError> {
        self.restore()?;
        self.release()
    }

    fn restore(&mut self) -> Result<(), StoreError> {
        if !std::mem::take(&mut self.is_shown) {
            return Ok(());
        }
        match fs::rename(&self.old, &self.shown) {
            Err(error) if error.kind() == ErrorKind::NotFound => remove(&self.shown),
            done => done.map_err(|error| broken(&self.shown, &error)),
        }
    }

    fn release(&mut self) -> Result<(), StoreError> {
        if !std::mem::take(&mut self.held) {
            return Ok(());
        }
        remove(&self.ours).ok();
        remove(&self.old).ok();
        remove(&self.lock)
    }
}

impl Drop for Index {
    fn drop(&mut self) {
        if self.held {
            self.restore().ok();
            self.release().ok();
        }
    }
}

/// Copies an index with its date: Git compares that with the dates of the files to see which it must read again.
fn copy(from: &Path, to: &Path) -> Result<(), StoreError> {
    let copied = || {
        fs::copy(from, to)?;
        File::options().write(true).open(to)?.set_modified(fs::metadata(from)?.modified()?)
    };
    match copied() {
        // A repository without a commit may have no index yet.
        Err(error) if error.kind() == ErrorKind::NotFound => remove(to),
        done => done.map_err(|error| broken(to, &error)),
    }
}

fn remove(path: &Path) -> Result<(), StoreError> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(broken(path, &error)),
        _ => Ok(()),
    }
}

fn broken(path: &Path, error: &std::io::Error) -> StoreError {
    failed(format!("{} cannot be used: {error}", path.display()))
}
