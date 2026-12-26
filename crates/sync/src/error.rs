use std::io;

use factkeep_contract::StoreError;

/// Why a round stopped. What it did until then is right, and the next round goes on.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The space failed or refused.
    #[error("{0}")]
    Store(#[from] StoreError),
    /// The files outside the store failed.
    #[error("a picture could not be sent or fetched: {0}")]
    Files(String),
    /// A file or folder of this computer failed.
    #[error("`{path}`: {error}. Look at its rights and the free space, then try again")]
    Disk {
        /// Which one.
        path: String,
        /// What the system said.
        error: io::Error,
    },
    /// No person has said yes to the rule of this folder.
    #[error("{0}")]
    NotApproved(String),
    /// Another login keeps this folder in step.
    #[error("{0}")]
    NotKeeper(String),
    /// Something is not as it must be. The text says what to do.
    #[error("{0}")]
    Wrong(String),
}

pub(crate) fn failed(path: impl Into<String>) -> impl FnOnce(io::Error) -> Error {
    move |error| Error::Disk { path: path.into(), error }
}
