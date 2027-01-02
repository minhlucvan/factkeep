use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use factkeep_contract::{
    Act, Artifact, At, Author, Body, Changed, Clock, Commit, Committed, Dependency, Expected, Fact, Key,
    Kind, Page, Record, Review, Status, StoreError, Unreadable, Version, Write,
};
use factkeep_store_sqlite::SqliteStore;
use pollster::block_on;

use super::super::lines::Known;
use super::*;
use crate::folder::FACTS;
use crate::keys::random;

/// A store in a folder that is gone after the test, which fails when it is told to.
#[derive(Clone)]
pub(crate) struct Shelf(Arc<Inner>);

pub(crate) struct Inner {
    store: SqliteStore,
    pub(crate) folder: PathBuf,
    /// The next question for a history breaks.
    pub(crate) no_history: AtomicBool,
    /// Every question for a history breaks until this is put back: for a test that must not depend on speed.
    pub(crate) away: AtomicBool,
    /// What someone else does right before the next question for a history.
    meanwhile: std::sync::Mutex<Option<Meanwhile>>,
    /// The next question for what changed breaks, and not by an error.
    pub(crate) panics: AtomicBool,
    /// This one cannot be read any more.
    pub(crate) torn: std::sync::Mutex<Option<Key>>,
    /// From which commits someone asked.
    pub(crate) asked: std::sync::Mutex<Vec<CommitId>>,
}

type Meanwhile = Box<dyn FnOnce(&Shelf) + Send>;

impl std::ops::Deref for Shelf {
    type Target = Inner;

