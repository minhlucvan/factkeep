//! Writes files into a project without losing anything of a person. It knows nothing of facts, so whatever makes files
//! can use it.
//!
//! An index beside the project file keeps a hash of each file. A file is ours if it still has that hash.

use std::collections::BTreeMap;
use std::fs::{self, File, TryLockError};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use factkeep_contract::{CommitId, Timestamp};
use factkeep_store_vault::Problem;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The index, beside the project file.
const INDEX: &str = ".factkeep.files.json";
/// The shape of the index. Count it up when an older version of Factkeep could misread a newer index.
const FORMAT: u64 = 1;
const LOCK: &str = ".factkeep.lock";
const PATIENCE: Duration = Duration::from_secs(20);
const AGAIN: &str = "take what you need from it, delete it, and run `factkeep build`";

/// Some files that belong together, as they should be now.
pub(crate) struct Group<'a> {
    /// The path that names them, from the project folder: one file, or the folder of all.
    pub path: &'a str,
    /// Each file, by its path from the project folder.
    pub files: BTreeMap<String, String>,
    /// The newest commit that they show.
    pub newest: Option<(CommitId, Timestamp)>,
    /// Whether a file at a path could only be one of them.
    pub owns: Box<dyn Fn(&str) -> bool + 'a>,
}

/// What was done, or would be.
#[derive(Debug, Default)]
pub(crate) struct Outcome {
    /// Files that were written or deleted.
    pub changed: Vec<String>,
    /// Files that do not show what they should, and why.
    pub behind: Vec<Problem>,
    /// Files of ours that nothing makes any more.
    pub left: Vec<Problem>,
}

/// The folder of a project, as a place to write files.
#[derive(Debug)]
pub(crate) struct Output {
    root: PathBuf,
    notes: Option<PathBuf>,
}

/// What the index file holds.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Index {
    format: u64,
    made_by: String,
    /// The newest commit that the files at each path show.
    surfaces: BTreeMap<String, Newest>,
    /// The hash of each file that we wrote. If a run was stopped, also the hash of what it was about to write, after
    /// a space.
    files: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Newest {
    commit: CommitId,
    recorded_at: Timestamp,
}

/// A file to write or delete, and what stood there when that was decided.
struct Step<'a> {
    path: String,
    place: PathBuf,
    before: Option<Vec<u8>>,
    /// `None` deletes it.
    content: Option<&'a str>,
}

/// Everything a run will do.
struct Plan<'a> {
    known: Index,
    new: Index,
    steps: Vec<Step<'a>>,
    outcome: Outcome,
}

impl Index {
    /// Whether nothing of a person would be lost with these bytes.
    fn ours(&self, path: &str, bytes: &[u8]) -> bool {
        let hash = hash(bytes);
        let known = self.files.get(path).is_some_and(|known| known.split(' ').any(|known| known == hash));
        known || bytes.is_empty()
    }

    /// Adds hashes that a file may have.
    fn add(&mut self, path: &str, hashes: &str) {
        let known = self.files.entry(path.to_owned()).or_default();
        for hash in hashes.split(' ') {
            if !known.split(' ').any(|known| known == hash) {
                *known = format!("{known} {hash}").trim_start().to_owned();
            }
        }
    }

    /// Takes over what another index knows of a file that is left as it is.
    fn keep(&mut self, known: &Self, path: &str) {
        self.files.remove(path);
        self.files.extend(known.files.get(path).map(|hashes| (path.to_owned(), hashes.clone())));
    }

    /// Every hash that still stands in an index that is broken, such as one with a conflict of Git in it. Believing
    /// one too many does no harm: a file must still match it.
    fn salvage(text: &str) -> Self {
        let mut index = Self::default();
        for line in text.lines() {
            let line = line.trim().trim_end_matches(',');
            let pair =
                serde_json::from_str::<BTreeMap<String, String>>(&format!("{{{line}}}")).unwrap_or_default();
            for (path, hashes) in pair.iter().filter(|(_, hashes)| hashes.split(' ').all(is_hash)) {
                index.add(path, hashes);
            }
        }
        index
    }
}

