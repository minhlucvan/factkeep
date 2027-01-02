use std::fs;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::*;
use crate::index::file::{Index, damage};
use crate::index::files::{FileWords, ReadFiles};
use crate::index::take::tests::{Shelf, fill, key, open, page, picture};
use crate::index::words::Asked;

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
    follow_with(shelf, Arc::new(|_| FileWords::Read(Vec::new())))
}

fn follow_with(shelf: &Shelf, files: ReadFiles) -> (Follower, Said) {
    let said = Said::default();
    let to = said.clone();
    let say = move |what: &str| to.0.lock().unwrap().push(what.to_owned());
    (Follower::start(Bell::default(), shelf.folder.clone(), shelf.clone(), files, say).unwrap(), said)
}

/// How far the pages are that someone gets who waits for this commit.
fn upto(follower: &Follower, goal: CommitId) -> Result<CommitId, Behind> {
    follower.wait(goal, NEVER).map(|known| known.upto)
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
    for round in 0..40 {
        shelf.save("teas/ash", page("Ash", &format!("word{round}")));
        let goal = shelf.last();
        // Nobody wakes it here. Whoever waits does.
        assert_eq!(upto(&follower, goal), Ok(goal));
        let asked = Asked::read(&format!("word{round}"));
        let (known, (found, _)) = follower.ask(goal, NEVER, |index| index.having(&asked)).unwrap();
        assert_eq!((known.upto, found.len()), (goal, 1), "round {round}");
        assert_eq!(known.pages[&key("teas/ash")].version.0, round + 1);
    }
    drop(follower);
    assert_eq!(said.all(), Vec::<String>::new());
    is_right(&shelf);
}

#[test]
fn a_wake_is_enough_to_begin() {
    let shelf = Shelf::new();
    let (follower, _) = follow(&shelf);
    assert_eq!(upto(&follower, CommitId(0)), Ok(CommitId(0)), "an empty space is whole");
    shelf.save("teas/ash", page("Ash", "leaf"));
    Bell(Arc::clone(&follower.shared)).ring();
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
    assert_eq!(upto(&follower, CommitId(1)), Ok(CommitId(1)));
    // A commit that never comes is like one that takes very long.
    let behind = follower.wait(CommitId(9), Duration::from_millis(50)).err().unwrap();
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
    let decision = factkeep_contract::Review::decision_key(&key("teas/ash"));
    // The disk is away before the commits it would read exist, so no fast follower can read them first.
    shelf.away.store(true, Ordering::SeqCst);
    shelf.save("teas/ash", page("Ash", "leaf"));
    shelf.save(decision.as_str(), page("No decision", "x"));
    for _ in 0..3 {
        let behind = follower.wait(CommitId(2), NEVER).err().unwrap();
        assert!(behind.why.as_deref().is_some_and(|why| why.contains("the disk is away")), "{behind:?}");
    }
    // Now it is over, and the trouble of before refuses nobody.
    shelf.away.store(false, Ordering::SeqCst);
    assert_eq!(upto(&follower, CommitId(2)), Ok(CommitId(2)));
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
    // It lasts until here. A single one could be over before anybody asks, because the index also looks by itself.
    shelf.panics.store(false, Ordering::SeqCst);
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
    let follower = Follower { shared: Arc::default(), folder: PathBuf::new(), thread: None };
    let upto = CommitId(5);
    follower.shared.change(|state| state.stands = Stands { upto, whole: false });
    // It has read as far, but a page of before that changed since is missing.
    assert!(follower.wait(CommitId(3), Duration::from_millis(20)).is_err());
    follower.shared.change(|state| state.stands = Stands { upto, whole: true });
    assert_eq!(follower.wait(CommitId(3), Duration::ZERO).map(|_| ()), Ok(()));
}

/// Whoever reads lines and words together never gets those of two moments, however fast others save.
#[test]
fn an_answer_is_of_one_moment() {
    let shelf = Shelf::new();
    let (follower, _) = follow(&shelf);
    let asked = Asked::read("now");
    shelf.save("p0", page("P", "now"));
    std::thread::scope(|scope| {
        let writer = scope.spawn(|| {
            for at in 1..200 {
                // The word goes from page to page, and each page gets a new version with it.
                shelf.save(&format!("p{}", at % 7), page(&format!("now {at}"), "now"));
                shelf.save(&format!("p{}", at % 7), page(&format!("then {at}"), "then"));
            }
        });
        let mut looks = 0;
        while !writer.is_finished() || looks == 0 {
            let (known, (found, _)) =
                follower.ask(shelf.last(), NEVER, |index| index.having(&asked)).unwrap();
            let says =
                known.pages.iter().filter(|(_, line)| line.title.starts_with("now") || line.title == "P");
            assert_eq!(found, says.map(|(key, _)| key.clone()).collect(), "at {:?}", known.upto);
            looks += 1;
        }
    });
}

