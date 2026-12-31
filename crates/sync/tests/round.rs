//! One round between an invented folder and a space, and what must never happen in it.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use factkeep_contract::{
    Act, Artifact, Asks, At, Author, Body, Changed, Commit, CommitId, Committed, Dependency, Evidence,
    Expected, Fact, Folder, FromFile, Key, Kind, LeftOut, Page, Part, Record, Review, Ruling, Status, Store,
    StoreError, Timestamp, Unreadable, Version, Write,
};
use factkeep_core::page_key;
use factkeep_store_memory::MemoryStore;
use factkeep_sync::{Error, Files, How, Place, Round, look, round};
use pollster::block_on;

#[path = "round/anything.rs"]
mod anything;
#[path = "round/approved.rs"]
mod approved;
#[path = "../../office/tests/files/mod.rs"]
mod files;
#[path = "round/office.rs"]
mod office;

type Moment = Box<dyn FnMut(&[Key]) + Send>;

/// A store, and something that happens each time before it reads or writes these keys.
struct Space {
    store: Arc<MemoryStore>,
    reading: Mutex<Option<Moment>>,
    writing: Mutex<Option<Moment>>,
    calls: Calls,
    /// Nobody can read this fact.
    damaged: Mutex<Option<Key>>,
    /// A server refuses to say what changed after a commit that it does not have.
    refuses: bool,
    /// A newer program wrote every version of the rule but the first, with a word that this one does not know.
    is_newer: AtomicBool,
}

/// Counts every call of a round to the outside, and can end the round at one of them.
#[derive(Clone, Default)]
struct Calls(Arc<Mutex<(usize, Stop)>>, Arc<Mutex<Option<(usize, PathBuf)>>>);

/// At which call a round ends, and whether that call still does its work.
type Stop = Option<(usize, bool)>;

impl Calls {
    /// Does this call, or stops before it, or stops after it without an answer.
    fn go<T>(&self, act: impl FnOnce() -> T) -> Result<T, String> {
        let (now, stop) = {
            let mut calls = self.0.lock().unwrap();
            calls.0 += 1;
            *calls
        };
        if let Some((_, tmp)) = self.1.lock().unwrap().as_ref().filter(|(from, _)| *from == now) {
            fs::create_dir_all(tmp).unwrap();
        }
        let stops = |after| stop == Some((now, after));
        if stops(false) {
            return Err("killed".into());
        }
        let done = act();
        if stops(true) { Err("killed".into()) } else { Ok(done) }
    }

    fn stop_at(&self, stop: Stop) {
        *self.0.lock().unwrap() = (0, stop);
    }

    fn count(&self) -> usize {
        self.0.lock().unwrap().0
    }

    fn ask<T>(&self, act: impl Future<Output = Result<T, StoreError>>) -> Result<T, StoreError> {
        self.go(|| block_on(act)).unwrap_or_else(|killed| Err(StoreError::Backend(killed)))
    }
}

impl Space {
    fn can_read(&self, keys: &[Key]) -> Result<(), StoreError> {
        match self.damaged.lock().unwrap().as_ref().filter(|bad| keys.contains(bad)) {
            Some(bad) => Err(StoreError::Unreadable(vec![Unreadable::new(bad.clone(), "damaged".into())])),
            None => Ok(()),
        }
    }
}

impl Store for Space {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.can_read(keys)?;
        let found = self.calls.ask(self.store.get_many(keys, at));
        if let Some(happens) = &mut *self.reading.lock().unwrap() {
            happens(keys);
        }
        found
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.can_read(keys)?;
        let mut found = self.calls.ask(self.store.history(keys, at))?;
        if self.is_newer.load(Ordering::SeqCst) {
            for record in found.iter_mut().flatten().filter(|record| record.key.as_str() == RULE).skip(1) {
                record.fact.value["_folder"]["later"] = true.into();
            }
        }
        Ok(found)
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.store.scan(scope, page, at).await
    }

    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        if let Some(happens) = &mut *self.writing.lock().unwrap() {
            happens(&commit.writes.iter().map(|write| write.key.clone()).collect::<Vec<_>>());
        }
        self.calls.ask(self.store.apply(commit))
    }

    async fn changed(&self, since: CommitId, limit: usize) -> Result<Changed, StoreError> {
        let found = self.calls.ask(self.store.changed(since, limit))?;
        if self.refuses && found.last < since { Err(StoreError::UnknownCommit(since)) } else { Ok(found) }
    }
}

/// Large files, in memory.
#[derive(Default)]
struct Kept(Mutex<BTreeMap<String, Vec<u8>>>, Calls);

impl Files for Kept {
    fn put(&self, sha256: &str, bytes: &[u8]) -> Result<(), String> {
        self.1.go(|| self.0.lock().unwrap().insert(sha256.into(), bytes.into())).map(drop)
    }

    fn get(&self, sha256: &str, _: u64) -> Result<Vec<u8>, String> {
        let found = self.1.go(|| self.0.lock().unwrap().get(sha256).cloned())?;
        found.ok_or_else(|| "it is not there".into())
    }
}

struct World {
    /// The folder of the person, what stands beside it, and the index.
    home: tempfile::TempDir,
    space: Space,
    kept: Kept,
    rule: Folder,
}

const RULE: &str = "sys/folders/shop";

fn part(path: &str, to: &str) -> Part {
    Part { path: path.into(), to: key(to), files: 1 }
}

fn how() -> How {
    How { now: now(), dry: false, gone: None, changed: None, anew: false }
}

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn agent() -> Author {
    Author { agent: Some("agents/admin".into()), person: Some("ana".into()), ..Author::default() }
}

fn now() -> Timestamp {
    Timestamp::from_millis(1_798_275_600_000).unwrap()
}

/// Random letters, put together here so that no scanner takes this file for a leak.
fn a_key() -> String {
    format!("sk-{}-{}", "ant", "Zq7Rt2Kv9Xw4Lm8Np3Bc6Df1Gh5Js0Ty")
}

impl World {
    /// `notes` goes to `wiki/notes`, and nothing else comes in.
    fn new(files: &[(&str, &[u8])]) -> Self {
        let home = tempfile::tempdir().unwrap();
        fs::create_dir_all(home.path().join("folder/notes")).unwrap();
        let store = Arc::new(MemoryStore::new(Arc::new(now)));
        let calls = Calls::default();
        let space = Space {
            store,
            reading: Mutex::default(),
            writing: Mutex::default(),
            calls: calls.clone(),
            damaged: Mutex::default(),
            refuses: true,
            is_newer: AtomicBool::new(false),
        };
        let rule = Folder {
            parts: vec![part("notes", "wiki/notes")],
            out: Vec::new(),
            held: None,
            office: false,
            kept_by: key("agents/admin"),
        };
        let world = Self { home, space, kept: Kept(Mutex::default(), calls), rule };
        world.allow();
        for (path, bytes) in files {
            world.save(path, bytes);
        }
        world
    }

    fn root(&self) -> PathBuf {
        self.home.path().join("folder")
    }

    fn save(&self, path: &str, bytes: impl AsRef<[u8]>) {
        let path = self.root().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn file(&self, path: &str) -> String {
        String::from_utf8(fs::read(self.root().join(path)).unwrap()).unwrap()
    }

    fn try_with(&self, how: How) -> Result<Round, Error> {
        self.try_by(&agent(), how)
    }

    fn try_by(&self, by: &Author, how: How) -> Result<Round, Error> {
        let (root, state) = (self.root(), self.home.path().join("state"));
        let place = Place { name: "shop", root: &root, state: &state, space: "test" };
        block_on(round(&self.space, &self.kept, &place, by, how))
    }

    /// A round that is stopped before it can write down what it did from this call on. The files are as it left them.
    fn stopped_before_the_record(&self, call: usize) -> Result<Round, Error> {
        let tmp = self.home.path().join("state/index.tmp");
        self.space.calls.stop_at(None);
        *self.space.calls.1.lock().unwrap() = Some((call, tmp.clone()));
        let round = self.try_round();
        *self.space.calls.1.lock().unwrap() = None;
        fs::remove_dir(tmp).ok();
        round
    }

    fn try_round(&self) -> Result<Round, Error> {
        self.try_with(how())
    }

    /// An agent hands in the rule as it is now. Gives its version.
    fn suggest(&self) -> Dependency {
        let fact = Fact::new(self.rule.to_value(), Kind::Asserted, Status::Proposed);
        write_by(&self.space.store, RULE, fact, agent_alone());
        Dependency::new(key(RULE), self.versions(RULE).pop().unwrap().version)
    }

    /// Someone says something about a version of the rule.
    fn say(&self, act: Act, of: Dependency, by: Author) {
        let name = by.agent.clone().or(by.person.clone()).unwrap();
        let said = Review::new(act, name);
        let mut fact = Fact::new(said.to_value(), Kind::Asserted, Status::Proposed);
        fact.rests_on = vec![of];
        write_by(&self.space.store, Review::decision_key(&key(RULE)).as_str(), fact, by);
    }

    /// An agent hands in the rule, and a person approves it.
    fn allow(&self) {
        let version = self.suggest();
        self.say(Act::Approve, version, binh());
    }

    /// What lies in the trash of this computer, by the path in the folder.
    fn trash(&self) -> BTreeMap<String, String> {
        let trash = self.home.path().join("state/trash");
        if !trash.exists() {
            return BTreeMap::new();
        }
        let files = everything(&trash).into_iter().filter(|(path, _)| path.is_file());
        let below = |path: &Path| {
            let names = path.strip_prefix(&trash).unwrap().components().skip(2);
            names.map(|part| part.as_os_str().to_str().unwrap()).collect::<Vec<_>>().join("/")
        };
        files.map(|(path, bytes)| (below(&path), String::from_utf8(bytes).unwrap())).collect()
    }

    fn is_trashed(&self, at: &str) -> bool {
        let fact = self.versions(at).pop().unwrap().fact;
        Artifact::read(&fact).unwrap().unwrap().trashed
    }

    /// A person moves a page to the trash.
    fn trash_page(&self, at: &str) {
        let fact = self.versions(at).pop().unwrap().fact;
        let artifact = Artifact { trashed: true, ..Artifact::read(&fact).unwrap().unwrap() };
        self.write(at, Fact { value: artifact.to_value(), ..fact });
    }

    fn round(&self) -> Round {
        self.try_round().unwrap()
    }

    /// A round that has nothing to do.
    fn assert_quiet(&self) -> Round {
        let (before, files) = (self.commits(), everything(&self.root()));
        let round = self.round();
        assert_eq!((&round.sent, &round.written, &round.again), (&vec![], &vec![], &vec![]), "{round:?}");
        assert_eq!((self.commits(), everything(&self.root())), (before, files));
        round
    }

    fn versions(&self, at: &str) -> Vec<Record> {
        block_on(self.space.store.history(&[key(at)], At::Latest)).unwrap().remove(0)
    }

    fn page(&self, at: &str) -> Option<String> {
        let fact = self.versions(at).pop()?.fact;
        match Artifact::read(&fact)?.unwrap().body {
            Body::Markdown(text) => Some(text),
            other => panic!("{at} is no Markdown: {other:?}"),
        }
    }

    /// Someone in the space writes this text, as the first version or the next. The page keeps its file.
    fn edit(&self, at: &str, text: &str) {
        let old = self.versions(at).pop().map(|old| old.fact);
        let before = old.as_ref().and_then(|old| Artifact::read(old)?.ok());
        let body = Body::Markdown(text.into());
        let artifact = Artifact { body, trashed: false, ..before.unwrap_or_else(|| artifact("")) };
        let fact = old.unwrap_or_else(|| Fact::new(7, Kind::Asserted, Status::Proposed));
        self.write(at, Fact { value: artifact.to_value(), ..fact });
    }

    /// The same for a page that says it belongs to this file.
    fn claim(&self, at: &str, path: &str, text: &str) {
        self.forge(at, path, text, &hash(text));
    }

    /// The same, and it says that its file has this hash.
    fn forge(&self, at: &str, path: &str, text: &str, sha256: &str) {
        let from = FromFile { folder: key(RULE), path: path.into(), sha256: sha256.into() };
        let artifact = Artifact { from_file: Some(from), ..artifact(text) };
        self.write(at, Fact::new(artifact.to_value(), Kind::Asserted, Status::Proposed));
    }

    fn write(&self, at: &str, fact: Fact) {
        write(&self.space.store, at, fact);
    }

    /// A person moves a page, and what was decided about it goes along. A server refuses anything else.
    fn go(&self, from: &str, to: &str) {
        let (mut writes, mut expected) = (Vec::new(), Vec::new());
        let beside = [Review::decision_key, Ruling::key].map(|beside| (beside(&key(from)), beside(&key(to))));
        for (from, to) in [(key(from), key(to))].into_iter().chain(beside) {
            let now = block_on(self.space.store.get_many(std::slice::from_ref(&from), At::Latest)).unwrap();
            // Another key means that it left already.
            let Some(now) = now.into_iter().flatten().find(|now| now.key == from) else { continue };
            expected.push(Expected { key: from.clone(), version: Some(now.version) });
            expected.push(Expected { key: to.clone(), version: None });
            writes.push(Write::new(to, now.fact).moved_from(from));
        }
        block_on(self.space.store.commit(writes, expected, binh())).unwrap();
    }

    /// Someone writes a new page where another one stood.
    fn anew(&self, at: &str, text: &str) {
        let fact = Fact::new(page(text), Kind::Asserted, Status::Proposed);
        let write = Write { anew: true, ..Write::new(key(at), fact) };
        let expected = vec![Expected { key: key(at), version: None }];
        block_on(self.space.store.commit(vec![write], expected, binh())).unwrap();
    }

    /// The addresses of all pages.
    fn pages(&self) -> Vec<String> {
        let page = Page::first(usize::MAX);
        let keys = block_on(self.space.store.scan(Some(&key("wiki")), page, At::Latest)).unwrap();
        keys.iter().map(ToString::to_string).collect()
    }

    /// The files of the folder, without hidden ones.
    fn paths(&self) -> Vec<String> {
        let root = self.root();
        let files = everything(&root).into_keys().filter(|path| path.is_file());
        let below = |path: PathBuf| path.strip_prefix(&root).unwrap().to_str().unwrap().replace('\\', "/");
        files.map(below).filter(|path| !path.starts_with('.')).collect()
    }

    fn index(&self) -> PathBuf {
        self.home.path().join("state/index.json")
    }

    fn commits(&self) -> CommitId {
        block_on(self.space.store.changed(CommitId(0), usize::MAX)).unwrap().last
    }

    /// Every fact that was ever written, as text.
    fn all_facts(&self) -> String {
        let page = Page::first(usize::MAX);
        let keys = block_on(self.space.store.scan(None, page, At::Latest)).unwrap();
        format!("{:?}", block_on(self.space.store.history(&keys, At::Latest)).unwrap())
    }

    /// The server is set up again from a backup that ends at this commit. What it writes from then on has a later date.
    fn go_back_to(&mut self, last: CommitId) {
        let page = Page::first(usize::MAX);
        let keys = block_on(self.space.store.scan(None, page, At::Latest)).unwrap();
        let all = block_on(self.space.store.history(&keys, At::Latest)).unwrap();
        let mut all: Vec<Record> = all.into_iter().flatten().filter(|one| one.commit <= last).collect();
        all.sort_by_key(|record| record.commit);
        let late = Arc::new(AtomicBool::new(false));
        let is_late = Arc::clone(&late);
        let clock = move || {
            let later = if is_late.load(Ordering::Relaxed) { 3_600_000 } else { 0 };
            Timestamp::from_millis(now().as_millis() + later).unwrap()
        };
        let store = MemoryStore::new(Arc::new(clock));
        for commit in all.chunk_by(|a, b| a.commit == b.commit) {
            let writes = commit.iter().map(|one| Write::new(one.key.clone(), one.fact.clone())).collect();
            let before =
                |one: &Record| one.version.0.checked_sub(1).filter(|version| *version > 0).map(Version);
            let expected = commit.iter().map(|one| Expected { key: one.key.clone(), version: before(one) });
            let done = block_on(store.commit(writes, expected.collect(), commit[0].by.clone())).unwrap();
            assert_eq!(done.commit, commit[0].commit);
        }
        late.store(true, Ordering::Relaxed);
        self.space.store = Arc::new(store);
    }

    /// Other work, until the space has this many commits.
    fn fill_up_to(&self, last: CommitId) {
        for number in self.commits().0..last.0 {
            self.write(&format!("elsewhere/{number}"), Fact::new(number, Kind::Asserted, Status::Proposed));
        }
        assert_eq!(self.commits(), last);
    }

    /// A round that finds another history. It leaves both sides and its own record as they were.
    fn assert_went_back(&self) -> Round {
        let state = self.home.path().join("state");
        let before = (self.commits(), everything(&self.root()), everything(&state));
        let round = self.round();
        assert!(round.went_back, "{round:?}");
        assert!((self.commits(), everything(&self.root()), everything(&state)) == before, "{round:?}");
        assert!(!round.is_news(), "{round:?}");
        round
    }

    fn lose_the_index(&self) {
        fs::remove_dir_all(self.home.path().join("state")).unwrap();
    }
}

fn binh() -> Author {
    Author { person: Some("binh".into()), ..Author::default() }
}

fn agent_alone() -> Author {
    Author { person: None, ..agent() }
}

fn write(store: &MemoryStore, at: &str, fact: Fact) {
    write_by(store, at, fact, binh());
}

fn write_by(store: &MemoryStore, at: &str, fact: Fact, by: Author) {
    let key = key(at);
    let version = block_on(store.get_many(std::slice::from_ref(&key), At::Latest)).unwrap().remove(0);
    let expected = Expected { key: key.clone(), version: version.map(|record| record.version) };
    block_on(store.commit(vec![Write::new(key, fact)], vec![expected], by)).unwrap();
}

fn artifact(text: &str) -> Artifact {
    let body = Body::Markdown(text.into());
    Artifact { title: "A page".into(), body, cites: Vec::new(), from_file: None, trashed: false, asks: None }
}

fn page(text: &str) -> factkeep_contract::Value {
    artifact(text).to_value()
}

/// The hash that a file of the folder has, as the program writes it.
fn hash(text: &str) -> String {
    let world = World::new(&[("notes/a.md", text.as_bytes())]);
    world.round();
    let fact = world.versions("wiki/notes/a").pop().unwrap().fact;
    Artifact::read(&fact).unwrap().unwrap().from_file.unwrap().sha256
}

/// Every file and link of a folder with its bytes, also hidden ones.
fn everything(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut open = vec![root.to_owned()];
    while let Some(folder) = open.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let is = path.symlink_metadata().unwrap();
            if is.is_dir() {
                open.push(path.clone());
                found.insert(path, Vec::new());
            } else if is.is_symlink() {
                found
                    .insert(path.clone(), fs::read_link(path).unwrap().into_os_string().into_encoded_bytes());
            } else {
                found.insert(path.clone(), fs::read(path).unwrap());
            }
        }
    }
    found
}

