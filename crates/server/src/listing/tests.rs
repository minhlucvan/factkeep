use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use factkeep_contract::{Act, Changed, Clock, Committed, Expected, Fact, Kind, Page, StoreError, Write};
use factkeep_store_sqlite::SqliteStore;

use super::*;
use crate::api::lists::PART;

/// Ends a test that would never end. How long something takes is not what these tests ask.
const NEVER: Duration = Duration::from_secs(20);

#[test]
fn a_draft_is_in_no_list() {
    for (key, listed) in [
        ("sys/drafts/may/1", false),
        ("sys", false),
        ("teas/collection.views", false),
        ("system/x", true),
        ("teas/sys/x", true),
        ("teas", true),
    ] {
        assert_eq!(is_listed(&Key::parse(key).unwrap()), listed, "{key}");
    }
}

/// A store that fails when it is told to.
struct Shelf {
    store: SqliteStore,
    /// The next question for a history fails.
    no_history: AtomicBool,
    /// So many questions for what changed are answered, and the one after them fails.
    changed_until: AtomicUsize,
    /// The most histories that one question asked for.
    most_histories: AtomicUsize,
    /// This one cannot be read any more.
    torn: Mutex<Option<Key>>,
    /// What someone else does right after the next answer about what changed.
    meanwhile: Mutex<Option<Meanwhile>>,
    folder: std::path::PathBuf,
}

type Meanwhile = Box<dyn FnOnce(&Shelf) + Send>;

impl Shelf {
    fn new() -> Self {
        let folder =
            std::env::temp_dir().join(format!("factkeep-listing-{}", crate::keys::random().unwrap()));
        std::fs::create_dir(&folder).unwrap();
        let clock: Clock = std::sync::Arc::new(|| "2026-12-27T09:30:00Z".parse().unwrap());
        Self {
            store: SqliteStore::open(&folder.join("facts.db"), clock).unwrap(),
            no_history: AtomicBool::new(false),
            changed_until: AtomicUsize::new(usize::MAX),
            most_histories: AtomicUsize::new(0),
            torn: Mutex::default(),
            meanwhile: Mutex::default(),
            folder,
        }
    }

    fn last(&self) -> CommitId {
        block_on(self.store.changed(CommitId(0), 1)).unwrap().last
    }

    fn write(&self, writes: Vec<(Key, Fact)>) {
        let keys: Vec<Key> = writes.iter().map(|(key, _)| key.clone()).collect();
        let now = block_on(self.store.get_many(&keys, At::Latest)).unwrap();
        let seen = |(key, now): (Key, Option<Record>)| Expected { key, version: now.map(|now| now.version) };
        let seen = keys.into_iter().zip(now).map(seen).collect();
        let writes = writes.into_iter().map(|(key, fact)| Write::new(key, fact)).collect();
        let ana = Author { person: Some("people/ana".into()), ..Author::default() };
        block_on(self.store.commit(writes, seen, ana)).unwrap();
    }

    fn save(&self, name: &str, title: &str) {
        self.write(vec![(key(name), page(title))]);
    }

    /// Moves a page, with what people decided about it.
    fn go(&self, from: &str, to: &str) {
        let both = [(key(from), key(to)), (Review::decision_key(&key(from)), Review::decision_key(&key(to)))];
        let (mut writes, mut seen) = (Vec::new(), Vec::new());
        for (from, to) in both {
            let now =
                block_on(self.store.get_many(std::slice::from_ref(&from), At::Latest)).unwrap().remove(0);
            let Some(page) = now.filter(|page| page.key == from) else { continue };
            writes.push(Write::new(to.clone(), page.fact).moved_from(from.clone()));
            seen.push(Expected { key: from, version: Some(page.version) });
            seen.push(Expected { key: to, version: None });
        }
        block_on(self.store.commit(writes, seen, Author::default())).unwrap();
    }

    /// Writes a new page at an address that another one left.
    fn anew(&self, name: &str, fact: Fact) {
        let seen = vec![Expected { key: key(name), version: None }];
        let ana = Author { person: Some("people/ana".into()), ..Author::default() };
        block_on(self.store.commit(vec![Write::new(key(name), fact).anew()], seen, ana)).unwrap();
    }

