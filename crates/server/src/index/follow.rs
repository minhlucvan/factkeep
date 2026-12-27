//! The one who keeps the index of a space up to date. Only this thread writes to the file.

use std::any::Any;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use factkeep_contract::{CommitId, Store};

use super::file::{Index, Stands, Unfit, damage};
use crate::api::lists::PART;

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

/// Follows the store of one space, until it is dropped.
pub(crate) struct Follower {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    /// Rings for each change of the state.
    bell: Condvar,
}

struct State {
    stands: Stands,
    /// Someone wants it to look.
    asked: bool,
    stop: bool,
    /// Why the last try failed.
    trouble: Option<String>,
    /// How many tries failed.
    failed: u64,
    /// What is damaged in the file.
    broken: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        let stands = Stands { upto: CommitId(0), whole: false };
        Self { stands, asked: false, stop: false, trouble: None, failed: 0, broken: None }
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
    /// Begins to follow. `say` gets what belongs into the log.
    pub(crate) fn start(
        folder: PathBuf,
        store: impl Store + 'static,
        say: impl Fn(&str) + Send + 'static,
    ) -> io::Result<Self> {
        let shared = Arc::<Shared>::default();
        let work = Work { shared: Arc::clone(&shared), folder, store, say, said: None };
        let thread = thread::Builder::new().name("index".into()).spawn(move || work.run())?;
        Ok(Self { shared, thread: Some(thread) })
    }

    /// Something was written.
    pub(crate) fn wake(&self) {
        self.shared.change(|state| state.asked = true);
    }

    /// Up to which commit everything is in it.
    pub(crate) fn upto(&self) -> CommitId {
        self.shared.lock().stands.upto
    }

    /// Waits until everything up to this commit is in the index, for at most so long.
    pub(crate) fn wait(&self, goal: CommitId, most: Duration) -> Result<CommitId, Behind> {
        let until = Instant::now() + most;
        let mut state = self.shared.lock();
        let failed = state.failed;
        let mut has_asked = false;
        loop {
            let Stands { upto, whole } = state.stands;
            if whole && upto >= goal {
                return Ok(upto);
            }
            // An old trouble may be over, so only that of a try since then counts.
            let why = state.trouble.clone().filter(|_| state.failed > failed);
            let left = until.saturating_duration_since(Instant::now());
            if why.is_some() || left.is_zero() {
                return Err(Behind { upto, last: goal, why });
            }
            if !has_asked {
                has_asked = true;
                state.asked = true;
                self.shared.bell.notify_all();
            }
            state = self.shared.bell.wait_timeout(state, left).unwrap_or_else(PoisonError::into_inner).0;
        }
    }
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
    say: L,
    /// What was said last, so that a full disk is not told every 15 seconds.
    said: Option<String>,
}

impl<S: Store, L: Fn(&str)> Work<S, L> {
    fn run(mut self) {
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
        let (mut index, why) = Index::open(&self.folder, &self.store).map_err(|error| error.to_string())?;
        if let Some(why) = why {
            self.tell_anew(&why);
        } else if !*checked && index.stands().is_ok_and(|stands| stands.upto > CommitId(0)) {
            *checked = true;
            self.check();
        }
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
            match taken {
                Ok(taken) => {
                    self.shared.change(|state| {
                        state.stands = taken.stands;
                        state.trouble = None;
                    });
                    if taken.stands.whole {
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
                    self.shared.change(|state| state.stands = State::default().stands);
                    drop(index);
                    index = Index::anew(&self.folder).map_err(|error| error.to_string())?;
                }
                Err(Unfit::Remove(why)) => return Err(why),
                Err(Unfit::Keep(error)) => return Err(error.to_string()),
            }
        }
    }

    fn tell_anew(&mut self, why: &str) {
        self.tell(&format!("the index was thrown away and is built anew: {why}"));
    }

    /// Looks for damage beside the work, because SQLite often does not notice it by itself. Nobody waits for it.
    fn check(&self) {
        let (shared, folder) = (Arc::downgrade(&self.shared), self.folder.clone());
        let look = move || {
            // If the file cannot be read now, whoever follows meets the same.
            if let (Ok(Some(why)), Some(shared)) = (damage(&folder), shared.upgrade()) {
                shared.change(|state| state.broken = Some(why));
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