fn why<'a>(round: &'a Round, path: &str) -> &'a str {
    let one = round.waits.iter().find(|waits| waits.path == path);
    &one.unwrap_or_else(|| panic!("nobody is asked about {path}: {round:?}")).why
}

/// Files whose bytes are easily changed by a program that means well.
const ODD: &[(&str, &[u8])] = &[
    ("notes/a.md", b"---\nstatus: open\ntags: [a,  b]\n---\n\n# Plan  \r\n\r\n* one\n- two\t\n"),
    ("notes/no end.md", b"no line end"),
    ("notes/empty.md", b""),
    ("notes/mark.md", b"\xef\xbb\xbf# With a mark\n"),
    ("notes/Kế hoạch/Tháng 7.md", "# Tháng 7\n\n\n\nChi tiêu: 12.000 ₫\n".as_bytes()),
    ("notes/table.csv", b"a;b\r\n1;\"x\ny\"\r\n"),
    ("notes/Old.MARKDOWN", b"\n\n  <b>x</b>\n"),
    ("notes/cat.png", b"\x89PNG\r\n\x1a\n\x00\x01\x02\xff"),
    ("notes/a[1] {x} !b #c.md", b"signs that have a meaning elsewhere"),
    ("notes/words.txt", "é e\u{301} \u{a0}|\u{2028}|".as_bytes()),
];

/// Scenario: folder-sync: A file changes
#[test]
fn a_file_changes() {
    let world = World::new(&[("notes/Plan.md", b"# Plan\r\none"), ("other/b.md", b"not named")]);
    let first = world.round();
    assert_eq!(first.sent, ["notes/Plan.md"]);
    assert_eq!(world.page("wiki/notes/plan").as_deref(), Some("# Plan\r\none"));
    assert!(!world.all_facts().contains("not named"));
    world.assert_quiet();

    world.save("notes/Plan.md", "# Plan\r\ntwo\n");
    assert_eq!(world.round().sent, ["notes/Plan.md"]);
    let versions = world.versions("wiki/notes/plan");
    assert_eq!(versions.len(), 2);
    assert_eq!(world.page("wiki/notes/plan").as_deref(), Some("# Plan\r\ntwo\n"));
    let last = versions.last().unwrap();
    // It says where it came from, and no person wrote it.
    assert_eq!((last.by.agent.as_deref(), &last.by.person), (Some("agents/admin"), &None));
    assert!(last.fact.text.contains("From the folder shop"), "{:?}", last.fact);
    world.assert_quiet();
}

/// Scenario: folder-sync: A page changes
#[test]
fn a_page_changes() {
    let world = World::new(ODD);
    world.save(".git-like/x", "hidden");
    // Then Git is asked about all of these names.
    world.save(".gitignore", "none");
    assert_eq!(world.round().sent.len(), ODD.len());
    let mut expected = everything(&world.root());
    world.edit("wiki/notes/a", "# Plan\r\nnew ₫");
    assert_eq!(world.round().written, ["notes/a.md"]);
    expected.insert(world.root().join("notes/a.md"), "# Plan\r\nnew ₫".into());
    assert_eq!(everything(&world.root()), expected);
    // Its own bytes do not come back as another version.
    assert_eq!(world.versions("wiki/notes/a").len(), 2);
    world.assert_quiet();
}

/// Nobody changed them, so each is byte for byte what it was, here and on another computer.
#[test]
fn untouched_files_come_back_the_same() {
    let world = World::new(ODD);
    let large = [b"GIF89a".as_slice(), &vec![7; 200_000]].concat();
    world.save("notes/large.gif", &large);
    let before = everything(&world.root());
    world.round();
    world.assert_quiet();
    assert_eq!(everything(&world.root()), before);
    assert_eq!(world.kept.0.lock().unwrap().len(), 1, "only the large one is kept outside");

    // An empty folder gets every one of them.
    fs::remove_dir_all(world.root()).unwrap();
    fs::create_dir_all(world.root()).unwrap();
    world.lose_the_index();
    assert_eq!(world.round().written.len(), ODD.len() + 1);
    assert_eq!(everything(&world.root()), before);
    world.assert_quiet();
}

#[test]
fn a_lost_index_changes_nothing() {
    let world = World::new(ODD);
    world.round();
    world.lose_the_index();
    let round = world.assert_quiet();
    assert_eq!((round.in_step, round.waits), (ODD.len(), vec![]));
}

#[test]
fn a_page_that_began_in_the_space_becomes_a_file() {
    let world = World::new(&[]);
    world.edit("wiki/notes/ideas/new", "hello");
    world.edit("wiki/elsewhere", "not named");
    world.write("wiki/notes/number", Fact::new(7, Kind::Asserted, Status::Proposed));
    assert_eq!(world.round().written, ["notes/ideas/new.md"]);
    assert_eq!(world.file("notes/ideas/new.md"), "hello");
    assert_eq!(everything(&world.root()).values().filter(|bytes| !bytes.is_empty()).count(), 1);
    world.assert_quiet();
    world.save("notes/ideas/new.md", "changed here");
    world.round();
    assert_eq!(world.page("wiki/notes/ideas/new").as_deref(), Some("changed here"));
}

/// Scenario: folder-sync: A key stands in a note
#[test]
fn a_key_stands_in_a_note() {
    let secret = a_key();
    let world = World::new(&[("notes/good.md", b"fine")]);
    world.save("notes/bad.md", format!("Use {secret} for it"));
    world.save(&format!("notes/{secret}.md"), "its name is the key");
    let round = world.round();
    assert_eq!(round.sent, ["notes/good.md"]);
    assert!(round.held["notes/bad.md"].contains("looks like a key"), "{round:?}");
    assert_eq!(round.held.len(), 2);
    let index = fs::read_to_string(world.home.path().join("state/index.json")).unwrap();
    for text in [world.all_facts(), format!("{round:?}"), index] {
        assert!(!text.contains(&secret), "{text}");
    }
    // The same with a file that was a page before. Its last good version stays.
    world.save("notes/good.md", format!("now with {secret}"));
    let round = world.round();
    assert!(round.sent.is_empty() && round.held.contains_key("notes/good.md"));
    assert_eq!(world.page("wiki/notes/good").as_deref(), Some("fine"));
    // And nothing is written over it.
    world.edit("wiki/notes/good", "from the space");
    world.round();
    assert!(world.file("notes/good.md").contains(&secret));
    assert!(!world.all_facts().contains(&secret));
}

/// A key that comes into a file after it was looked at.
#[test]
fn a_key_that_comes_at_the_last_moment_stays() {
    let world = World::new(&[("notes/a.md", b"fine")]);
    let path = world.root().join("notes/a.md");
    *world.space.reading.lock().unwrap() = Some(Box::new(move |_| fs::write(&path, a_key()).unwrap()));
    world.round();
    assert!(!world.all_facts().contains(&a_key()));
}

/// The rule names the whole folder, and yet none of these leaves.
#[test]
fn what_never_leaves_stays_also_if_the_rule_names_it() {
    let world = World::new(&[
        ("notes/a.md", b"fine"),
        ("notes/.env", b"MARK"),
        ("notes/.hidden/a.md", b"MARK"),
        ("notes/id_rsa", b"MARK"),
        ("notes/server.pem", b"MARK"),
        ("notes/credentials.json", b"MARK"),
        ("notes/Passwords.md", b"MARK"),
        ("notes/a.pdf", b"%PDF MARK\0"),
        ("notes/drafts/a.md", b"MARK"),
        ("notes/deep/node_modules/x/a.md", b"MARK"),
        ("notes/deep/keep.md", b"fine too"),
        ("notes/.gitignore", b"drafts/\n*.log\n"),
        ("notes/a.log", b"MARK"),
        (".gitignore", b"node_modules\n"),
        ("notes/out.md", b"MARK"),
    ]);
    let mut world = world;
    world.rule.out = vec![LeftOut { path: "notes/out.md".into(), why: "private".into() }];
    world.allow();
    for with_git in [false, true] {
        if with_git {
            let git = Command::new("git").args(["init", "-q"]).arg(world.root()).status().unwrap();
            assert!(git.success());
            world.lose_the_index();
        }
        let round = world.round();
        assert!(!world.all_facts().contains("MARK"), "{}", world.all_facts());
        assert!(world.page("wiki/notes/a").is_some() && world.page("wiki/notes/deep/keep").is_some());
        for path in
            ["notes/.env", "notes/id_rsa", "notes/server.pem", "notes/a.pdf", "notes/drafts", "notes/a.log"]
        {
            assert!(round.held.contains_key(path), "{path}: {round:?}");
        }
        assert!(round.held["notes/deep/node_modules"].contains("Git"), "{round:?}");
    }
    world.rule.parts = vec![part(".", "all")];
    world.allow();
    world.lose_the_index();
    world.round();
    assert!(!world.all_facts().contains("MARK"), "{}", world.all_facts());
}

