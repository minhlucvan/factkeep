//! Work that begins as a page. A person writes it, hands over what is on the screen, and exactly that is the order.

use factkeep_contract::{Key, Store};

use crate::shapes::{Around, GiveTask, Line, Who, WorkPage};
use crate::{Error, Team};

impl<S: Store> Team<S> {
    /// Hands the page of a task over as it is on the screen. `around` says where the links on it lead: those pages come with
    /// the task as information. Needs `work`, and the same person as [`Team::move_task`].
    pub async fn give_task(&self, who: &Who, ask: &GiveTask, around: &Around) -> Result<Line, Error> {
        // Not written yet: `tests/work_pages.rs` says what it must do.
        let _ = (who, around);
        Err(Error::NotFound(ask.task.clone()))
    }

    /// What a page says about the task that it is. `None` for any other page. Needs `read`.
    pub async fn page_of_work(&self, who: &Who, page: &Key) -> Result<Option<WorkPage>, Error> {
        // Not written yet: `tests/work_pages.rs` says what it must do.
        let _ = (who, page);
        Ok(None)
    }
}
