//! `factkeep edge`, from a server that runs to a folder in Git.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::bundles::Running;
use crate::client::{Folder, Server, contains, everything};
use crate::commands::{Someone, err, text};
use crate::mandates::in_a_month;

fn git(folder: &Path, args: &[&str]) -> String {
    let output = Command::new("git").arg("-C").arg(folder).args(args).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", err(&output));
    text(&output)
}

/// A team with a server, a person who approves, and someone who keeps a copy and may only read.
pub struct World {
    pub folder: Folder,
    pub server: Server,
    pub ana: String,
    pub writer: String,
    pub reader: String,
    pub keeper: Someone,
    /// The folder that holds the copy, and what `--to` says.
    pub place: PathBuf,
    to: &'static str,
    _other_side: TempDir,
}

impl World {
    pub fn new() -> Self {
        let folder = Folder::new();
        let ana = folder.key("acme", "people/ana", "approve").1;
        let writer = folder.key("acme", "agents/writer", "work").1;
        let reader = folder.key("acme", "agents/copier", "read").1;
        let server = folder.serve();
        let keeper = Someone::logged_in(&server, &reader);
        let place = keeper.work.join("shop-facts");
        std::fs::create_dir(&place).unwrap();
        let other_side = tempfile::tempdir().unwrap();
        git(other_side.path(), &["init", "-q", "--bare"]);
        git(&place, &["init", "-q", "-b", "shop-facts"]);
        git(&place, &["config", "user.name", "Mai"]);
        git(&place, &["config", "user.email", "mai@example.com"]);
        git(&place, &["remote", "add", "origin", other_side.path().to_str().unwrap()]);
        Self {
            folder,
            server,
            ana,
            writer,
            reader,
            keeper,
            place,
            to: "vault://shop-facts",
            _other_side: other_side,
        }
    }

    /// The same, but the copy goes into a database that is not there yet.
    pub fn with_a_database() -> Self {
        let world = Self::new();
        let place = world.keeper.work.join("copy");
        std::fs::create_dir(&place).unwrap();
        Self { place, to: "sqlite://copy/shop.db", ..world }
    }

    fn is_in_git(&self) -> bool {
        self.to.starts_with("vault:")
    }

    /// Writes facts in one commit, each on top of the version it has.
    pub fn write(&self, facts: &[(&str, Value)]) {
        let keys: Vec<&str> = facts.iter().map(|(key, _)| *key).collect();
        let now = self.server.post(&self.writer, "/v1/store/get", &json!({"keys": keys})).is(200).json();
        let writes = facts.iter().map(|(key, value)| {
            json!({"key": key, "fact": {"value": value, "kind": "observed", "status": "proposed"}})
        });
        let expected = keys.iter().zip(now["records"].as_array().unwrap());
        let expected = expected.map(|(key, now)| json!({"key": key, "version": now["version"]}));
        let ask = json!({"writes": writes.collect::<Vec<_>>(), "expected": expected.collect::<Vec<_>>()});
        self.server.post(&self.writer, "/v1/store/commit", &ask).is(200);
    }

    fn args(&self, more: &[&str]) -> Vec<String> {
        let from = format!("http://{}", self.server.address);
        let all = ["edge", "--from", &from, "--scope", "shop", "--to", self.to];
        all.iter().chain(more).map(|arg| (*arg).to_owned()).collect()
    }

    pub fn command(&self, more: &[&str]) -> Command {
        let args = self.args(more);
        self.keeper.command(&self.keeper.work, &args.iter().map(String::as_str).collect::<Vec<_>>())
    }

    pub fn copy(&self, more: &[&str]) -> std::process::Output {
        self.command(more).output().unwrap()
    }