/// The file is ahead of memory for a moment. Here that moment does not end.
#[test]
fn lines_and_words_are_never_of_two_moments() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Ash", "leaf"));
    let (mut follower, _) = follow(&shelf);
    follower.wait(CommitId(1), NEVER).unwrap();
    follower.shared.change(|state| state.stop = true);
    follower.thread.take().unwrap().join().unwrap();
    let find = |word: &str| {
        let found =
            follower.ask(CommitId(1), Duration::from_millis(50), |index| index.having(&Asked::read(word)));
        found.map(|(_, (keys, _))| keys.len())
    };
    assert_eq!(find("leaf"), Ok(1));
    shelf.save("teas/ash", page("Ash", "bark"));
    fill(&mut open(&shelf.folder, &shelf), &shelf, 500);
    assert!(find("bark").is_err() && find("leaf").is_err(), "the lines are still those of before");
}

/// A new file takes the place of the one that someone is just reading.
#[test]
fn nobody_goes_on_with_a_file_that_was_thrown_away() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Ash", "leaf"));
    let (follower, said) = follow(&shelf);
    let goal = shelf.last();
    let find = |meanwhile: &dyn Fn()| {
        let ask = |index: &Index| {
            meanwhile();
            index.having(&Asked::read("leaf"))
        };
        follower.ask(goal, NEVER, ask).unwrap().1.0.len()
    };
    let readers = || follower.shared.lock().readers.len();
    assert_eq!((find(&|| ()), readers()), (1, 1));
    let anew = || {
        follower.shared.change(|state| state.broken = Some("on purpose".into()));
        said.soon("on purpose");
        let until = Instant::now() + NEVER;
        while follower.shared.lock().stands.upto < goal
            || !follower.shared.lock().known.pages.contains_key(&key("teas/ash"))
        {
            assert!(Instant::now() < until, "it is not built");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    assert_eq!(find(&anew), 1);
    assert_eq!(readers(), 0, "who had the old file open would answer from it again");
    assert_eq!((find(&|| ()), readers()), (1, 1));
}

/// Scenario: saved-index: Bytes were overwritten
#[test]
fn what_a_reader_finds_broken_is_built_anew_and_the_answer_comes() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Ash", "leaf"));
    let (follower, said) = follow(&shelf);
    let goal = shelf.last();
    follower.wait(goal, NEVER).unwrap();
    let writer = rusqlite::Connection::open(shelf.folder.join("index.db")).unwrap();
    writer.execute("UPDATE things SET key = '' WHERE key = 'teas/ash'", []).unwrap();
    // An open connection keeps the log beside the index open too, and Windows then lets no one remove it.
    drop(writer);
    let (_, (found, _)) = follower.ask(goal, NEVER, |index| index.having(&Asked::read("leaf"))).unwrap();
    assert_eq!(found.into_iter().collect::<Vec<_>>(), [key("teas/ash")]);
    assert_eq!(said.all().iter().filter(|said| said.contains("built anew")).count(), 1, "{:?}", said.all());
}

/// A page with a text file of this name. What it says comes from whoever reads it.
fn with_file(name: &str) -> factkeep_contract::Fact {
    use factkeep_contract::{Artifact, Body, Bytes, Fact, File, Kind, Status};
    let bytes = Bytes::Base64(String::new());
    let body = Body::File(File { name: name.into(), media: "text/plain".into(), bytes });
    let page = Artifact {
        title: "A file".into(),
        body,
        cites: Vec::new(),
        from_file: None,
        trashed: false,
        asks: None,
    };
    Fact::new(page.to_value(), Kind::Derived, Status::Proposed)
}

fn line(says: &str) -> Vec<factkeep_app::FileLine> {
    vec![factkeep_app::FileLine { file: None, at: "line 1".into(), says: says.into() }]
}

/// Which pages have a word now, and how many still have files to read.
fn has(follower: &Follower, goal: CommitId, word: &str) -> (Vec<String>, usize) {
    let ask = |index: &Index| Ok((index.having(&Asked::read(word))?.0, index.files_wait()?));
    let (_, (keys, wait)) = follower.ask(goal, NEVER, ask).unwrap();
    (keys.iter().map(ToString::to_string).collect(), wait)
}

