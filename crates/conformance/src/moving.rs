//! What every store must show when a fact moves. The most dangerous part is an address that was given away: a link, or a
//! yes, must never pass from the page that left to the one that came.

#![allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]

use std::time::{Duration, Instant};

use factkeep_contract::{
    At, Author, Before, CommitId, Committed, Dependency, Expected, Fact, FactId, Key, Kind, Meant, Page, Ran,
    Recipe, Record, Script, Status, Store, StoreError, Timestamp, Version, Write,
};

use crate::TestClock;

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn time(text: &str) -> Timestamp {
    text.parse().unwrap()
}

fn fact(value: i64) -> Fact {
    Fact::new(value, Kind::Observed, Status::Supported)
}

fn saw(name: &str, version: Option<u64>) -> Expected {
    Expected { key: key(name), version: version.map(Version) }
}

fn ana() -> Author {
    Author { person: Some("ana".into()), ..Author::default() }
}

async fn put(store: &impl Store, name: &str, value: i64, seen: Option<u64>) -> Committed {
    let write = Write::new(key(name), fact(value));
    store.commit(vec![write], vec![saw(name, seen)], Author::default()).await.unwrap()
}

async fn put_anew(store: &impl Store, name: &str, value: i64) -> Committed {
    let write = Write::new(key(name), fact(value)).anew();
    store.commit(vec![write], vec![saw(name, None)], Author::default()).await.unwrap()
}

/// Moves the fact as it is.
async fn go(store: &impl Store, from: &str, to: &str) -> Committed {
    try_go(store, from, to).await.unwrap()
}

async fn try_go(store: &impl Store, from: &str, to: &str) -> Result<Committed, StoreError> {
    let now = read(store, from).await.unwrap();
    let write = Write::new(key(to), now.fact).moved_from(key(from));
    store.commit(vec![write], vec![saw(from, Some(now.version.0)), saw(to, None)], ana()).await
}

async fn read_at(store: &impl Store, name: &str, at: At) -> Option<Record> {
    store.get_many(&[key(name)], at).await.unwrap().remove(0)
}

async fn read(store: &impl Store, name: &str) -> Option<Record> {
    read_at(store, name, At::Latest).await
}

async fn list(store: &impl Store, at: At) -> Vec<String> {
    let keys = store.scan(None, Page::first(100), at).await.unwrap();
    keys.into_iter().map(String::from).collect()
}

fn addresses(record: &Record) -> Vec<(&str, u64)> {
    record.addresses.iter().map(|address| (address.key.as_str(), address.version.0)).collect()
}

fn before(record: &Record) -> Vec<(&str, u64, FactId)> {
    record.before.iter().map(|Before { key, version, id }| (key.as_str(), version.0, id.clone())).collect()
}

/// Reads `name` and says which fact a link to this version means, as a reader of the link would.
async fn follow(store: &impl Store, name: &str, version: u64) -> Option<Record> {
    let link = Dependency::new(key(name), Version(version));
    let found = read(store, name).await?;
    match found.meant_by(&link) {
        Meant::This => Some(found),
        Meant::Other(id) => read(store, id.address().as_str()).await,
        Meant::Missing => None,
    }
}

/// Scenario: identity: A fact changes and moves
pub async fn keeps_one_id_for_every_version(store: impl Store, _: TestClock) {
    put(&store, "plan", 1, None).await;
    put(&store, "plan", 2, Some(1)).await;
    put(&store, "plan", 3, Some(2)).await;
    put(&store, "other", 1, None).await;
    let id = read(&store, "plan").await.unwrap().id.unwrap();
    go(&store, "plan", "archive/plan").await;
    put(&store, "archive/plan", 4, Some(3)).await;
    let all = store.history(&[key("archive/plan")], At::Latest).await.unwrap().remove(0);
    assert_eq!(all.len(), 4);
    assert!(all.iter().all(|record| record.id.as_ref() == Some(&id)), "{all:?}");
    assert_ne!(read(&store, "other").await.unwrap().id.unwrap(), id);
}

/// Two stores with the same log give the same ids, so nobody has to keep a table of them.
/// Scenario: identity: Facts were written before ids existed
pub async fn works_an_id_out_from_the_log(store: impl Store, clock: TestClock) {
    clock.set("2026-12-27T09:30:00Z");
    let writes = ["c", "a", "b"].map(|name| Write::new(key(name), fact(1)));
    let seen = ["a", "b", "c"].map(|name| saw(name, None));
    let done = store.commit(writes.into(), seen.into(), Author::default()).await.unwrap();
    for name in ["a", "b", "c"] {
        let id = FactId::begun(done.commit, done.recorded_at, &key(name));
        assert_eq!(read(&store, name).await.unwrap().id, Some(id.clone()), "{name}");
        assert_eq!(read(&store, name).await.unwrap().id, Some(id.clone()), "{name}, read again");
        assert_eq!(read(&store, id.address().as_str()).await.unwrap().key, key(name), "{name}, by its id");
    }
}