    fn deref(&self) -> &Inner {
        &self.0
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

pub(crate) fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

pub(crate) fn page(title: &str, text: &str) -> Fact {
    let body = Body::Markdown(text.into());
    let page = Artifact {
        title: title.into(),
        body,
        cites: Vec::new(),
        from_file: None,
        trashed: false,
        asks: None,
    };
    Fact::new(page.to_value(), Kind::Asserted, Status::Proposed)
}

pub(crate) fn on(mut fact: Fact, sources: &[(&str, u64)]) -> Fact {
    let source = |(name, version): &(&str, u64)| Dependency::new(key(name), Version(*version));
    fact.rests_on = sources.iter().map(source).collect();
    fact
}

impl Shelf {
    pub(crate) fn new() -> Self {
        let folder = std::env::temp_dir().join(format!("factkeep-take-{}", random().unwrap()));
        std::fs::create_dir(&folder).unwrap();
        let clock: Clock = Arc::new(|| "2026-12-27T09:30:00Z".parse().unwrap());
        Self(Arc::new(Inner {
            store: SqliteStore::open(&folder.join(FACTS), clock).unwrap(),
            folder,
            no_history: AtomicBool::new(false),
            away: AtomicBool::new(false),
            meanwhile: std::sync::Mutex::default(),
            panics: AtomicBool::new(false),
            torn: std::sync::Mutex::default(),
            asked: std::sync::Mutex::default(),
        }))
    }

    pub(crate) fn last(&self) -> CommitId {
        block_on(self.store.changed(CommitId(u64::MAX), 1)).unwrap().last
    }

    fn now(&self, name: &str) -> Option<Record> {
        let now = block_on(self.store.get_many(&[key(name)], At::Latest)).unwrap().remove(0);
        // An old address still leads to its fact, and nothing stands there.
        now.filter(|now| now.key == key(name))
    }

    fn write(&self, write: Write, saw: &[&str]) {
        let version = |name: &str| self.now(name).map(|now| now.version);
        let saw = saw.iter().map(|name| Expected { key: key(name), version: version(name) }).collect();
        let ana = Author { person: Some("people/ana".into()), ..Author::default() };
        block_on(self.store.commit(vec![write], saw, ana)).unwrap();
    }

    pub(crate) fn save(&self, name: &str, fact: Fact) {
        let write = Write::new(key(name), fact);
        let stood = block_on(self.store.get_many(&[key(name)], At::Latest)).unwrap().remove(0);
        // Something else stood here and went away, so this is a new fact.
        let is_anew = stood.is_some_and(|stood| stood.key != key(name));
        self.write(if is_anew { write.anew() } else { write }, &[name]);
    }

    pub(crate) fn version(&self, name: &str) -> Option<u64> {
        self.now(name).map(|now| now.version.0)
    }

    pub(crate) fn rename(&self, from: &str, to: &str) {
        let same = self.now(from).unwrap().fact;
        self.write(Write::new(key(to), same).moved_from(key(from)), &[from, to]);
    }

    /// Moves a page, with what people decided about it.
    pub(crate) fn go(&self, from: &str, to: &str) {
        let both = [(key(from), key(to)), (Review::decision_key(&key(from)), Review::decision_key(&key(to)))];
        let (mut writes, mut seen) = (Vec::new(), Vec::new());
        for (from, to) in both {
            let Some(page) = self.now(from.as_str()) else { continue };
            writes.push(Write::new(to.clone(), page.fact).moved_from(from.clone()));
            seen.push(Expected { key: from, version: Some(page.version) });
            seen.push(Expected { key: to, version: None });
        }
        block_on(self.store.commit(writes, seen, Author::default())).unwrap();
    }

    pub(crate) fn decide(&self, name: &str, act: Act) {
        let now = self.now(name).unwrap();
        let review = Review::new(act, "people/ana");
        let mut fact = Fact::new(review.to_value(), Kind::Asserted, Status::Supported);
        fact.rests_on = vec![Dependency::new(now.key.clone(), now.version)];
        self.save(Review::decision_key(&now.key).as_str(), fact);
    }

    /// An index in a folder of its own that has read all, in parts of this size.
    pub(crate) fn fresh(&self, part: usize) -> (Index, PathBuf) {
        let folder = self.folder.join(random().unwrap());
        std::fs::create_dir(&folder).unwrap();
        let mut index = open(&folder, self);
        fill(&mut index, self, part);
        (index, folder)
    }
}

impl Store for Shelf {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        let found = self.store.get_many(keys, at).await?;
        // Also if someone asks for it by its id or by an address that it left.
        let is_asked =
            |torn: &&Key| keys.contains(torn) || found.iter().flatten().any(|record| record.key == **torn);
        if let Some(torn) = self.torn.lock().unwrap().as_ref().filter(is_asked) {
            return Err(StoreError::Unreadable(vec![Unreadable::new(torn.clone(), "torn".into())]));
        }
        Ok(found)
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        if self.away.load(Ordering::SeqCst) || self.no_history.swap(false, Ordering::SeqCst) {
            return Err(StoreError::Backend("the disk is away".into()));
        }
        let meanwhile = self.meanwhile.lock().unwrap().take();
        if let Some(write) = meanwhile {
            write(self);
        }
        self.store.history(keys, at).await
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.store.scan(scope, page, at).await
    }

    async fn apply(&self, _: Commit) -> Result<Committed, StoreError> {
        unreachable!("an index writes nothing into the store")
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        assert!(!self.panics.load(Ordering::SeqCst), "a mistake of ours");
        self.asked.lock().unwrap().push(after);
        let mut changed = self.store.changed(after, limit).await?;
        if let Some(torn) = &*self.torn.lock().unwrap() {
            let before = changed.records.len();
            changed.records.retain(|record| record.key != *torn);
            if changed.records.len() < before {
                changed.unreadable.push(Unreadable::new(torn.clone(), "torn".into()));
            }
        }
        Ok(changed)
    }
}

pub(crate) fn open(folder: &Path, shelf: &Shelf) -> Index {
    Index::open(folder, shelf).unwrap().0
}

pub(crate) fn fill(index: &mut Index, shelf: &Shelf, part: usize) {
    for _ in 0..10_000 {
        let taken = index.take(shelf, part).unwrap_or_else(|_| panic!("the store and the index work"));
        if taken.stands.whole {
            assert_eq!(taken.stands.upto, shelf.last());
            return;
        }
    }
    panic!("it never becomes whole");
}

/// All that an index says, with the ids of the facts and not with the numbers of the lines. When something was heard is
/// left out, because that depends on when someone looked.
pub(crate) fn picture(index: &Index) -> String {
    let vocabulary = "CREATE VIRTUAL TABLE IF NOT EXISTS temp.said USING fts5vocab(main, words, instance);";
    index.connection.execute_batch(vocabulary).unwrap();
    let mut picture = String::new();
    for (name, query) in [
        ("things", "SELECT page, key, version, commit_id, title, small, yes FROM things ORDER BY page"),
        (
            "addresses",
            "SELECT a.key, page, a.version FROM addresses a JOIN things ON id = thing ORDER BY 1, 2, 3",
        ),
        (
            "rests",
            "SELECT t.page, r.key, r.version, s.page, moved FROM rests r JOIN things t ON t.id = thing
             LEFT JOIN things s ON s.id = source ORDER BY 1, 2, 3",
        ),
        ("links", "SELECT page, written, wanted FROM links JOIN things ON id = thing ORDER BY 1, 2, 3"),
        ("words", "SELECT page, term, col, offset FROM said JOIN things ON id = doc ORDER BY 1, 3, 4, 2"),
        ("says", "SELECT page, writers, says FROM says JOIN things ON id = thing ORDER BY page"),
        ("unreadable", "SELECT key, problem FROM unreadable ORDER BY key"),
    ] {
        writeln!(picture, "== {name}").unwrap();
        let mut query = index.connection.prepare(query).unwrap();
        let count = query.column_count();
        let mut rows = query.query([]).unwrap();
        while let Some(row) = rows.next().unwrap() {
            for at in 0..count {
                write!(picture, "{:?} | ", row.get::<_, rusqlite::types::Value>(at).unwrap()).unwrap();
            }
            picture.push('\n');
        }
    }
    picture
}

fn one<T: rusqlite::types::FromSql>(index: &Index, query: &str) -> T {
    index.connection.query_row(query, [], |row| row.get(0)).unwrap()
}

/// Which pages have a word, by address.
fn found(index: &Index, word: &str) -> Vec<String> {
    let query = "SELECT key FROM words JOIN things ON id = words.rowid WHERE words MATCH ?1 ORDER BY key";
    let mut query = index.connection.prepare(query).unwrap();
    query.query_map([word], |row| row.get(0)).unwrap().map(Result::unwrap).collect()
}

/// Scenario: saved-index: Someone deletes the file
#[test]
fn whoever_follows_has_the_same_as_one_that_was_built_anew() {
    let seed = u64::from_str_radix(&random().unwrap()[..15], 16).unwrap();
    let mut state = seed;
    let mut below = |most: usize| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap() % most
    };
    let shelf = Shelf::new();
    let mut index = open(&shelf.folder, &shelf);
    let mut names: Vec<String> = Vec::new();
    let words = ["green tea", "thé vert", "xanh", "緑茶", "чай", "[[Oak]]", "[ash](../p1.md#Leaf)", "چای"];
    for step in 0..500 {
        let any = |names: &[String], at: usize| names.get(at % names.len().max(1)).cloned();
        let who = any(&names, below(1_000));
        match (below(10), who) {
            (0..=2, _) | (_, None) => {
                // Some names come back after their fact went away from there.
                let name = format!("p{}", below(60));
                if shelf.now(&name).is_none() {
                    shelf.save(&name, page(&format!("Page {step}"), words[below(words.len())]));
                    names.push(name);
                }
            }
            (3 | 4, Some(name)) => {
                let source = format!("p{}", below(60));
                let fact = page(words[below(words.len())], &format!("{} {step}", words[below(words.len())]));
                shelf.save(&name, on(fact, &[(&source, 1 + below(4) as u64)]));
            }
            (5, Some(name)) => {
                // To a place where nothing ever stood, or back to one of its own.
                let to = format!("p{}", below(60));
                let stood = block_on(shelf.store.get_many(&[key(&to)], At::Latest)).unwrap().remove(0);
                let is_free = stood.is_none_or(|stood| stood.key == key(&name) && to != name);
                let to = if is_free { to } else { format!("m{step}") };
                shelf.rename(&name, &to);
                names.retain(|one| *one != name);
                names.push(to);
            }
            (6, Some(name)) => {
                shelf.decide(&name, if below(4) == 0 { Act::Refuse } else { Act::Approve });
            }
            (7, Some(name)) => {
                let mut fact = page("Thrown", "away");
                if below(2) == 0 {
                    fact.status = Status::Wrong;
                } else {
                    fact.value["_artifact"]["trashed"] = true.into();
                }
                shelf.save(&name, fact);
            }
            (8, _) => {
                shelf.save(&format!("sys/locks/x{step}"), Fact::new("x", Kind::Asserted, Status::Proposed))
            }
            (_, Some(_)) => fill(&mut index, &shelf, 1 + below(7)),
        }
    }
    fill(&mut index, &shelf, 3);
    let followed = picture(&index);
    for part in [1, 7, 500] {
        let anew = picture(&shelf.fresh(part).0);
        let other = followed.lines().zip(anew.lines()).find(|(one, two)| one != two);
        assert!(anew == followed, "seed {seed}, in parts of {part}: {other:#?}");
    }
}

