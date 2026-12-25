//! Who may ask: the keys, in a file of their own beside the facts.
//!
//! The command that ends a key is another program than the server, so both read and write one SQLite file. A key
//! itself is never in it, only its SHA-256.

use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use factkeep_app::Error;
use factkeep_contract::{Clock, Key, Timestamp};
use factkeep_team::shapes::Role;
use rusqlite::{Connection, ErrorCode, OptionalExtension, Row, params};
use serde::Serialize;
use sha2::{Digest, Sha256};

/// Starts every key, so that a tool that looks for secrets can find a lost one.
const PREFIX: &str = "fk_";
/// Marks the file as ours: "Fkey" in ASCII.
const APPLICATION: i64 = 0x466b_6579;
const FORMAT: i64 = 1;
const SCHEMA: &str = "CREATE TABLE keys (
    id TEXT PRIMARY KEY, hash TEXT NOT NULL UNIQUE, workspace TEXT NOT NULL, name TEXT NOT NULL,
    role TEXT NOT NULL, made_at INTEGER NOT NULL, ends_at INTEGER, ended_at INTEGER
) STRICT";
const COLUMNS: &str = "id, workspace, name, role, made_at, ends_at, ended_at";
const DAY: i64 = 24 * 60 * 60 * 1000;
/// The longest that a key with an end may last.
const MOST_DAYS: u32 = 3650;

/// A key as it can be shown. It cannot be used to ask for anything.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct KeyLine {
    /// Names the key in commands and in `me`.
    pub id: String,
    /// The one workspace it opens.
    pub workspace: String,
    /// Who holds it, such as `agents/researcher` or `people/ana`.
    pub name: Key,
    /// What it may do.
    pub role: Role,
    /// When it was made.
    pub made_at: Timestamp,
    /// When it ends by itself.
    pub ends_at: Option<Timestamp>,
    /// When a person ended it.
    pub ended_at: Option<Timestamp>,
}

impl KeyLine {
    fn is_good(&self, now: Timestamp) -> bool {
        self.ended_at.is_none() && self.ends_at.is_none_or(|end| now < end)
    }
}

/// The file with the keys.
pub struct Keys {
    connection: Mutex<Connection>,
    clock: Clock,
}

impl Keys {
    /// Opens the file, and makes it if there is none.
    pub(crate) fn open(path: &Path, clock: Clock) -> Result<Self, Error> {
        let connection = Connection::open(path).map_err(failed)?;
        connection.busy_timeout(Duration::from_secs(30)).map_err(failed)?;
        connection
            .execute_batch("PRAGMA synchronous = FULL; PRAGMA fullfsync = ON; PRAGMA journal_mode = WAL;")
            .map_err(failed)?;
        let number = |name: &str| connection.pragma_query_value(None, name, |row| row.get::<_, i64>(0));
        if number("user_version").map_err(failed)? == 0 {
            connection
                .execute_batch(&format!(
                    "BEGIN IMMEDIATE; {SCHEMA}; PRAGMA application_id = {APPLICATION}; \
                     PRAGMA user_version = {FORMAT}; COMMIT;"
                ))
                .map_err(failed)?;
        }
        if number("application_id").map_err(failed)? != APPLICATION
            || number("user_version").map_err(failed)? != FORMAT
        {
            return Err(Error::Address(
                "the file with the keys is from another program or a newer Factkeep: update Factkeep, or restore \
                 a backup"
                    .into(),
            ));
        }
        Ok(Self { connection: Mutex::new(connection), clock })
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.connection.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Makes a key and returns it. This is the only time that anyone sees it.
    pub(crate) fn add(
        &self,
        workspace: &str,
        name: &Key,
        role: Role,
        days: Option<u32>,
    ) -> Result<(KeyLine, String), Error> {
        let below = |place: &str| name.as_str().starts_with(place);
        if !below("agents/") && !below("people/") {
            return Err(Error::Invalid(format!(
                "`{name}` is not the name of an agent or a person: use agents/researcher or people/ana"
            )));
        }
        if below("agents/") && role > Role::Work {
            return Err(Error::Invalid(format!(
                "`{name}` is an agent, and an agent never accepts its own work: its key can have the role `work` or `read`"
            )));
        }
        if days.is_some_and(|days| days == 0 || days > MOST_DAYS) {
            return Err(Error::Invalid(format!("a key can last 1 to {MOST_DAYS} days")));
        }
        let now = (self.clock)();
        let ends_at = days
            .map(|days| Timestamp::from_millis(now.as_millis() + i64::from(days) * DAY))
            .transpose()
            .map_err(|error| Error::Invalid(error.to_string()))?;
        let secret = format!("{PREFIX}{}", random()?);
        let hash = hash(secret.as_bytes());
        let id = hash[..8].to_owned();
        self.lock()
            .execute(
                "INSERT INTO keys (id, hash, workspace, name, role, made_at, ends_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    id,
                    hash,
                    workspace,
                    name.as_str(),
                    word(role),
                    now.as_millis(),
                    ends_at.map(Timestamp::as_millis)
                ],
            )
            .map_err(failed)?;
        let line = KeyLine {
            id,
            workspace: workspace.into(),
            name: name.clone(),
            role,
            made_at: now,
            ends_at,
            ended_at: None,
        };
        Ok((line, secret))
    }

