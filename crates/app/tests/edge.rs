//! A copy of one scope of a ledger in another store, here a vault: what it holds, and when it stops.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};

use common::{block_on, get, given, key, scope};
use factkeep_app::{AnyStore, Copied, Error, Facts, Hand, NotPushed, Origin, Search, Seen, View, copy, look};
use factkeep_contract::{
    Act, At, Author, Changed, Clock, Commit, CommitId, Committed, Dependency, Edge, Expected, Fact, FactId,
    Key, Kind, MAX_PART, Page, Recipe, Record, Review, Status, Store, StoreError, Timestamp, Version, Write,
};
use factkeep_store_memory::MemoryStore;
use factkeep_store_sqlite::SqliteStore;
use factkeep_store_vault::VaultStore;
use serde_json::json;

const START: i64 = 1_767_225_600_000;

fn moment(millis: i64) -> Timestamp {
    Timestamp::from_millis(millis).unwrap()
}

/// The ledger, written by hand at the millisecond that a test says.
struct Ledger {
    store: Arc<MemoryStore>,
    time: Arc<AtomicI64>,
    /// How many commits someone makes while it is read. Each changes `shop/busy` and `shop/calm`.
    disturbed: AtomicU64,
}

impl Ledger {
    fn new() -> Self {
        let time = Arc::new(AtomicI64::new(START));
        let read = Arc::clone(&time);
        let clock: Clock = Arc::new(move || moment(read.load(Ordering::SeqCst)));
        Self { store: Arc::new(MemoryStore::new(clock)), time, disturbed: AtomicU64::new(0) }
    }

    fn clock(&self) -> Clock {
        let read = Arc::clone(&self.time);
        Arc::new(move || moment(read.load(Ordering::SeqCst)))
    }

    /// Writes these facts in one commit, so many milliseconds after the last one.
    fn write(&self, later: i64, by: &str, facts: Vec<(&str, Fact)>) -> Committed {
        self.time.fetch_add(later, Ordering::SeqCst);
        block_on(self.put(by, facts))
    }

    async fn put(&self, by: &str, facts: Vec<(&str, Fact)>) -> Committed {
        let keys: Vec<Key> = facts.iter().map(|(name, _)| key(name)).collect();
        let now = self.store.get_many(&keys, At::Latest).await.unwrap();
        let saw = |(key, now): (Key, Option<Record>)| Expected { key, version: now.map(|now| now.version) };
        let expected = keys.into_iter().zip(now).map(saw).collect();
        let writes = facts.into_iter().map(|(name, fact)| Write::new(key(name), fact)).collect();
        let by =
            Author { agent: Some(format!("agents/{by}")), session: Some("run".into()), ..Author::default() };
        self.store.commit(writes, expected, by).await.unwrap()
    }

    async fn disturb(&self) {
        let left = self.disturbed.load(Ordering::SeqCst);
        if left > 0 {
            self.disturbed.store(left - 1, Ordering::SeqCst);
            self.put("busy", vec![("shop/busy", fact(left)), ("shop/calm", fact(left))]).await;
        }
    }
}

impl Store for Ledger {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.store.get_many(keys, at).await
    }
    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.disturb().await;
        self.store.history(keys, at).await
    }
    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.store.scan(scope, page, at).await
    }
    async fn apply(&self, _: Commit) -> Result<Committed, StoreError> {
        panic!("a copy wrote to the ledger");
    }
    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        // Small parts, so that a fact can change between two of them.
        let answer = self.store.changed(after, limit.min(2)).await;
        self.disturb().await;
        answer
    }
}

fn fact(value: impl Into<serde_json::Value>) -> Fact {
    Fact::new(value, Kind::Asserted, Status::Supported)
}

fn resting(value: i64, on: &[(&str, u64)]) -> Fact {
    let rests_on = on.iter().map(|(name, version)| Dependency::new(key(name), Version(*version)));
    Fact { kind: Kind::Derived, rests_on: rests_on.collect(), ..fact(value) }
}

fn review(act: Act, of: &str, version: u64) -> Fact {
    let review = Review { act, at: None, by: "people/ana".into(), seal: None };
    let rests_on = vec![Dependency::new(key(of), Version(version))];
    Fact { rests_on, text: format!("About version {version}."), ..fact(review.to_value()) }
}

/// A folder with a Git branch for the edge alone.
struct Place {
    _temp: tempfile::TempDir,
    root: PathBuf,
}

impl Place {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let place = Self { root: temp.path().join("shop-facts"), _temp: temp };
        std::fs::create_dir(&place.root).unwrap();
        place.git(&["init", "-q", "-b", "shop-facts"]);
        for (name, value) in
            [("user.name", "Mai"), ("user.email", "mai@example.com"), ("core.hooksPath", ".git/hooks")]
        {
            place.git(&["config", name, value]);
        }
        place
    }

    fn git(&self, args: &[&str]) -> String {
        git(&self.root, args)
    }

    fn open(&self) -> (AnyStore, Hand) {
        let hand = Hand::new(moment(START));
        (AnyStore::Vault(VaultStore::open(&self.root, hand.clock()).unwrap()), hand)
    }

    fn copy(&self, ledger: &Ledger) -> Result<Copied, Error> {
        self.copy_of(ledger, &origin())
    }

    fn copy_of(&self, ledger: &impl Store, origin: &Origin) -> Result<Copied, Error> {
        let (edge, hand) = self.open();
        let ahead = block_on(look(ledger, &edge, origin))?;
        block_on(copy(&edge, &hand, ahead, &mut |_| {}))
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.root.join(name), text).unwrap();
    }

    fn commits(&self) -> usize {
        self.git(&["rev-list", "--count", "--all"]).trim().parse().unwrap()
    }
}

