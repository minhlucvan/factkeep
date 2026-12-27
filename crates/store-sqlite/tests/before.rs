//! A file that an earlier Factkeep wrote opens, and gives the answers that it gave there.

#![allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use std::{env, fs, thread};

use factkeep_conformance::{TestClock, block_on};
use factkeep_contract::{At, Author, Expected, Key, Store, Version, Write};
use factkeep_store_sqlite::SqliteStore;
use rusqlite::Connection;
use serde_json::Value;

const CHILD_FILE: &str = "FACTKEEP_TEST_FILE";

fn before(folder: &Path) -> PathBuf {
    let path = folder.join("facts.db");
    Connection::open(&path).unwrap().execute_batch(include_str!("before/format-2.sql")).unwrap();
    path
}

fn open(path: &Path) -> SqliteStore {
    SqliteStore::open(path, TestClock::new().clock()).unwrap()
}

fn format(path: &Path) -> i64 {
    Connection::open(path).unwrap().query_row("PRAGMA user_version", [], |row| row.get(0)).unwrap()
}

fn rows(path: &Path) -> Vec<String> {
    let file = Connection::open(path).unwrap();
    let mut all = Vec::new();
    for sql in [
        "SELECT id || '|' || key || '|' || version || '|' || commit_id || '|' || fact FROM versions ORDER BY id",
        "SELECT id || '|' || recorded_at || '|' || author FROM commits ORDER BY id",
    ] {
        let mut query = file.prepare(sql).unwrap();
        all.extend(query.query_map([], |row| row.get::<_, String>(0)).unwrap().map(Result::unwrap));
    }
    all
}

/// Takes out what the earlier program did not know, and fails if a fact has none.
fn without_ids(value: &mut Value) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(without_ids),
        Value::Object(fields) => {
            if fields.contains_key("recorded_at") && fields.contains_key("fact") {
                assert!(fields.remove("id").is_some(), "a record without an id: {fields:?}");
            }
            fields.values_mut().for_each(without_ids);
        }
        _ => {}
    }
}

/// Every answer that a store gives, about every moment, as JSON.
fn answers(store: &impl factkeep_contract::Store) -> serde_json::Value {
    use factkeep_conformance::block_on;
    use factkeep_contract::{At, CommitId, Page};
    use serde_json::json;
    let last = block_on(store.changed(CommitId(0), 1)).unwrap().last.0;
    let mut moments: Vec<At> = (0..=last).map(|commit| At::Commit(CommitId(commit))).collect();
    moments.push(At::Latest);
    for time in
        ["2026-02-28T00:00:00Z", "2026-03-02T12:00:00Z", "2026-03-04T00:00:00Z", "2027-01-01T00:00:00Z"]
    {
        moments.push(At::Time(time.parse().unwrap()));
    }
    let mut all = Vec::new();
    for at in &moments {
        let page = Page { after: None, limit: 1_000 };
        all.push(json!({"scan": at, "is": format!("{:?}", block_on(store.scan(None, page, *at)))}));
    }
    let names = [
        "spend",
        "pace",
        "plans/may",
        "plans/june",
        "gone",
        "back",
        "odd",
        "named/by-field",
        "people/ana",
        "none",
        "sys/reviews/plans/may/decision",
        "notes/renamed",
        "notes/old-name",
        "deep/er/key.with-signs_1",
    ];
    for name in names {
        let key = [factkeep_contract::Key::parse(name).unwrap()];
        for at in &moments {
            let shown = |found: Result<serde_json::Value, factkeep_contract::StoreError>| match found {
                Ok(value) => value,
                Err(error) => json!({"error": error}),
            };
            let get = shown(block_on(store.get_many(&key, *at)).map(|found| json!(found)));
            let history = shown(block_on(store.history(&key, *at)).map(|found| json!(found)));
            all.push(json!({"key": name, "at": at, "get": get, "history": history}));
        }
    }
    for after in 0..=last {
        for limit in [1, 2, 1_000] {
            all.push(json!({"after": after, "limit": limit, "changed": block_on(store.changed(CommitId(after), limit)).unwrap()}));
        }
    }
    json!(all)
}

fn same_as_before(store: &SqliteStore) {
    let mut now = answers(store);
    without_ids(&mut now);
    let then: Value = serde_json::from_str(include_str!("before/answers.json")).unwrap();
    let (now, then) = (now.as_array().unwrap(), then.as_array().unwrap());
    assert_eq!(now.len(), then.len());
    for (now, then) in now.iter().zip(then) {
        assert_eq!(now, then);
    }
}