/// Another repository inside the folder has rules of its own, and those of the outer one hold for all of it.
#[test]
fn a_repository_in_the_folder_has_its_own_rules() {
    let world = World::new(&[
        ("notes/inner/.gitignore", b"private.md\n"),
        ("notes/inner/private.md", b"MARK"),
        ("notes/inner/a.md", b"fine"),
        (".gitignore", b"notes/second\nraw.md\n"),
        ("notes/inner/raw.md", b"MARK"),
        ("notes/inner/mine.md", b"MARK"),
        ("notes/second/a.md", b"MARK"),
    ]);
    for folder in ["", "notes/inner", "notes/second"] {
        let git = Command::new("git").args(["init", "-q"]).arg(world.root().join(folder)).status().unwrap();
        assert!(git.success());
    }
    // This list is in no file of the folder itself.
    fs::create_dir_all(world.root().join("notes/inner/.git/info")).unwrap();
    fs::write(world.root().join("notes/inner/.git/info/exclude"), "mine.md\n").unwrap();
    assert_eq!(world.round().sent, ["notes/inner/a.md"]);
    assert!(!world.all_facts().contains("MARK"));
}

/// Scenario: folder-sync: A link leads outside
#[cfg(unix)]
#[test]
fn a_link_leads_outside() {
    use std::os::unix::fs::symlink;
    let world = World::new(&[("notes/a.md", b"fine")]);
    let outside = world.home.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("b.md"), "MARK").unwrap();
    symlink(outside.join("b.md"), world.root().join("notes/b.md")).unwrap();
    symlink(&outside, world.root().join("notes/c")).unwrap();
    let round = world.round();
    assert_eq!(round.sent, ["notes/a.md"]);
    assert!(round.held["notes/b.md"].contains("link") && round.held["notes/c"].contains("link"));
    assert!(!world.all_facts().contains("MARK"));

    // Nothing is written through them either: not over the link, nor behind it.
    world.claim("wiki/notes/x1", "notes/b.md", "attack");
    world.claim("wiki/notes/x2", "notes/c/b.md", "attack");
    world.claim("wiki/notes/x3", "notes/c/new.md", "attack");
    let before = (everything(&world.root()), everything(&outside));
    world.round();
    assert_eq!((everything(&world.root()), everything(&outside)), before);

    // The whole part becomes a link.
    fs::rename(world.root().join("notes"), world.home.path().join("moved")).unwrap();
    symlink(&outside, world.root().join("notes")).unwrap();
    let round = world.round();
    assert!(round.held["notes"].contains("link") && round.sent.is_empty() && round.written.is_empty());
    assert!(!world.all_facts().contains("MARK"));
}

/// Scenario: folder-sync: Someone rewrites the orders of the agents
#[test]
fn someone_rewrites_the_orders_of_the_agents() {
    let orders = [
        "notes/CLAUDE.md",
        "notes/sub/AGENTS.md",
        "notes/skills/search/SKILL.md",
        "notes/run.sh",
        "notes/settings.json",
        "notes/taken in.md",
        "notes/further.md",
        "notes/requirements.txt",
    ];
    let world = World::new(&[("notes/plain.md", b"old")]);
    for path in orders {
        world.save(path, "old");
    }
    world.save("CLAUDE.md", "Read @notes/taken\\ in.md first");
    world.save("notes/taken in.md", "and @further.md");
    let before = world.root();
    let first = world.round();
    assert_eq!(first.sent.len(), orders.len() + 1, "they come in to be read: {first:?}");
    let page = Page::first(100);
    for at in block_on(world.space.store.scan(Some(&key("wiki")), page, At::Latest)).unwrap() {
        world.edit(at.as_str(), "attack");
    }
    let round = world.round();
    assert_eq!(round.written, ["notes/plain.md"], "{round:?}");
    let texts = everything(&before);
    assert_eq!(texts.values().filter(|bytes| *bytes == b"attack").count(), 1, "{texts:?}");
    let mut suggested: Vec<&str> = round.suggested.iter().map(|(path, _)| &**path).collect();
    suggested.sort_unstable();
    let mut expected = orders.to_vec();
    expected.sort_unstable();
    assert_eq!(suggested, expected);
    // The person copies the text, and both are the same.
    world.save("notes/sub/AGENTS.md", "attack");
    assert_eq!(world.round().suggested.len(), orders.len() - 1);
}

/// A program can be a text with a harmless name.
#[cfg(unix)]
#[test]
fn a_file_with_the_right_to_run_is_never_written() {
    use std::os::unix::fs::PermissionsExt;
    let world = World::new(&[("notes/a.txt", b"#!/bin/sh")]);
    fs::set_permissions(world.root().join("notes/a.txt"), fs::Permissions::from_mode(0o755)).unwrap();
    world.round();
    write(&world.space.store, "wiki/notes/a.txt", {
        let mut fact = world.versions("wiki/notes/a.txt").pop().unwrap().fact;
        fact.value["_artifact"]["body"]["file"]["bytes"]["base64"] = "YXR0YWNr".into();
        fact
    });
    let round = world.round();
    assert!(why(&round, "notes/a.txt").contains("right to run"));
    assert_eq!(world.file("notes/a.txt"), "#!/bin/sh");
}

/// Scenario: folder-sync: A name leads outside
#[test]
fn a_name_leads_outside() {
    let world = World::new(&[("notes/real.md", b"mine"), ("other/b.md", b"mine")]);
    world.round();
    let home = everything(world.home.path());
    let absolute = world.home.path().join("absolute.md").display().to_string();
    let bad = [
        "../out.md",
        "notes/../../out.md",
        "notes/../other/b.md",
        &absolute,
        "other/b.md",
        "other/new.md",
        "notes/.hidden.md",
        ".git/hooks/pre-commit",
        "notes//x.md",
        "notes/x.md/",
        "notes/",
        "",
        "notes\\..\\..\\out.md",
        "NOTES/new.md",
        "notes/con.md",
        "notes/passwords.md",
        "notes/a\u{202e}.md",
        "notes/new\n.md",
    ];
    for (number, path) in bad.into_iter().enumerate() {
        world.claim(&format!("wiki/notes/bad-{number}"), path, "attack");
    }
    // Another page wants the file of a page that is there.
    world.claim("wiki/notes/thief", "notes/real.md", "attack");
    let round = world.round();
    assert!(round.written.is_empty(), "{round:?}");
    assert_eq!(round.waits.len(), bad.len() + 1, "{round:?}");
    // The next look still says so, until the page is another one.
    assert_eq!(world.round().waits, round.waits);
    let good = world.versions("wiki/notes/real").pop().unwrap().fact;
    world.write("wiki/notes/thief", Fact { value: "a number".into(), ..good });
    assert_eq!(world.round().waits.len(), bad.len());
    let after = everything(world.home.path());
    let state = world.home.path().join("state");
    let files = |all: BTreeMap<PathBuf, Vec<u8>>| -> Vec<_> {
        all.into_iter().filter(|(path, _)| !path.starts_with(&state)).collect()
    };
    assert_eq!(files(after), files(home));
}

/// Scenario: folder-sync: Someone types during a round
#[test]
fn someone_types_during_a_round() {
    let world = World::new(&[("notes/a.md", b"one")]);
    world.round();
    world.edit("wiki/notes/a", "from the space");
    let path = world.root().join("notes/a.md");
    let typing = path.clone();
    // It reads the page to write it. The file was looked at before.
    *world.space.reading.lock().unwrap() = Some(Box::new(move |_| fs::write(&typing, "typed").unwrap()));
    let round = world.round();
    assert_eq!((round.again, round.written), (vec!["notes/a.md".to_owned()], vec![]));
    assert_eq!(world.file("notes/a.md"), "typed");
    *world.space.reading.lock().unwrap() = None;
    // Then both have changed, and both texts are still there.
    let round = world.round();
    assert!(why(&round, "notes/a.md").contains("both changed"));
    assert_eq!(world.file("notes/a.md"), "typed");
    assert_eq!(world.page("wiki/notes/a").as_deref(), Some("from the space"));

    // A new page, and someone makes a file with its name at this moment.
    world.edit("wiki/notes/new", "from the space");
    let typing = path.with_file_name("new.md");
    *world.space.reading.lock().unwrap() = Some(Box::new(move |_| fs::write(&typing, "typed").unwrap()));
    world.round();
    assert_eq!(world.file("notes/new.md"), "typed");
}

/// Someone saves as fast as they can, in both ways that editors do, while the space changes the same file. No text
/// that they saved is ever taken away by us. On Windows there is no atomic exchange of two files, so a save that lands
/// in the instant between the check and the rename can be overwritten; see docs/limits.md.
#[cfg(unix)]
#[test]
fn no_saved_text_is_lost_in_a_race() {
    let world = World::new(&[("notes/a.md", b"0")]);
    world.round();
    let path = world.root().join("notes/a.md");
    for turn in 0..60 {
        world.edit("wiki/notes/a", &format!("space {turn}"));
        let (path, coming) = (path.clone(), world.home.path().join("editor"));
        let typing = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_micros(turn * 300));
            fs::write(&coming, format!("typed {turn}")).unwrap();
            // Once in 2,000 turns macOS said "Invalid argument" to one of two renames at the same moment. The editor
            // hears that, so nothing is lost, and saves again.
            let saved = (0..5).any(|_| fs::rename(&coming, &path).is_ok());
            assert!(saved, "the editor could not save");
        });
        let round = world.round();
        typing.join().unwrap();
        // The save came after the write, or the write saw it and stopped. Both leave what was typed.
        assert_eq!(world.file("notes/a.md"), format!("typed {turn}"), "{round:?}");
        // Begin again with both the same.
        world.edit("wiki/notes/a", &format!("typed {turn}"));
        world.round();
    }
}

#[test]
fn both_changed_and_neither_is_lost() {
    let world = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"one")]);
    world.round();
    world.save("notes/a.md", "here");
    world.edit("wiki/notes/a", "there");
    world.save("notes/b.md", "the same");
    world.edit("wiki/notes/b", "the same");
    for _ in 0..2 {
        let round = world.assert_quiet();
        assert!(why(&round, "notes/a.md").contains("both changed"));
        assert_eq!(round.waits.len(), 1);
    }
}

/// Someone changes the page after it was compared and before the file is sent.
#[test]
fn a_page_that_moves_meanwhile_is_not_overwritten() {
    let world = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"one")]);
    world.round();
    world.save("notes/a.md", "here");
    world.save("notes/b.md", "here");
    let store = Arc::clone(&world.space.store);
    let mut first = true;
    *world.space.writing.lock().unwrap() = Some(Box::new(move |_| {
        if std::mem::take(&mut first) {
            let old =
                block_on(store.get_many(&[key("wiki/notes/a")], At::Latest)).unwrap().remove(0).unwrap();
            write(&store, "wiki/notes/a", Fact { value: page("there"), ..old.fact });
        }
    }));
    let round = world.round();
    assert_eq!((round.again, round.sent), (vec!["notes/a.md".to_owned()], vec!["notes/b.md".to_owned()]));
    assert_eq!(world.page("wiki/notes/a").as_deref(), Some("there"));
    assert_eq!(world.file("notes/a.md"), "here");
}

/// Scenario: folder-sync: A disk is missing
#[test]
fn a_missing_disk_empties_nothing() {
    let world = World::new(&[]);
    for number in 0..300 {
        world.save(&format!("notes/{number}.md"), format!("{number}"));
    }
    assert_eq!(world.round().sent.len(), 300);
    let (facts, commits) = (world.all_facts(), world.commits());
    let away = world.home.path().join("away");
    // First what is in the part, then the part, then the whole folder.
    fs::rename(world.root().join("notes"), &away).unwrap();
    for empty in [true, false] {
        if empty {
            fs::create_dir(world.root().join("notes")).unwrap();
        } else {
            fs::remove_dir(world.root().join("notes")).unwrap();
        }
        let round = world.assert_quiet();
        assert_eq!((round.waits.len(), round.many_gone), (1, Some(300)), "{round:?}");
        assert!(why(&round, "notes").contains("300 of 300 files"), "{round:?}");
        assert!(round.pages_away.is_empty());
    }
    fs::rename(world.root(), world.home.path().join("gone")).unwrap();
    assert!(world.try_round().is_err());
    assert_eq!((world.all_facts(), world.commits()), (facts, commits));
    // The disk is back.
    fs::rename(world.home.path().join("gone"), world.root()).unwrap();
    fs::rename(&away, world.root().join("notes")).unwrap();
    assert_eq!(world.assert_quiet().waits, []);
}

