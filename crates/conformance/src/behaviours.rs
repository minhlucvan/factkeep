#![allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]

use factkeep_contract::{
    CommitId, Dependency, Expected, Fact, Key, Kind, Page, Status, Store, StoreError, Version, Write,
};

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn write(name: &str, value: i64) -> Write {
    let fact =
        Fact { value: value.into(), kind: Kind::Observed, status: Status::Supported, rests_on: Vec::new() };
    Write { key: key(name), fact }
}

fn saw(name: &str, version: Option<u64>) -> Expected {
    Expected { key: key(name), version: version.map(Version) }
}

async fn put(store: &impl Store, name: &str, value: i64, seen: Option<u64>) -> CommitId {
    store.commit(vec![write(name, value)], vec![saw(name, seen)]).await.unwrap().commit
}

async fn value(store: &impl Store, name: &str, at: Option<CommitId>) -> Option<serde_json::Value> {
    store.get_many(&[key(name)], at).await.unwrap().remove(0).map(|record| record.fact.value)
}

async fn names(store: &impl Store, scope: Option<&str>, after: Option<&str>, limit: usize) -> Vec<String> {
    let page = Page { after: after.map(key), limit };
    let keys = store.scan(scope.map(key).as_ref(), page, None).await.unwrap();
    keys.into_iter().map(String::from).collect()
}

/// Scenario: store: Facts are read back in the order asked
pub async fn reads_back_in_order(store: impl Store) {
    let mut pace = write("pace", 7);
    pace.fact.rests_on = vec![Dependency { key: key("spend"), version: Version(1) }];
    let writes = vec![write("spend", 5), pace.clone()];
    let done = store.commit(writes, vec![saw("spend", None), saw("pace", None)]).await.unwrap();
    assert_eq!(done.versions, [Version(1), Version(1)]);

    let found = store.get_many(&[key("pace"), key("none"), key("spend")], None).await.unwrap();
    assert_eq!(found.len(), 3);
    let first = found[0].as_ref().unwrap();
    assert_eq!((&first.key, first.version, first.commit), (&key("pace"), Version(1), done.commit));
    assert_eq!(first.fact, pace.fact);
    assert!(found[1].is_none());
    assert_eq!(found[2].as_ref().unwrap().fact.value, 5);
}

/// Scenario: store: Someone else wrote first
pub async fn refuses_a_commit_that_saw_an_old_version(store: impl Store) {
    put(&store, "spend", 1, None).await;
    put(&store, "spend", 2, Some(1)).await;
    let late = store.commit(vec![write("spend", 3)], vec![saw("spend", Some(1))]).await;
    let conflict =
        StoreError::Conflict { key: key("spend"), expected: Some(Version(1)), actual: Some(Version(2)) };
    assert_eq!(late, Err(conflict));
    assert_eq!(value(&store, "spend", None).await, Some(2.into()));
}

/// Scenario: store: One write in a batch is refused
pub async fn writes_all_or_nothing(store: impl Store) {
    put(&store, "b", 1, None).await;
    let batch = vec![write("a", 9), write("b", 9)];
    assert!(store.commit(batch, vec![saw("a", None), saw("b", None)]).await.is_err());
    assert_eq!(value(&store, "a", None).await, None);
    assert_eq!(value(&store, "b", None).await, Some(1.into()));
}

/// Scenario: store: The author did not read first
pub async fn refuses_a_write_without_an_expected_version(store: impl Store) {
    let blind = store.commit(vec![write("spend", 1)], Vec::new()).await;
    assert_eq!(blind, Err(StoreError::MissingExpectation(key("spend"))));
    assert_eq!(value(&store, "spend", None).await, None);
}

/// Scenario: store: One batch writes a key twice
pub async fn refuses_two_writes_to_one_key(store: impl Store) {
    let twice = store.commit(vec![write("a", 1), write("a", 2)], vec![saw("a", None)]).await;
    assert_eq!(twice, Err(StoreError::DuplicateWrite(key("a"))));
    assert_eq!(value(&store, "a", None).await, None);
}

/// Scenario: store: A source moved while a derived fact was being written
pub async fn checks_facts_that_were_only_read(store: impl Store) {
    put(&store, "spend", 1, None).await;
    put(&store, "spend", 2, Some(1)).await;
    let late = store.commit(vec![write("pace", 3)], vec![saw("pace", None), saw("spend", Some(1))]).await;
    assert!(matches!(late, Err(StoreError::Conflict { key: moved, .. }) if moved == key("spend")));
    assert_eq!(value(&store, "pace", None).await, None);
}

/// Scenario: store: An earlier commit is read
pub async fn keeps_old_versions_readable(store: impl Store) {
    let first = put(&store, "spend", 1, None).await;
    let second = put(&store, "spend", 2, Some(1)).await;
    put(&store, "later", 3, None).await;
    assert!(first < second);
    assert_eq!(value(&store, "spend", Some(first)).await, Some(1.into()));
    assert_eq!(value(&store, "spend", Some(second)).await, Some(2.into()));
    assert_eq!(value(&store, "later", Some(second)).await, None);
    let page = Page { after: None, limit: 10 };
    assert_eq!(store.scan(None, page, Some(second)).await.unwrap(), [key("spend")]);
}

/// Scenario: store: The commit does not exist
pub async fn refuses_an_unknown_commit(store: impl Store) {
    let last = put(&store, "spend", 1, None).await;
    let unknown = CommitId(last.0 + 1_000);
    assert_eq!(store.get_many(&[key("spend")], Some(unknown)).await, Err(StoreError::UnknownCommit(unknown)));
    let page = Page { after: None, limit: 10 };
    assert_eq!(store.scan(None, page, Some(unknown)).await, Err(StoreError::UnknownCommit(unknown)));
}

/// Scenario: store: Two scopes have similar names
pub async fn lists_a_scope_by_whole_segments(store: impl Store) {
    for name in ["team/4", "team/4/a", "team/42/b", "team/4-x/c", "other"] {
        put(&store, name, 1, None).await;
    }
    assert_eq!(names(&store, Some("team/4"), None, 10).await, ["team/4", "team/4/a"]);
}

/// Scenario: store: A long list is read in parts
pub async fn lists_in_pages(store: impl Store) {
    for name in ["c", "a", "e", "b", "d"] {
        put(&store, name, 1, None).await;
    }
    assert_eq!(names(&store, None, None, 2).await, ["a", "b"]);
    assert_eq!(names(&store, None, Some("b"), 2).await, ["c", "d"]);
    assert_eq!(names(&store, None, Some("d"), 2).await, ["e"]);
}

/// Scenario: store: Many writers try at once
pub async fn lets_one_of_many_writers_win(store: impl Store) {
    let store = &store;
    let won = std::thread::scope(|scope| {
        let attempts: Vec<_> = (0..16)
            .map(|writer| {
                scope.spawn(move || {
                    pollster::block_on(store.commit(vec![write("claim", writer)], vec![saw("claim", None)]))
                })
            })
            .collect();
        attempts.into_iter().map(|a| a.join().unwrap()).filter(Result::is_ok).count()
    });
    assert_eq!(won, 1);
}