    /// What each side says about every version, without what must differ.
    pub fn histories(&self) -> [Vec<Value>; 2] {
        let mut keys = Vec::new();
        for scope in ["shop", "sys/reviews/shop"] {
            let ask = json!({"scope": scope, "page": {"after": null, "limit": 1000}});
            let found = self.server.post(&self.writer, "/v1/store/scan", &ask).is(200).json();
            keys.extend(found["keys"].as_array().unwrap().clone());
        }
        let there =
            self.server.post(&self.writer, "/v1/store/history", &json!({"keys": keys})).is(200).json();
        let there =
            there["histories"].as_array().unwrap().iter().flat_map(|all| all.as_array().unwrap().clone());
        let here = keys.iter().flat_map(|key| {
            let said = self.keeper.json(&["--store", self.to, "history", key.as_str().unwrap()]);
            said["versions"].as_array().unwrap().clone()
        });
        let plain = |mut record: Value| {
            record.as_object_mut().unwrap().retain(|name, _| {
                // A copy has its own commits, and an id is made from one. Git keeps only whole seconds.
                name != "commit" && name != "id" && (name != "recorded_at" || !self.is_in_git())
            });
            record
        };
        [there.map(plain).collect(), here.map(plain).collect()]
    }

    pub fn assert_same(&self) {
        let [there, here] = self.histories();
        assert_eq!(here, there);
        if self.is_in_git() {
            assert_eq!(git(&self.place, &["status", "--porcelain", "--untracked-files=all"]), "");
        }
    }

    pub fn last_commit(&self) -> Value {
        self.server.post(&self.ana, "/v1/store/changed", &json!({"after": 0, "limit": 1000})).is(200).json()
    }

    pub fn at_the_edge(&self, args: &[&str]) -> std::process::Output {
        self.keeper.run(&[&["--store", self.to], args].concat())
    }
}

/// Scenario: edge-stores: The first copy
#[test]
fn the_first_copy_needs_a_yes() {
    let world = World::new();
    world.write(&[("shop/spend", json!(1)), ("shop/rent", json!(2)), ("power/price", json!(3))]);
    // Reading makes an empty lock beside the files of Git.
    let files = || {
        let mut files = everything(&world.place);
        files.retain(|(path, _)| !path.ends_with(".git/factkeep.lock"));
        files
    };
    let before = files();
    let asked = world.copy(&["--push"]);
    assert_eq!(asked.status.code(), Some(2));
    let said = err(&asked);
    for word in ["2 facts in `shop`", "acme", "shop-facts", "`origin`", "do not hold there", "--yes"] {
        assert!(said.contains(word), "{word} is not in: {said}");
    }
    assert_eq!(files(), before);
    let problem: Value = serde_json::from_str(&err(&world.copy(&["--json"]))).unwrap();
    assert_eq!(problem["code"], "not_confirmed");

    let said = text(&world.copy(&["--push", "--yes"]));
    assert!(
        said.contains("Copied 1 commit of `shop`") && said.contains("Pushed the branch `shop-facts`"),
        "{said}"
    );
    world.assert_same();
    // The yes was given. From now on it only goes on.
    world.write(&[("shop/spend", json!(4))]);
    let copied: Value = serde_json::from_str(&text(&world.copy(&["--push", "--json"]))).unwrap();
    assert_eq!((&copied["commits"], &copied["pushed"]["changed"]), (&json!(1), &json!(true)));
    world.assert_same();
    let said = text(&world.copy(&["--push"]));
    assert!(said.contains("Nothing new in `shop`") && said.contains("already has all"), "{said}");
}