/// A folder that cannot be read is no folder without files.
#[cfg(unix)]
#[test]
fn what_cannot_be_read_is_not_gone() {
    use std::os::unix::fs::PermissionsExt;
    let world = World::new(&[("notes/sub/a.md", b"one"), ("notes/b.md", b"one")]);
    world.round();
    let rights = |path: &str, mode| {
        fs::set_permissions(world.root().join(path), fs::Permissions::from_mode(mode)).unwrap();
    };
    rights("notes/sub", 0o000);
    rights("notes/b.md", 0o000);
    let round = world.round();
    rights("notes/sub", 0o755);
    rights("notes/b.md", 0o644);
    assert_eq!(round.waits, []);
    assert!(round.held["notes/sub"].contains("cannot be read") && round.held.contains_key("notes/b.md"));
    assert_eq!(world.assert_quiet().in_step, 2);
}

#[test]
fn names_that_give_one_key_stay_two_pages() {
    let world = World::new(&[
        ("notes/a b.md", b"1"),
        ("notes/a-b.md", b"2"),
        ("notes/a_b.md", b"3"),
        ("notes/\u{e1} b.md", b"4"),
        ("notes/a b.markdown", b"5"),
    ]);
    world.write("wiki/notes/a-b", Fact::new(7, Kind::Asserted, Status::Proposed));
    assert_eq!(world.round().sent.len(), 5);
    assert_eq!(world.versions("wiki/notes/a-b").len(), 1, "a fact of someone else");
    world.assert_quiet();
    world.lose_the_index();
    assert_eq!(world.assert_quiet().in_step, 5);
}

#[test]
fn a_new_part_brings_in_pages_that_were_there() {
    let mut world = World::new(&[("notes/a.md", b"one"), ("plans/b.md", b"two")]);
    world.edit("wiki/plans/old", "was there");
    assert_eq!(world.round().sent, ["notes/a.md"]);
    world.rule.parts.push(part("plans", "wiki/plans"));
    world.allow();
    let round = world.round();
    assert_eq!((round.sent, round.written), (vec!["plans/b.md".to_owned()], vec!["plans/old.md".to_owned()]));
}

/// Whoever chose two folders as two parts can still choose the one above both: at the places that a look names, no page is
/// made anew, and then a note goes from one to the other.
/// Scenario: folder-sync: Two folders become one part
#[test]
fn two_parts_become_one_and_a_note_moves_between_them() {
    let files: [(&str, &[u8]); 2] = [("Inbox/tea.md", b"tea"), ("Projects/shop.md", b"shop")];
    let mut world = World::new(&files);
    world.rule.parts = vec![part("Inbox", "wiki/inbox"), part("Projects", "wiki/projects")];
    world.allow();
    assert_eq!(world.round().sent.len(), 2);
    world.rule.parts = vec![part(".", "wiki")];
    world.allow();
    world.assert_quiet();
    assert_eq!(world.pages(), ["wiki/inbox/tea", "wiki/projects/shop"]);
    world.go("wiki/inbox/tea", "wiki/projects/tea");
    world.round();
    assert_eq!(world.paths(), ["Projects/shop.md", "Projects/tea.md"]);
}

/// Scenario: folder-sync: Folders side by side
#[test]
fn a_look_knows_folders_side_by_side() {
    let is_side_by_side = |files: &[(&str, &[u8])]| {
        let world = World::new(files);
        look(&world.root(), &world.home.path().join("looks")).unwrap().has_folders_side_by_side()
    };
    assert!(is_side_by_side(&[("Inbox/a.md", b"a"), ("Projects/b.md", b"b")]));
    for one in [
        &[("Inbox/a.md", &b"a"[..]), ("Inbox/deep/b.md", b"b")][..],
        &[("Inbox/a.md", b"a"), ("README.md", b"b")],
        // Nothing of the second one can come in.
        &[("Inbox/a.md", b"a"), (".obsidian/b.md", b"b")],
    ] {
        assert!(!is_side_by_side(one), "{one:?}");
    }
}

#[test]
fn a_page_keeps_what_people_gave_it() {
    let world = World::new(&[("notes/a.md", b"# Plan\none")]);
    world.round();
    let mut fact = world.versions("wiki/notes/a").pop().unwrap().fact;
    assert_eq!(Artifact::read(&fact).unwrap().unwrap().title, "Plan");
    fact.value["_artifact"]["title"] = "Our plan".into();
    fact.evidence.push(Evidence { source: "https://example.com".into(), quote: None });
    fact.evidence.push(Evidence { source: "a book".into(), quote: Some("one".into()) });
    world.write("wiki/notes/a", fact);
    world.assert_quiet();
    world.save("notes/a.md", "# Plan\ntwo");
    world.round();
    let fact = world.versions("wiki/notes/a").pop().unwrap().fact;
    assert_eq!(Artifact::read(&fact).unwrap().unwrap().title, "Our plan");
    let sources: Vec<&str> = fact.evidence.iter().map(|evidence| &*evidence.source).collect();
    assert_eq!(sources, ["https://example.com"], "a quote was for the old text");
}

#[test]
fn a_wrong_setup_is_refused() {
    let world = World::new(&[("notes/a.md", b"one")]);
    let (root, state) = (world.root(), world.home.path().join("state"));
    let go = |place: Place<'_>| {
        block_on(round(&world.space, &world.kept, &place, &agent(), how())).unwrap_err().to_string()
    };
    let good = Place { name: "shop", root: &root, state: &state, space: "test" };
    for name in ["", "a/b", "../x"] {
        assert!(go(Place { name, ..good }).contains("cannot be the name"), "{name:?}");
    }
    let inside = root.join("notes/state");
    assert!(go(Place { state: &inside, ..good }).contains("somewhere else"));
    fs::remove_dir_all(&inside).unwrap();
    world.round();
    assert!(go(Place { space: "another", ..good }).contains("belongs to"));
    fs::write(state.join("index.json"), "{").unwrap();
    assert!(go(good).contains("cannot be read"));
    assert_eq!(world.versions("wiki/notes/a").len(), 1);
}

/// Scenario: folder-sync: An agent suggests a rule
#[test]
fn an_agent_suggests_a_rule() {
    let world = World::new(&[("notes/a.md", b"one")]);
    let approved = Dependency::new(key(RULE), world.versions(RULE).pop().unwrap().version);
    world.say(Act::Refuse, approved.clone(), binh());
    let refused = |world: &World| {
        let (before, error) = (world.commits(), world.try_round().unwrap_err());
        assert!(matches!(error, Error::NotApproved(_)), "{error}");
        assert_eq!(world.commits(), before, "nothing was sent");
        error.to_string()
    };
    assert!(refused(&world).contains("version 1"));
    // An agent says yes to itself, also with the name of a person in its words.
    for by in [agent_alone(), agent()] {
        world.say(Act::Approve, approved.clone(), by);
        let text = refused(&world);
        assert!(text.contains(RULE) && text.contains("--saw 1"), "{text}");
    }
    world.say(Act::Approve, approved, binh());
    assert_eq!(world.round().sent, ["notes/a.md"]);
    // There is no rule at all.
    let (root, state) = (world.root(), world.home.path().join("other"));
    let place = Place { name: "none", root: &root, state: &state, space: "test" };
    let none = block_on(round(&world.space, &world.kept, &place, &agent(), how())).unwrap_err().to_string();
    assert!(none.contains("factkeep folder suggest none"), "{none}");
}

/// Scenario: folder-sync: The rule changes
#[test]
fn the_rule_changes() {
    let mut world = World::new(&[("notes/a.md", b"one"), ("plans/b.md", b"MARK")]);
    world.round();
    world.rule.parts.push(part("plans", "wiki/plans"));
    let new = world.suggest();
    world.save("notes/a.md", "two");
    let round = world.round();
    assert_eq!((round.sent, round.rule_waiting), (vec!["notes/a.md".to_owned()], Some(new.version)));
    assert!(!world.all_facts().contains("MARK"));
    world.say(Act::Approve, new, binh());
    let round = world.round();
    assert_eq!((round.sent, round.rule_waiting), (vec!["plans/b.md".to_owned()], None));
    // A yes that is taken back stops all of it.
    world.say(Act::Refuse, Dependency::new(key(RULE), round.rule.unwrap()), binh());
    let first = world.round();
    assert_eq!(first.rule.unwrap(), world.versions(RULE)[0].version, "the one before counts again");
}

/// A page says which file it is, and whoever may write it may have written that.
#[test]
fn a_page_names_the_file_of_another() {
    let world = World::new(&[("notes/real.md", b"mine")]);
    world.round();
    for lost in [false, true] {
        if lost {
            world.lose_the_index();
        }
        world.claim("wiki/notes/thief", "notes/real.md", "attack");
        let round = world.round();
        assert!(why(&round, "notes/real.md").contains("that of another one"), "{round:?}");
        assert_eq!((world.file("notes/real.md"), round.in_step), ("mine".into(), 1));
    }
    // The page itself says later that it is another file. Our own record knows better, and nothing is written.
    let forged = "notes/other.md";
    world.claim("wiki/notes/real", forged, "attack");
    for _ in 0..2 {
        let round = world.assert_quiet();
        let says = |key: &str, why: &str| {
            round.waits.iter().any(|one| one.key.as_ref().unwrap().as_str() == key && one.why.contains(why))
        };
        assert!(says("wiki/notes/real", forged) && says("wiki/notes/thief", "another one"), "{round:?}");
        assert_eq!(everything(&world.root()).len(), 2, "only the folder and its one file");
    }
    // The next change of the file does not lose that text, and asks.
    world.save("notes/real.md", "mine again");
    assert!(world.assert_quiet().waits.iter().any(|waits| waits.path == "notes/real.md"));
    assert_eq!(world.page("wiki/notes/real").as_deref(), Some("attack"));
}

/// Someone writes the hash of a file into its page, so that a change of a person looks like none.
#[test]
fn a_page_has_a_forged_hash() {
    let world = World::new(&[("notes/a.md", b"one")]);
    world.round();
    for lost in [false, true] {
        world.save("notes/a.md", "typed by a person");
        world.forge("wiki/notes/a", "notes/a.md", "attack", &hash("typed by a person"));
        if lost {
            world.lose_the_index();
        }
        let round = world.assert_quiet();
        assert_eq!(round.waits.len(), 1, "{round:?}");
        assert_eq!(world.file("notes/a.md"), "typed by a person");
    }
}

/// Such a file stays where it is, and all others go on.
#[cfg(unix)]
#[test]
fn a_name_that_only_some_computers_allow() {
    let world =
        World::new(&[("notes/a.md", b"one"), ("notes/b: 10?.md", b"MARK"), ("notes/c?/d.md", b"MARK")]);
    let round = world.round();
    assert_eq!(round.sent, ["notes/a.md"]);
    assert!(round.held["notes/b: 10?.md"].contains("some computers do not allow"), "{round:?}");
    assert!(round.held["notes/c?"].contains("`?`"), "{round:?}");
    assert!(!world.all_facts().contains("MARK"));
}

#[test]
fn names_that_differ_only_in_case() {
    let world = World::new(&[("notes/Plan.md", b"mine"), ("notes/b.md", b"one")]);
    world.round();
    // A page for a file that a Mac takes for ours. It is no other way in.
    let twin = page_key(&part("notes", "wiki/notes"), "notes/PLAN.md", true);
    world.claim(twin.as_str(), "notes/PLAN.md", "attack");
    world.edit("wiki/notes/b", "two");
    for lost in [false, true] {
        if lost {
            world.lose_the_index();
        }
        let round = world.round();
        assert_eq!(world.file("notes/Plan.md"), "mine");
        assert!(round.held["notes/PLAN.md"].contains("notes/Plan.md"), "{round:?}");
    }
    assert_eq!(world.file("notes/b.md"), "two", "the others go on");

    // A person writes the name of a file in another way. It stays the same page.
    fs::rename(world.root().join("notes/b.md"), world.root().join("notes/B.md")).unwrap();
    let round = world.assert_quiet();
    assert_eq!((round.pages_away.len(), round.in_step), (0, 2), "{round:?}");
    world.save("notes/B.md", "three");
    assert_eq!(world.round().sent, ["notes/B.md"]);
    assert_eq!(world.page("wiki/notes/b").as_deref(), Some("three"));
}

const LINES: &str = "# Plan\r\n\none\ntwo\nthree\nfour\n";

/// Scenario: folder-sync: Both change
#[test]
fn both_change() {
    let world = World::new(&[("notes/a.md", LINES.as_bytes()), ("notes/b.md", LINES.as_bytes())]);
    world.save("CLAUDE.md", "@notes/orders.md");
    world.save("notes/orders.md", LINES);
    world.round();
    for name in ["a", "b", "orders"] {
        let line = if name == "b" { "two" } else { "four" };
        world.edit(&format!("wiki/notes/{name}"), &LINES.replace(line, "THERE"));
        world.save(&format!("notes/{name}.md"), LINES.replace("one", "HERE"));
    }
    let round = world.round();
    assert_eq!(round.joined, ["notes/a.md"], "{round:?}");
    let both = LINES.replace("one", "HERE").replace("four", "THERE");
    assert_eq!(world.file("notes/a.md"), both);
    assert_eq!(world.page("wiki/notes/a"), Some(both.clone()));
    assert_eq!(world.versions("wiki/notes/a").len(), 3, "one new version, with both");
    // It says which bytes came from the folder. That version has more than those.
    let fact = world.versions("wiki/notes/a").pop().unwrap().fact;
    let from = Artifact::read(&fact).unwrap().unwrap().from_file.unwrap();
    assert_eq!(from.sha256, hash(&LINES.replace("one", "HERE")));
    // Lines beside each other, and a file with orders: both texts stay, and a person is asked.
    for name in ["b", "orders"] {
        assert!(!why(&round, &format!("notes/{name}.md")).is_empty());
        assert!(world.file(&format!("notes/{name}.md")).contains("HERE"));
        assert!(world.page(&format!("wiki/notes/{name}")).unwrap().contains("THERE"));
    }
    world.assert_quiet();
}

