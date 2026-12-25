//! A Factkeep store in one SQLite file.

mod file;

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use factkeep_contract::{
    At, Clock, CommitId, Committed, Expected, Fact, Key, Page, Record, Store, StoreError, Timestamp, Version,
    Write,
};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior, params};

use file::backend;

/// How long to wait for another program. A commit takes milliseconds, so longer means something is stuck.
const PATIENCE: Duration = Duration::from_secs(30);

const LAST_COMMIT: &str = "SELECT id, recorded_at FROM commits ORDER BY id DESC LIMIT 1";
// Dates never go back, so the last commit of a moment is the last one at or before it.
const COMMIT_AT: &str =
    "SELECT id FROM commits WHERE recorded_at <= ?1 ORDER BY recorded_at DESC, id DESC LIMIT 1";
const VERSION_AT: &str =
    "SELECT version, commit_id, (SELECT recorded_at FROM commits WHERE id = commit_id), fact
    FROM versions WHERE key = ?1 AND commit_id <= ?2 ORDER BY commit_id DESC LIMIT 1";
const VERSIONS_UP_TO: &str =
    "SELECT version, commit_id, (SELECT recorded_at FROM commits WHERE id = commit_id), fact
    FROM versions WHERE key = ?1 AND commit_id <= ?2 ORDER BY commit_id";
const KEYS_BETWEEN: &str = "SELECT key FROM versions INDEXED BY first_versions
    WHERE version = 1 AND key >= ?1 AND key < ?2 AND commit_id <= ?3 ORDER BY key LIMIT ?4";
const ADD_COMMIT: &str = "INSERT INTO commits (id, recorded_at) VALUES (?1, ?2)";
const ADD_VERSION: &str = "INSERT INTO versions (key, version, commit_id, fact) VALUES (?1, ?2, ?3, ?4)";

/// Keeps every version in one SQLite file.
///
/// Several programs and handles can use the file at once. One handle does one thing at a time, and its calls
/// block the thread while the disk works. While a store is open, two side files ending in `-wal` and `-shm`
/// belong to it: close every handle before copying the file. It does not work on network drives.
pub struct SqliteStore {
    clock: Clock,
    connection: Mutex<Connection>,
}

impl SqliteStore {
    /// Opens the file, and creates it if it does not exist. Its folder must exist.
    ///
    /// Any file that is not a Factkeep store, or that a newer Factkeep wrote, is refused and left as it was.
    pub fn open(path: &Path, clock: Clock) -> Result<Self, StoreError> {
        Self::open_with(path, clock, PATIENCE)
    }

    fn open_with(path: &Path, clock: Clock, patience: Duration) -> Result<Self, StoreError> {
        Ok(Self { clock, connection: Mutex::new(file::open(path, patience)?) })
    }

    /// A transaction that is dropped changes nothing, so a handle stays good even after a panic.
    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.connection.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn begin(connection: &mut Connection, behavior: TransactionBehavior) -> Result<Transaction<'_>, StoreError> {
    let transaction = connection.transaction_with_behavior(behavior).map_err(backend)?;
    file::check_format(&transaction)?;
    Ok(transaction)
}

fn last_commit(connection: &Connection) -> Result<Option<(i64, Timestamp)>, StoreError> {
    let last = connection
        .prepare_cached(LAST_COMMIT)
        .and_then(|mut query| query.query_row([], |row| Ok((row.get(0)?, row.get(1)?))).optional())
        .map_err(backend)?;
    last.map(|(id, recorded_at)| Ok((id, moment(recorded_at)?))).transpose()
}

fn resolve(connection: &Connection, at: At) -> Result<i64, StoreError> {
    let last = || Ok(last_commit(connection)?.map_or(0, |(id, _)| id));
    match at {
        At::Latest => last(),
        At::Commit(commit) => match i64::try_from(commit.0) {
            Ok(id) if id <= last()? => Ok(id),
            _ => Err(StoreError::UnknownCommit(commit)),
        },
        At::Time(moment) => connection
            .prepare_cached(COMMIT_AT)
            .and_then(|mut query| query.query_row([moment.as_millis()], |row| row.get(0)).optional())
            .map(Option::unwrap_or_default)
            .map_err(backend),
    }
}

/// The columns of [`VERSION_AT`] and [`VERSIONS_UP_TO`].
type Stored = (i64, i64, i64, String);

fn stored(row: &Row<'_>) -> rusqlite::Result<Stored> {
    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
}

fn record(key: &Key, (version, commit, recorded_at, fact): Stored) -> Result<Record, StoreError> {
    Ok(Record {
        key: key.clone(),
        version: Version(count(version)?),
        commit: CommitId(count(commit)?),
        recorded_at: moment(recorded_at)?,
        fact: serde_json::from_str(&fact).map_err(|error| damaged(&format!("`{key}`: {error}")))?,
    })
}

