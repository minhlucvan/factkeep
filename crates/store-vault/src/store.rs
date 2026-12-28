//! Commits facts without touching anything else.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::path::Path;
use std::process::Output;
use std::sync::Arc;
use std::time::{Duration, Instant};

use factkeep_contract::moves::{self, Admitted, Log as _};
use factkeep_contract::{
    Author, CommitId, Committed, Expected, Fact, Key, StoreError, Timestamp, Version, Write,
};

use crate::files::{self, Undo};
use crate::git::{MADE, MOVED, TRAILERS, failed, stderr};
use crate::history::{Claim, Miss, State, Step, Why};
use crate::index::Index;
use crate::note::{self, Note};
use crate::{Latest, VaultStore, journal, names};

/// How long to wait for a person's own Git command.
pub const PATIENCE: Duration = Duration::from_secs(3);

/// One note to write.
struct Plan {
    path: String,
    /// Where the note is now, if it moves to another file.
    from: Option<String>,
    /// What is on disk now. `None` for a new note.
    old: Option<Vec<u8>>,
    /// What Git should record.
    content: Vec<u8>,
    /// What goes on disk: the same, or with the line endings Git made there.
    on_disk: Vec<u8>,
}

/// One write that changes something.
struct Change<'a> {
    write: &'a Write,
    /// What the store must read from the note afterwards.
    fact: Fact,
    version: Version,
    /// It repeats the words that are there.
    is_same: bool,
    /// It adds a version. A move alone adds none, unless the name of the file is the value.
    is_new: bool,
    going: Option<Going>,
}

/// How the note of a fact moves.
struct Going {
    from: String,
    path: String,
    /// What Git recorded, and what is on disk.
    recorded: String,
    old: Vec<u8>,
    /// The same, with the new key if the note names its own.
    content: String,
    note: Arc<Note>,
    /// The new value, if that is the name of the file and the file gets another one.
    title: Option<String>,
}

/// Why one attempt did not work.
enum Stop {
    /// Someone else used Git at the same moment. Trying again can help.
    Busy(String),
    Refused(StoreError),
}

impl From<StoreError> for Stop {
    fn from(error: StoreError) -> Self {
        Self::Refused(error)
    }
}

