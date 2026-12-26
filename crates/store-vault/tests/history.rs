//! What counts as a commit and a version.
#![allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]

mod common;

use common::*;

fn note(value: i64) -> String {
    format!("---\nstatus: supported\nkind: observed\nvalue: {value}\n---\n")
}

/// Scenario: vault-store: A branch is merged
#[test]
fn a_merge_is_one_commit() {
    let repo = Repo::new();
    repo.put("a.md", &note(1));
    repo.commit_all();
    repo.git(&["checkout", "-qb", "side"]);
    for value in [2, 3] {
        repo.put("a.md", &note(value));
        repo.commit_all();
    }
    repo.git(&["checkout", "-q", "main"]);
    repo.put("b.md", &note(1));
    repo.commit_all();
    repo.git_at("2026-02-01T00:00:00Z", &["merge", "-q", "--no-ff", "-m", "merge", "side"]);
    let store = repo.open();
    assert_eq!(versions(&store, "a"), [(1, 1), (2, 3)]);
    let merged = get(&store, "a", At::Latest).unwrap();
    assert_eq!((merged.fact.value, merged.recorded_at), (3.into(), time("2026-02-01T00:00:00Z")));
    assert_eq!(get(&store, "a", At::Time(time("2026-01-15T00:00:00Z"))).unwrap().fact.value, 1);
}

/// Scenario: vault-store: Git holds dates out of order
#[test]
fn dates_never_go_back() {
    let repo = Repo::new();
    for (value, date) in
        [(1, "2026-03-01T00:00:00Z"), (2, "2026-01-01T00:00:00Z"), (3, "2026-04-01T00:00:00Z")]
    {
        repo.put("a.md", &note(value));
        repo.commit_all_at(date);
    }
    let store = repo.open();
    let at = |date| get(&store, "a", At::Time(time(date))).map(|record| record.fact.value);
    assert_eq!(at("2026-02-01T00:00:00Z"), None);
    assert_eq!(at("2026-03-01T00:00:00Z"), Some(2.into()));
    assert_eq!(at("2026-05-01T00:00:00Z"), Some(3.into()));
    let second = get(&store, "a", At::Commit(CommitId(2))).unwrap();
    assert_eq!(second.recorded_at, time("2026-03-01T00:00:00Z"));
    // The store's own clock is behind, so its commit takes the last date.
    let done = write(&store, &[("b", number(1), None)]).unwrap();
    assert_eq!(done.recorded_at, time("2026-04-01T00:00:00Z"));
}

/// Scenario: vault-store: The clock is between two seconds
#[test]
fn part_of_a_second_counts_as_the_next() {
    let repo = Repo::new();
    repo.clock.set("2026-03-02T12:00:00.500Z");
    let store = repo.open();
    let done = write(&store, &[("a", number(1), None)]).unwrap();
    assert_eq!(done.recorded_at, time("2026-03-02T12:00:01Z"));
    assert_eq!(get(&store, "a", At::Latest).unwrap().recorded_at, done.recorded_at);
    assert_eq!(get(&store, "a", At::Time(time("2026-03-02T12:00:00.999Z"))), None);
}

/// Scenario: vault-store: The folder is part of a larger repository
#[test]
fn looks_only_at_its_own_folder() {
    let repo = Repo::with_vault("docs/my vault");
    let outside = |value| std::fs::write(repo.dir.path().join("outside.md"), note(value)).unwrap();
    outside(9);
    repo.commit_all();
    repo.put("a.md", &note(1));
    repo.commit_all();
    outside(10);
    repo.commit_all();
    repo.git(&["commit", "-qm", "empty", "--allow-empty"]);
    outside(11);
    let store = repo.open();
    assert_eq!(names(&store, At::Latest), ["a"]);
    assert_eq!(versions(&store, "a"), [(1, 1)]);
    let done = write(&store, &[("a", number(2), Some(1)), ("deep/b", number(1), None)]).unwrap();
    assert_eq!((done.commit, done.versions), (CommitId(2), vec![Version(2), Version(1)]));
    let written = repo.git(&["show", "--format=", "--name-only", "HEAD"]);
    assert_eq!(written, "docs/my vault/a.md\ndocs/my vault/deep/b.md\n");
    assert_eq!(repo.git(&["status", "--porcelain"]), " M outside.md\n");
    repo.put("a.md", &note(5));
    assert_eq!(get(&store, "a", At::Latest).unwrap().version, Version(3));
}

