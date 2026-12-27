//! What a store in one file promises beyond the shared tests.

#![allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Barrier, mpsc};
use std::time::{Duration, Instant};
use std::{env, fs, thread};

use factkeep_conformance::{TestClock, block_on};
use factkeep_contract::{
    At, Author, CommitId, Committed, Expected, Fact, Key, Kind, Page, Record, Status, Store, StoreError,
    Version, Write,
};
use factkeep_store_sqlite::SqliteStore;
use rusqlite::Connection;
use serde_json::{Value, json};
use tempfile::TempDir;

const CHILD_FILE: &str = "FACTKEEP_TEST_FILE";

fn folder() -> (TempDir, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("facts.db");
    (folder, path)
}

fn open(path: &Path) -> SqliteStore {
    SqliteStore::open(path, TestClock::new().clock()).unwrap()
}

fn refusal(path: &Path) -> String {
    match SqliteStore::open(path, TestClock::new().clock()) {
        Ok(_) => panic!("{} was opened", path.display()),
        Err(error) => error.to_string(),
    }
}

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn commit(
    store: &SqliteStore,
    facts: &[(Key, Value)],
    seen: Option<Version>,
) -> Result<Committed, StoreError> {
    let write = |(key, value): &(Key, Value)| {
        Write::new(key.clone(), Fact::new(value.clone(), Kind::Observed, Status::Supported))
    };
    let expected = facts.iter().map(|(key, _)| Expected { key: key.clone(), version: seen }).collect();
    block_on(store.commit(facts.iter().map(write).collect(), expected, Author::default()))
}

fn put(store: &SqliteStore, name: &str, value: impl Into<Value>, seen: Option<u64>) -> Committed {
    commit(store, &[(key(name), value.into())], seen.map(Version)).unwrap()
}

fn read(store: &SqliteStore, keys: &[Key]) -> Vec<Option<Record>> {
    block_on(store.get_many(keys, At::Latest)).unwrap()
}

fn latest(store: &SqliteStore, name: &str) -> Option<Record> {
    read(store, &[key(name)]).remove(0)
}

fn numbered(count: usize) -> Vec<Key> {
    (0..count).map(|n| key(&format!("k/{n:05}"))).collect()
}

/// Commits the same value to every key, `rounds` times.
fn write_rounds(store: &SqliteStore, keys: &[Key], rounds: impl Iterator<Item = u64>) {
    for round in rounds {
        let facts: Vec<_> = keys.iter().map(|key| (key.clone(), json!(round))).collect();
        commit(store, &facts, (round > 1).then(|| Version(round - 1))).unwrap();
    }
}

/// The version all keys share. Fails if one commit was only partly there.
fn shared_version(store: &SqliteStore, keys: &[Key]) -> u64 {
    let versions: Vec<_> =
        read(store, keys).into_iter().map(|record| record.map_or(0, |record| record.version.0)).collect();
    assert!(versions.windows(2).all(|pair| pair[0] == pair[1]), "part of a commit is there: {versions:?}");
    versions[0]
}

/// Another program. It is stopped when the test ends, also when the test fails.
struct Program(Child);

impl Drop for Program {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Runs one of the ignored tests below as a separate program.
fn child(test: &str, path: &Path) -> Program {
    let child = Command::new(env::current_exe().unwrap())
        .args(["--exact", test, "--ignored", "--quiet"])
        .env(CHILD_FILE, path)
        .stdout(Stdio::null())
        .spawn();
    Program(child.unwrap())
}

fn child_store() -> SqliteStore {
    open(Path::new(&env::var_os(CHILD_FILE).expect("this runs only as part of another test")))
}

/// Scenario: sqlite-store: The file is opened again
#[test]
fn survives_reopening() {
    let (_folder, path) = folder();
    let clock = TestClock::new();
    let store = SqliteStore::open(&path, clock.clock()).unwrap();
    put(&store, "spend", 1, None);
    clock.set("2026-03-02T12:00:00.123Z");
    put(&store, "spend", 2, Some(1));
    let before = block_on(store.history(&[key("spend")], At::Latest)).unwrap();
    drop(store);
    assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1, "a closed store is one file");