fn version_at(connection: &Connection, key: &Key, at: i64) -> Result<Option<Record>, StoreError> {
    let found = connection
        .prepare_cached(VERSION_AT)
        .and_then(|mut query| query.query_row(params![key.as_str(), at], stored).optional())
        .map_err(backend)?;
    found.map(|found| record(key, found)).transpose()
}

fn versions_up_to(connection: &Connection, key: &Key, at: i64) -> Result<Vec<Record>, StoreError> {
    let mut query = connection.prepare_cached(VERSIONS_UP_TO).map_err(backend)?;
    let found = query.query_map(params![key.as_str(), at], stored).map_err(backend)?;
    found.map(|found| record(key, found.map_err(backend)?)).collect()
}

/// The stretches of keys to list, in order. Each includes its start and not its end.
fn ranges(scope: Option<&Key>, after: Option<&Key>) -> Vec<(String, String)> {
    // A space comes before, and `{` after, every character that a key may hold.
    let whole = match scope {
        // `0` follows `/`, so the second stretch is everything below the scope and nothing beside it.
        Some(scope) => {
            vec![(scope.to_string(), format!("{scope} ")), (format!("{scope}/"), format!("{scope}0"))]
        }
        None => vec![(String::new(), "{".into())],
    };
    let first = after.map(|after| format!("{after} ")).unwrap_or_default();
    whole.into_iter().map(|(from, to)| (from.max(first.clone()), to)).filter(|(from, to)| from < to).collect()
}

/// The fact as JSON, if reading it back gives the same fact.
fn to_json(key: &Key, fact: &Fact) -> Result<String, StoreError> {
    let refused = |reason: String| {
        StoreError::Backend(format!(
            "`{key}` holds a value that could not be read back, so nothing was written: {reason}: \
             make it simpler, with fewer lists and objects nested inside each other"
        ))
    };
    let json = serde_json::to_string(fact).map_err(|error| refused(error.to_string()))?;
    let back: Fact = serde_json::from_str(&json).map_err(|error| refused(error.to_string()))?;
    if back == *fact { Ok(json) } else { Err(refused("it changes on the way".into())) }
}

fn count(number: i64) -> Result<u64, StoreError> {
    u64::try_from(number).map_err(|_| damaged("a number is negative"))
}

fn moment(millis: i64) -> Result<Timestamp, StoreError> {
    Timestamp::from_millis(millis).map_err(|error| damaged(&error.to_string()))
}

fn damaged(what: &str) -> StoreError {
    StoreError::Backend(format!("the file is damaged: {what}: restore it from a backup"))
}

impl Store for SqliteStore {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        let mut connection = self.lock();
        let view = begin(&mut connection, TransactionBehavior::Deferred)?;
        let at = resolve(&view, at)?;
        keys.iter().map(|key| version_at(&view, key, at)).collect()
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        let mut connection = self.lock();
        let view = begin(&mut connection, TransactionBehavior::Deferred)?;
        let at = resolve(&view, at)?;
        keys.iter().map(|key| versions_up_to(&view, key, at)).collect()
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        let mut connection = self.lock();
        let view = begin(&mut connection, TransactionBehavior::Deferred)?;
        let at = resolve(&view, at)?;
        let mut query = view.prepare_cached(KEYS_BETWEEN).map_err(backend)?;
        let mut keys = Vec::new();
        for (from, to) in ranges(scope, page.after.as_ref()) {
            let left = i64::try_from(page.limit - keys.len()).unwrap_or(i64::MAX);
            let found = query
                .query_map(params![from, to, at, left], |row| row.get::<_, String>(0))
                .map_err(backend)?;
            for key in found {
                keys.push(Key::parse(&key.map_err(backend)?).map_err(|error| damaged(&error.to_string()))?);
            }
        }
        Ok(keys)
    }

    async fn commit(&self, writes: Vec<Write>, expected: Vec<Expected>) -> Result<Committed, StoreError> {
        let seen: HashSet<&Key> = expected.iter().map(|seen| &seen.key).collect();
        let mut written = HashSet::new();
        for Write { key, .. } in &writes {
            if !written.insert(key) {
                return Err(StoreError::DuplicateWrite(key.clone()));
            }
            if !seen.contains(key) {
                return Err(StoreError::MissingExpectation(key.clone()));
            }
        }

        let mut connection = self.lock();
        // Taking the write lock first means nothing can move between the checks and the writes.
        let transaction = begin(&mut connection, TransactionBehavior::Immediate)?;
        for Expected { key, version } in &expected {
            let actual = version_at(&transaction, key, i64::MAX)?.map(|record| record.version);
            if actual != *version {
                return Err(StoreError::Conflict { key: key.clone(), expected: *version, actual });
            }
        }

        let last = last_commit(&transaction)?;
        let now = (self.clock)();
        let recorded_at = last.map_or(now, |(_, last)| now.max(last));
        let (last_id, last_date) = last.unwrap_or((0, now));
        let next = last_id + 1;
        let mut versions = Vec::with_capacity(writes.len());
        let mut changed = false;
        for Write { key, fact } in &writes {
            let latest = version_at(&transaction, key, i64::MAX)?;
            if let Some(record) = &latest
                && record.fact == *fact
            {
                versions.push(record.version);
                continue;
            }
            let json = to_json(key, fact)?;
            if !changed {
                add(&transaction, ADD_COMMIT, params![next, recorded_at.as_millis()])?;
                changed = true;
            }
            let version = latest.map_or(0, |record| record.version.0) + 1;
            let number = i64::try_from(version).map_err(|_| damaged("a version number is too large"))?;
            add(&transaction, ADD_VERSION, params![key.as_str(), number, next, json])?;
            versions.push(Version(version));
        }
        if !changed {
            return Ok(Committed { commit: CommitId(count(last_id)?), recorded_at: last_date, versions });
        }
        transaction.commit().map_err(backend)?;
        Ok(Committed { commit: CommitId(count(next)?), recorded_at, versions })
    }
}