/// Scenario: sqlite-store: A file of the earlier format is opened
#[test]
fn an_earlier_file_gives_every_answer_of_before() {
    let folder = tempfile::tempdir().unwrap();
    let path = before(folder.path());
    let stored = rows(&path);
    let store = open(&path);
    same_as_before(&store);
    let first = answers(&store);
    drop(store);
    assert_eq!((format(&path), rows(&path)), (3, stored), "no row may change");
    let store = open(&path);
    assert_eq!(answers(&store), first, "the ids are the same when the file is opened again");

    // From here on it is a file like any other.
    let key = |text: &str| Key::parse(text).unwrap();
    let now = block_on(store.get_many(&[key("plans/may")], At::Latest)).unwrap().remove(0).unwrap();
    let write = Write::new(key("archive/may"), now.fact.clone()).moved_from(key("plans/may"));
    let seen = vec![
        Expected { key: key("plans/may"), version: Some(now.version) },
        Expected { key: key("archive/may"), version: None },
    ];
    block_on(store.commit(vec![write], seen, Author::default())).unwrap();
    let moved = block_on(store.get_many(&[key("plans/may")], At::Latest)).unwrap().remove(0).unwrap();
    assert_eq!((moved.key, moved.version, moved.id), (key("archive/may"), Version(2), now.id));
}

#[test]
#[ignore = "started by a_stop_in_the_middle_of_the_step_changes_nothing"]
fn child_opens() {
    drop(open(Path::new(&env::var_os(CHILD_FILE).expect("this runs only as part of another test"))));
}

/// Scenario: sqlite-store: A file of the earlier format is opened
#[test]
fn a_stop_in_the_middle_of_the_step_changes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let path = before(folder.path());
    // Enough rows that the step takes a while.
    let file = Connection::open(&path).unwrap();
    file.execute_batch(
        "BEGIN; INSERT INTO commits SELECT max(id) + 1, max(recorded_at), '{}' FROM commits;
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 40000)
         INSERT INTO versions (key, version, commit_id, fact)
         SELECT 'many/' || i, 1, (SELECT max(id) FROM commits), '{\"value\":1,\"kind\":\"observed\",\"status\":\"supported\"}' FROM n;
         COMMIT;",
    )
    .unwrap();
    drop(file);
    let stored = rows(&path);
    let (mut before, mut after) = (0, 0);
    for round in 0..24 {
        let copy = folder.path().join(format!("copy-{round}.db"));
        fs::copy(&path, &copy).unwrap();
        let mut child = Command::new(env::current_exe().unwrap())
            .args(["--exact", "child_opens", "--ignored", "--quiet"])
            .env(CHILD_FILE, &copy)
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        thread::sleep(Duration::from_millis(3 + round * 4));
        child.kill().unwrap();
        child.wait().unwrap();
        // Looking at the file finishes or undoes what was left, as for any program that opens it next.
        match format(&copy) {
            2 => before += 1,
            3 => after += 1,
            other => panic!("format {other}"),
        }
        drop(open(&copy));
        assert_eq!((format(&copy), rows(&copy) == stored), (3, true), "round {round}");
        fs::remove_file(&copy).unwrap();
    }
    assert!(before > 0 && before + after == 24, "never stopped before the end: {before}, {after}");
}

/// Scenario: sqlite-store: A file of the earlier format is opened
#[test]
fn many_handles_take_the_step_together() {
    for _ in 0..10 {
        let folder = tempfile::tempdir().unwrap();
        let path = before(folder.path());
        thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| same_as_before(&open(&path)));
            }
        });
    }
}

/// Scenario: sqlite-store: Another tool changes a move
#[test]
fn the_file_refuses_changes_to_moves() {
    let folder = tempfile::tempdir().unwrap();
    let path = before(folder.path());
    let store = open(&path);
    let key = |text: &str| Key::parse(text).unwrap();
    let step = |from: &str, to: &str| {
        let now = block_on(store.get_many(&[key(from)], At::Latest)).unwrap().remove(0).unwrap();
        let seen = vec![
            Expected { key: key(from), version: Some(now.version) },
            Expected { key: key(to), version: None },
        ];
        let write = Write::new(key(to), now.fact).moved_from(key(from));
        block_on(store.commit(vec![write], seen, Author::default())).unwrap();
    };
    step("spend", "costs/spend");
    step("costs/spend", "old/spend");
    let first = answers(&store);
    let tool = Connection::open(&path).unwrap();
    for sql in [
        "UPDATE moves SET to_key = 'x'",
        "UPDATE moves SET version = 1 WHERE id = 1",
        "DELETE FROM moves",
        "DELETE FROM moves WHERE id = 2",
        "INSERT INTO moves (commit_id, from_key, to_key, version) VALUES (1, 'pace', 'x', 1)",
        "INSERT OR REPLACE INTO moves (id, commit_id, from_key, to_key, version)
         VALUES (1, (SELECT max(id) FROM commits), 'pace', 'x', 1)",
        "UPDATE versions SET made = '{}'",
        // A version below the one that the page had when it left.
        "INSERT INTO versions (key, version, commit_id, fact) VALUES ('costs/spend', 1, (SELECT max(id) FROM commits), '{}')",
    ] {
        let refused = tool.execute_batch(sql).unwrap_err().to_string();
        assert!(refused.contains("history is only added to"), "{sql}: {refused}");
    }
    assert_eq!(answers(&store), first);
}