    let store = open(&path);
    assert_eq!(block_on(store.history(&[key("spend")], At::Latest)).unwrap(), before);
    assert_eq!(before[0].len(), 2);
    let next = put(&store, "spend", 3, Some(2));
    assert_eq!((next.commit, next.versions), (CommitId(3), vec![Version(3)]));
    assert_eq!(next.recorded_at, before[0][1].recorded_at, "the date must not go back after reopening");
}

#[test]
#[ignore = "started by survives_a_killed_writer"]
fn child_keeps_committing() {
    let store = child_store();
    let keys = numbered(200);
    let next = shared_version(&store, &keys) + 1;
    // The end is far off, but a forgotten program must not run for ever.
    write_rounds(&store, &keys, next..next + 5_000);
}

/// Scenario: sqlite-store: The writer is killed part way
#[test]
fn survives_a_killed_writer() {
    let (_folder, path) = folder();
    let keys = numbered(200);
    drop(open(&path));
    let mut last = 0;
    for round in 0..8 {
        let mut writer = child("child_keeps_committing", &path);
        let store = open(&path);
        while shared_version(&store, &keys) < last + 2 {
            assert!(writer.0.try_wait().unwrap().is_none(), "the writer stopped by itself");
        }
        // Lands at a different point of a commit each time.
        thread::sleep(Duration::from_micros(round * 1_700));
        drop(store);
        drop(writer);

        let store = open(&path);
        let version = shared_version(&store, &keys);
        assert!(version >= last + 2);
        assert_eq!(latest(&store, "k/00000").unwrap().commit, CommitId(version));
        last = version;
    }
}

/// Scenario: sqlite-store: The newest part of the file is lost
#[test]
fn survives_a_cut_log() {
    let (folder, path) = folder();
    let keys = numbered(20);
    let store = open(&path);
    write_rounds(&store, &keys, 1..=6);
    let (main, log) = (fs::read(&path).unwrap(), fs::read(folder.path().join("facts.db-wal")).unwrap());
    let mut versions = Vec::new();
    for cut in (0..=48).map(|part| log.len() * part / 48) {
        let copy = folder.path().join(format!("cut-{cut}.db"));
        fs::write(&copy, &main).unwrap();
        fs::write(folder.path().join(format!("cut-{cut}.db-wal")), &log[..cut]).unwrap();
        versions.push(shared_version(&open(&copy), &keys));
    }
    assert!(versions.is_sorted());
    versions.dedup();
    assert_eq!(versions, [0, 1, 2, 3, 4, 5, 6]);
}

/// Scenario: sqlite-store: Handles race for one key
/// Scenario: sqlite-store: Several handles create the file
#[test]
fn one_of_many_handles_wins() {
    for _ in 0..10 {
        let (_folder, path) = folder();
        let start = Barrier::new(8);
        let results: Vec<_> = thread::scope(|scope| {
            let race = |writer: u64| {
                let (start, path) = (&start, &path);
                scope.spawn(move || {
                    start.wait();
                    let store = SqliteStore::open(path, TestClock::new().clock());
                    // Everyone gets here, also after a failure, or the others would wait for ever.
                    start.wait();
                    commit(&store.unwrap(), &[(key("claim"), json!(writer))], None)
                })
            };
            let threads: Vec<_> = (0..8).map(race).collect();
            threads.into_iter().map(|thread| thread.join().unwrap()).collect()
        });
        assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
        let late = StoreError::Conflict { key: key("claim"), expected: None, actual: Some(Version(1)) };
        assert_eq!(results.iter().filter(|result| **result == Err(late.clone())).count(), 7, "{results:?}");
    }
}