    /// Every key, also those that ended.
    pub fn list(&self) -> Result<Vec<KeyLine>, Error> {
        let connection = self.lock();
        let mut query = connection
            .prepare_cached(&format!("SELECT {COLUMNS} FROM keys ORDER BY workspace, name, made_at, id"))
            .map_err(failed)?;
        let lines = query.query_map([], line).map_err(failed)?;
        lines.collect::<Result<_, _>>().map_err(failed)
    }

    /// Ends a key now. Ending it twice changes nothing.
    pub fn end(&self, id: &str) -> Result<KeyLine, Error> {
        let now = (self.clock)().as_millis();
        self.lock()
            .execute("UPDATE keys SET ended_at = ?2 WHERE id = ?1 AND ended_at IS NULL", params![id, now])
            .map_err(failed)?;
        self.line("id", id)?.ok_or_else(|| {
            Error::Invalid(format!(
                "there is no key `{id}`: `factkeep server key list` shows the first column to use"
            ))
        })
    }

    /// Ends every key of a name in a workspace that is still good, for someone who no longer has the id.
    pub fn end_all(&self, workspace: &str, name: &Key) -> Result<Vec<KeyLine>, Error> {
        let now = (self.clock)();
        let of_name = |line: &KeyLine| line.workspace == workspace && line.name == *name && line.is_good(now);
        let good: Vec<_> = self.list()?.into_iter().filter(of_name).collect();
        if good.is_empty() {
            return Err(Error::Invalid(format!(
                "`{name}` has no key in `{workspace}` that still works: `factkeep server key list` shows all"
            )));
        }
        good.iter().map(|line| self.end(&line.id)).collect()
    }

    /// The key that someone sent, if it is good now.
    pub(crate) fn good(&self, secret: &str) -> Result<Option<KeyLine>, Error> {
        // Only a hash is looked up, so the time this takes says nothing about any key.
        Ok(self.line("hash", &hash(secret.as_bytes()))?.filter(|line| line.is_good((self.clock)())))
    }

    /// The key with this id, if it is still good.
    pub(crate) fn still_good(&self, id: &str) -> Result<Option<KeyLine>, Error> {
        Ok(self.line("id", id)?.filter(|line| line.is_good((self.clock)())))
    }

    fn line(&self, column: &str, value: &str) -> Result<Option<KeyLine>, Error> {
        self.lock()
            .prepare_cached(&format!("SELECT {COLUMNS} FROM keys WHERE {column} = ?1"))
            .and_then(|mut query| query.query_row([value], line).optional())
            .map_err(failed)
    }
}

fn line(row: &Row<'_>) -> rusqlite::Result<KeyLine> {
    let wrong = |column: usize| {
        rusqlite::Error::InvalidColumnType(column, String::new(), rusqlite::types::Type::Text)
    };
    let moment = |column: usize| {
        row.get::<_, Option<i64>>(column)?
            .map(|millis| Timestamp::from_millis(millis).map_err(|_| wrong(column)))
            .transpose()
    };
    let name: String = row.get(2)?;
    let role: String = row.get(3)?;
    Ok(KeyLine {
        id: row.get(0)?,
        workspace: row.get(1)?,
        name: Key::parse(&name).map_err(|_| wrong(2))?,
        role: serde_json::from_value(role.into()).map_err(|_| wrong(3))?,
        made_at: moment(4)?.ok_or_else(|| wrong(4))?,
        ends_at: moment(5)?,
        ended_at: moment(6)?,
    })
}

/// A role as it is stored and shown.
pub(crate) fn word(role: Role) -> &'static str {
    match role {
        Role::Read => "read",
        Role::Work => "work",
        Role::Approve => "approve",
        Role::Manage => "manage",
    }
}

/// 256 random bits as text.
pub(crate) fn random() -> Result<String, Error> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes)
        .map_err(|error| Error::Invalid(format!("this computer gives no random numbers: {error}")))?;
    Ok(hex(&bytes))
}

/// The SHA-256 of some bytes as text.
pub(crate) fn hash(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn failed(error: rusqlite::Error) -> Error {
    let advice = match error.sqlite_error_code() {
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => "restore it from a backup",
        Some(ErrorCode::DatabaseBusy) => "another program is holding it: try again",
        _ => "check that you may read and write it and its folder",
    };
    Error::Address(format!("the file with the keys cannot be used: {error}: {advice}"))
}
