//! Takes back what a killed program left of a commit that was not made.
//!
//! Before a commit changes a file, it writes down here what it is going to put there. A commit that ends takes the
//! list away. So if there is one and the store is free, its writer is gone.

use std::collections::HashMap;
use std::fs::{self, File};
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
    /// What the commit puts on disk. Only a file that holds exactly this is taken back. `None` for one that it takes
    /// away, because its note moves.
    content: Option<String>,
}

fn place(git: &Git) -> PathBuf {
    git.dir.join("factkeep-writing.json")
}

/// Says what a commit is about to put on disk. Only call this with the lock of the store.
pub fn begin<'a>(
    git: &Git,
    plans: impl Iterator<Item = (&'a str, Option<&'a [u8]>)>,
) -> Result<(), StoreError> {
    let written = |(path, content): (&str, Option<&[u8]>)| Written {
        path: path.to_owned(),
        content: content.map(|content| String::from_utf8_lossy(content).into_owned()),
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
///
/// Says what Git said if someone else holds its index, for example a `git add` of a person. Then no file is touched,
/// and trying again can help.
pub fn take_back(root: &Path, git: &Git, lock: &File) -> Result<Option<String>, StoreError> {
    let Some(text) = files::read(&place(git))? else { return Ok(None) };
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
        let on_disk: Vec<Option<Vec<u8>>> =
            open.iter().map(|file| files::read(&root.join(&file.path))).collect::<Result<_, _>>()?;
        // As we left it: with our content, or gone.
        let is_ours = |file: &Written, on_disk: &Option<Vec<u8>>| {
            on_disk.as_deref() == file.content.as_deref().map(str::as_bytes)
        };
        // One program names all files that still hold what we wrote. Only the others need one each.
        let same: Vec<&str> = open
            .iter()
            .zip(&on_disk)
            .filter(|(file, on_disk)| on_disk.is_some() && is_ours(file, on_disk))
            .map(|(file, _)| file.path.as_str())
            .collect();
        let names: HashMap<&str, String> = same.iter().copied().zip(git.hashes(&same, false)?).collect();
        let mut ours = Vec::new();
        for file in &open {
            let staged = staged.get(&file.path);
            let is_staged = match (&file.content, staged) {
                (None, None) => true,
                (None, Some(_)) | (Some(_), None) => false,
                (Some(content), Some(staged)) => {
                    names.get(file.path.as_str()) == Some(staged)
                        || *staged == git.hash(content.replace("\r\n", "\n").as_bytes())?
                        || *staged == git.hash(content.as_bytes())?
                }
            };
            if is_staged {
                ours.push(file.path.as_str());
            }
        }
        if let Some(reason) = git.unstage(lock, &ours)? {
            return Ok(Some(reason));
        }
        let recorded = git.staged(&paths)?;
        let mut lost = Vec::new();
        for (file, on_disk) in open.iter().zip(&on_disk) {
            let full = root.join(&file.path);
            if !is_ours(file, on_disk) {
                continue;
            }
            if recorded.contains_key(&file.path) {
                lost.push(file.path.as_str());
                continue;
            }
            if file.content.is_none() {
                continue;
            }
            fs::remove_file(&full)
                .map_err(|error| failed(format!("{} cannot be removed: {error}", full.display())))?;
            // Only a folder that is empty goes.
            let above = full.ancestors().skip(1).take_while(|folder| *folder != root);
            above.take_while(|folder| fs::remove_dir(folder).is_ok()).for_each(drop);
        }
        git.put_back(lock, &lost)?;
    }
    for file in &journal.files {
        files::remove_temporary(root.join(&file.path).parent().unwrap_or(root), journal.process);
    }
    files::remove_temporary(&git.dir, journal.process);
    end(git);
    Ok(None)
}
