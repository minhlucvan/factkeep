//! The one who keeps the index of a space up to date. Only this thread writes to the file.

use std::any::Any;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use factkeep_contract::{CommitId, Store};
use rusqlite::ErrorCode;
use tokio::sync::watch;

use super::file::{Index, Stands, Unfit, damage};
use super::files::{FileWords, ReadFiles, Unread};
use super::lines::{Changed, Changes, Known};

/// How many facts are read at once.
const PART: usize = 500;
/// How many connections stay open for those who read from the file. More are opened when more ask at once.
const READERS: usize = 4;
/// How long to rest before looking again whether the lines in memory are as far as the file.
const SHORTLY: Duration = Duration::from_millis(1);

/// After this long it looks by itself, if nobody woke it: another program may have written, or the disk has room again.
const LOOK: Duration = Duration::from_secs(15);

/// Why the index cannot answer now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Behind {
    /// How far it is.
    pub(crate) upto: CommitId,
    /// How far it has to come.
    pub(crate) last: CommitId,
    /// What is wrong, if it is more than that it needs time.
    pub(crate) why: Option<String>,
}

/// Rings when something was written.
#[derive(Clone, Default)]
pub(crate) struct Bell(Arc<Shared>);

impl Bell {
    pub(crate) fn ring(&self) {
        self.0.change(|state| state.asked = true);
    }
}

/// Follows the store of one space, until it is dropped.
pub(crate) struct Follower {
    shared: Arc<Shared>,
    folder: PathBuf,
    thread: Option<JoinHandle<()>>,
}

struct Shared {
    state: Mutex<State>,
    /// Rings for each change of the state.
    bell: Condvar,
    /// Up to which commit whoever asks finds everything. It tells those who wait for news.
    heard: watch::Sender<CommitId>,
    /// Keeps a look for damage and a replacement of the file from overlapping: Windows removes no file that another
    /// still has open.
    gate: Mutex<()>,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            state: Mutex::default(),
            bell: Condvar::new(),
            heard: watch::Sender::new(CommitId(0)),
            gate: Mutex::default(),
        }
    }
}

struct State {
    stands: Stands,
    /// The lines of the pages as of there. They count only while the index is whole.
    known: Arc<Known>,
    /// Those who read from the file, while nobody does.
    readers: Vec<Index>,
    /// Goes up with each new file, because whoever has the old one open still reads that.
    file: u64,
    /// Someone waited in vain for the first building, so that one takes long.
    is_slow: bool,
    /// Someone wants it to look.
    asked: bool,
    stop: bool,
    /// Why the last try failed.
    trouble: Option<String>,
    /// How many tries failed.
    failed: u64,
    /// What is damaged in the file.
    broken: Option<String>,
    /// The files of a page that somebody has read, and their words.
    read: Option<(Unread, FileWords)>,
}

impl Default for State {
    fn default() -> Self {
        let stands = Stands { upto: CommitId(0), whole: false };
        Self {
            stands,
            known: Arc::default(),
            readers: Vec::new(),
            file: 0,
            is_slow: false,
            asked: false,
            stop: false,
            trouble: None,
            failed: 0,
            broken: None,
            read: None,
        }
    }
}

impl State {
    /// Whoever looked into this file found it damaged. If another one took its place since, that says nothing.
    fn say_broken(&mut self, file: u64, why: String) {
        if self.file == file {
            self.broken = Some(why);
        }
    }
}

impl Shared {
    /// It is never held while something is read or written, so it is whole also after a panic.
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.lock());
        self.bell.notify_all();
    }

    /// Keeps a look for damage and a replacement of the file apart.
    fn gate(&self) -> MutexGuard<'_, ()> {
        self.gate.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The readers kept for later. Whoever replaces the file drops them before it removes it.
    fn take_readers(&self) -> Vec<Index> {
        std::mem::take(&mut self.lock().readers)
    }

    /// Call it once the new file is there. Then nobody who opened the one of before goes on with it.
    fn has_another_file(&self) {
        let old = {
            let mut state = self.lock();
            state.file += 1;
            // Whatever was wrong was wrong with the old one.
            state.broken = None;
            std::mem::take(&mut state.readers)
        };
        drop(old);
    }

    /// Sleeps until there is something to do. Says whether to go on.
    fn sleep(&self) -> bool {
        let rests = |state: &mut State| !(state.asked || state.stop || state.broken.is_some());
        let slept = self.bell.wait_timeout_while(self.lock(), LOOK, rests);
        let (mut state, _) = slept.unwrap_or_else(PoisonError::into_inner);
        // What is saved from here on is seen by the look that comes now, or asks once more.
        state.asked = false;
        !state.stop
    }
}

