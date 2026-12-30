#![allow(dead_code, reason = "each test file uses a part of this")]
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

pub use factkeep_conformance::block_on;
use factkeep_contract::{
    Act, At, Clock, CommitId, Dependency, Expected, Fact, Key, Page, Record, Review, State, Store, Task,
    Timestamp, Version, Write, views_of,
};
use factkeep_store_memory::MemoryStore;
use factkeep_store_sqlite::SqliteStore;
use factkeep_team::files::Hash;
use factkeep_team::shapes::{
    Assign, ClaimAsk, Claimed, Held, Judge, Made, NewTask, Push, Pushed, Role, TakeBack, TookBack, Who,
};
use factkeep_team::{Error, Team};
use serde_json::json;

/// A team over one store, with a clock that the test moves.
pub struct World<S> {
    pub team: Team<S>,
    pub store: Arc<S>,
    pub clock: Clock,
    pub time: Arc<AtomicI64>,
}

pub fn over<S: Store>(open: impl FnOnce(Clock) -> S) -> World<S> {
    let time = Arc::new(AtomicI64::new("2026-03-01T09:00:00Z".parse::<Timestamp>().unwrap().as_millis()));
    let read = Arc::clone(&time);
    let clock: Clock = Arc::new(move || Timestamp::from_millis(read.load(Ordering::SeqCst)).unwrap());
    let store = Arc::new(open(Arc::clone(&clock)));
    World {
        team: Team::new(Arc::clone(&store), Arc::clone(&clock)).with_reader(kept).with_keeper(keep),
        store,
        clock,
        time,
    }
}

/// The small files of all tests, by their SHA-256.
static KEPT: Mutex<BTreeMap<String, Vec<u8>>> = Mutex::new(BTreeMap::new());

pub fn kept(sha256: &str) -> Result<Vec<u8>, String> {
    KEPT.lock().unwrap().get(sha256).cloned().ok_or_else(|| format!("the file {sha256} is not here"))
}

fn keep(bytes: &[u8]) -> Result<(), String> {
    KEPT.lock().unwrap().insert(Hash::of(bytes).to_string(), bytes.to_vec());
    Ok(())
}

/// The page that holds these files.
pub fn folder(title: &str, files: &[(&str, &str)]) -> serde_json::Value {
    let keep = |(path, text): &(&str, &str)| {
        let sha256 = Hash::of(text.as_bytes()).to_string();
        KEPT.lock().unwrap().insert(sha256.clone(), text.as_bytes().to_vec());
        ((*path).to_owned(), json!({"sha256": sha256, "size": text.len()}))
    };
    let files: serde_json::Map<_, _> = files.iter().map(keep).collect();
    json!({"_artifact": {"title": title, "body": {"folder": files}}})
}

/// The folder of a mandate that says this.
pub fn mandate(terms: &serde_json::Value) -> serde_json::Value {
    folder("A mandate", &[("mandate.toml", &toml(terms)), ("README.md", "Because the list is long.")])
}

/// The same terms as a `mandate.toml`.
pub fn toml(terms: &serde_json::Value) -> String {
    fn inline(value: &serde_json::Value) -> String {
        match value {
            serde_json::Value::Object(all) => {
                let all: Vec<_> = all.iter().map(|(name, one)| format!("{name} = {}", inline(one))).collect();
                format!("{{ {} }}", all.join(", "))
            }
            serde_json::Value::Array(all) => {
                format!("[{}]", all.iter().map(inline).collect::<Vec<_>>().join(", "))
            }
            one => one.to_string(),
        }
    }
    let all = terms.as_object().unwrap().iter();
    all.map(|(name, one)| format!("{name} = {}\n", inline(one))).collect()
}

pub fn in_memory() -> World<MemoryStore> {
    over(MemoryStore::new)
}

pub fn in_a_file(folder: &tempfile::TempDir) -> World<SqliteStore> {
    over(|clock| SqliteStore::open(&folder.path().join("facts.db"), clock).unwrap())
}

pub fn in_a_vault(folder: &tempfile::TempDir) -> World<factkeep_store_vault::VaultStore> {
    let git = |args: &[&str]| {
        let done =
            std::process::Command::new("git").arg("-C").arg(folder.path()).args(args).output().unwrap();
        assert!(done.status.success(), "{done:?}");
    };
    git(&["init", "--quiet"]);
    git(&["config", "user.name", "Test"]);
    git(&["config", "user.email", "test@example.com"]);
    git(&["config", "commit.gpgsign", "false"]);
    git(&["config", "core.hooksPath", ".git/hooks"]);
    over(|clock| factkeep_store_vault::VaultStore::open(folder.path(), clock).unwrap())
}