/// Scenario: vault-store: The repository has no commits
#[test]
fn starts_in_an_empty_repository() {
    let repo = Repo::new();
    let store = repo.open();
    assert!(names(&store, At::Latest).is_empty());
    assert!(names(&store, At::Time(time("2030-01-01T00:00:00Z"))).is_empty());
    repo.put("hand.md", &note(1));
    let hand = get(&store, "hand", At::Latest).unwrap();
    assert_eq!((hand.version, hand.commit), (Version(1), CommitId(1)));
    let done = write(&store, &[("a", number(1), None)]).unwrap();
    assert_eq!((done.commit, done.versions), (CommitId(1), vec![Version(1)]));
    assert_eq!(repo.git(&["status", "--porcelain"]), "?? hand.md\n");
}

/// Scenario: vault-store: There is no usable repository
#[test]
fn says_how_to_get_a_repository() {
    let clock = TestClock::new();
    let refusal = |path: &std::path::Path| VaultStore::open(path, clock.clock()).err().unwrap().to_string();
    let folder = tempfile::tempdir().unwrap();
    assert!(refusal(folder.path()).contains("git init"));
    assert!(refusal(&folder.path().join("none")).contains("none"));

    let repo = Repo::new();
    for value in [1, 2] {
        repo.put("a.md", &note(value));
        repo.commit_all();
    }
    let source = format!("file://{}", repo.dir.path().display());
    let (bare, cut) = (folder.path().join("bare"), folder.path().join("cut"));
    repo.git(&["clone", "-q", "--bare", &source, bare.to_str().unwrap()]);
    repo.git(&["clone", "-q", "--depth", "1", &source, cut.to_str().unwrap()]);
    assert!(refusal(&bare).contains("git clone"), "{}", refusal(&bare));
    assert!(refusal(&cut).contains("--unshallow"), "{}", refusal(&cut));
}

/// Scenario: vault-store: A note is edited by hand
#[test]
fn an_edit_is_the_next_version() {
    let repo = Repo::new();
    repo.put("a.md", &note(1));
    repo.put("b.md", &note(1));
    repo.commit_all();
    let store = repo.open();
    repo.put("a.md", &note(2));
    repo.put("new.md", &note(1));
    std::fs::remove_file(repo.vault.join("b.md")).unwrap();
    repo.clock.set("2026-06-01T00:00:00Z");
    let edited = get(&store, "a", At::Latest).unwrap();
    assert_eq!((edited.version, edited.commit, edited.fact.value), (Version(2), CommitId(2), 2.into()));
    assert_eq!(edited.recorded_at, time("2026-06-01T00:00:00Z"));
    assert_eq!(names(&store, At::Latest), ["a", "new"]);
    assert_eq!(versions(&store, "a"), [(1, 1), (2, 2)]);
    for at in [At::Commit(CommitId(1)), At::Time(time("2027-01-01T00:00:00Z"))] {
        assert_eq!(names(&store, at), ["a", "b"]);
        assert_eq!(get(&store, "a", at).unwrap().fact.value, 1);
    }
    // An unfinished commit cannot be asked for: it may still change.
    assert_eq!(try_get(&store, "a", At::Commit(CommitId(2))), Err(StoreError::UnknownCommit(CommitId(2))));
    repo.put("a.md", "---\nstatus: supported\nkind: observed\nvalue: 1\ntags: x\n---\n");
    assert_eq!(get(&store, "a", At::Latest).unwrap().version, Version(1), "a tag is not part of the fact");
}

