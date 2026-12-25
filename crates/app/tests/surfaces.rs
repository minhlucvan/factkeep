//! Facts as files, over every store.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::SystemTime;

use common::{block_on, clock, given, key, noon};
use factkeep_app::{Address, AnyStore, Built, Facts, PROJECT_FILE, Project, Surfaces, Written};
use factkeep_contract::{Clock, Version};
use serde_json::{Value, json};
use tempfile::TempDir;

const STORES: [&str; 3] = ["memory://", "sqlite://facts.db", "vault://./notes"];
const INDEX: &str = ".factkeep.files.json";

/// A project folder with one store.
struct Place {
    folder: TempDir,
    store: &'static str,
    facts: Facts,
    time: Arc<AtomicI64>,
}

fn settings(folder: &Path, store: &str, surfaces: &[(&str, &str)]) -> Project {
    let mut text = format!("store = \"{store}\"\n");
    for (path, scope) in surfaces {
        text += &format!("[[surface]]\npath = \"{path}\"\n");
        if !scope.is_empty() {
            text += &format!("scope = \"{scope}\"\n");
        }
    }
    fs::write(folder.join(PROJECT_FILE), text).unwrap();
    Project::find(folder).unwrap().unwrap()
}

fn git(folder: &Path, args: &[&str]) {
    assert!(Command::new("git").args(args).current_dir(folder).status().unwrap().success());
}

impl Place {
    fn new(store: &'static str, surfaces: &[(&str, &str)]) -> Self {
        let folder = tempfile::tempdir().unwrap();
        git(folder.path(), &["init", "--quiet"]);
        git(folder.path(), &["config", "user.name", "Test"]);
        git(folder.path(), &["config", "user.email", "test@example.com"]);
        let project = settings(folder.path(), store, surfaces);
        let address = Address::parse(store, folder.path()).unwrap();
        let (time, clock) = clock();
        let opened = AnyStore::create(&address, Clock::clone(&clock)).unwrap();
        let facts = Facts::new(opened, clock).with_surfaces(Surfaces::of(&project, &address, 0));
        Self { folder, store, facts, time }
    }

    /// The same store after the project file was changed.
    fn named_again(self, surfaces: &[(&str, &str)]) -> Self {
        let project = settings(self.folder.path(), self.store, surfaces);
        let address = Address::parse(self.store, self.folder.path()).unwrap();
        let facts = self.facts.with_surfaces(Surfaces::of(&project, &address, 0));
        Self { facts, ..self }
    }

    fn at(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.at(name)).unwrap_or_else(|error| panic!("{}: {name}: {error}", self.store))
    }

    fn add(&self, name: &str, fields: Value) -> Written {
        block_on(self.facts.add(key(name), given(fields), false)).unwrap()
    }

    fn set(&self, name: &str, saw: u64, fields: Value) -> Written {
        block_on(self.facts.set(key(name), Version(saw), given(fields), false)).unwrap()
    }

    fn build(&self) -> Built {
        block_on(self.facts.build(false)).unwrap()
    }

    /// What `check` says about files, by path.
    fn behind(&self) -> BTreeMap<String, String> {
        let files = block_on(self.facts.check(None)).unwrap().files;
        files.into_iter().map(|found| (found.path, found.problem)).collect()
    }

    fn touched(&self, name: &str) -> SystemTime {
        fs::metadata(self.at(name)).unwrap().modified().unwrap()
    }
}

fn price(value: u64) -> Value {
    json!({"value": value, "kind": "asserted", "status": "supported"})
}

fn from(source: &str) -> Value {
    json!({"value": 1, "kind": "derived", "status": "supported", "rests_on": [{"key": source}]})
}

