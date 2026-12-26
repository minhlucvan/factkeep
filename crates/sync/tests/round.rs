//! One round between an invented folder and a space, and what must never happen in it.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use factkeep_contract::{
    Artifact, At, Author, Body, CommitId, Committed, Evidence, Expected, Fact, Key, Kind, Page, Record,
    Status, Store, StoreError, Timestamp, Write,
};
use factkeep_core::{FolderPart, FolderRule};
use factkeep_store_memory::MemoryStore;
use factkeep_sync::{Error, Files, Place, Round, round};
use pollster::block_on;

type Moment = Box<dyn FnMut(&[Key]) + Send>;

/// A store, and something that happens each time before it reads or writes these keys.
struct Space {
    store: Arc<MemoryStore>,
    reading: Mutex<Option<Moment>>,
    writing: Mutex<Option<Moment>>,
}

impl Store for Space {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        let found = self.store.get_many(keys, at).await;
        if let Some(happens) = &mut *self.reading.lock().unwrap() {
            happens(keys);
        }
        found
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.store.history(keys, at).await
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.store.scan(scope, page, at).await
    }

    async fn commit(
        &self,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        by: Author,
    ) -> Result<Committed, StoreError> {
        if let Some(happens) = &mut *self.writing.lock().unwrap() {
            happens(&writes.iter().map(|write| write.key.clone()).collect::<Vec<_>>());
        }
        self.store.commit(writes, expected, by).await
    }
}

/// Large files, in memory.
#[derive(Default)]
struct Kept(Mutex<BTreeMap<String, Vec<u8>>>);

impl Files for Kept {
    fn put(&self, sha256: &str, bytes: &[u8]) -> Result<(), String> {
        self.0.lock().unwrap().insert(sha256.into(), bytes.into());
        Ok(())
    }

    fn get(&self, sha256: &str, _: u64) -> Result<Vec<u8>, String> {
        self.0.lock().unwrap().get(sha256).cloned().ok_or_else(|| "it is not there".into())
    }
}

struct World {
    /// The folder of the person, what stands beside it, and the index.
    home: tempfile::TempDir,
    space: Space,
    kept: Kept,
    rule: FolderRule,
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
        let space = Space { store, reading: Mutex::default(), writing: Mutex::default() };
        let part = FolderPart { path: "notes".into(), to: key("wiki/notes") };
        let rule = FolderRule { parts: vec![part], stays_out: Vec::new() };
        let world = Self { home, space, kept: Kept::default(), rule };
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

    fn try_round(&self) -> Result<Round, Error> {
        let (root, state) = (self.root(), self.home.path().join("state"));
        let place = Place { name: "shop", root: &root, state: &state, space: "test" };
        block_on(round(&self.space, &self.kept, &place, &self.rule, &agent(), now()))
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

    /// Someone in the space writes this text, as the first version or the next.
    fn edit(&self, at: &str, text: &str) {
        let old = self.versions(at).pop();
        let fact = old.as_ref().map_or_else(
            || Fact::new(serde_json::Value::Null, Kind::Asserted, Status::Proposed),
            |old| old.fact.clone(),
        );
        self.write(at, Fact { value: page(text), ..fact });
    }

    /// The same for a page that says it belongs to this file.
    fn claim(&self, at: &str, path: &str, text: &str) {
        let mut fact = Fact::new(page(text), Kind::Asserted, Status::Proposed);
        fact.evidence = vec![Evidence { source: format!("folder:shop/{path}"), quote: None }];
        self.write(at, fact);
    }

    fn write(&self, at: &str, fact: Fact) {
        write(&self.space.store, at, fact);
    }

    fn commits(&self) -> CommitId {
        block_on(self.space.store.changed(CommitId(0), usize::MAX)).unwrap().last
    }

    /// Every fact that was ever written, as text.
    fn all_facts(&self) -> String {
        let page = Page { after: None, limit: usize::MAX };
        let keys = block_on(self.space.store.scan(None, page, At::Latest)).unwrap();
        format!("{:?}", block_on(self.space.store.history(&keys, At::Latest)).unwrap())
    }

    fn lose_the_index(&self) {
        fs::remove_dir_all(self.home.path().join("state")).unwrap();
    }
}

fn write(store: &MemoryStore, at: &str, fact: Fact) {
    let key = key(at);
    let version = block_on(store.get_many(std::slice::from_ref(&key), At::Latest)).unwrap().remove(0);
    let expected = Expected { key: key.clone(), version: version.map(|record| record.version) };
    let by = Author { person: Some("binh".into()), ..Author::default() };
    block_on(store.commit(vec![Write { key, fact }], vec![expected], by)).unwrap();
}

fn page(text: &str) -> factkeep_contract::Value {
    Artifact { title: "A page".into(), body: Body::Markdown(text.into()), cites: Vec::new() }.to_value()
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
    world.rule.stays_out = vec!["notes/out.md".into()];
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
    world.rule.parts = vec![FolderPart { path: ".".into(), to: key("all") }];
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
    let page = Page { after: None, limit: 100 };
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
/// that they saved is ever taken away by us.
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
        let round = world.round();
        assert_eq!((round.waits.len(), round.sent.len(), round.written.len()), (300, 0, 0));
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
    world.rule.parts.push(FolderPart { path: "plans".into(), to: key("wiki/plans") });
    let round = world.round();
    assert_eq!((round.sent, round.written), (vec!["plans/b.md".to_owned()], vec!["plans/old.md".to_owned()]));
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
    assert_eq!(sources, ["folder:shop/notes/a.md", "https://example.com"], "a quote was for the old text");
}

#[test]
fn a_wrong_setup_is_refused() {
    let world = World::new(&[("notes/a.md", b"one")]);
    let (root, state) = (world.root(), world.home.path().join("state"));
    let go = |place: Place<'_>, rule: &FolderRule| {
        block_on(round(&world.space, &world.kept, &place, rule, &agent(), now())).unwrap_err().to_string()
    };
    let good = Place { name: "shop", root: &root, state: &state, space: "test" };
    assert!(go(good, &FolderRule::default()).contains("no part"));
    let inside = root.join("notes/state");
    assert!(go(Place { state: &inside, ..good }, &world.rule).contains("somewhere else"));
    fs::remove_dir_all(&inside).unwrap();
    world.round();
    assert!(go(Place { space: "another", ..good }, &world.rule).contains("belongs to"));
    fs::write(state.join("index.json"), "{").unwrap();
    assert!(go(good, &world.rule).contains("cannot be read"));
    assert_eq!(world.commits(), CommitId(1));
}
