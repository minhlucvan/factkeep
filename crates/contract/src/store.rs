use std::future::Future;

use serde::{Deserialize, Serialize};

use crate::{Fact, Key, Record, Version};

/// A point in one store's history. Later commits have larger numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CommitId(pub u64);

/// One fact to add a version of.
#[derive(Clone, Debug, PartialEq)]
pub struct Write {
    /// The fact's name.
    pub key: Key,
    /// The new version's content.
    pub fact: Fact,
}

/// The version the author saw. `None` means the key had no fact.
///
/// It may name keys that are only read, so a derived fact can require that its sources have not moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expected {
    /// The key that was read.
    pub key: Key,
    /// The version seen there.
    pub version: Option<Version>,
}

/// The result of a commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Committed {
    /// The new commit.
    pub commit: CommitId,
    /// The new version of each write, in the order given.
    pub versions: Vec<Version>,
}

/// Which part of a listing to return.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// Return only keys after this one.
    pub after: Option<Key>,
    /// Return at most this many keys.
    pub limit: usize,
}

/// Why a store refused or failed.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    /// Someone else wrote first.
    #[error("`{key}` is at {actual:?}, not {expected:?}: read it again, then redo the change")]
    Conflict {
        /// The key that moved.
        key: Key,
        /// What the author expected.
        expected: Option<Version>,
        /// What the store holds.
        actual: Option<Version>,
    },
    /// The author did not say which version they saw.
    #[error("the write to `{0}` has no expected version: read it first and pass the version you saw")]
    MissingExpectation(Key),
    /// One batch writes the same key twice.
    #[error("`{0}` is written twice in one commit: keep one write per key")]
    DuplicateWrite(Key),
    /// The requested point in history does not exist.
    #[error("commit {0:?} is not in this store: use a commit this store returned")]
    UnknownCommit(CommitId),
    /// The storage underneath failed.
    #[error("the storage failed: {0}")]
    Backend(String),
}

/// Where facts are kept. Every store passes the same tests, in the `factkeep-conformance` crate.
pub trait Store: Send + Sync {
    /// Reads facts in the order asked, with `None` for each that does not exist.
    /// `at` reads an earlier commit; `None` reads the latest.
    fn get_many(
        &self,
        keys: &[Key],
        at: Option<CommitId>,
    ) -> impl Future<Output = Result<Vec<Option<Record>>, StoreError>> + Send;

    /// Lists keys in order. `scope` keeps that key and everything below it.
    fn scan(
        &self,
        scope: Option<&Key>,
        page: Page,
        at: Option<CommitId>,
    ) -> impl Future<Output = Result<Vec<Key>, StoreError>> + Send;

    /// Writes everything, or nothing if any expected version has moved.
    /// It adds versions and never overwrites one.
    fn commit(
        &self,
        writes: Vec<Write>,
        expected: Vec<Expected>,
    ) -> impl Future<Output = Result<Committed, StoreError>> + Send;
}
