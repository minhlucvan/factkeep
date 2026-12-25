//! A Factkeep store in one SQLite file.

use std::path::Path;

use factkeep_contract::{At, Clock, Committed, Expected, Key, Page, Record, Store, StoreError, Write};

/// Keeps every version in one SQLite file.
pub struct SqliteStore {}

impl SqliteStore {
    /// Opens the file, and creates it if it does not exist.
    pub fn open(_: &Path, _: Clock) -> Result<Self, StoreError> {
        Err(StoreError::Backend("not written yet".into()))
    }
}

impl Store for SqliteStore {
    async fn get_many(&self, _: &[Key], _: At) -> Result<Vec<Option<Record>>, StoreError> {
        Err(StoreError::Backend("not written yet".into()))
    }

    async fn history(&self, _: &[Key], _: At) -> Result<Vec<Vec<Record>>, StoreError> {
        Err(StoreError::Backend("not written yet".into()))
    }

    async fn scan(&self, _: Option<&Key>, _: Page, _: At) -> Result<Vec<Key>, StoreError> {
        Err(StoreError::Backend("not written yet".into()))
    }

    async fn commit(&self, _: Vec<Write>, _: Vec<Expected>) -> Result<Committed, StoreError> {
        Err(StoreError::Backend("not written yet".into()))
    }
}
