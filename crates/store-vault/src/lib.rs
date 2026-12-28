//! A Factkeep store in a folder of Markdown notes, with Git as its history.
//!
//! A note is a fact if its front matter has a `status` the store knows. Settings are in `factkeep.toml`.

mod care;
mod config;
mod files;
mod flow;
mod git;
mod history;
mod index;
mod journal;
mod links;
mod lists;
mod names;
mod note;
mod push;
mod store;

use std::collections::BTreeMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use factkeep_contract::{
    At, Author, Clock, Commit, CommitId, Committed, Key, Page, Record, Store, StoreError, Timestamp,
    all_or_unreadable,
};

use crate::git::{Git, Status, failed};
use crate::history::{Change, History, State, Step, Then};
use crate::note::{Mistake, Note};

pub use push::{NotPushed, Pushed};

/// Something in the folder that the store cannot use, or a link that leads nowhere.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Problem {
    /// The file, from the vault's folder.
    pub path: String,
    /// The line, from 1, if one line is at fault.
    pub line: Option<usize>,
    /// What is wrong.
    pub problem: String,
    /// What to do about it.
    pub fix: String,
}

/// Reads and writes notes in a folder that Git tracks.
pub struct VaultStore {
    root: PathBuf,
    git: Git,
    clock: Clock,
    /// The last history read. It is used again only if Git's last commit and the settings are the same.
    known: Mutex<Option<Arc<History>>>,
    /// The last edits read. While they stay the same, so does the date they were first seen.
    edits: Mutex<Option<Edits>>,
}

/// Edits on disk that are not committed, on top of one history.
struct Edits {
    history: Arc<History>,
    changes: Vec<Change>,
    state: Arc<State>,
}

/// The notes as they are on disk now.
struct Latest {
    history: Arc<History>,
    status: Status,
    /// The state with the edits that are not committed, if there are any.
    edited: Option<Arc<State>>,
    /// The date a commit made now would get.
    now: Timestamp,
}

impl Latest {
    fn state(&self) -> &State {
        self.edited.as_deref().unwrap_or(&self.history.state)
    }

    fn then(&self) -> Then<'_> {
        Then { state: self.state(), at: self.at() }
    }

    /// The last commit, or the one that will hold the edits.
    fn at(&self) -> CommitId {
        CommitId(self.history.last().0 + u64::from(self.edited.is_some()))
    }
}

impl VaultStore {
    /// Opens a folder inside a Git repository.
    pub fn open(path: &Path, clock: Clock) -> Result<Self, StoreError> {
        // Windows gives a resolved path a form that Git does not accept, so there it stays as it was given.
        let root = if cfg!(windows) { std::path::absolute(path) } else { path.canonicalize() };
        let root = root.map_err(|error| failed(format!("{} cannot be opened: {error}", path.display())))?;
        if !root.is_dir() {
            return Err(failed(format!(
                "{} is not a folder: open the folder that holds the notes",
                path.display()
            )));
        }
        let store =
            Self { git: Git::open(&root)?, root, clock, known: Mutex::default(), edits: Mutex::default() };
        // A hook of our own commit reads while that commit is still being made.
        if journal::is_there(&store.git) && !files::inside_own_commit(&store.git) {
            // Whoever may only read here can still read, and a write says what is wrong. But while Git is busy, what is
            // left would look like the work of someone else.
            if let Ok(lock) = files::lock(&store.git)
                && let Ok(Some(reason)) = store.take_back(&lock)
            {
                return Err(store::busy(&reason));
            }
        }
        store.recorded()?;
        Ok(store)
    }

    /// Everything a person should fix in the notes as they are on disk now.
    pub fn problems(&self) -> Result<Vec<Problem>, StoreError> {
        care::problems(&self.root, &self.git, &self.latest()?)
    }

    /// How many minutes days here are ahead of UTC, if `factkeep.toml` says so.
    pub fn utc_offset(&self) -> Result<Option<i32>, StoreError> {
        Ok(self.recorded()?.config.offset())
    }

    /// Rewrites the generated lists inside notes. Returns the files that changed, or would change if `dry_run`.
    pub fn build_lists(&self, dry_run: bool) -> Result<Vec<String>, StoreError> {
        if dry_run {
            return lists::build(&self.root, &self.latest()?, true);
        }
        let _lock = self.lock()?;
        lists::build(&self.root, &self.latest_unlocked()?, false)
    }

    /// Keeps every other program out, and takes back what a killed one left.
    fn lock(&self) -> Result<File, StoreError> {
        let lock = files::lock(&self.git)?;
        match self.take_back(&lock)? {
            Some(reason) => Err(store::busy(&reason)),
            None => Ok(lock),
        }
    }

