//! A Factkeep store in a folder of Markdown notes, with Git as its history.

use std::path::Path;

use factkeep_contract::{At, Clock, Committed, Expected, Key, Page, Record, Store, StoreError, Write};

/// Something in the folder that the store cannot use, or a link that leads nowhere.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Problem {
    /// The file, from the vault's folder.
    pub path: String,
    /// The line, from 1, if one line is at fault.
    pub line: Option<usize>,
    /// What is wrong.
    pub problem: String,
    /// What to do about it.
    pub fix: String,
}

/// Reads and writes notes in a folder that Git tracks.
pub struct VaultStore {}

impl VaultStore {
    /// Opens a folder inside a Git repository.
    pub fn open(_: &Path, _: Clock) -> Result<Self, StoreError> {
        Err(StoreError::Backend("not written yet".into()))
    }

    /// Everything a person should fix in the notes as they are on disk now.
    pub fn problems(&self) -> Result<Vec<Problem>, StoreError> {
        Err(StoreError::Backend("not written yet".into()))
    }

    /// Rewrites the generated lists inside notes. Returns the files that changed, or would change if `dry_run`.
    pub fn build_lists(&self, _dry_run: bool) -> Result<Vec<String>, StoreError> {
        Err(StoreError::Backend("not written yet".into()))
    }
}

impl Store for VaultStore {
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
