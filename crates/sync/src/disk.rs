//! The folder of the person. Nothing is read or written through a link, and nothing is written over what changed.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, Metadata};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use factkeep_core::{FolderRule, Held, held_name, looks_like_a_key};
use sha2::{Digest, Sha256};

use crate::Error;
use crate::error::failed;
use crate::ignored::Ignored;

/// Where a new text waits until it is whole, beside its file. Only the program that holds the lock writes it.
const COMING: &str = ".factkeep-coming.tmp";
/// The largest file that is read. A larger one can be no page.
const MOST: u64 = 20 * 1024 * 1024;

pub(crate) struct Disk {
    root: PathBuf,
}

/// What stands in the parts of a rule.
#[derive(Debug, Default)]
pub(crate) struct Walk {
    pub files: BTreeSet<String>,
    /// What stays, and why. A folder stands for all below it.
    pub held: BTreeMap<String, String>,
}

/// How a write ended.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Wrote {
    Done,
    /// The file is not what it was, so it was left alone.
    Moved,
    /// The file or a folder above it is something that must not be written.
    Refused(String),
}

pub(crate) fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn missing(error: &io::Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
}

/// What is at a path: nothing, something, or a reason not to touch it.
enum At {
    Nothing,
    Something(Metadata),
    Behind(String),
}

impl Walk {
    fn hold(&mut self, path: &str, why: &impl ToString) {
        // The name itself can be the key.
        let path = if looks_like_a_key(path) {
            let above = path.rsplit_once('/').map_or("", |(above, _)| above);
            format!("{}/(a name that looks like a key)", if looks_like_a_key(above) { "…" } else { above })
        } else {
            path.to_owned()
        };
        self.held.insert(path, why.to_string());
    }

    /// Whether this file or a folder above it stays where it is.
    pub fn holds(&self, path: &str) -> bool {
        let above = path.match_indices('/').map(|(end, _)| &path[..end]);
        above.chain([path, "."]).any(|path| self.held.contains_key(path))
    }
}