/// Scenario: file-surface: One scope in three shapes
#[test]
fn a_project_names_its_files() {
    let all =
        [("out/pages", "price"), ("out/p.md", "price"), ("out/p.csv", "price"), ("out/p.json", "price")];
    let files = ["out/pages/price.md", "out/p.md", "out/p.csv", "out/p.json"];
    for store in STORES {
        let place = Place::new(store, &all);
        assert_eq!(place.add("price/a", price(20)).warnings, Vec::<String>::new());
        place.add("team/b", price(4));
        for file in files {
            let text = place.read(file);
            assert!(text.contains("price/a") && !text.contains("team/b"), "{store}: {text}");
            fs::remove_file(place.at(file)).unwrap();
        }
        let mut made = place.build().files;
        made.sort();
        assert_eq!(made, ["out/p.csv", "out/p.json", "out/p.md", "out/pages/price.md"], "{store}");
        let before = files.map(|file| place.touched(file));
        assert_eq!(place.build(), Built::default(), "{store}");
        assert_eq!(files.map(|file| place.touched(file)), before, "{store}");
        assert!(place.behind().is_empty(), "{store}");
    }
}

/// Scenario: file-surface: A fact changes
#[test]
fn only_files_that_show_the_change_are_written() {
    for store in STORES {
        let place = Place::new(store, &[("out", "")]);
        place.add("a/price", price(20));
        place.add("b/other", price(1));
        place.add("c/cost", from("a/price"));
        let other = place.touched("out/b.md");
        let index = place.read(INDEX);
        place.set("a/price", 1, json!({"value": 25}));
        assert!(place.read("out/a.md").contains("a/price: 25 (v2"), "{store}");
        assert!(place.read("out/c.md").contains("c/cost: **STALE because of a/price:** 1"), "{store}");
        assert_eq!(place.touched("out/b.md"), other, "{store}");
        assert_ne!(place.read(INDEX), index, "{store}");
    }
}

/// Scenario: file-surface: A change far below
#[test]
fn a_change_reaches_every_surface() {
    for store in STORES {
        let place = Place::new(store, &[("price.csv", "price"), ("plan.json", "plan")]);
        place.add("price/a", price(20));
        place.add("cost/b", from("price/a"));
        place.add("plan/c", from("cost/b"));
        place.set("price/a", 1, json!({"value": 25}));
        assert!(place.read("price.csv").contains("price/a,25,"), "{store}");
        assert!(
            place
                .read("plan.json")
                .contains("\"plan/c\":{\"status\":\"stale\",\"why\":\"because of cost/b\"")
        );
    }
}

/// Scenario: file-surface: Time passes
#[test]
fn a_date_that_comes_changes_no_file() {
    for store in STORES {
        let place = Place::new(store, &[("a.md", "")]);
        place.add("a", json!({"value": 1, "kind": "asserted", "status": "supported", "due": "2026-02-01"}));
        let before = place.read("a.md");
        assert!(before.contains("look again by 2026-02-01"), "{before}");
        place.time.store(noon("12-01").as_millis(), Ordering::SeqCst);
        assert_eq!(place.build(), Built::default());
        assert_eq!(place.read("a.md"), before);
    }
}

/// Scenario: file-surface: Another store is asked
#[test]
fn only_the_named_store_has_files() {
    let folder = tempfile::tempdir().unwrap();
    let project = || settings(folder.path(), "sqlite://facts.db", &[("a.md", "")]);
    let other = Address::parse("sqlite://other.db", folder.path()).unwrap();
    let named = Address::parse("sqlite://./facts.db", folder.path()).unwrap();
    assert!(Surfaces::of(&project(), &other, 0).is_none());
    assert!(Surfaces::of(&project(), &named, 0).is_some());
}

/// Scenario: file-surface: A file is behind
#[test]
fn a_note_changed_by_hand_leaves_files_behind() {
    let place = Place::new("vault://./notes", &[("a.csv", "")]);
    place.add("a", price(20));
    let index = place.read(INDEX);
    let note = place.at("notes/a.md");
    fs::write(&note, fs::read_to_string(&note).unwrap().replace("20", "21")).unwrap();
    git(place.folder.path(), &["commit", "--quiet", "-am", "By hand"]);
    assert_eq!(place.read(INDEX), index);
    assert_eq!(place.behind()["a.csv"], "is behind the facts");
    assert_eq!(place.build().files, ["a.csv"]);
    assert!(place.read("a.csv").contains("a,21,"));
    assert!(place.behind().is_empty());
}

