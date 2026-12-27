//! A Factkeep store in one SQLite file.

mod file;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use factkeep_contract::moves::{self, Admitted, Log, Move, Stretch, Trace};
use factkeep_contract::{
    At, Author, Changed, Clock, CommitId, Committed, Expected, FactId, Key, Page, Record, Store, StoreError,
    Timestamp, Unreadable, Version, Write,
};
use rusqlite::{Connection, OptionalExtension, Row, ToSql, Transaction, TransactionBehavior, params};

use file::backend;

/// How long to wait for another program. A commit takes milliseconds, so longer means something is stuck.
const PATIENCE: Duration = Duration::from_secs(30);

const LAST_COMMIT: &str = "SELECT id, recorded_at FROM commits ORDER BY id DESC LIMIT 1";
// Dates never go back, so the last commit of a moment is the last one at or before it.
const COMMIT_AT: &str =
    "SELECT id FROM commits WHERE recorded_at <= ?1 ORDER BY recorded_at DESC, id DESC LIMIT 1";
const VERSION_AT: &str = "SELECT version, commit_id, recorded_at, author, fact, made
    FROM versions JOIN commits ON commits.id = commit_id
    WHERE key = ?1 AND commit_id <= ?2 AND version <= ?3 ORDER BY commit_id DESC LIMIT 1";
const VERSIONS_UP_TO: &str = "SELECT version, commit_id, recorded_at, author, fact, made
    FROM versions JOIN commits ON commits.id = commit_id
    WHERE key = ?1 AND commit_id <= ?2 AND version > ?3 AND version <= ?4 ORDER BY commit_id";
const FIRST_ABOVE: &str = "SELECT commit_id, recorded_at FROM versions JOIN commits ON commits.id = commit_id
    WHERE key = ?1 AND commit_id <= ?2 AND version > ?3 ORDER BY commit_id LIMIT 1";
const NEWEST_NUMBER: &str = "SELECT version FROM versions
    WHERE key = ?1 AND commit_id <= ?2 AND version <= ?3 ORDER BY commit_id DESC LIMIT 1";
const PLACE_IN_COMMIT: &str = "SELECT count(*) FROM versions WHERE commit_id = ?1 AND key <= ?2";
const KEYS_OF_COMMIT: &str = "SELECT key FROM versions WHERE commit_id = ?1 ORDER BY key";
const KEY_AT_PLACE: &str = "SELECT key FROM versions WHERE commit_id = ?1 ORDER BY key LIMIT 1 OFFSET ?2";
const LAST_MOVE: &str = "SELECT id FROM moves ORDER BY id DESC LIMIT 1";
const LAST_MOVE_OF: &str =
    "SELECT id FROM moves WHERE commit_id <= ?1 ORDER BY commit_id DESC, id DESC LIMIT 1";
const LEFT: &str = "SELECT moves.id, commit_id, recorded_at, author, from_key, to_key, version
    FROM moves JOIN commits ON commits.id = commit_id WHERE from_key = ?1 AND moves.id < ?2 ORDER BY moves.id DESC LIMIT 1";
const CAME: &str = "SELECT moves.id, commit_id, recorded_at, author, from_key, to_key, version
    FROM moves JOIN commits ON commits.id = commit_id WHERE to_key = ?1 AND moves.id < ?2 ORDER BY moves.id DESC LIMIT 1";
const NEXT: &str = "SELECT moves.id, commit_id, recorded_at, author, from_key, to_key, version
    FROM moves JOIN commits ON commits.id = commit_id
    WHERE from_key = ?1 AND moves.id > ?2 AND moves.id < ?3 ORDER BY moves.id LIMIT 1";
/// The keys that a move went to, for a list: some have no first version of their own.
const TARGETS_BETWEEN: &str = "SELECT DISTINCT to_key FROM moves
    WHERE to_key >= ?1 AND to_key < ?2 AND id < ?3 ORDER BY to_key LIMIT ?4";