    fn approve(&self, name: &str) {
        let now = block_on(self.store.get_many(&[key(name)], At::Latest)).unwrap().remove(0).unwrap();
        let review = Review { act: Act::Approve, at: None, by: "people/ana".into(), seal: None };
        let mut fact = Fact::new(review.to_value(), Kind::Asserted, Status::Supported);
        fact.rests_on = vec![Dependency { key: now.key.clone(), version: now.version }];
        let decision = Review::decision_key(&now.key);
        let there = block_on(self.store.get_many(std::slice::from_ref(&decision), At::Latest)).unwrap();
        match &there[0] {
            Some(left) if left.key != decision => self.anew(decision.as_str(), fact),
            _ => self.write(vec![(decision, fact)]),
        }
    }
}

impl Drop for Shelf {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

impl Store for Shelf {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.store.get_many(keys, at).await
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.most_histories.fetch_max(keys.len(), Ordering::SeqCst);
        if self.no_history.swap(false, Ordering::SeqCst) {
            return Err(StoreError::Backend("the disk is away".into()));
        }
        self.store.history(keys, at).await
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.store.scan(scope, page, at).await
    }

    async fn commit(&self, _: Vec<Write>, _: Vec<Expected>, _: Author) -> Result<Committed, StoreError> {
        unreachable!("a list writes nothing")
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        let left =
            self.changed_until.try_update(Ordering::SeqCst, Ordering::SeqCst, |left| left.checked_sub(1));
        if left.is_err() {
            self.changed_until.store(usize::MAX, Ordering::SeqCst);
            return Err(StoreError::Backend("the disk is away".into()));
        }
        let mut changed = self.store.changed(after, limit).await;
        if let (Ok(changed), Some(torn)) = (&mut changed, &*self.torn.lock().unwrap()) {
            let before = changed.records.len();
            changed.records.retain(|record| record.key != *torn);
            if changed.records.len() < before {
                changed.unreadable.push(Unreadable { key: torn.clone(), problem: "it is torn".into() });
            }
        }
        let meanwhile = self.meanwhile.lock().unwrap().take();
        if let Some(write) = meanwhile {
            write(self);
        }
        changed
    }
}

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn page(title: &str) -> Fact {
    let body = Body::Markdown("Text".into());
    let page = Artifact { title: title.into(), body, cites: Vec::new(), from_file: None, trashed: false };
    Fact::new(page.to_value(), Kind::Asserted, Status::Proposed)
}

/// Each page with its title, and with what the list says of its approval.
fn told(known: &Known) -> Vec<String> {
    let told = known.pages.iter().map(|(key, line)| {
        let line = json!(line.told());
        format!("{key}: {} {}", line["title"], line["checked"])
    });
    told.collect()
}

fn titles(listing: &Listing, shelf: &Shelf) -> Vec<String> {
    let titles = |known: &Known| known.pages.values().map(|line| line.title.clone()).collect();
    titles(&listing.upto(shelf, shelf.last()).unwrap())
}

fn soon<T>(from: &Receiver<T>, what: &str) -> T {
    from.recv_timeout(NEVER).unwrap_or_else(|_| panic!("{what} waits for the reader that is held"))
}

/// The first test of this change. A search takes its time, and meanwhile someone opens a page. It does not matter whether
/// someone saved something in between.
#[test]
fn a_held_reader_holds_up_neither_readers_nor_news() {
    let (shelf, listing) = (Shelf::new(), Listing::default());
    shelf.save("teas/ash", "Ash");
    let (inside, is_inside) = channel();
    let (go_on, may_go_on) = channel::<()>();
    let (done, is_done) = channel();
    thread::scope(|scope| {
        let (shelf, listing) = (&shelf, &listing);
        // It ends with this closure, also if something fails here. Then the held reader is let go.
        let go_on = go_on;
        let held = scope.spawn(move || {
            let search = |known: &Known| {
                inside.send(()).unwrap();
                // If the test fails, the other end is gone, and this goes on too.
                let _ = may_go_on.recv();
                told(known).len()
            };
            search(&listing.upto(shelf, shelf.last()).unwrap())
        });
        soon(&is_inside, "the first reader");
        let second = done.clone();
        scope.spawn(move || second.send(titles(listing, shelf)));
        assert_eq!(soon(&is_done, "a second reader"), ["Ash"]);
        shelf.save("teas/elm", "Elm");
        scope.spawn(move || done.send(titles(listing, shelf)));
        assert_eq!(soon(&is_done, "whoever saved"), ["Ash", "Elm"]);
        go_on.send(()).unwrap();
        assert_eq!(held.join().unwrap(), 1, "a reader sees one moment from its beginning to its end");
    });
}