#[test]
#[ignore = "started by programs_lose_no_update"]
fn child_adds_25() {
    let store = child_store();
    for _ in 0..25 {
        loop {
            let seen = latest(&store, "count");
            let value = seen.as_ref().map_or(0, |record| record.fact.value.as_u64().unwrap());
            match commit(&store, &[(key("count"), json!(value + 1))], seen.map(|record| record.version)) {
                Ok(_) => break,
                Err(StoreError::Conflict { .. }) => {}
                Err(error) => panic!("{error}"),
            }
        }
    }
}

/// Scenario: sqlite-store: Programs add to one fact
#[test]
fn programs_lose_no_update() {
    let (_folder, path) = folder();
    let programs: Vec<_> = (0..4).map(|_| child("child_adds_25", &path)).collect();
    for mut program in programs {
        assert!(program.0.wait().unwrap().success());
    }
    let end = latest(&open(&path), "count").unwrap();
    assert_eq!((end.fact.value, end.version), (json!(100), Version(100)));
}

/// Scenario: sqlite-store: A read meets a writer
#[test]
fn a_read_is_one_moment() {
    let (_folder, path) = folder();
    let mut keys = vec![key("a")];
    keys.extend(numbered(1_000));
    keys.push(key("z"));
    let ends = [key("a"), key("z")];
    let writer = open(&path);
    write_rounds(&writer, &ends, 1..=1);
    thread::scope(|scope| {
        // The writer goes on until the reader has seen enough, however fast each of them is. If the reader fails,
        // `enough` is dropped, and that ends the writer too.
        let (enough, stop) = mpsc::channel::<()>();
        let (writer, ends) = (&writer, &ends);
        scope.spawn(move || {
            for round in 2.. {
                if stop.try_recv() != Err(mpsc::TryRecvError::Empty) {
                    break;
                }
                write_rounds(writer, ends, round..=round);
            }
        });
        let reader = open(&path);
        let mut seen = Vec::new();
        let start = Instant::now();
        while seen.len() < 10 {
            assert!(
                start.elapsed() < Duration::from_secs(60),
                "the reads did not overlap the writes: {seen:?}"
            );
            let found = read(&reader, &keys);
            let (first, last) = (found[0].as_ref().unwrap(), found[1_001].as_ref().unwrap());
            assert_eq!(first.version, last.version);
            let histories = block_on(reader.history(&keys, At::Latest)).unwrap();
            assert_eq!(histories[0].len(), histories[1_001].len());
            seen.push(first.version);
            seen.dedup();
        }
        drop(enough);
    });
}

#[test]
fn waits_for_a_writer_before_it_turns_on_the_log() {
    let (_folder, path) = folder();
    drop(open(&path));
    let writer = Connection::open(&path).unwrap();
    writer.execute_batch("PRAGMA journal_mode = DELETE; BEGIN IMMEDIATE;").unwrap();
    thread::scope(|scope| {
        let opening = scope.spawn(|| put(&open(&path), "spend", 1, None));
        thread::sleep(Duration::from_millis(300));
        assert!(!opening.is_finished());
        writer.execute_batch("COMMIT").unwrap();
        assert_eq!(opening.join().unwrap().commit, CommitId(1));
    });
}

/// Scenario: sqlite-store: The file belongs to something else
#[test]
fn refuses_a_foreign_file() {
    let (folder, _) = folder();
    let sqlite = |name: &str, sql: &str| {
        let path = folder.path().join(name);
        Connection::open(&path).unwrap().execute_batch(sql).unwrap();
        path
    };
    let short = folder.path().join("short.txt");
    fs::write(&short, "hello").unwrap();
    let long = folder.path().join("long.txt");
    fs::write(&long, "not a store\n".repeat(1_000)).unwrap();
    let foreign = [
        short,
        long,
        sqlite("table.db", "CREATE TABLE commits (id INTEGER PRIMARY KEY)"),
        sqlite("marked.db", "PRAGMA application_id = 7"),
        sqlite("numbered.db", "PRAGMA user_version = 1"),
    ];
    for path in foreign {
        let before = fs::read(&path).unwrap();
        let error = refusal(&path);
        assert!(error.contains("not a Factkeep store") && error.contains("another path"), "{error}");
        assert_eq!(fs::read(&path).unwrap(), before, "{} was changed", path.display());
    }
}

