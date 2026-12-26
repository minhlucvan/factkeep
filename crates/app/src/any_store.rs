use std::fmt;
use std::path::{Path, PathBuf};

use factkeep_contract::{
    At, Author, Changed, Clock, CommitId, Committed, Expected, Key, Page, Record, Store, StoreError, Write,
};
use factkeep_store_memory::MemoryStore;
use factkeep_store_remote::RemoteStore;
use factkeep_store_sqlite::SqliteStore;
use factkeep_store_vault::VaultStore;

use crate::Error;

/// Where a store is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Address {
    /// `memory://`: forgotten when the program ends.
    Memory,
    /// `sqlite://` and the path of a file.
    Sqlite(PathBuf),
    /// `vault://` and the path of a folder.
    Vault(PathBuf),
    /// `https://` and a server, or `http://` on this computer. It has no `/` at the end.
    Remote(String),
}

impl Address {
    /// Reads an address. A relative path counts from `base`.
    pub fn parse(text: &str, base: &Path) -> Result<Self, Error> {
        let known =
            "use `vault://` and a folder, `sqlite://` and a file, `https://` and a server, or `memory://`";
        let (scheme, path) = text
            .split_once("://")
            .ok_or_else(|| Error::Address(format!("`{text}` is not the address of a store: {known}")))?;
        let place = || {
            if path.is_empty() {
                return Err(Error::Address(format!("`{text}` has no path: write one after `{scheme}://`")));
            }
            if path == "~" || path.starts_with("~/") {
                return Err(Error::Address(format!("`~` is not expanded in `{text}`: write the whole path")));
            }
            // Going through the parts drops each `./`, so messages show a clean path.
            Ok(base.join(path).components().collect())
        };
        match scheme {
            "memory" if path.is_empty() => Ok(Self::Memory),
            "memory" => Err(Error::Address(format!("`{text}` has a path: write only `memory://`"))),
            "sqlite" => Ok(Self::Sqlite(place()?)),
            "vault" => Ok(Self::Vault(place()?)),
            "https" | "http" => Ok(Self::Remote(text.trim_end_matches('/').to_owned())),
            _ => Err(Error::Address(format!("`{scheme}` is not a kind of store: {known}"))),
        }
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Memory => f.write_str("memory://"),
            Self::Sqlite(path) => write!(f, "sqlite://{}", path.display()),
            Self::Vault(path) => write!(f, "vault://{}", path.display()),
            Self::Remote(address) => f.write_str(address),
        }
    }
}

/// Any store an address can name.
pub enum AnyStore {
    /// Keeps facts in memory.
    Memory(MemoryStore),
    /// Keeps facts in one SQLite file.
    Sqlite(SqliteStore),
    /// Keeps facts in a folder of Markdown notes.
    Vault(VaultStore),
    /// Asks a server. Make it from a client, which has the key.
    Remote(RemoteStore),
}

impl AnyStore {
    /// Opens a store that exists. A missing file or folder is an error, so a typing mistake never looks like an
    /// empty store.
    pub fn open(address: &Address, clock: Clock) -> Result<Self, Error> {
        let missing = match address {
            Address::Memory | Address::Remote(_) => None,
            Address::Sqlite(path) => Some(path).filter(|path| !path.is_file()),
            Address::Vault(path) => Some(path).filter(|path| !path.is_dir()),
        };
        match missing {
            Some(path) => Err(Error::Address(format!(
                "there is no store at {}: check the address, or make one with `factkeep init`",
                path.display()
            ))),
            None => Self::connect(address, clock),
        }
    }

    /// Opens a store, and makes its file or folder if there is none.
    pub fn create(address: &Address, clock: Clock) -> Result<Self, Error> {
        let folder = match address {
            Address::Memory | Address::Remote(_) => None,
            Address::Sqlite(file) => file.parent(),
            Address::Vault(folder) => Some(folder.as_path()),
        };
        if let Some(folder) = folder {
            std::fs::create_dir_all(folder).map_err(|error| {
                Error::Address(format!("the folder {} cannot be made: {error}", folder.display()))
            })?;
        }
        Self::connect(address, clock)
    }

    /// How many minutes days are ahead of UTC, if the store itself says so. This wins over the project file, so
    /// that a day means the same in a command and in a note.
    pub fn utc_offset(&self) -> Result<Option<i32>, Error> {
        match self {
            Self::Memory(_) | Self::Sqlite(_) | Self::Remote(_) => Ok(None),
            Self::Vault(vault) => Ok(vault.utc_offset()?),
        }
    }

    fn connect(address: &Address, clock: Clock) -> Result<Self, Error> {
        Ok(match address {
            Address::Memory => Self::Memory(MemoryStore::new(clock)),
            Address::Sqlite(file) => Self::Sqlite(SqliteStore::open(file, clock)?),
            Address::Vault(folder) => Self::Vault(VaultStore::open(folder, clock)?),
            Address::Remote(address) => {
                return Err(Error::Address(format!(
                    "{address} is a server, and this opens only stores that are here"
                )));
            }
        })
    }
}

impl Store for AnyStore {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        match self {
            Self::Memory(store) => store.get_many(keys, at).await,
            Self::Sqlite(store) => store.get_many(keys, at).await,
            Self::Vault(store) => store.get_many(keys, at).await,
            Self::Remote(store) => store.get_many(keys, at).await,
        }
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        match self {
            Self::Memory(store) => store.history(keys, at).await,
            Self::Sqlite(store) => store.history(keys, at).await,
            Self::Vault(store) => store.history(keys, at).await,
            Self::Remote(store) => store.history(keys, at).await,
        }
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        match self {
            Self::Memory(store) => store.scan(scope, page, at).await,
            Self::Sqlite(store) => store.scan(scope, page, at).await,
            Self::Vault(store) => store.scan(scope, page, at).await,
            Self::Remote(store) => store.scan(scope, page, at).await,
        }
    }

    async fn commit(
        &self,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        by: Author,
    ) -> Result<Committed, StoreError> {
        match self {
            Self::Memory(store) => store.commit(writes, expected, by).await,
            Self::Sqlite(store) => store.commit(writes, expected, by).await,
            Self::Vault(store) => store.commit(writes, expected, by).await,
            Self::Remote(store) => store.commit(writes, expected, by).await,
        }
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        match self {
            Self::Memory(store) => store.changed(after, limit).await,
            Self::Sqlite(store) => store.changed(after, limit).await,
            Self::Vault(store) => store.changed(after, limit).await,
            Self::Remote(store) => store.changed(after, limit).await,
        }
    }
}