/// Scenario: identity: A page is read by its id
pub async fn reads_a_fact_by_its_id(store: impl Store, _: TestClock) {
    put(&store, "plan", 1, None).await;
    let at = read(&store, "plan").await.unwrap().id.unwrap().address();
    let first = CommitId(1);
    go(&store, "plan", "archive/plan").await;
    assert_eq!(read(&store, at.as_str()).await.unwrap().key, key("archive/plan"));
    assert_eq!(read_at(&store, at.as_str(), At::Commit(first)).await.unwrap().key, key("plan"));
    assert_eq!(store.history(std::slice::from_ref(&at), At::Latest).await.unwrap()[0].len(), 1);
    assert_eq!(list(&store, At::Latest).await, ["archive/plan"]);
    put(&store, "later", 1, None).await;
    let later = read(&store, "later").await.unwrap().id.unwrap().address();
    assert_eq!(
        read_at(&store, later.as_str(), At::Commit(first)).await,
        None,
        "a past view tells nothing of it"
    );
    let write = Write::new(at.clone(), fact(2));
    let refused =
        store.commit(vec![write], vec![saw(at.as_str(), Some(1))], Author::default()).await.unwrap_err();
    assert_eq!(refused, StoreError::ReservedKey(at));
}

/// Scenario: identity: An id comes from somewhere else
pub async fn gives_nothing_for_an_id_of_another_store(store: impl Store, clock: TestClock) {
    clock.set("2026-12-27T09:30:00Z");
    let done = put(&store, "plan", 1, None).await;
    let later = time("2026-12-27T10:30:00Z");
    for id in [
        FactId::begun(done.commit, later, &key("plan")),
        FactId::begun(done.commit, done.recorded_at, &key("other")),
        FactId::begun(CommitId(9), done.recorded_at, &key("plan")),
        FactId::begun(CommitId(0), done.recorded_at, &key("plan")),
        FactId::begun(CommitId(1_000_000_000_000_000_000), done.recorded_at, &key("plan")),
    ] {
        assert_eq!(read(&store, id.address().as_str()).await, None, "{id}");
    }
}

/// Scenario: identity: A page moves
pub async fn moves_a_fact_without_a_version(store: impl Store, clock: TestClock) {
    clock.set("2026-07-01T12:00:00Z");
    for version in 0..3 {
        put(&store, "plan", version, Some(version as u64).filter(|seen| *seen > 0)).await;
    }
    let old = read(&store, "plan").await.unwrap();
    clock.set("2026-07-02T12:00:00Z");
    let done = go(&store, "plan", "archive/plan").await;
    assert_eq!((done.versions.as_slice(), done.commit), (&[Version(3)][..], CommitId(4)));
    let new = read(&store, "archive/plan").await.unwrap();
    assert_eq!(addresses(&new), [("plan", 3)]);
    let left = &new.addresses[0];
    assert_eq!((left.commit, left.moved_at, &left.by), (done.commit, done.recorded_at, &ana()));
    assert_eq!(new, Record { key: key("archive/plan"), addresses: new.addresses.clone(), ..old });
    assert_eq!(list(&store, At::Latest).await, ["archive/plan"]);
}

/// Scenario: identity: Two people move one page
pub async fn lets_one_of_two_movers_win(store: impl Store, _: TestClock) {
    put(&store, "plan", 1, None).await;
    let store = &store;
    let won = std::thread::scope(|scope| {
        let attempts: Vec<_> = (0..8)
            .map(|mover| {
                scope.spawn(move || {
                    let to = format!("place-{mover}/plan");
                    let write = Write::new(key(&to), fact(1)).moved_from(key("plan"));
                    let seen = vec![saw("plan", Some(1)), saw(&to, None)];
                    pollster::block_on(store.commit(vec![write], seen, Author::default()))
                })
            })
            .collect();
        attempts.into_iter().map(|attempt| attempt.join().unwrap()).filter(Result::is_ok).count()
    });
    assert_eq!(won, 1);
    assert_eq!(list(store, At::Latest).await.len(), 1);
}