fn git(folder: &Path, args: &[&str]) -> String {
    let output = Command::new("git").arg("-C").arg(folder).args(args).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

fn origin() -> Origin {
    Origin { ledger: "https://facts.example.com".into(), workspace: "acme".into(), scope: key("shop") }
}

/// A scope that changed several times within seconds, and others beside it.
fn shop() -> Ledger {
    let ledger = Ledger::new();
    ledger.write(0, "writer", vec![("shop/spend", fact(1)), ("power/price", fact(30))]);
    ledger.write(250, "writer", vec![("shop/spend", fact(2))]);
    ledger.write(
        500,
        "reader",
        vec![("shopping", fact("another scope")), ("sys/reviews/shopping/c1", fact(1))],
    );
    ledger.write(
        500,
        "writer",
        vec![("shop/pace", resting(5, &[("shop/spend", 2)])), ("shop", fact("a shop"))],
    );
    let mut public = fact(json!({"a": [1, null]}));
    public.public_at = Some(moment(START - 86_400_000));
    public.text = "# Head\n\n- one [[link]]\n".into();
    ledger.write(60_100, "Ánh", vec![("shop/spend", public), ("shop/deep/er", fact("ü"))]);
    ledger.write(0, "writer", vec![("shop/pace", resting(6, &[("shop/spend", 3)]))]);
    ledger.write(900, "writer", vec![("power/price", fact(31))]);
    ledger
}

/// Every version below the scope, with all that a copy must keep but the numbers of commits.
fn versions(store: &impl Store) -> Vec<Record> {
    let page = || Page::first(10_000);
    let mut keys = Vec::new();
    for name in ["shop", "sys/reviews/shop"] {
        keys.extend(block_on(store.scan(Some(&key(name)), page(), At::Latest)).unwrap());
    }
    let all = block_on(store.history(&keys, At::Latest)).unwrap().into_iter().flatten();
    // A copy is a store of its own, with its own commits. An id is made from the commit, so it differs too.
    all.map(|record| Record { id: None, commit: CommitId(0), ..record }).collect()
}

fn whole(date: Timestamp) -> Timestamp {
    moment((date.as_millis() + 999).div_euclid(1_000) * 1_000)
}

/// The edge has every version once, with its own whole second.
fn assert_same(ledger: &Ledger, place: &Place) {
    let wanted = versions(&ledger.store);
    let wanted: Vec<Record> = wanted
        .into_iter()
        .map(|record| Record { recorded_at: whole(record.recorded_at), ..record })
        .collect();
    assert_eq!(versions(&place.open().0), wanted);
    assert_eq!(place.git(&["status", "--porcelain", "--untracked-files=all"]), "");
}

fn progress(place: &Place) -> Edge {
    let found = block_on(place.open().0.get_many(&[Edge::key()], At::Latest)).unwrap().remove(0).unwrap();
    Edge::read(&found.fact).unwrap().unwrap()
}

fn seen(facts: Vec<Seen>) -> Vec<(Key, Version, Fact, Vec<factkeep_app::Reason>)> {
    facts
        .into_iter()
        .map(|seen| (seen.record.key, seen.record.version, seen.record.fact, seen.reasons))
        .collect()
}

/// Moves these pages in one commit, and writes what stands beside them.
fn go(ledger: &Ledger, later: i64, by: &str, moves: &[(&str, &str)], facts: Vec<(&str, Fact)>) {
    ledger.time.fetch_add(later, Ordering::SeqCst);
    let (mut writes, mut expected) = (Vec::new(), Vec::new());
    for (from, to) in moves {
        let now = block_on(ledger.store.get_many(&[key(from)], At::Latest)).unwrap().remove(0).unwrap();
        // A page can change in the commit that moves it.
        let fact = facts.iter().find(|(name, _)| name == to).map_or(now.fact, |(_, fact)| fact.clone());
        writes.push(Write::new(key(to), fact).moved_from(key(from)));
        expected.push(Expected { key: key(from), version: Some(now.version) });
        expected.push(Expected { key: key(to), version: None });
    }
    let by = Author { agent: Some(format!("agents/{by}")), session: Some("run".into()), ..Author::default() };
    block_on(ledger.store.commit(writes, expected, by)).unwrap();
}

/// New versions that say how they were made.
fn by_recipe(ledger: &Ledger, later: i64, facts: &[(&str, Fact)]) {
    ledger.time.fetch_add(later, Ordering::SeqCst);
    let (mut writes, mut expected) = (Vec::new(), Vec::new());
    for (name, fact) in facts {
        let now = block_on(ledger.store.get_many(&[key(name)], At::Latest)).unwrap().remove(0).unwrap();
        writes.push(Write::new(key(name), fact.clone()).made(Recipe::Formula { words: "last + 1".into() }));
        expected.push(Expected { key: key(name), version: Some(now.version) });
    }
    let by = Author { agent: Some("agents/writer".into()), session: Some("run".into()), ..Author::default() };
    block_on(ledger.store.commit(writes, expected, by)).unwrap();
}

/// A new page at an address that another one left.
fn anew(ledger: &Ledger, name: &str, fact: Fact) {
    let expected = vec![Expected { key: key(name), version: None }];
    let by = Author { agent: Some("agents/writer".into()), ..Author::default() };
    block_on(ledger.store.commit(vec![Write::new(key(name), fact).anew()], expected, by)).unwrap();
}

/// Moves of every kind, some of them within one second.
fn moves() -> Vec<fn(&Ledger)> {
    vec![
        |ledger| {
            let yes = review(Act::Approve, "shop/spend", 3);
            ledger.write(700, "ana", vec![("sys/reviews/shop/spend/decision", yes)]);
            let yes = review(Act::Approve, "power/price", 2);
            ledger.write(100, "ana", vec![("sys/reviews/power/price/decision", yes)]);
            by_recipe(ledger, 300, &[("shop/spend", fact(4)), ("power/price", fact(32))]);
        },
        // Within the scope, with its decision. A new page takes the address.
        |ledger| {
            let with = [
                ("shop/spend", "shop/costs"),
                ("sys/reviews/shop/spend/decision", "sys/reviews/shop/costs/decision"),
            ];
            go(ledger, 400, "mover", &with, vec![]);
        },
        |ledger| anew(ledger, "shop/spend", fact("another page")),
        // Out of it, and changed there.
        |ledger| {
            let with = [
                ("shop/costs", "power/secret-plan"),
                ("sys/reviews/shop/costs/decision", "sys/reviews/power/secret-plan/decision"),
            ];
            go(ledger, 2_300, "mover", &with, vec![("power/secret-plan", fact("nobody at the edge knows"))]);
        },
        |ledger| {
            ledger.write(10, "writer", vec![("power/secret-plan", fact(7))]);
        },
        // Into it.
        |ledger| {
            let with = [
                ("power/price", "shop/price"),
                ("sys/reviews/power/price/decision", "sys/reviews/shop/price/decision"),
            ];
            go(ledger, 1_500, "mover", &with, vec![]);
        },
        |ledger| {
            ledger.write(
                0,
                "writer",
                vec![("shop/bill", resting(3, &[("power/price", 3), ("shop/price", 3)]))],
            );
        },
        // And back, by way of a third address.
        |ledger| go(ledger, 5_000, "mover", &[("power/secret-plan", "power/later")], vec![]),
        |ledger| {
            let with = [
                ("power/later", "shop/back"),
                ("sys/reviews/power/secret-plan/decision", "sys/reviews/shop/back/decision"),
            ];
            go(ledger, 100, "mover", &with, vec![("shop/back", fact(8))]);
        },
        |ledger| go(ledger, 100, "mover", &[("shop/pace", "power/pace")], vec![]),
    ]
}

fn open_database(file: &Path) -> AnyStore {
    AnyStore::Sqlite(SqliteStore::open(file, Hand::new(moment(START)).clock()).unwrap())
}

/// The edge must show the scope as the ledger has it, at each whole second of all this time.
fn assert_same_views(ledger: &Ledger, edge: impl Fn() -> AnyStore) {
    let end = ledger.time.load(Ordering::SeqCst) + 2_000;
    for millis in (START + 58_000..end).step_by(1_000) {
        assert_same_view(ledger, edge(), millis);
    }
}

fn assert_same_view(ledger: &Ledger, edge: AnyStore, millis: i64) {
    // What a page rests on may be elsewhere now, and then the edge does not know what became of it.
    let plain = |facts: Vec<Seen>| -> Vec<_> {
        seen(facts).into_iter().map(|(key, version, fact, _)| (key, version, fact)).collect()
    };
    let view = View::AsOf(moment(millis));
    let here = Facts::new(Arc::clone(&ledger.store), ledger.clock()).at(view).unwrap();
    let there = Facts::new(edge, ledger.clock()).at(view).unwrap();
    let here = plain(block_on(here.find(&scope("shop"), 100)).unwrap().facts);
    assert_eq!(plain(block_on(there.find(&scope("shop"), 100)).unwrap().facts), here, "{millis}");
}

/// Every fact of a store with all its versions and the addresses that it left, but not the numbers of commits.
fn whole_store(store: &impl Store) -> Vec<Vec<Record>> {
    let keys = block_on(store.scan(None, Page::first(10_000), At::Latest)).unwrap();
    let mut all = block_on(store.history(&keys, At::Latest)).unwrap();
    for record in all.iter_mut().flatten() {
        record.id = None;
        record.before.clear();
        for address in &mut record.addresses {
            address.commit = CommitId(0);
        }
    }
    all
}

/// A copy has commits of its own and so ids of its own, worked out in the one way that every store has.
fn assert_ids(store: &impl Store) {
    let keys = block_on(store.scan(None, Page::first(10_000), At::Latest)).unwrap();
    let all = block_on(store.history(&keys, At::Latest)).unwrap();
    assert!(all.len() > 3, "{keys:?}");
    for versions in all {
        let first = &versions[0];
        let id = FactId::begun(first.commit, first.recorded_at, &first.key);
        assert!(versions.iter().all(|record| record.id.as_ref() == Some(&id)), "{versions:?}");
        let found = block_on(store.get_many(&[id.address()], At::Latest)).unwrap().remove(0).unwrap();
        assert_eq!(found.now(), versions[versions.len() - 1].now(), "{id}");
    }
}

/// Scenario: edge-stores: A page moves within the scope
/// Scenario: edge-stores: A page leaves and comes back
/// Scenario: edge-stores: An edge is begun after the moves
/// Scenario: identity: A copy works its ids out
#[test]
fn a_copy_takes_every_move_along() {
    let (ledger, place, folder) = (shop(), Place::new(), tempfile::tempdir().unwrap());
    let into = |name: &str| {
        let hand = Hand::new(moment(START));
        let store = SqliteStore::open(&folder.path().join(name), hand.clock()).unwrap();
        let copied = block_on(look(&ledger, &store, &origin()))
            .and_then(|ahead| block_on(copy(&store, &hand, ahead, &mut |_| {})));
        assert_ids(&store);
        (copied.unwrap_or_else(|error| panic!("{name}: {error}")).commits, whole_store(&store))
    };
    into("edge.db");
    place.copy(&ledger).unwrap();
    for (step, change) in moves().into_iter().enumerate() {
        change(&ledger);
        let (_, copied) = into("edge.db");
        assert_eq!(copied, into(&format!("new-{step}.db")).1, "step {step}");
        assert_eq!(into("edge.db").0, 0, "step {step}");
        place.copy(&ledger).unwrap_or_else(|error| panic!("step {step}: {error}"));
    }
    let fresh = Place::new();
    fresh.copy(&ledger).unwrap();
    assert_ids(&place.open().0);
    assert_ids(&*ledger.store);
    assert_eq!(whole_store(&place.open().0), whole_store(&fresh.open().0));
    assert_eq!(place.commits(), fresh.commits());
    assert_eq!(place.git(&["status", "--porcelain", "--untracked-files=all"]), "");
    assert_same_views(&ledger, || place.open().0);
    // A database keeps the very date.
    for millis in (START + 61_000..ledger.time.load(Ordering::SeqCst)).step_by(50) {
        assert_same_view(&ledger, open_database(&folder.path().join("edge.db")), millis);
    }

    // The page that went away and came back has each version once.
    let of = |store: &dyn Fn(&[Key]) -> Vec<Vec<Record>>, name: &str| -> Vec<_> {
        let all = store(&[key(name)]).remove(0);
        all.into_iter().map(|one| (one.version, one.fact, one.by, one.made)).collect()
    };
    let there = |keys: &[Key]| block_on(ledger.store.history(keys, At::Latest)).unwrap();
    let here = |keys: &[Key]| block_on(place.open().0.history(keys, At::Latest)).unwrap();
    for name in ["shop/back", "shop/price", "shop/spend", "power/price", "sys/reviews/shop/back/decision"] {
        assert_eq!(of(&here, name), of(&there, name), "{name}");
    }
    assert!(there(&[key("shop/back")])[0].iter().any(|one| one.made.is_some()));
    let edge = Facts::new(place.open().0, ledger.clock());
    let bill = get(&edge, "shop/bill").unwrap();
    assert_eq!((bill.not_here, bill.reasons), (vec![], vec![]));
}

/// Scenario: edge-stores: A page leaves the scope
#[test]
fn a_page_that_left_is_gone_and_nobody_learns_where_it_went() {
    let (ledger, place) = (shop(), Place::new());
    place.copy(&ledger).unwrap();
    for change in moves().into_iter().take(5) {
        change(&ledger);
        place.copy(&ledger).unwrap();
    }
    let edge = Facts::new(place.open().0, ledger.clock());
    assert_eq!(get(&edge, "shop/costs"), None);
    let all = block_on(edge.find(&Search::default(), 100)).unwrap().facts;
    let all: Vec<&str> = all.iter().map(|seen| seen.record.key.as_str()).collect();
    assert_eq!(all, ["shop", "shop/deep/er", "shop/pace", "shop/spend"]);
    // It rests on the page that left, and not on the one that took its first address.
    let pace = get(&edge, "shop/pace").unwrap();
    let source = Dependency::new(key("shop/spend"), Version(3));
    assert_eq!(pace.not_here, [source]);
    let explained = block_on(edge.explain(&key("shop/pace"))).unwrap().rests_on;
    assert!(
        explained[0].not_here && explained[0].current.is_none() && explained[0].fact.is_none(),
        "{explained:?}"
    );
    let before = Facts::new(place.open().0, ledger.clock());
    let before = before.at(View::AsOf(whole(moment(START + 65_000)))).unwrap();
    assert_eq!(get(&before, "shop/costs").unwrap().record.version, Version(4));

    let everything = place.git(&["log", "--all", "--format=%B%an%ae", "-p"]);
    for word in ["secret", "nobody at the edge"] {
        assert!(!everything.contains(word), "{word} is in the edge");
    }
    // It names nothing that it does not have, so it can be told from a page that nobody ever wrote.
    assert!(place.git(&["ls-files"]).contains("moved-out/"));
}

/// Scenario: edge-stores: A page comes into the scope
#[test]
fn a_page_that_comes_in_brings_its_versions() {
    let (ledger, place) = (shop(), Place::new());
    place.copy(&ledger).unwrap();
    moves()[0](&ledger);
    moves()[5](&ledger);
    let moved_at = moment(ledger.time.load(Ordering::SeqCst));
    place.copy(&ledger).unwrap();
    let store = place.open().0;
    let all = block_on(store.history(&[key("shop/price")], At::Latest)).unwrap().remove(0);
    let told: Vec<_> = all.iter().map(|one| (one.key.as_str(), one.version.0, one.recorded_at)).collect();
    let date = whole(moved_at);
    assert_eq!(told, [("power/price", 1, date), ("power/price", 2, date), ("power/price", 3, date)]);
    let there = block_on(ledger.store.history(&[key("shop/price")], At::Latest)).unwrap().remove(0);
    assert!(all.iter().zip(&there).all(|(here, there)| (&here.by, &here.fact) == (&there.by, &there.fact)));
    let decision = block_on(store.get_many(&[key("sys/reviews/shop/price/decision")], At::Latest)).unwrap();
    assert_eq!(decision[0].as_ref().unwrap().fact, review(Act::Approve, "power/price", 2));
    // The version of the yes is shown as approved, once it is the newest at the ledger too.
    let edge = Facts::new(store, ledger.clock());
    let before = edge.at(View::AsOf(moment(date.as_millis() - 1_000))).unwrap();
    assert_eq!(get(&before, "shop/price"), None);
    assert_eq!(get(&before, "power/price"), None);
}

/// Scenario: edge-stores: The copy stops while a page comes in
#[test]
fn a_copy_can_stop_between_any_two_commits() {
    let ledger = shop();
    for change in moves() {
        change(&ledger);
    }
    let whole = Place::new();
    whole.copy(&ledger).unwrap();
    let place = Place::new();
    let total = whole.commits();
    for made in 1..=total {
        // Someone kills it as soon as one commit is there.
        let (edge, hand) = place.open();
        let ahead =
            block_on(look(&ledger, &edge, &origin())).unwrap_or_else(|error| panic!("{made}: {error}"));
        assert_eq!(ahead.commits(), total + 1 - made);
        let stop = std::panic::AssertUnwindSafe(|| {
            block_on(copy(&edge, &hand, ahead, &mut |_| std::panic::resume_unwind(Box::new("stop"))))
        });
        assert!(std::panic::catch_unwind(stop).is_err());
        assert_eq!(place.commits(), made);
    }
    assert_eq!(place.copy(&ledger).unwrap().commits, 0);
    assert_eq!(whole_store(&place.open().0), whole_store(&whole.open().0));
    assert_eq!(progress(&place), progress(&whole));
}

/// Scenario: edge-stores: A number does not fit
#[test]
fn a_page_with_a_number_that_does_not_fit_is_refused_before_anything_is_written() {
    let (ledger, place) = (shop(), Place::new());
    place.copy(&ledger).unwrap();
    let was = place.commits();
    go(&ledger, 100, "mover", &[("power/price", "power/old")], vec![]);
    anew(&ledger, "power/price", fact(40));
    go(&ledger, 100, "mover", &[("power/price", "shop/price")], vec![]);
    let refused = place.copy(&ledger).unwrap_err().to_string();
    for part in ["shop/price", "nothing was copied", "version 3", "a scope that holds"] {
        assert!(refused.contains(part), "{part}: {refused}");
    }
    assert_eq!(place.commits(), was);
}

/// Scenario: edge-stores: An edge is begun after the moves
#[test]
fn a_new_edge_says_how_many_pages_left() {
    let ledger = shop();
    for change in moves().into_iter().take(5) {
        change(&ledger);
    }
    let place = Place::new();
    let ahead = block_on(look(&ledger, &place.open().0, &origin())).unwrap();
    // `shop`, `shop/deep/er`, `shop/pace`, the new `shop/spend`, and the old one that is elsewhere.
    assert_eq!((ahead.facts, ahead.left), (5, 1));
}

/// Scenario: edge-stores: A scope is copied to Git
#[test]
fn a_scope_is_copied_with_its_history() {
    let (ledger, place) = (shop(), Place::new());
    let copied = place.copy(&ledger).unwrap();
    assert_eq!(copied.commits, 5);
    assert_same(&ledger, &place);
    // Nothing else came along.
    let all = block_on(place.open().0.scan(None, Page::first(100), At::Latest)).unwrap();
    let all: Vec<&str> = all.iter().map(Key::as_str).collect();
    assert_eq!(all, ["shop", "shop/deep/er", "shop/pace", "shop/spend", "sys/edge"]);
    let reached = copied.edge.unwrap();
    assert_eq!(reached, progress(&place));
    assert_eq!((reached.commit, reached.recorded_at), (CommitId(6), moment(START + 61_350)));

    let clock = ledger.clock();
    for millis in (START - 1_000..START + 65_000).step_by(1_000) {
        for view in [View::AsOf(moment(millis)), View::PublicBy(moment(millis))] {
            let here = Facts::new(Arc::clone(&ledger.store), clock.clone()).at(view).unwrap();
            let there = Facts::new(place.open().0, clock.clone()).at(view).unwrap();
            let here = seen(block_on(here.find(&scope("shop"), 100)).unwrap().facts);
            let there = seen(block_on(there.find(&scope("shop"), 100)).unwrap().facts);
            assert_eq!(there, here, "{view:?}");
        }
    }
    // A second copy has nothing to do and writes nothing.
    let commits = place.commits();
    assert_eq!(place.copy(&ledger).unwrap().commits, 0);
    assert_eq!(place.commits(), commits);
}

/// Scenario: edge-stores: The same scope goes to a database
#[test]
fn a_database_and_git_give_the_same_answers() {
    let (ledger, place) = (shop(), Place::new());
    place.copy(&ledger).unwrap();
    let folder = tempfile::tempdir().unwrap();
    let hand = Hand::new(moment(START));
    let file = folder.path().join("shop.db");
    let database = || SqliteStore::open(&file, hand.clock()).unwrap();
    let ahead = block_on(look(&ledger, &database(), &origin())).unwrap();
    let copied = block_on(copy(&database(), &hand, ahead, &mut |_| {})).unwrap();
    assert_eq!((copied.commits, copied.edge), (5, Some(progress(&place))));
    // Here every date is the very one of the server.
    assert_eq!(versions(&database()), versions(&ledger.store));

    let clock = ledger.clock();
    let answers = |store: AnyStore, view: View| {
        let facts = Facts::new(store, clock.clone()).at(view).unwrap();
        seen(block_on(facts.find(&scope("shop"), 100)).unwrap().facts)
    };
    for millis in (START - 1_000..START + 65_000).step_by(250) {
        for view in [View::AsOf(moment(millis)), View::PublicBy(moment(millis))] {
            let here = Facts::new(Arc::clone(&ledger.store), clock.clone()).at(view).unwrap();
            let here = seen(block_on(here.find(&scope("shop"), 100)).unwrap().facts);
            assert_eq!(answers(AnyStore::Sqlite(database()), view), here, "{view:?}");
            if millis % 1_000 == 0 {
                assert_eq!(answers(place.open().0, view), here, "{view:?}");
            }
        }
    }
}

/// Scenario: edge-stores: Git keeps only whole seconds
#[test]
fn a_date_is_never_too_early() {
    let (ledger, place) = (Ledger::new(), Place::new());
    ledger.write(500, "writer", vec![("shop/spend", fact(1))]);
    place.copy(&ledger).unwrap();
    let edge = place.open().0;
    let at = |millis: i64| {
        block_on(edge.get_many(&[key("shop/spend")], At::Time(moment(START + millis)))).unwrap()
    };
    assert_eq!(at(999)[0], None);
    assert_eq!(at(1_000)[0].as_ref().unwrap().recorded_at, moment(START + 1_000));
    assert_eq!(progress(&place).recorded_at, moment(START + 500));
}

/// Scenario: edge-stores: A version was approved
#[test]
fn decisions_come_along() {
    let (ledger, place) = (Ledger::new(), Place::new());
    let proposed = |value: &str| Fact { status: Status::Proposed, ..fact(value) };
    ledger.write(0, "writer", vec![("shop/page", proposed("one"))]);
    ledger.write(1_000, "writer", vec![("shop/page", proposed("two"))]);
    ledger.write(
        1_000,
        "ana",
        vec![("sys/reviews/shop/page/decision", review(Act::Approve, "shop/page", 2))],
    );
    ledger.write(1_000, "writer", vec![("shop/page", proposed("three"))]);
    place.copy(&ledger).unwrap();
    assert_same(&ledger, &place);
    let edge = Facts::new(place.open().0, ledger.clock());
    let waiting = get(&edge, "shop/page").unwrap();
    assert_eq!((waiting.record.version, waiting.decision), (Version(3), None));
    assert_eq!(waiting.reasons, [factkeep_app::Reason::Proposed]);
    let approved = get(&edge.at(View::AsOf(moment(START + 2_000))).unwrap(), "shop/page").unwrap();
    assert_eq!((approved.record.version, approved.decision.unwrap().act), (Version(2), Act::Approve));
}

/// Scenario: edge-stores: A source lies outside the scope
#[test]
fn a_source_outside_is_named_and_not_blamed() {
    let (ledger, place) = (Ledger::new(), Place::new());
    ledger.write(0, "writer", vec![("power/price", fact(30))]);
    ledger.write(0, "writer", vec![("shop/bill", resting(90, &[("power/price", 1), ("shop/lost", 1)]))]);
    ledger.write(
        0,
        "writer",
        vec![
            ("shop/plan", resting(95, &[("shop/cost", 1)])),
            ("shop/cost", resting(90, &[("power/price", 1)])),
        ],
    );
    place.copy(&ledger).unwrap();
    let edge = Facts::new(place.open().0, ledger.clock());
    let outside = vec![Dependency::new(key("power/price"), Version(1))];
    let bill = get(&edge, "shop/bill").unwrap();
    assert_eq!(bill.not_here, outside);
    // What is missing inside the scope is still a reason.
    assert_eq!(bill.reasons, [factkeep_app::Reason::Stale { sources: vec![key("shop/lost")] }]);
    let cost = get(&edge, "shop/cost").unwrap();
    assert_eq!((cost.not_here, cost.reasons), (outside, vec![]));
    assert_eq!(get(&edge, "shop/plan").unwrap().reasons, []);
    let explained = block_on(edge.explain(&key("shop/cost"))).unwrap();
    assert!(explained.rests_on[0].not_here && explained.rests_on[0].current.is_none());
    let explained = block_on(edge.explain(&key("shop/bill"))).unwrap();
    assert_eq!(explained.rests_on.iter().map(|source| source.not_here).collect::<Vec<_>>(), [true, false]);

    let check = block_on(edge.check(None)).unwrap();
    assert_eq!(check.findings.iter().map(|finding| finding.key.as_str()).collect::<Vec<_>>(), ["shop/bill"]);
    assert_eq!(check.edge, Some(progress(&place)));
    // When a source outside became public is not known here. So a view by public date leaves out what rests on it.
    let view = View::PublicBy(moment(START + 1_000));
    assert_eq!(get(&edge.at(view).unwrap(), "shop/cost"), None);
    assert!(
        get(&Facts::new(Arc::clone(&ledger.store), ledger.clock()).at(view).unwrap(), "shop/cost").is_some()
    );
    // On a ledger, a source that is missing is missing.
    let ledger = Facts::new(Arc::clone(&ledger.store), ledger.clock());
    assert_eq!(get(&ledger, "shop/bill").unwrap().not_here, []);
}

/// Scenario: edge-stores: Agents go on writing
#[test]
fn a_copy_shows_one_moment() {
    let (ledger, place) = (shop(), Place::new());
    ledger.disturbed.store(7, Ordering::SeqCst);
    while ledger.disturbed.load(Ordering::SeqCst) > 0 {
        let copied = place.copy(&ledger).unwrap();
        let (edge, reached) = (place.open().0, copied.edge.unwrap());
        // `busy` and `calm` always change together.
        let both = [key("shop/busy"), key("shop/calm"), key("shop/spend")];
        let here = block_on(ledger.store.get_many(&both, At::Commit(reached.commit))).unwrap();
        let there = block_on(edge.get_many(&both, At::Latest)).unwrap();
        for (here, there) in here.iter().zip(&there) {
            assert_eq!(there.as_ref().map(|one| &one.fact), here.as_ref().map(|one| &one.fact));
        }
    }
    place.copy(&ledger).unwrap();
    assert_same(&ledger, &place);
}

fn refused(result: Result<Copied, Error>, place: &Place, commits: usize, words: &[&str]) -> Error {
    let error = result.unwrap_err();
    let said = error.to_string();
    for word in words {
        assert!(said.contains(word), "{word:?} is not in: {said}");
    }
    assert_eq!(place.commits(), commits, "{said}");
    error
}

/// Scenario: edge-stores: Another ledger
#[test]
fn one_edge_is_a_copy_of_one_ledger() {
    let (ledger, place) = (shop(), Place::new());
    place.copy(&ledger).unwrap();
    ledger.write(1_000, "writer", vec![("shop/spend", fact(9)), ("power/price", fact(9))]);
    for other in [
        Origin { ledger: "https://other.example.com".into(), ..origin() },
        Origin { workspace: "beta".into(), ..origin() },
        Origin { scope: key("power"), ..origin() },
        Origin { scope: key("shop/deep"), ..origin() },
    ] {
        let words = ["`shop`", "acme", "https://facts.example.com", "another place"];
        refused(place.copy_of(&ledger, &other), &place, 5, &words);
    }

    // The same server from an old backup: it goes on with other facts under the same numbers.
    let restored = shop();
    refused(place.copy(&Ledger::new()), &place, 5, &["commit 6", "backup"]);
    restored.write(1_000, "writer", vec![("shop/spend", fact(9))]);
    assert_eq!(place.copy(&restored).unwrap().commits, 1);
    let different = Ledger::new();
    for turn in 0..9 {
        different.write(1, "writer", vec![("shop/pace", fact(turn))]);
    }
    refused(place.copy(&different), &place, 6, &["commit 8", "backup"]);
}

/// A copy that was killed left its files, and something else uses Git when the next one comes. The files are its own, and
/// no foreign commit.
///
/// Scenario: edge-stores: The copy is stopped halfway
#[cfg(unix)]
#[test]
fn a_killed_copy_waits_for_git_and_goes_on() {
    use std::os::unix::fs::PermissionsExt;
    let (ledger, place) = (shop(), Place::new());
    let above = place.root.parent().unwrap();
    // The folder as it is in the middle of the third commit is what a kill leaves.
    let (left, count) = (above.join("left"), above.join("count"));
    let hook = place.root.join(".git/hooks/pre-commit");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    let script = format!(
        "#!/bin/sh\necho x >> '{count}'\n[ $(wc -l < '{count}') -eq 3 ] && cp -R '{root}' '{left}'\nexit 0\n",
        count = count.display(),
        root = place.root.display(),
        left = left.display()
    );
    std::fs::write(&hook, script).unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    place.copy(&ledger).unwrap();
    let all = place.commits();

    let killed = Place { root: left, _temp: tempfile::tempdir().unwrap() };
    std::fs::remove_file(killed.root.join(".git/hooks/pre-commit")).unwrap();
    assert_eq!(killed.commits(), 2);
    let lock = killed.root.join(".git/index.lock");
    std::fs::write(&lock, "").unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(300));
            std::fs::remove_file(&lock).unwrap();
        });
        assert_eq!(killed.copy(&ledger).unwrap().commits, all - 2);
    });
    assert_eq!(killed.commits(), all);
    assert_same(&ledger, &killed);
}

