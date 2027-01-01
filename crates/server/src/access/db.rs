//! The two files of Access: the vault of the server folder and the settings of one space.

use std::path::Path;
use std::time::Duration;

use factkeep_app::Error;
use rusqlite::{Connection, ErrorCode, TransactionBehavior};

/// The vault in the server folder. One for every space of the server.
pub(crate) const VAULT_FILE: &str = "vault.db";
/// The routes, profiles, grants and use of one space.
pub(crate) const SETTINGS_FILE: &str = "settings.db";
const PATIENCE: Duration = Duration::from_secs(30);

/// Opens a database with its first rows, making it when it is not there. A newer format is refused, as `keys.db` does.
pub(crate) fn open_db(
    path: &Path,
    application: i64,
    steps: &[&str],
    what: &str,
) -> Result<Connection, Error> {
    let failed = |error: rusqlite::Error| db_failed(what, error);
    let mut connection = Connection::open(path).map_err(failed)?;
    connection.busy_timeout(PATIENCE).map_err(failed)?;
    connection
        .execute_batch("PRAGMA synchronous = FULL; PRAGMA fullfsync = ON; PRAGMA journal_mode = WAL;")
        .map_err(failed)?;
    let update = connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(failed)?;
    let number =
        |name: &str| update.pragma_query_value(None, name, |row| row.get::<_, i64>(0)).map_err(failed);
    let (found, format) = (number("application_id")?, number("user_version")?);
    let format_now = i64::try_from(steps.len()).unwrap_or(i64::MAX);
    if format != 0 && found != application || !(0..=format_now).contains(&format) {
        return Err(Error::Address(format!(
            "the file with the {what} is from another program or a newer Factkeep: update Factkeep, or restore a \
             backup"
        )));
    }
    for (step, next) in steps.iter().zip(1..).filter(|(_, next)| *next > format) {
        update
            .execute_batch(&format!(
                "{step}; PRAGMA application_id = {application}; PRAGMA user_version = {next};"
            ))
            .map_err(failed)?;
    }
    update.commit().map_err(failed)?;
    Ok(connection)
}

/// Why a database cannot be used, in words a person can act on.
pub(crate) fn db_failed(what: &str, error: rusqlite::Error) -> Error {
    let advice = match error.sqlite_error_code() {
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => "restore it from a backup",
        Some(ErrorCode::DatabaseBusy) => "another program is holding it: try again",
        Some(ErrorCode::DiskFull | ErrorCode::SystemIoFailure) => {
            "look whether its disk is full, make room, then try again"
        }
        _ => "check that you may read and write it and its folder",
    };
    Error::Address(format!("the file with the {what} cannot be used: {error}: {advice}"))
}