#[test]
fn a_page_that_changed_is_found_by_its_new_words_only() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Ash", "green leaf [[Oak]]"));
    let (mut index, _) = shelf.fresh(500);
    assert_eq!(found(&index, "green"), ["teas/ash"]);
    shelf.save("teas/ash", page("Ash", "black leaf [[Elm]]"));
    fill(&mut index, &shelf, 500);
    assert_eq!((found(&index, "green"), found(&index, "black")), (vec![], vec!["teas/ash".into()]));
    assert_eq!(one::<String>(&index, "SELECT group_concat(DISTINCT written) FROM links"), "[[Elm]]");
    // The words that contain a part, for the search inside words.
    let inside = "SELECT count(*) FROM inside WHERE inside MATCH '\"lac\"'";
    assert_eq!(one::<i64>(&index, inside), 1);
}

/// Scenario: saved-index: A draft waits
#[test]
fn a_draft_has_a_version_and_no_words() {
    let shelf = Shelf::new();
    shelf.save("sys/drafts/may/1", page("May", "rareword"));
    let (index, _) = shelf.fresh(500);
    assert_eq!(found(&index, "rareword"), Vec::<String>::new());
    assert_eq!(one::<i64>(&index, "SELECT count(*) FROM things WHERE small IS NULL AND version = 1"), 1);
}