const TARGETS_OF_COMMIT: &str = "SELECT to_key FROM moves WHERE commit_id = ?1 ORDER BY id";
const ADD_MOVE: &str = "INSERT INTO moves (commit_id, from_key, to_key, version) VALUES (?1, ?2, ?3, ?4)";
const KEYS_BETWEEN: &str = "SELECT key FROM versions INDEXED BY first_versions
    WHERE version = 1 AND key >= ?1 AND key < ?2 AND commit_id <= ?3 ORDER BY key LIMIT ?4";
// Rows are only added, in the order of the commits. So a row's number finds its place without another index.
const LAST_ROW: &str = "SELECT id FROM versions ORDER BY id DESC LIMIT 1";
const COMMIT_OF_ROW: &str = "SELECT commit_id FROM versions WHERE id >= ?1 ORDER BY id LIMIT 1";
const NEWEST_FROM_ROW: &str = "SELECT version, commit_id, recorded_at, author, fact, made, key
    FROM versions AS one JOIN commits ON commits.id = commit_id WHERE one.id >= ?1 AND NOT EXISTS
        (SELECT 1 FROM versions AS later WHERE later.key = one.key AND later.commit_id > one.commit_id)
    ORDER BY one.id";
const ADD_COMMIT: &str = "INSERT INTO commits (id, recorded_at, author) VALUES (?1, ?2, ?3)";
const ADD_VERSION: &str =
    "INSERT INTO versions (key, version, commit_id, fact, made) VALUES (?1, ?2, ?3, ?4, ?5)";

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
type Stored = (i64, i64, i64, String, String, Option<String>);

fn stored(row: &Row<'_>) -> rusqlite::Result<Stored> {
    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?))
}

/// What a row holds. The id and the addresses are worked out by [`Trace::complete`].
fn record(
    key: &Key,
    (version, commit, recorded_at, author, fact, made): Stored,
) -> Result<Record, StoreError> {
    let wrong = |error: serde_json::Error| {
        let problem = format!("the file is damaged: {error}: restore it from a backup");
        StoreError::Unreadable(vec![Unreadable { key: key.clone(), problem }])
    };
    Ok(Record {
        id: None,
        key: key.clone(),
        version: Version(count(version)?),
        commit: CommitId(count(commit)?),
        recorded_at: moment(recorded_at)?,
        by: serde_json::from_str(&author).map_err(wrong)?,
        made: made.map(|made| serde_json::from_str(&made)).transpose().map_err(wrong)?,
        addresses: Vec::new(),
        before: Vec::new(),
        fact: serde_json::from_str(&fact).map_err(wrong)?,
    })
}

/// The file as it was after one commit.
struct View<'a> {
    connection: &'a Connection,
    at: i64,
    /// Every move of this view has a smaller number. It is 1 as long as nothing ever moved.
    end: i64,
    /// The keys of a commit that was asked for more than once, so that a large import does not cost a count for each.
    commits: RefCell<HashMap<i64, Option<Rc<[String]>>>>,
}

impl<'a> View<'a> {
    fn new(connection: &'a Connection, at: At) -> Result<Self, StoreError> {
        let at = resolve(connection, at)?;
        let mut view = Self { connection, at, end: 1, commits: RefCell::default() };
        if view.one(LAST_MOVE, params![], |row| row.get::<_, i64>(0))?.is_some() {
            view.end = view.last_move_of(at)? + 1;
        }
        Ok(view)
    }