/// Runs each test over a store in memory and over a file. `cargo test -p factkeep-team -- --ignored vault` runs them
/// over a vault.
#[macro_export]
macro_rules! over_both {
    ($($test:ident)*) => { $(
        mod $test {
            #[test]
            fn memory() {
                super::$test($crate::common::in_memory());
            }
            #[test]
            fn sqlite() {
                let folder = tempfile::tempdir().unwrap();
                super::$test($crate::common::in_a_file(&folder));
            }
            #[test]
            #[ignore = "a vault makes a Git commit each time, so all of them take two minutes"]
            fn vault() {
                let folder = tempfile::tempdir().unwrap();
                super::$test($crate::common::in_a_vault(&folder));
            }
        }
    )* };
}

pub fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

pub fn who(name: &str, role: Role, instance: &str) -> Who {
    Who { name: key(name), role, instance: instance.into(), chosen: true, model: None }
}

/// An agent such as `agents/writer`, in the instance `one`.
pub fn agent(name: &str) -> Who {
    who(&format!("agents/{name}"), Role::Work, "one")
}

pub fn ana() -> Who {
    who("people/ana", Role::Approve, "page")
}

pub fn new(name: &str) -> NewTask {
    NewTask {
        name: name.into(),
        title: format!("Do {name}"),
        goal: "Write it down".into(),
        agent: None,
        after: Vec::new(),
        inputs: Vec::new(),
        scope: None,
        locks: Vec::new(),
        needs_tip: false,
        needs_yes: false,
        gives: Vec::new(),
        page: None,
        until: None,
        reason: None,
    }
}

pub fn after(name: &str, before: &[&str]) -> NewTask {
    NewTask { after: before.iter().map(|&name| name.into()).collect(), ..new(name) }
}

pub fn made(name: &str, saw: Option<u64>, text: &str) -> Made {
    let artifact = json!({"_artifact": {"title": name, "body": {"markdown": text}}});
    Made { key: key(name), saw: saw.map(Version), artifact }
}

pub fn nothing(held: Option<&Held>) -> Push {
    Push {
        held: held.cloned(),
        used: Vec::new(),
        artifacts: Vec::new(),
        edits: Vec::new(),
        rests_on: std::collections::BTreeMap::new(),
        facts: Vec::new(),
        done: false,
        note: String::new(),
        stays: std::collections::BTreeMap::new(),
        next: Vec::new(),
        words: None,
        order: None,
        seen: Vec::new(),
        dry_run: false,
    }
}

pub fn done(held: &Held) -> Push {
    Push { done: true, note: "Finished".into(), ..nothing(Some(held)) }
}

pub fn at(name: &str, version: u64) -> Dependency {
    Dependency::new(key(name), Version(version))
}

impl<S: Store> World<S> {
    pub fn later(&self, minutes: i64) {
        self.time.fetch_add(minutes * 60_000, Ordering::SeqCst);
    }

    /// Asks for tasks as a person, and gives their keys.
    pub fn assign(&self, tasks: Vec<NewTask>) -> Vec<Key> {
        block_on(self.team.assign(&ana(), &Assign { tasks, from: None })).unwrap().tasks
    }

    pub fn try_assign(&self, who: &Who, tasks: Vec<NewTask>, from: Option<&Held>) -> Result<Vec<Key>, Error> {
        block_on(self.team.assign(who, &Assign { tasks, from: from.cloned() })).map(|made| made.tasks)
    }

    /// Claims the oldest task.
    pub fn claim(&self, who: &Who) -> Option<Claimed> {
        block_on(self.team.claim(who, &ClaimAsk::default())).unwrap()
    }

    pub fn claim_named(&self, who: &Who, task: &Key) -> Result<Claimed, Error> {
        let ask = ClaimAsk { task: Some(task.clone()), ..ClaimAsk::default() };
        block_on(self.team.claim(who, &ask)).map(|claimed| claimed.expect("a named claim gives a task"))
    }

    pub fn push(&self, who: &Who, push: &Push) -> Result<Pushed, Error> {
        block_on(self.team.push(who, push))
    }

    /// Says something about one version, as a person who may approve.
    pub fn judge(&self, name: &str, saw: u64, act: Act) {
        let text = if act == Act::Approve { String::new() } else { "Not yet".into() };
        let judge = Judge {
            key: key(name),
            saw: Version(saw),
            act,
            text,
            at: None,
            unmoved: Vec::new(),
            place: None,
            leave: false,
        };
        block_on(self.team.review(&ana(), &judge)).unwrap();
    }