#[test]
fn a_page_that_moves_keeps_its_line() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Ash", "leaf"));
    shelf.save("teas/elm", page("Elm", "bark"));
    let (mut index, _) = shelf.fresh(500);
    shelf.rename("teas/ash", "trees/ash");
    fill(&mut index, &shelf, 500);
    assert_eq!(found(&index, "leaf"), ["trees/ash"]);
    assert_eq!(one::<i64>(&index, "SELECT count(*) FROM things"), 2);
    // The commit of the record is that of the save. It was heard with the move.
    let ash = "FROM things WHERE key = 'trees/ash'";
    assert_eq!(one::<i64>(&index, &format!("SELECT commit_id {ash}")), 1);
    assert_eq!(one::<i64>(&index, &format!("SELECT heard {ash}")), 3);
}

#[test]
fn a_source_is_found_wherever_it_went() {
    let shelf = Shelf::new();
    // The page comes before its second source, so that one is not there yet.
    shelf.save("prices/zhu", page("Price", "5"));
    shelf.save("teas/zhu", on(page("Zhu", "tea"), &[("prices/zhu", 1), ("prices/new", 1)]));
    let (mut index, _) = shelf.fresh(1);
    let stands = |index: &Index, name: &str| {
        let query = format!(
            "SELECT coalesce(s.key, 'nowhere') || ' ' || moved FROM rests r LEFT JOIN things s ON s.id = source
             WHERE r.key = '{name}'"
        );
        one::<String>(index, &query)
    };
    assert_eq!(
        (stands(&index, "prices/zhu"), stands(&index, "prices/new")),
        ("prices/zhu 0".into(), "nowhere 1".into())
    );
    shelf.save("prices/new", page("New", "6"));
    shelf.rename("prices/zhu", "old/zhu");
    fill(&mut index, &shelf, 500);
    assert_eq!(
        (stands(&index, "prices/zhu"), stands(&index, "prices/new")),
        ("old/zhu 0".into(), "prices/new 0".into())
    );
    // Another fact takes the address. The page still rests on the first one, which changes now.
    shelf.save("prices/zhu", page("Another", "7"));
    fill(&mut index, &shelf, 500);
    assert_eq!(stands(&index, "prices/zhu"), "old/zhu 0");
    shelf.save("old/zhu", page("Price", "8"));
    fill(&mut index, &shelf, 500);
    assert_eq!(stands(&index, "prices/zhu"), "old/zhu 1");
}