impl Follower {
    /// Begins to follow, and looks whenever the bell rings. `files` reads the words of files, on a thread of its own. `say`
    /// gets what belongs into the log.
    pub(crate) fn start(
        Bell(shared): Bell,
        folder: PathBuf,
        store: impl Store + 'static,
        files: ReadFiles,
        say: impl Fn(&str) + Send + 'static,
    ) -> io::Result<Self> {
        let work = Work {
            shared: Arc::clone(&shared),
            folder: folder.clone(),
            store,
            files,
            reading: None,
            say,
            said: None,
        };
        let thread = thread::Builder::new().name("index".into()).spawn(move || work.run())?;
        Ok(Self { shared, folder, thread: Some(thread) })
    }

    /// Up to which commit whoever asks finds everything.
    pub(crate) fn upto(&self) -> CommitId {
        *self.shared.heard.borrow()
    }

    /// The same for whoever waits until it is further.
    pub(crate) fn heard(&self) -> watch::Receiver<CommitId> {
        self.shared.heard.subscribe()
    }

    /// Whether the first building takes long. Nobody waits for it then.
    pub(crate) fn is_slow(&self) -> bool {
        self.shared.lock().is_slow
    }

    /// The pages with everything up to this commit. It waits for that, for at most so long.
    pub(crate) fn wait(&self, goal: CommitId, most: Duration) -> Result<Arc<Known>, Behind> {
        self.wait_for(goal, most, true)
    }

    /// The same for whoever goes on without them. That such a short wait was in vain says nothing about the next one.
    pub(crate) fn soon(&self, goal: CommitId, most: Duration) -> Option<Arc<Known>> {
        self.wait_for(goal, most, false).ok()
    }

    fn wait_for(&self, goal: CommitId, most: Duration, is_enough: bool) -> Result<Arc<Known>, Behind> {
        let until = Instant::now() + most;
        let mut state = self.shared.lock();
        let failed = state.failed;
        let mut has_asked = false;
        loop {
            let Stands { upto, whole } = state.stands;
            if whole && upto >= goal {
                return Ok(Arc::clone(&state.known));
            }
            // An old trouble may be over, so only that of a try since then counts.
            let why = state.trouble.clone().filter(|_| state.failed > failed);
            if !has_asked {
                has_asked = true;
                state.asked = true;
                self.shared.bell.notify_all();
            }
            let left = until.saturating_duration_since(Instant::now());
            if why.is_some() || left.is_zero() {
                state.is_slow |= !whole && is_enough;
                // Whoever did not wait for a new try is told what was wrong with the last one.
                let why = why.or_else(|| state.trouble.clone());
                return Err(Behind { upto, last: goal, why });
            }
            state = self.shared.bell.wait_timeout(state, left).unwrap_or_else(PoisonError::into_inner).0;
        }
    }
}

impl Follower {
    /// The same, with an answer from the file that is of the same moment. `ask` may be called again.
    pub(crate) fn ask<T>(
        &self,
        goal: CommitId,
        most: Duration,
        ask: impl Fn(&Index) -> rusqlite::Result<T>,
    ) -> Result<(Arc<Known>, T), Behind> {
        let until = Instant::now() + most;
        loop {
            let known = self.wait(goal, until.saturating_duration_since(Instant::now()))?;
            let behind = |why| Behind { upto: known.upto, last: goal, why };
            let (index, file) = self.reader().map_err(|error| behind(Some(error.to_string())))?;
            let answer = (|| {
                let _moment = index.connection.unchecked_transaction()?;
                // The file is a little ahead while the lines of a change are on their way into memory.
                let is_same = index.stands()? == Stands { upto: known.upto, whole: true };
                is_same.then(|| ask(&index)).transpose()
            })();
            match answer {
                Ok(answer) => {
                    let mut state = self.shared.lock();
                    if state.file == file && state.readers.len() < READERS {
                        state.readers.push(index);
                    }
                    drop(state);
                    if let Some(answer) = answer {
                        return Ok((known, answer));
                    }
                }
                Err(error) if is_damage(&error) => {
                    // The file is built anew only once this reader is done with it: Windows removes no file that is
                    // still open.
                    drop(index);
                    self.shared.change(|state| state.say_broken(file, error.to_string()));
                }
                Err(error) => {
                    eprintln!("factkeep: the index could not answer: {error}");
                    return Err(behind(Some(error.to_string())));
                }
            }
            if Instant::now() >= until {
                return Err(behind(None));
            }
            thread::sleep(SHORTLY);
        }
    }

