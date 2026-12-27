use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};

use factkeep_contract::{At, Author, Clock, Expected, Fact, Kind, Lock, Record, Status, Write};
use factkeep_store_sqlite::SqliteStore;
use serde_json::json;

use super::*;

struct Shelf {
    store: SqliteStore,
    folder: std::path::PathBuf,
}

impl Shelf {
    fn new() -> Self {
        let folder = std::env::temp_dir().join(format!("factkeep-ring-{}", crate::keys::random().unwrap()));
        std::fs::create_dir(&folder).unwrap();
        let clock: Clock = Arc::new(|| "2026-12-27T09:30:00Z".parse().unwrap());
        Self { store: SqliteStore::open(&folder.join("facts.db"), clock).unwrap(), folder }
    }

    fn write(&self, write: Write, saw: &[&str]) -> CommitId {
        let saw: Vec<Key> = saw.iter().map(|name| key(name)).collect();
        let now = block_on(self.store.get_many(&saw, At::Latest)).unwrap();
        // An old address still leads to its fact, and nothing stands there.
        let version =
            |key: &Key, now: Option<Record>| now.filter(|now| now.key == *key).map(|now| now.version);
        let expected =
            saw.into_iter().zip(now).map(|(key, now)| Expected { version: version(&key, now), key });
        block_on(self.store.commit(vec![write], expected.collect(), Author::default())).unwrap().commit
    }

    fn save(&self, name: &str) -> CommitId {
        self.write(Write::new(key(name), fact()), &[name])
    }

    fn take_a_name(&self, from: &str, to: &str) -> CommitId {
        let same = block_on(self.store.get_many(&[key(from)], At::Latest)).unwrap().remove(0).unwrap().fact;
        self.write(Write::new(key(to), same).moved_from(key(from)), &[from, to])
    }

    /// Takes in all there is.
    fn fill(&self, ring: &mut Ring, part: usize) {
        loop {
            let news = block_on(self.store.changed(ring.upto, part)).unwrap();
            let stands = news.upto == ring.upto;
            ring.take(&news);
            if stands || ring.upto >= news.last {
                return;
            }
        }
    }
}

impl Drop for Shelf {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn fact() -> Fact {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    // A fact that is the same as before would be no new version.
    Fact::new(json!(COUNT.fetch_add(1, Ordering::Relaxed)), Kind::Asserted, Status::Proposed)
}

fn names(news: News) -> Vec<String> {
    let News::Pages(pages) = news else { panic!("too many to name") };
    pages.into_iter().map(|page| page.key.to_string()).collect()
}

/// Scenario: news: A page moves while the line is broken
#[test]
fn a_moved_page_is_told_where_it_stands_now() {
    let shelf = Shelf::new();
    shelf.save("teas/ash");
    let mut ring = Ring::new(CommitId(0));
    let mark = shelf.save("teas/elm");
    shelf.fill(&mut ring, PART);
    shelf.take_a_name("teas/ash", "trees/ash");
    shelf.fill(&mut ring, PART);
    assert_eq!(names(ring.since(mark, ring.upto).unwrap()), ["trees/ash"]);
    assert_eq!(names(from_store(&shelf.store, mark, ring.upto).unwrap()), ["trees/ash"]);
}

/// The random test below found this: the ring took the save and the move at once, and kept only the place of the save.
#[test]
fn a_page_that_is_saved_and_then_moved_is_told_after_the_move() {
    let shelf = Shelf::new();
    let mut ring = Ring::new(CommitId(0));
    shelf.save("teas/ash");
    let mark = shelf.save("teas/elm");
    let moved = shelf.take_a_name("teas/ash", "trees/ash");
    shelf.save("teas/fig");
    shelf.fill(&mut ring, PART);
    assert_eq!(names(ring.since(mark, ring.upto).unwrap()), ["trees/ash", "teas/fig"]);
    assert_eq!(names(ring.since(moved, ring.upto).unwrap()), ["teas/fig"]);
}

/// Whoever hears of a change must find it, so nobody hears of one that the index does not have yet.
/// Scenario: news: An agent saves
#[test]
fn what_the_index_does_not_have_is_told_later() {
    let shelf = Shelf::new();
    let mut ring = Ring::new(CommitId(0));
    let ash = shelf.save("teas/ash");
    let elm = shelf.save("teas/elm");
    // It changes again after the end, so it is told with that change.
    shelf.save("teas/ash");
    shelf.fill(&mut ring, 1);
    let from_store = |mark, end| names(from_store(&shelf.store, mark, end).unwrap());
    assert_eq!(from_store(CommitId(0), elm), ["teas/elm"]);
    assert_eq!(from_store(elm, ring.upto), ["teas/ash"]);
    assert_eq!(names(ring.since(ash, elm).unwrap()), ["teas/elm"]);
    assert_eq!(names(ring.since(elm, ring.upto).unwrap()), ["teas/ash"]);
}

#[test]
fn what_only_the_server_needs_is_left_out() {
    let shelf = Shelf::new();
    let place = format!("{}/x", Lock::SCOPE);
    let news = |name: &str, commit| Changed {
        entries: Vec::new(),
        records: Vec::new(),
        unreadable: vec![factkeep_contract::Unreadable::new(key(name), "torn".into())],
        upto: CommitId(commit),
        last: CommitId(commit),
    };
    let mut ring = Ring::new(shelf.save("teas/ash"));
    ring.take(&news(&place, 2));
    assert_eq!(ring.since(CommitId(1), ring.upto), Some(News::Pages(Vec::new())));
    // What nobody can read any more has changed all the same.
    ring.take(&news("teas/ash", 3));
    assert_eq!(names(ring.since(CommitId(1), ring.upto).unwrap()), ["teas/ash"]);
}

#[test]
fn a_hundred_are_named_and_no_more() {
    let shelf = Shelf::new();
    let mut ring = Ring::new(CommitId(0));
    (0..MOST).for_each(|at| _ = shelf.save(&format!("p{at:03}")));
    shelf.fill(&mut ring, PART);
    assert_eq!(names(ring.since(CommitId(0), ring.upto).unwrap()).len(), MOST);
    shelf.save("p000");
    shelf.fill(&mut ring, PART);
    let named = names(ring.since(CommitId(0), ring.upto).unwrap());
    assert_eq!((named.len(), named.last().unwrap().as_str()), (MOST, "p000"));
    let mark = shelf.save("one/more");
    shelf.fill(&mut ring, PART);
    assert_eq!(ring.since(CommitId(0), ring.upto), Some(News::More));
    assert_eq!(from_store(&shelf.store, CommitId(0), mark).unwrap(), News::More);
}

#[test]
fn a_ring_says_when_it_does_not_go_back_so_far() {
    let shelf = Shelf::new();
    let mut ring = Ring::new(CommitId(0));
    for at in 0..KEPT + 5 {
        shelf.save(&format!("p{}", at % 40));
        // Someone listens all the time, so the ring has each change, and not each page once.
        shelf.fill(&mut ring, PART);
    }
    let last = ring.upto;
    assert_eq!((ring.changes.len(), ring.from), (KEPT, CommitId(last.0 - KEPT as u64)));
    for mark in (0..last.0).step_by(23).chain([ring.from.0 - 1, ring.from.0]) {
        let told = ring.since(CommitId(mark), ring.upto);
        assert_eq!(told.is_some(), CommitId(mark) >= ring.from, "{mark}");
        if let Some(told) = told {
            assert_eq!(names(told), names(from_store(&shelf.store, CommitId(mark), last).unwrap()), "{mark}");
        }
    }
}

/// Learns where each page stands that was told, or where all stand if there were too many.
fn hear<'a>(
    shelf: &Shelf,
    news: News,
    stand: impl IntoIterator<Item = &'a String>,
    heard: &mut BTreeMap<String, String>,
) {
    let mut learn = |id: Option<FactId>, key: Key| heard.insert(id.unwrap().to_string(), key.to_string());
    match news {
        News::Pages(pages) => pages.into_iter().for_each(|page| _ = learn(page.id, page.key)),
        News::More => {
            let keys: Vec<Key> = stand.into_iter().map(|name| key(name)).collect();
            let all = block_on(shelf.store.get_many(&keys, At::Latest)).unwrap();
            all.into_iter().flatten().for_each(|one| _ = learn(one.id, one.key));
        }
    }
}

