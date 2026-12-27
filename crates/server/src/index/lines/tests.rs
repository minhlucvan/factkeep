use factkeep_contract::{Fact, Status};
use factkeep_review::links;

use super::*;
use crate::index::take::tests::{Shelf, fill, key, open, page};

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
    let from = Names::new(&key("teas/elm"), "Elm", None);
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