    /// Someone who reads, and which file it has.
    fn reader(&self) -> rusqlite::Result<(Index, u64)> {
        let (reader, file) = {
            let mut state = self.shared.lock();
            (state.readers.pop(), state.file)
        };
        Ok((reader.map_or_else(|| Index::reader(&self.folder), Ok)?, file))
    }
}

/// Whether the file is damaged, and not only this question wrong or the disk away.
fn is_damage(error: &rusqlite::Error) -> bool {
    let code = error.sqlite_error_code();
    matches!(code, Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase))
        || matches!(error, rusqlite::Error::FromSqlConversionFailure(..))
}

impl Drop for Follower {
    fn drop(&mut self) {
        self.shared.change(|state| state.stop = true);
        if let Some(thread) = self.thread.take() {
            // It says itself what went wrong.
            let _ = thread.join();
        }
    }
}

struct Work<S, L> {
    shared: Arc<Shared>,
    folder: PathBuf,
    store: S,
    files: ReadFiles,
    /// The thread that reads files now.
    reading: Option<JoinHandle<()>>,
    say: L,
    /// What was said last, so that a full disk is not told every 15 seconds.
    said: Option<String>,
}

impl<S: Store, L: Fn(&str)> Work<S, L> {
    fn run(mut self) {
        self.follow_on();
        // It holds the folder of the files, and somebody may open that again. What it reads has limits.
        if let Some(reading) = self.reading.take() {
            let _ = reading.join();
        }
    }

    fn follow_on(&mut self) {
        let mut checked = false;
        loop {
            // A mistake of ours in one page must not end the index for ever.
            let done = catch_unwind(AssertUnwindSafe(|| self.follow(&mut checked)));
            let trouble = match done {
                Ok(Ok(())) => return,
                Ok(Err(trouble)) => trouble,
                Err(panic) => reason(&*panic),
            };
            self.tell(&format!("the index cannot follow, and tries again: {trouble}"));
            self.shared.change(|state| {
                state.trouble = Some(trouble);
                state.failed += 1;
            });
            if !self.shared.sleep() {
                return;
            }
        }
    }

    fn tell(&mut self, what: &str) {
        if self.said.as_deref() != Some(what) {
            (self.say)(what);
            self.said = Some(what.to_owned());
        }
    }

    /// Follows until it is told to stop, or until something is in the way.
    fn follow(&mut self, checked: &mut bool) -> Result<(), String> {
        let (mut index, why) = {
            // A new file may take the place of the old one, which is done only while no look runs and no idle reader
            // is kept.
            let _gate = self.shared.gate();
            drop(self.shared.take_readers());
            let opened = Index::open(&self.folder, &self.store).map_err(|error| error.to_string())?;
            self.shared.has_another_file();
            opened
        };
        if let Some(why) = why {
            self.tell_anew(&why);
        } else if !*checked && index.stands().is_ok_and(|stands| stands.upto > CommitId(0)) {
            *checked = true;
            self.check();
        }
        // What memory does not have yet. At first that is everything.
        let mut changes = None;
        // Whether nothing but our own lines are in it. If it does not fit then, building it once more helps nobody.
        let mut is_anew = false;
        loop {
            let (is_stopped, broken) = {
                let mut state = self.shared.lock();
                (state.stop, state.broken.take())
            };
            if is_stopped {
                return Ok(());
            }
            let taken = match broken {
                Some(why) => Err(Unfit::Remove(why)),
                None => index.take(&self.store, PART),
            };
            let taken = taken.and_then(|taken| {
                self.show(&index, taken.stands, &mut changes, taken.changes)?;
                if taken.stands.whole {
                    self.words_of_files(&mut index)?;
                }
                Ok(taken.stands)
            });
            match taken {
                Ok(stands) => {
                    if stands.whole {
                        is_anew = false;
                        self.said = None;
                        if !self.shared.sleep() {
                            return Ok(());
                        }
                    }
                }
                Err(Unfit::Remove(why)) if !is_anew => {
                    is_anew = true;
                    self.tell_anew(&why);
                    changes = None;
                    self.shared.change(|state| {
                        state.stands = State::default().stands;
                        state.known = Arc::default();
                    });
                    // The old file goes away: idle readers are dropped first, and the writer is let go, so neither
                    // still has the file open when Windows removes it. The reader that found it broken dropped its
                    // own before telling.
                    index = {
                        let _gate = self.shared.gate();
                        drop(self.shared.take_readers());
                        drop(index);
                        let built = Index::anew(&self.folder).map_err(|error| error.to_string())?;
                        self.shared.has_another_file();
                        built
                    };
                }
                Err(Unfit::Remove(why)) => return Err(why),
                Err(Unfit::Keep(error)) => return Err(error.to_string()),
            }
        }
    }