    fn one<T>(
        &self,
        sql: &str,
        values: &[&dyn ToSql],
        read: impl FnOnce(&Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<Option<T>, StoreError> {
        let mut query = self.connection.prepare_cached(sql).map_err(backend)?;
        query.query_row(values, read).optional().map_err(backend)
    }

    /// The number of the last move up to a commit, or 0.
    fn last_move_of(&self, commit: i64) -> Result<i64, StoreError> {
        Ok(self.one(LAST_MOVE_OF, params![commit], |row| row.get(0))?.unwrap_or(0))
    }

    fn a_move(&self, sql: &str, values: &[&dyn ToSql]) -> Result<Option<Move>, StoreError> {
        if self.end == 1 {
            return Ok(None);
        }
        type Row = (i64, i64, i64, String, String, String, i64);
        let read = |row: &rusqlite::Row<'_>| <Row as TryFrom<_>>::try_from(row);
        let Some((number, commit, moved_at, by, from, to, version)) = self.one(sql, values, read)? else {
            return Ok(None);
        };
        Ok(Some(Move {
            number: count(number)?,
            commit: CommitId(count(commit)?),
            moved_at: moment(moved_at)?,
            by: serde_json::from_str(&by).map_err(|error| damaged(&error.to_string()))?,
            from: known(&from)?,
            to: known(&to)?,
            version: Version(count(version)?),
        }))
    }

    fn place(&self, commit: i64, key: &Key) -> Result<usize, StoreError> {
        let kept = self.commits.borrow().get(&commit).cloned();
        let keys = match kept {
            None => {
                self.commits.borrow_mut().insert(commit, None);
                let place = self.one(PLACE_IN_COMMIT, params![commit, key.as_str()], |row| row.get(0))?;
                return Ok(usize::try_from(place.unwrap_or(0_i64)).unwrap_or(0));
            }
            Some(Some(keys)) => keys,
            Some(None) => {
                let mut query = self.connection.prepare_cached(KEYS_OF_COMMIT).map_err(backend)?;
                let found = query.query_map([commit], |row| row.get(0)).map_err(backend)?;
                let keys: Rc<[String]> = found.collect::<Result<Vec<_>, _>>().map_err(backend)?.into();
                self.commits.borrow_mut().insert(commit, Some(Rc::clone(&keys)));
                keys
            }
        };
        Ok(keys.partition_point(|other| other.as_str() <= key.as_str()))
    }

    /// The row of a version, by the key it was written at.
    fn row(&self, key: &Key, version: Version) -> Result<Option<Record>, StoreError> {
        let found = self.one(VERSION_AT, params![key.as_str(), self.at, number(version)], stored)?;
        found.map(|found| record(key, found)).transpose()
    }

    fn get(&self, key: &Key) -> Result<Option<Record>, StoreError> {
        let Some(trace) = Trace::find(self, key)? else { return Ok(None) };
        self.newest_of(&trace)
    }

    fn newest_of(&self, trace: &Trace) -> Result<Option<Record>, StoreError> {
        let Some((written_at, version)) = trace.newest(self)? else { return Ok(None) };
        // Who asked knows the fact by its address of now, also when it cannot be read.
        let row = self.row(written_at, version).map_err(|error| renamed(error, trace.key()))?;
        row.map(|record| trace.complete(self, record)).transpose()
    }

    fn history(&self, key: &Key) -> Result<Vec<Record>, StoreError> {
        let Some(trace) = Trace::find(self, key)? else { return Ok(Vec::new()) };
        let id = trace.id(self)?;
        let mut all: Vec<Record> = Vec::new();
        for Stretch { key, above, left } in &trace.stretches {
            let upto = left.as_ref().map_or(i64::MAX, |left| number(left.version));
            let mut query = self.connection.prepare_cached(VERSIONS_UP_TO).map_err(backend)?;
            let values = params![key.as_str(), self.at, number(*above), upto];
            for found in query.query_map(values, stored).map_err(backend)? {
                let one =
                    record(key, found.map_err(backend)?).map_err(|error| renamed(error, trace.key()))?;
                all.push(Record { id: id.clone(), ..one });
            }
        }
        if let Some(newest) = all.pop() {
            all.push(Record { key: newest.key.clone(), ..trace.complete(self, newest)? });
        }
        Ok(all)
    }

    /// Some keys of a stretch, in order, at most as many as asked.
    fn keys(
        &self,
        sql: &str,
        (from, to): (&str, &str),
        bound: i64,
        most: usize,
    ) -> Result<Vec<String>, StoreError> {
        let mut query = self.connection.prepare_cached(sql).map_err(backend)?;
        let most = i64::try_from(most).unwrap_or(i64::MAX);
        let found = query.query_map(params![from, to, bound, most], |row| row.get(0)).map_err(backend)?;
        found.collect::<Result<_, _>>().map_err(backend)
    }

    /// The addresses where a fact stands, in order.
    fn standing(&self, from: String, to: &str, most: usize) -> Result<Vec<Key>, StoreError> {
        if self.end == 1 {
            return self
                .keys(KEYS_BETWEEN, (&from, to), self.at, most)?
                .iter()
                .map(|key| known(key))
                .collect();
        }
        let (mut from, mut standing) = (from, Vec::new());
        while standing.len() < most {
            // Some of them were left, so a few more are asked for.
            let part = (most - standing.len()).saturating_add(100);
            let written = self.keys(KEYS_BETWEEN, (&from, to), self.at, part)?;
            let gone_to = self.keys(TARGETS_BETWEEN, (&from, to), self.end, part)?;
            // Past the end of a full part there can be more of its kind, so only up to there both are complete.
            let end = [&written, &gone_to]
                .into_iter()
                .filter(|keys| keys.len() == part)
                .filter_map(|keys| keys.last().cloned())
                .min();
            let mut keys: Vec<String> = written.into_iter().chain(gone_to).collect();
            keys.retain(|key| end.as_ref().is_none_or(|end| key <= end));
            keys.sort();
            keys.dedup();
            for key in &keys {
                let key = known(key)?;
                if standing.len() < most && moves::stands(self, &key)? {
                    standing.push(key);
                }
            }
            match end {
                // A space comes before every character that a key may hold.
                Some(end) => from = format!("{end} "),
                None => break,
            }
        }
        Ok(standing)
    }
}

impl Log for View<'_> {
    fn left(&self, key: &Key, end: u64) -> Result<Option<Move>, StoreError> {
        self.a_move(LEFT, params![key.as_str(), upto(end).min(self.end)])
    }

    fn came(&self, key: &Key, end: u64) -> Result<Option<Move>, StoreError> {
        self.a_move(CAME, params![key.as_str(), upto(end).min(self.end)])
    }

    fn next(&self, key: &Key, start: u64) -> Result<Option<Move>, StoreError> {
        self.a_move(NEXT, params![key.as_str(), upto(start), self.end])
    }

    fn begun(&self, key: &Key, above: Version) -> Result<Option<FactId>, StoreError> {
        let read = |row: &Row<'_>| Ok((row.get(0)?, row.get(1)?));
        let first = self.one(FIRST_ABOVE, params![key.as_str(), self.at, number(above)], read)?;
        let Some((commit, recorded_at)) = first else { return Ok(None) };
        let place = self.place(commit, key)?;
        Ok(Some(FactId::of(CommitId(count(commit)?), place, moment(recorded_at)?)))
    }

    fn written(&self, commit: CommitId, place: usize) -> Result<Option<(Key, u64)>, StoreError> {
        let (commit, place) = (upto(commit.0), i64::try_from(place).unwrap_or(i64::MAX) - 1);
        if commit > self.at || place < 0 {
            return Ok(None);
        }
        let key: Option<String> = self.one(KEY_AT_PLACE, params![commit, place], |row| row.get(0))?;
        key.map(|key| Ok((known(&key)?, count(self.last_move_of(commit)?)?))).transpose()
    }

    fn newest(
        &self,
        key: &Key,
        above: Version,
        most: Option<Version>,
    ) -> Result<Option<Version>, StoreError> {
        let most = most.map_or(i64::MAX, number);
        let found = self.one(NEWEST_NUMBER, params![key.as_str(), self.at, most], |row| row.get(0))?;
        let found = found.map(|version| Ok(Version(count(version)?))).transpose()?;
        Ok(found.filter(|version| *version > above))
    }
}

/// A number for SQLite. No commit, version or move ever comes near its limit.
fn upto(number: u64) -> i64 {
    i64::try_from(number).unwrap_or(i64::MAX)
}

fn number(version: Version) -> i64 {
    upto(version.0)
}

fn known(key: &str) -> Result<Key, StoreError> {
    Key::parse(key).map_err(|error| damaged(&error.to_string()))
}

/// The same problem, under the address of now.
fn renamed(error: StoreError, now: &Key) -> StoreError {
    match error {
        StoreError::Unreadable(bad) => StoreError::Unreadable(
            bad.into_iter().map(|bad| Unreadable { key: now.clone(), ..bad }).collect(),
        ),
        error => error,
    }
}

/// The number of the first row that a commit after this one wrote.
fn first_row_after(connection: &Connection, after: CommitId) -> Result<i64, StoreError> {
    let number = |sql, values: &[&dyn rusqlite::ToSql]| {
        let mut query = connection.prepare_cached(sql).map_err(backend)?;
        query.query_row(values, |row| row.get::<_, i64>(0)).optional().map_err(backend)
    };
    let (mut low, mut high) = (0, number(LAST_ROW, &[])?.unwrap_or(0) + 1);
    while low < high {
        let middle = low + (high - low) / 2;
        match number(COMMIT_OF_ROW, &[&middle])? {
            Some(commit) if count(commit)? <= after.0 => low = middle + 1,
            _ => high = middle,
        }
    }
    Ok(low)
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

fn count(number: i64) -> Result<u64, StoreError> {
    u64::try_from(number).map_err(|_| damaged("a number is negative"))
}

fn moment(millis: i64) -> Result<Timestamp, StoreError> {
    Timestamp::from_millis(millis).map_err(|error| damaged(&error.to_string()))
}

fn damaged(what: &str) -> StoreError {
    StoreError::Backend(format!("the file is damaged: {what}: restore it from a backup"))
}

/// Collects every result, or names every fact that cannot be read.
fn all_or_unreadable<T>(found: impl Iterator<Item = Result<T, StoreError>>) -> Result<Vec<T>, StoreError> {
    let (mut all, mut unreadable) = (Vec::new(), Vec::new());
    for one in found {
        match one {
            Err(StoreError::Unreadable(bad)) => unreadable.extend(bad),
            one => all.push(one?),
        }
    }
    if unreadable.is_empty() { Ok(all) } else { Err(StoreError::Unreadable(unreadable)) }
}

impl Store for SqliteStore {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        let mut connection = self.lock();
        let transaction = begin(&mut connection, TransactionBehavior::Deferred)?;
        let view = View::new(&transaction, at)?;
        all_or_unreadable(keys.iter().map(|key| view.get(key)))
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        let mut connection = self.lock();
        let transaction = begin(&mut connection, TransactionBehavior::Deferred)?;
        let view = View::new(&transaction, at)?;
        all_or_unreadable(keys.iter().map(|key| view.history(key)))
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        let mut connection = self.lock();
        let transaction = begin(&mut connection, TransactionBehavior::Deferred)?;
        let view = View::new(&transaction, at)?;
        let mut keys = Vec::new();
        for (from, to) in ranges(scope, page.after.as_ref()) {
            keys.extend(view.standing(from, &to, page.limit - keys.len())?);
        }
        Ok(keys)
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        let mut connection = self.lock();
        let transaction = begin(&mut connection, TransactionBehavior::Deferred)?;
        let view = View::new(&transaction, At::Latest)?;
        let last = CommitId(count(view.at)?);
        let (mut records, mut unreadable) = (Vec::new(), Vec::new());
        if last <= after {
            return Ok(Changed { records, unreadable, upto: after, last });
        }
        if view.end > 1 {
            for commit in after.0 + 1..=last.0 {
                if records.len() + unreadable.len() >= limit.max(1) {
                    return Ok(Changed { records, unreadable, upto: CommitId(commit - 1), last });
                }
                for trace in touched_last(&view, CommitId(commit))? {
                    match view.newest_of(&trace) {
                        Err(StoreError::Unreadable(bad)) => unreadable.extend(bad),
                        record => records.extend(record?),
                    }
                }
            }
            return Ok(Changed { records, unreadable, upto: last, last });
        }
        let first = first_row_after(&transaction, after)?;
        let mut query = transaction.prepare_cached(NEWEST_FROM_ROW).map_err(backend)?;
        let mut rows = query.query([first]).map_err(backend)?;
        let mut before = after;
        while let Some(row) = rows.next().map_err(backend)? {
            let key: String = row.get(6).map_err(backend)?;
            let key = known(&key)?;
            let stored = stored(row).map_err(backend)?;
            let commit = CommitId(count(stored.1)?);
            if commit != before && records.len() + unreadable.len() >= limit.max(1) {
                return Ok(Changed { records, unreadable, upto: before, last });
            }
            before = commit;
            match record(&key, stored) {
                Err(StoreError::Unreadable(bad)) => unreadable.extend(bad),
                record => records.push(Record { id: view.begun(&key, Version(0))?, ..record? }),
            }
        }
        Ok(Changed { records, unreadable, upto: last, last })
    }

    async fn commit(
        &self,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        by: Author,
    ) -> Result<Committed, StoreError> {
        by.check()?;
        let author = json("the author", serde_json::to_string(&by))?;
        let mut connection = self.lock();
        // Taking the write lock first means nothing can move between the checks and the writes.
        let transaction = begin(&mut connection, TransactionBehavior::Immediate)?;
        let view = View::new(&transaction, At::Latest)?;
        let admitted = moves::admit(&view, &writes, &expected)?;

        let last = last_commit(&transaction)?;
        let now = (self.clock)();
        let recorded_at = last.map_or(now, |(_, last)| now.max(last));
        let (last_id, last_date) = last.unwrap_or((0, now));
        let next = last_id + 1;
        let (mut versions, mut rows, mut moved) = (Vec::with_capacity(writes.len()), Vec::new(), Vec::new());
        for (write, Admitted { newest, last }) in writes.iter().zip(admitted) {
            if let Some(from) = &write.from {
                moved.push((from, &write.key, last));
            }
            let same = match &newest {
                Some((key, version)) => {
                    view.row(key, *version)?.is_some_and(|record| record.fact == write.fact)
                }
                None => false,
            };
            if same {
                versions.push(last);
                continue;
            }
            let version = Version(last.0 + 1);
            i64::try_from(version.0).map_err(|_| damaged("a version number is too large"))?;
            versions.push(version);
            rows.push((write, version));
        }
        if rows.is_empty() && moved.is_empty() {
            return Ok(Committed { commit: CommitId(count(last_id)?), recorded_at: last_date, versions });
        }
        add(&transaction, ADD_COMMIT, params![next, recorded_at.as_millis(), author])?;
        // The moves first: the file checks that a version follows the one that came with a move.
        for (from, to, version) in moved {
            add(&transaction, ADD_MOVE, params![next, from.as_str(), to.as_str(), number(version)])?;
        }
        for (Write { key, fact, made, .. }, version) in rows {
            let fact = json(&format!("`{key}`"), serde_json::to_string(fact))?;
            let made =
                made.as_ref().map(|made| json("the recipe", serde_json::to_string(made))).transpose()?;
            add(&transaction, ADD_VERSION, params![key.as_str(), number(version), next, fact, made])?;
        }
        drop(view);
        transaction.commit().map_err(backend)?;
        Ok(Committed { commit: CommitId(count(next)?), recorded_at, versions })
    }
}

/// The facts for which this commit is the last one that changed or moved them, in the order of their addresses.
fn touched_last(view: &View<'_>, commit: CommitId) -> Result<Vec<Trace>, StoreError> {
    let number = upto(commit.0);
    let mut keys = BTreeSet::new();
    for sql in [KEYS_OF_COMMIT, TARGETS_OF_COMMIT] {
        let mut query = view.connection.prepare_cached(sql).map_err(backend)?;
        let found = query.query_map([number], |row| row.get::<_, String>(0)).map_err(backend)?;
        for key in found {
            keys.insert(known(&key.map_err(backend)?)?);
        }
    }
    let start = count(view.last_move_of(number)?)?;
    let mut last = BTreeMap::new();
    for key in keys {
        let trace = Trace::on(view, key, start)?;
        let moved_on = trace.stretches.iter().rev().find_map(|stretch| stretch.left.as_ref());
        if moved_on.is_some_and(|moved| moved.commit > commit) {
            continue;
        }
        if let Some((key, version)) = trace.newest(view)? {
            let read = |row: &Row<'_>| row.get::<_, i64>(1);
            let wrote = view.one(VERSION_AT, params![key.as_str(), view.at, self::number(version)], read)?;
            if wrote.is_some_and(|wrote| wrote <= number) {
                last.insert(trace.key().clone(), trace);
            }
        }
    }
    Ok(last.into_values().collect())
}

fn json(what: &str, written: serde_json::Result<String>) -> Result<String, StoreError> {
    written.map_err(|error| StoreError::Backend(format!("{what} could not be written as JSON: {error}")))
}

fn add(connection: &Connection, sql: &str, values: &[&dyn rusqlite::ToSql]) -> Result<(), StoreError> {
    connection.prepare_cached(sql).and_then(|mut insert| insert.execute(values)).map_err(backend)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use factkeep_conformance::{TestClock, block_on};
    use factkeep_contract::{Fact, Kind, Status};

    use super::*;

    fn write(value: i64) -> (Vec<Write>, Vec<Expected>) {
        let key = Key::parse("spend").unwrap();
        let fact = Fact::new(value, Kind::Observed, Status::Supported);
        (vec![Write::new(key.clone(), fact)], vec![Expected { key, version: None }])
    }

    #[test]
    fn every_query_uses_an_index() {
        let folder = tempfile::tempdir().unwrap();
        let store = SqliteStore::open(&folder.path().join("facts.db"), TestClock::new().clock()).unwrap();
        let connection = store.lock();
        for sql in [
            LAST_COMMIT,
            COMMIT_AT,
            VERSION_AT,
            VERSIONS_UP_TO,
            KEYS_BETWEEN,
            LAST_ROW,
            COMMIT_OF_ROW,
            NEWEST_FROM_ROW,
            FIRST_ABOVE,
            NEWEST_NUMBER,
            PLACE_IN_COMMIT,
            KEYS_OF_COMMIT,
            KEY_AT_PLACE,
            LAST_MOVE,
            LAST_MOVE_OF,
            LEFT,
            CAME,
            NEXT,
            TARGETS_BETWEEN,
            TARGETS_OF_COMMIT,
        ] {
            let mut query = connection.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
            let nothing = vec![rusqlite::types::Null; query.parameter_count()];
            let steps = query.query_map(rusqlite::params_from_iter(nothing), |row| row.get(3)).unwrap();
            let plan = steps.collect::<Result<Vec<String>, _>>().unwrap().join("; ");
            let ordered = [LAST_COMMIT, LAST_ROW, LAST_MOVE].contains(&sql) || plan.contains("SEARCH");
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
        let error = block_on(store.commit(writes.clone(), expected.clone(), Author::default()))
            .unwrap_err()
            .to_string();
        assert!(error.contains("another program") && error.contains("try again"), "{error}");
        let keys = [writes[0].key.clone()];
        assert_eq!(block_on(store.get_many(&keys, At::Latest)), Ok(vec![None]), "readers do not wait");
        other.execute_batch("ROLLBACK").unwrap();
        block_on(store.commit(writes, expected, Author::default())).unwrap();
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
        let attempt = || block_on(store.commit(writes.clone(), expected.clone(), Author::default()));
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(attempt)).is_err());
        assert_eq!(attempt().unwrap().commit, CommitId(1));
    }
}
