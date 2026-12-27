//! The file of the index: how it is opened, how it proves that it belongs to this store, and when it is thrown away.
//!
//! Throwing it away is always right, because everything in it follows from the store.

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::Duration;

use factkeep_app::Error;
use factkeep_contract::{At, CommitId, Key, Record, Store, StoreError};
use pollster::block_on;
use rusqlite::{Connection, ErrorCode, OpenFlags, OptionalExtension as _, TransactionBehavior, params};

use super::derive::FORMAT;
use crate::folder::unusable;
use crate::keys::hash;

/// Marks a file as ours: "Find" in ASCII.
const APPLICATION: i64 = 0x4669_6e64;
/// Only this server writes to the file, so whoever holds it is a program that looks into it.
const PATIENCE: Duration = Duration::from_secs(5);
/// The name of the file in the folder of a space.
const NAME: &str = "index.db";

/// The index of one space.
pub(crate) struct Index {
    pub(crate) connection: Connection,
}

/// How far the index has read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stands {
    /// Everything up to this commit is in it.
    pub(crate) upto: CommitId,
    /// Whether that was the newest commit when it was read. If not, it may not answer.
    pub(crate) whole: bool,
}

/// Why an index is not used.
pub(crate) enum Unfit {
    /// It belongs to something else, or is broken. A new one takes its place.
    Remove(String),
    /// This computer does not let us look. The file may be good, so it stays.
    Keep(Error),
}

impl From<rusqlite::Error> for Unfit {
    fn from(error: rusqlite::Error) -> Self {
        match error.sqlite_error_code() {
            Some(
                ErrorCode::CannotOpen
                | ErrorCode::DatabaseBusy
                | ErrorCode::DatabaseLocked
                | ErrorCode::DiskFull
                | ErrorCode::OutOfMemory
                | ErrorCode::PermissionDenied
                | ErrorCode::ReadOnly
                | ErrorCode::SystemIoFailure,
            ) => Self::Keep(failed(&error)),
            _ => Self::Remove(error.to_string()),
        }
    }
}

impl From<StoreError> for Unfit {
    fn from(error: StoreError) -> Self {
        Self::Keep(error.into())
    }
}

impl Index {
    /// Opens the index in the folder of a space. If it does not fit to the store, a new one takes its place, and the
    /// second value says why. An error means that no index can be used now, and nothing was removed.
    pub(crate) fn open(folder: &Path, store: &impl Store) -> Result<(Self, Option<String>), Error> {
        let why = match Self::find(folder, store) {
            Ok(Some(index)) => return Ok((index, None)),
            Ok(None) => None,
            Err(Unfit::Remove(why)) => Some(why),
            Err(Unfit::Keep(error)) => return Err(error),
        };
        Ok((Self::anew(folder)?, why))
    }

    /// Removes what is there, and begins an empty one.
    pub(crate) fn anew(folder: &Path) -> Result<Self, Error> {
        remove(folder)?;
        let half = half(folder);
        create(&half).map_err(|error| failed(&error))?;
        let path = path(folder);
        fs::rename(&half, &path).map_err(|error| unusable(&path, &error))?;
        Ok(Self { connection: connect(&path).map_err(|error| failed(&error))? })
    }

    /// The index that is there, if it fits to the store.
    fn find(folder: &Path, store: &impl Store) -> Result<Option<Self>, Unfit> {
        for path in files(folder) {
            match fs::symlink_metadata(&path) {
                Ok(found) if found.is_symlink() => {
                    return Err(Unfit::Remove("a link stood in its place".into()));
                }
                Ok(_) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(Unfit::Keep(unusable(&path, &error))),
            }
        }
        let path = path(folder);
        if !path.exists() {
            return Ok(None);
        }
        let index = Self { connection: connect(&path)? };
        let number = |name| index.connection.pragma_query_value(None, name, |row| row.get::<_, i64>(0));
        if number("application_id")? != APPLICATION {
            return Err(Unfit::Remove("the file is no index".into()));
        }
        let format = number("user_version")?;
        if format != i64::from(FORMAT) {
            return Err(Unfit::Remove(format!(
                "it has the format {format}, and this program knows {FORMAT}"
            )));
        }
        index.prove(store)?;
        Ok(Some(index))
    }