    /// Ana takes back the decision with this version.
    pub fn take_back(&self, name: &str, decision: u64) -> Result<TookBack, Error> {
        let ask = TakeBack { id: None, key: Some(key(name)), decision: Version(decision) };
        block_on(self.team.take_back(&ana(), &ask))
    }

    /// Gives this agent a folder with this place, such as `sees`, and a person approves it.
    pub fn place_of(&self, name: &str, place: &str) {
        let at = format!("agents/{name}");
        let saw = self.get(&at).map(|record| record.version);
        let files = [("AGENTS.md", "You work."), ("agent.toml", &*format!("place = \"{place}\"\n"))];
        let made = Made { key: key(&at), saw, artifact: folder(name, &files) };
        self.push(&agent("admin"), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
        self.judge(&at, saw.map_or(1, |saw| saw.0 + 1), Act::Approve);
    }

    /// Claims a task and finishes it with nothing to show.
    pub fn finish(&self, who: &Who, task: &Key) {
        let claimed = self.claim_named(who, task).unwrap();
        self.push(who, &done(&claimed.held)).unwrap();
    }

    pub fn get(&self, name: &str) -> Option<Record> {
        block_on(self.store.get_many(&[key(name)], At::Latest)).unwrap().remove(0)
    }

    /// Where the tally of a mandate is.
    pub fn tally_of(&self, name: &str) -> String {
        let id = self.get(&format!("mandates/{name}")).unwrap().id.unwrap();
        factkeep_contract::Tally::key(&id).to_string()
    }

    /// Writes a fact past the team, as another program would.
    pub fn put(&self, name: &str, fact: Fact) -> Version {
        self.put_as(factkeep_contract::Author::default(), name, fact)
    }

    pub fn put_as(&self, by: factkeep_contract::Author, name: &str, fact: Fact) -> Version {
        let saw = self.get(name).map(|record| record.version);
        let write = Write::new(key(name), fact);
        let expected = Expected { key: key(name), version: saw };
        block_on(self.store.commit(vec![write], vec![expected], by)).unwrap().versions[0]
    }

    pub fn task(&self, task: &Key) -> Task {
        let record = self.get(task.as_str()).unwrap();
        serde_json::from_value(record.fact.value["_task"].clone()).unwrap()
    }

    pub fn state(&self, task: &Key) -> State {
        self.task(task).state
    }

    /// The number of the last commit, to see whether anything was written.
    /// What stands beside a page and belongs to it.
    pub fn beside(&self, page: &str) -> Vec<(Key, String)> {
        let scope = Review::scope(&key(page));
        let all = Page::first(1_000);
        let keys = block_on(self.store.scan(Some(&scope), all, At::Latest)).unwrap();
        let own = keys.into_iter().filter_map(|key| {
            let name = key.as_str().strip_prefix(scope.as_str())?.strip_prefix('/')?.to_owned();
            (!name.contains('/')).then_some((key, name))
        });
        own.collect()
    }

    /// The writes of a move, as the app makes them.
    pub fn plan(&self, from: &str, to: &str) -> (Vec<Write>, Vec<Expected>) {
        let (mut writes, mut expected) = (Vec::new(), Vec::new());
        let mut go = |from: &Key, to: Key| {
            let Some(now) = self.get(from.as_str()) else { return };
            expected.push(Expected { key: from.clone(), version: Some(now.version) });
            expected.push(Expected { key: to.clone(), version: None });
            writes.push(Write::new(to, now.fact).moved_from(from.clone()));
        };
        go(&key(from), key(to));
        for (one, name) in self.beside(from) {
            go(&one, key(&format!("{}/{name}", Review::scope(&key(to)))));
        }
        // Those of a page that left this address before are not its own.
        let views = views_of(Some(&key(from)));
        if self.get(views.as_str()).is_some_and(|now| now.key == views) {
            go(&views, views_of(Some(&key(to))));
        }
        (writes, expected)
    }

    /// Moves a page with all that belongs to it, as a person.
    pub fn move_page(&self, from: &str, to: &str) {
        let (writes, expected) = self.plan(from, to);
        block_on(self.team.write(&ana(), writes, expected)).unwrap();
        assert_eq!(self.get(from).unwrap().key, key(to));
    }

    pub fn last(&self) -> CommitId {
        block_on(self.store.commit(Vec::new(), Vec::new(), factkeep_contract::Author::default()))
            .unwrap()
            .commit
    }
}
