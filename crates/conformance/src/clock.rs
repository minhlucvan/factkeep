#![allow(clippy::unwrap_used, reason = "this is for tests: a failure should stop them")]

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use factkeep_contract::{Clock, Timestamp};

/// A clock that moves only when a test moves it. It starts at the beginning of 2026.
#[derive(Clone, Debug)]
pub struct TestClock(Arc<AtomicI64>);

impl TestClock {
    /// A new clock.
    #[allow(clippy::new_without_default, reason = "a default clock would look like the real time")]
    pub fn new() -> Self {
        let clock = Self(Arc::new(AtomicI64::new(0)));
        clock.set("2026-01-01T00:00:00Z");
        clock
    }

    /// Moves the clock. Use whole seconds: some stores keep no more.
    pub fn set(&self, moment: &str) {
        self.0.store(moment.parse::<Timestamp>().unwrap().as_millis(), Ordering::SeqCst);
    }

    /// The clock to open a store with.
    pub fn clock(&self) -> Clock {
        let now = Arc::clone(&self.0);
        Arc::new(move || Timestamp::from_millis(now.load(Ordering::SeqCst)).unwrap())
    }
}