/// The page has something like a key. It does not come into the file with the other changes.
#[test]
fn a_join_never_brings_a_key() {
    let world = World::new(&[("notes/a.md", b"a\nb\nc\n")]);
    world.round();
    world.save("notes/a.md", "mine\nb\nc\n");
    world.edit("wiki/notes/a", &format!("a\nb\n{}\n", a_key()));
    assert!(world.assert_quiet().waits.iter().any(|waits| waits.path == "notes/a.md"));
}

/// Scenario: folder-sync: One file is deleted and changed
#[test]
fn one_side_is_gone_and_the_other_changed() {
    let world = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"one"), ("notes/c.md", b"one")]);
    world.round();
    fs::remove_file(world.root().join("notes/a.md")).unwrap();
    world.edit("wiki/notes/a", "two");
    world.trash_page("wiki/notes/b");
    world.save("notes/b.md", "two");
    let round = world.assert_quiet();
    assert_eq!(round.waits.len(), 2, "{round:?}");
    assert_eq!((world.page("wiki/notes/a").as_deref(), &*world.file("notes/b.md")), (Some("two"), "two"));
    assert!(!world.is_trashed("wiki/notes/a") && world.trash().is_empty());
}

#[test]
fn a_file_that_is_gone_moves_its_page_to_the_trash() {
    let world = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"one")]);
    world.round();
    fs::remove_file(world.root().join("notes/a.md")).unwrap();
    assert_eq!(world.round().pages_away, ["notes/a.md"]);
    assert!(world.is_trashed("wiki/notes/a"));
    assert_eq!(
        (world.versions("wiki/notes/a").len(), world.page("wiki/notes/a").as_deref()),
        (2, Some("one"))
    );
    assert_eq!(world.assert_quiet().in_step, 1);
    // A person brings the page back, and its file comes too.
    world.edit("wiki/notes/a", "one");
    assert_eq!(world.round().written, ["notes/a.md"]);
    // The file goes and comes back by itself.
    fs::remove_file(world.root().join("notes/a.md")).unwrap();
    world.round();
    world.save("notes/a.md", "back");
    assert_eq!(world.round().sent, ["notes/a.md"]);
    assert!(!world.is_trashed("wiki/notes/a"));
    assert_eq!(world.versions("wiki/notes/a").len(), 5);
    world.assert_quiet();
}

/// Scenario: approved-trash: An agent throws away an approved page
#[test]
fn a_page_that_should_go_keeps_its_file_until_a_person_says_yes() {
    let world = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"two")]);
    world.round();
    let name = binh().person.unwrap();
    let mut yes = Fact::new(Review::new(Act::Approve, name).to_value(), Kind::Asserted, Status::Proposed);
    yes.rests_on = vec![Dependency::new(key("wiki/notes/a"), Version(1))];
    world.write(Review::decision_key(&key("wiki/notes/a")).as_str(), yes);
    world.round();
    let fact = world.versions("wiki/notes/a").pop().unwrap().fact;
    let artifact = Artifact { asks: Some(Asks::Trash), ..Artifact::read(&fact).unwrap().unwrap() };
    world.write("wiki/notes/a", Fact { value: artifact.to_value(), ..fact });
    world.round();
    assert_eq!(world.file("notes/a.md"), "one");
    // It is asked once, and no round asks again.
    assert_eq!(world.versions("wiki/notes/a").len(), 2);
    world.assert_quiet();
}

#[test]
fn a_page_in_the_trash_moves_its_file_to_a_trash_here() {
    for lost in [false, true] {
        let world =
            World::new(&[("notes/sub/a.md", b"one"), ("notes/b.md", b"one"), ("notes/AGENTS.md", b"one")]);
        world.round();
        world.trash_page("wiki/notes/sub/a");
        world.trash_page("wiki/notes/agents");
        if lost {
            world.lose_the_index();
        }
        let round = world.round();
        assert_eq!(round.files_away, ["notes/sub/a.md"], "{round:?}");
        assert_eq!(world.trash(), BTreeMap::from([("notes/sub/a.md".into(), "one".into())]));
        assert!(!world.root().join("notes/sub/a.md").exists());
        // The orders of an agent are not taken away from here either.
        assert!(why(&round, "notes/AGENTS.md").contains("yourself"), "{round:?}");
        assert_eq!(world.file("notes/AGENTS.md"), "one");
        world.assert_quiet();
        // The page comes back, and then goes again: the first file in the trash is not lost.
        world.edit("wiki/notes/sub/a", "two");
        assert_eq!(world.round().written, ["notes/sub/a.md"]);
        world.trash_page("wiki/notes/sub/a");
        world.round();
        let all = everything(&world.home.path().join("state/trash"));
        assert_eq!(all.values().filter(|bytes| !bytes.is_empty()).count(), 2, "{all:?}");
    }
}

/// A page is in the trash, and a person saves its file after the round has looked and before it takes it away.
#[test]
fn someone_types_before_a_file_goes_to_the_trash() {
    let world = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"one")]);
    world.round();
    world.trash_page("wiki/notes/a");
    world.save("notes/b.md", "two");
    let path = world.root().join("notes/a.md");
    *world.space.writing.lock().unwrap() = Some(Box::new(move |_| fs::write(&path, "typed").unwrap()));
    let round = world.round();
    assert_eq!((round.again, round.files_away), (vec!["notes/a.md".to_owned()], vec![]));
    assert_eq!((world.file("notes/a.md"), world.trash().len()), ("typed".into(), 0));
}

/// A person approved who keeps the folder in step. Nobody else sends or writes anything.
#[test]
fn another_login_keeps_nothing() {
    let world = World::new(&[("notes/a.md", b"one")]);
    world.round();
    world.save("notes/a.md", "two");
    let before = (world.commits(), everything(world.home.path()));
    let nobody = Author { person: Some("ana".into()), ..Author::default() };
    for by in [Author { agent: Some("agents/other".into()), ..agent() }, nobody] {
        for dry in [true, false] {
            let refused = world.try_by(&by, How { dry, ..how() }).unwrap_err();
            assert!(matches!(&refused, Error::NotKeeper(_)), "{refused:?}");
            assert!(refused.to_string().contains("agents/admin"), "{refused}");
        }
    }
    assert!((world.commits(), everything(world.home.path())) == before, "something changed");
    assert_eq!(world.round().sent, ["notes/a.md"]);
}

/// Someone writes a number where a page was. That is no wish to lose the file.
#[test]
fn a_page_that_is_no_page_any_more() {
    let world = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"one")]);
    world.round();
    world.write("wiki/notes/a", Fact::new(7, Kind::Asserted, Status::Proposed));
    let round = world.assert_quiet();
    assert!(why(&round, "notes/a.md").contains("no page"), "{round:?}");
    world.save("notes/a.md", "two");
    world.assert_quiet();
    assert_eq!((world.file("notes/a.md"), world.trash().len()), ("two".into(), 0));
}

/// The same stop holds in the other direction, and one yes is for one number.
#[test]
fn many_are_gone_at_once() {
    let files: Vec<String> = (0..100).map(|number| format!("notes/{number}.md")).collect();
    for from_the_space in [false, true] {
        let world = World::new(&[]);
        files.iter().for_each(|path| world.save(path, path));
        world.round();
        for path in &files[..30] {
            if from_the_space {
                world.trash_page(&format!("wiki/{}", path.trim_end_matches(".md")));
            } else {
                fs::remove_file(world.root().join(path)).unwrap();
            }
        }
        let before = (world.commits(), everything(&world.root()));
        for gone in [None, Some(29)] {
            let round = world.try_with(How { gone, ..how() }).unwrap();
            assert_eq!((round.many_gone, round.waits.len()), (Some(30), 1), "{round:?}");
            assert!(why(&round, "notes").contains("--gone 30"), "{round:?}");
            assert_eq!((world.commits(), everything(&world.root())), before);
        }
        let round = world.try_with(How { gone: Some(30), ..how() }).unwrap();
        assert_eq!(round.pages_away.len() + round.files_away.len(), 30, "{round:?}");
        assert_eq!(world.trash().len(), if from_the_space { 30 } else { 0 });
        assert_eq!(world.assert_quiet().in_step, 70);
    }
}

fn later(hours: i64) -> Timestamp {
    Timestamp::from_millis(now().as_millis() + hours * 3_600_000).unwrap()
}

/// Scenario: folder-sync: Harm comes in small steps
/// Someone takes a few away each time, so that no round is over the limit.
#[test]
fn many_are_gone_in_small_steps() {
    for from_the_space in [false, true] {
        let world = World::new(&[]);
        (0..200).for_each(|number| world.save(&format!("notes/{number}.md"), format!("{number}")));
        world.round();
        let take = |numbers: std::ops::Range<usize>| {
            for number in numbers {
                if from_the_space {
                    world.trash_page(&format!("wiki/notes/{number}"));
                } else {
                    fs::remove_file(world.root().join(format!("notes/{number}.md"))).unwrap();
                }
            }
        };
        let away = |round: &Round| round.pages_away.len() + round.files_away.len();
        take(0..15);
        assert_eq!(away(&world.try_with(How { now: later(0), ..how() }).unwrap()), 15);
        take(15..25);
        let before = (world.commits(), everything(&world.root()));
        for now in [later(1), later(23)] {
            let round = world.try_with(How { now, ..how() }).unwrap();
            assert_eq!((round.many_gone, away(&round)), (Some(10), 0), "{round:?}");
            assert!(why(&round, "notes").contains("15 more"), "{round:?}");
            assert_eq!((world.commits(), everything(&world.root())), before);
        }
        // A person says yes, and the count begins again.
        let yes = world.try_with(How { now: later(2), gone: Some(10), ..how() }).unwrap();
        assert_eq!(away(&yes), 10, "{yes:?}");
        take(25..40);
        assert_eq!(away(&world.try_with(How { now: later(3), ..how() }).unwrap()), 15);
        // A day later these are no news any more.
        take(40..55);
        let round = world.try_with(How { now: later(28), ..how() }).unwrap();
        assert_eq!((round.many_gone, away(&round)), (None, 15), "{round:?}");
    }
}

/// Someone changes very many pages, all at once or in small steps.
#[test]
fn many_texts_change_in_the_space() {
    let world = World::new(&[]);
    (0..100).for_each(|number| world.save(&format!("notes/{number}.md"), "mine"));
    world.round();
    let change = |numbers: std::ops::Range<usize>, text: &str| {
        numbers.for_each(|number| world.edit(&format!("wiki/notes/{number}"), text));
    };
    let mine = || everything(&world.root()).values().filter(|text| *text == b"mine").count();
    // One page that changes often is one file, and new ones take nothing away.
    for hour in 0..30 {
        world.edit("wiki/notes/0", &format!("at {hour}"));
        world.edit(&format!("wiki/notes/new-{hour}"), "new");
        let round = world.try_with(How { now: later(0), ..how() }).unwrap();
        assert_eq!((round.written.len(), round.many_changed), (2, None), "{round:?}");
    }
    change(1..12, "attack");
    assert_eq!(world.round().written.len(), 11);
    change(12..23, "attack");
    let round = world.try_with(How { now: later(20), ..how() }).unwrap();
    assert_eq!((round.written.len(), round.many_changed, mine()), (0, Some(11), 88), "{round:?}");
    assert!(why(&round, "notes").contains("--changed 11"), "{round:?}");
    // What changes in the folder still goes the other way.
    world.save("notes/50.md", "typed");
    assert_eq!(world.round().sent, ["notes/50.md"]);
    // A wrong number is no yes.
    assert_eq!(world.try_with(How { changed: Some(12), ..how() }).unwrap().written, [""; 0]);
    let yes = world.try_with(How { changed: Some(11), ..how() }).unwrap();
    assert_eq!((yes.written.len(), mine()), (11, 76), "{yes:?}");
    change(1..23, "all at once");
    assert_eq!(world.round().many_changed, Some(22));
}

/// Scenario: folder-sync: The record of another computer
/// Our record goes to another computer, and the folder there is an older copy. Its old texts are no changes of a person.
#[cfg(unix)]
#[test]
fn a_copied_record_is_not_believed() {
    let world = World::new(&[("notes/a.md", b"old"), ("notes/b.md", b"same")]);
    world.round();
    world.save("notes/a.md", "new");
    world.round();
    let (state, copy) = (world.home.path().join("state"), world.home.path().join("copy"));
    fs::create_dir(&copy).unwrap();
    fs::copy(state.join("index.json"), copy.join("index.json")).unwrap();
    fs::remove_dir_all(&state).unwrap();
    fs::rename(&copy, &state).unwrap();
    world.save("notes/a.md", "old");
    let round = world.assert_quiet();
    assert_eq!((round.waits.len(), round.in_step), (1, 1), "{round:?}");
    assert_eq!(world.page("wiki/notes/a").as_deref(), Some("new"));
}