/// Scenario: identity: A page is changed and moved at once
pub async fn changes_and_moves_at_once(store: impl Store, _: TestClock) {
    put(&store, "plan", 1, None).await;
    let write = Write::new(key("archive/plan"), fact(2)).moved_from(key("plan"));
    let seen = vec![saw("plan", Some(1)), saw("archive/plan", None)];
    let done = store.commit(vec![write], seen, ana()).await.unwrap();
    assert_eq!(done.versions, [Version(2)]);
    let new = read(&store, "plan").await.unwrap();
    assert_eq!((&new.key, new.version, new.fact.value.clone()), (&key("archive/plan"), Version(2), 2.into()));
    assert_eq!(addresses(&new), [("plan", 1)]);
}

/// Scenario: identity: Something stands there
pub async fn refuses_a_move_to_an_address_in_use(store: impl Store, _: TestClock) {
    put(&store, "a", 1, None).await;
    put(&store, "b", 2, None).await;
    put(&store, "c", 3, None).await;
    let refused = try_go(&store, "a", "b").await.unwrap_err();
    assert!(refused.to_string().contains("`b`"), "{refused}");
    // Also if the author saw what stands there.
    let write = Write::new(key("b"), fact(1)).moved_from(key("a"));
    let seen = vec![saw("a", Some(1)), saw("b", Some(1))];
    assert!(store.commit(vec![write], seen, ana()).await.is_err());
    let both = ["a", "c"].map(|from| Write::new(key("d"), fact(1)).moved_from(key(from)));
    let seen = vec![saw("a", Some(1)), saw("c", Some(1)), saw("d", None)];
    assert_eq!(store.commit(both.into(), seen, ana()).await, Err(StoreError::DuplicateWrite(key("d"))));
    // One fact to two addresses.
    let both = ["d", "e"].map(|to| Write::new(key(to), fact(1)).moved_from(key("a")));
    let seen = vec![saw("a", Some(1)), saw("d", None), saw("e", None)];
    assert!(store.commit(both.into(), seen, ana()).await.is_err());
    assert_eq!(list(&store, At::Latest).await, ["a", "b", "c"]);
    assert!(read(&store, "a").await.unwrap().addresses.is_empty());
}

/// A mover names both addresses, and there is something to move.
/// Scenario: identity: Two people move one page
pub async fn refuses_a_move_that_did_not_look(store: impl Store, _: TestClock) {
    put(&store, "a", 1, None).await;
    let write = || vec![Write::new(key("b"), fact(1)).moved_from(key("a"))];
    let blind = store.commit(write(), vec![saw("b", None)], ana()).await;
    assert_eq!(blind, Err(StoreError::MissingExpectation(key("a"))));
    let blind = store.commit(write(), vec![saw("a", Some(1))], ana()).await;
    assert_eq!(blind, Err(StoreError::MissingExpectation(key("b"))));
    let nothing = vec![Write::new(key("b"), fact(1)).moved_from(key("none"))];
    assert!(store.commit(nothing, vec![saw("none", None), saw("b", None)], ana()).await.is_err());
    let itself = vec![Write::new(key("a"), fact(1)).moved_from(key("a"))];
    assert!(store.commit(itself, vec![saw("a", Some(1))], ana()).await.is_err());
    let out = vec![Write::new(key("sys/reviews/b"), fact(1)).moved_from(key("a"))];
    let refused = store.commit(out, vec![saw("a", Some(1)), saw("sys/reviews/b", None)], ana()).await;
    assert!(matches!(refused, Err(StoreError::ReservedMove { .. })), "{refused:?}");
    assert_eq!(list(&store, At::Latest).await, ["a"]);
}

/// Scenario: identity: Someone opens an old address
pub async fn leads_on_from_every_old_address(store: impl Store, _: TestClock) {
    put(&store, "a", 1, None).await;
    go(&store, "a", "b").await;
    put(&store, "b", 2, Some(1)).await;
    go(&store, "b", "c").await;
    let now = read(&store, "c").await.unwrap();
    assert_eq!(addresses(&now), [("a", 1), ("b", 2)]);
    assert_eq!(read(&store, "a").await.unwrap(), now);
    assert_eq!(read(&store, "b").await.unwrap(), now);
}

/// Scenario: store: An old key and a new one are asked together
pub async fn gives_the_same_fact_for_both_keys(store: impl Store, _: TestClock) {
    put(&store, "spend", 1, None).await;
    go(&store, "spend", "costs/spend").await;
    let asked = [key("spend"), key("none"), key("costs/spend")];
    let found = store.get_many(&asked, At::Latest).await.unwrap();
    assert_eq!(found[0].as_ref().unwrap().key, key("costs/spend"));
    assert_eq!(found[0], found[2]);
    assert_eq!(found[1], None);
}