/// Scenario: edge-stores: Someone writes at the edge
#[test]
fn a_foreign_commit_stops_the_copy() {
    type Change = (&'static str, fn(&Place), &'static [&'static str]);
    let edit = |place: &Place| {
        let text = std::fs::read_to_string(place.root.join("shop/pace.md")).unwrap();
        place.write("shop/pace.md", &text.replace("value: 6", "value: 7"));
    };
    let changes: [Change; 5] = [
        ("a value is changed", edit, &["`shop/pace`"]),
        (
            "a note is deleted",
            |place| std::fs::remove_file(place.root.join("shop/spend.md")).unwrap(),
            &["`shop/spend`"],
        ),
        (
            "a note is added",
            |place| place.write("shop/new.md", "---\nstatus: supported\nvalue: 1\n---\n"),
            &["`shop/new`"],
        ),
        ("something else is added", |place| place.write("notes.txt", "x"), &[]),
        (
            "a note cannot be read",
            |place| place.write("shop/pace.md", "---\nstatus: supported\ndue: never\n---\n"),
            &["`shop/pace`"],
        ),
    ];
    for (what, change, facts) in changes {
        let (ledger, place) = (shop(), Place::new());
        place.copy(&ledger).unwrap();
        ledger.write(1_000, "writer", vec![("shop/deep/er", fact("later"))]);
        change(&place);
        if !facts.is_empty() {
            // Before it is committed, it is enough to undo it.
            refused(place.copy(&ledger), &place, 5, &[facts, &["not committed"]].concat());
        }
        place.git(&["add", "--all"]);
        place.git(&["commit", "-qm", what]);
        let hash = place.git(&["rev-parse", "HEAD"]);
        let error = refused(place.copy(&ledger), &place, 6, facts);
        assert!(matches!(&error, Error::Foreign { commit: CommitId(6), .. }), "{what}: {error}");
        let error = error.with_name_from(&place.open().0).to_string();
        for word in [&hash[..12], "git branch", "begin a new edge"] {
            assert!(error.contains(word), "{what}: {word} is not in: {error}");
        }
        assert_eq!(place.git(&["rev-parse", "HEAD"]), hash, "{what}");
    }
}

/// Someone who changes the note about the progress too cannot hide a commit.
///
/// Scenario: edge-stores: Someone writes at the edge
#[test]
fn a_foreign_commit_cannot_hide_behind_the_progress() {
    for also in [false, true] {
        let (ledger, place) = (shop(), Place::new());
        place.copy(&ledger).unwrap();
        let text = std::fs::read_to_string(place.root.join("sys/edge.md")).unwrap();
        place.write("sys/edge.md", &text.replace("\"commit\":6", "\"commit\":7"));
        assert_ne!(std::fs::read_to_string(place.root.join("sys/edge.md")).unwrap(), text);
        if also {
            place.write("shop/spend.md", "---\nstatus: supported\nvalue: 1\nkind: asserted\n---\n");
        }
        place.git(&["commit", "-qam", "by hand"]);
        let error = refused(place.copy(&ledger), &place, 6, &[]);
        assert!(matches!(&error, Error::Foreign { commit: CommitId(6), .. }), "{error}");
    }
    // A commit of a person between two of the copy.
    let (ledger, place) = (shop(), Place::new());
    place.copy(&ledger).unwrap();
    place.write("notes.txt", "x");
    place.git(&["add", "notes.txt"]);
    place.git(&["commit", "-qm", "by hand"]);
    let (edge, hand) = place.open();
    hand.set(moment(START + 90_000));
    let mut fact = fact(progress(&place).to_value());
    fact.text = "A copy that did not look.".into();
    let expected = vec![Expected { key: Edge::key(), version: Some(Version(5)) }];
    let write = Write::new(Edge::key(), fact);
    block_on(edge.commit(vec![write], expected, Author::default())).unwrap();
    let error = refused(place.copy(&ledger), &place, 7, &[]);
    assert!(matches!(&error, Error::Foreign { commit: CommitId(6), .. }), "{error}");
}

/// Scenario: edge-stores: The place already holds something else
#[test]
fn a_place_with_facts_of_its_own_is_refused() {
    let (ledger, place) = (shop(), Place::new());
    place.write("mine.md", "---\nstatus: supported\nvalue: 1\n---\n");
    refused(place.copy(&ledger), &place, 0, &["`mine`", "an empty"]);
    place.git(&["add", "mine.md"]);
    place.git(&["commit", "-qm", "mine"]);
    refused(place.copy(&ledger), &place, 1, &["`mine`"]);

    // Each date would be that of this commit or later, because a store never goes back in time.
    let place = Place::new();
    place.write("README.md", "# Facts of the shop\n");
    place.git(&["add", "README.md"]);
    place.git(&["commit", "-qm", "read me"]);
    refused(place.copy(&ledger), &place, 1, &["already has commits", "an empty"]);
}

#[test]
fn an_empty_scope_is_a_typing_mistake() {
    let place = Place::new();
    for (name, word) in [("shpo", "no fact"), ("sys/reviews", "sys"), ("sys", "sys")] {
        refused(place.copy_of(&shop(), &Origin { scope: key(name), ..origin() }), &place, 0, &[word]);
    }
}

/// A ledger with a key from before there was a limit.
struct Old(Ledger, Key);

impl Old {
    fn named(&self, mut record: Record) -> Record {
        if record.key == key("shop/old") {
            record.key = self.1.clone();
        }
        record
    }
}

impl Store for Old {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.0.get_many(keys, at).await
    }
    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        let keys: Vec<Key> =
            keys.iter().map(|one| if *one == self.1 { key("shop/old") } else { one.clone() }).collect();
        let all = self.0.history(&keys, at).await?;
        Ok(all.into_iter().map(|all| all.into_iter().map(|one| self.named(one)).collect()).collect())
    }
    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.0.scan(scope, page, at).await
    }
    async fn apply(&self, _: Commit) -> Result<Committed, StoreError> {
        panic!("a copy wrote to the ledger");
    }
    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        let changed = self.0.changed(after, limit).await?;
        Ok(Changed { records: changed.records.into_iter().map(|one| self.named(one)).collect(), ..changed })
    }
}

