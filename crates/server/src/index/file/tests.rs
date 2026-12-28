use std::fs;

use factkeep_contract::{At, Author, Clock, Expected, Fact, Key, Kind, Status, Timestamp, Version, Write};
use factkeep_store_sqlite::SqliteStore;
use pollster::block_on;

use super::*;
use crate::folder::FACTS;
use crate::keys::random;

/// A folder that is gone after the test.
struct Place(PathBuf);

impl Place {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("factkeep-index-{}", random().unwrap()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn store(&self) -> SqliteStore {
        let clock: Clock = std::sync::Arc::new(|| "2026-12-27T09:30:00Z".parse::<Timestamp>().unwrap());
        SqliteStore::open(&self.0.join(FACTS), clock).unwrap()
    }

    fn file(&self) -> PathBuf {
        path(&self.0)
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn save(store: &SqliteStore, name: &str, value: &str, seen: Option<u64>) {
    let write = Write::new(key(name), Fact::new(value, Kind::Asserted, Status::Proposed));
    let seen = Expected { key: key(name), version: seen.map(Version) };
    block_on(store.commit(vec![write], vec![seen], Author::default())).unwrap();
}

fn rename(store: &SqliteStore, from: &str, to: &str, seen: u64) {
    let now = block_on(store.get_many(&[key(from)], At::Latest)).unwrap().remove(0).unwrap();
    let seen = vec![
        Expected { key: key(from), version: Some(Version(seen)) },
        Expected { key: key(to), version: None },
    ];
    let write = Write::new(key(to), now.fact).moved_from(key(from));
    block_on(store.commit(vec![write], seen, Author::default())).unwrap();
}

/// Puts a line into the index that only this file has, as if it had read everything.
fn fill(index: &mut Index, store: &SqliteStore) -> Stands {
    let news = block_on(store.changed(CommitId(0), 1000)).unwrap();
    let stands = Stands { upto: news.upto, whole: news.upto == news.last };
    let step = index.connection.transaction().unwrap();
    step.execute("INSERT INTO unreadable VALUES ('old', 'A secretword', 1)", []).unwrap();
    stand(&step, stands, news.records.last()).unwrap();
    step.commit().unwrap();
    stands
}

/// Whether it is still the file that [`fill`] wrote to.
fn is_old(index: &Index) -> bool {
    index.connection.query_row("SELECT count(*) FROM unreadable", [], |row| row.get::<_, i64>(0)).unwrap()
        == 1
}

/// A space with three commits, and an index that has read them.
fn filled() -> (Place, SqliteStore) {
    let place = Place::new();
    let store = place.store();
    save(&store, "plan", "one", None);
    save(&store, "plan", "two", Some(1));
    save(&store, "teas/zhu", "green", None);
    let (mut index, why) = Index::open(&place.0, &store).unwrap();
    assert_eq!(why, None, "there was none, so nothing was wrong");
    fill(&mut index, &store);
    (place, store)
}

/// The index was thrown away, and says why. Nothing of the old one is left, and the store is as it was.
#[track_caller]
fn is_new(place: &Place, store: &SqliteStore, reason: &str) {
    let before = block_on(store.changed(CommitId(0), 1000)).unwrap();
    let (index, why) = Index::open(&place.0, store).unwrap();
    let why = why.expect("it says nothing");
    assert!(why.contains(reason), "{why}");
    assert!(!is_old(&index), "the old lines are still there");
    assert_eq!(index.stands().unwrap(), Stands { upto: CommitId(0), whole: false });
    drop(index);
    assert_eq!(block_on(store.changed(CommitId(0), 1000)).unwrap(), before);
    assert_eq!(Index::open(&place.0, store).unwrap().1, None, "the new one fits");
}

#[test]
fn a_new_index_answers_nothing_yet_and_is_found_again() {
    let place = Place::new();
    let store = place.store();
    let (index, why) = Index::open(&place.0, &store).unwrap();
    assert_eq!((why, index.stands().unwrap()), (None, Stands { upto: CommitId(0), whole: false }));
    drop(index);
    save(&store, "plan", "one", None);
    let (mut index, why) = Index::open(&place.0, &store).unwrap();
    assert_eq!(why, None, "it has read nothing, so nothing can be wrong");
    let stands = fill(&mut index, &store);
    assert_eq!(stands, Stands { upto: CommitId(1), whole: true });
    drop(index);
    let (index, why) = Index::open(&place.0, &store).unwrap();
    assert_eq!((why, index.stands().unwrap(), is_old(&index)), (None, stands, true));
    #[cfg(unix)]
    for name in ["index.db", "index.db-wal", "index.db-shm"] {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = fs::metadata(place.0.join(name)).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "{name} is for its owner only");
    }
}

/// The server can be killed while it makes the file. What it left is no index, and no damage either.
#[test]
fn an_index_that_was_never_finished_is_none() {
    let place = Place::new();
    let store = place.store();
    for left in [&b""[..], b"half of a file"] {
        fs::write(half(&place.0), left).unwrap();
        assert!(Index::find(&place.0, &store).is_ok_and(|found| found.is_none()));
        let (index, why) = Index::open(&place.0, &store).unwrap();
        assert_eq!((why, index.stands().unwrap()), (None, Stands { upto: CommitId(0), whole: false }));
        assert!(!half(&place.0).exists(), "it took its place");
        drop(index);
        remove(&place.0).unwrap();
    }
}

/// Whoever looks at the place of the index sees none or a whole one, never one that is being made.
#[test]
fn an_index_takes_its_place_when_it_is_whole() {
    let place = Place::new();
    let is_done = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|scope| {
        let look = scope.spawn(|| {
            let mut seen = 0;
            while !is_done.load(std::sync::atomic::Ordering::SeqCst) {
                // The first page of SQLite's file has the mark of the program from byte 68 on.
                let Ok(bytes) = fs::read(place.file()) else { continue };
                assert_eq!(bytes.get(68..72), Some(&b"Find"[..]), "{} bytes", bytes.len());
                seen += 1;
            }
            seen
        });
        for _ in 0..100 {
            drop(Index::anew(&place.0).unwrap());
        }
        is_done.store(true, std::sync::atomic::Ordering::SeqCst);
        assert!(look.join().unwrap() > 0, "nobody looked");
    });
}

/// The witness is asked for as of the place where the index stands, so what came later does not matter.
#[test]
fn an_index_that_is_behind_still_fits() {
    let (place, store) = filled();
    save(&store, "teas/zhu", "white", Some(1));
    rename(&store, "teas/zhu", "old/zhu", 2);
    save(&store, "plan", "three", Some(2));
    let (index, why) = Index::open(&place.0, &store).unwrap();
    assert_eq!((why, is_old(&index)), (None, true));
    // The last thing that was read is a move, whose record is older than the move.
    drop(index);
    rename(&store, "old/zhu", "teas/zhu", 2);
    let (mut index, _) = Index::open(&place.0, &store).unwrap();
    index.connection.execute("DELETE FROM unreadable", []).unwrap();
    assert_eq!(fill(&mut index, &store).upto, CommitId(7));
    drop(index);
    save(&store, "teas/zhu", "black", Some(2));
    let (index, why) = Index::open(&place.0, &store).unwrap();
    assert_eq!((why, is_old(&index)), (None, true));
}

/// Scenario: saved-index: Two spaces are mixed up
#[test]
fn the_index_of_another_space() {
    let (one, _) = filled();
    let other = Place::new();
    let store = other.store();
    for (name, value) in [("a", "1"), ("b", "2"), ("c", "3"), ("d", "4")] {
        save(&store, name, value, None);
    }
    fs::copy(one.file(), other.file()).unwrap();
    is_new(&other, &store, "another");
}

/// Scenario: saved-index: The facts come from an older backup
#[test]
fn the_store_went_back() {
    let (place, store) = filled();
    drop(store);
    fs::remove_file(place.0.join(FACTS)).unwrap();
    let store = place.store();
    save(&store, "plan", "one", None);
    is_new(&place, &store, "older");
}

/// Scenario: saved-index: Another history has as many commits
#[test]
fn a_store_that_went_its_own_way() {
    for (last, value) in [("teas/zhu", "white"), ("teas/ash", "green")] {
        let (place, store) = filled();
        drop(store);
        fs::remove_file(place.0.join(FACTS)).unwrap();
        let store = place.store();
        save(&store, "plan", "one", None);
        save(&store, "plan", "two", Some(1));
        save(&store, last, value, None);
        is_new(&place, &store, "another");
    }
}

/// Scenario: saved-index: A newer program was here
#[test]
fn another_format_and_another_file() {
    for (change, reason) in [
        ("PRAGMA user_version = 99", "format 99"),
        ("PRAGMA user_version = 0", "format 0"),
        ("PRAGMA application_id = 7", "no index"),
        ("DROP TABLE about", "about"),
        ("DELETE FROM about", "no rows"),
        ("UPDATE about SET witness = NULL", "witness"),
        ("UPDATE about SET witness = 'No key'", "witness"),
        ("UPDATE about SET hash = 'x'", "another"),
    ] {
        let (place, store) = filled();
        let other = Connection::open(place.file()).unwrap();
        other.execute_batch(change).unwrap();
        drop(other);
        is_new(&place, &store, reason);
    }
}

/// Scenario: saved-index: Bytes were overwritten
#[test]
fn a_file_that_cannot_be_read() {
    let half = |bytes: Vec<u8>| bytes[..bytes.len() / 2].to_vec();
    let noise = |mut bytes: Vec<u8>| {
        bytes[..8192].fill(0x5a);
        bytes
    };
    type Change = fn(Vec<u8>) -> Vec<u8>;
    let changes: [(Change, &str); 4] = [
        (half, "malformed"),
        (noise, "not a database"),
        (|_| b"A note".to_vec(), ""),
        (|_| Vec::new(), "no index"),
    ];
    for (change, reason) in changes {
        let (place, store) = filled();
        fs::write(place.file(), change(fs::read(place.file()).unwrap())).unwrap();
        is_new(&place, &store, reason);
    }
}

/// SQLite does not notice all damage by itself, so someone looks for it.
#[test]
fn damage_inside_is_found() {
    let (place, store) = filled();
    assert_eq!(damage(&place.0).unwrap(), None);
    let connection = Connection::open(place.file()).unwrap();
    let page: u32 = connection
        .query_row("SELECT rootpage FROM sqlite_schema WHERE name = 'links_by_wanted'", [], |row| row.get(0))
        .unwrap();
    drop(connection);
    let mut bytes = fs::read(place.file()).unwrap();
    let end = page as usize * 4096;
    bytes[end - 4096..end].fill(0x5a);
    fs::write(place.file(), bytes).unwrap();
    let (index, why) = Index::open(&place.0, &store).unwrap();
    assert!(why.is_none() && is_old(&index), "nobody notices it at the door");
    drop(index);
    assert!(damage(&place.0).unwrap().is_some());
}

#[cfg(unix)]
#[test]
fn a_link_is_removed_and_never_followed() {
    for name in ["index.db", "index.db-wal", "index.db-shm"] {
        let (place, store) = filled();
        let target = place.0.join("precious");
        fs::copy(place.file(), &target).unwrap();
        let before = fs::read(&target).unwrap();
        let link = place.0.join(name);
        let _ = fs::remove_file(&link);
        std::os::unix::fs::symlink(&target, &link).unwrap();
        is_new(&place, &store, "link");
        assert_eq!(fs::read(&target).unwrap(), before, "{name}");
        assert!(!fs::symlink_metadata(place.file()).unwrap().is_symlink());
    }
}

/// Someone deleted the file and left its log, which holds all that was written.
#[test]
fn a_log_without_its_file_is_not_read() {
    let place = Place::new();
    let store = place.store();
    save(&store, "plan", "one", None);
    let (mut index, _) = Index::open(&place.0, &store).unwrap();
    fill(&mut index, &store);
    let log = place.0.join("index.db-wal");
    let kept = fs::read(&log).unwrap();
    assert!(!kept.is_empty());
    drop(index);
    fs::remove_file(place.file()).unwrap();
    fs::write(&log, kept).unwrap();
    let (index, _) = Index::open(&place.0, &store).unwrap();
    assert!(!is_old(&index));
}

/// It may work again in a moment, and what is there may be good. So nothing is removed for this.
#[cfg(unix)]
#[test]
fn a_file_that_may_not_be_opened_stays() {
    use std::os::unix::fs::PermissionsExt as _;
    let (place, store) = filled();
    fs::set_permissions(place.file(), fs::Permissions::from_mode(0o000)).unwrap();
    // Whoever may read everything cannot see this.
    if fs::read(place.file()).is_err() {
        assert!(Index::open(&place.0, &store).is_err());
    }
    fs::set_permissions(place.file(), fs::Permissions::from_mode(0o600)).unwrap();
    assert!(is_old(&Index::open(&place.0, &store).unwrap().0));
    let place = Place::new();
    fs::create_dir(place.file()).unwrap();
    fs::write(place.file().join("mine"), "x").unwrap();
    assert!(Index::open(&place.0, &place.store()).is_err());
    assert!(place.file().join("mine").exists(), "a folder of somebody is not ours to delete");
}