    /// Waits a moment if someone else uses Git. If they still do then, it says what Git said.
    fn take_back(&self, lock: &File) -> Result<Option<String>, StoreError> {
        let started = Instant::now();
        loop {
            let reason = journal::take_back(&self.root, &self.git, lock)?;
            if reason.is_none() || started.elapsed() >= store::PATIENCE {
                return Ok(reason);
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    /// The history up to Git's last commit.
    fn recorded(&self) -> Result<Arc<History>, StoreError> {
        self.history(self.git.head()?)
    }

    fn history(&self, head: Option<String>) -> Result<Arc<History>, StoreError> {
        let settings = files::read(&self.root.join(config::FILE))?.unwrap_or_default();
        let before = self.known.lock().map_err(|_| stopped())?.clone();
        let history = History::load(&self.git, head, settings, before.as_ref())?;
        *self.known.lock().map_err(|_| stopped())? = Some(Arc::clone(&history));
        Ok(history)
    }

    /// The notes on disk, never in the middle of a commit of ours.
    fn latest(&self) -> Result<Latest, StoreError> {
        let _lock = files::lock_shared(&self.git)?;
        self.latest_unlocked()
    }

    fn latest_unlocked(&self) -> Result<Latest, StoreError> {
        let status = self.git.status()?;
        let history = self.history(status.head.clone())?;
        let clock = (self.clock)();
        // Git keeps whole seconds. Rounding up means a fact can appear late, never early.
        let up = clock.as_millis().div_euclid(1000) + i64::from(clock.as_millis().rem_euclid(1000) != 0);
        let now = Timestamp::from_millis(up * 1000).map_err(|error| failed(error.to_string()))?;
        let now = history.last_recorded().map_or(now, |last| now.max(last));
        let mut changes = Vec::with_capacity(status.changed.len());
        for (path, conflict) in &status.changed {
            let content = files::read(&self.root.join(path))?;
            let note = content.map(|content| {
                let mut note: Note = note::parse_bytes(&content, &history.config);
                if *conflict {
                    note.mistakes.insert(0, unsolved());
                }
                Arc::new(note)
            });
            changes.push((path.clone(), note));
        }
        let edited = if changes.is_empty() { None } else { Some(self.edited(&history, changes, now)?) };
        Ok(Latest { history, status, edited, now })
    }

    /// The state with these edits. Reading the same edits twice gives the same answer.
    fn edited(
        &self,
        history: &Arc<History>,
        changes: Vec<Change>,
        now: Timestamp,
    ) -> Result<Arc<State>, StoreError> {
        let mut known = self.edits.lock().map_err(|_| stopped())?;
        if let Some(edits) = known.as_ref()
            && Arc::ptr_eq(&edits.history, history)
            && edits.changes == changes
        {
            return Ok(Arc::clone(&edits.state));
        }
        let mut state = history.state.clone();
        let by = Author::default();
        let (commit, made) = (CommitId(history.last().0 + 1), BTreeMap::new());
        let step = Step { commit, recorded_at: now, by: &by, made, is_recorded: false };
        state.apply(changes.clone(), Vec::new(), step);
        let state = Arc::new(state);
        *known = Some(Edits { history: Arc::clone(history), changes, state: Arc::clone(&state) });
        Ok(state)
    }

    /// Reads a state at a commit, with the edits on disk only for the latest view.
    fn view<T>(
        &self,
        at: At,
        read: impl FnOnce(&Then<'_>) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        if at == At::Latest {
            let latest = self.latest()?;
            read(&latest.then())
        } else {
            let history = self.recorded()?;
            read(&Then { state: &history.state, at: history.resolve(at)? })
        }
    }
}

fn stopped() -> StoreError {
    failed("a reader stopped part way: open the store again")
}

fn unsolved() -> Mistake {
    Mistake {
        line: None,
        problem: "it has a merge conflict that is not solved".into(),
        fix: "solve the conflict and run `git add` on the file".into(),
    }
}

impl Store for VaultStore {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.view(at, |then| then.records(keys.iter()))
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.view(at, |then| all_or_unreadable(keys.iter().map(|key| then.history(key))))
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        page.check_only_words()?;
        self.view(at, |then| {
            // A key that cannot be read is listed too: reading it then says why.
            Ok(then
                .standing()
                .filter(|key| scope.is_none_or(|scope| key.is_within(scope)))
                .filter(|key| page.after.as_ref().is_none_or(|after| *key > after))
                .take(page.limit)
                .cloned()
                .collect())
        })
    }

    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        commit.check_only_writes()?;
        let Commit { writes, expected, by, .. } = commit;
        store::commit(self, &writes, &expected, &by)
    }
}