impl Output {
    /// `notes` is the folder of a store that reads the Markdown in it.
    pub fn new(root: PathBuf, notes: Option<PathBuf>) -> Self {
        let notes = notes.map(|notes| notes.canonicalize().unwrap_or(notes));
        Self { root, notes }
    }

    pub fn has_index(&self) -> bool {
        self.root.join(INDEX).symlink_metadata().is_ok()
    }

    /// Waits until no other program writes files here. Without `to_write` it makes no lock file.
    pub fn lock(&self, to_write: bool) -> Result<Option<File>, Problem> {
        let path = self.root.join(LOCK);
        let failed =
            |why: String| problem(LOCK, format!("cannot be locked: {why}"), "run `factkeep build` later");
        if path.symlink_metadata().is_ok_and(|about| about.is_symlink()) {
            return Err(failed("it is a symbolic link".into()));
        }
        let mut options = File::options();
        // Some computers lock only a file that may be written.
        options.read(true).write(true).create(to_write);
        let file = match options.open(&path) {
            Err(_) if !to_write => return Ok(None),
            file => file.map_err(|error| failed(error.to_string()))?,
        };
        let started = Instant::now();
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Some(file)),
                Err(TryLockError::WouldBlock) if started.elapsed() < PATIENCE => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(TryLockError::WouldBlock) => {
                    return Err(failed("another program has held it for too long".into()));
                }
                Err(TryLockError::Error(error)) => return Err(failed(error.to_string())),
            }
        }
    }

    /// Writes the files of every group, and deletes those that a group no longer has. It touches nothing that is right
    /// already and nothing that is not ours. The caller holds the lock.
    pub fn bring(&self, wanted: &[Group<'_>], dry_run: bool) -> Outcome {
        let plan = match self.plan(wanted) {
            Ok(plan) => plan,
            Err(problem) => return Outcome { behind: vec![problem], ..Outcome::default() },
        };
        if dry_run {
            let changed = plan.steps.into_iter().map(|step| step.path).collect();
            return Outcome { changed, ..plan.outcome };
        }
        match self.announce(&plan) {
            Ok(()) => self.carry_out(plan),
            Err(problem) => Outcome { behind: vec![problem], ..Outcome::default() },
        }
    }

    fn plan<'a>(&self, wanted: &'a [Group<'_>]) -> Result<Plan<'a>, Problem> {
        let known = self.index()?;
        let new = Index { made_by: "Factkeep".into(), format: FORMAT, ..Index::default() };
        let mut plan = Plan { known, new, steps: Vec::new(), outcome: Outcome::default() };
        for group in wanted {
            let problems = plan.outcome.behind.len();
            // One reason is enough if the whole folder cannot be used.
            if let Err(why) = self.place(group.path) {
                let fix = "give the surface another path in `.factkeep.toml`";
                plan.outcome.behind.push(problem(group.path, why, fix));
                for path in plan.known.files.keys().filter(|path| (group.owns)(path)) {
                    plan.new.keep(&plan.known, path);
                }
            } else {
                group.files.iter().for_each(|(path, content)| self.plan_one(&mut plan, path, content));
            }
            let newest = if problems == plan.outcome.behind.len() {
                group.newest.map(|(commit, recorded_at)| Newest { commit, recorded_at })
            } else {
                plan.known.surfaces.get(group.path).copied()
            };
            plan.new.surfaces.extend(newest.map(|newest| (group.path.to_owned(), newest)));
        }
        for path in plan.known.files.keys().cloned().collect::<Vec<_>>() {
            let made = plan.new.files.contains_key(&path)
                || wanted.iter().any(|group| group.files.contains_key(&path));
            if !made {
                self.plan_forgotten(&mut plan, path.clone(), wanted.iter().any(|group| (group.owns)(&path)));
            }
        }
        Ok(plan)
    }

    fn plan_one<'a>(&self, plan: &mut Plan<'a>, path: &str, content: &'a str) {
        let coming = hash(content.as_bytes());
        let why = match self.look(path) {
            Ok((_, Some(before))) if hash(&before) == coming => {
                plan.new.files.insert(path.to_owned(), coming);
                return;
            }
            Ok((place, before)) if before.as_ref().is_none_or(|before| plan.known.ours(path, before)) => {
                plan.new.files.insert(path.to_owned(), coming);
                plan.steps.push(Step { path: path.to_owned(), place, before, content: Some(content) });
                return;
            }
            Ok(_) if plan.known.files.contains_key(path) => {
                "was changed by hand, so it is kept and does not follow the facts".into()
            }
            Ok(_) => "is not a file that Factkeep made, so it is kept".into(),
            Err(why) => why,
        };
        plan.new.keep(&plan.known, path);
        plan.outcome.behind.push(problem(path, why, AGAIN));
    }

    /// Decides about a file in the index that nothing makes now. An index can come from anywhere, so only a file that
    /// a surface could have made is deleted.
    fn plan_forgotten(&self, plan: &mut Plan<'_>, path: String, owned: bool) {
        let Ok((place, Some(before))) = self.look(&path) else { return };
        match (plan.known.ours(&path, &before), owned) {
            (true, true) => plan.steps.push(Step { path, place, before: Some(before), content: None }),
            (true, false) => {
                plan.new.keep(&plan.known, &path);
                let why = "is made by no surface any more, so it does not follow the facts";
                plan.outcome.left.push(problem(
                    &path,
                    why,
                    "delete it, or name its surface again in `.factkeep.toml`",
                ));
            }
            (false, true) => {
                plan.new.keep(&plan.known, &path);
                let why = "was changed by hand, and no fact belongs in it any more";
                plan.outcome.behind.push(problem(&path, why, "take what you need from it, and delete it"));
            }
            // It is a file of a person now.
            (false, false) => {}
        }
    }

    /// Writes down the hashes of all that is coming, so that a run that is stopped leaves no file that looks edited.
    fn announce(&self, plan: &Plan<'_>) -> Result<(), Problem> {
        let mut index = Index { files: plan.known.files.clone(), ..plan.new.clone() };
        index.surfaces.clone_from(&plan.known.surfaces);
        for step in &plan.steps {
            if let Some(content) = step.content {
                index.add(&step.path, &hash(content.as_bytes()));
            }
        }
        if index.files == plan.known.files { Ok(()) } else { self.write_index(&index) }
    }

    fn carry_out(&self, plan: Plan<'_>) -> Outcome {
        let Plan { known, mut new, steps, mut outcome } = plan;
        for step in steps {
            match self.take(&step) {
                Ok(()) => outcome.changed.push(step.path),
                Err(why) => {
                    new.keep(&known, &step.path);
                    outcome.behind.push(problem(&step.path, why, "put that right, and run `factkeep build`"));
                }
            }
        }
        if new.files.is_empty() && new.surfaces.is_empty() {
            // Without surfaces and files there is nothing to remember.
            fs::remove_file(self.root.join(INDEX)).ok();
        } else if new != known {
            outcome.behind.extend(self.write_index(&new).err());
        }
        outcome
    }

    fn take(&self, step: &Step<'_>) -> Result<(), String> {
        let folder = step.place.parent().unwrap_or(&self.root);
        fs::create_dir_all(folder).map_err(|error| format!("cannot be written: {error}"))?;
        // A person or program may have been here since the plan was made.
        let (_, now) = self.look(&step.path)?;
        if now != step.before {
            return Err("was changed a moment ago, so it is kept".into());
        }
        let done = match step.content {
            Some(content) => replace(&step.place, content),
            None => fs::remove_file(&step.place),
        };
        done.map_err(|error| format!("cannot be written: {error}"))
    }

    fn index(&self) -> Result<Index, Problem> {
        let path = self.root.join(INDEX);
        let wrong = |why: String, fix: &str| problem(INDEX, format!("cannot be read: {why}"), fix);
        if path.symlink_metadata().is_ok_and(|about| about.is_symlink()) {
            return Err(wrong("it is a symbolic link".into(), "delete it, and run `factkeep build`"));
        }
        let text = match fs::read(&path) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Index::default()),
            Err(error) => return Err(wrong(error.to_string(), "put that right, and run `factkeep build`")),
        };
        // Read first, because the rest of a newer index can have any shape.
        let newer = |line: &str| {
            let format = line.trim().strip_prefix("\"format\":")?.trim().trim_end_matches(',');
            format.parse().ok().filter(|format: &u64| *format > FORMAT)
        };
        if let Some(format) = text.lines().find_map(newer) {
            let why =
                format!("it has format {format}, and this version of Factkeep knows only up to {FORMAT}");
            return Err(wrong(why, "update Factkeep"));
        }
        Ok(serde_json::from_str(&text).unwrap_or_else(|_| Index::salvage(&text)))
    }

    fn write_index(&self, index: &Index) -> Result<(), Problem> {
        let text = serde_json::to_string_pretty(index).map_err(std::io::Error::from);
        let written = text.and_then(|text| replace(&self.root.join(INDEX), &(text + "\n")));
        written.map_err(|error| {
            let fix = "put that right, and run `factkeep build`";
            problem(INDEX, format!("cannot be written, so files can be behind: {error}"), fix)
        })
    }

    /// The place of a file, and what is there now.
    fn look(&self, path: &str) -> Result<(PathBuf, Option<Vec<u8>>), String> {
        let place = self.place(path)?;
        match fs::read(&place) {
            Ok(bytes) => Ok((place, Some(bytes))),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok((place, None)),
            Err(_) if place.is_dir() => Err("is a folder, so no file can stand there".into()),
            Err(error) => Err(format!("cannot be read: {error}")),
        }
    }

    /// The place of a path in the project, if nothing on the way leads out of it, and the store would not read it.
    fn place(&self, path: &str) -> Result<PathBuf, String> {
        let mut place = self.root.clone();
        let mut there = self.root.clone();
        for part in path.split('/') {
            if part.is_empty() || part.starts_with('.') || part.contains(['\\', ':']) {
                return Err("is not a path inside the project".into());
            }
            place.push(part);
            match place.symlink_metadata() {
                Ok(about) if about.is_symlink() => {
                    return Err("is, or is behind, a symbolic link, and those are never followed".into());
                }
                Ok(_) => there.clone_from(&place),
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(format!("cannot be read: {error}")),
            }
        }
        // The real name also finds another spelling of the same folder.
        let real = there.canonicalize().map_err(|error| format!("cannot be read: {error}"))?;
        let read_as_note = !path.ends_with(".csv") && !path.ends_with(".json");
        if read_as_note && self.notes.as_ref().is_some_and(|notes| real.starts_with(notes)) {
            return Err(
                "is in the vault, which would take Markdown for notes: only `.csv` and `.json` can be there"
                    .into(),
            );
        }
        Ok(place)
    }
}