pub fn commit(
    store: &VaultStore,
    writes: &[Write],
    expected: &[Expected],
    by: &Author,
) -> Result<Committed, StoreError> {
    by.check()?;
    let lock = store.lock()?;
    let started = Instant::now();
    loop {
        match attempt(store, &lock, writes, expected, by) {
            Ok(done) => return Ok(done),
            Err(Stop::Refused(error)) => return Err(error),
            Err(Stop::Busy(_)) if started.elapsed() < PATIENCE => {
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(Stop::Busy(reason)) => {
                return Err(busy(&reason));
            }
        }
    }
}

/// Someone else uses Git, and waiting did not help.
pub fn busy(reason: &str) -> StoreError {
    failed(format!(
        "another program is using this Git repository: try again when it is done. Git said: {reason}"
    ))
}

fn attempt(
    store: &VaultStore,
    lock: &File,
    writes: &[Write],
    expected: &[Expected],
    by: &Author,
) -> Result<Committed, Stop> {
    let latest = store.latest_unlocked()?;
    let recorded = &latest.history.state;
    refuse_edits(&latest, writes, expected)?;

    let then = latest.then();
    // What is there and cannot be read is no place to write to, also if an old key leads on from it.
    for key in writes.iter().map(|write| &write.key).chain(expected.iter().map(|seen| &seen.key)) {
        then.holds(key)?;
    }
    let admitted = moves::admit(&then, writes, expected)?;

    let mut versions = Vec::with_capacity(writes.len());
    let mut changes = Vec::new();
    let mut numbers = BTreeMap::new();
    let mut shelf = Shelf::new(latest.state());
    for (write, Admitted { newest, last }) in writes.iter().zip(admitted) {
        let newest = newest.and_then(|(key, version)| recorded.version(&key, version));
        let is_same = newest.is_some_and(|record| record.fact == write.fact);
        let going = write.from.as_ref().map(|from| go(store, &latest, &mut shelf, from, &write.key));
        let going = going.transpose()?;
        // A note without a title is called what its file is called.
        let renamed = going.as_ref().and_then(|going| going.title.clone());
        let is_new = !is_same || renamed.is_some();
        let version = if is_new { Version(last.0 + 1) } else { last };
        versions.push(version);
        if is_new {
            numbers.insert(write.key.clone(), version);
        } else if going.is_none() {
            continue;
        }
        let mut fact = write.fact.clone();
        if let (Some(title), Some(newest)) = (renamed, newest)
            && fact.value == newest.fact.value
        {
            fact.value = title.into();
        }
        changes.push(Change { write, fact, version, is_same, is_new, going });
    }
    if changes.is_empty() {
        let recorded_at = latest.history.last_recorded().unwrap_or(latest.now);
        return Ok(Committed { commit: latest.history.last(), recorded_at, versions });
    }

    if let Some(what) = store.git.unfinished() {
        return Err(failed(format!(
            "a {what} is not finished in this repository: finish it or stop it first"
        ))
        .into());
    }
    if !latest.status.on_branch {
        return Err(failed(
            "no branch is checked out, so a commit could get lost: run `git switch <branch>` first",
        )
        .into());
    }
    let seconds = latest.now.as_millis() / 1000;
    if seconds < 0 {
        return Err(failed(format!(
            "Git cannot record a date before 1970, such as {}: set the clock",
            latest.now
        ))
        .into());
    }

    let message = message(&changes, by)?;
    if !message.is_ascii()
        && let Some(encoding) = store.git.other_encoding()?
    {
        return Err(failed(format!(
            "Git is set to label commit messages as {encoding}, which would garble the name of the author: \
             run `git config i18n.commitEncoding UTF-8` first"
        ))
        .into());
    }

    let state = with_moves(&latest, &changes, by)?;
    let plans = changes
        .iter_mut()
        .map(|change| plan(store, &latest, &shelf, &state, change, &numbers))
        .collect::<Result<Vec<_>, _>>()?;
    let minutes = latest.history.config.minutes_ahead;
    let sign = if minutes < 0 { '-' } else { '+' };
    let date = format!("@{seconds} {sign}{:02}{:02}", minutes.abs() / 60, minutes.abs() % 60);

    let written = plans.iter().map(|plan| (plan.path.as_str(), Some(plan.on_disk.as_slice())));
    let left = plans.iter().filter_map(|plan| Some((plan.from.as_deref()?, None)));
    journal::begin(&store.git, written.chain(left)).map_err(|error| told(store, error))?;
    let mut undo = Undo::default();
    let mut index = None;
    let stopped = carry_out(store, lock, &plans, &message, &date, &mut undo, &mut index).err();
    // Before anything is put back, because that makes room.
    let stopped = stopped.map(|stop| match stop {
        Stop::Refused(error) => Stop::Refused(told(store, error)),
        Stop::Busy(reason) => Stop::Busy(reason),
    });
    // Git can fail after it has made the commit, and a hook can change what is in it. Only reading it tells.
    let now = store.recorded().map_err(|error| lost(&error));
    if stopped.is_some() && now.as_ref().map_or(true, |now| find(&now.state, &changes).is_none()) {
        let shown = index.map_or(Ok(()), Index::back);
        let kept = undo.back(&store.git).map_err(|error| told(store, error))?;
        journal::end(&store.git);
        if let Err(error) = shown {
            return Err(failed(format!(
                "the files are as before, but Git may still list the notes as staged: run `git restore --staged` on them. {error}"
            ))
            .into());
        }
        // A commit fails if someone else committed while it was being made.
        if kept.is_empty() && now.is_ok_and(|now| now.head != latest.status.head) {
            return Err(Stop::Busy("someone else committed at the same moment".into()));
        }
        return Err(match stopped {
            Some(Stop::Refused(StoreError::Backend(reason))) if !kept.is_empty() => {
                let kept: Vec<_> = kept.iter().map(|path| path.display().to_string()).collect();
                failed(format!(
                    "{reason}\nA note was changed meanwhile. That content is in {}",
                    kept.join(", ")
                ))
                .into()
            }
            Some(stop) => stop,
            None => failed("the commit was not made: try again").into(),
        });
    }
    let released = index.map_or(Ok(()), Index::keep);
    journal::end(&store.git);
    let now = now?;
    let Some((commit, recorded_at)) = find(&now.state, &changes) else {
        return Err(failed(
            "the commit was made, but what it holds is not what was written: a Git hook changed the note, \
             or someone committed at the same moment. Read the facts again before you go on",
        )
        .into());
    };
    undo.keep(&store.root);
    released.map_err(|error| {
        failed(format!("the commit was made, but Git's list of files is still locked. {error}"))
    })?;
    Ok(Committed { commit, recorded_at, versions })
}

/// Names a full disk as the reason. Git often says only which of its files it could not write.
fn told(store: &VaultStore, error: StoreError) -> StoreError {
    match error {
        StoreError::Backend(reason) if files::is_full(&reason, || files::try_room(&store.git)) => {
            failed(format!(
                "the disk of the store is full, so this was not written: make room, then try again. {reason}"
            ))
        }
        other => other,
    }
}

fn lost(error: &StoreError) -> StoreError {
    let error = match error {
        StoreError::Backend(reason) => reason.clone(),
        other => other.to_string(),
    };
    failed(format!(
        "the commit may have been made, but reading it failed: {error}. Run `git log -1` to see it"
    ))
}

/// The commit and date of the new versions and moves, if they are exactly what was asked.
fn find(state: &State, changes: &[Change<'_>]) -> Option<(CommitId, Timestamp)> {
    let mut found = None;
    for Change { write, fact, version, is_new, .. } in changes {
        if let Some(from) = &write.from {
            let gone = state.moves.left(from, u64::MAX, CommitId(u64::MAX));
            let gone = gone.filter(|gone| gone.to == write.key)?;
            found = Some((gone.commit, gone.moved_at));
        }
        if *is_new {
            let record = state.version(&write.key, *version).filter(|record| record.fact == *fact)?;
            found = Some((record.commit, record.recorded_at));
        }
    }
    found
}

/// Nothing may be written over, or built on, an edit that is not committed: it can still change.
fn refuse_edits(latest: &Latest, writes: &[Write], expected: &[Expected]) -> Result<(), StoreError> {
    let recorded = &latest.history.state;
    let edited = |key: &Key| {
        let new = format!("{key}.md");
        let paths = recorded.owners(key).chain(latest.state().owners(key)).chain([new.as_str()]);
        paths.map(str::to_owned).find(|path| latest.status.changed.contains_key(path))
    };
    let refuse = |path: String, key: &Key| {
        Err(StoreError::NotRecorded(format!(
            "{path} has changes that are not committed, and `{key}` depends on them: commit them first, then try again"
        )))
    };
    for write in writes {
        if let Some(path) = edited(&write.key) {
            return refuse(path, &write.key);
        }
        if let Some(from) = &write.from
            && let Some(path) = edited(from)
        {
            return refuse(path, from);
        }
        for source in &write.fact.rests_on {
            let top = recorded.facts.get(&source.key).map_or(Version(0), |timeline| timeline.top);
            if source.version > top
                && let Some(path) = edited(&source.key)
            {
                return refuse(path, &write.key);
            }
        }
    }
    for seen in expected {
        let count = |state: &State| state.facts.get(&seen.key).map_or(0, |timeline| timeline.records.len());
        if count(latest.state()) > count(recorded)
            && let Some(path) = edited(&seen.key)
        {
            return refuse(path, &seen.key);
        }
    }
    Ok(())
}

/// The names that notes and folders have now, to find a place for one more.
struct Shelf<'a> {
    /// Every path, by itself in lower case.
    paths: HashMap<String, &'a str>,
    /// Every folder that holds a note, by the key that it stands for. Filled when the first note moves.
    folders: Option<HashMap<Key, &'a str>>,
    state: &'a State,
}

impl<'a> Shelf<'a> {
    fn new(state: &'a State) -> Self {
        let paths = state.files.keys().map(|path| (path.to_lowercase(), path.as_str())).collect();
        Self { paths, folders: None, state }
    }

    /// Where the note of a fact goes when it moves. It stays in its folder and keeps its name, as far as its key does.
    fn place(&mut self, path: &str, from: &Key, to: &Key) -> String {
        let parts = |key: &str| {
            key.rsplit_once('/')
                .map_or((None, key.to_owned()), |(folder, name)| (Some(folder.to_owned()), name.to_owned()))
        };
        let ((old_folder, old_name), (folder, name)) = (parts(from.as_str()), parts(to.as_str()));
        let (path_folder, path_name) = parts(path);
        let folder = if folder == old_folder {
            path_folder
        } else {
            let state = self.state;
            let folders = self.folders.get_or_insert_with(|| {
                let mut folders = HashMap::new();
                for path in state.files.keys() {
                    for (end, _) in path.match_indices('/') {
                        if let Some(key) = names::key(&path[..end]) {
                            folders.entry(key).or_insert(&path[..end]);
                        }
                    }
                }
                folders
            });
            // A folder that is new goes into the one above it that is there.
            folder.map(|folder| {
                let ends = folder.match_indices('/').map(|(end, _)| end).chain([folder.len()]);
                let known = |end: usize| Some((end, *folders.get(&Key::parse(&folder[..end]).ok()?)?));
                match ends.filter_map(known).max_by_key(|(end, _)| *end) {
                    Some((end, known)) => format!("{known}{}", &folder[end..]),
                    None => folder,
                }
            })
        };
        let name = if name == old_name { path_name } else { format!("{name}.md") };
        let place = folder.map_or_else(|| name.clone(), |folder| format!("{folder}/{name}"));
        if names::key(names::stem(&place)).as_ref() == Some(to) { place } else { format!("{to}.md") }
    }

    /// Refuses a path that another file has.
    fn is_free(&self, root: &Path, path: &str) -> Result<(), StoreError> {
        let taken = self.paths.get(&path.to_lowercase()).copied();
        if taken.is_some() || root.join(path).symlink_metadata().is_ok() {
            let taken = taken.unwrap_or(path);
            return Err(failed(format!(
                "{taken} is already there and is not this fact: move it, make it a fact, or use another key"
            )));
        }
        Ok(())
    }
}

/// Reads the note of a fact, as Git recorded it. The second is what is on disk.
fn read_note(
    store: &VaultStore,
    latest: &Latest,
    path: &str,
    note: &Note,
) -> Result<(String, Vec<u8>), StoreError> {
    let config = &latest.history.config;
    let old = files::read(&store.root.join(path))?.ok_or_else(|| {
        failed(format!("{path} is not on disk: run `git checkout -- {path}` to get it back"))
    })?;
    let holds = |text: &str| note::parse(text, config) == *note;
    let text = std::str::from_utf8(&old).ok();
    // Git can be set to give files Windows line endings on disk only.
    let recorded = text.filter(|text| holds(text)).map(str::to_owned);
    let recorded = recorded
        .or_else(|| text.map(|text| text.replace("\r\n", "\n")).filter(|text| holds(text)))
        .ok_or_else(|| {
            failed(format!(
                "{path} differs from what Git recorded, although Git sees no change: a filter such as encryption \
                 rewrites it, and the store does not write such notes"
            ))
        })?;
    Ok((recorded, old))
}

/// How a content goes on disk where this one is there now for `recorded`.
fn as_on_disk(content: &str, recorded: &str, old: &[u8]) -> Vec<u8> {
    if recorded.as_bytes() == old { content.into() } else { content.replace('\n', "\r\n").into() }
}

/// Works out how the note of a fact moves.
fn go(
    store: &VaultStore,
    latest: &Latest,
    shelf: &mut Shelf<'_>,
    from: &Key,
    to: &Key,
) -> Result<Going, StoreError> {
    let (state, config) = (&latest.history.state, &latest.history.config);
    let nowhere = || failed(format!("the note of `{from}` was not found: try again"));
    let old_path = state.owner(from).ok_or_else(nowhere)?;
    let file = state.files.get(old_path).ok_or_else(nowhere)?;
    let (recorded, old) = read_note(store, latest, old_path, &file.note)?;
    // A note that is not called by its key stays where it is: its key is in the line that names it.
    let is_called = names::key(names::stem(old_path)).as_ref() == Some(from);
    let path = if is_called { shelf.place(old_path, from, to) } else { old_path.to_owned() };
    if path != old_path {
        files::check_folders(&store.root, old_path)?;
        shelf.is_free(&store.root, &path)?;
    }
    let content = if file.note.key.is_some() {
        note::with_key(&recorded, to)
            .map_err(|reason| failed(format!("`{to}` cannot be written to {old_path}: {reason}")))?
    } else {
        recorded.clone()
    };
    let note = note::parse(&content, config);
    let is_named = note.title.is_none() && note.draft.as_ref().is_some_and(|draft| !draft.has_value);
    let title = Some(names::title(&path)).filter(|title| is_named && *title != names::title(old_path));
    let title = title.map(str::to_owned);
    Ok(Going { from: old_path.to_owned(), path, recorded, old, content, note: Arc::new(note), title })
}

/// The notes as they will be when those that move have moved, before any of them gets other words.
fn with_moves<'a>(
    latest: &'a Latest,
    changes: &[Change<'_>],
    by: &Author,
) -> Result<Cow<'a, State>, StoreError> {
    let state = &latest.history.state;
    let (mut gone, mut new, mut claims) = (Vec::new(), Vec::new(), Vec::new());
    let commit = CommitId(latest.history.last().0 + 1);
    for Change { write, going, .. } in changes {
        let (Some(from), Some(going)) = (&write.from, going) else { continue };
        gone.push((going.from.clone(), None));
        new.push((going.path.clone(), Some(Arc::clone(&going.note))));
        let (from, to) = (from.clone(), write.key.clone());
        let miss = Miss { commit, keys: Vec::new(), why: Why::Line(format!("{from} {to}")) };
        claims.push(Claim { from, to, miss });
    }
    if claims.is_empty() {
        return Ok(Cow::Borrowed(state));
    }
    let mut state = state.clone();
    let step = Step { commit, recorded_at: latest.now, by, made: BTreeMap::new(), is_recorded: false };
    gone.append(&mut new);
    state.shift(gone);
    if let Some(Miss { why: Why::Line(line), .. }) = state.carry(claims, &step).1.pop() {
        return Err(failed(format!(
            "the notes would not show this move: `{line}`. Look whether another note has one of these keys"
        )));
    }
    Ok(Cow::Owned(state))
}