/// A caller that reads twice, to see that nothing moved, must not be told that time did.
#[test]
fn an_unchanged_edit_reads_the_same_later() {
    let repo = Repo::new();
    repo.put("a.md", &note(1));
    let store = repo.open();
    let first = get(&store, "a", At::Latest);
    repo.clock.set("2026-06-01T00:00:00Z");
    assert_eq!(get(&store, "a", At::Latest), first);
    repo.put("a.md", &note(2));
    assert_eq!(get(&store, "a", At::Latest).unwrap().recorded_at, time("2026-06-01T00:00:00Z"));
}

/// Scenario: vault-store: A note is deleted and written again
#[test]
fn a_deleted_note_keeps_its_past() {
    let repo = Repo::new();
    repo.put("a.md", &note(1));
    repo.commit_all();
    let store = repo.open();
    std::fs::remove_file(repo.vault.join("a.md")).unwrap();
    assert_eq!(get(&store, "a", At::Latest), None);
    assert!(write(&store, &[("a", number(1), None)]).unwrap_err().to_string().contains("commit"));
    repo.commit_all();
    assert_eq!(get(&store, "a", At::Latest), None);
    assert_eq!(versions(&store, "a"), [(1, 1)]);
    let late = write(&store, &[("a", number(1), Some(1))]);
    assert!(matches!(late, Err(StoreError::Conflict { actual: None, .. })), "{late:?}");
    let done = write(&store, &[("a", number(1), None)]).unwrap();
    assert_eq!((done.commit, done.versions), (CommitId(3), vec![Version(2)]));
    assert_eq!(get(&store, "a", At::Commit(CommitId(2))), None);
    assert_eq!(get(&store, "a", At::Commit(CommitId(1))).unwrap().version, Version(1));
}

/// Scenario: vault-store: Another program commits
#[test]
fn never_answers_from_an_old_copy() {
    let repo = Repo::new();
    let (one, two) = (repo.open(), repo.open());
    assert_eq!(get(&one, "a", At::Latest), None);
    write(&two, &[("a", number(1), None)]).unwrap();
    assert_eq!(get(&one, "a", At::Time(time("2027-01-01T00:00:00Z"))).unwrap().fact.value, 1);
    repo.put("a.md", &note(2));
    repo.commit_all();
    assert_eq!(get(&one, "a", At::Commit(CommitId(2))).unwrap().fact.value, 2);
    // Another branch, or changed settings, are another history.
    repo.git(&["checkout", "-qb", "side", "HEAD~1"]);
    assert_eq!(get(&one, "a", At::Latest).unwrap().fact.value, 1);
    assert!(try_get(&one, "a", At::Commit(CommitId(2))).is_err());
    repo.put("b.md", "---\nstatus: known\n---\n# B\n");
    assert_eq!(names(&one, At::Latest), ["a"]);
    repo.put("factkeep.toml", "[status]\nknown = \"supported\"\n");
    assert_eq!(names(&one, At::Latest), ["a", "b"]);
}

/// Scenario: vault-store: A person looks with Git
#[test]
fn git_shows_the_author() {
    let repo = Repo::new();
    let store = repo.open();
    let by = Author { agent: Some("importer".into()), session: Some("run 7".into()), ..Author::default() };
    let fact = number(1);
    let writes = vec![Write { key: key("a"), fact }];
    block_on(store.commit(writes, vec![Expected { key: key("a"), version: None }], by.clone())).unwrap();
    let message = repo.git(&["log", "-1", "--format=%B"]);
    assert!(message.contains("\nFactkeep-Agent: importer\nFactkeep-Session: run 7"), "{message}");
    assert!(!repo.text("a.md").contains("importer"));
    assert_eq!(get(&repo.open(), "a", At::Latest).unwrap().by, by);
}