    /// Writes the words of the files that were read meanwhile, and lets the next ones be read. That takes long, so it is
    /// done beside this thread: no search waits for a file.
    fn words_of_files(&mut self, index: &mut Index) -> Result<(), Unfit> {
        let read = self.shared.lock().read.take();
        // What was read can be here a moment before its thread has ended.
        if read.is_none() && self.reading.as_ref().is_some_and(|reading| !reading.is_finished()) {
            return Ok(());
        }
        if let Some(reading) = self.reading.take() {
            let _ = reading.join();
        }
        let mut is_busy = false;
        if let Some((unread, words)) = read {
            is_busy = matches!(words, FileWords::Busy);
            if let FileWords::Away(why) = &words {
                (self.say)(&format!(
                    "the files of a page cannot be read, so nobody finds their words: {why}"
                ));
            }
            index.put_files(&unread, &words)?;
        }
        // People open files too. The next look comes by itself.
        if is_busy {
            return Ok(());
        }
        let Some(unread) = index.next_unread()? else { return Ok(()) };
        let (shared, files) = (Arc::downgrade(&self.shared), Arc::clone(&self.files));
        let read = move || {
            // A mistake of ours in one file must not come again and again.
            let words = catch_unwind(AssertUnwindSafe(|| files(&unread.files)))
                .unwrap_or_else(|panic| FileWords::Away(reason(&*panic)));
            if let Some(shared) = shared.upgrade() {
                shared.change(|state| {
                    state.read = Some((unread, words));
                    state.asked = true;
                });
            }
        };
        // Without a thread for it, the next look tries again.
        self.reading = thread::Builder::new().name("files".into()).spawn(read).ok();
        Ok(())
    }

    /// Lets everyone see what was taken in, once it is whole. `before` is what memory does not have yet, and nothing if it
    /// has nothing.
    fn show(
        &self,
        index: &Index,
        stands: Stands,
        before: &mut Option<Changes>,
        changes: Changes,
    ) -> Result<(), Unfit> {
        if let Some(before) = before {
            before.add(changes);
        }
        let set = |state: &mut State| {
            state.stands = stands;
            state.trouble = None;
        };
        if !stands.whole {
            self.shared.change(set);
            return Ok(());
        }
        let old = if let Some(changes) = before {
            let changed = Changed::of(index, std::mem::take(changes))?;
            let mut state = self.shared.lock();
            // Nobody reads the lines now, so they need no copy.
            if let Some(known) = Arc::get_mut(&mut state.known) {
                known.take(changed);
                set(&mut state);
                None
            } else {
                let held = Arc::clone(&state.known);
                drop(state);
                // Only this thread changes them, so they are still the same. Nobody waits while they are copied.
                let mut next = Known::clone(&held);
                next.take(changed);
                state = self.shared.lock();
                state.known = Arc::new(next);
                set(&mut state);
                Some(held)
            }
        } else {
            let all = Arc::new(Known::all(index)?);
            *before = Some(Changes::default());
            let mut state = self.shared.lock();
            set(&mut state);
            state.is_slow = false;
            Some(std::mem::replace(&mut state.known, all))
        };
        // If nobody reads it any more, it goes away here, and not while others wait.
        drop(old);
        self.shared.bell.notify_all();
        self.shared.heard.send_if_modified(|heard| {
            let is_further = stands.upto > *heard;
            *heard = stands.upto.max(*heard);
            is_further
        });
        Ok(())
    }

    fn tell_anew(&mut self, why: &str) {
        self.tell(&format!("the index was thrown away and is built anew: {why}"));
    }

    /// Looks for damage beside the work, because SQLite often does not notice it by itself. Nobody waits for its
    /// answer.
    fn check(&self) {
        let (shared, folder) = (Arc::downgrade(&self.shared), self.folder.clone());
        let look = move || {
            let Some(shared) = shared.upgrade() else { return };
            let (file, found) = {
                // A new file is not made while this looks, and this does not look at one that is being made.
                let _gate = shared.gate();
                let file = shared.lock().file;
                (file, damage(&folder))
            };
            // If the file cannot be read now, whoever follows meets the same.
            if let Ok(Some(why)) = found {
                shared.change(|state| state.say_broken(file, why));
            }
        };
        // Without a thread for it, the next start looks.
        let _ = thread::Builder::new().name("index check".into()).spawn(look);
    }
}

fn reason(panic: &(dyn Any + Send)) -> String {
    let said = panic.downcast_ref::<String>().map(String::as_str);
    said.or_else(|| panic.downcast_ref::<&str>().copied()).unwrap_or("a mistake of ours").to_owned()
}

#[cfg(test)]
mod tests;