fn plan(
    store: &VaultStore,
    latest: &Latest,
    shelf: &Shelf<'_>,
    state: &State,
    change: &mut Change<'_>,
    numbers: &BTreeMap<Key, Version>,
) -> Result<Plan, StoreError> {
    let config = &latest.history.config;
    let key = &change.write.key;
    let path = state.owner(key).map_or_else(|| format!("{key}.md"), str::to_owned);
    files::check_folders(&store.root, &path)?;
    let render = |old: Option<&str>, fact: &Fact| {
        note::render(old, fact, config, |note| state.meaning(note, &path, key, numbers))
            .map_err(|reason| failed(format!("`{key}` cannot be written to {path}: {reason}")))
    };

    if let Some(going) = &change.going {
        let content =
            if change.is_same { going.content.clone() } else { render(Some(&going.content), &change.fact)? };
        if change.is_same && change.is_new {
            // Its new name is all that is new, and only reading it tells what its links mean then.
            let meaning = state.meaning(&going.note, &path, key, numbers);
            change.fact = meaning.ok_or_else(|| failed(format!("{path} would no longer be a fact")))?;
        }
        let on_disk = as_on_disk(&content, &going.recorded, &going.old);
        let from = Some(going.from.clone()).filter(|from| *from != path);
        let old = Some(going.old.clone());
        return Ok(Plan { path, from, old, content: content.into_bytes(), on_disk });
    }
    let Some(file) = state.files.get(&path).filter(|_| state.owner(key).is_some()) else {
        shelf.is_free(&store.root, &path)?;
        let content = render(None, &change.fact)?.into_bytes();
        return Ok(Plan { path, from: None, old: None, on_disk: content.clone(), content });
    };
    let (recorded, old) = read_note(store, latest, &path, &file.note)?;
    let content = render(Some(&recorded), &change.fact)?;
    let on_disk = as_on_disk(&content, &recorded, &old);
    Ok(Plan { path, from: None, old: Some(old), content: content.into_bytes(), on_disk })
}