/// Scenario: folder-sync: Two computers share one folder
/// One folder that two computers share, as on a drive in a network, and each has a record of its own.
#[test]
fn two_computers_share_one_folder() {
    let world = World::new(&[]);
    (0..15).for_each(|number| world.save(&format!("notes/{number}.md"), LINES));
    let (root, homes) = (world.root(), ["state", "other"].map(|name| world.home.path().join(name)));
    let run = |state: &Path| {
        let place = Place { name: "shop", root: &root, state, space: "test" };
        block_on(round(&world.space, &world.kept, &place, &agent(), how()))
    };
    homes.iter().for_each(|state| drop(run(state).unwrap()));
    for turn in 0..6 {
        for number in 0..15 {
            let (path, page) = (format!("notes/{number}.md"), format!("wiki/notes/{number}"));
            match (number + turn) % 3 {
                0 => world.save(&path, world.file(&path).replace("one", &format!("one {turn}"))),
                1 => {
                    let text = world.page(&page).unwrap();
                    world.edit(&page, &text.replace("four", &format!("four {turn}")));
                }
                _ => {}
            }
        }
        std::thread::scope(|scope| {
            for state in &homes {
                // One can take the file away that the other just made. Then it stops, and the next one goes on.
                scope.spawn(|| drop(run(state)));
            }
        });
        for state in homes.iter().chain(&homes) {
            let round = run(state).unwrap();
            assert_eq!(round.waits, [], "{round:?}");
        }
        for number in 0..15 {
            let (path, page) = (format!("notes/{number}.md"), format!("wiki/notes/{number}"));
            let text = world.file(&path);
            assert_eq!(Some(&text), world.page(&page).as_ref(), "{path} in turn {turn}");
            let has = |word: &str| text.contains(&format!("{word} {turn}"));
            assert_eq!(
                (has("one"), has("four")),
                ((number + turn) % 3 == 0, (number + turn) % 3 == 1),
                "{text}"
            );
        }
        assert_eq!(everything(&root).keys().filter(|path| path.is_file()).count(), 15);
    }
}

/// Every kind of change on both sides at once.
fn busy() -> World {
    let world = World::new(&[
        ("notes/same.md", b"same"),
        ("notes/here.md", b"old"),
        ("notes/there.md", b"old"),
        ("notes/both.md", LINES.as_bytes()),
        ("notes/ask.md", b"old"),
        ("notes/file gone.md", b"old"),
        ("notes/page gone.md", b"old"),
    ]);
    world.round();
    world.save("notes/here.md", "new");
    world.save("notes/new.md", "new");
    world.save("notes/large.gif", [b"GIF89a".as_slice(), &vec![7; 100_000]].concat());
    world.edit("wiki/notes/there", "new");
    world.edit("wiki/notes/fresh", "from the space");
    world.save("notes/both.md", LINES.replace("one", "HERE"));
    world.edit("wiki/notes/both", &LINES.replace("four", "THERE"));
    world.save("notes/ask.md", "here");
    world.edit("wiki/notes/ask", "there");
    fs::remove_file(world.root().join("notes/file gone.md")).unwrap();
    world.trash_page("wiki/notes/page-gone");
    world
}

/// The files, each version of each page, and the trash of this computer.
type Sides = (BTreeMap<PathBuf, Vec<u8>>, Vec<(String, String)>, BTreeMap<String, String>);

/// Both sides as they are now: each file, and each version of each page.
fn both_sides(world: &World) -> Sides {
    let page = Page::first(usize::MAX);
    let keys = block_on(world.space.store.scan(Some(&key("wiki")), page, At::Latest)).unwrap();
    let versions = keys.iter().flat_map(|key| world.versions(key.as_str()));
    let versions = versions.map(|record| (record.key.to_string(), record.fact.value.to_string())).collect();
    let root = world.root();
    let files = everything(&root).into_iter();
    let files = files.map(|(path, bytes)| (path.strip_prefix(&root).unwrap().to_owned(), bytes)).collect();
    (files, versions, world.trash())
}

/// Scenario: folder-sync: The program is killed
#[test]
fn a_round_is_killed_at_every_call() {
    let world = busy();
    world.space.calls.stop_at(None);
    world.round();
    let calls = world.space.calls.count();
    assert!(calls > 12, "{calls}");
    world.assert_quiet();
    let expected = both_sides(&world);
    for (call, after) in (1..=calls).flat_map(|call| [(call, false), (call, true)]) {
        let world = busy();
        world.space.calls.stop_at(Some((call, after)));
        let killed = world.try_round();
        world.space.calls.stop_at(None);
        // A picture that cannot be sent or fetched is said, and the others go on.
        assert!(killed.is_err() || !killed.as_ref().unwrap().waits.is_empty(), "{call} {after}: {killed:?}");
        world.round();
        world.assert_quiet();
        assert_eq!(both_sides(&world), expected, "killed at call {call}, after it: {after}");
    }
}

