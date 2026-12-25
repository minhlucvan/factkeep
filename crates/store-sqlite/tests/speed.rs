//! Measures the store. Run it with
//! `cargo test --release -p factkeep-store-sqlite --test speed -- --ignored --nocapture`.

#![allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]

use std::time::{Duration, Instant};

use factkeep_conformance::{TestClock, block_on};
use factkeep_contract::{
    At, Author, CommitId, Expected, Fact, Key, Kind, Page, Status, Store, Version, Write,
};
use factkeep_store_sqlite::SqliteStore;

const FACTS: usize = 100_000;
const VERSIONS: u64 = 5;
const BATCH: usize = 1_000;

fn write(key: &Key, value: u64) -> Write {
    let mut fact = Fact::new(value, Kind::Observed, Status::Supported);
    fact.text = "Two sentences that explain the number. They are about as long as a short note.".into();
    Write { key: key.clone(), fact }
}

fn commit(store: &SqliteStore, keys: &[Key], version: u64) {
    let seen = (version > 1).then(|| Version(version - 1));
    let expected = keys.iter().map(|key| Expected { key: key.clone(), version: seen }).collect();
    block_on(store.commit(keys.iter().map(|key| write(key, version)).collect(), expected, Author::default()))
        .unwrap();
}

/// Prints the middle and the slowest 1% of many runs.
fn measure(name: &str, runs: usize, mut run: impl FnMut(usize)) {
    let mut times: Vec<Duration> = (0..runs)
        .map(|index| {
            let start = Instant::now();
            run(index);
            start.elapsed()
        })
        .collect();
    times.sort();
    println!("{name}: median {:?}, 99% under {:?}", times[runs / 2], times[runs * 99 / 100]);
}

#[test]
#[ignore = "a measurement, not a check"]
fn speed() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("facts.db");
    let store = SqliteStore::open(&path, TestClock::new().clock()).unwrap();
    let keys: Vec<Key> =
        (0..FACTS).map(|n| Key::parse(&format!("team/{:03}/fact-{n:06}", n % 100)).unwrap()).collect();

    let start = Instant::now();
    for version in 1..=VERSIONS {
        keys.chunks(BATCH).for_each(|batch| commit(&store, batch, version));
    }
    println!("load {FACTS} facts x {VERSIONS} versions, {BATCH} a commit: {:?}", start.elapsed());

    let pick = |index: usize| &keys[index * 7_919 % FACTS];
    let read = |index: usize, at| {
        assert!(block_on(store.get_many(std::slice::from_ref(pick(index)), at)).unwrap()[0].is_some());
    };
    measure("read one fact, latest", 10_000, |index| read(index, At::Latest));
    measure("read one fact, as of version 1", 10_000, |index| read(index, At::Commit(CommitId(100))));
    measure("read 1,000 facts at once", 100, |index| {
        let asked: Vec<_> = (0..1_000).map(|n| pick(index * 1_000 + n).clone()).collect();
        block_on(store.get_many(&asked, At::Latest)).unwrap();
    });
    measure("list 100 keys anywhere", 1_000, |index| {
        let page = Page { after: Some(pick(index).clone()), limit: 100 };
        block_on(store.scan(None, page, At::Latest)).unwrap();
    });
    measure("list 100 keys of a scope", 1_000, |index| {
        let scope = Key::parse(&format!("team/{:03}", index % 100)).unwrap();
        let found = block_on(store.scan(Some(&scope), Page { after: None, limit: 100 }, At::Latest)).unwrap();
        assert_eq!(found.len(), 100);
    });
    measure("commit one fact", 200, |index| commit(&store, &[pick(index).clone()], VERSIONS + 1));
    drop(store);
    println!("file: {} MB", std::fs::metadata(&path).unwrap().len() / 1_000_000);
}