impl Disk {
    pub fn open(root: &Path) -> Result<Self, Error> {
        let shown = root.display().to_string();
        let root = root.canonicalize().map_err(failed(&shown))?;
        if !root.is_dir() {
            return Err(Error::Wrong(format!("`{shown}` is no folder: name the folder")));
        }
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// What is at a path. Every folder on the way is looked at, because each can be a link.
    fn at(&self, path: &str) -> io::Result<At> {
        let mut place = self.root.clone();
        let mut found = At::Nothing;
        let count = path.split('/').count();
        for (number, name) in path.split('/').enumerate() {
            place.push(name);
            match fs::symlink_metadata(&place) {
                Ok(is) if is.is_symlink() => return Ok(At::Behind(Held::Link.to_string())),
                Ok(is) if number + 1 < count && !is.is_dir() => {
                    return Ok(At::Behind("a file stands where its folder must be".into()));
                }
                Ok(is) => found = At::Something(is),
                Err(error) if missing(&error) => return Ok(At::Nothing),
                Err(error) => return Err(error),
            }
        }
        Ok(found)
    }

    /// Finds the files in the parts of the rule. What cannot be read is held back, so it never counts as gone.
    pub fn walk(&self, rule: &FolderRule, ignored: &Ignored) -> Result<Walk, Error> {
        let mut walk = Walk::default();
        let mut has_rules = self.has(".gitignore");
        // Each with the repository inside the folder that it is in.
        let mut level: Vec<(String, String)> = Vec::new();
        for part in &rule.parts {
            if part.path == "." {
                self.list("", "", rule, &mut level, &mut walk);
                continue;
            }
            let mut repository = String::new();
            for (end, _) in part.path.match_indices('/') {
                let above = &part.path[..end];
                has_rules |= self.has(&format!("{above}/.gitignore"));
                if self.has(&format!("{above}/.git")) {
                    above.clone_into(&mut repository);
                }
            }
            level.push((repository, part.path.clone()));
        }
        while !level.is_empty() {
            let mut there = Vec::new();
            for (repository, path) in level {
                if let Some(why) = held_name(&path) {
                    walk.hold(&path, &why);
                    continue;
                }
                if looks_like_a_key(&path) {
                    walk.hold(&path, &Held::KeyFile);
                    continue;
                }
                match self.at(&path) {
                    Ok(At::Nothing) => {}
                    Ok(At::Behind(why)) => walk.hold(&path, &why),
                    Ok(At::Something(is)) if is.is_dir() || is.is_file() => {
                        there.push((repository, path, is));
                    }
                    Ok(At::Something(_)) => walk.hold(&path, &"it is no file"),
                    Err(error) => walk.hold(&path, &format!("it cannot be read: {error}")),
                }
            }
            for (_, path, is) in &there {
                has_rules |= is.is_dir() && self.has(&format!("{path}/.gitignore"));
            }
            let asked: Vec<(String, String)> =
                there.iter().map(|(repository, path, _)| (repository.clone(), path.clone())).collect();
            let out = ignored.among(&asked, has_rules)?;
            level = Vec::new();
            for (repository, path, is) in there {
                if out.contains(&path) {
                    walk.hold(&path, &Held::Ignored);
                } else if is.is_dir() {
                    let inner = if self.has(&format!("{path}/.git")) { &path } else { &repository };
                    self.list(&path, inner, rule, &mut level, &mut walk);
                } else if is.len() > MOST {
                    walk.hold(&path, &Held::TooLarge);
                } else {
                    walk.files.insert(path);
                }
            }
        }
        Ok(walk)
    }

    fn has(&self, path: &str) -> bool {
        self.root.join(path).symlink_metadata().is_ok()
    }

    fn list(
        &self,
        folder: &str,
        repository: &str,
        rule: &FolderRule,
        into: &mut Vec<(String, String)>,
        walk: &mut Walk,
    ) {
        let entries = fs::read_dir(self.root.join(folder)).and_then(Iterator::collect::<io::Result<Vec<_>>>);
        let entries = match entries {
            Ok(entries) => entries,
            Err(error) => {
                walk.hold(
                    if folder.is_empty() { "." } else { folder },
                    &format!("it cannot be read: {error}"),
                );
                return;
            }
        };
        for entry in entries {
            let above = if folder.is_empty() { String::new() } else { format!("{folder}/") };
            match entry.file_name().into_string() {
                Ok(name) if name == COMING => {
                    // A program that was stopped left it. The file beside it is whole.
                    fs::remove_file(entry.path()).ok();
                }
                Ok(name) => {
                    let path = above + &name;
                    if rule.part_of(&path).is_some() {
                        into.push((repository.to_owned(), path));
                    }
                }
                Err(name) => walk.hold(&format!("{above}{}", name.display()), &"its name is no text"),
            }
        }
    }

    /// The bytes of a file. `None` if none is there now, or it is behind a link, or no file.
    pub fn read(&self, path: &str) -> io::Result<Option<Vec<u8>>> {
        let At::Something(seen) = self.at(path)? else { return Ok(None) };
        if !seen.is_file() {
            return Ok(None);
        }
        let file = match File::open(self.root.join(path)) {
            Err(error) if missing(&error) => return Ok(None),
            file => file?,
        };
        // A link may have been put there since it was looked at.
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let open = file.metadata()?;
            if (open.dev(), open.ino()) != (seen.dev(), seen.ino()) {
                return Ok(None);
            }
        }
        let mut bytes = Vec::new();
        file.take(MOST + 1).read_to_end(&mut bytes)?;
        Ok(Some(bytes))
    }

    /// Writes a file, if it still has the hash `before`, or if none is there and none was.
    pub fn write(&self, path: &str, before: Option<&str>, bytes: &[u8]) -> Result<Wrote, Error> {
        self.try_write(path, before, bytes).map_err(failed(path))
    }

    fn try_write(&self, path: &str, before: Option<&str>, bytes: &[u8]) -> io::Result<Wrote> {
        let folder = match path.rsplit_once('/') {
            Some((folder, _)) => {
                if before.is_none()
                    && let Some(why) = self.make_folder(folder)?
                {
                    return Ok(Wrote::Refused(why));
                }
                self.root.join(folder)
            }
            None => self.root.clone(),
        };
        let (place, coming) = (self.root.join(path), folder.join(COMING));
        match self.at(path)? {
            At::Behind(why) => return Ok(Wrote::Refused(why)),
            At::Something(is) if !is.is_file() => return Ok(Wrote::Refused("it is no file".into())),
            At::Something(is) if before.is_some() => {
                if runs(&is) {
                    return Ok(Wrote::Refused("the file has the right to run as a program".into()));
                }
            }
            At::Nothing if before.is_none() => {}
            _ => return Ok(Wrote::Moved),
        }
        if let Err(error) = fs::remove_file(&coming)
            && !missing(&error)
        {
            return Err(error);
        }
        let done = self.put(path, &place, &coming, before, bytes);
        fs::remove_file(&coming).ok();
        done
    }