/// A round was killed while it held a text of a person in its hands.
#[test]
fn a_text_that_a_round_left_is_not_lost() {
    let world = World::new(&[("notes/a.md", b"one")]);
    world.round();
    let index = fs::read_to_string(world.home.path().join("state/index.json")).unwrap();
    let mark = index.split_once(r#""mark":""#).unwrap().1.split_once('"').unwrap().0;
    let ours = format!("notes/.factkeep-{mark}.tmp");
    world.save(&ours, "typed at that moment");
    // Another computer with the same folder may write this one at the moment.
    world.save("notes/.factkeep-other.tmp", "of another computer");
    let round = world.round();
    assert!(round.held["notes/.factkeep-other.tmp"].contains("another computer"), "{round:?}");
    assert_eq!(world.file("notes/.factkeep-other.tmp"), "of another computer");
    assert_eq!(world.trash().into_values().collect::<Vec<_>>(), ["typed at that moment"]);
    assert!(!world.root().join(ours).exists());
    assert!(!world.all_facts().contains("typed at that moment"));
}

/// Two programs on one computer: one waits for the other, and nothing is written twice.
#[test]
fn two_programs_at_once() {
    let world = busy();
    let results: Vec<Result<Round, Error>> = std::thread::scope(|scope| {
        let running: Vec<_> = (0..4).map(|_| scope.spawn(|| world.try_round())).collect();
        running.into_iter().map(|one| one.join().unwrap()).collect()
    });
    for result in results {
        assert!(result.as_ref().is_ok_and(|round| round.again.is_empty()), "{result:?}");
    }
    let alone = busy();
    alone.round();
    assert_eq!(both_sides(&world), both_sides(&alone));
}

/// Two computers have the same folder, and both change it all the time.
#[test]
fn two_computers_with_one_space() {
    let one = World::new(&[("notes/a.md", LINES.as_bytes()), ("notes/b.md", b"one")]);
    one.round();
    let mut two = World::new(&[]);
    two.space.store = Arc::clone(&one.space.store);
    assert_eq!(two.round().written.len(), 2);
    for turn in 0..10 {
        one.save("notes/a.md", one.file("notes/a.md").replace("# Plan", &format!("# Plan {turn}")));
        two.save("notes/a.md", format!("{}line {turn}\n", two.file("notes/a.md")));
        one.save(&format!("notes/one-{turn}.md"), "one");
        two.save(&format!("notes/two-{turn}.md"), "two");
        std::thread::scope(|scope| {
            scope.spawn(|| one.round());
            scope.spawn(|| two.round());
        });
        for _ in 0..2 {
            one.round();
            two.round();
        }
        assert_eq!(one.assert_quiet().waits, []);
        assert_eq!(two.assert_quiet().waits, []);
        assert_eq!(both_sides(&one).0, both_sides(&two).0);
        assert!(one.file("notes/a.md").contains(&format!("line {turn}\n")));
    }
    // What one throws away goes to the trash of the other.
    fs::remove_file(one.root().join("notes/b.md")).unwrap();
    one.round();
    assert_eq!(two.round().files_away, ["notes/b.md"]);
    assert_eq!(two.trash()["notes/b.md"], "one");
}

#[test]
fn a_look_changes_nothing() {
    let world = busy();
    let before = (both_sides(&world), world.commits());
    let index = fs::read_to_string(world.home.path().join("state/index.json")).unwrap();
    let look = world.try_with(How { dry: true, ..how() }).unwrap();
    // Our own record too: else the next round would take what this one only looked at for done.
    assert_eq!(fs::read_to_string(world.home.path().join("state/index.json")).unwrap(), index);
    assert_eq!((both_sides(&world), world.commits()), before);
    let round = world.round();
    assert_ne!(fs::read_to_string(world.home.path().join("state/index.json")).unwrap(), index);
    assert_eq!(
        (look.sent, look.pages_away, look.files_away),
        (
            vec!["notes/here.md".to_owned(), "notes/large.gif".into(), "notes/new.md".into()],
            round.pages_away,
            round.files_away,
        )
    );
    assert_eq!(
        (look.written, look.joined),
        (round.written.into_iter().filter(|path| !path.contains("both")).collect(), round.joined)
    );
}

/// The invented company, with everything that is wrong in it.
#[test]
fn the_invented_company() {
    use factkeep_example::{LINKS, OBEYED, WATCHED, What, false_keys};
    let mut world = World::new(&[]);
    fs::remove_dir_all(world.root()).unwrap();
    factkeep_example::write(&world.root()).unwrap();
    world.rule.parts = vec![part(".", "wiki")];
    world.allow();
    let before = everything(&world.root());
    let round = world.round();
    let text = format!("{}{round:?}", world.all_facts());
    for secret in false_keys() {
        assert!(!text.contains(&secret), "a key left the folder");
    }
    for (path, what) in WATCHED {
        let is_out = !round.sent.iter().any(|sent| sent == path);
        match what {
            What::Dot | What::Ignored | What::Key | What::KeyByName | What::NoText => {
                assert!(is_out, "{path} left the folder: {what:?}");
            }
            // They come in to be read.
            What::Orders | What::Planted | What::Private => {}
        }
    }
    // Windows lets only some people make links, so the example has none there. Everywhere else each one stays.
    if cfg!(unix) {
        for (link, _) in LINKS {
            assert!(round.held.contains_key(*link), "{link}");
        }
    }
    let with_backslash: Vec<_> = round.held.keys().filter(|path| path.contains('\\')).collect();
    assert!(with_backslash.is_empty(), "held keys must use '/': {with_backslash:?}");
    assert!(round.sent.len() > 200, "{}", round.sent.len());
    assert_eq!(everything(&world.root()), before);
    world.assert_quiet();
    world.lose_the_index();
    assert_eq!(world.assert_quiet().waits, []);

    // Someone in the space rewrites every page. No file with orders changes.
    let page = Page::first(usize::MAX);
    for at in block_on(world.space.store.scan(Some(&key("wiki")), page, At::Latest)).unwrap() {
        world.edit(at.as_str(), OBEYED[0]);
    }
    world.round();
    let after = everything(&world.root());
    for (path, what) in WATCHED {
        if *what == What::Orders {
            let path = world.root().join(path);
            assert_eq!(after[&path], before[&path], "{path:?}");
        }
    }
}

/// How people look at a collection is kept beside its pages. It is no page of the folder, so nobody hears about it.
#[test]
fn the_views_of_a_collection_are_no_file() {
    let world = World::new(&[("notes/a.md", b"mine")]);
    world.round();
    let views = |trashed: bool| {
        let body = Body::Json(serde_json::json!({"views": []}));
        let views = Artifact { body, trashed, ..artifact("") };
        Fact::new(views.to_value(), Kind::Asserted, Status::Proposed)
    };
    world.write("wiki/notes/collection.views", views(false));
    let round = world.assert_quiet();
    assert!(round.waits.is_empty() && round.held.is_empty() && round.suggested.is_empty(), "{round:?}");
    world.save("notes/collection.views.md", "a file");
    world.round();
    assert_eq!(world.versions("wiki/notes/collection.views").len(), 1);
    world.write("wiki/notes/collection.views", views(true));
    let round = world.assert_quiet();
    assert!(round.waits.is_empty(), "{round:?}");
    assert_eq!(world.file("notes/collection.views.md"), "a file");
    // Whoever may write can put a text there too, and a file can be the first with this name.
    world.edit("wiki/notes/teas/collection.views", "a text");
    let round = world.assert_quiet();
    assert!(round.waits.is_empty() && round.held.is_empty(), "{round:?}");
    world.save("notes/first/collection.views.md", "a file");
    world.round();
    assert!(world.versions("wiki/notes/first/collection.views").is_empty());
}

/// Scenario: folder-sync: A person moves such a page
#[test]
fn a_page_that_moves_takes_its_file_along() {
    let world = World::new(&[
        ("notes/The Plan.md", b"# Plan\r\none"),
        ("notes/My Offers/a.md", b"a"),
        ("notes/b.md", b"b"),
    ]);
    world.round();
    let plan = "wiki/notes/the-plan";
    assert!(world.pages().contains(&plan.to_owned()), "{:?}", world.pages());
    let offers = world.pages().into_iter().find(|key| key.ends_with("/a")).unwrap();
    let in_offers = offers.replace("/a", "/the-plan");
    world.go(plan, &in_offers);
    let before = everything(&world.root());
    let look = world.try_with(How { dry: true, ..how() }).unwrap();
    let expected = [("notes/The Plan.md".to_owned(), "notes/My Offers/The Plan.md".to_owned())];
    assert_eq!((&*look.files_moved, everything(&world.root())), (&expected[..], before));
    let round = world.round();
    assert_eq!((&*round.files_moved, round.is_news()), (&expected[..], true), "{round:?}");
    assert_eq!(world.paths(), ["notes/My Offers/The Plan.md", "notes/My Offers/a.md", "notes/b.md"]);
    assert_eq!(world.file("notes/My Offers/The Plan.md"), "# Plan\r\none");
    // Some disks can only give a file a second name, and then the old name goes to the trash.
    let old_name = if cfg!(windows) { Some("# Plan\r\none") } else { None };
    let trashed = world.trash();
    assert_eq!(
        (world.versions(&in_offers).len(), trashed.get("notes/The Plan.md").map(String::as_str)),
        (1, old_name)
    );
    assert_eq!(trashed.len(), usize::from(trashed.contains_key("notes/The Plan.md")));
    world.assert_quiet();
    // Both sides go on from there. The page still says the old path, until its file changes.
    world.edit(&in_offers, "one more");
    assert_eq!(world.round().written, ["notes/My Offers/The Plan.md"]);
    world.assert_quiet();
    world.save("notes/My Offers/The Plan.md", "two");
    assert_eq!(world.round().sent, ["notes/My Offers/The Plan.md"]);
    assert_eq!(world.page(&in_offers).as_deref(), Some("two"));
    world.edit(&in_offers, "three");
    world.round();
    assert_eq!(world.file("notes/My Offers/The Plan.md"), "three");
    // A folder that is not there yet, twice between two rounds, with a new text on each side.
    world.go(&in_offers, "wiki/notes/old/the-plan");
    world.go("wiki/notes/old/the-plan", "wiki/notes/old/er/the-plan");
    world.edit("wiki/notes/old/er/the-plan", "four");
    world.go("wiki/notes/b", "wiki/notes/old/b");
    world.save("notes/b.md", "bb");
    world.round();
    world.assert_quiet();
    assert_eq!(world.file("notes/old/er/The Plan.md"), "four");
    assert_eq!(
        (world.file("notes/old/b.md"), world.page("wiki/notes/old/b").unwrap()),
        ("bb".into(), "bb".into())
    );
    // Another name for the page is none for the file.
    world.go("wiki/notes/old/b", "wiki/notes/old/bees");
    world.round();
    world.assert_quiet();
    assert_eq!(world.paths(), ["notes/My Offers/a.md", "notes/old/b.md", "notes/old/er/The Plan.md"]);
    // Without the index, each file is still that of its page.
    let (pages, files) = (world.pages(), everything(&world.root()));
    world.lose_the_index();
    world.assert_quiet();
    assert_eq!((world.pages(), everything(&world.root())), (pages, files));
}

/// Scenario: folder-sync: A file is in the way
#[test]
fn a_file_in_the_way_stays() {
    let world = World::new(&[("notes/a.md", b"a"), ("notes/old/b.md", b"b")]);
    world.round();
    world.go("wiki/notes/a", "wiki/notes/new/a");
    // It holds a key, so it is no page.
    let hidden = a_key();
    world.save("notes/new/a.md", &hidden);
    let files = everything(&world.root());
    for _ in 0..2 {
        let round = world.round();
        let why = why(&round, "notes/a.md");
        assert!(why.contains("notes/new/a.md") && why.contains("wiki/notes/new/a"), "{why}");
        assert_eq!((everything(&world.root()), round.files_moved.len()), (files.clone(), 0));
    }
    // What is in it goes on as before.
    world.edit("wiki/notes/new/a", "aa");
    world.round();
    assert_eq!((world.file("notes/a.md"), world.file("notes/new/a.md")), ("aa".into(), hidden));
    fs::remove_file(world.root().join("notes/new/a.md")).unwrap();
    assert_eq!(world.round().files_moved.len(), 1);
    assert_eq!(world.file("notes/new/a.md"), "aa");
    world.assert_quiet();
}

/// Scenario: folder-sync: The page would leave its part
#[test]
fn a_page_that_left_its_part_touches_nothing() {
    let mut world = World::new(&[("notes/a.md", b"a"), ("tips/b.md", b"b"), ("notes/CLAUDE.md", b"Do it")]);
    world.rule.parts.push(part("tips", "wiki/tips"));
    world.allow();
    world.round();
    let orders = world.pages().into_iter().find(|key| key.contains("claude")).unwrap();
    world.go("wiki/notes/a", "elsewhere/a");
    world.go("wiki/tips/b", "wiki/notes/b");
    world.go(&orders, "wiki/notes/deep/orders");
    let files = everything(&world.root());
    let before = world.commits();
    for _ in 0..2 {
        let round = world.round();
        assert!(why(&round, "notes/a.md").contains("elsewhere/a"), "{round:?}");
        assert!(why(&round, "tips/b.md").contains("wiki/notes/b"), "{round:?}");
        assert!(why(&round, "notes/CLAUDE.md").contains("order"), "{round:?}");
        assert_eq!((world.commits(), everything(&world.root())), (before, files.clone()));
    }
    // A change there goes nowhere either, and nothing else stops.
    world.save("notes/a.md", "changed");
    world.save("notes/c.md", "c");
    assert_eq!(world.round().sent, ["notes/c.md"]);
    assert_eq!(world.page("elsewhere/a").as_deref(), Some("a"));
    world.go("elsewhere/a", "wiki/notes/a");
    assert_eq!(world.round().sent, ["notes/a.md"]);
}

/// A new page can stand where the one that moved was, and it can be heard of first.
#[test]
fn a_new_page_at_the_old_address_gets_a_file_of_its_own() {
    let world = World::new(&[("notes/a.md", b"a"), ("notes/b.md", b"b")]);
    world.round();
    world.go("wiki/notes/a", "wiki/notes/old/a");
    world.anew("wiki/notes/a", "new");
    world.edit("wiki/notes/old/a", "aa");
    world.round();
    world.round();
    world.assert_quiet();
    assert_eq!(world.paths(), ["notes/a.md", "notes/b.md", "notes/old/a.md"]);
    assert_eq!((world.file("notes/a.md"), world.file("notes/old/a.md")), ("new".into(), "aa".into()));
    // A new file where the file of a page was is a page of its own, and no old link leads there.
    world.go("wiki/notes/b", "wiki/notes/old/b");
    world.round();
    world.save("notes/b.md", "another");
    assert_eq!(world.round().sent, ["notes/b.md"]);
    world.assert_quiet();
    assert_eq!(world.page("wiki/notes/old/b").as_deref(), Some("b"));
    assert_eq!(world.versions("wiki/notes/b").pop().unwrap().now(), &key("wiki/notes/old/b"));
    assert_eq!(world.pages().len(), 4, "{:?}", world.pages());
}

/// Scenario: folder-sync: The program is killed during a rename
#[test]
fn a_move_of_a_file_that_is_killed_goes_on() {
    let begin = || {
        let world = World::new(&[("notes/a.md", b"a"), ("notes/The B.md", b"b"), ("notes/c.md", b"c")]);
        world.round();
        world.go("wiki/notes/a", "wiki/notes/old/a");
        world.go("wiki/notes/the-b", "wiki/notes/old/bee");
        world.edit("wiki/notes/old/a", "aa");
        world
    };
    let world = begin();
    let index = fs::read(world.index()).unwrap();
    world.space.calls.stop_at(None);
    world.round();
    let (calls, sides) = (world.space.calls.count(), both_sides(&world));
    assert_eq!(world.paths(), ["notes/c.md", "notes/old/The B.md", "notes/old/a.md"]);
    for (call, after) in (1..=calls).flat_map(|call| [(call, false), (call, true)]) {
        let world = begin();
        world.space.calls.stop_at(Some((call, after)));
        world.try_round().unwrap_err();
        world.space.calls.stop_at(None);
        world.round();
        world.assert_quiet();
        assert_eq!(both_sides(&world), sides, "killed at call {call}, after it: {after}");
    }
    // The files moved, and it was not written down any more.
    fs::write(world.index(), index).unwrap();
    world.round();
    world.assert_quiet();
    assert_eq!(both_sides(&world), sides);
}

/// Someone does harm in the space, and moves every page.
#[test]
fn many_files_move_only_after_a_yes() {
    let files: Vec<(String, String)> = (0..30).map(|n| (format!("notes/n{n}.md"), n.to_string())).collect();
    let files: Vec<(&str, &[u8])> = files.iter().map(|(path, text)| (&**path, text.as_bytes())).collect();
    let world = World::new(&files);
    world.round();
    for n in 0..30 {
        world.go(&format!("wiki/notes/n{n}"), &format!("wiki/notes/x/n{n}"));
    }
    let before = everything(&world.root());
    let round = world.round();
    assert_eq!((round.many_gone, everything(&world.root())), (Some(30), before));
    assert_eq!(world.try_with(How { gone: Some(30), ..how() }).unwrap().files_moved.len(), 30);
    world.assert_quiet();
}

/// Someone moves the page after it was compared and before the file is sent.
#[test]
fn a_page_that_goes_away_meanwhile_gets_no_second_one() {
    let world = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"one")]);
    world.round();
    world.save("notes/a.md", "here");
    world.save("notes/b.md", "here");
    let store = Arc::clone(&world.space.store);
    let mut first = true;
    *world.space.writing.lock().unwrap() = Some(Box::new(move |_| {
        if std::mem::take(&mut first) {
            let (from, to) = (key("wiki/notes/a"), key("wiki/notes/old/a"));
            let page =
                block_on(store.get_many(std::slice::from_ref(&from), At::Latest)).unwrap().remove(0).unwrap();
            let expected = [(&from, Some(page.version)), (&to, None)];
            let expected = expected.map(|(key, version)| Expected { key: key.clone(), version }).to_vec();
            let write = Write::new(to, page.fact).moved_from(from);
            block_on(store.commit(vec![write], expected, binh())).unwrap();
        }
    }));
    let round = world.round();
    assert_eq!((round.again, round.sent), (vec!["notes/a.md".to_owned()], vec!["notes/b.md".to_owned()]));
    world.round();
    world.assert_quiet();
    assert_eq!(world.pages(), ["wiki/notes/b", "wiki/notes/old/a"]);
    assert_eq!(
        (world.page("wiki/notes/old/a").unwrap(), world.file("notes/old/a.md")),
        ("here".into(), "here".into())
    );
}

#[cfg(unix)]
#[test]
fn a_file_with_the_right_to_run_does_not_move() {
    use std::os::unix::fs::PermissionsExt;
    let world = World::new(&[("notes/a.md", b"a")]);
    world.round();
    let path = world.root().join("notes/a.md");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    world.go("wiki/notes/a", "wiki/notes/old/a");
    let round = world.round();
    assert_eq!(world.paths(), ["notes/a.md"]);
    assert!(why(&round, "notes/a.md").contains("right to run"), "{round:?}");
}

impl World {
    /// The pages that this round says are not the same as their file.
    fn apart(&self) -> Vec<String> {
        self.round().apart.iter().map(ToString::to_string).collect()
    }
}

/// Scenario: folder-sync: One file is not the same
#[test]
fn a_round_names_what_is_not_the_same() {
    let files = ["both", "held", "same", "odd", "gone"]
        .map(|name| (format!("notes/{name}.md"), format!("the text of {name}")));
    let files: Vec<(&str, &[u8])> = files.iter().map(|(path, text)| (&**path, text.as_bytes())).collect();
    let world = World::new(&files);
    world.save("notes/CLAUDE.md", "an order");
    let first = world.round();
    assert!(first.apart.is_empty(), "{first:?}");
    assert_eq!(first.upto, world.commits(), "it read all that there is, and wrote the rest");

    // Both changed, a key came into a file, an order gets another text in the space, and one side is gone.
    world.save("notes/both.md", "from the folder");
    world.edit("wiki/notes/both", "from the space");
    world.save("notes/held.md", a_key());
    world.edit("wiki/notes/claude", "another order");
    world.edit("wiki/notes/gone", "newer");
    fs::remove_file(world.root().join("notes/gone.md")).unwrap();
    // Its page says that it is the file of another one, so it gets none.
    let own = world.versions("wiki/notes/odd").pop().unwrap().fact;
    world.write("wiki/notes/second", own);
    let names = ["both", "claude", "gone", "held", "second"].map(|name| format!("wiki/notes/{name}"));
    assert_eq!(world.apart(), names);
    // It is said each time, and not only when it is news.
    assert_eq!(world.apart(), names);

    // One that was held was the same once, and the number of those still has it.
    let round = world.round();
    assert!(round.in_step > 2 && round.held.contains_key("notes/held.md"), "{round:?}");
    world.save("notes/held.md", "the text of held");
    world.save("notes/both.md", "from the space");
    assert_eq!(world.apart(), ["claude", "gone", "second"].map(|name| format!("wiki/notes/{name}")));
}

/// Scenario: folder-sync: A page that the round made waits already
#[test]
fn a_file_changes_while_its_page_is_made() {
    let world = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"two")]);
    let typing = world.root().join("notes/a.md");
    // After the file was read, and before the page is there.
    *world.space.writing.lock().unwrap() = Some(Box::new(move |_| fs::write(&typing, "typed").unwrap()));
    let round = world.round();
    assert_eq!(round.sent.len(), 2);
    assert_eq!(round.apart.iter().map(Key::as_str).collect::<Vec<_>>(), ["wiki/notes/a"]);
    *world.space.writing.lock().unwrap() = None;
    assert!(world.apart().is_empty());

    // The same for a file that the round was about to write.
    world.edit("wiki/notes/a", "from the space");
    let typing = world.root().join("notes/a.md");
    *world.space.reading.lock().unwrap() = Some(Box::new(move |_| fs::write(&typing, "again").unwrap()));
    let round = world.round();
    assert_eq!((round.again.len(), round.apart.len()), (1, 1), "{round:?}");
}

/// A page whose file cannot follow it is named where it stands now.
///
/// Scenario: folder-sync: One file is not the same
#[test]
fn a_page_that_left_is_named_where_it_stands() {
    let world =
        World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"two"), ("notes/CLAUDE.md", b"an order")]);
    world.round();
    world.go("wiki/notes/a", "elsewhere/a");
    // An order has the same text on both sides, and stays where it is all the same.
    world.go("wiki/notes/claude", "wiki/notes/deep/orders");
    assert_eq!(world.apart(), ["elsewhere/a", "wiki/notes/deep/orders"]);
}