/// Scenario: identity: An agent saves to an old address
pub async fn refuses_a_write_to_an_old_address(store: impl Store, _: TestClock) {
    put(&store, "plan", 1, None).await;
    go(&store, "plan", "handbook/plan").await;
    for seen in [Some(1), None] {
        let write = Write::new(key("plan"), fact(2));
        let refused = store.commit(vec![write], vec![saw("plan", seen)], Author::default()).await;
        let moved = StoreError::Moved { from: key("plan"), to: key("handbook/plan") };
        assert_eq!(refused, Err(moved.clone()), "{seen:?}");
        assert!(moved.to_string().contains("`handbook/plan`"));
    }
    // Who moves it from where it no longer stands is told the same.
    let write = Write::new(key("x"), fact(1)).moved_from(key("plan"));
    let refused = store.commit(vec![write], vec![saw("plan", Some(1)), saw("x", None)], ana()).await;
    assert_eq!(refused, Err(StoreError::Moved { from: key("plan"), to: key("handbook/plan") }));
    assert_eq!(read(&store, "handbook/plan").await.unwrap().version, Version(1));
}

/// Something that was only read may have moved since. It counts by its version.
/// Scenario: identity: An agent saves to an old address
pub async fn checks_what_was_read_at_an_old_address(store: impl Store, _: TestClock) {
    put(&store, "spend", 1, None).await;
    go(&store, "spend", "costs/spend").await;
    let write = |value| vec![Write::new(key("pace"), fact(value))];
    let done =
        store.commit(write(1), vec![saw("pace", None), saw("spend", Some(1))], Author::default()).await;
    assert!(done.is_ok(), "{done:?}");
    put(&store, "costs/spend", 2, Some(1)).await;
    let late =
        store.commit(write(2), vec![saw("pace", Some(1)), saw("spend", Some(1))], Author::default()).await;
    assert!(matches!(late, Err(StoreError::Conflict { .. })), "{late:?}");
}

/// Scenario: identity: A page goes back
pub async fn lets_a_fact_go_back(store: impl Store, _: TestClock) {
    put(&store, "plan", 1, None).await;
    go(&store, "plan", "archive/plan").await;
    put(&store, "archive/plan", 2, Some(1)).await;
    go(&store, "archive/plan", "plan").await;
    let back = read(&store, "archive/plan").await.unwrap();
    assert_eq!((&back.key, back.version), (&key("plan"), Version(2)));
    assert_eq!(addresses(&back), [("plan", 1), ("archive/plan", 2)]);
    assert!(back.before.is_empty(), "a page is not a page before itself: {:?}", back.before);
    assert_eq!(list(&store, At::Latest).await, ["plan"]);
    put(&store, "plan", 3, Some(2)).await;
    let all = store.history(&[key("plan")], At::Latest).await.unwrap().remove(0);
    let written: Vec<_> = all.iter().map(|one| (one.key.as_str(), one.version.0)).collect();
    assert_eq!(written, [("plan", 1), ("archive/plan", 2), ("plan", 3)]);
}

/// Scenario: identity: A new page takes the address
pub async fn starts_a_new_fact_above_the_one_that_left(store: impl Store, _: TestClock) {
    for version in 0..5 {
        put(&store, "plan", version, Some(version as u64).filter(|seen| *seen > 0)).await;
    }
    let old = read(&store, "plan").await.unwrap();
    go(&store, "plan", "archive/plan").await;
    let write = Write::new(key("plan"), fact(100));
    let refused = store.commit(vec![write], vec![saw("plan", None)], Author::default()).await;
    assert_eq!(refused, Err(StoreError::Moved { from: key("plan"), to: key("archive/plan") }));

    assert_eq!(put_anew(&store, "plan", 100).await.versions, [Version(6)]);
    let new = read(&store, "plan").await.unwrap();
    assert_ne!(new.id, old.id);
    assert_eq!((new.version, new.fact.value.clone()), (Version(6), 100.into()));
    assert_eq!(list(&store, At::Latest).await, ["archive/plan", "plan"]);
    // The link of a report, and what a yes was given for, still mean the page that left.
    let meant = follow(&store, "plan", 5).await.unwrap();
    assert_eq!((&meant.key, &meant.id), (&key("archive/plan"), &old.id));
    assert_eq!(follow(&store, "plan", 6).await.unwrap().id, new.id);
    let all = store.history(&[key("plan"), key("archive/plan")], At::Latest).await.unwrap();
    assert_eq!(all[0].len(), 1);
    assert_eq!(all[1].len(), 5);
    put(&store, "plan", 101, Some(6)).await;
    assert_eq!(read(&store, "archive/plan").await.unwrap().version, Version(5));
}