/// Scenario: edge-stores: Only a key to read
/// Scenario: edge-stores: Keys stay out
#[test]
fn a_key_to_read_is_enough_and_stays_out() {
    let world = World::new();
    world.write(&[("shop/page", json!("one"))]);
    world.write(&[("shop/page", json!("two"))]);
    let decide = json!({"key": "shop/page", "saw": 2, "act": "approve"});
    let decided = world.server.post(&world.ana, "/v1/team/review", &decide);
    assert_eq!(decided.status, 200, "{}", decided.text());
    world.write(&[("shop/page", json!("three"))]);
    let before = world.last_commit();
    let mut said = Vec::new();
    for more in [&["--push"][..], &["--push", "--yes"], &["--push", "--json"]] {
        let output = world.copy(more);
        said.extend([output.stdout, output.stderr]);
    }
    world.assert_same();
    assert_eq!(world.last_commit(), before);
    let approved = text(&world.at_the_edge(&["get", "sys/reviews/shop/page/decision"]));
    assert!(approved.contains("shop/page@2") && approved.contains("approve"), "{approved}");
    assert!(text(&world.at_the_edge(&["get", "shop/page"])).contains("someone must accept"));

    // A push that fails, and a server that takes the key no more.
    git(&world.place, &["remote", "set-url", "origin", "/nowhere/at-all"]);
    said.extend([world.copy(&["--push"]).stderr]);
    let args = ["server", "key", "end", "--workspace", "acme", "--name", "agents/copier", "--dir"];
    crate::client::said(&[&args[..], &[world.folder.text()]].concat());
    let refused = world.copy(&[]);
    assert_eq!(refused.status.code(), Some(2), "{}", err(&refused));
    said.extend([refused.stdout, refused.stderr]);
    assert!(said.iter().all(|bytes| !contains(bytes, &world.reader) && !contains(bytes, "fk_")));
    for (path, bytes) in everything(&world.place) {
        assert!(!contains(&bytes, &world.reader), "{path:?}");
    }
}

/// Scenario: edge-stores: The server is away
#[test]
fn the_edge_answers_without_the_server() {
    let mut world = World::new();
    world.write(&[("shop/spend", json!(1))]);
    text(&world.copy(&["--yes"]));
    let before = everything(&world.place);
    world.server.stop();
    world.server.ended();
    let away = world.copy(&[]);
    assert_eq!(away.status.code(), Some(2));
    assert!(err(&away).contains("gave no answer"), "{}", err(&away));
    assert_eq!(everything(&world.place), before);
    let check = world.at_the_edge(&["check"]);
    let check = String::from_utf8(check.stdout).unwrap();
    assert!(
        check.starts_with("This is a copy of `shop` from the workspace acme at http://127.0.0.1"),
        "{check}"
    );
    assert!(check.contains("It goes up to commit 1 there, of 20"), "{check}");
    assert!(text(&world.at_the_edge(&["get", "shop/spend"])).contains("value     1"));
}

/// Scenario: mandates: A copy at the edge
#[test]
fn a_mandate_accepts_nothing_at_the_edge() {
    let world = World::new();
    let terms = json!({"covers": {"from": ["agents", "people"]}, "until": in_a_month()});
    let folder = world.server.mandate(&world.writer, &terms);
    world.server.write(&world.writer, "shop/mandates/tea", &folder, "proposed").is(200);
    let yes = json!({"key": "shop/mandates/tea", "saw": 1, "act": "approve", "text": ""});
    world.server.post(&world.ana, "/v1/team/review", &yes).is(200);
    world.write(&[("shop/first", json!(1))]);
    let ruling = json!({"keys": ["sys/reviews/shop/first/ruling"]});
    let there = world.server.post(&world.ana, "/v1/store/get", &ruling).is(200).json();
    assert!(there["records"][0].is_object(), "on the server it counts at once: {there}");

    text(&world.copy(&["--yes"]));
    text(&world.at_the_edge(&["add", "shop/second", "--value", "2", "--kind", "observed"]));
    let second = world.keeper.json(&["--store", world.to, "get", "shop/second"]);
    assert!(!second.to_string().contains("mandates/tea"), "{second}");
    let made = world.at_the_edge(&["history", "sys/reviews/shop/second/ruling"]);
    assert!(!made.status.success(), "{}", text(&made));
}

