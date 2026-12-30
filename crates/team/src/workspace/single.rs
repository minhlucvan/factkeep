//! One artifact without a task: from the store into a new file or folder, and back.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use factkeep_contract::{Artifact, Body, Key, Mandate, Record};

use super::disk::{Disk, trouble};
use super::list::Is;
use super::pull::{fetch, lay_out};
use super::push::{Found, body, now, send};
use super::{Desk, Stopped};
use crate::artifact::heading;
use crate::mandates::{name_in_words, title_of_words};
use crate::names;
use crate::shapes::Made;

/// The folder of a path, and its last part as text.
fn split(path: &Path) -> Result<(PathBuf, String), Stopped> {
    let bad = || Stopped::Folder(format!("`{}` is not the name of a file or folder", path.display()));
    let name = path.file_name().and_then(|name| name.to_str()).ok_or_else(bad)?;
    let folder = path.parent().filter(|folder| !folder.as_os_str().is_empty()).unwrap_or(Path::new("."));
    Ok((folder.to_owned(), name.to_owned()))
}

/// Brings an artifact, or a fact as JSON, into a new file or folder. Without a place, it gets the last part of its
/// key as its name, in this folder. What is there is never replaced, and what is not whole gets no name.
pub fn save(desk: &dyn Desk, record: Record, into: Option<&Path>) -> Result<PathBuf, Stopped> {
    let path = names::path_of(&record.key);
    let (loose, entry) = lay_out(record)?;
    let is_folder = entry.kind == Is::Folder;
    let ending = if is_folder { "" } else { &loose.ending };
    let own = PathBuf::from(format!("{}{ending}", path.rsplit('/').next().unwrap_or_default()));
    let into = into.map_or(own, Path::to_owned);
    let shown = into.display().to_string();
    if into.symlink_metadata().is_ok() {
        return Err(Stopped::Folder(format!(
            "`{shown}` is there already, and nothing is replaced: name another place with --into"
        )));
    }
    let (folder, name) = split(&into)?;
    fs::create_dir_all(&folder).map_err(trouble(&folder.display().to_string()))?;
    // Beside its place, so that a move is enough at the end.
    let coming =
        tempfile::Builder::new().prefix(".factkeep-").tempdir_in(&folder).map_err(trouble(&shown))?;
    let disk = Disk::unlocked(coming.path());
    let mut sources = BTreeMap::new();
    let entry = loose.settle(entry, name.clone(), &mut sources);
    if is_folder {
        disk.folder(&name)?;
    }
    for file in &entry.files {
        if let Some(source) = sources.get(&file.path) {
            fetch(desk, &disk, &file.path, source, false)?;
        }
    }
    let whole = coming.path().join(&name);
    if is_folder {
        // This fails if someone has put something there meanwhile.
        fs::rename(whole, &into).map_err(trouble(&shown))?;
    } else {
        tempfile::TempPath::try_from_path(whole)
            .map_err(trouble(&shown))?
            .persist_noclobber(&into)
            .map_err(|failed| trouble(&shown)(failed.error))?;
    }
    Ok(into)
}

fn is_mandate(found: &Found) -> bool {
    found.kind == Is::Folder && Mandate::is_place(&found.key)
}

/// The first heading in the words of a mandate. If the words are as before, a person may have written another title since,
/// and that stays.
pub(super) fn mandate_title(
    disk: &Disk,
    found: &Found,
    body: &Body,
    before: Option<&Record>,
) -> Option<String> {
    let words = |body: &Body| match body {
        Body::Folder(files) => files.get(Mandate::WORDS).cloned(),
        _ => None,
    };
    let now = words(body).filter(|_| is_mandate(found))?;
    let old = before.and_then(|before| words(&Artifact::read(&before.fact)?.ok()?.body));
    if old == Some(now) {
        return None;
    }
    let text = disk.read(&format!("{}/{}", found.path, Mandate::WORDS)).ok()??;
    title_of_words(std::str::from_utf8(&text).ok()?)
}

/// Makes an artifact from a file or a folder, and sends its large files. `before` is the version that it changes.
pub fn made(
    desk: &dyn Desk,
    key: Key,
    path: &Path,
    title: Option<String>,
    before: Option<&Record>,
) -> Result<Made, Stopped> {
    // A `.` has no name of its own.
    let shown = path.display().to_string();
    let path = path.canonicalize().map_err(|error| {
        if error.kind() != std::io::ErrorKind::NotFound {
            return trouble(&shown)(error);
        }
        let swapped = Key::parse(&shown).is_ok() && Path::new(key.as_str()).exists();
        let hint = if swapped {
            format!("factkeep artifact put {shown} {key}")
        } else {
            format!("factkeep artifact put {key} PATH")
        };
        Stopped::Folder(format!(
            "there is no file or folder `{shown}`. The key comes first and then the path: `{hint}`"
        ))
    })?;
    let (folder, name) = split(&path)?;
    let disk = Disk::unlocked(&folder);
    let kind = if path.is_dir() { Is::Folder } else { Is::File };
    let files = now(&disk, &name, kind)?
        .ok_or_else(|| Stopped::Folder(format!("there are no files in `{}`", path.display())))?;
    let found = Found { path: name, kind, key, files };
    let body = body(&disk, &found)?;
    let old = before.and_then(|before| Artifact::read(&before.fact)?.ok());
    let (old_title, cites) = old.map(|old| (old.title, old.cites)).unwrap_or_default();
    let last = found.key.as_str().rsplit('/').next().unwrap_or_default().to_owned();
    let title = title
        .or_else(|| mandate_title(&disk, &found, &body, before))
        .or(Some(old_title).filter(|title| !title.is_empty()))
        .or_else(|| heading(&body))
        .unwrap_or_else(|| if is_mandate(&found) { name_in_words(&found.key) } else { last });
    let artifact = Artifact { title, body, cites, from_file: None, trashed: false, asks: None };
    send(desk, &disk, &found, &artifact)?;
    Ok(Made { key: found.key, saw: before.map(|before| before.version), artifact: artifact.to_value() })
}
