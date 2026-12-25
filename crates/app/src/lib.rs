//! What people and agents can ask of Factkeep, over any store.
//!
//! Open a store, wrap it in [`Facts`], then ask or change. Every answer is data. Nothing here prints or ends the
//! program.

mod any_store;
mod ask;
mod author;
mod change;
mod error;
mod load;
mod project;
mod shapes;
mod words;

use std::sync::Arc;

use factkeep_contract::{Author, Clock, Store, Timestamp};

pub use any_store::{Address, AnyStore};
pub use author::author_from;
pub use change::Prepared;
pub use error::{Error, Report};
pub use factkeep_store_vault::Problem;
pub use project::{PROJECT_FILE, Project, first_moment, moment, system_clock};
pub use shapes::{
    Change, Check, Dependent, Explanation, Fields, Finding, Found, Moved, Place, Read, Reason, Search, Seen,
    Source, SourceSeen, View, Written, WrittenFact,
};

/// The facts of one store, seen through one view.
///
/// It starts at the latest facts. [`Facts::at`] fixes it to a past view, which can neither write nor be turned
/// into another view, so whoever gets such a handle cannot look ahead.
pub struct Facts<S = AnyStore> {
    store: Arc<S>,
    clock: Clock,
    view: View,
    by: Author,
}

impl<S: Store> Facts<S> {
    /// The latest facts of a store. Give it the clock the store was opened with.
    pub fn new(store: S, clock: Clock) -> Self {
        Self { store: Arc::new(store), clock, view: View::Latest, by: Author::default() }
    }

    /// The same facts, with this author named on every change made through them.
    pub fn by(self, author: Author) -> Self {
        Self { by: author, ..self }
    }

    /// The same store through another view. A past view refuses this.
    pub fn at(&self, view: View) -> Result<Self, Error> {
        if self.view != View::Latest {
            return Err(Error::FixedView);
        }
        Ok(Self { store: Arc::clone(&self.store), clock: Arc::clone(&self.clock), view, by: self.by.clone() })
    }

    /// The moment to judge dates by: the date of a past view, or else the present.
    fn now(&self) -> Timestamp {
        match self.view {
            View::Latest => (self.clock)(),
            View::AsOf(date) | View::PublicBy(date) => date,
        }
    }
}