#[test]
fn explains_a_path_that_cannot_be_used() {
    let (folder, _) = folder();
    let missing = refusal(&folder.path().join("none/facts.db"));
    assert!(missing.contains("folder"), "{missing}");
    // Windows refuses a folder one step earlier than other systems.
    let a_folder = refusal(folder.path());
    assert!(a_folder.contains("read and write") && a_folder.contains("folder"), "{a_folder}");
    assert!(refusal(Path::new("")).contains("path"));
}

/// Scenario: sqlite-store: The file is from a newer Factkeep
/// Scenario: sqlite-store: An earlier program opens the new file
#[test]
fn refuses_a_newer_file() {
    let (_folder, path) = folder();
    drop(open(&path));
    Connection::open(&path).unwrap().execute_batch("PRAGMA user_version = 4").unwrap();
    let before = fs::read(&path).unwrap();
    let error = refusal(&path);
    assert!(error.contains("newer") && error.contains("update Factkeep"), "{error}");
    assert_eq!(fs::read(&path).unwrap(), before);
}

/// Scenario: sqlite-store: The file is upgraded while it is open
#[test]
fn stops_when_the_file_is_upgraded() {
    let (_folder, path) = folder();
    let store = open(&path);
    put(&store, "spend", 1, None);
    Connection::open(&path).unwrap().execute_batch("PRAGMA user_version = 4").unwrap();
    let read = block_on(store.get_many(&[key("spend")], At::Latest)).unwrap_err();
    let write = commit(&store, &[(key("pace"), json!(1))], None).unwrap_err();
    assert!(read.to_string().contains("update Factkeep"), "{read}");
    assert_eq!(read, write);
}

/// Scenario: sqlite-store: A new file is private
#[cfg(unix)]
#[test]
fn creates_private_files() {
    use std::os::unix::fs::PermissionsExt;

    let (folder, path) = folder();
    let store = open(&path);
    put(&store, "spend", 1, None);
    let modes: Vec<_> = fs::read_dir(folder.path())
        .unwrap()
        .map(|entry| entry.unwrap().metadata().unwrap().permissions().mode() & 0o777)
        .collect();
    assert_eq!(modes, [0o600; 3], "the file and its two side files");
}

/// Scenario: sqlite-store: Another tool tries to change history
#[test]
fn the_file_refuses_changes_to_history() {
    let (_folder, path) = folder();
    let store = open(&path);
    put(&store, "spend", 1, None);
    put(&store, "spend", 2, Some(1));
    let before = block_on(store.history(&[key("spend")], At::Latest)).unwrap();
    let tool = Connection::open(&path).unwrap();
    for sql in [
        "UPDATE versions SET fact = '{}'",
        "UPDATE versions SET version = 9 WHERE version = 1",
        "DELETE FROM versions",
        "DELETE FROM versions WHERE version = 2",
        "UPDATE commits SET recorded_at = 0",
        "DELETE FROM commits",
        "INSERT OR REPLACE INTO versions (id, key, version, commit_id, fact) VALUES (1, 'other', 1, 2, '{}')",
        "INSERT OR REPLACE INTO versions (key, version, commit_id, fact) VALUES ('spend', 3, 2, '{}')",
        "INSERT INTO versions (key, version, commit_id, fact) VALUES ('other', 1, 1, '{}')",
        "INSERT INTO versions (key, version, commit_id, fact) VALUES ('other', 2, 2, '{}')",
        "INSERT OR REPLACE INTO commits (id, recorded_at) VALUES (2, 9999999999999)",
        "INSERT INTO commits (id, recorded_at) VALUES (4, 9999999999999)",
        "INSERT INTO commits (id, recorded_at) VALUES (3, 0)",
    ] {
        let refused = tool.execute(sql, []).expect_err(sql).to_string();
        assert!(refused.contains("history is only added to"), "{sql}: {refused}");
    }
    assert_eq!(block_on(store.history(&[key("spend")], At::Latest)).unwrap(), before);
    put(&store, "spend", 3, Some(2));
}

