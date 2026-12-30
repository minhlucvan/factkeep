use factkeep_contract::{Act, Artifact, Body, Fact, Kind, Status};
use factkeep_review::links;

use super::*;
use crate::index::take::tests::{Shelf, fill, key, on, open, page};

/// The pages after each part that the index took, as a server follows them.
struct Followed {
    index: Index,
    known: Known,
}

impl Followed {
    fn new(shelf: &Shelf) -> Self {
        let mut index = open(&shelf.folder, shelf);
        fill(&mut index, shelf, 500);
        let known = Known::all(&index).unwrap();
        Self { index, known }
    }

    fn follow(&mut self, shelf: &Shelf) {
        let taken = self.index.take(shelf, 500).unwrap_or_else(|_| panic!("the index works"));
        assert!(taken.stands.whole);
        self.known.take(Changed::of(&self.index, taken.changes).unwrap());
    }

    /// The same, and the lines that followed, those of a new start and those of a new index say the same.
    fn both(&mut self, shelf: &Shelf) -> &Known {
        self.follow(shelf);
        let anew = Self::new(shelf).known;
        for other in [Known::all(&self.index).unwrap(), anew] {
            assert_eq!(told(&self.known), told(&other));
            assert_eq!(self.known.called, other.called);
        }
        &self.known
    }
}

/// What the lists say of each page, and whether something that it rests on changed.
fn told(known: &Known) -> Vec<(String, serde_json::Value, bool)> {
    let line = |(key, line): (&Key, &Line)| {
        (key.to_string(), serde_json::json!(line.told(factkeep_contract::Face::default())), line.has_moved)
    };
    known.pages.iter().chain(&known.trash).map(line).collect()
}

fn keys_of(pages: &BTreeMap<Key, Line>) -> Vec<String> {
    pages.keys().map(ToString::to_string).collect()
}

/// Whether a person approved it as it is now, and nothing that it rests on changed.
fn holds(known: &Known, name: &str) -> bool {
    let line = &known.pages[&key(name)];
    line.yes.as_ref().is_some_and(|yes| yes.version == line.version) && !line.has_moved
}

/// A link is found by the names of a page, also after they changed.
#[test]
fn the_names_follow_the_pages() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Ash", "x"));
    let mut all = Followed::new(&shelf);
    let before = Arc::clone(&all.known.called);
    shelf.save("teas/ash", page("Ash", "y"));
    all.follow(&shelf);
    assert!(Arc::ptr_eq(&all.known.called, &before), "the names are the same, so nothing is copied");
    shelf.save("teas/ash", page("Green tea", "y"));
    all.follow(&shelf);
    assert!(all.known.called.keys().any(|name| name.contains("green")), "{:?}", all.known.called);
    assert_eq!(all.known.called, Known::all(&all.index).unwrap().called);
    let gone = Fact { status: Status::Wrong, ..page("Green tea", "y") };
    shelf.save("teas/ash", gone);
    all.follow(&shelf);
    assert!(all.known.called.is_empty() && all.known.pages.is_empty());
}

#[test]
fn a_link_to_a_page_that_cannot_be_read_leads_nowhere() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Green tea", "x"));
    shelf.save("teas/elm", page("Elm", "x"));
    let mut all = Followed::new(&shelf);
    let from = [Names::new(&key("teas/elm"), "Elm", None)];
    let mut to = || {
        all.follow(&shelf);
        let links = links("[[Green tea]]");
        let (_, link) = links.iter().next().unwrap();
        match all.known.leads(link, &from) {
            Leads::To(key) => key.to_string(),
            Leads::Unclear(many) => format!("one of {many}"),
            other => format!("{other:?}"),
        }
    };
    assert_eq!(to(), "teas/ash");
    *shelf.torn.lock().unwrap() = Some(key("teas/ash"));
    shelf.save("teas/ash", page("Black tea", "x"));
    assert_eq!(to(), "Nowhere");
    // Another page may take the name, and is not mixed up with the lost one.
    shelf.save("teas/fig", page("Green tea", "x"));
    assert_eq!(to(), "teas/fig");
    // Once it can be read again, it counts again.
    *shelf.torn.lock().unwrap() = None;
    shelf.save("teas/ash", page("Green tea", "y"));
    assert_eq!(to(), "one of 2");
}