    fn put(
        &self,
        path: &str,
        place: &Path,
        coming: &Path,
        before: Option<&str>,
        bytes: &[u8],
    ) -> io::Result<Wrote> {
        let Some(before) = before else {
            File::create_new(coming).and_then(|file| fill(file, bytes))?;
            return name_if_free(coming, place);
        };
        // A copy keeps the rights of the file, and on a Mac its tags too.
        match fs::copy(place, coming) {
            Err(error) if missing(&error) => return Ok(Wrote::Moved),
            done => done?,
        };
        if hash(&fs::read(coming)?) != before {
            return Ok(Wrote::Moved);
        }
        fill(File::options().write(true).truncate(true).open(coming)?, bytes)?;
        // The rest is as short as it can be: someone may type now.
        if self.read(path)?.is_none_or(|now| hash(&now) != before) {
            return Ok(Wrote::Moved);
        }
        swap(coming, place, before, &hash(bytes))
    }

    /// Makes a folder and those above it, and says why not if a link or a file is in the way.
    fn make_folder(&self, folder: &str) -> io::Result<Option<String>> {
        for end in folder.match_indices('/').map(|(end, _)| end).chain([folder.len()]) {
            match self.at(&folder[..end])? {
                At::Behind(why) => return Ok(Some(why)),
                At::Something(is) if !is.is_dir() => {
                    return Ok(Some("a file stands where its folder must be".into()));
                }
                At::Something(_) => {}
                At::Nothing => fs::create_dir(self.root.join(&folder[..end]))?,
            }
        }
        Ok(None)
    }
}

fn fill(mut file: File, bytes: &[u8]) -> io::Result<()> {
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(unix)]
fn runs(file: &Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    file.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn runs(_: &Metadata) -> bool {
    false
}

/// Whether the disk cannot do such a rename at all.
#[cfg(unix)]
fn cannot(error: rustix::io::Errno) -> bool {
    use rustix::io::Errno;
    [Errno::INVAL, Errno::NOTSUP, Errno::OPNOTSUPP, Errno::NOSYS].contains(&error)
}

/// Gives a new file its name, if nothing has it.
fn name_if_free(coming: &Path, place: &Path) -> io::Result<Wrote> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use rustix::fs::{CWD, RenameFlags, renameat_with};
        match renameat_with(CWD, coming, CWD, place, RenameFlags::NOREPLACE) {
            Ok(()) => return Ok(Wrote::Done),
            Err(rustix::io::Errno::EXIST) => return Ok(Wrote::Moved),
            Err(error) if !cannot(error) => return Err(error.into()),
            Err(_) => {}
        }
    }
    // A second name for the same bytes: it fails if the name is taken.
    match fs::hard_link(coming, place) {
        Ok(()) => return Ok(Wrote::Done),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => return Ok(Wrote::Moved),
        Err(_) => {}
    }
    if place.symlink_metadata().is_ok() {
        return Ok(Wrote::Moved);
    }
    fs::rename(coming, place).map(|()| Wrote::Done)
}

/// Puts the new file in the place of the old one. If the old one turns out to be another than expected, because someone
/// saved it at this moment, theirs goes back.
fn swap(coming: &Path, place: &Path, before: &str, new: &str) -> io::Result<Wrote> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use rustix::fs::{CWD, RenameFlags, renameat_with};
        let exchange = || renameat_with(CWD, coming, CWD, place, RenameFlags::EXCHANGE);
        match exchange() {
            Ok(()) => {
                let mut out = hash(&fs::read(coming)?);
                if out == before {
                    return Ok(Wrote::Done);
                }
                // What stands in the place now is ours. Whatever a person saves meanwhile is newer than what came out.
                let mut inside = new.to_owned();
                loop {
                    exchange()?;
                    let next = hash(&fs::read(coming)?);
                    if next == inside {
                        return Ok(Wrote::Moved);
                    }
                    inside = std::mem::replace(&mut out, next);
                }
            }
            Err(rustix::io::Errno::NOENT) => return Ok(Wrote::Moved),
            Err(error) if !cannot(error) => return Err(error.into()),
            Err(_) => {}
        }
    }
    let _ = (before, new);
    fs::rename(coming, place).map(|()| Wrote::Done)
}