/// The most dangerous case of all: a yes for the page that left must not count for the one that came. Its key holds the
/// address, so the review of the old page is found at the place of the new one until there is another.
/// Scenario: identity: A new page takes the address
pub async fn never_passes_an_old_yes_to_a_new_fact(store: impl Store, _: TestClock) {
    put(&store, "plan", 1, None).await;
    let yes = "sys/reviews/plan/decision";
    let mut approve = Write::new(key(yes), fact(1));
    approve.fact.rests_on = vec![Dependency::new(key("plan"), Version(1))];
    store.commit(vec![approve.clone()], vec![saw(yes, None)], ana()).await.unwrap();
    let moved_yes = "sys/reviews/archive/plan/decision";
    let old = read(&store, "plan").await.unwrap();
    let writes = vec![
        Write::new(key("archive/plan"), old.fact.clone()).moved_from(key("plan")),
        Write::new(key(moved_yes), approve.fact.clone()).moved_from(key(yes)),
    ];
    let seen = vec![saw("plan", Some(1)), saw("archive/plan", None), saw(yes, Some(1)), saw(moved_yes, None)];
    store.commit(writes, seen, ana()).await.unwrap();
    // The same words as the page that was approved, so that nothing but its identity can tell them apart.
    put_anew(&store, "plan", 1).await;

    let new = read(&store, "plan").await.unwrap();
    let found = read(&store, yes).await.unwrap();
    let approved = &found.fact.rests_on[0];
    assert_eq!(new.meant_by(approved), Meant::Other(old.id.clone().unwrap()));
    assert_ne!(new.version, approved.version);
    let gone = read(&store, "archive/plan").await.unwrap();
    assert_eq!(gone.meant_by(approved), Meant::This);

    // The first yes of the new page is a new fact of its own.
    let mut second = Write::new(key(yes), fact(1)).anew();
    second.fact.rests_on = vec![Dependency::new(key("plan"), new.version)];
    let done = store.commit(vec![second], vec![saw(yes, None)], ana()).await.unwrap();
    assert_eq!(done.versions, [Version(2)]);
    assert_eq!(new.meant_by(&read(&store, yes).await.unwrap().fact.rests_on[0]), Meant::This);
    let old_yes = read(&store, moved_yes).await.unwrap();
    assert_eq!((old_yes.version, &old_yes.fact), (Version(1), &approve.fact));
}

/// Scenario: identity: A version that nobody wrote there
pub async fn never_means_a_version_that_was_not_there(store: impl Store, _: TestClock) {
    put(&store, "plan", 1, None).await;
    go(&store, "plan", "archive/plan").await;
    put(&store, "archive/plan", 2, Some(1)).await;
    put(&store, "archive/plan", 3, Some(2)).await;
    assert!(follow(&store, "plan", 3).await.is_none());
    put_anew(&store, "plan", 9).await;
    assert!(follow(&store, "plan", 3).await.is_none());
    put(&store, "plan", 10, Some(2)).await;
    assert_eq!(follow(&store, "plan", 3).await.unwrap().fact.value, 10);
}

/// Scenario: identity: Another page wants the address
pub async fn refuses_to_give_a_left_address_to_an_old_fact(store: impl Store, _: TestClock) {
    put(&store, "plan", 1, None).await;
    put(&store, "other", 2, None).await;
    go(&store, "plan", "archive/plan").await;
    let refused = try_go(&store, "other", "plan").await.unwrap_err().to_string();
    assert!(refused.contains("`plan`") && refused.contains("new page"), "{refused}");
    let both = Write::new(key("plan"), fact(2)).moved_from(key("other")).anew();
    assert!(store.commit(vec![both], vec![saw("other", Some(1)), saw("plan", None)], ana()).await.is_err());
    // Not back either, once the address belongs to another one.
    put_anew(&store, "plan", 3).await;
    go(&store, "plan", "second/plan").await;
    assert!(try_go(&store, "archive/plan", "plan").await.is_err());
    assert_eq!(list(&store, At::Latest).await, ["archive/plan", "other", "second/plan"]);
}