/// Scenario: page-kinds: Someone who may not see it
#[test]
fn a_closed_page_is_known_to_nobody_who_may_not_see_it() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Ash", "x"));
    shelf.save("closed/plan", page("Secret plan", "---\nabout: \"[[Ash]]\"\n---\n"));
    shelf.save("notes/may", page("May", "---\nabout: \"[[Ash]]\"\nfrom: \"[[Secret plan]]\"\n---\n"));
    let known = Arc::new(Followed::new(&shelf).known);
    let who = |known: &Known, of: &str| -> Vec<String> {
        crate::kinds::leading(known, &key(of)).into_iter().map(|(page, _)| page.to_string()).collect()
    };
    assert_eq!(who(&known, "teas/ash"), ["closed/plan", "notes/may"]);
    let all = Arc::clone(&known).seen(|_| true);
    assert!(Arc::ptr_eq(&all, &known), "nothing is copied for whoever may see all");

    let seen = known.seen(|key| !key.as_str().starts_with("closed/"));
    assert_eq!(keys_of(&seen.pages), ["notes/may", "teas/ash"]);
    assert_eq!(who(&seen, "teas/ash"), ["notes/may"]);
    assert!(who(&seen, "closed/plan").is_empty());
    let links = links("[[Secret plan]]");
    assert_eq!(seen.leads(&links["[[Secret plan]]"], &seen.pages[&key("notes/may")].froms()), Leads::Nowhere);
    assert!(!format!("{:?}", seen.called).to_lowercase().contains("secret"));
}

/// Scenario: identity: A page moves
#[test]
fn a_page_that_moved_leaves_no_old_line() {
    let shelf = Shelf::new();
    for name in ["a/one", "a/two", "a/three", "a/four"] {
        shelf.save(name, page(name, "x"));
        shelf.decide(name, Act::Approve);
    }
    let mut all = Followed::new(&shelf);
    shelf.go("a/one", "b/one");
    assert_eq!(keys_of(&all.both(&shelf).pages), ["a/four", "a/three", "a/two", "b/one"]);
    // Twice between two looks, and there and back again.
    shelf.go("b/one", "c/one");
    shelf.go("c/one", "d/one");
    shelf.go("a/two", "b/two");
    shelf.go("b/two", "a/two");
    let known = all.both(&shelf);
    let names = ["a/four", "a/three", "a/two", "d/one"];
    assert_eq!(keys_of(&known.pages), names);
    assert!(names.iter().all(|name| holds(known, name)), "{:?}", told(known));
    // A new page takes the address. It is not the one that left, whichever of the two is heard of last.
    shelf.go("a/three", "b/three");
    shelf.save("a/three", page("New", "x"));
    let known = all.both(&shelf);
    assert_eq!(keys_of(&known.pages), ["a/four", "a/three", "a/two", "b/three", "d/one"]);
    assert!(known.pages[&key("a/three")].yes.is_none() && holds(known, "b/three"));
    shelf.go("a/four", "b/four");
    shelf.save("a/four", page("New", "x"));
    shelf.decide("a/four", Act::Approve);
    shelf.save("b/four", page("Changed", "x"));
    let known = all.both(&shelf);
    assert!(holds(known, "a/four") && !holds(known, "b/four"));
    // The new one changes too. The one that left holds what it held.
    shelf.save("a/four", page("Changed", "x"));
    shelf.save("a/three", page("Changed", "x"));
    let known = all.both(&shelf);
    assert!(!holds(known, "a/four") && holds(known, "b/three"));
}

/// A page rests on a version, wherever that stands now.
#[test]
fn a_page_holds_while_its_moved_source_does() {
    let shelf = Shelf::new();
    shelf.save("price", page("Price", "x"));
    shelf.save("report", on(page("Report", "x"), &[("price", 1)]));
    shelf.decide("report", Act::Approve);
    let mut all = Followed::new(&shelf);
    let mut stands = || holds(all.both(&shelf), "report");
    assert!(stands());
    shelf.go("price", "old/price");
    assert!(stands(), "the same version stands somewhere else");
    shelf.save("price", page("Another price", "x"));
    assert!(stands(), "a new page at the old address is not what the report rests on");
    shelf.go("old/price", "older/price");
    assert!(stands());
    shelf.save("older/price", page("Dearer", "x"));
    assert!(!stands(), "it changed where it stands now");
}

