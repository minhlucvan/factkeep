#![allow(dead_code, reason = "each test file uses a part of this")]
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};

use factkeep_app::{Facts, Fields, Finding, Moved, Reason, Search, Seen, View, Written};
use factkeep_contract::{
    At, Author, Clock, Committed, Expected, Fact, Key, Kind, Page, Record, Status, Store, StoreError,
    Timestamp, Version, Write,
};
use factkeep_store_memory::MemoryStore;
pub use pollster::block_on;
use serde_json::Value;

/// A store in memory with a clock that the test moves.
pub struct World {
    pub facts: Facts<Arc<MemoryStore>>,
    store: Arc<MemoryStore>,
    time: Arc<AtomicI64>,
}

impl World {
    pub fn new() -> Self {
        let (time, clock) = clock();
        let store = Arc::new(MemoryStore::new(Arc::clone(&clock)));
        Self { facts: Facts::new(Arc::clone(&store), clock), store, time }
    }

    /// Moves the clock to noon of a day in 2026, such as `03-01`.
    pub fn on(&self, day: &str) -> &Self {
        self.time.store(noon(day).as_millis(), Ordering::SeqCst);
        self
    }

    pub fn add(&self, name: &str, fields: Value) -> Written {
        block_on(self.facts.add(key(name), given(fields), false)).unwrap()
    }

    pub fn set(&self, name: &str, saw: u64, fields: Value) -> Written {
        block_on(self.facts.set(key(name), Version(saw), given(fields), false)).unwrap()
    }

    /// Writes a fact past the app, as the team does with its tasks.
    pub fn put(&self, name: &str, fact: Fact) {
        let expected = vec![Expected { key: key(name), version: None }];
        let write = Write::new(key(name), fact);
        block_on(self.store.commit(vec![write], expected, Author::default())).unwrap();
    }

    /// Writes facts in one commit past the app, as this person. Each has the version it had before.
    pub fn put_by(&self, person: &str, all: Vec<(&str, Option<u64>, Fact)>) {
        let expected =
            all.iter().map(|(name, saw, _)| Expected { key: key(name), version: saw.map(Version) });
        let expected = expected.collect();
        let writes = all.into_iter().map(|(name, _, fact)| Write::new(key(name), fact)).collect();
        let by = Author { person: Some(person.into()), ..Author::default() };
        block_on(self.store.commit(writes, expected, by)).unwrap();
    }

    /// Moves one fact, with what belongs to it.
    pub fn go(&self, from: &str, to: &str) -> Moved {
        block_on(self.facts.rename(&key(from), &key(to), false, false)).unwrap()
    }

    /// The same store for this agent.
    pub fn agent(&self, name: &str) -> Facts<Arc<MemoryStore>> {
        let time = Arc::clone(&self.time);
        let clock: Clock = Arc::new(move || Timestamp::from_millis(time.load(Ordering::SeqCst)).unwrap());
        let by = Author { agent: Some(name.into()), ..Author::default() };
        Facts::new(Arc::clone(&self.store), clock).by(by)
    }

    pub fn store(&self) -> &MemoryStore {
        &self.store
    }

    pub fn seen(&self, name: &str) -> Seen {
        get(&self.facts, name).unwrap()
    }

    pub fn as_of(&self, day: &str) -> Facts<Arc<MemoryStore>> {
        self.facts.at(View::AsOf(noon(day))).unwrap()
    }

    pub fn public_by(&self, day: &str) -> Facts<Arc<MemoryStore>> {
        self.facts.at(View::PublicBy(noon(day))).unwrap()
    }

    /// Everything the store holds, to compare before and after.
    pub fn everything(&self) -> Vec<Seen> {
        block_on(self.facts.find(&Search::default(), 1_000)).unwrap().facts
    }
}

pub fn clock() -> (Arc<AtomicI64>, Clock) {
    let time = Arc::new(AtomicI64::new(noon("01-01").as_millis()));
    let read = Arc::clone(&time);
    (time, Arc::new(move || Timestamp::from_millis(read.load(Ordering::SeqCst)).unwrap()))
}

pub fn noon(day: &str) -> Timestamp {
    format!("2026-{day}T12:00:00Z").parse().unwrap()
}

pub fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

pub fn given(fields: Value) -> Fields {
    let batch = serde_json::json!([{"key": "any", "set": fields}]).to_string();
    factkeep_app::Change::batch(&batch, 0).unwrap().remove(0).set
}

pub fn get<S: Store>(facts: &Facts<S>, name: &str) -> Option<Seen> {
    block_on(facts.get(&[key(name)])).unwrap().remove(0)
}

pub fn found<S: Store>(facts: &Facts<S>, search: &Search) -> Vec<String> {
    let found = block_on(facts.find(search, 1_000)).unwrap().facts;
    found.into_iter().map(|seen| seen.record.key.to_string()).collect()
}

pub fn scope(name: &str) -> Search {
    Search { scope: Some(key(name)), ..Search::default() }
}

pub fn words(words: &str) -> Search {
    Search { words: words.into(), ..Search::default() }
}

/// The facts with a source that moved.
pub fn stale(findings: &[Finding]) -> Vec<String> {
    let moved = |finding: &&Finding| finding.reasons.iter().any(|r| matches!(r, Reason::Stale { .. }));
    findings.iter().filter(moved).map(|finding| finding.key.to_string()).collect()
}

/// Another agent, who commits after each of the first reads.
pub struct Restless {
    store: MemoryStore,
    commits: AtomicU64,
    limit: u64,
}

impl Restless {
    pub fn facts(limit: u64) -> Facts<Self> {
        let (_, clock) = clock();
        let store = MemoryStore::new(clock.clone());
        let write = Write::new(key("a"), Fact::new(0, Kind::Observed, Status::Supported));
        block_on(store.commit(
            vec![write],
            vec![Expected { key: key("a"), version: None }],
            Author::default(),
        ))
        .unwrap();
        Facts::new(Self { store, commits: AtomicU64::new(0), limit }, clock)
    }

    /// Changes `a` and `b` in one commit. The first time, that adds `b`.
    async fn disturb(&self) {
        let done = self.commits.fetch_add(1, Ordering::SeqCst);
        if done < self.limit {
            let fact = Fact::new(done + 1, Kind::Observed, Status::Supported);
            let write = |name| Write::new(key(name), fact.clone());
            let expected = vec![
                Expected { key: key("a"), version: Some(Version(done + 1)) },
                Expected { key: key("b"), version: (done > 0).then_some(Version(done)) },
            ];
            self.store.commit(vec![write("a"), write("b")], expected, Author::default()).await.unwrap();
        }
    }
}

impl Store for Restless {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        let answer = self.store.get_many(keys, at).await;
        self.disturb().await;
        answer
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        let answer = self.store.history(keys, at).await;
        self.disturb().await;
        answer
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        let answer = self.store.scan(scope, page, at).await;
        self.disturb().await;
        answer
    }

    async fn commit(
        &self,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        by: Author,
    ) -> Result<Committed, StoreError> {
        self.store.commit(writes, expected, by).await
    }
}