/// Scenario: file-surface: Someone edits a made file
#[test]
fn an_edit_by_hand_is_kept_and_named() {
    for store in STORES {
        let place = Place::new(store, &[("out", ""), ("all.csv", "")]);
        fs::write(place.at("all.csv"), "mine\n").unwrap();
        assert!(place.add("a/x", price(20)).warnings[0].contains("all.csv"), "{store}");
        assert_eq!(place.read("all.csv"), "mine\n");
        fs::remove_file(place.at("all.csv")).unwrap();
        place.build();

        let edited = place.read("out/a.md").replace("20", "22");
        fs::write(place.at("out/a.md"), &edited).unwrap();
        let written = place.set("a/x", 1, json!({"value": 25}));
        assert!(written.warnings.len() == 1 && written.warnings[0].contains("out/a.md"), "{written:?}");
        assert_eq!(place.read("out/a.md"), edited, "{store}");
        let index: Value = serde_json::from_str(&place.read(INDEX)).unwrap();
        let shown = |path: &str| index["surfaces"][path]["commit"].as_u64().unwrap();
        assert!(shown("out") < shown("all.csv"), "{store}: a surface that is behind names the older commit");
        assert!(place.read("all.csv").contains("a/x,25,"), "{store}");
        assert!(place.behind()["out/a.md"].contains("changed by hand"), "{store}");
        assert_eq!(place.build().problems.len(), 1, "{store}");
        fs::remove_file(place.at("out/a.md")).unwrap();
        assert_eq!(place.build().files, ["out/a.md"], "{store}");
        assert!(place.behind().is_empty(), "{store}");
    }
}

/// Scenario: file-surface: The files cannot be written
#[cfg(unix)]
#[test]
fn the_facts_are_stored_without_the_files() {
    use std::os::unix::fs::PermissionsExt;
    let allow = |folder: &Path, mode| fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
    for store in STORES {
        let place = Place::new(store, &[("shut/a.csv", ""), ("open/a.csv", "")]);
        fs::create_dir(place.at("shut")).unwrap();
        allow(&place.at("shut"), 0o500);
        let written = place.add("a", price(20));
        assert!(written.commit.is_some() && written.warnings[0].contains("shut/a.csv"), "{written:?}");
        assert!(!written.warnings[0].contains("open/a.csv"), "{written:?}");
        assert!(place.read("open/a.csv").contains("a,20,"), "{store}");
        assert!(place.behind().contains_key("shut/a.csv"), "{store}");
        allow(&place.at("shut"), 0o700);
        assert_eq!(place.set("a", 1, json!({"value": 21})).warnings, Vec::<String>::new());
        assert!(place.read("shut/a.csv").contains("a,21,"), "{store}");

        // The same with a file that is there already. It is still ours afterwards.
        allow(&place.at("shut"), 0o500);
        assert_eq!(place.set("a", 2, json!({"value": 22})).warnings.len(), 1, "{store}");
        assert!(place.read("shut/a.csv").contains("a,21,"), "{store}");
        allow(&place.at("shut"), 0o700);
        assert_eq!(place.set("a", 3, json!({"value": 23})).warnings, Vec::<String>::new());
    }
}

/// Scenario: file-surface: A run is stopped halfway
#[test]
fn a_stopped_run_is_finished_by_the_next() {
    for store in STORES {
        let place = Place::new(store, &[("a.csv", ""), ("b.csv", "")]);
        place.add("a", price(20));
        let (old, old_index) = (place.read("b.csv"), place.read(INDEX));
        place.set("a", 1, json!({"value": 21}));
        // As a run leaves it that was killed between the two files.
        let mut index: Value = serde_json::from_str(&old_index).unwrap();
        let new: Value = serde_json::from_str(&place.read(INDEX)).unwrap();
        index["coming"] = new["files"].clone();
        fs::write(place.at(INDEX), index.to_string()).unwrap();
        fs::write(place.at("b.csv"), old).unwrap();
        assert_eq!(place.set("a", 2, json!({"value": 22})).warnings, Vec::<String>::new(), "{store}");
        assert!(place.read("a.csv").contains("a,22,") && place.read("b.csv").contains("a,22,"), "{store}");
        assert!(!place.read(INDEX).contains("coming"), "{store}");
    }
}