/// Whoever listens, breaks off, comes back and changes between the ring and the store hears of every page that changed or
/// moved, and in the end knows where each one stands.
#[test]
fn nothing_is_missed_in_any_order() {
    let seed = u64::from_str_radix(&crate::keys::random().unwrap()[..15], 16).unwrap();
    let mut state = seed;
    let mut below = |most: u64| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) % most
    };
    let shelf = Shelf::new();
    let mut ring = Ring::new(CommitId(0));
    let mut stand: Vec<String> = Vec::new();
    // For each who listens: up to where, and which addresses they heard of last, by id.
    let mut listeners = vec![(CommitId(0), BTreeMap::<String, String>::new()); 4];
    for step in 0..600 {
        match below(8) {
            0..=2 => {
                let name = format!("p{step}");
                shelf.save(&name);
                stand.push(name);
            }
            3 | 4 if !stand.is_empty() => {
                _ = shelf.save(&stand[usize::try_from(below(stand.len() as u64)).unwrap()]);
            }
            5 if !stand.is_empty() => {
                let which = usize::try_from(below(stand.len() as u64)).unwrap();
                let to = format!("m{step}");
                shelf.take_a_name(&stand[which], &to);
                stand[which] = to;
            }
            _ => {
                if below(3) > 0 {
                    shelf.fill(&mut ring, 1 + usize::try_from(below(9)).unwrap());
                }
                let (mark, heard) = &mut listeners[usize::try_from(below(4)).unwrap()];
                let by_ring = below(2) == 0;
                // The index may be anywhere before the ring, and nobody hears of what comes after it.
                let end = CommitId(mark.0 + below(ring.upto.0.saturating_sub(mark.0) + 1));
                let told = if by_ring { ring.since(*mark, end) } else { None };
                let news = told.unwrap_or_else(|| from_store(&shelf.store, *mark, end).unwrap());
                hear(&shelf, news, &stand, heard);
                *mark = end;
            }
        }
    }
    shelf.fill(&mut ring, PART);
    let stand: BTreeSet<String> = stand.into_iter().collect();
    for (mark, mut heard) in listeners {
        let news = from_store(&shelf.store, mark, ring.upto).unwrap();
        hear(&shelf, news, &stand, &mut heard);
        assert_eq!(heard.into_values().collect::<BTreeSet<_>>(), stand, "seed {seed}");
    }
}
