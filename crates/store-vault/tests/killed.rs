//! What is left when the program is killed while it commits.
#![cfg(unix)]
#![allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]

mod common;

use std::process::{Child, Command, Stdio};
use std::time::Duration;

use common::*;

const CHILD_FOLDER: &str = "FACTKEEP_TEST_VAULT";
/// Kills the program that started `git commit`. Git itself goes on, as it does after a real kill.
const KILL: &str = "kill -9 $(ps -o ppid= -p $PPID)\nsleep 0.3";

/// How often a writer is killed, each time a little later.
const TURNS: u64 = 30;
/// So many turns more, if there are too few commits by then.
const MORE_TURNS: u64 = 60;
/// Fewer commits would show little about a kill.
const ENOUGH: usize = 30;

/// Runs one of the ignored tests below as a separate program.
fn child(test: &str, repo: &Repo) -> Child {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["--exact", test, "--ignored", "--quiet"]).env(CHILD_FOLDER, &repo.vault);
    command.stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap()
}

fn child_store() -> VaultStore {
    let folder = std::env::var_os(CHILD_FOLDER).expect("this runs only as part of another test");
    VaultStore::open(folder.as_ref(), TestClock::new().clock()).unwrap()
}

#[test]
#[ignore = "another test starts it as a program of its own"]
fn writes_once() {
    write(&child_store(), &[("spend", number(2), Some(1)), ("deep/fresh", number(2), None)]).ok();
}

#[test]
#[ignore = "another test starts it as a program of its own"]
fn writes_for_ever() {
    let store = child_store();
    let count = |name: &str| block_on(store.history(&[key(name)], At::Latest)).unwrap()[0].len() as u64;
    for number_of in 1..=u32::MAX {
        let (pair, new) = (count("pair"), format!("new/{}-{number_of}", std::process::id()));
        let seen = (pair > 0).then_some(pair);
        let value = || number(pair.cast_signed() + 1);
        write(&store, &[("pair", value(), seen), ("other", value(), seen), (&new, value(), None)]).unwrap();
    }
}

/// Moves a note to and fro, with new words each second time.
#[test]
#[ignore = "another test starts it as a program of its own"]
fn moves_for_ever() {
    let store = child_store();
    loop {
        for (from, to) in [("a/one", "b/two"), ("b/two", "a/one")] {
            let Some(now) = get(&store, from, At::Latest).filter(|now| now.key == key(from)) else {
                continue;
            };
            let mut fact = now.fact;
            if to == "a/one" {
                fact.text = format!("{}.\n", now.version.0);
            }
            let write = Write::new(key(to), fact).moved_from(key(from));
            let seen = vec![
                Expected { key: key(from), version: Some(now.version) },
                Expected { key: key(to), version: None },
            ];
            block_on(store.commit(vec![write], seen, Author::default())).unwrap();
        }
    }
}

/// A person has other work in the same folder, staged and not, and finds it as it was.
fn killed_in(hook: &str) -> (Repo, Snapshot) {
    let repo = Repo::new();
    repo.put("spend.md", "---\nstatus: supported\nvalue: 1\nkind: observed\n---\n");
    repo.put("edited.md", "one\n");
    repo.commit_all();
    repo.put("edited.md", "two\n");
    repo.put("staged.md", "new\n");
    repo.git(&["add", "staged.md"]);
    let before = repo.snapshot();
    repo.hook("pre-commit", hook);
    child("writes_once", &repo).wait().unwrap();
    (repo, before)
}

/// Scenario: vault-store: The program is killed while it writes
#[test]
fn a_commit_that_was_not_made_is_taken_back() {
    let (repo, before) = killed_in(&format!("{KILL}\nexit 1"));
    let store = repo.open();
    repo.hook("pre-commit", "");
    assert_eq!(repo.snapshot(), before);
    assert!(!repo.dir.path().join(".git/index.lock").exists());
    let done = write(&store, &[("spend", number(2), Some(1)), ("deep/fresh", number(2), None)]).unwrap();
    assert_eq!(done.versions, [Version(2), Version(1)]);
}