/// Scenario: sqlite-store: Thousands of keys are read at once
#[test]
fn reads_thousands_of_keys() {
    let (_folder, path) = folder();
    let store = open(&path);
    let mut keys = numbered(5_000);
    write_rounds(&store, &keys, 1..=2);
    keys.reverse();
    let found = read(&store, &keys);
    assert!(found.iter().zip(&keys).all(|(record, key)| record.as_ref().unwrap().key == *key));
    assert_eq!(found.len(), 5_000);
    let histories = block_on(store.history(&keys, At::Latest)).unwrap();
    assert_eq!(histories.len(), 5_000);
    assert!(histories.iter().zip(&keys).all(|(all, key)| all.len() == 2 && all[1].key == *key));
}

/// Scenario: sqlite-store: Numbers have many digits
#[test]
fn returns_numbers_exactly() {
    let (_folder, path) = folder();
    let store = open(&path);
    // A fixed spread of bit patterns: a plain JSON reader gets some of them wrong in the last digit.
    let mut bits = 0x9E37_79B9_7F4A_7C15_u64;
    let mut fractions = vec![0.1 + 0.2, f64::MAX, f64::MIN_POSITIVE, 5e-324, 1e23, 122.416_294_033_786_58];
    while fractions.len() < 5_000 {
        bits ^= bits << 13;
        bits ^= bits >> 7;
        bits ^= bits << 17;
        fractions.extend(Some(f64::from_bits(bits)).filter(|number| number.is_finite()));
    }
    let value = json!({"whole": [u64::MAX, i64::MIN, 0, 9_007_199_254_740_993_u64], "fractions": fractions});
    put(&store, "numbers", value.clone(), None);
    assert_eq!(latest(&store, "numbers").unwrap().fact.value, value);
}

/// Scenario: sqlite-store: A fact is nested too deeply
#[test]
fn refuses_a_fact_it_could_not_read_back() {
    let (_folder, path) = folder();
    let store = open(&path);
    let nested = |depth| (0..depth).fold(json!(1), |value, _| json!([value]));
    let error =
        commit(&store, &[(key("a"), json!(1)), (key("deep"), nested(200))], None).unwrap_err().to_string();
    assert!(error.contains("`deep`") && error.contains("nested"), "{error}");
    assert!(latest(&store, "a").is_none());
    put(&store, "deep", nested(64), None);
    assert_eq!(latest(&store, "deep").unwrap().fact.value, nested(64));
}

#[test]
fn lists_like_a_plain_filter() {
    let (_folder, path) = folder();
    let store = open(&path);
    let parts = ["a", "a_b", "axb", "a-b", "a.b", "a0", "ab", "0", "z", "zz"];
    let mut keys: Vec<Key> = parts.iter().map(|part| key(part)).collect();
    keys.extend(parts.iter().flat_map(|top| parts.iter().map(move |low| key(&format!("{top}/{low}")))));
    let facts: Vec<_> = keys.iter().map(|key| (key.clone(), json!(1))).collect();
    commit(&store, &facts, None).unwrap();
    keys.sort();
    let unused = key("a/a/a");
    let choices: Vec<Option<&Key>> = keys.iter().chain([&unused]).map(Some).chain([None]).collect();
    for &scope in &choices {
        for &after in &choices {
            for limit in [0, 1, 3, usize::MAX] {
                let plain: Vec<_> = keys
                    .iter()
                    .filter(|key| scope.is_none_or(|scope| key.is_within(scope)))
                    .filter(|key| after.is_none_or(|after| *key > after))
                    .take(limit)
                    .cloned()
                    .collect();
                let page = Page { after: after.cloned(), limit };
                let found = block_on(store.scan(scope, page, At::Latest)).unwrap();
                assert_eq!(found, plain, "scope {scope:?}, after {after:?}, limit {limit}");
            }
        }
    }
}