fn add(connection: &Connection, sql: &str, values: &[&dyn rusqlite::ToSql]) -> Result<(), StoreError> {
    connection.prepare_cached(sql).and_then(|mut insert| insert.execute(values)).map_err(backend)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use factkeep_conformance::{TestClock, block_on};
    use factkeep_contract::{Kind, Status};

    use super::*;

    fn write(value: i64) -> (Vec<Write>, Vec<Expected>) {
        let key = Key::parse("spend").unwrap();
        let fact = Fact::new(value, Kind::Observed, Status::Supported);
        (vec![Write { key: key.clone(), fact }], vec![Expected { key, version: None }])
    }

    #[test]
    fn every_query_uses_an_index() {
        let folder = tempfile::tempdir().unwrap();
        let store = SqliteStore::open(&folder.path().join("facts.db"), TestClock::new().clock()).unwrap();
        let connection = store.lock();
        for sql in [LAST_COMMIT, COMMIT_AT, VERSION_AT, VERSIONS_UP_TO, KEYS_BETWEEN] {
            let mut query = connection.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
            let nothing = vec![rusqlite::types::Null; query.parameter_count()];
            let steps = query.query_map(rusqlite::params_from_iter(nothing), |row| row.get(3)).unwrap();
            let plan = steps.collect::<Result<Vec<String>, _>>().unwrap().join("; ");
            let ordered = sql == LAST_COMMIT || plan.contains("SEARCH");
            assert!(ordered && !plan.contains("TEMP B-TREE"), "{sql}\n{plan}");
        }
    }

    /// No test can cut the power, so this holds the settings that a power cut needs.
    #[test]
    fn asks_for_commits_that_survive_a_power_cut() {
        let folder = tempfile::tempdir().unwrap();
        let store = SqliteStore::open(&folder.path().join("facts.db"), TestClock::new().clock()).unwrap();
        let connection = store.lock();
        for (setting, wanted) in [("synchronous", 2), ("fullfsync", 1), ("checkpoint_fullfsync", 1)] {
            let found: i64 = connection.pragma_query_value(None, setting, |row| row.get(0)).unwrap();
            assert_eq!(found, wanted, "{setting}");
        }
        let log: String = connection.pragma_query_value(None, "journal_mode", |row| row.get(0)).unwrap();
        assert_eq!(log, "wal");
    }

    /// Scenario: sqlite-store: Another program does not let go
    #[test]
    fn explains_a_lock_that_lasts() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("facts.db");
        let store =
            SqliteStore::open_with(&path, TestClock::new().clock(), Duration::from_millis(50)).unwrap();
        let other = Connection::open(&path).unwrap();
        other.execute_batch("BEGIN IMMEDIATE").unwrap();
        let (writes, expected) = write(1);
        let error = block_on(store.commit(writes.clone(), expected.clone())).unwrap_err().to_string();
        assert!(error.contains("another program") && error.contains("try again"), "{error}");
        let keys = [writes[0].key.clone()];
        assert_eq!(block_on(store.get_many(&keys, At::Latest)), Ok(vec![None]), "readers do not wait");
        other.execute_batch("ROLLBACK").unwrap();
        block_on(store.commit(writes, expected)).unwrap();
    }

    #[test]
    fn a_panic_leaves_the_store_usable() {
        let folder = tempfile::tempdir().unwrap();
        let broken = std::sync::atomic::AtomicBool::new(true);
        let clock: Clock = Arc::new(move || {
            assert!(!broken.swap(false, std::sync::atomic::Ordering::SeqCst), "the clock broke");
            Timestamp::from_millis(0).unwrap()
        });
        let store = SqliteStore::open(&folder.path().join("facts.db"), clock).unwrap();
        let (writes, expected) = write(1);
        let attempt = || block_on(store.commit(writes.clone(), expected.clone()));
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(attempt)).is_err());
        assert_eq!(attempt().unwrap().commit, CommitId(1));
    }
}