/// The versions of two pages that had one address have different numbers there, and each counts for its own page alone.
#[test]
fn a_page_rests_on_one_of_two_that_had_an_address() {
    let shelf = Shelf::new();
    let rests_on = |name: &str, version: u64| {
        shelf.save(name, on(page(name, "x"), &[("price", version)]));
        shelf.decide(name, Act::Approve);
    };
    shelf.save("price", page("Price", "x"));
    rests_on("report", 1);
    let mut all = Followed::new(&shelf);
    let mut stands = |name: &str| holds(all.both(&shelf), name);
    assert!(stands("report"));
    // It moves and changes between two looks.
    shelf.go("price", "old/price");
    shelf.save("old/price", page("Dearer", "x"));
    assert!(!stands("report"));
    // The new page there has version 2, as the one that left it has at its own place.
    shelf.save("price", page("New", "x"));
    assert_eq!((shelf.version("price"), shelf.version("old/price")), (Some(2), Some(2)));
    rests_on("other", 2);
    assert!(stands("other"));
    shelf.save("price", page("New and changed", "x"));
    assert!(!stands("other"), "the one that left has version 2 too, and is not meant");
    rests_on("third", 3);
    shelf.save("old/price", page("Cheaper", "x"));
    assert!(stands("third"), "only the one that left changed");
}

/// What could not be read is told until it is read again, also if that is somewhere else.
#[test]
fn an_unreadable_page_that_moved_is_not_told_twice() {
    let shelf = Shelf::new();
    let mut all = Followed::new(&shelf);
    let mut bad = || {
        all.follow(&shelf);
        all.known.bad(|_| true).into_iter().map(|bad| bad.key.to_string()).collect::<Vec<_>>()
    };
    shelf.save("a", page("One", "x"));
    *shelf.torn.lock().unwrap() = Some(key("a"));
    assert_eq!(bad(), ["a"]);
    *shelf.torn.lock().unwrap() = None;
    shelf.go("a", "b");
    assert_eq!(bad(), [""; 0]);
    // It left the address before another one came there that cannot be read.
    shelf.go("b", "c");
    shelf.save("b", page("New", "x"));
    *shelf.torn.lock().unwrap() = Some(key("b"));
    assert_eq!(bad(), ["b"]);
    shelf.save("c", page("Changed", "x"));
    assert_eq!(bad(), ["b"], "it is still there and cannot be read");
}

/// Scenario: identity: A page moves
#[test]
fn a_page_in_the_trash_that_moved_is_there_once() {
    let shelf = Shelf::new();
    let thrown = |title: &str| {
        let body = Body::Markdown("Text".into());
        let page = Artifact {
            title: title.into(),
            body,
            cites: Vec::new(),
            from_file: None,
            trashed: true,
            asks: None,
        };
        Fact::new(page.to_value(), Kind::Asserted, Status::Proposed)
    };
    shelf.save("a", thrown("One"));
    let mut all = Followed::new(&shelf);
    let mut look = || keys_of(&all.both(&shelf).trash);
    assert_eq!(look(), ["a"]);
    shelf.go("a", "b");
    shelf.go("b", "c");
    assert_eq!(look(), ["c"]);
    shelf.save("a", thrown("New"));
    shelf.go("c", "d");
    assert_eq!(look(), ["a", "d"]);
}

/// Scenario: identity: A link names a page that moved
/// Scenario: identity: The address has a new page
#[test]
fn a_link_leads_on_to_a_page_that_moved() {
    let shelf = Shelf::new();
    shelf.save("people/ana", page("Ana", "x"));
    shelf.save("notes/plan", page("Plan", "x"));
    shelf.save("notes/next", page("Next", "x"));
    let mut all = Followed::new(&shelf);
    let mut to = |words: &str| {
        let known = all.both(&shelf);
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
    shelf.save("people/ana", page("Another", "x"));
    for words in ["[[people/ana]]", "[[ana]]", "[x](../people/ana)"] {
        assert_eq!(to(words), "former/ana-b or people/ana", "{words}");
    }
    assert_eq!(to("[[Another]]"), "people/ana", "a title was never the address");
    // The page with the link moves. Its words were written where it stood.
    assert_eq!(to("[x](next)"), "notes/next");
    shelf.save("old/next", page("Not meant", "x"));
    shelf.go("notes/plan", "old/plan");
    assert_eq!(to("[x](next)"), "notes/next");
    shelf.go("notes/next", "old/deep/next");
    assert_eq!(to("[x](next)"), "old/deep/next");
}