/// Readers come without a pause, and each page is in the next answer to the person who saved it.
#[test]
fn whoever_saves_finds_it_among_many_readers() {
    let (shelf, listing, ends) = (Shelf::new(), Listing::default(), AtomicBool::new(false));
    let read = AtomicUsize::new(0);
    thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                let mut before = 0;
                while !ends.load(Ordering::SeqCst) {
                    let now = titles(&listing, &shelf).len();
                    assert!(now >= before, "a later answer knows less: {now} after {before}");
                    before = now;
                    read.fetch_add(1, Ordering::SeqCst);
                }
            });
        }
        // If something fails here, the readers must end too.
        let saved = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for at in 0..60 {
                shelf.save(&format!("teas/t{at:02}"), &format!("Tea {at:02}"));
                assert_eq!(titles(&listing, &shelf).last(), Some(&format!("Tea {at:02}")));
            }
        }));
        ends.store(true, Ordering::SeqCst);
        saved.unwrap();
    });
    assert!(read.load(Ordering::SeqCst) > 0);
}

/// An error on the way is told, and the next answer is the one that a list gives that never failed.
#[test]
fn an_error_leaves_no_half() {
    let shelf = Shelf::new();
    // More than one question for what changed.
    shelf.write((0..PART + 20).map(|at| (key(&format!("many/p{at:04}")), page("Many"))).collect());
    shelf.save("price", "Price");
    let mut report = page("Report");
    report.rests_on = vec![Dependency { key: key("price"), version: Version(1) }];
    shelf.write(vec![(key("report"), report)]);
    shelf.approve("report");
    let good =
        |shelf: &Shelf| Listing::default().upto(shelf, shelf.last()).map(|known| told(&known)).unwrap();
    let look = |listing: &Listing| listing.upto(&shelf, shelf.last()).map(|known| told(&known));
    let first = good(&shelf);
    assert!(first.last().unwrap().contains(r#""look":false"#), "{:?}", first.last());

    let fail_history = || shelf.no_history.store(true, Ordering::SeqCst);
    let fail_changed = |after: usize| shelf.changed_until.store(after, Ordering::SeqCst);
    for fail in [&fail_history as &dyn Fn(), &|| fail_changed(0), &|| fail_changed(1)] {
        let listing = Listing::default();
        fail();
        assert!(look(&listing).is_err());
        assert_eq!(look(&listing).unwrap(), first);
    }

    // The price changes, and with it what the list says of the report. The error comes after the price was read.
    let listing = Listing::default();
    assert_eq!(look(&listing).unwrap(), first);
    shelf.save("price", "Another price");
    assert_eq!(
        block_on(shelf.store.get_many(&[key("price")], At::Latest)).unwrap()[0].as_ref().unwrap().version,
        Version(2)
    );
    shelf.write((0..PART + 20).map(|at| (key(&format!("many/p{at:04}")), page("More"))).collect());
    shelf.save("last", "Last");
    fail_changed(1);
    assert!(look(&listing).is_err());
    let after = good(&shelf);
    assert!(after.last().unwrap().contains(r#""look":true"#), "{:?}", after.last());
    assert_eq!(look(&listing).unwrap(), after);
}

/// The news can take long to read. Whoever needs none of them does not wait for the one who reads them.
#[test]
fn whoever_needs_no_news_does_not_wait_for_them() {
    let (shelf, listing) = (Shelf::new(), Listing::default());
    shelf.save("teas/ash", "Ash");
    assert_eq!(titles(&listing, &shelf), ["Ash"]);
    let (done, is_done) = channel();
    thread::scope(|scope| {
        let (shelf, listing) = (&shelf, &listing);
        // It goes away with this closure, also if something fails here. Then the reader is let go.
        let _reads_news = listing.follower();
        scope.spawn(move || done.send(titles(listing, shelf)));
        assert_eq!(soon(&is_done, "a reader"), ["Ash"]);
    });
}

/// Whoever breaks while taking in the news may leave half of something, and nobody may ever answer from that.
#[test]
fn a_break_in_the_middle_begins_anew() {
    let (shelf, listing) = (Shelf::new(), Listing::default());
    shelf.save("teas/ash", "Ash");
    let broken = thread::scope(|scope| {
        let breaks = || {
            let mut follower = listing.follower();
            follower.follow(&shelf).unwrap();
            Arc::make_mut(&mut follower.next).pages.clear();
            panic!("on purpose");
        };
        scope.spawn(breaks).join()
    });
    assert!(broken.is_err() && listing.follower.is_poisoned());
    shelf.save("teas/elm", "Elm");
    assert_eq!(titles(&listing, &shelf), ["Ash", "Elm"]);
    assert!(!listing.follower.is_poisoned());
}

/// All versions of a page can be large, so only a few pages are read at once, and still each approval is found.
/// Scenario: saved-index: A page changes while all are read
#[test]
fn a_page_that_changes_during_the_first_look_is_listed() {
    let shelf = Shelf::new();
    shelf.write((0..PART).map(|at| (key(&format!("one/{at}")), page("Tea"))).collect());
    let two = (0..PART).map(|at| (key(&format!("two/{at}")), page("Tea")));
    shelf.write(two.chain([(key("busy/page"), page("Tea"))]).collect());
    *shelf.meanwhile.lock().unwrap() = Some(Box::new(|shelf| shelf.save("busy/page", "Coffee")));

    let titles = titles(&Listing::default(), &shelf);
    assert_eq!((titles.len(), titles[0].as_str()), (2 * PART + 1, "Coffee"));
}

/// Scenario: saved-index: A page changes while all are read
#[test]
fn a_page_that_changes_during_the_first_look_is_in_the_trash() {
    let shelf = Shelf::new();
    let thrown = |title: &str| {
        let body = Body::Markdown("Text".into());
        let page = Artifact { title: title.into(), body, cites: Vec::new(), from_file: None, trashed: true };
        Fact::new(page.to_value(), Kind::Asserted, Status::Proposed)
    };
    shelf.write((0..PART).map(|at| (key(&format!("one/{at}")), page("Tea"))).collect());
    let two = (0..PART).map(|at| (key(&format!("two/{at}")), page("Tea")));
    shelf.write(two.chain([(key("busy/page"), thrown("Tea"))]).collect());
    let again = thrown("Coffee");
    *shelf.meanwhile.lock().unwrap() =
        Some(Box::new(move |shelf| shelf.write(vec![(key("busy/page"), again)])));

    assert_eq!(crate::trash::titles(&shelf), ["Coffee"]);
}

#[test]
fn few_histories_are_in_memory_at_once() {
    let (shelf, listing) = (Shelf::new(), Listing::default());
    for at in 0..2 * HISTORIES + 5 {
        shelf.save(&format!("teas/t{at:02}"), "Tea");
        shelf.approve(&format!("teas/t{at:02}"));
    }
    let known = listing.upto(&shelf, shelf.last()).unwrap();
    assert_eq!(known.pages.values().filter(|line| line.holds).count(), 2 * HISTORIES + 5);
    assert_eq!(shelf.most_histories.load(Ordering::SeqCst), HISTORIES);
}

/// A link is found by the names of a page, also after they changed.
#[test]
fn the_names_follow_the_pages() {
    let (shelf, listing) = (Shelf::new(), Listing::default());
    let called = || (*listing.upto(&shelf, shelf.last()).unwrap().called).clone();
    shelf.save("teas/ash", "Ash");
    let before = called();
    shelf.save("teas/ash", "Ash");
    assert_eq!(called(), before);
    shelf.save("teas/ash", "Green tea");
    let names: Vec<String> = called().into_keys().collect();
    let anew = Listing::default().upto(&shelf, shelf.last()).unwrap();
    assert_eq!(names, anew.called.keys().cloned().collect::<Vec<_>>());
    assert!(names.iter().any(|name| name.contains("green")) && called() != before, "{names:?}");
    let mut gone = page("Green tea");
    gone.status = Status::Wrong;
    shelf.write(vec![(key("teas/ash"), gone)]);
    assert!(called().is_empty());
}

#[test]
fn a_link_to_a_page_that_cannot_be_read_leads_nowhere() {
    let (shelf, listing) = (Shelf::new(), Listing::default());
    shelf.save("teas/ash", "Green tea");
    shelf.save("teas/elm", "Elm");
    let from = [Names::new(&key("teas/elm"), "Elm", None)];
    let to = || {
        let known = listing.upto(&shelf, shelf.last()).unwrap();
        let links = links("[[Green tea]]");
        let (_, link) = links.iter().next().unwrap();
        match known.leads(link, &from) {
            Leads::To(key) => key.to_string(),
            Leads::Unclear(many) => format!("one of {many}"),
            other => format!("{other:?}"),
        }
    };
    assert_eq!(to(), "teas/ash");
    *shelf.torn.lock().unwrap() = Some(key("teas/ash"));
    shelf.save("teas/ash", "Black tea");
    assert_eq!(to(), "Nowhere");
    // Another page may take the name, and is not mixed up with the lost one.
    shelf.save("teas/fig", "Green tea");
    assert_eq!(to(), "teas/fig");
    // Once it can be read again, it counts again.
    *shelf.torn.lock().unwrap() = None;
    shelf.save("teas/ash", "Green tea");
    assert_eq!(to(), "one of 2");
}

fn keys_of(known: &Known) -> Vec<String> {
    known.pages.keys().map(ToString::to_string).collect()
}

/// The list that was kept, and one that begins now, say the same.
fn both(kept: &Listing, shelf: &Shelf) -> Arc<Known> {
    let kept = kept.upto(shelf, shelf.last()).unwrap();
    let anew = Listing::default().upto(shelf, shelf.last()).unwrap();
    assert_eq!(told(&kept), told(&anew));
    assert_eq!(*kept.called, *anew.called);
    kept
}

/// Scenario: identity: A page moves
#[test]
fn a_page_that_moved_leaves_no_old_line() {
    let (shelf, listing) = (Shelf::new(), Listing::default());
    for name in ["a/one", "a/two", "a/three", "a/four"] {
        shelf.save(name, name);
        shelf.approve(name);
    }
    both(&listing, &shelf);
    shelf.go("a/one", "b/one");
    assert_eq!(keys_of(&both(&listing, &shelf)), ["a/four", "a/three", "a/two", "b/one"]);
    // Twice between two looks, and there and back again.
    shelf.go("b/one", "c/one");
    shelf.go("c/one", "d/one");
    shelf.go("a/two", "b/two");
    shelf.go("b/two", "a/two");
    let known = both(&listing, &shelf);
    assert_eq!(keys_of(&known), ["a/four", "a/three", "a/two", "d/one"]);
    assert!(known.pages.values().all(|line| line.holds), "{:?}", told(&known));
    // A new page takes the address. It is not the one that left, whichever of the two is heard of last.
    shelf.go("a/three", "b/three");
    shelf.anew("a/three", page("New"));
    let known = both(&listing, &shelf);
    assert_eq!(keys_of(&known), ["a/four", "a/three", "a/two", "b/three", "d/one"]);
    assert!(known.pages[&key("a/three")].yes.is_none() && known.pages[&key("b/three")].holds);
    shelf.go("a/four", "b/four");
    shelf.anew("a/four", page("New"));
    shelf.approve("a/four");
    shelf.save("b/four", "Changed");
    let known = both(&listing, &shelf);
    assert!(known.pages[&key("a/four")].holds && !known.pages[&key("b/four")].holds);
    // The new one changes too. The one that left holds what it held.
    shelf.save("a/four", "Changed");
    shelf.save("a/three", "Changed");
    let known = both(&listing, &shelf);
    assert!(!known.pages[&key("a/four")].holds && known.pages[&key("b/three")].holds);
}

/// A page rests on a version, wherever that stands now.
#[test]
fn a_page_holds_while_its_moved_source_does() {
    let (shelf, listing) = (Shelf::new(), Listing::default());
    shelf.save("price", "Price");
    let mut report = page("Report");
    report.rests_on = vec![Dependency { key: key("price"), version: Version(1) }];
    shelf.write(vec![(key("report"), report)]);
    shelf.approve("report");
    let holds = || both(&listing, &shelf).pages[&key("report")].holds;
    assert!(holds());
    shelf.go("price", "old/price");
    assert!(holds(), "the same version stands somewhere else");
    shelf.anew("price", page("Another price"));
    assert!(holds(), "a new page at the old address is not what the report rests on");
    shelf.go("old/price", "older/price");
    assert!(holds());
    shelf.save("older/price", "Dearer");
    assert!(!holds(), "it changed where it stands now");
}

/// The versions of two pages that had one address have different numbers there, and each counts for its own page alone.
#[test]
fn a_page_rests_on_one_of_two_that_had_an_address() {
    let (shelf, listing) = (Shelf::new(), Listing::default());
    let rests_on = |name: &str, version: u64| {
        let mut report = page(name);
        report.rests_on = vec![Dependency { key: key("price"), version: Version(version) }];
        shelf.write(vec![(key(name), report)]);
        shelf.approve(name);
    };
    let holds = |name: &str| both(&listing, &shelf).pages[&key(name)].holds;
    shelf.save("price", "Price");
    rests_on("report", 1);
    assert!(holds("report"));
    // It moves and changes between two looks.
    shelf.go("price", "old/price");
    shelf.save("old/price", "Dearer");
    assert!(!holds("report"));
    // The new page there has version 2, as the one that left it has at its own place.
    shelf.anew("price", page("New"));
    rests_on("other", 2);
    assert!(holds("other"));
    shelf.save("price", "New and changed");
    assert!(!holds("other"), "the one that left has version 2 too, and is not meant");
    rests_on("third", 3);
    shelf.save("old/price", "Cheaper");
    assert!(holds("third"), "only the one that left changed");
}

/// What could not be read is told until it is read again, also if that is somewhere else.
#[test]
fn an_unreadable_page_that_moved_is_not_told_twice() {
    let (shelf, listing) = (Shelf::new(), Listing::default());
    shelf.save("a", "One");
    *shelf.torn.lock().unwrap() = Some(key("a"));
    let bad = || {
        let known = listing.upto(&shelf, shelf.last()).unwrap();
        known.at.bad(|_| true).into_iter().map(|bad| bad.key.to_string()).collect::<Vec<_>>()
    };
    assert_eq!(bad(), ["a"]);
    *shelf.torn.lock().unwrap() = None;
    shelf.go("a", "b");
    assert_eq!(bad(), [""; 0]);
    // It left the address before another one came there that cannot be read.
    shelf.go("b", "c");
    shelf.anew("b", page("New"));
    *shelf.torn.lock().unwrap() = Some(key("b"));
    assert_eq!(bad(), ["b"]);
    shelf.save("c", "Changed");
    assert_eq!(bad(), ["b"], "it is still there and cannot be read");
}

/// Scenario: identity: A page moves
#[test]
fn a_page_in_the_trash_that_moved_is_there_once() {
    let shelf = Shelf::new();
    let mut known = crate::trash::Known::default();
    let mut look = || {
        known.follow(&shelf).unwrap_or_else(|_| panic!("the store can be read"));
        known.keys()
    };
    let thrown = |title: &str| {
        let body = Body::Markdown("Text".into());
        let page = Artifact { title: title.into(), body, cites: Vec::new(), from_file: None, trashed: true };
        Fact::new(page.to_value(), Kind::Asserted, Status::Proposed)
    };
    shelf.write(vec![(key("a"), thrown("One"))]);
    assert_eq!(look(), ["a"]);
    shelf.go("a", "b");
    shelf.go("b", "c");
    assert_eq!(look(), ["c"]);
    shelf.anew("a", thrown("New"));
    shelf.go("c", "d");
    assert_eq!(look(), ["a", "d"]);
}

/// Scenario: identity: A link names a page that moved
/// Scenario: identity: The address has a new page
#[test]
fn a_link_leads_on_to_a_page_that_moved() {
    let (shelf, listing) = (Shelf::new(), Listing::default());
    shelf.save("people/ana", "Ana");
    shelf.save("notes/plan", "Plan");
    shelf.save("notes/next", "Next");
    let to = |words: &str| {
        let known = both(&listing, &shelf);
        let links = links(words);
        let from = known.pages.values().find(|line| line.title == "Plan").unwrap().froms();
        match known.leads(links.values().next().unwrap(), &from) {
            Leads::To(key) => key.to_string(),
            Leads::OneOf(keys) => keys.iter().map(ToString::to_string).collect::<Vec<_>>().join(" or "),
            other => format!("{other:?}"),
        }
    };
    assert_eq!(to("[[people/ana]]"), "people/ana");
    shelf.go("people/ana", "former/ana-b");
    assert_eq!(to("[[people/ana]]"), "former/ana-b");
    assert_eq!(to("[[ana]]"), "former/ana-b");
    assert_eq!(to("[x](../people/ana)"), "former/ana-b");
    assert_eq!(to("[[former/ana-b]]"), "former/ana-b");
    shelf.anew("people/ana", page("Another"));
    for words in ["[[people/ana]]", "[[ana]]", "[x](../people/ana)"] {
        assert_eq!(to(words), "former/ana-b or people/ana", "{words}");
    }
    assert_eq!(to("[[Another]]"), "people/ana", "a title was never the address");
    // The page with the link moves. Its words were written where it stood.
    assert_eq!(to("[x](next)"), "notes/next");
    shelf.save("old/next", "Not meant");
    shelf.go("notes/plan", "old/plan");
    assert_eq!(to("[x](next)"), "notes/next");
    shelf.go("notes/next", "old/deep/next");
    assert_eq!(to("[x](next)"), "old/deep/next");
}
