//! What a save costs where there are mandates. The numbers come with
//! `cargo test --release -p factkeep-team --test costs -- --ignored --nocapture`.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use common::{World, agent, block_on, key};
use factkeep_contract::{
    Act, At, Changed, Commit, CommitId, Committed, Expected, Fact, Key, Kind, Page, Record, Status, Store,
    StoreError, Write,
};
use factkeep_store_memory::MemoryStore;
use factkeep_team::Team;
use serde_json::json;

/// A store that counts how often it is asked.
struct Counted {
    store: MemoryStore,
    asked: AtomicUsize,
}

impl Counted {
    fn one(&self) -> &MemoryStore {
        self.asked.fetch_add(1, Ordering::SeqCst);
        &self.store
    }
}

impl Store for Counted {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.one().get_many(keys, at).await
    }
    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.one().history(keys, at).await
    }
    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.one().scan(scope, page, at).await
    }
    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        self.one().apply(commit).await
    }
    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        self.one().changed(after, limit).await
    }
}

fn world() -> World<Counted> {
    common::over(|clock| Counted { store: MemoryStore::new(clock), asked: AtomicUsize::new(0) })
}

/// So many mandates that a person gave, all for the same place.
fn give(world: &World<Counted>, count: usize, place: &str) {
    for n in 0..count {
        let terms = json!({"covers": {"scope": place, "from": ["agents"]}, "until": "2026-06-30",
            "per_day": 10_000, "sample": 0});
        let at = format!("mandates/m{n}");
        write(world, &at, common::mandate(&terms));
        world.judge(&at, 1, Act::Approve);
    }
}

fn write(world: &World<Counted>, name: &str, value: serde_json::Value) {
    let fact = Fact::new(value, Kind::Asserted, Status::Proposed);
    let expected = vec![Expected { key: key(name), version: None }];
    block_on(world.team.write(&agent("writer"), vec![Write::new(key(name), fact)], expected)).unwrap();
}

#[test]
#[ignore = "a measurement, not a check"]
fn a_thousand_saves() {
    const SAVES: usize = 1_000;
    for (count, place) in [(0, "shop"), (1, "shop"), (100, "shop"), (100, "money")] {
        let world = world();
        give(&world, count, place);
        write(&world, "shop/tea/first", json!(4));
        let (asked, start) = (world.store.asked.load(Ordering::SeqCst), Instant::now());
        for n in 0..SAVES {
            write(&world, &format!("shop/tea/{n}"), json!(4));
        }
        let (time, asked) = (start.elapsed(), world.store.asked.load(Ordering::SeqCst) - asked);
        println!(
            "{count} mandates for `{place}`: {SAVES} saves below `shop` in {time:?}, {} calls of the store each",
            asked as f64 / SAVES as f64
        );
    }
}

/// Scenario: mandates: A save does not read the files
#[test]
fn a_save_does_not_read_the_files() {
    let costs = |count: usize| {
        let mut world = world();
        let read = Arc::new(AtomicUsize::new(0));
        let counts = Arc::clone(&read);
        let team = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
        world.team = team.with_reader(move |sha256| {
            counts.fetch_add(1, Ordering::SeqCst);
            common::kept(sha256)
        });
        give(&world, count, "shop");
        write(&world, "shop/tea/first", json!(4));
        let before = (read.load(Ordering::SeqCst), world.store.asked.load(Ordering::SeqCst));
        assert!(before.0 >= count, "each was read once: {}", before.0);
        (0..100).for_each(|n| write(&world, &format!("shop/tea/{n}"), json!(4)));
        assert_eq!(read.load(Ordering::SeqCst), before.0, "no file was read");
        world.store.asked.load(Ordering::SeqCst) - before.1
    };
    assert_eq!(costs(100), costs(1), "100 mandates cost as many calls as one");
}