/// Scenario: vault-store: A person edits a note by hand
#[test]
fn a_hand_edit_shows_the_git_name() {
    let repo = Repo::new();
    repo.put("a.md", &note(1));
    let store = repo.open();
    assert_eq!(get(&store, "a", At::Latest).unwrap().by, Author::default(), "nobody committed it yet");
    repo.git(&["add", "-A"]);
    let name = "user.name=Đặng \u{1f}Hà";
    repo.git(&["-c", name, "-c", "user.email=ha@example.com", "commit", "-qm", "Edit"]);
    let by = get(&store, "a", At::Latest).unwrap().by;
    assert!(by.agent.is_none() && by.check().is_ok(), "{by:?}");
    assert!(by.person.as_ref().is_none_or(|name| !name.contains("example.com")), "{by:?}");
    repo.put("a.md", &note(2));
    repo.git(&["add", "-A"]);
    repo.git(&["-c", "user.name=Đặng Hà", "-c", "user.email=ha@example.com", "commit", "-qm", "Edit"]);
    assert_eq!(get(&store, "a", At::Latest).unwrap().by.person.as_deref(), Some("Đặng Hà"));
}

/// People set Git up in ways that change how it writes and shows a message.
#[test]
fn git_settings_do_not_change_the_author() {
    let repo = Repo::new();
    for (name, value) in [("trailer.separators", "="), ("i18n.logOutputEncoding", "ISO-8859-1")] {
        repo.git(&["config", name, value]);
    }
    let by = Author { person: Some("Đặng Hà".into()), ..Author::default() };
    let writes = vec![Write { key: key("a"), fact: number(1) }];
    let store = repo.open();
    block_on(store.commit(writes, vec![Expected { key: key("a"), version: None }], by.clone())).unwrap();
    assert_eq!(get(&store, "a", At::Latest).unwrap().by, by);

    // Git would record this name wrongly, so nothing may be written.
    repo.git(&["config", "i18n.commitEncoding", "ISO-8859-1"]);
    let again = |by: &Author| {
        let writes = vec![Write { key: key("b"), fact: number(1) }];
        block_on(store.commit(writes, vec![Expected { key: key("b"), version: None }], by.clone()))
    };
    let error = again(&by).unwrap_err().to_string();
    assert!(error.contains("git config i18n.commitEncoding UTF-8"), "{error}");
    assert_eq!(names(&store, At::Latest), ["a"]);
    again(&Author { person: Some("Ha".into()), ..Author::default() }).unwrap();
}

/// Everything a store says about every commit, also where it refuses.
fn all_answers(store: &VaultStore) -> Vec<String> {
    let mut changed = block_on(store.changed(CommitId(0), usize::MAX)).unwrap();
    changed.unreadable.sort_by(|one, other| one.key.cmp(&other.key));
    let commits = (0..=changed.last.0).map(|commit| At::Commit(CommitId(commit)));
    let mut answers = vec![format!("{changed:?}")];
    for at in commits.chain([At::Latest]) {
        let keys = block_on(store.scan(None, Page { after: None, limit: usize::MAX }, at));
        let history = block_on(store.history(keys.as_deref().unwrap_or_default(), at));
        answers.push(format!("{at:?} {keys:?} {history:?}"));
    }
    answers
}

/// Scenario: vault-store: A long history is not read again
#[test]
fn an_open_store_does_not_read_old_commits_again() {
    let repo = Repo::new();
    repo.put("shop/a.md", "---\nstatus: supported\nvalue: 1\n---\n");
    repo.commit_all();
    let folder = repo.git(&["rev-parse", "HEAD:shop"]);
    repo.put("shop/a.md", "---\nstatus: supported\nvalue: 2\n---\n");
    repo.commit_all();
    let store = repo.open();
    assert_eq!(versions(&store, "shop/a"), [(1, 1), (2, 2)]);

    // Without this, Git cannot say what the first commit changed.
    let (start, rest) = folder.trim().split_at(2);
    std::fs::remove_file(repo.dir.path().join(".git/objects").join(start).join(rest)).unwrap();
    assert!(VaultStore::open(&repo.vault, repo.clock.clock()).is_err());

    write(&store, &[("shop/a", number(3), Some(2))]).unwrap();
    repo.put("shop/a.md", "---\nstatus: supported\nvalue: 4\n---\n");
    repo.commit_all();
    assert_eq!(versions(&store, "shop/a"), [(1, 1), (2, 2), (3, 3), (4, 4)]);
}