#[track_caller]
fn soon(what: &str, is_so: impl Fn() -> bool) {
    let until = Instant::now() + NEVER;
    while !is_so() {
        assert!(Instant::now() < until, "{what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Scenario: file-views: Words in a file
#[test]
fn a_search_does_not_wait_for_a_file_and_says_so() {
    let shelf = Shelf::new();
    shelf.save("a/file", with_file("tea.txt"));
    let gate = Arc::new(Mutex::new(()));
    let closed = gate.lock().unwrap();
    let held = Arc::clone(&gate);
    let read = move |_: &str| {
        drop(held.lock());
        FileWords::Read(line("oolong 1200"))
    };
    let (follower, _) = follow_with(&shelf, Arc::new(read));
    // If this test fails, the file is let go before the follower waits for it.
    let closed = closed;
    assert_eq!(has(&follower, shelf.last(), "oolong"), (vec![], 1));
    // What is saved meanwhile is found, although the file is still being read.
    shelf.save("b/page", page("Ash", "leaf"));
    assert_eq!(has(&follower, shelf.last(), "leaf"), (vec!["b/page".into()], 1));
    drop(closed);
    let goal = shelf.last();
    soon("the file was never read", || has(&follower, goal, "x").1 == 0);
    for (word, is_there) in [("oolong", true), ("olon", true), ("120", true), ("200", false), ("file", true)]
    {
        assert_eq!(has(&follower, goal, word).0, if is_there { vec!["a/file"] } else { vec![] }, "{word}");
    }
    let asked = Asked::read("oolong");
    let lines = |index: &Index| index.lines_in_files([key("a/file"), key("b/page")].iter(), &asked);
    let (_, lines) = follower.ask(goal, NEVER, lines).unwrap();
    assert!(matches!(&lines[..], [Some((_, says)), None] if says == "oolong 1200"));
}

/// Scenario: file-views: The file changed or went away
#[test]
fn words_of_a_file_that_is_gone_are_not_written() {
    let shelf = Shelf::new();
    shelf.save("a/file", with_file("old.txt"));
    let (gate, begun) = (Arc::new(Mutex::new(())), Arc::new(std::sync::atomic::AtomicBool::new(false)));
    let closed = gate.lock().unwrap();
    let (held, began) = (Arc::clone(&gate), Arc::clone(&begun));
    let read = move |files: &str| {
        began.store(true, Ordering::SeqCst);
        drop(held.lock());
        FileWords::Read(line(if files.contains("old.txt") { "oolong" } else { "sencha" }))
    };
    let (follower, said) = follow_with(&shelf, Arc::new(read));
    let closed = closed;
    soon("nobody read it", || begun.load(Ordering::SeqCst));
    shelf.save("a/file", with_file("new.txt"));
    let goal = shelf.last();
    follower.wait(goal, NEVER).unwrap();
    drop(closed);
    soon("the new file was never read", || has(&follower, goal, "sencha").0 == ["a/file"]);
    assert_eq!(has(&follower, goal, "oolong"), (vec![], 0));
    assert_eq!(said.all(), Vec::<String>::new(), "it was not even built anew");
}

/// Scenario: file-views: The file changed or went away
#[test]
fn a_page_in_place_of_a_file_keeps_its_own_words() {
    let shelf = Shelf::new();
    shelf.save("a/file", with_file("old.txt"));
    let (gate, begun) = (Arc::new(Mutex::new(())), Arc::new(std::sync::atomic::AtomicBool::new(false)));
    let closed = gate.lock().unwrap();
    let (held, began) = (Arc::clone(&gate), Arc::clone(&begun));
    let read = move |files: &str| {
        began.store(true, Ordering::SeqCst);
        drop(held.lock());
        FileWords::Read(line(if files.contains("old.txt") { "oolong" } else { "sencha" }))
    };
    let (follower, _) = follow_with(&shelf, Arc::new(read));
    let closed = closed;
    soon("nobody read it", || begun.load(Ordering::SeqCst));
    shelf.save("a/file", page("Ash", "leaf"));
    let goal = shelf.last();
    assert_eq!(has(&follower, goal, "leaf"), (vec!["a/file".into()], 0), "no file waits any more");
    drop(closed);
    // Files are read one after the other, so the first is through when the second is found.
    shelf.save("b/file", with_file("new.txt"));
    let goal = shelf.last();
    soon("the second file was never read", || has(&follower, goal, "sencha").0 == ["b/file"]);
    assert_eq!(has(&follower, goal, "leaf").0, ["a/file"]);
    assert_eq!(has(&follower, goal, "oolong").0, Vec::<String>::new());
}

/// Scenario: file-views: Too large, locked or damaged
#[test]
fn a_file_that_nobody_can_read_is_told_and_given_up() {
    let shelf = Shelf::new();
    shelf.save("a/away", with_file("away.txt"));
    shelf.save("b/panic", with_file("panic.txt"));
    shelf.save("c/good", with_file("good.txt"));
    let read = |files: &str| {
        assert!(!files.contains("panic.txt"), "a mistake of ours");
        if files.contains("away.txt") {
            FileWords::Away("not here".into())
        } else {
            FileWords::Read(line("oolong"))
        }
    };
    let (follower, said) = follow_with(&shelf, Arc::new(read));
    let goal = shelf.last();
    soon("it never ends", || has(&follower, goal, "x").1 == 0);
    assert_eq!(has(&follower, goal, "oolong").0, ["c/good"]);
    assert_eq!(has(&follower, goal, "away").0, ["a/away"], "the page itself is found");
    assert!(said.all().iter().any(|said| said.contains("not here")), "{:?}", said.all());
}