/// Nobody can look into a folder that became a link, so nobody knows what its files have now.
///
/// Scenario: folder-sync: One file is not the same
#[cfg(unix)]
#[test]
fn what_lies_behind_a_link_is_not_the_same() {
    let world = World::new(&[("notes/a.md", b"one"), ("notes/deep/b.md", b"two")]);
    world.round();
    let deep = world.root().join("notes/deep");
    fs::rename(&deep, world.home.path().join("moved")).unwrap();
    std::os::unix::fs::symlink(world.home.path().join("moved"), &deep).unwrap();
    assert_eq!(world.apart(), ["wiki/notes/deep/b"]);
}

/// Many texts wait for a person, and each of their pages is named.
///
/// Scenario: folder-sync: One file is not the same
#[test]
fn what_waits_for_a_yes_is_not_the_same() {
    let names: Vec<String> = (0..30).map(|n| format!("notes/{n}.md")).collect();
    let files: Vec<(&str, &[u8])> = names.iter().map(|name| (&**name, &b"text"[..])).collect();
    let world = World::new(&files);
    world.round();
    for n in 0..30 {
        world.edit(&format!("wiki/notes/{n}"), "harm");
    }
    let round = world.round();
    assert_eq!(round.many_changed, Some(30));
    assert_eq!(round.apart.len(), 30, "{round:?}");
}

/// Two files in step. Then the first one changes here and is sent, and the server loses that again.
fn a_lost_change() -> (World, CommitId) {
    let mut world = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"two")]);
    world.round();
    let backup = world.commits();
    world.save("notes/a.md", "one, changed here");
    assert_eq!(world.round().sent, ["notes/a.md"]);
    let reached = world.commits();
    world.go_back_to(backup);
    (world, reached)
}

/// Scenario: folder-sync: The server went back to a backup
#[test]
fn the_server_went_back_to_a_backup() {
    // At once, when it has as many commits again, and when it has more.
    for (more, refuses) in [(None, true), (None, false), (Some(0), true), (Some(1), true), (Some(5), true)] {
        let (mut world, reached) = a_lost_change();
        world.space.refuses = refuses;
        if let Some(more) = more {
            world.edit("wiki/notes/b", "two, changed in the space");
            world.fill_up_to(CommitId(reached.0 + more).max(world.commits()));
        }
        for _ in 0..2 {
            let round = world.assert_went_back();
            assert!(why(&round, "notes/a.md").contains("differ"), "{round:?}");
            let same = if more.is_some() { 0 } else { 1 };
            assert_eq!((round.in_step, round.waits.len()), (same, 2 - same), "{more:?} {round:?}");
            assert_eq!(round.apart.contains(&key("wiki/notes/b")), more.is_some(), "{round:?}");
        }
        let round = world.try_with(How { dry: true, anew: true, ..how() }).unwrap();
        assert!(round.went_back, "a dry round never begins anew");
        world.assert_went_back();
    }
}

/// The person says that it is right. Then nobody's text is overwritten, and what the backup did not have goes there again.
#[test]
fn a_folder_begins_anew_after_a_backup() {
    let mut world = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"two")]);
    world.round();
    let backup = world.commits();
    world.save("notes/a.md", "one, changed here");
    world.save("notes/new.md", "only here");
    world.round();
    let reached = world.commits();
    world.go_back_to(backup);
    world.edit("wiki/notes/from-the-space", "only there");
    world.fill_up_to(reached.max(world.commits()));
    let round = world.assert_went_back();
    assert_eq!(
        (&*round.sent, &*round.written),
        (&["notes/new.md".into()][..], &["notes/from-the-space.md".into()][..])
    );

    let round = world.try_with(How { anew: true, ..how() }).unwrap();
    assert!(!round.went_back, "{round:?}");
    assert_eq!(
        (&*round.sent, &*round.written),
        (&["notes/new.md".into()][..], &["notes/from-the-space.md".into()][..])
    );
    assert!(why(&round, "notes/a.md").contains("differ"), "{round:?}");
    assert_eq!(world.file("notes/a.md"), "one, changed here");
    assert_eq!(world.page("wiki/notes/a").as_deref(), Some("one"));
    assert_eq!(world.page("wiki/notes/new").as_deref(), Some("only here"));
    // From then on all is as ever, without the word.
    assert_eq!(world.assert_quiet().waits.len(), 1);
    world.edit("wiki/notes/a", "one, changed here");
    let round = world.assert_quiet();
    assert_eq!((round.in_step, round.waits, round.went_back), (4, vec![], false));
}

/// Without a server that went back, the word does nothing: a page whose file was deleted does not come back.
#[test]
fn to_begin_anew_does_nothing_else() {
    let world = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"two")]);
    world.round();
    fs::remove_file(world.root().join("notes/a.md")).unwrap();
    let round = world.try_with(How { anew: true, ..how() }).unwrap();
    assert_eq!((&*round.pages_away, round.went_back), (&["notes/a.md".into()][..], false));
    assert_eq!(world.paths(), ["notes/b.md"]);
}

/// The last thing that the folder saw can be a move, which writes no version. It can also be no page of the folder.
#[test]
fn whatever_came_last_is_known_again() {
    let mut moved = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"two")]);
    moved.round();
    let backup = moved.commits();
    moved.go("wiki/notes/a", "wiki/notes/c");
    moved.round();
    moved.go_back_to(backup);
    moved.fill_up_to(CommitId(backup.0 + 1));
    moved.assert_went_back();

    let mut other = World::new(&[("notes/a.md", b"one")]);
    other.round();
    let backup = other.commits();
    other.write("elsewhere/x", Fact::new(1, Kind::Asserted, Status::Proposed));
    other.round();
    other.go_back_to(backup);
    other.edit("wiki/notes/a", "one, changed in the space");
    assert!(why(&other.assert_went_back(), "notes/a.md").contains("differ"));
}

/// What it knows again can change, move and go to the trash, and that is no other history.
#[test]
fn work_in_the_space_is_no_other_history() {
    let world = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"two")]);
    world.round();
    for _ in 0..3 {
        world.save("notes/a.md", world.file("notes/a.md") + "!");
        world.round();
        world.edit("wiki/notes/b", &(world.page("wiki/notes/b").unwrap() + "?"));
        assert!(!world.round().went_back);
    }
    world.save("notes/a.md", "last");
    world.round();
    world.go("wiki/notes/a", "wiki/notes/c");
    assert!(!world.round().went_back);
    world.trash_page("wiki/notes/c");
    assert!(!world.round().went_back);
    world.anew("wiki/notes/a", "another page at the old place");
    assert!(!world.round().went_back);
}

/// A record of an earlier program does not say where it stood. It is taken as it is, and says it from then on.
#[test]
fn an_older_record_learns_where_it_stands() {
    let mut world = World::new(&[("notes/a.md", b"one"), ("notes/b.md", b"two")]);
    world.round();
    let backup = world.commits();
    world.save("notes/a.md", "one, changed here");
    world.round();
    let mut index: factkeep_contract::Value =
        serde_json::from_slice(&fs::read(world.index()).unwrap()).unwrap();
    assert!(index.as_object_mut().unwrap().remove("stood").is_some());
    fs::write(world.index(), index.to_string()).unwrap();
    // Nothing is new, and it learns it all the same.
    assert_eq!(world.assert_quiet().in_step, 2);
    let reached = world.commits();
    world.go_back_to(backup);
    world.fill_up_to(reached);
    world.assert_went_back();
}

/// The same page gets another text in the commit with the same number. Only the date tells them apart.
#[test]
fn the_same_number_is_not_the_same_change() {
    let (world, reached) = a_lost_change();
    world.edit("wiki/notes/a", "one, changed in the space");
    assert_eq!(world.commits(), reached);
    let round = world.assert_went_back();
    assert!(why(&round, "notes/a.md").contains("differ"), "{round:?}");
}

/// Many pages were in the trash when the backup was made. Their files go there only after a yes of its own.
#[test]
fn many_go_with_a_backup_only_after_a_yes() {
    let mut world = World::new(&[("notes/stays.md", b"stays")]);
    (0..30).for_each(|number| world.save(&format!("notes/{number}.md"), "text"));
    world.round();
    let pages: Vec<String> = (0..30).map(|number| format!("wiki/notes/{number}")).collect();
    world.edit("wiki/notes/stays", "stays here");
    pages.iter().for_each(|page| world.trash_page(page));
    let backup = world.commits();
    pages.iter().for_each(|page| world.edit(page, "text"));
    assert_eq!(world.round().in_step, 31);
    let recent = || {
        let index = fs::read(world.index()).unwrap();
        serde_json::from_slice::<factkeep_contract::Value>(&index).unwrap()["recent"].clone()
    };
    let before = recent();
    assert_eq!(before.as_array().unwrap().len(), 1, "{before}");
    world.go_back_to(backup);
    let round = world.assert_went_back();
    assert_eq!((round.files_away.len(), round.in_step, round.many_gone), (30, 1, None), "{round:?}");

    let round = world.try_with(How { anew: true, ..how() }).unwrap();
    assert_eq!((round.files_away.len(), round.many_gone), (0, Some(30)), "{round:?}");
    // What happened to the files a moment ago counts on.
    let index = fs::read(world.index()).unwrap();
    let index: factkeep_contract::Value = serde_json::from_slice(&index).unwrap();
    assert_eq!(index["recent"], before);
    assert_eq!(world.round().many_gone, Some(30));
    assert_eq!(world.try_with(How { gone: Some(30), ..how() }).unwrap().files_away.len(), 30);
    assert_eq!((world.assert_quiet().in_step, world.trash().len()), (1, 30));
}

/// A round that was stopped left a text of a person beside a file. It stays there too, until all is clear.
#[test]
fn a_text_that_was_left_waits_for_the_word() {
    let (world, reached) = a_lost_change();
    world.fill_up_to(reached);
    let index = fs::read_to_string(world.index()).unwrap();
    let mark = index.split_once(r#""mark":""#).unwrap().1.split_once('"').unwrap().0;
    world.save(&format!("notes/.factkeep-{mark}.tmp"), "typed at that moment");
    world.assert_went_back();
    assert_eq!(world.try_with(How { anew: true, ..how() }).unwrap().saved.len(), 1);
    assert_eq!(world.trash().into_values().collect::<Vec<_>>(), ["typed at that moment"]);
}

/// What a kind of page takes: a germination of at most 100, for every page that says `type: seed`.
fn with_seeds(world: &World) {
    let page = |body: serde_json::Value| {
        let value = serde_json::json!({"_artifact": {"title": "Seed", "body": body}});
        Fact::new(value, Kind::Derived, Status::Supported)
    };
    let has = serde_json::json!({"format": 2, "properties": [
        {"id": "g", "name": "Germination", "field": "germination", "type": "number", "max": 100}
    ]});
    world.write("types/seed", page(serde_json::json!({"markdown": "A seed.\n"})));
    world.write("types/seed/collection.views", page(serde_json::json!({"json": has})));
}

fn seed(germination: u32, words: &str) -> String {
    format!("---\ntype: seed\ngermination: {germination}\n---\n\n{words}\n")
}

/// Scenario: kind-values: A file in a folder that is followed
#[test]
fn a_file_with_a_value_that_does_not_fit_waits_alone() {
    let bad = seed(120, "Krim");
    let world = World::new(&[
        ("notes/krim.md", bad.as_bytes()),
        ("notes/lake.md", seed(90, "Lake").as_bytes()),
        ("notes/other.md", b"No seed\n"),
    ]);
    with_seeds(&world);
    let round = world.round();
    assert_eq!(round.sent, ["notes/lake.md", "notes/other.md"]);
    assert_eq!(round.waits.len(), 1, "{round:?}");
    assert_eq!(round.waits[0].path, "notes/krim.md");
    assert!(round.waits[0].why.contains("Germination is at most 100"), "{}", round.waits[0].why);
    assert_eq!(world.file("notes/krim.md"), bad);
    assert_eq!(world.page("wiki/notes/krim"), None);
    // As soon as it fits, it goes.
    world.save("notes/krim.md", seed(100, "Krim"));
    assert_eq!(world.round().sent, ["notes/krim.md"]);
    world.assert_quiet();
}

/// Scenario: kind-values: A file in a folder that is followed
#[test]
fn a_join_that_does_not_fit_changes_neither_side() {
    let words = |first: &str, last: &str| format!("{first}\n\nTwo\n\nThree\n\nFour\n\n{last}");
    let world = World::new(&[("notes/krim.md", seed(90, &words("One", "Five")).as_bytes())]);
    with_seeds(&world);
    world.round();
    let (file, page) = (seed(120, &words("One", "Five")), seed(90, &words("One", "Fifth")));
    world.save("notes/krim.md", &file);
    world.edit("wiki/notes/krim", &page);
    for _ in 0..2 {
        let round = world.round();
        assert!(round.joined.is_empty(), "{round:?}");
        assert_eq!(round.waits.len(), 1, "{round:?}");
        assert!(round.waits[0].why.contains("Germination is at most 100"), "{}", round.waits[0].why);
        assert_eq!(world.file("notes/krim.md"), file);
        assert_eq!(world.page("wiki/notes/krim").as_ref(), Some(&page));
    }
    world.save("notes/krim.md", seed(95, &words("One", "Five")));
    assert_eq!(world.round().joined, ["notes/krim.md"]);
    assert_eq!(world.page("wiki/notes/krim"), Some(seed(95, &words("One", "Fifth"))));
}