/// Scenario: file-surface: A run is stopped halfway
#[test]
fn the_coming_hashes_are_written_first() {
    for store in STORES {
        let place = Place::new(store, &[("a.csv", ""), ("b.csv", "")]);
        place.add("a", price(20));
        // A folder in the place of a file stops the run there, with the index as it was before that file.
        fs::remove_file(place.at("b.csv")).unwrap();
        fs::create_dir(place.at("b.csv")).unwrap();
        assert!(place.set("a", 1, json!({"value": 21})).warnings[0].contains("b.csv"), "{store}");
        fs::remove_dir(place.at("b.csv")).unwrap();
        fs::write(place.at("a.csv"), "").unwrap();
        let mut files = place.build().files;
        files.sort();
        assert_eq!(files, ["a.csv", "b.csv"], "an empty file holds nothing of a person");
    }
}

/// Scenario: file-surface: A path leads elsewhere
#[cfg(unix)]
#[test]
fn nothing_is_written_elsewhere() {
    let elsewhere = tempfile::tempdir().unwrap();
    for store in STORES {
        let place = Place::new(store, &[("link/a.csv", ""), ("b.csv", ""), ("notes/c.csv", ""), ("out", "")]);
        std::os::unix::fs::symlink(elsewhere.path(), place.at("link")).unwrap();
        fs::write(elsewhere.path().join("b.csv"), "").unwrap();
        std::os::unix::fs::symlink(elsewhere.path().join("b.csv"), place.at("b.csv")).unwrap();
        fs::create_dir(place.at("out")).unwrap();
        std::os::unix::fs::symlink(elsewhere.path(), place.at("out/x")).unwrap();
        place.add("x/y/z", price(1));
        let behind = place.behind();
        for file in ["link/a.csv", "b.csv", "out/x/y.md"] {
            assert!(behind[file].contains("symbolic link"), "{store}: {behind:?}");
        }
        assert_eq!(behind.contains_key("notes/c.csv"), store.starts_with("vault"), "{store}: {behind:?}");
        assert_eq!(place.at("notes/c.csv").exists(), !store.starts_with("vault"));
        assert_eq!(fs::read_dir(elsewhere.path()).unwrap().count(), 1, "{store}");
        assert_eq!(fs::read(elsewhere.path().join("b.csv")).unwrap(), b"", "{store}");
    }
    let folder = tempfile::tempdir().unwrap();
    for bad in ["../a.csv", "/a.csv", ".git/a.csv", "a.xlsx"] {
        fs::write(
            folder.path().join(PROJECT_FILE),
            format!("store = \"memory://\"\n[[surface]]\npath = \"{bad}\"\n"),
        )
        .unwrap();
        let refused = Project::find(folder.path()).unwrap_err().to_string();
        assert!(refused.contains(bad), "{refused}");
    }
    let twice = "store = \"memory://\"\n[[surface]]\npath = \"out\"\n[[surface]]\npath = \"out/a.csv\"\n";
    fs::write(folder.path().join(PROJECT_FILE), twice).unwrap();
    assert!(Project::find(folder.path()).unwrap_err().to_string().contains("same place"));
}

/// Scenario: file-surface: A path leads elsewhere
#[cfg(unix)]
#[test]
fn a_folder_that_comes_back_still_holds_our_files() {
    let elsewhere = tempfile::tempdir().unwrap();
    for store in STORES {
        let place = Place::new(store, &[("out", "")]);
        place.add("a", price(1));
        fs::rename(place.at("out"), place.at("aside")).unwrap();
        std::os::unix::fs::symlink(elsewhere.path(), place.at("out")).unwrap();
        assert_eq!(place.set("a", 1, json!({"value": 2})).warnings.len(), 1, "{store}");
        fs::remove_file(place.at("out")).unwrap();
        fs::rename(place.at("aside"), place.at("out")).unwrap();
        assert_eq!(place.set("a", 2, json!({"value": 3})).warnings, Vec::<String>::new(), "{store}");
        assert!(place.read("out/a.md").contains("a: 3"), "{store}");
    }
}

