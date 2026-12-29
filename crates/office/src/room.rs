//! How much memory one file may take, and how many files are worked on at one time.
//!
//! The size of a file says little about its memory: a few kilobytes can name one long text a million times. So
//! everything that is kept is counted before it is made.

use std::cell::Cell;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::Refusal;

const MB: usize = 1 << 20;
/// What a file may count without the turn for large files.
const SMALL: usize = 16 * MB;
/// What any file may count. A change was measured to take up to two and a half times as much, beside the file itself.
const MOST: usize = 128 * MB;
/// What the system needs beside each thing that is kept.
const BESIDE: usize = 32;
/// How many files are worked on at one time, beside the large one. The next ones wait.
const AT_ONCE: usize = 4;
/// How many files may wait for the large one to end. Each holds what it has read so far.
const WAITING: usize = 4;

/// Who is at work. There is one desk for the whole program.
struct Desk {
    now: Mutex<Now>,
    changed: Condvar,
    /// How long anyone waits before they are sent away.
    patience: Duration,
}

struct Now {
    small: usize,
    waiting: usize,
    large: bool,
}

static DESK: Desk = Desk::new(Duration::from_secs(10));

impl Desk {
    const fn new(patience: Duration) -> Self {
        let now = Now { small: 0, waiting: 0, large: false };
        Self { now: Mutex::new(now), changed: Condvar::new(), patience }
    }

    /// Three numbers are always whole, so one who fell over while holding them left nothing broken.
    fn now(&self) -> MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits until this is over, or says that it is not.
    fn wait<'a>(
        &'a self,
        now: MutexGuard<'a, Now>,
        is_busy: impl Fn(&Now) -> bool,
    ) -> (MutexGuard<'a, Now>, bool) {
        let waited = self.changed.wait_timeout_while(now, self.patience, |now| is_busy(now));
        let (now, _) = waited.unwrap_or_else(PoisonError::into_inner);
        let free = !is_busy(&now);
        (now, free)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    Nothing,
    Small,
    Large,
}

/// The turn of one call. It lasts until the call ends, and becomes the turn of a large file when it has to.
pub struct Turn<'a> {
    desk: &'a Desk,
    held: Cell<Held>,
}

impl Turn<'static> {
    /// Waits for a turn, but not for long.
    pub fn begin() -> Result<Self, Refusal> {
        Self::at(&DESK)
    }
}

impl<'a> Turn<'a> {
    fn at(desk: &'a Desk) -> Result<Self, Refusal> {
        let (mut now, free) = desk.wait(desk.now(), |now| now.small >= AT_ONCE);
        if !free {
            return Err(Refusal::Busy);
        }
        now.small += 1;
        Ok(Self { desk, held: Cell::new(Held::Small) })
    }

    /// Becomes the one large file. While it waits for that, others can work on small ones.
    fn grow(&self) -> Result<(), Refusal> {
        match self.held.get() {
            Held::Large => return Ok(()),
            Held::Nothing => return Err(Refusal::Busy),
            Held::Small => {}
        }
        let mut now = self.desk.now();
        if now.large && now.waiting >= WAITING {
            return Err(Refusal::Busy);
        }
        now.small -= 1;
        self.held.set(Held::Nothing);
        self.desk.changed.notify_all();
        now.waiting += 1;
        let (mut now, free) = self.desk.wait(now, |now| now.large);
        now.waiting -= 1;
        if !free {
            return Err(Refusal::Busy);
        }
        now.large = true;
        self.held.set(Held::Large);
        Ok(())
    }
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        let mut now = self.desk.now();
        match self.held.get() {
            Held::Small => now.small -= 1,
            Held::Large => now.large = false,
            Held::Nothing => {}
        }
        drop(now);
        self.desk.changed.notify_all();
    }
}

/// What one pass over a file has counted.
pub struct Room<'a> {
    turn: &'a Turn<'a>,
    used: Cell<usize>,
}

impl<'a> Room<'a> {
    pub fn new(turn: &'a Turn<'a>) -> Self {
        Self { turn, used: Cell::new(0) }
    }

    /// Counts this many bytes, before they are used. It may wait for another large file.
    pub fn take(&self, bytes: usize) -> Result<(), Refusal> {
        let used = self.used.get().saturating_add(bytes);
        if used > MOST {
            return Err(Refusal::TooLarge(format!(
                "its text would take more than {} MB of memory",
                MOST / MB
            )));
        }
        if used > SMALL {
            self.turn.grow()?;
        }
        self.used.set(used);
        Ok(())
    }

    /// Counts one thing of this type with this many bytes of words.
    pub fn take_one<T>(&self, words: usize) -> Result<(), Refusal> {
        self.take(size_of::<T>() + words + BESIDE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A desk where nobody waits long. The waiting of threads is tested in `tests/memory.rs`.
    const fn desk() -> Desk {
        Desk::new(Duration::from_millis(20))
    }

    fn at(desk: &Desk) -> Turn<'_> {
        Turn::at(desk).map_err(|refusal| refusal.to_string()).unwrap()
    }

    fn grow(turn: &Turn) -> Result<(), Refusal> {
        Room::new(turn).take(SMALL + 1)
    }

    fn nobody_is_at(desk: &Desk) -> bool {
        let now = desk.now();
        (now.small, now.waiting, now.large) == (0, 0, false)
    }

    /// Scenario: office-files: Nobody waits for ever
    #[test]
    fn only_one_is_large_and_the_next_is_sent_away() {
        let desk = desk();
        let (first, second) = (at(&desk), at(&desk));
        grow(&first).unwrap();
        // A second pass of the same call goes on with its turn.
        Room::new(&first).take(MOST).unwrap();
        // This much is small, whatever the limits are called.
        Room::new(&second).take(16 * MB).unwrap();
        assert_eq!(grow(&second), Err(Refusal::Busy));
        assert_eq!(grow(&second), Err(Refusal::Busy));
        drop(first);
        drop(second);
        assert!(nobody_is_at(&desk));
        grow(&at(&desk)).unwrap();
        assert!(nobody_is_at(&desk));
    }

    /// Scenario: office-files: Many small files at once
    #[test]
    fn only_some_are_worked_on_at_once() {
        let desk = desk();
        let mut turns: Vec<_> = (0..AT_ONCE).map(|_| at(&desk)).collect();
        assert!(Turn::at(&desk).is_err_and(|refusal| refusal == Refusal::Busy));
        // The large one leaves its place to a small one.
        grow(&turns[0]).unwrap();
        turns.push(at(&desk));
        assert!(Turn::at(&desk).is_err());
        turns.pop();
        turns.push(at(&desk));
        drop(turns);
        assert!(nobody_is_at(&desk));
    }

    /// Scenario: office-files: Nobody waits for ever
    #[test]
    fn only_some_wait_for_the_large_one() {
        let desk = desk();
        let large = at(&desk);
        grow(&large).unwrap();
        desk.now().waiting = WAITING;
        let next = at(&desk);
        assert_eq!(grow(&next), Err(Refusal::Busy));
        // Whoever had waited would have given up the small place.
        assert_eq!(desk.now().small, 1);
    }

    #[test]
    fn what_was_taken_adds_up() {
        let desk = desk();
        let turn = at(&desk);
        let room = Room::new(&turn);
        room.take(MOST - 1).unwrap();
        room.take_one::<u64>(0).unwrap_err();
        room.take(usize::MAX).unwrap_err();
        room.take(1).unwrap();
    }
}