/// Scenario: identity: An address was given away twice
pub async fn names_every_fact_before_this_one(store: impl Store, _: TestClock) {
    put(&store, "plan", 1, None).await;
    let first = read(&store, "plan").await.unwrap().id.unwrap();
    go(&store, "plan", "one/plan").await;
    put_anew(&store, "plan", 2).await;
    put(&store, "plan", 3, Some(2)).await;
    let second = read(&store, "plan").await.unwrap().id.unwrap();
    // The second goes away, comes back and goes again. It is one page.
    go(&store, "plan", "two/plan").await;
    go(&store, "two/plan", "plan").await;
    go(&store, "plan", "two/plan").await;
    put_anew(&store, "plan", 4).await;
    let third = read(&store, "plan").await.unwrap();
    let both = [("plan", 1, first.clone()), ("plan", 3, second)];
    assert_eq!(before(&third), both);
    assert_eq!(before(&read(&store, "two/plan").await.unwrap()), [("plan", 1, first)]);
    assert!(read(&store, "one/plan").await.unwrap().before.is_empty());
    go(&store, "plan", "three/plan").await;
    assert_eq!(before(&read(&store, "three/plan").await.unwrap()), both);
}

/// Scenario: identity: The old page moved again
pub async fn follows_a_link_to_a_fact_that_moved_again(store: impl Store, _: TestClock) {
    put(&store, "plan", 1, None).await;
    go(&store, "plan", "one/plan").await;
    put_anew(&store, "plan", 2).await;
    go(&store, "one/plan", "one/two/plan").await;
    let meant = follow(&store, "plan", 1).await.unwrap();
    assert_eq!((meant.key, meant.fact.value), (key("one/two/plan"), 1.into()));
}

/// Scenario: store: The date is before a move
/// Scenario: identity: A view of before
pub async fn tells_nothing_of_a_later_move(store: impl Store, clock: TestClock) {
    clock.set("2026-06-01T12:00:00Z");
    put(&store, "spend", 1, None).await;
    let june = read(&store, "spend").await.unwrap();
    clock.set("2026-07-10T12:00:00Z");
    let moved = go(&store, "spend", "archive/failed").await;
    clock.set("2026-08-10T12:00:00Z");
    put_anew(&store, "spend", 2).await;

    for at in [At::Time(time("2026-06-30T00:00:00Z")), At::Commit(CommitId(moved.commit.0 - 1))] {
        assert_eq!(read_at(&store, "spend", at).await, Some(june.clone()));
        assert_eq!(read_at(&store, "archive/failed", at).await, None);
        assert_eq!(list(&store, at).await, ["spend"]);
        let all = store.history(&[key("spend"), key("archive/failed")], at).await.unwrap();
        assert_eq!(all, [vec![june.clone()], vec![]]);
    }
    let july = At::Time(time("2026-07-31T00:00:00Z"));
    let then = read_at(&store, "spend", july).await.unwrap();
    assert_eq!((&then.key, addresses(&then)), (&key("archive/failed"), vec![("spend", 1)]));
    assert!(then.before.is_empty());
    assert_eq!(list(&store, july).await, ["archive/failed"]);
    let august = read(&store, "spend").await.unwrap();
    assert_eq!(before(&august), [("spend", 1, june.id.unwrap())]);
}

/// Scenario: store: A history has a move in it
pub async fn returns_every_version_across_a_move(store: impl Store, _: TestClock) {
    put(&store, "spend", 1, None).await;
    put(&store, "spend", 2, Some(1)).await;
    let moved = go(&store, "spend", "costs/spend").await;
    put(&store, "costs/spend", 3, Some(2)).await;
    let all = store.history(&[key("spend"), key("costs/spend")], At::Latest).await.unwrap();
    assert_eq!(all[0], all[1]);
    let written: Vec<_> = all[0].iter().map(|one| (one.key.as_str(), one.version.0)).collect();
    assert_eq!(written, [("spend", 1), ("spend", 2), ("costs/spend", 3)]);
    let last = all[0].last().unwrap();
    assert_eq!(addresses(last), [("spend", 2)]);
    assert_eq!((last.addresses[0].commit, &last.addresses[0].by), (moved.commit, &ana()));
}