/// Scenario: file-surface: A page is no longer needed
#[test]
fn what_nobody_makes_is_deleted_or_named() {
    for store in STORES {
        let place = Place::new(store, &[("out", ""), ("a.csv", "")]);
        place.add("a/x", price(1));
        place.add("b/y", price(1));
        place.add("c/z", price(1));
        let edited = place.read("out/c.md") + "mine\n";
        fs::write(place.at("out/c.md"), &edited).unwrap();
        fs::write(place.at("out/other.md"), "not ours").unwrap();

        let place = place.named_again(&[("out", "a")]);
        let built = place.build();
        assert_eq!(built.files, ["out/b.md"], "{store}");
        assert!(!place.at("out/b.md").exists() && place.at("out/a.md").exists(), "{store}");
        assert_eq!(place.read("out/c.md"), edited, "{store}");
        assert_eq!(place.read("out/other.md"), "not ours", "{store}");
        let named: Vec<&str> = built.problems.iter().map(|problem| problem.path.as_str()).collect();
        assert_eq!(named, ["out/c.md", "a.csv"], "{store}");
        assert!(place.at("a.csv").exists() && place.behind().contains_key("a.csv"), "{store}");

        let place = place.named_again(&[]);
        assert!(place.behind().contains_key("out/a.md"), "{store}");
        for file in ["out/a.md", "out/c.md", "a.csv"] {
            fs::remove_file(place.at(file)).unwrap();
        }
        assert!(place.behind().is_empty(), "{store}");
        place.build();
        assert!(!place.at(INDEX).exists(), "{store}");
    }
}

/// An index can come from anywhere, so it must not lead us to a file that is not below a surface.
#[test]
fn a_false_index_deletes_nothing() {
    let place = Place::new("sqlite://facts.db", &[("out", "")]);
    place.add("a", price(1));
    let index: Value = serde_json::from_str(&place.read(INDEX)).unwrap();
    let hash = index["files"]["out/a.md"].clone();
    for name in ["README.md", "out/x.txt"] {
        fs::copy(place.at("out/a.md"), place.at(name)).unwrap();
    }
    let mut index = index;
    for name in ["README.md", "out/x.txt", "out/../README.md", "../README.md"] {
        index["files"][name] = hash.clone();
    }
    fs::write(place.at(INDEX), index.to_string()).unwrap();
    assert_eq!(place.build().files, Vec::<String>::new());
    assert!(place.at("README.md").exists() && place.at("out/x.txt").exists());

    fs::write(place.at(INDEX), "<<<<<<< ours").unwrap();
    let warning = place.set("a", 1, json!({"value": 2})).warnings.remove(0);
    assert!(warning.contains(INDEX), "{warning}");
    assert!(place.read("out/a.md").contains("a: 1"));
}

#[test]
fn a_dry_run_writes_no_file() {
    let place = Place::new("sqlite://facts.db", &[("a.csv", "")]);
    block_on(place.facts.add(key("a"), given(price(1)), true)).unwrap();
    assert_eq!(block_on(place.facts.build(true)).unwrap().files, ["a.csv"]);
    assert!(!place.at("a.csv").exists() && !place.at(INDEX).exists());
}

/// A server that was started before the project file changed must not undo what a newer program made.
#[test]
fn the_project_file_is_read_each_time() {
    let place = Place::new("sqlite://facts.db", &[]);
    place.add("a", price(1));
    assert!(!place.at(INDEX).exists());
    settings(place.folder.path(), place.store, &[("a.csv", "")]);
    place.set("a", 1, json!({"value": 2}));
    assert!(place.read("a.csv").contains("a,2,"));
    settings(place.folder.path(), "sqlite://other.db", &[("a.csv", "")]);
    place.set("a", 2, json!({"value": 3}));
    assert!(place.read("a.csv").contains("a,2,"));
}
