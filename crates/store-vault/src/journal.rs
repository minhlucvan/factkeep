//! Takes back what a killed program left of a commit that was not made.
//!
//! Before a commit changes a file, it writes down here what it is going to put there. A commit that ends takes the
//! list away. So if there is one and the store is free, its writer is gone.

use std::fs;
use std::path::{Path, PathBuf};

use factkeep_contract::StoreError;
use serde::{Deserialize, Serialize};

use crate::files;
use crate::git::{Git, failed};
use crate::index::Index;

#[derive(Serialize, Deserialize)]
struct Journal {
    /// The program that wrote, which is in the names of its temporary files.
    process: u32,
    files: Vec<Written>,
}

#[derive(Serialize, Deserialize)]
struct Written {
    path: String,
    /// What the commit puts on disk. Only a file that holds exactly this is taken back.
    content: String,
}

fn place(git: &Git) -> PathBuf {
    git.dir.join("factkeep-writing.json")
}

/// Says what a commit is about to put on disk. Only call this with the lock of the store.
pub fn begin<'a>(git: &Git, plans: impl Iterator<Item = (&'a str, &'a [u8])>) -> Result<(), StoreError> {
    let written = |(path, content): (&str, &[u8])| Written {
        path: path.to_owned(),
        content: String::from_utf8_lossy(content).into_owned(),
    };
    let journal = Journal { process: std::process::id(), files: plans.map(written).collect() };
    let (place, next) = (place(git), git.dir.join("factkeep-writing.next"));
    let unwritable = |error: std::io::Error| failed(format!("{} cannot be written: {error}", next.display()));
    let text = serde_json::to_vec(&journal).map_err(|error| failed(error.to_string()))?;
    fs::write(&next, text).map_err(unwritable)?;
    fs::rename(&next, place).map_err(unwritable)
}

/// The commit is made, or everything is back.
pub fn end(git: &Git) {
    // One that stays does no harm: what it lists is committed, or no longer on disk.
    fs::remove_file(place(git)).ok();
}

pub fn is_there(git: &Git) -> bool {
    place(git).exists()
}

/// Puts back each file that a killed program changed, unless Git has the change or someone else made another one.
/// Only call this with the lock of the store.
pub fn take_back(root: &Path, git: &Git) -> Result<(), StoreError> {
    let Some(text) = files::read(&place(git))? else { return Ok(()) };
    let wrong = |error: serde_json::Error| {
        failed(format!(
            "{} cannot be read: {error}. Look at `git status`, then delete it",
            place(git).display()
        ))
    };
    let journal: Journal = serde_json::from_slice(&text).map_err(wrong)?;
    Index::forget(git)?;
    let status = git.status()?;
    let open: Vec<&Written> =
        journal.files.iter().filter(|file| status.changed.contains_key(&file.path)).collect();
    if !open.is_empty() {
        let paths: Vec<&str> = open.iter().map(|file| file.path.as_str()).collect();
        let staged = git.staged(&paths)?;
        let mut ours = Vec::new();
        for file in &open {
            if staged.get(&file.path) == Some(&git.hash(file.content.replace("\r\n", "\n").as_bytes())?)
                || staged.get(&file.path) == Some(&git.hash(file.content.as_bytes())?)
            {
                ours.push(file.path.as_str());
            }
        }
        git.unstage(&ours)?;
        let recorded = git.staged(&paths)?;
        for file in &open {
            let full = root.join(&file.path);
            if files::read(&full)?.as_deref() != Some(file.content.as_bytes()) {
                continue;
            }
            if recorded.contains_key(&file.path) {
                git.put_back(&file.path)?;
                continue;
            }
            fs::remove_file(&full)
                .map_err(|error| failed(format!("{} cannot be removed: {error}", full.display())))?;
            // Only a folder that is empty goes.
            let above = full.ancestors().skip(1).take_while(|folder| *folder != root);
            above.take_while(|folder| fs::remove_dir(folder).is_ok()).for_each(drop);
        }
    }
    for file in &journal.files {
        files::remove_temporary(root.join(&file.path).parent().unwrap_or(root), journal.process);
    }
    end(git);
    Ok(())
}