/// Scenario: edge-stores: An old key does not fit
#[test]
fn an_old_key_that_does_not_fit_is_named() {
    let (ledger, place) = (shop(), Place::new());
    ledger.write(1_000, "writer", vec![("shop/old", fact(1))]);
    let long = format!("shop/{}", "a".repeat(MAX_PART + 1));
    let old = Old(ledger, key(&long));
    refused(place.copy_of(&old, &origin()), &place, 0, &[&long, "nothing was copied", "smaller scope"]);
    let inside = Origin { scope: key("shop/deep"), ..origin() };
    assert_eq!(place.copy_of(&old, &inside).unwrap().commits, 1);
}

/// Scenario: edge-stores: The other side has moved
#[test]
fn a_push_only_adds() {
    let (ledger, place) = (shop(), Place::new());
    place.copy(&ledger).unwrap();
    let bare = tempfile::tempdir().unwrap();
    let there = bare.path().to_str().unwrap();
    git(bare.path(), &["init", "-q", "--bare"]);
    let push = || {
        let AnyStore::Vault(vault) = place.open().0 else { unreachable!() };
        vault.push(CommitId(place.git(&["rev-list", "--count", "HEAD"]).trim().parse().unwrap()))
    };
    assert!(push().unwrap_err().problem.contains("git remote add"));
    place.git(&["remote", "add", "origin", there]);
    // Neither another branch nor a tag goes along, whatever the settings say.
    place.git(&["branch", "private"]);
    place.git(&["tag", "-a", "secret", "-m", "secret"]);
    place.git(&["config", "push.followTags", "true"]);
    place.git(&["config", "remote.origin.push", "+refs/*:refs/*"]);
    let pushed = push().unwrap();
    assert_eq!((&*pushed.remote, &*pushed.branch, pushed.changed), ("origin", "shop-facts", true));
    assert_eq!(git(bare.path(), &["for-each-ref", "--format=%(refname)"]), "refs/heads/shop-facts\n");
    let tip = || git(bare.path(), &["rev-parse", "shop-facts"]);
    assert_eq!(tip(), place.git(&["rev-parse", "HEAD"]));
    assert!(!push().unwrap().changed);

    let other = tempfile::tempdir().unwrap();
    git(other.path(), &["clone", "-q", "-b", "shop-facts", there, "."]);
    git(
        other.path(),
        &[
            "-c",
            "user.name=Bo",
            "-c",
            "user.email=bo@example.com",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "mine",
        ],
    );
    git(other.path(), &["push", "-q", "origin", "shop-facts"]);
    let theirs = tip();
    ledger.write(1_000, "writer", vec![("shop/spend", fact(9))]);
    place.copy(&ledger).unwrap();
    let mine = place.git(&["rev-parse", "HEAD"]);
    let NotPushed { moved, problem } = push().unwrap_err();
    assert!(moved);
    assert!(problem.contains("commits that are not here") && problem.contains("nothing was"), "{problem}");
    assert_eq!((tip(), place.git(&["rev-parse", "HEAD"])), (theirs, mine));
    assert_same(&ledger, &place);
}

/// The clock of the edge is that of the ledger, whatever a fact says about other days.
#[test]
fn facts_given_as_people_type_them() {
    let (ledger, place) = (Ledger::new(), Place::new());
    let facts = Facts::new(Arc::clone(&ledger.store), ledger.clock());
    let fields = given(json!({"value": 1, "kind": "asserted", "public": "2025-12-01", "due": "2026-02-01"}));
    block_on(facts.add(key("shop/typed"), fields, false)).unwrap();
    // Without a writer a vault puts in the name of Git, so a ledger must have one. A server always has.
    place.copy(&ledger).unwrap();
    let found =
        block_on(Facts::new(place.open().0, ledger.clock()).find(&Search::default(), 9)).unwrap().facts;
    assert_eq!(found[0].record.fact, versions(&ledger.store)[0].fact);
}