    /// Looks whether the store still says the same of the last record that the index took.
    fn prove(&self, store: &impl Store) -> Result<(), Unfit> {
        let Stands { upto, .. } = self.stands()?;
        if upto == CommitId(0) {
            return Ok(());
        }
        let query = "SELECT witness, hash FROM about";
        let kept = |row: &rusqlite::Row<'_>| {
            Ok((row.get::<_, Option<String>>(0)?, row.get::<_, Option<String>>(1)?))
        };
        let (witness, kept) = self.connection.query_row(query, [], kept)?;
        let witness = witness.and_then(|witness| Key::parse(&witness).ok());
        let Some(witness) = witness else {
            return Err(Unfit::Remove("it has no witness for where it stands".into()));
        };
        match block_on(store.get_many(&[witness], At::Commit(upto))) {
            Ok(found) if found.iter().flatten().any(|record| Some(mark(record)) == kept) => Ok(()),
            Ok(_) | Err(StoreError::Unreadable(_)) => {
                Err(Unfit::Remove("it was made for another store, or for another history of this one".into()))
            }
            Err(StoreError::UnknownCommit(_)) => {
                Err(Unfit::Remove(format!("the store is older: it has no commit {}", upto.0)))
            }
            Err(error) => Err(error.into()),
        }
    }

    /// Opens the file that is there, only to read it.
    pub(crate) fn reader(folder: &Path) -> rusqlite::Result<Self> {
        let connection = connect(&path(folder))?;
        connection.execute_batch("PRAGMA query_only = ON")?;
        Ok(Self { connection })
    }

    pub(crate) fn stands(&self) -> rusqlite::Result<Stands> {
        self.connection.query_row("SELECT upto, whole FROM about", [], |row| {
            Ok(Stands { upto: CommitId(row.get::<_, i64>(0)?.cast_unsigned()), whole: row.get(1)? })
        })
    }
}

/// Writes how far the index has read, with the last record that it took as the witness. It belongs into the transaction
/// that writes the lines. Without a record the witness of before stays, because the store says the same of it.
pub(crate) fn stand(step: &Connection, stands: Stands, last: Option<&Record>) -> rusqlite::Result<()> {
    step.execute(
        "UPDATE about SET upto = ?1, whole = ?2",
        params![stands.upto.0.cast_signed(), stands.whole],
    )?;
    if let Some(last) = last {
        step.execute("UPDATE about SET witness = ?1, hash = ?2", params![last.key.as_str(), mark(last)])?;
    }
    Ok(())
}

/// The SHA-256 of all that a store says about a record.
fn mark(record: &Record) -> String {
    hash(serde_json::json!(record).to_string().as_bytes())
}

/// What is damaged in the file, if something is. It reads all of it, so nobody waits for this.
pub(crate) fn damage(folder: &Path) -> Result<Option<String>, Error> {
    let look = |connection: &Connection| {
        connection.query_row("PRAGMA quick_check(1)", [], |row| row.get::<_, String>(0)).optional()
    };
    match connect(&path(folder)).and_then(|connection| look(&connection)).map_err(Unfit::from) {
        Ok(Some(said)) if said == "ok" => Ok(None),
        Ok(said) => Ok(Some(said.unwrap_or_default())),
        Err(Unfit::Remove(why)) => Ok(Some(why)),
        Err(Unfit::Keep(error)) => Err(error),
    }
}

/// Makes a whole and empty index under a name of its own. The server can be killed at any moment, and a file with half of
/// its tables in the place of the index would look like a damaged one.
fn create(path: &Path) -> rusqlite::Result<()> {
    // SQLite gives its files the rights of the first one.
    let mut new = OpenOptions::new();
    new.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut new, 0o600);
    // If this fails, SQLite says what is wrong in the next line.
    let _ = new.open(path);
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let mut connection = Connection::open_with_flags(path, flags)?;
    // Without a log beside it, there is one file to put in place, and none to leave behind.
    connection.execute_batch("PRAGMA journal_mode = OFF; PRAGMA synchronous = FULL;")?;
    let setup = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    setup.execute_batch(include_str!("schema.sql"))?;
    setup.pragma_update(None, "application_id", APPLICATION)?;
    setup.pragma_update(None, "user_version", FORMAT)?;
    setup.commit()?;
    connection.close().map_err(|(_, error)| error)
}

fn connect(path: &Path) -> rusqlite::Result<Connection> {
    // It never makes a file, so one that is gone meanwhile is noticed.
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let connection = Connection::open_with_flags(path, flags)?;
    connection.busy_timeout(PATIENCE)?;
    // The last moments may be lost in a power cut, and never the order: then the index is behind, and reads on.
    connection.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;
    Ok(connection)
}

fn failed(error: &rusqlite::Error) -> Error {
    Error::Address(format!(
        "the index of this space cannot be used: {error}: check that its folder can be written and has room"
    ))
}

fn path(folder: &Path) -> PathBuf {
    folder.join(NAME)
}

/// Where a new index is made, before it takes its place.
fn half(folder: &Path) -> PathBuf {
    folder.join(format!("{NAME}-new"))
}

/// The logs that SQLite puts beside the file, and then the file.
fn files(folder: &Path) -> [PathBuf; 3] {
    ["-wal", "-shm", ""].map(|end| folder.join(format!("{NAME}{end}")))
}

/// Removes what is there. The logs go first, so that a stop in between never leaves one beside a file of another time.
fn remove(folder: &Path) -> Result<(), Error> {
    for path in [half(folder)].into_iter().chain(files(folder)) {
        // A link is removed itself, and not what it leads to.
        let gone: io::Result<()> = fs::remove_file(&path);
        match gone {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(unusable(&path, &error)),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
