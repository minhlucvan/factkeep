use std::fs;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::*;
use crate::index::file::{Index, damage};
use crate::index::take::tests::{Shelf, open, page, picture};

/// Ends a test that would never end. How long something takes is not what these tests ask.
const NEVER: Duration = Duration::from_secs(20);

/// What was said, for the log.
#[derive(Clone, Default)]
struct Said(Arc<Mutex<Vec<String>>>);

impl Said {
    fn all(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }

    #[track_caller]
    fn soon(&self, what: &str) {
        let until = Instant::now() + NEVER;
        while !self.all().iter().any(|said| said.contains(what)) {
            assert!(Instant::now() < until, "nobody said `{what}`, only {:?}", self.all());
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

fn follow(shelf: &Shelf) -> (Follower, Said) {
    let said = Said::default();
    let to = said.clone();
    let say = move |what: &str| to.0.lock().unwrap().push(what.to_owned());
    (Follower::start(shelf.folder.clone(), shelf.clone(), say).unwrap(), said)
}

/// What the index in the folder of the space says. Whoever wrote it has stopped.
#[track_caller]
fn is_right(shelf: &Shelf) {
    assert_eq!(picture(&open(&shelf.folder, shelf)), picture(&shelf.fresh(500).0));
}

/// Scenario: saved-index: A program follows without a number
#[test]
fn whoever_waits_finds_what_was_saved_before() {
    let shelf = Shelf::new();
    let (follower, said) = follow(&shelf);
    let look = || rusqlite::Connection::open(shelf.folder.join("index.db")).unwrap();
    for round in 0..40 {
        shelf.save("teas/ash", page("Ash", &format!("word{round}")));
        let goal = shelf.last();
        // Nobody wakes it here. Whoever waits does.
        assert_eq!(follower.wait(goal, NEVER), Ok(goal));
        let query = "SELECT count(*) FROM words WHERE words MATCH ?1";
        let found = look().query_row(query, [format!("word{round}")], |row| row.get::<_, i64>(0));
        assert_eq!(found, Ok(1), "round {round}");
    }
    drop(follower);
    assert_eq!(said.all(), Vec::<String>::new());
    is_right(&shelf);
}

#[test]
fn a_wake_is_enough_to_begin() {
    let shelf = Shelf::new();
    let (follower, _) = follow(&shelf);
    assert_eq!(follower.wait(CommitId(0), NEVER), Ok(CommitId(0)), "an empty space is whole");
    shelf.save("teas/ash", page("Ash", "leaf"));
    follower.wake();
    // It would look by itself after a while, and that does not count.
    let until = Instant::now() + LOOK / 2;
    while follower.upto() < CommitId(1) {
        assert!(Instant::now() < until, "nobody looked");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Scenario: saved-index: A large space is built
#[test]
fn whoever_cannot_wait_so_long_is_told_how_far_it_is() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Ash", "leaf"));
    let (follower, _) = follow(&shelf);
    assert_eq!(follower.wait(CommitId(1), NEVER), Ok(CommitId(1)));
    // A commit that never comes is like one that takes very long.
    let behind = follower.wait(CommitId(9), Duration::from_millis(50)).unwrap_err();
    assert_eq!(behind, Behind { upto: CommitId(1), last: CommitId(9), why: None });
}

/// Scenario: saved-index: The server is killed while it follows
#[test]
fn it_goes_on_from_where_it_was() {
    let shelf = Shelf::new();
    (0..5).for_each(|at| shelf.save(&format!("p{at}"), page("Tea", "leaf")));
    let (follower, _) = follow(&shelf);
    follower.wait(CommitId(5), NEVER).unwrap();
    drop(follower);
    shelf.save("p5", page("Tea", "bark"));
    shelf.asked.lock().unwrap().clear();
    let (follower, said) = follow(&shelf);
    follower.wait(CommitId(6), NEVER).unwrap();
    drop(follower);
    assert_eq!(shelf.asked.lock().unwrap()[0], CommitId(5), "it read what it had");
    assert_eq!(said.all(), Vec::<String>::new());
    is_right(&shelf);
}

/// Scenario: saved-index: The disk refuses the index
#[test]
fn an_error_is_told_and_tried_again() {
    let shelf = Shelf::new();
    let (follower, said) = follow(&shelf);
    follower.wait(CommitId(0), NEVER).unwrap();
    let decision = factkeep_contract::Review::decision_key(&crate::index::take::tests::key("teas/ash"));
    shelf.save("teas/ash", page("Ash", "leaf"));
    shelf.save(decision.as_str(), page("No decision", "x"));
    for _ in 0..3 {
        shelf.no_history.store(true, Ordering::SeqCst);
        let behind = follower.wait(CommitId(2), NEVER).unwrap_err();
        assert!(behind.why.as_deref().is_some_and(|why| why.contains("the disk is away")), "{behind:?}");
    }
    // Now it is over, and the trouble of before refuses nobody.
    assert_eq!(follower.wait(CommitId(2), NEVER), Ok(CommitId(2)));
    let said = said.all();
    assert!(said.len() == 1 && said[0].contains("the disk is away"), "once is enough: {said:?}");
}

#[test]
fn a_mistake_of_ours_is_told_and_does_not_end_it() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Ash", "leaf"));
    let (follower, said) = follow(&shelf);
    follower.wait(CommitId(1), NEVER).unwrap();
    shelf.panics.store(true, Ordering::SeqCst);
    shelf.save("teas/ash", page("Ash", "bark"));
    assert!(follower.wait(CommitId(2), NEVER).is_err());
    said.soon("a mistake of ours");
    let until = Instant::now() + NEVER;
    while follower.wait(CommitId(2), NEVER).is_err() {
        assert!(Instant::now() < until, "it is gone");
    }
    drop(follower);
    is_right(&shelf);
}

/// Scenario: saved-index: Bytes were overwritten
#[test]
fn damage_is_found_beside_the_work_and_mended() {
    let shelf = Shelf::new();
    for at in 0..300 {
        shelf.save(&format!("teas/t{at}"), page(&format!("Tea {at}"), &format!("leaf{at} [[Oak {at}]]")));
    }
    let (follower, _) = follow(&shelf);
    let goal = shelf.last();
    follower.wait(goal, NEVER).unwrap();
    drop(follower);
    let file = shelf.folder.join("index.db");
    let mut bytes = fs::read(&file).unwrap();
    let middle = bytes.len() / 2 / 4096 * 4096;
    bytes[middle..middle + 4096].fill(0x5a);
    fs::write(&file, bytes).unwrap();
    assert!(damage(&shelf.folder).unwrap().is_some(), "the test damages nothing");
    let (follower, said) = follow(&shelf);
    said.soon("built anew");
    let until = Instant::now() + NEVER;
    while follower.wait(goal, NEVER).is_err() {
        assert!(Instant::now() < until, "it is not built");
    }
    drop(follower);
    assert_eq!(damage(&shelf.folder).unwrap(), None);
    assert_eq!(said.all().len(), 1, "{:?}", said.all());
    is_right(&shelf);
}

/// Scenario: saved-index: The facts come from an older backup
#[test]
fn an_index_that_does_not_fit_is_built_anew_and_that_is_told() {
    let (shelf, other) = (Shelf::new(), Shelf::new());
    shelf.save("teas/ash", page("Ash", "leaf"));
    other.save("teas/elm", page("Elm", "secretword"));
    drop(follow(&other).0.wait(CommitId(1), NEVER));
    let (follower, _) = follow(&other);
    follower.wait(CommitId(1), NEVER).unwrap();
    drop(follower);
    drop(Index::open(&other.folder, &other).unwrap());
    fs::copy(other.folder.join("index.db"), shelf.folder.join("index.db")).unwrap();
    let (follower, said) = follow(&shelf);
    follower.wait(CommitId(1), NEVER).unwrap();
    drop(follower);
    said.soon("another store");
    is_right(&shelf);
}

/// Scenario: saved-index: The server is killed while it builds
#[test]
fn what_is_not_whole_answers_nothing() {
    let follower = Follower { shared: Arc::default(), thread: None };
    let upto = CommitId(5);
    follower.shared.change(|state| state.stands = Stands { upto, whole: false });
    // It has read as far, but a page of before that changed since is missing.
    assert!(follower.wait(CommitId(3), Duration::from_millis(20)).is_err());
    follower.shared.change(|state| state.stands = Stands { upto, whole: true });
    assert_eq!(follower.wait(CommitId(3), Duration::ZERO), Ok(upto));
}