#[test]
fn a_huge_commit_number_is_unknown() {
    let (_folder, path) = folder();
    let store = open(&path);
    let unknown = CommitId(u64::MAX);
    let refused = block_on(store.get_many(&[key("a")], At::Commit(unknown)));
    assert_eq!(refused, Err(StoreError::UnknownCommit(unknown)));
    assert_eq!(block_on(store.get_many(&[key("a")], At::Commit(CommitId(0)))), Ok(vec![None]));
}

/// Scenario: store: A stored fact already has a reserved name
#[test]
fn a_file_that_holds_a_reserved_name_still_works() {
    let (_folder, path) = folder();
    let store = open(&path);
    put(&store, "spend", 1, None);
    let tool = Connection::open(&path).unwrap();
    tool.execute_batch("INSERT INTO commits SELECT 2, recorded_at, author FROM commits").unwrap();
    for (name, value) in [("later", json!({"_later": 1})), ("sys/notes/a", json!(1))] {
        let fact = Fact::new(value, Kind::Observed, Status::Supported);
        tool.execute(
            "INSERT INTO versions (key, version, commit_id, fact) VALUES (?1, 1, 2, ?2)",
            [name, &serde_json::to_string(&fact).unwrap()],
        )
        .unwrap();
    }
    let page = Page { after: None, limit: 10 };
    let names = block_on(store.scan(None, page, At::Latest)).unwrap();
    assert_eq!(names, [key("later"), key("spend"), key("sys/notes/a")]);
    assert_eq!(latest(&store, "later").unwrap().fact.value, json!({"_later": 1}));
    assert_eq!(latest(&store, "sys/notes/a").unwrap().fact.value, 1);

    put(&store, "spend", 2, Some(1));
    let refused = commit(&store, &[(key("later"), json!({"_later": 2}))], Some(Version(1))).unwrap_err();
    assert_eq!(refused, StoreError::ReservedValue { key: key("later"), name: "_later".into() });
    let refused = commit(&store, &[(key("sys/notes/a"), json!(2))], Some(Version(1))).unwrap_err();
    assert_eq!(refused, StoreError::ReservedKey(key("sys/notes/a")));
    put(&store, "later", 3, Some(1));
}

/// A damaged disk can break one row and leave the rest.
#[test]
fn a_damaged_row_is_named() {
    let (_folder, path) = folder();
    let store = open(&path);
    put(&store, "bad", 1, None);
    put(&store, "good", 1, None);
    let tool = Connection::open(&path).unwrap();
    without_triggers(&tool);
    tool.execute("UPDATE versions SET fact = '{bad' WHERE key = 'bad'", []).unwrap();
    block_on(factkeep_conformance::names_what_cannot_be_read(store));
}

/// Scenario: store: A long part is there already
#[test]
fn a_long_part_from_before_the_limit_stays_readable() {
    let (_folder, path) = folder();
    let store = open(&path);
    put(&store, "old", 1, None);
    let long = format!("old/{}", "a".repeat(300));
    let tool = Connection::open(&path).unwrap();
    without_triggers(&tool);
    tool.execute("UPDATE versions SET key = ?1", [&long]).unwrap();
    block_on(factkeep_conformance::keeps_a_long_part_readable(store, &long));
}

/// Takes away what keeps old versions from being changed.
fn without_triggers(tool: &Connection) {
    let mut names = tool.prepare("SELECT name FROM sqlite_master WHERE type = 'trigger'").unwrap();
    let triggers: Vec<String> = names.query_map([], |row| row.get(0)).unwrap().map(Result::unwrap).collect();
    for name in triggers {
        tool.execute_batch(&format!("DROP TRIGGER {name}")).unwrap();
    }
}