/// Scenario: vault-store: People use Git beside an open store
#[test]
fn an_open_store_agrees_with_a_fresh_one() {
    let repo = Repo::with_vault("notes");
    // Git takes a folder away when a branch has nothing in it.
    std::fs::write(repo.dir.path().join(".git/info/exclude"), "stays\n").unwrap();
    repo.put("stays", "");
    let store = repo.open();
    let agree = |step: &str| assert_eq!(all_answers(&store), all_answers(&repo.open()), "after: {step}");
    let note = |name: &str, value: i64| {
        repo.put(name, &format!("---\nstatus: supported\nvalue: {value}\nrests_on: [\"[[a]]\"]\n---\n"));
    };
    let mut turn = 0;
    // The store writes between the steps, so that it always knows the last commit but one.
    let mut writes = || {
        turn += 1;
        write(&store, &[(&format!("own-{turn}"), number(turn), None)]).unwrap();
    };
    agree("nothing");
    writes();
    agree("a first commit of its own");
    note("a.md", 1);
    note("b.md", 1);
    repo.commit_all();
    agree("a commit by a person");
    note("a.md", 2);
    repo.commit_all();
    note("a.md", 3);
    repo.commit_all();
    writes();
    agree("two commits by a person and one of its own");
    std::fs::write(repo.dir.path().join("outside.txt"), "x").unwrap();
    repo.commit_all();
    agree("a commit outside the folder");
    note("b.md", 2);
    repo.commit_all_at("2020-01-01T00:00:00Z");
    agree("a commit with an old date");
    repo.git(&["mv", "notes/b.md", "notes/c.md"]);
    repo.commit_all();
    agree("a note with another name");
    repo.put("c.md", "---\nstatus: supported\nvalue: [\n---\n");
    repo.commit_all();
    agree("a mistake in a note");
    note("c.md", 5);
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--amend", "-m", "again"]);
    agree("an amended commit");
    writes();
    repo.git(&["reset", "-q", "--hard", "HEAD~2"]);
    agree("a reset to an older commit");

    // The merge has the commit that the store knows as its first parent, then as its second.
    for is_second in [false, true] {
        repo.git(&["switch", "-q", "-c", "side"]);
        note("side.md", if is_second { 7 } else { 6 });
        repo.commit_all();
        note("side.md", if is_second { 9 } else { 8 });
        repo.commit_all();
        repo.git(&["switch", "-q", "main"]);
        writes();
        agree("a commit beside a branch");
        if is_second {
            repo.git(&["switch", "-q", "side"]);
            repo.git(&["merge", "-q", "--no-ff", "-m", "merge", "main"]);
            agree("a merge that has the known commit as its second parent");
            repo.git(&["branch", "-q", "-f", "main", "side"]);
            repo.git(&["switch", "-q", "main"]);
        } else {
            repo.git(&["merge", "-q", "--no-ff", "-m", "merge", "side"]);
        }
        agree("a merge");
        repo.git(&["branch", "-q", "-D", "side"]);
    }

    repo.git(&["switch", "-q", "--orphan", "empty"]);
    agree("a branch without a commit");
    note("d.md", 1);
    repo.commit_all();
    agree("the first commit of another branch");
    repo.git(&["switch", "-q", "main"]);
    agree("back on the first branch");
    // A page that is a fact only with the new settings.
    repo.put("page.md", "---\nstatus: checked\nvalue: 1\n---\n");
    repo.commit_all();
    agree("a page");
    repo.put("factkeep.toml", "[status]\nchecked = \"supported\"\n");
    note("e.md", 1);
    repo.commit_all();
    agree("other settings");
    repo.put("page.md", "---\nstatus: checked\nvalue: 2\n---\n");
    repo.commit_all();
    writes();
    agree("a commit after other settings");
    note("a.md", 99);
    agree("an edit that is not committed");
}