fn carry_out(
    store: &VaultStore,
    lock: &File,
    plans: &[Plan],
    message: &str,
    date: &str,
    undo: &mut Undo,
    held: &mut Option<Index>,
) -> Result<(), Stop> {
    for plan in plans {
        match (&plan.from, &plan.old) {
            (Some(from), Some(old)) => {
                undo.rename(&store.root, (from, &plan.path), old, &plan.on_disk)?;
            }
            (_, old) => undo.write(&store.root, &plan.path, old.as_deref(), &plan.on_disk)?,
        }
    }
    let paths: Vec<_> = plans.iter().map(|plan| plan.path.as_str()).collect();
    let recorded = store.git.hashes(&paths, true)?;
    let mut wanted = store.git.hashes(&paths, false)?;
    for (plan, wanted) in plans.iter().zip(&mut wanted) {
        if plan.content != plan.on_disk {
            *wanted = store.git.hash(&plan.content)?;
        }
    }
    if recorded.len() != plans.len() || wanted.len() != plans.len() {
        return Err(failed("Git did not say what it would record: update Git").into());
    }
    if let Some((path, _)) =
        paths.iter().zip(recorded.iter().zip(&wanted)).find(|(_, (is, wanted))| is != wanted)
    {
        return Err(failed(format!(
            "Git is set to change {path} as it records it (line endings or a filter), so it would not come back \
             as written: add the line `*.md -text -filter` to .gitattributes and commit that first"
        ))
        .into());
    }
    let left = plans.iter().filter_map(|plan| plan.from.as_deref());
    let paths: Vec<&str> = paths.into_iter().chain(left).collect();
    let started = Instant::now();
    let index = loop {
        if let Some(index) = Index::hold(&store.git)? {
            break held.insert(index);
        }
        if started.elapsed() >= PATIENCE {
            return Err(Stop::Busy(format!("{} exists", store.git.dir.join("index.lock").display())));
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    until_free(|| store.git.add(lock, &index.ours, &paths))?;
    index.show()?;
    until_free(|| store.git.commit(lock, &index.ours, &paths, message, date))
}

/// Runs a Git command again while someone else holds Git's own lock.
fn until_free(command: impl Fn() -> Result<Output, StoreError>) -> Result<(), Stop> {
    let started = Instant::now();
    loop {
        let output = command()?;
        if output.status.success() {
            return Ok(());
        }
        // Git's words depend on the person's language, but file names do not.
        let reason = stderr(&output);
        let locked = reason.contains("index.lock");
        if locked && started.elapsed() < PATIENCE {
            std::thread::sleep(Duration::from_millis(25));
        } else if locked {
            return Err(Stop::Busy(reason));
        } else {
            let said = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            let reason =
                [reason, said].into_iter().filter(|text| !text.is_empty()).collect::<Vec<_>>().join("\n");
            return Err(failed(format!("Git refused, and everything is as it was. It said: {reason}")).into());
        }
    }
}

fn message(changes: &[Change<'_>], by: &Author) -> Result<String, StoreError> {
    let name = |change: &Change<'_>| match &change.write.from {
        Some(from) => format!("{from} to {}", change.write.key),
        None => change.write.key.to_string(),
    };
    let mut names: Vec<_> = changes.iter().take(3).map(name).collect();
    if changes.len() > 3 {
        names.push(format!("{} more", changes.len() - 3));
    }
    let known = TRAILERS.iter().zip(by.names());
    let mut lines: Vec<String> =
        known.filter_map(|(trailer, (_, name))| Some(format!("{trailer}: {}", name?))).collect();
    for Change { write, is_new, .. } in changes {
        if let Some(from) = &write.from {
            lines.push(format!("{MOVED}: {from} {}", write.key));
        }
        if let (Some(made), true) = (&write.made, is_new) {
            let made = serde_json::to_string(made).map_err(|error| failed(error.to_string()))?;
            lines.push(format!("{MADE}: {} {made}", write.key));
        }
    }
    let title = format!("factkeep: {}", names.join(", "));
    // Git reads such lines only from the last paragraph.
    Ok(if lines.is_empty() { title } else { format!("{title}\n\n{}", lines.join("\n")) })
}
