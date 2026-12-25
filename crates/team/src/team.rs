use std::sync::Arc;

use factkeep_contract::{Clock, CommitId, Key, Store};
use serde_json::Value;

use crate::Error;
use crate::shapes::{
    Answer, Ask, Assign, Assigned, Board, BoardAsk, Changes, ClaimAsk, Claimed, GiveUp, Held, Inbox, Line,
    Outbox, Push, Pushed, Story, Who,
};

/// Says whether the files that an artifact names are there, and if not, what is wrong.
type Files = Arc<dyn Fn(&Key, &Value) -> Result<(), String> + Send + Sync>;

/// The tasks and artifacts of one workspace.
///
/// Make one for each store and keep it: it holds an index in memory, which follows the store. Several programs
/// may each have one over the same store.
pub struct Team<S> {
    store: Arc<S>,
    clock: Clock,
    files: Files,
}

impl<S: Store> Team<S> {
    /// A team over a store. Give it the clock the store was opened with.
    pub fn new(store: Arc<S>, clock: Clock) -> Self {
        Self { store, clock, files: Arc::new(|_, _| Ok(())) }
    }

    /// The same team, which refuses an artifact if this function does.
    pub fn with_files(
        self,
        files: impl Fn(&Key, &Value) -> Result<(), String> + Send + Sync + 'static,
    ) -> Self {
        Self { files: Arc::new(files), ..self }
    }

    /// What this caller holds, and what it can claim now. Needs the role `read`.
    pub async fn inbox(&self, _who: &Who) -> Result<Inbox, Error> {
        self.not_built()
    }

    /// Claims the task that is named, or the oldest that is ready. `None` if no task is ready. Needs `work`.
    pub async fn claim(&self, _who: &Who, _ask: &ClaimAsk) -> Result<Option<Claimed>, Error> {
        self.not_built()
    }

    /// Holds a task for longer, counted from now: 1 to 240 minutes, and 30 if none are given. Needs `work`.
    pub async fn renew(&self, _who: &Who, _held: &Held, _minutes: Option<u32>) -> Result<Claimed, Error> {
        self.not_built()
    }

    /// Asks for tasks. All are made, or none. Needs `work`.
    pub async fn assign(&self, _who: &Who, _ask: &Assign) -> Result<Assigned, Error> {
        self.not_built()
    }

    /// Writes artifacts, facts, the end of a task and new tasks in one commit, or nothing. Needs `work`. What
    /// anyone with less than `approve` writes is proposed.
    pub async fn push(&self, _who: &Who, _push: &Push) -> Result<Pushed, Error> {
        self.not_built()
    }

    /// Ends a claim with a question for a person. Needs `work`.
    pub async fn ask(&self, _who: &Who, _ask: &Ask) -> Result<Line, Error> {
        self.not_built()
    }

    /// Answers for a task that waits, or drops any task that is not finished. Needs `approve`.
    pub async fn answer(&self, _who: &Who, _answer: &Answer) -> Result<Line, Error> {
        self.not_built()
    }

    /// Ends a claim without a result. Needs `work`.
    pub async fn give_up(&self, _who: &Who, _give_up: &GiveUp) -> Result<Line, Error> {
        self.not_built()
    }

    /// What this caller asked for, and what it made that waits for approval. Needs `read`.
    pub async fn outbox(&self, _who: &Who) -> Result<Outbox, Error> {
        self.not_built()
    }

    /// One task with its versions, and its whole chain up and down. Needs `read`.
    pub async fn task(&self, _who: &Who, _task: &Key) -> Result<Story, Error> {
        self.not_built()
    }

    /// Every task by how far it is, in pages. Needs `read`.
    pub async fn board(&self, _who: &Who, _ask: &BoardAsk) -> Result<Board, Error> {
        self.not_built()
    }

    /// What changed after a commit, oldest change first, about `limit` at once. Needs `read`.
    pub async fn changed(&self, _who: &Who, _since: CommitId, _limit: usize) -> Result<Changes, Error> {
        self.not_built()
    }

    fn not_built<T>(&self) -> Result<T, Error> {
        let _ = (&self.store, &self.clock, &self.files);
        Err(Error::NotBuilt)
    }
}