/// Without this, a yes that was given after the move could not be told from one about another page.
/// Scenario: store: A history ends with a move
pub async fn says_in_a_history_where_a_fact_went(store: impl Store, _: TestClock) {
    put(&store, "spend", 1, None).await;
    put(&store, "spend", 2, Some(1)).await;
    let first = go(&store, "spend", "costs/spend").await.commit;
    let second = go(&store, "costs/spend", "archive/spend").await.commit;
    let all = store.history(&[key("archive/spend")], At::Latest).await.unwrap().remove(0);
    let written: Vec<_> = all.iter().map(|one| (one.key.as_str(), one.version.0)).collect();
    assert_eq!(written, [("spend", 1), ("spend", 2)]);
    let (last, now) = (all.last().unwrap(), read(&store, "archive/spend").await.unwrap());
    for one in [last, &now] {
        assert_eq!(went(one), [("spend", "costs/spend"), ("costs/spend", "archive/spend")]);
        for name in ["spend", "costs/spend", "archive/spend"] {
            let link = Dependency::new(key(name), Version(2));
            assert_eq!(one.meant_by(&link), Meant::This, "{name}");
        }
    }
    // A view of before names no address that came later.
    let past = |name: &'static str, commit| {
        let store = &store;
        async move { store.history(&[key(name)], At::Commit(commit)).await.unwrap().remove(0).pop() }
    };
    let between = past("costs/spend", first).await.unwrap();
    assert_eq!(went(&between), [("spend", "costs/spend")]);
    assert_eq!(between.now(), &key("costs/spend"));
    assert_eq!(past("spend", first).await, Some(between), "the name of before leads there too");
    assert_eq!(past("archive/spend", first).await, None);
    let before = past("spend", CommitId(first.0 - 1)).await.unwrap();
    assert_eq!((went(&before), before.now()), (vec![], &key("spend")));
    // It comes back to where it was written, so only the moves say that it was away.
    go(&store, "archive/spend", "spend").await;
    let back = store.history(&[key("spend")], At::Latest).await.unwrap().remove(0);
    let last = back.last().unwrap();
    assert_eq!((back.len(), &last.key, last.now()), (2, &key("spend"), &key("spend")));
    let all = [("spend", "costs/spend"), ("costs/spend", "archive/spend"), ("archive/spend", "spend")];
    assert_eq!(went(last), all);
    assert_eq!(went(&past("archive/spend", second).await.unwrap()), all[..2]);
}

/// Each address that a fact left, and where it went from there.
fn went(record: &Record) -> Vec<(&str, &str)> {
    record.addresses.iter().map(|one| (one.key.as_str(), one.to.as_str())).collect()
}

/// Scenario: store: A fact only moved
pub async fn says_that_a_fact_only_moved(store: impl Store, _: TestClock) {
    put(&store, "a", 1, None).await;
    put(&store, "b", 2, None).await;
    let seen = store.changed(CommitId(0), 10).await.unwrap();
    let moved = go(&store, "a", "c").await;
    let news = store.changed(seen.upto, 10).await.unwrap();
    assert_eq!((news.upto, news.last), (moved.commit, moved.commit));
    assert_eq!(news.records, [read(&store, "c").await.unwrap()]);
    assert_eq!(addresses(&news.records[0]), [("a", 1)]);
    assert!(store.changed(news.upto, 10).await.unwrap().records.is_empty());
    // From the start, each fact once, in the order of what happened last to it.
    let all = store.changed(CommitId(0), 10).await.unwrap().records;
    assert_eq!(all.iter().map(|one| one.key.as_str()).collect::<Vec<_>>(), ["b", "c"]);
    let part = store.changed(CommitId(0), 1).await.unwrap();
    assert_eq!((part.records.len(), part.upto), (1, CommitId(2)));
    assert_eq!(store.changed(part.upto, 1).await.unwrap().records, news.records);
}

/// The same with 10,000 is a test of each store, because some need long to get so many facts in the first place.
/// Scenario: identity: A place moves with all that is in it
pub async fn moves_a_place(store: impl Store, _: TestClock) {
    write_a_place(&store, 300).await;
    moves_all_of_a_place(&store, 300, Duration::from_secs(30)).await;
}

/// Writes so many facts below `old`, in one commit.
pub async fn write_a_place(store: &impl Store, many: usize) {
    let old = |n: usize| key(&format!("old/{n:05}"));
    let writes = (0..many).map(|n| Write::new(old(n), fact(1))).collect();
    let seen = (0..many).map(|n| Expected { key: old(n), version: None }).collect();
    store.commit(writes, seen, Author::default()).await.unwrap();
}