fn problem(path: &str, why: impl Into<String>, fix: &str) -> Problem {
    Problem { path: path.to_owned(), line: None, problem: why.into(), fix: fix.to_owned() }
}

fn is_hash(text: &str) -> bool {
    text.len() == 16 && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Git can turn line ends into those of the computer, which is no edit.
fn hash(bytes: &[u8]) -> String {
    let mut hash = Sha256::new();
    let mut lines = bytes.split(|byte| *byte == b'\n').peekable();
    while let Some(line) = lines.next() {
        let last = lines.peek().is_none();
        hash.update(line.strip_suffix(b"\r").filter(|_| !last).unwrap_or(line));
        if !last {
            hash.update(b"\n");
        }
    }
    hash.finalize().iter().take(8).map(|byte| format!("{byte:02x}")).collect()
}

/// Writes a whole file under another name first, so that nobody ever reads half of it.
fn replace(path: &Path, content: &str) -> std::io::Result<()> {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let number = COUNT.fetch_add(1, Ordering::Relaxed);
    let new = path.with_file_name(format!(".factkeep-{}-{number}.tmp", std::process::id()));
    let written = File::create_new(&new)
        .and_then(|mut file| file.write_all(content.as_bytes()))
        .and_then(|()| fs::rename(&new, path));
    if written.is_err() {
        fs::remove_file(&new).ok();
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(files: &[(&str, &str)]) -> Group<'static> {
        let files = files.iter().map(|&(path, content)| (path.to_owned(), content.to_owned())).collect();
        Group { path: "out", files, newest: None, owns: Box::new(|path| path.starts_with("out/")) }
    }

    /// Scenario: file-surface: Two branches are merged
    #[test]
    fn a_conflict_leaves_every_hash_and_nothing_else() {
        let [one, two, three] = ["1", "2", "3"].map(|text| hash(text.as_bytes()));
        let torn = format!(
            "{{\n  \"format\": 1,\n  \"made_by\": \"Factkeep\",\n  \"files\": {{\n<<<<<<< ours\n    \"a\": \"{one}\",\n\
             =======\n    \"a\": \"{two}\",\n>>>>>>> theirs\n    \"b\": \"{three} {one}\"\n  }}\n}}\n"
        );
        let expected = [("a", format!("{one} {two}")), ("b", format!("{three} {one}"))];
        assert_eq!(
            Index::salvage(&torn).files,
            expected.map(|(path, hashes)| (path.to_owned(), hashes)).into()
        );
    }

    /// Scenario: file-surface: A run is stopped halfway
    #[test]
    fn a_run_can_stop_at_any_step() {
        for done in 0..=2 {
            let folder = tempfile::tempdir().unwrap();
            let output = Output::new(folder.path().to_owned(), None);
            assert!(output.bring(&[group(&[("out/a", "1"), ("out/b", "1")])], false).behind.is_empty());

            let second = [group(&[("out/a", "2"), ("out/b", "2")])];
            let plan = output.plan(&second).unwrap();
            output.announce(&plan).unwrap();
            plan.steps.iter().take(done).for_each(|step| output.take(step).unwrap());

            let third = output.bring(&[group(&[("out/a", "3"), ("out/b", "3")])], false);
            assert!(third.behind.is_empty() && third.changed.len() == 2, "after {done}: {third:?}");
            assert!(output.index().unwrap().files.values().all(|hashes| is_hash(hashes)));
        }
    }

    /// Scenario: file-surface: Someone edits a made file
    #[test]
    fn an_edit_in_the_last_moment_is_kept() {
        let folder = tempfile::tempdir().unwrap();
        let output = Output::new(folder.path().to_owned(), None);
        output.bring(&[group(&[("out/a", "1")])], false);
        let second = [group(&[("out/a", "2")])];
        let plan = output.plan(&second).unwrap();
        fs::write(folder.path().join("out/a"), "mine").unwrap();
        assert_eq!(output.carry_out(plan).behind.len(), 1);
        assert_eq!(fs::read_to_string(folder.path().join("out/a")).unwrap(), "mine");
        assert_eq!(output.bring(&second, false).behind.len(), 1);
    }

    #[test]
    fn line_ends_of_another_computer_are_no_edit() {
        assert_eq!(hash(b"a\r\nb\r\n"), hash(b"a\nb\n"));
        assert_ne!(hash(b"a\nb"), hash(b"a\nb\n"));
        assert_ne!(hash(b"a\r"), hash(b"a"));
    }
}