#[test]
fn a_yes_belongs_to_the_version_that_a_person_saw() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Ash", "leaf"));
    shelf.decide("teas/ash", Act::Approve);
    let (mut index, _) = shelf.fresh(1);
    let yes = |index: &Index| one::<Option<String>>(index, "SELECT yes FROM things WHERE key = 'teas/ash'");
    let first = yes(&index).unwrap();
    assert!(first.contains(r#""version":1"#) && first.contains("people/ana"), "{first}");
    shelf.save("teas/ash", page("Ash", "bark"));
    fill(&mut index, &shelf, 500);
    assert_eq!(yes(&index).unwrap(), first, "the yes is still for the first version");
    shelf.decide("teas/ash", Act::Refuse);
    fill(&mut index, &shelf, 500);
    assert_eq!(yes(&index).unwrap(), first, "a no to a change takes no earlier yes away");
    let line = |index: &Index| Known::all(index).unwrap().pages[&key("teas/ash")].clone();
    assert!(line(&index).is_refused);
    shelf.save("teas/ash", page("Ash", "root"));
    fill(&mut index, &shelf, 500);
    assert!(!line(&index).is_refused, "nobody has said anything about this one yet");
    assert_eq!(yes(&index).unwrap(), first);
}

#[test]
fn a_yes_is_of_the_same_moment_as_its_page() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Ash", "leaf"));
    shelf.decide("teas/ash", Act::Approve);
    *shelf.meanwhile.lock().unwrap() = Some(Box::new(|shelf| {
        shelf.save("teas/ash", page("Ash", "bark"));
        shelf.decide("teas/ash", Act::Approve);
    }));
    let mut index = open(&shelf.folder, &shelf);
    let taken = index.take(&shelf, 500).unwrap_or_else(|_| panic!("it works"));
    assert!(taken.stands.whole);
    let query = "SELECT version || yes FROM things WHERE key = 'teas/ash'";
    let said = one::<String>(&index, query);
    assert!(said.starts_with("1{") && said.contains(r#""version":1"#), "{said}");
}

/// Scenario: saved-index: The server is killed while it follows
#[test]
fn an_error_in_the_middle_leaves_everything_as_it_was() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Ash", "leaf"));
    shelf.decide("teas/ash", Act::Approve);
    let (mut index, folder) = shelf.fresh(500);
    let (before, stood) = (picture(&index), index.stands().unwrap());
    shelf.save("teas/ash", page("Ash", "bark"));
    shelf.no_history.store(true, Ordering::SeqCst);
    assert!(index.take(&shelf, 500).is_err());
    assert_eq!((picture(&index), index.stands().unwrap()), (before, stood));
    drop(index);
    // Whoever opens it again goes on from there.
    let mut index = open(&folder, &shelf);
    assert_eq!(index.stands().unwrap(), stood);
    fill(&mut index, &shelf, 500);
    assert_eq!(found(&index, "bark"), ["teas/ash"]);
}

/// Scenario: saved-index: The server is killed while it builds
#[test]
fn it_is_whole_only_at_the_end() {
    let shelf = Shelf::new();
    (0..5).for_each(|at| shelf.save(&format!("p{at}"), page("Tea", "leaf")));
    let mut index = open(&shelf.folder, &shelf);
    let mut stood = Vec::new();
    for _ in 0..5 {
        let Taken { stands, .. } = index.take(&shelf, 1).unwrap_or_else(|_| panic!("it works"));
        assert_eq!(stands, index.stands().unwrap());
        stood.push((stands.upto.0, stands.whole));
    }
    assert_eq!(stood, [(1, false), (2, false), (3, false), (4, false), (5, true)]);
}

#[test]
fn one_fact_that_cannot_be_read_stops_nothing() {
    let shelf = Shelf::new();
    shelf.save("prices/zhu", page("Price", "5"));
    shelf.save("teas/zhu", on(page("Zhu", "tea"), &[("prices/zhu", 1)]));
    let (mut index, _) = shelf.fresh(500);
    *shelf.torn.lock().unwrap() = Some(key("prices/zhu"));
    shelf.save("prices/zhu", page("Price", "6"));
    shelf.save("teas/ash", on(page("Ash", "tea"), &[("prices/zhu", 1)]));
    fill(&mut index, &shelf, 500);
    assert_eq!(found(&index, "tea"), ["teas/ash", "teas/zhu"]);
    assert_eq!(found(&index, "price"), Vec::<String>::new());
    assert_eq!(one::<String>(&index, "SELECT key FROM unreadable"), "prices/zhu");
    let unclear = "SELECT count(*) FROM rests WHERE source IS NULL AND moved = 1";
    assert_eq!(one::<i64>(&index, unclear), 2, "nobody can say whether their source still says the same");
    assert_eq!(picture(&index), picture(&shelf.fresh(500).0));
    *shelf.torn.lock().unwrap() = None;
    shelf.save("prices/zhu", page("Price", "7"));
    fill(&mut index, &shelf, 500);
    assert_eq!(picture(&index), picture(&shelf.fresh(500).0));
    assert_eq!(one::<i64>(&index, "SELECT count(*) FROM unreadable"), 0);
}
