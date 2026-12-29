//! How much memory one file may take. The size of a file says little about that: a few kilobytes can name one long
//! text a million times. So everything that is kept is counted before it is made.

use std::cell::{Cell, OnceCell};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::Refusal;

const MB: usize = 1 << 20;
/// What a file may count without waiting for others.
const SMALL: usize = 16 * MB;
/// What any file may count. A change was measured to take up to two and a half times as much, beside the file itself.
const MOST: usize = 128 * MB;
/// What the system needs beside each thing that is kept.
const BESIDE: usize = 32;

/// Whoever holds it works on a large file. There is one for the whole program.
static LARGE: Mutex<()> = Mutex::new(());

/// The turn of one call. It is taken when the first file of the call becomes large, and given back at its end.
#[derive(Default)]
pub struct Turn(OnceCell<MutexGuard<'static, ()>>);

/// What one pass over a file has counted.
pub struct Room<'a> {
    turn: &'a Turn,
    used: Cell<usize>,
}

impl<'a> Room<'a> {
    pub fn new(turn: &'a Turn) -> Self {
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
            // Nothing is kept in it, so one who fell over while holding it left nothing broken.
            self.turn.0.get_or_init(|| LARGE.lock().unwrap_or_else(PoisonError::into_inner));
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
    use std::sync::mpsc::{TryRecvError, channel};
    use std::thread;

    use super::*;

    #[test]
    fn only_one_is_large_at_a_time() {
        let turn = Turn::default();
        Room::new(&turn).take(SMALL + 1).unwrap();
        let (done, wait) = channel();
        thread::scope(|scope| {
            scope.spawn(move || {
                let turn = Turn::default();
                Room::new(&turn).take(SMALL).unwrap();
                done.send("small").unwrap();
                // A second pass of one call does not wait for the first.
                Room::new(&turn).take(SMALL + 1).unwrap();
                Room::new(&turn).take(MOST).unwrap();
                done.send("large").unwrap();
            });
            assert_eq!(wait.recv(), Ok("small"));
            thread::sleep(std::time::Duration::from_millis(100));
            assert_eq!(wait.try_recv(), Err(TryRecvError::Empty));
            drop(turn);
            assert_eq!(wait.recv(), Ok("large"));
        });
    }

    #[test]
    fn what_was_taken_adds_up() {
        let turn = Turn::default();
        let room = Room::new(&turn);
        room.take(MOST - 1).unwrap();
        room.take_one::<u64>(0).unwrap_err();
        room.take(usize::MAX).unwrap_err();
        room.take(1).unwrap();
    }
}