/// Moves what [`write_a_place`] wrote to `new`, in one commit and within this time, and looks at every fact of it.
pub async fn moves_all_of_a_place(store: &impl Store, many: usize, limit: Duration) {
    let place = |place: &str, n: usize| key(&format!("{place}/{n:05}"));
    let first = store.changed(CommitId(0), 1).await.unwrap().last;
    let now = store.get_many(&[place("old", 0)], At::Latest).await.unwrap().remove(0).unwrap();
    let move_one = |n| Write::new(place("new", n), now.fact.clone()).moved_from(place("old", n));
    let seen = |n| {
        let old = Expected { key: place("old", n), version: Some(Version(1)) };
        [old, Expected { key: place("new", n), version: None }]
    };
    let (writes, seen) = ((0..many).map(move_one).collect(), (0..many).flat_map(seen).collect());
    let start = Instant::now();
    let done = store.commit(writes, seen, ana()).await.unwrap();
    let news = store.changed(first, 2 * many).await.unwrap();
    let took = start.elapsed();
    println!("{many} facts moved, and heard of, in {took:?}");
    assert_eq!(done.commit, CommitId(first.0 + 1));
    assert_eq!(news.records.len(), many);
    assert!(news.records.iter().all(|one| one.key.is_within(&key("new")) && one.version == Version(1)));
    let page = Page::first(2 * many);
    let left = store.scan(Some(&key("old")), page.clone(), At::Latest).await.unwrap();
    assert!(left.is_empty(), "{} are still at the old place", left.len());
    assert_eq!(store.scan(None, page, At::Latest).await.unwrap().len(), many);
    assert_eq!(read(store, "old/00007").await.unwrap().key, place("new", 7));
    // All of them began in one commit, so a lookup must not go through that commit for each.
    let ids: Vec<Key> = news.records.iter().map(|one| one.id.as_ref().unwrap().address()).collect();
    let start = Instant::now();
    let found = store.get_many(&ids, At::Latest).await.unwrap();
    let looked = start.elapsed();
    println!("read by their ids in {looked:?}");
    assert!(found.iter().zip(&news.records).all(|(one, news)| one.as_ref().unwrap().key == news.key));
    // Far above what it takes, also in a build for tests. A store that reads all moves for each page needs longer.
    assert!(took < limit && looked < limit, "{took:?}, by their ids {looked:?}");
}

/// Scenario: recipes: Each kind comes back
pub async fn returns_every_recipe(store: impl Store, _: TestClock) {
    let link = |name: &str| Dependency::new(key(name), Version(2));
    let recipes = [
        Recipe::Formula { words: "spend / days\n# \"twice\" é".into() },
        Recipe::Query { words: "select 1;\n-- x: y".into(), ran: Ran::Commit(CommitId(7)) },
        Recipe::Query { words: "q".into(), ran: Ran::Time(time("2026-12-27T09:30:00.123Z")) },
        Recipe::Script { script: Script::Fact(link("tools/sum")) },
        Recipe::Script { script: Script::File { path: "tools/sum it.py".into(), sha256: "a".repeat(64) } },
        Recipe::Step { playbook: link("playbooks/close"), step: "write".into(), run: key("sys/runs/1") },
    ];
    for (number, recipe) in recipes.into_iter().enumerate() {
        let name = format!("made-{number}");
        let write = Write::new(key(&name), fact(1)).made(recipe.clone());
        store.commit(vec![write], vec![saw(&name, None)], Author::default()).await.unwrap();
        assert_eq!(read(&store, &name).await.unwrap().made, Some(recipe));
    }
    put(&store, "bare", 1, None).await;
    assert_eq!(read(&store, "bare").await.unwrap().made, None);
}

/// Scenario: recipes: A query runs again with the same result
pub async fn adds_no_version_for_another_recipe(store: impl Store, _: TestClock) {
    let made = |commit, value| {
        let ran = Ran::Commit(CommitId(commit));
        Write::new(key("spend"), fact(value)).made(Recipe::Query { words: "q".into(), ran })
    };
    store.commit(vec![made(1, 5)], vec![saw("spend", None)], Author::default()).await.unwrap();
    let first = read(&store, "spend").await.unwrap();
    let again = store.commit(vec![made(2, 5)], vec![saw("spend", Some(1))], Author::default()).await.unwrap();
    assert_eq!((again.commit, again.versions.as_slice()), (first.commit, &[Version(1)][..]));
    assert_eq!(read(&store, "spend").await.unwrap(), first);
    store.commit(vec![made(3, 6)], vec![saw("spend", Some(1))], Author::default()).await.unwrap();
    let second = read(&store, "spend").await.unwrap();
    assert_eq!(second.made, made(3, 6).made);
}

/// The spec counts a login too. A store cannot tell one, so whoever takes a recipe in looks for it.
/// Scenario: recipes: Each kind comes back
pub async fn refuses_a_recipe_that_is_not_whole(store: impl Store, _: TestClock) {
    for words in [String::new(), "x".repeat(factkeep_contract::MAX_RECIPE + 1)] {
        let write = Write::new(key("a"), fact(1)).made(Recipe::Formula { words });
        let refused = store.commit(vec![write], vec![saw("a", None)], Author::default()).await;
        assert!(matches!(refused, Err(StoreError::WrongRecipe { .. })), "{refused:?}");
    }
    assert_eq!(read(&store, "a").await, None);
}
