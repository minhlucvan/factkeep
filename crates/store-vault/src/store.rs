//! Commits facts without touching anything else.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::process::Output;
use std::sync::Arc;
use std::time::{Duration, Instant};

use factkeep_contract::{
    Author, CommitId, Committed, Expected, Key, Record, StoreError, Timestamp, Version, Write,
};

use crate::files::{self, Undo};
use crate::git::{TRAILERS, failed, stderr};
use crate::history::State;
use crate::index::Index;
use crate::{Latest, VaultStore, journal, note};

/// How long to wait for a person's own Git command.
const PATIENCE: Duration = Duration::from_secs(3);

/// One note to write.
struct Plan {
    path: String,
    /// What is on disk now. `None` for a new note.
    old: Option<Vec<u8>>,
    /// What Git should record.
    content: Vec<u8>,
    /// What goes on disk: the same, or with the line endings Git made there.
    on_disk: Vec<u8>,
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
    let mut written = BTreeSet::new();
    for write in writes {
        write.check()?;
        if !written.insert(&write.key) {
            return Err(StoreError::DuplicateWrite(write.key.clone()));
        }
        if !expected.iter().any(|seen| seen.key == write.key) {
            return Err(StoreError::MissingExpectation(write.key.clone()));
        }
    }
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
                return Err(failed(format!(
                    "another program is using this Git repository: try again when it is done. Git said: {reason}"
                )));
            }
        }
    }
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

    let at = latest.at();
    let current = |key: &Key| -> Result<Option<&Arc<Record>>, StoreError> {
        Ok(latest.state().records(std::iter::once(key), at)?.pop().flatten())
    };
    for Expected { key, version } in expected {
        let actual = current(key)?.map(|record| record.version);
        if actual != *version {
            return Err(StoreError::Conflict { key: key.clone(), expected: *version, actual }.into());
        }
    }

    let mut versions = Vec::with_capacity(writes.len());
    let mut numbers = BTreeMap::new();
    for write in writes {
        let version = match current(&write.key)? {
            Some(record) if record.fact == write.fact => record.version,
            _ => {
                let count = recorded.facts.get(&write.key).map_or(0, |timeline| timeline.records.len());
                let version = Version(count as u64 + 1);
                numbers.insert(write.key.clone(), version);
                version
            }
        };
        versions.push(version);
    }
    let changes: Vec<_> = writes.iter().filter(|write| numbers.contains_key(&write.key)).collect();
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

    let message = message(&changes, by);
    if !message.is_ascii()
        && let Some(encoding) = store.git.other_encoding()?
    {
        return Err(failed(format!(
            "Git is set to label commit messages as {encoding}, which would garble the name of the author: \
             run `git config i18n.commitEncoding UTF-8` first"
        ))
        .into());
    }

    let plans =
        changes.iter().map(|write| plan(store, &latest, write, &numbers)).collect::<Result<Vec<_>, _>>()?;
    let minutes = latest.history.config.minutes_ahead;
    let sign = if minutes < 0 { '-' } else { '+' };
    let date = format!("@{seconds} {sign}{:02}{:02}", minutes.abs() / 60, minutes.abs() % 60);

    journal::begin(&store.git, plans.iter().map(|plan| (plan.path.as_str(), plan.on_disk.as_slice())))?;
    let mut undo = Undo::default();
    let mut index = None;
    let stopped = carry_out(store, lock, &plans, &message, &date, &mut undo, &mut index).err();
    // Git can fail after it has made the commit, and a hook can change what is in it. Only reading it tells.
    let now = store.recorded().map_err(|error| lost(&error));
    if stopped.is_some() && now.as_ref().map_or(true, |now| find(&now.state, &changes, &numbers).is_none()) {
        let shown = index.map_or(Ok(()), Index::back);
        let kept = undo.back(&store.git)?;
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
    let Some(record) = find(&now.state, &changes, &numbers) else {
        return Err(failed(
            "the commit was made, but what it holds is not what was written: a Git hook changed the note, \
             or someone committed at the same moment. Read the facts again before you go on",
        )
        .into());
    };
    released.map_err(|error| {
        failed(format!("the commit was made, but Git's list of files is still locked. {error}"))
    })?;
    Ok(Committed { commit: record.0, recorded_at: record.1, versions })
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

/// The commit and date of the new versions, if they hold exactly what was asked.
fn find(
    state: &State,
    changes: &[&Write],
    numbers: &BTreeMap<Key, Version>,
) -> Option<(CommitId, Timestamp)> {
    let mut found = None;
    for write in changes {
        let record = state.facts.get(&write.key)?.version(*numbers.get(&write.key)?)?;
        if record.fact != write.fact {
            return None;
        }
        found = Some((record.commit, record.recorded_at));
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
        for source in &write.fact.rests_on {
            let count = recorded.facts.get(&source.key).map_or(0, |timeline| timeline.records.len());
            if source.version.0 > count as u64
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

fn plan(
    store: &VaultStore,
    latest: &Latest,
    write: &Write,
    numbers: &BTreeMap<Key, Version>,
) -> Result<Plan, StoreError> {
    let (state, config) = (&latest.history.state, &latest.history.config);
    let key = &write.key;
    let path = state.owner(key).map_or_else(|| format!("{key}.md"), str::to_owned);
    let full = store.root.join(&path);
    files::check_folders(&store.root, &path)?;
    let render = |old: Option<&str>| {
        note::render(old, &write.fact, config, |note| state.meaning(note, &path, key, numbers))
            .map_err(|reason| failed(format!("`{key}` cannot be written to {path}: {reason}")))
    };

    let Some(file) = state.files.get(&path).filter(|_| state.owner(key).is_some()) else {
        let taken = latest.state().files.keys().find(|other| other.to_lowercase() == path);
        if taken.is_some() || full.symlink_metadata().is_ok() {
            let taken = taken.unwrap_or(&path);
            return Err(failed(format!(
                "{taken} is already there and is not this fact: move it, make it a fact, or use another key"
            )));
        }
        let content = render(None)?.into_bytes();
        return Ok(Plan { path, old: None, on_disk: content.clone(), content });
    };

    let old = files::read(&full)?.ok_or_else(|| {
        failed(format!("{path} is not on disk: run `git checkout -- {path}` to get it back"))
    })?;
    let holds = |text: &str| note::parse(text, config) == *file.note;
    let text = std::str::from_utf8(&old).ok();
    if let Some(text) = text.filter(|text| holds(text)) {
        let content = render(Some(text))?.into_bytes();
        return Ok(Plan { path, on_disk: content.clone(), content, old: Some(old) });
    }
    // Git can be set to give files Windows line endings on disk only.
    let recorded = text.map(|text| text.replace("\r\n", "\n")).filter(|text| holds(text)).ok_or_else(|| {
        failed(format!(
            "{path} differs from what Git recorded, although Git sees no change: a filter such as encryption \
             rewrites it, and the store does not write such notes"
        ))
    })?;
    let content = render(Some(&recorded))?;
    let on_disk = content.replace('\n', "\r\n").into_bytes();
    Ok(Plan { path, content: content.into_bytes(), on_disk, old: Some(old) })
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
        undo.write(&store.root, &plan.path, plan.old.as_deref(), &plan.on_disk)?;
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

fn message(changes: &[&Write], by: &Author) -> String {
    let mut names: Vec<_> = changes.iter().take(3).map(|write| write.key.as_str()).collect();
    let more = format!("{} more", changes.len().saturating_sub(3));
    if changes.len() > 3 {
        names.push(&more);
    }
    let mut message = format!("factkeep: {}", names.join(", "));
    let known = TRAILERS.iter().zip(by.names()).filter_map(|(trailer, (_, name))| Some((trailer, name?)));
    for (index, (trailer, name)) in known.enumerate() {
        // Git reads trailers only from the last paragraph.
        message += if index == 0 { "\n\n" } else { "\n" };
        message += &format!("{trailer}: {name}");
    }
    message
}
