//! Who may stay when every place is taken.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::Notify;

/// The connections that have not shown a good key yet, the oldest first.
#[derive(Default)]
pub(crate) struct Door {
    unknown: Mutex<(u64, BTreeMap<u64, Arc<Notify>>)>,
}

/// One connection. Each request on it carries a copy.
#[derive(Clone)]
pub(crate) struct Guest {
    door: Arc<Door>,
    number: u64,
    leave: Arc<Notify>,
    /// Whether a whole header came.
    asked: Arc<Notify>,
}

impl Door {
    pub(crate) fn enter(self: &Arc<Self>) -> Guest {
        let leave = Arc::new(Notify::new());
        let mut unknown = self.unknown.lock().unwrap_or_else(PoisonError::into_inner);
        let number = unknown.0;
        unknown.0 += 1;
        unknown.1.insert(number, Arc::clone(&leave));
        Guest { door: Arc::clone(self), number, leave, asked: Arc::default() }
    }

    /// Asks the one that has been here longest without a good key to leave, so that a new one gets in.
    pub(crate) fn make_room(&self) {
        let oldest = self.unknown.lock().unwrap_or_else(PoisonError::into_inner).1.pop_first();
        if let Some((_, leave)) = oldest {
            leave.notify_one();
        }
    }
}

impl Guest {
    /// It showed a good key, so it keeps its place.
    pub(crate) fn is_known(&self) {
        self.is_gone();
    }

    pub(crate) fn is_gone(&self) {
        self.door.unknown.lock().unwrap_or_else(PoisonError::into_inner).1.remove(&self.number);
    }

    pub(crate) fn has_asked(&self) {
        self.asked.notify_one();
    }

    pub(crate) async fn asks(&self) {
        self.asked.notified().await;
    }

    /// Ends this connection, although its answer is not over.
    pub(crate) fn leave(&self) {
        self.leave.notify_one();
    }

    /// Ends when it must make room for someone else, or leave.
    pub(crate) async fn must_leave(&self) {
        self.leave.notified().await;
    }
}
