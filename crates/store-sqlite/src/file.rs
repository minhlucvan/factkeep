//! Opening the file: whose it is, which format it has, and how safely it is written.

use std::fs::OpenOptions;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use factkeep_contract::StoreError;
use rusqlite::{Connection, ErrorCode, OpenFlags, TransactionBehavior};

/// Marks a file as ours: "Fact" in ASCII.
const APPLICATION: i64 = 0x4661_6374;
/// The file format. A change is a new step from the one before, and never touches `schema.sql`.
const FORMAT: i64 = 3;
/// The first format that a released Factkeep wrote, as in `schema.sql`, and the step from it to [`FORMAT`].
const FIRST: i64 = 2;
const MOVES: &str = include_str!("moves.sql");

pub(crate) fn open(path: &Path, patience: Duration) -> Result<Connection, StoreError> {
    let usable = |error| {
        StoreError::Backend(format!(
            "`{}` is not a usable path: {error}: give the path of a file",
            path.display()
        ))
    };
    // SQLite gives `:memory:` and an empty path a special meaning. A full path has none.
    let path = std::path::absolute(path).map_err(usable)?;
    create_private(&path)?;
    let explain = |error| match failure(&error) {
        Some(ErrorCode::NotADatabase) => foreign(&path),
        _ => {
            let StoreError::Backend(reason) = backend(error) else { return foreign(&path) };
            StoreError::Backend(format!("`{}`: {reason}", path.display()))
        }
    };

    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let mut connection = Connection::open_with_flags(&path, flags).map_err(explain)?;
    connection.busy_timeout(patience).map_err(explain)?;
    // A commit must be on the disk before we report it. macOS needs the two extra settings for that.
    connection
        .execute_batch("PRAGMA synchronous = FULL; PRAGMA fullfsync = ON; PRAGMA checkpoint_fullfsync = ON;")
        .map_err(explain)?;

    // Nothing may write to the file before we know that it is ours or empty.
    if is_empty(&connection).map_err(explain)? {
        let setup = connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(explain)?;
        // Another handle may have set it up while we waited.
        if is_empty(&setup).map_err(explain)? {
            setup.execute_batch(include_str!("schema.sql")).map_err(explain)?;
            setup.execute_batch(MOVES).map_err(explain)?;
            setup.pragma_update(None, "application_id", APPLICATION).map_err(explain)?;
            setup.pragma_update(None, "user_version", FORMAT).map_err(explain)?;
        }
        setup.commit().map_err(explain)?;
    }
    if number(&connection, "PRAGMA application_id").map_err(explain)? != APPLICATION {
        return Err(foreign(&path));
    }
    if number(&connection, "PRAGMA user_version").map_err(explain)? == FIRST {
        // All of it or nothing, so a program that is stopped here leaves the file as it was.
        let step = connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(explain)?;
        // Another handle may have done it while we waited.
        if number(&step, "PRAGMA user_version").map_err(explain)? == FIRST {
            step.execute_batch(MOVES).map_err(explain)?;
            step.pragma_update(None, "user_version", FORMAT).map_err(explain)?;
        }
        step.commit().map_err(explain)?;
    }
    check_format(&connection)?;
    use_log(&connection, patience)?;
    Ok(connection)
}

/// Refuses a format this program does not know. A newer program may change it while we have the file open.
pub(crate) fn check_format(connection: &Connection) -> Result<(), StoreError> {
    let format = number(connection, "PRAGMA user_version").map_err(backend)?;
    if format == FORMAT {
        return Ok(());
    }
    Err(StoreError::Backend(if format > FORMAT {
        format!(
            "the file has format {format}, from a newer Factkeep, and this one knows {FORMAT}: update Factkeep"
        )
    } else {
        format!(
            "the file has format {format}, which no released Factkeep wrote: make a new store, or restore a backup"
        )
    }))
}

/// Says what went wrong and what to do.
pub(crate) fn backend(error: rusqlite::Error) -> StoreError {
    let advice = match failure(&error) {
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => {
            "another program is holding the file: try again, and close that program if it lasts"
        }
        Some(ErrorCode::DiskFull) => "free some disk space, then try again",
        Some(ErrorCode::CannotOpen | ErrorCode::ReadOnly | ErrorCode::PermissionDenied) => {
            "check that it is a file and that you may read and write it and its folder"
        }
        Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => {
            "the file is damaged: restore it from a backup"
        }
        Some(ErrorCode::SystemIoFailure) => {
            "look whether the disk is full and make room, then read the facts again before you repeat a commit"
        }
        _ => "check the disk and the file, then read the facts again before you repeat a commit",
    };
    StoreError::Backend(format!("{error}: {advice}"))
}

fn failure(error: &rusqlite::Error) -> Option<ErrorCode> {
    error.sqlite_error_code()
}

fn foreign(path: &Path) -> StoreError {
    StoreError::Backend(format!(
        "`{}` is not a Factkeep store: choose another path, or restore a backup if it used to be one",
        path.display()
    ))
}

/// Creates the file for its owner only. SQLite gives its side files the same rights.
fn create_private(path: &Path) -> Result<(), StoreError> {
    // Closing any handle on a file drops this process's locks on it, so no store may open it before we close.
    static CREATING: Mutex<()> = Mutex::new(());
    let _creating = CREATING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    match options.open(path) {
        Ok(_) => Ok(()),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(StoreError::Backend(format!(
            "`{}` could not be created: {error}: check that it is no folder, that its own folder exists and that \
             you may read and write there",
            path.display()
        ))),
    }
}

fn is_empty(connection: &Connection) -> rusqlite::Result<bool> {
    Ok(number(connection, "PRAGMA application_id")? == 0
        && number(connection, "PRAGMA user_version")? == 0
        && number(connection, "SELECT count(*) FROM sqlite_schema")? == 0)
}

fn number(connection: &Connection, sql: &str) -> rusqlite::Result<i64> {
    connection.prepare_cached(sql)?.query_row([], |row| row.get(0))
}

/// Turns on the write-ahead log. SQLite does not always wait for other handles here, so we do.
fn use_log(connection: &Connection, patience: Duration) -> Result<(), StoreError> {
    let start = Instant::now();
    loop {
        let mode = connection.query_row("PRAGMA journal_mode = WAL", [], |row| row.get::<_, String>(0));
        match mode {
            Ok(mode) if mode == "wal" => return Ok(()),
            Ok(mode) => {
                return Err(StoreError::Backend(format!(
                    "this drive cannot share the file between programs (SQLite chose `{mode}`): \
                     keep the store on a local drive"
                )));
            }
            Err(error) if failure(&error) == Some(ErrorCode::DatabaseBusy) && start.elapsed() < patience => {
                std::thread::sleep(Duration::from_millis(2));
            }
            Err(error) => return Err(backend(error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever opens a file on a full disk hears no more than this from SQLite, because it cannot make its files beside it.
    #[test]
    fn an_error_of_the_disk_says_to_look_for_room() {
        for code in [rusqlite::ffi::SQLITE_IOERR_SHMSIZE, rusqlite::ffi::SQLITE_FULL] {
            let error = rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None);
            let said = backend(error).to_string();
            assert!(said.contains("disk is full"), "{said}");
        }
    }
}