/// Scenario: edge-stores: The copy is stopped halfway
#[test]
fn a_killed_copy_goes_on() {
    let world = World::new();
    for turn in 0..60 {
        let new = format!("shop/new/{turn}");
        world.write(&[("shop/pair", json!(turn)), ("shop/other", json!(turn)), (&new, json!(turn))]);
    }
    let commits = || {
        let made =
            Command::new("git").arg("-C").arg(&world.place).args(["rev-list", "--count", "--all"]).output();
        text(&made.unwrap()).trim().parse::<u64>().unwrap()
    };
    let mut kills = 0;
    // A busy computer needs longer to begin, so a turn that brought nothing gives the next ones more time.
    let (mut more, mut had) = (0, 0);
    for turn in 0..=300_u64 {
        let mut copy = world.command(&["--yes"]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let end = Instant::now() + Duration::from_millis(150 + turn * 37 % 300 + more);
        while Instant::now() < end && copy.try_wait().unwrap().is_none() {
            thread::sleep(Duration::from_millis(1));
        }
        // On Windows a killed copy leaves its `git` behind, and the lock of the store does not go with it: a turn
        // that raced such a `git` ends with `someone else made commit`. That is no end of the copy; go on.
        let ended = copy.try_wait().unwrap();
        if ended.as_ref().is_some_and(|ended| ended.success() || !cfg!(windows)) {
            break;
        }
        if ended.is_none() {
            copy.kill().unwrap();
        }
        copy.wait().unwrap();
        kills += 1;
        // Git may not be there yet, or have been stopped in the middle.
        let made = world.place.join(".git").exists().then(commits).unwrap_or_default();
        more += if made > had { 0 } else { 50 };
        had = made;
        assert!(turn < 300, "it does not go on: {} commits", commits());
    }
    assert!(kills > 5, "it was killed only {kills} times");
    // A `git` that a killed copy left behind can still commit when the next copy looks. Try again, as a person
    // would after a copy that says that someone else made a commit.
    let mut said = world.copy(&[]);
    for _ in 0..20 {
        if said.status.success() || !err(&said).contains("someone else made commit") {
            break;
        }
        thread::sleep(Duration::from_millis(100));
        said = world.copy(&[]);
    }
    assert!(text(&said).contains("goes up to commit 60"), "{}", text(&said));
    assert_eq!(commits(), 60);
    world.assert_same();
}

/// One program stays, takes what is new, waits for a server that is away, and ends when a person must decide.
#[test]
fn watching_goes_on() {
    let world = World::new();
    world.write(&[("shop/spend", json!(1))]);
    let mut watch = world.command(&["--yes", "--watch"]);
    let mut watch = Running(watch.stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap());
    let wait = |what: &str| {
        let end = Instant::now() + Duration::from_secs(40);
        while !std::fs::read_to_string(world.place.join("shop/spend.md"))
            .is_ok_and(|text| text.contains(what))
        {
            assert!(Instant::now() < end, "`{what}` never came");
            thread::sleep(Duration::from_millis(50));
        }
    };
    wait("value: 1");
    world.write(&[("shop/spend", json!(2))]);
    wait("value: 2");
    std::fs::write(world.place.join("mine.txt"), "x").unwrap();
    // The copy may be using Git at this moment. A person tries again.
    for args in [&["add", "mine.txt"][..], &["commit", "-qm", "by hand"]] {
        let run = || Command::new("git").arg("-C").arg(&world.place).args(args).output().unwrap();
        while !run().status.success() {
            thread::sleep(Duration::from_millis(20));
        }
    }
    world.write(&[("shop/spend", json!(3))]);
    let end = Instant::now() + Duration::from_secs(40);
    while watch.0.try_wait().unwrap().is_none() {
        assert!(Instant::now() < end, "it did not stop");
        thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(watch.0.wait().unwrap().code(), Some(2));
    let mut said = String::new();
    watch.0.stderr.take().unwrap().read_to_string(&mut said).unwrap();
    assert!(said.contains("someone else made commit"), "{said}");
}

#[test]
fn a_wrong_place_is_named() {
    let world = World::new();
    world.write(&[("shop/spend", json!(1))]);
    let from = format!("http://{}", world.server.address);
    let refused = |from: &str, to: &str, word: &str| {
        let args = ["edge", "--from", from, "--scope", "shop", "--to", to, "--yes"];
        let output = world.keeper.run(&args);
        assert_eq!(output.status.code(), Some(2));
        assert!(err(&output).contains(word), "{word} is not in: {}", err(&output));
    };
    refused("vault://shop-facts", "vault://shop-facts", "--from is the server");
    refused(&from, "memory://", "vault://");
    refused(&from, &from, "vault://");
    refused(&from, "vault://nowhere", "git init -b shop-facts");
    std::fs::create_dir(world.place.join("inside")).unwrap();
    refused(&from, "vault://shop-facts/inside", "git worktree add");
}