/// Git finishes the commit alone. Whoever opens the store meanwhile waits for it, and keeps it.
///
/// Scenario: vault-store: The program is killed while it writes
#[test]
fn a_commit_that_git_finishes_alone_stays() {
    let (repo, _) = killed_in(KILL);
    let store = repo.open();
    repo.hook("pre-commit", "");
    let found =
        block_on(store.get_many(&[key("spend"), key("deep/fresh")], At::Commit(CommitId(2)))).unwrap();
    assert!(found.iter().flatten().all(|record| record.fact == number(2)), "{found:?}");
    assert_eq!(found.iter().flatten().count(), 2);
    let status = repo.git(&["status", "--porcelain", "--untracked-files=all"]);
    assert_eq!(status, " M edited.md\nA  staged.md\n");
    assert!(!repo.dir.path().join(".git/index.lock").exists());
    write(&store, &[("spend", number(3), Some(2))]).unwrap();
}

/// Scenario: vault-store: Someone changed a note after the kill
#[test]
fn an_edit_after_the_kill_stays() {
    let (repo, _) = killed_in(&format!("{KILL}\nexit 1"));
    // The next program must not mistake it for its own.
    let edit = "---\nstatus: supported\nvalue: 9\nkind: observed\n---\nBy hand.\n";
    repo.put("spend.md", edit);
    let store = repo.open();
    assert_eq!(repo.text("spend.md"), edit);
    assert!(!repo.vault.join("deep/fresh.md").exists());
    let refused = write(&store, &[("spend", number(3), Some(1))]).unwrap_err();
    assert!(matches!(refused, StoreError::NotRecorded(_)), "{refused}");
}

/// Wherever the kill falls, each commit is there as a whole or not at all, and the next program goes on.
///
/// Scenario: vault-store: The program is killed while it writes
#[test]
fn a_kill_at_any_moment_leaves_whole_commits() {
    let repo = Repo::new();
    let made = || repo.git(&["rev-list", "--count", "--all"]).trim().parse::<usize>().unwrap();
    let mut turn = 0;
    // On a busy computer a writer gets less done before it is killed, so it takes more turns to kill enough of them.
    while turn < TURNS || (made() <= ENOUGH && turn < TURNS + MORE_TURNS) {
        let mut writer = child("writes_for_ever", &repo);
        std::thread::sleep(Duration::from_millis(60 + turn % TURNS * 17));
        writer.kill().unwrap();
        writer.wait().unwrap();
        let store = repo.open();
        assert_eq!(repo.git(&["status", "--porcelain", "--untracked-files=all"]), "", "turn {turn}");
        assert!(!repo.dir.path().join(".git/index.lock").exists(), "turn {turn}");
        let both = block_on(store.history(&[key("pair"), key("other")], At::Latest)).unwrap();
        let commits = made();
        assert_eq!([both[0].len(), both[1].len()], [commits, commits], "turn {turn}");
        turn += 1;
    }
    let made = made();
    assert!(
        made > ENOUGH,
        "after {turn} turns the writers made {made} commits, and more than {ENOUGH} are needed"
    );
    let on_branch = repo.git(&["rev-list", "--count", "HEAD"]).trim().parse::<usize>().unwrap();
    assert!(on_branch > ENOUGH, "only {on_branch} of {made} commits are on the branch");
}

/// The note is at one of its two places, whole, and never at both or none.
///
/// Scenario: vault-store: The program is killed while it writes
#[test]
fn a_kill_in_the_middle_of_a_move_loses_nothing() {
    let repo = Repo::new();
    repo.put("a/one.md", "---\nstatus: supported\nvalue: 1\nown: field\n---\nWords.\n");
    repo.commit_all();
    let id = get(&repo.open(), "a/one", At::Latest).unwrap().id;
    let count = || repo.git(&["rev-list", "--count", "HEAD"]).trim().parse::<usize>().unwrap();
    for turn in 0..TURNS {
        let mut writer = child("moves_for_ever", &repo);
        std::thread::sleep(Duration::from_millis(60 + turn * 17));
        writer.kill().unwrap();
        writer.wait().unwrap();
        let store = repo.open();
        assert_eq!(repo.git(&["status", "--porcelain", "--untracked-files=all"]), "", "turn {turn}");
        let files = ["a/one.md", "b/two.md"].map(|name| repo.vault.join(name).exists());
        assert!(files[0] != files[1], "turn {turn}: {files:?}");
        let found = get(&store, "a/one", At::Latest).unwrap();
        assert_eq!((found.key == key("a/one"), found.id), (files[0], id.clone()), "turn {turn}");
        assert_eq!(found.addresses.len() + 1, count(), "turn {turn}: each commit is one move");
        let left = std::fs::read_dir(repo.vault.join(if files[0] { "a" } else { "b" })).unwrap().count();
        assert_eq!(left, 1, "turn {turn}: something is left beside the note");
    }
    assert!(count() > 10, "only {} commits", count());
}
