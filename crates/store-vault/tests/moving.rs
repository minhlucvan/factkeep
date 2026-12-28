//! What a move does to the files and to Git, and what counts as one if someone else made it.

#![allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]

mod common;

use common::*;

fn saw(name: &str, version: Option<u64>) -> Expected {
    Expected { key: key(name), version: version.map(Version) }
}

/// Moves facts in one commit, each with the words that it has.
fn go(store: &VaultStore, moves: &[(&str, &str)]) -> Result<Committed, StoreError> {
    let (mut writes, mut seen) = (Vec::new(), Vec::new());
    for (from, to) in moves {
        let now = get(store, from, At::Latest).unwrap();
        writes.push(Write::new(key(to), now.fact).moved_from(key(from)));
        seen.extend([saw(from, Some(now.version.0)), saw(to, None)]);
    }
    block_on(store.commit(writes, seen, Author::default()))
}

fn now(store: &VaultStore, name: &str) -> (String, u64) {
    let found = get(store, name, At::Latest).unwrap();
    (found.key.to_string(), found.version.0)
}

/// What each path became in the last commit, as Git shows it.
fn shown(repo: &Repo) -> String {
    repo.git(&["show", "--format=", "--name-status", "--find-renames=100%", "HEAD"]).trim().to_owned()
}

const PLAIN: &str = "---\nvalue: 1\nstatus: supported\n---\nWords.\n";

/// Scenario: vault-store: A note moves
#[test]
fn a_move_is_a_rename_and_nothing_else() {
    let repo = Repo::new();
    let text = "---\r\ntags: [ own ]   # mine\r\nstatus:   supported\r\nvalue: 1\r\n---\r\n# Spend\r\n\r\nWords.  \r\n";
    repo.put("Team/Old Spend.md", text);
    repo.put("edited.md", "one\n");
    repo.put("Team/other.md", PLAIN);
    repo.commit_all();
    repo.put("edited.md", "two\n");
    repo.put("staged.md", "new\n");
    repo.git(&["add", "staged.md"]);
    let store = repo.open();
    let first = get(&store, "team/old-spend", At::Latest).unwrap();

    let done = go(&store, &[("team/old-spend", "team/costs")]).unwrap();
    assert_eq!((done.commit, done.versions), (CommitId(2), vec![Version(1)]));
    assert_eq!(repo.text("Team/costs.md"), text, "it stays in the folder that is there");
    assert!(!repo.vault.join("Team/Old Spend.md").exists());
    assert_eq!(shown(&repo), "R100\tTeam/Old Spend.md\tTeam/costs.md");
    let message = repo.git(&["log", "-1", "--format=%B"]);
    assert_eq!(
        message.trim(),
        "factkeep: team/old-spend to team/costs\n\nFactkeep-Moved: team/old-spend team/costs"
    );
    let status = repo.git(&["status", "--porcelain", "--untracked-files=all"]);
    assert_eq!(status, " M edited.md\nA  staged.md\n");
    let moved = get(&repo.open(), "team/old-spend", At::Latest).unwrap();
    assert_eq!((moved.key, moved.id, moved.fact), (key("team/costs"), first.id, first.fact));

    // To another folder with the same last part: the file keeps its name too, and an empty folder goes.
    repo.put("Archive/x.md", PLAIN);
    repo.commit_all();
    go(&store, &[("team/costs", "archive/costs"), ("team/other", "archive/2026/other")]).unwrap();
    assert_eq!(repo.text("Archive/costs.md"), text);
    assert_eq!(repo.text("Archive/2026/other.md"), PLAIN);
    assert!(!repo.vault.join("Team").exists());
}

/// Scenario: vault-store: A note moves
#[test]
fn a_note_that_names_its_key_changes_only_that_line() {
    let repo = Repo::new();
    let text = "---\nvalue: 1\nkey: team/spend # its name\nstatus: supported\n---\nkey: team/spend\n";
    repo.put("Anything.md", text);
    repo.put("team/pace.md", &text.replace("spend", "pace"));
    repo.commit_all();
    let store = repo.open();
    let done = go(&store, &[("team/spend", "old/spend"), ("team/pace", "old/pace")]).unwrap();
    assert_eq!(done.versions, [Version(1), Version(1)]);
    let line = |name: &str| text.replacen("team/spend", name, 1);
    assert_eq!(repo.text("Anything.md"), line("old/spend"), "it was never called by its key");
    assert_eq!(repo.text("old/pace.md"), line("old/pace").replace("team/spend", "team/pace"));
    assert_eq!(now(&store, "team/spend"), ("old/spend".into(), 1));
    assert_eq!(now(&store, "team/pace"), ("old/pace".into(), 1));
}

/// Scenario: vault-store: The title is the name of the file
#[test]
fn a_new_name_is_a_new_title() {
    let repo = Repo::new();
    let text = "---\nstatus: supported\nrests_on: [\"[[source]]\"]\n---\nNo title.\n";
    repo.put("Ana Maria.md", text);
    repo.put("source.md", PLAIN);
    repo.commit_all();
    repo.put("source.md", &PLAIN.replace('1', "2"));
    repo.commit_all();
    let store = repo.open();
    // In another folder it is still called the same.
    assert_eq!(go(&store, &[("ana-maria", "people/ana-maria")]).unwrap().versions, [Version(1)]);
    assert_eq!(repo.text("people/Ana Maria.md"), text);

    let done = go(&store, &[("people/ana-maria", "people/ana")]).unwrap();
    assert_eq!(done.versions, [Version(2)]);
    assert_eq!(repo.text("people/ana.md"), text);
    let found = get(&store, "ana-maria", At::Latest).unwrap();
    assert_eq!((found.version, found.fact.value.clone()), (Version(2), "ana".into()));
    // Nobody looked at the source again, so the new title must not hide that it changed.
    assert_eq!(found.fact.rests_on, [Dependency::new(key("source"), Version(1))]);

    // Other words at the same time: the title still follows the file.
    let mut fact = found.fact;
    fact.text = "Other words.\n".into();
    let write = Write::new(key("people/anna"), fact).moved_from(key("people/ana"));
    let seen = vec![saw("people/ana", Some(2)), saw("people/anna", None)];
    let done = block_on(store.commit(vec![write], seen, Author::default())).unwrap();
    assert_eq!(done.versions, [Version(3)]);
    assert_eq!(repo.text("people/anna.md"), text.replace("No title.", "Other words."));
    assert_eq!(get(&store, "people/anna", At::Latest).unwrap().fact.value, "anna");
}

/// Scenario: vault-store: Someone writes the line by hand
#[test]
fn a_line_that_the_files_do_not_show_moves_nothing() {
    let repo = Repo::new();
    repo.put("a.md", PLAIN);
    repo.put("b.md", PLAIN);
    repo.commit_all();
    let by_hand = |lines: &[&str]| {
        let message = format!("by hand\n\n{}", lines.join("\n"));
        repo.git(&["add", "-A"]);
        repo.git(&["commit", "-qm", &message]);
    };
    repo.put("c.md", PLAIN);
    by_hand(&["Factkeep-Moved: a c"]);
    let store = repo.open();
    assert_eq!((now(&store, "a"), now(&store, "c")), (("a".into(), 1), ("c".into(), 1)));
    let named = || {
        let problems = store.problems().unwrap();
        problems.iter().map(|one| format!("{}: {}", one.path, one.problem)).collect::<Vec<_>>()
    };
    let hash = repo.git(&["rev-parse", "HEAD"])[..10].to_owned();
    let found = named();
    assert!(found.len() == 1 && found[0].starts_with(&format!("commit {hash}: ")), "{found:?}");
    assert!(found[0].contains("`a c`"), "{found:?}");

    // An edit of one of them says that someone looked at it.
    repo.put("c.md", &PLAIN.replace('1', "3"));
    repo.commit_all();
    assert_eq!(named(), Vec::<String>::new());

    // Onto a note that is there, from one that never was, and words that are no keys.
    std::fs::rename(repo.vault.join("a.md"), repo.vault.join("b.md")).unwrap();
    by_hand(&[
        "Factkeep-Moved: a b",
        "Factkeep-Moved: nothing b",
        "Factkeep-Moved: a",
        "Factkeep-Moved: A  B",
    ]);
    assert_eq!(get(&store, "a", At::Latest), None);
    assert_eq!(get(&store, "b", At::Latest).unwrap().addresses, []);
    assert_eq!(named().len(), 4, "{:?}", named());

    // One that the files show counts, whoever wrote it.
    std::fs::rename(repo.vault.join("b.md"), repo.vault.join("d.md")).unwrap();
    by_hand(&["Factkeep-Moved: b d", "Factkeep-Made: d {\"how\":\"nonsense\"}"]);
    assert_eq!(now(&store, "b").0, "d");
}

/// Scenario: vault-store: A person renames a note
#[test]
fn a_rename_by_hand_counts_if_the_folder_asks_for_it() {
    let repo = Repo::new();
    repo.put("factkeep.toml", "follow_renames_from = \"2026-01-02\"\n");
    let rename = |from: &str, to: &str| {
        std::fs::rename(repo.vault.join(from), repo.vault.join(to)).unwrap();
    };
    let words = |value: &str| PLAIN.replace('1', value);
    repo.put("early.md", PLAIN);
    repo.put("Spend.md", &words("2"));
    repo.commit_all();
    rename("early.md", "earlier.md");
    repo.commit_all();
    let link = "---\nvalue: 5\nstatus: supported\nrests_on: [\"[[Spend]]\"]\n---\nSee [[Spend]].\n";
    repo.put("report.md", link);
    repo.commit_all();
    let store = repo.open();
    assert_eq!(get(&store, "early", At::Latest), None, "that was before the date");
    let first = get(&store, "spend", At::Latest).unwrap();

    rename("Spend.md", "Costs.md");
    assert_eq!(
        get(&store, "costs", At::Latest).unwrap().id,
        None,
        "nobody knows yet what the commit will hold"
    );
    repo.commit_all_at("2026-01-02T00:00:00Z");
    let moved = get(&store, "spend", At::Latest).unwrap();
    assert_eq!((moved.key, moved.version, moved.id), (key("costs"), first.version, first.id));
    assert_eq!(store.problems().unwrap(), []);
    // The words of the report change, and later its value. The link in it still means the note that moved.
    repo.put("report.md", &link.replace("See", "Look at"));
    repo.put("Costs.md", &words("3"));
    repo.commit_all_at("2026-01-03T00:00:00Z");
    let rests_on = || get(&store, "report", At::Latest).unwrap().fact.rests_on;
    assert_eq!(rests_on(), [Dependency::new(key("spend"), Version(1))]);
    repo.put("report.md", &link.replace("value: 5", "value: 6"));
    repo.commit_all_at("2026-01-04T00:00:00Z");
    assert_eq!(rests_on(), [Dependency::new(key("costs"), Version(2))]);

    // Back again, with `git revert`.
    rename("Costs.md", "x.md");
    repo.commit_all_at("2026-01-05T00:00:00Z");
    repo.git_at("2026-01-06T00:00:00Z", &["revert", "--no-edit", "HEAD"]);
    let back = get(&store, "x", At::Latest).unwrap();
    assert_eq!((back.key.as_str(), back.version, back.addresses.len()), ("costs", Version(2), 3));
}

/// Scenario: vault-store: Two notes have the same content
#[test]
fn renames_that_nobody_can_tell_apart_do_not_count() {
    let repo = Repo::new();
    repo.put("factkeep.toml", "follow_renames_from = \"2026-01-01\"\n");
    repo.put("a.md", PLAIN);
    repo.put("b.md", PLAIN);
    repo.put("c.md", &PLAIN.replace('1', "3"));
    repo.commit_all();
    for (from, to) in [("a.md", "x.md"), ("b.md", "y.md"), ("c.md", "z.md")] {
        std::fs::rename(repo.vault.join(from), repo.vault.join(to)).unwrap();
    }
    repo.commit_all();
    let store = repo.open();
    assert_eq!((get(&store, "a", At::Latest), get(&store, "b", At::Latest)), (None, None));
    assert_eq!(now(&store, "c").0, "z");
    let problems = store.problems().unwrap();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].problem.contains("a.md, b.md to x.md, y.md"), "{problems:?}");
}

#[test]
fn a_date_that_is_none_is_refused() {
    let repo = Repo::new();
    repo.put("factkeep.toml", "follow_renames_from = \"soon\"\n");
    let error = VaultStore::open(&repo.vault, repo.clock.clock()).err().unwrap().to_string();
    assert!(error.contains("follow_renames_from `soon` is not a date"), "{error}");
}

/// Pages that link to each other move and change in one commit, and what comes back is what was written.
#[test]
fn a_place_moves_with_its_links_and_new_words() {
    let repo = Repo::new();
    let link = |to: &str| PLAIN.replace("---\nWords", &format!("rests_on: [\"[[{to}]]\"]\n---\nWords"));
    repo.put("old/a.md", &link("old/b"));
    repo.put("old/b.md", PLAIN);
    repo.put("old/c.md", &link("b"));
    repo.commit_all();
    let store = repo.open();
    let read = |name: &str| get(&store, name, At::Latest).unwrap();
    let mut a = read("old/a").fact;
    a.text = "Other words.\n".into();
    let mut b = read("old/b").fact;
    b.value = 2.into();
    let c = read("old/c").fact;
    let writes = [("a", a.clone()), ("b", b), ("c", c.clone())].map(|(name, fact)| {
        Write::new(key(&format!("new/{name}")), fact).moved_from(key(&format!("old/{name}")))
    });
    let seen = ["a", "b", "c"].into_iter();
    let seen =
        seen.flat_map(|name| [saw(&format!("old/{name}"), Some(1)), saw(&format!("new/{name}"), None)]);
    let done = block_on(store.commit(writes.to_vec(), seen.collect(), Author::default())).unwrap();
    assert_eq!(done.versions, [Version(2), Version(2), Version(1)]);
    assert_eq!((read("new/a").fact, read("new/c").fact), (a, c));
    assert_eq!(repo.text("new/c.md"), link("b"), "words that say the same stay as they are");
}

#[test]
fn a_move_never_writes_over_a_file() {
    let repo = Repo::new();
    repo.put("a.md", PLAIN);
    repo.put("gone.md", PLAIN);
    repo.put("plain.md", "no fact\n");
    repo.put("folder/x.md", "no fact\n");
    repo.commit_all();
    std::fs::remove_file(repo.vault.join("gone.md")).unwrap();
    repo.commit_all();
    repo.put("new.md", "someone just wrote this\n");
    let store = repo.open();
    let before = repo.snapshot();
    for to in ["plain", "new", "gone", "plain.md/x", "folder"] {
        let to = if to == "plain.md/x" { "a.md/x" } else { to };
        let done = go(&store, &[("a", to)]);
        if to == "folder" {
            // A folder of that name is no note.
            done.unwrap();
        } else {
            done.unwrap_err();
            assert_eq!(repo.snapshot(), before, "{to}");
        }
    }
    assert_eq!(repo.text("folder.md"), PLAIN);
}

/// Scenario: vault-store: A note moves
#[test]
fn a_refused_move_leaves_everything_as_it_was() {
    let repo = Repo::new();
    repo.put("deep/er/a.md", PLAIN);
    repo.put("b.md", PLAIN);
    repo.put("mine.md", "one\n");
    repo.commit_all();
    repo.put("mine.md", "two\n");
    let store = repo.open();
    let before = repo.snapshot();
    repo.hook("pre-commit", "exit 1");
    go(&store, &[("deep/er/a", "x/y/a"), ("b", "deep/er/b")]).unwrap_err();
    std::fs::remove_file(repo.dir.path().join(".git/hooks/pre-commit")).unwrap();
    assert_eq!(repo.snapshot(), before);
    assert!(!repo.vault.join("x").exists());

    // An edit that is not committed would get lost, or be taken along unseen.
    repo.put("b.md", &PLAIN.replace('1', "9"));
    let refused = go(&store, &[("b", "c")]).unwrap_err();
    assert!(matches!(refused, StoreError::NotRecorded(_)), "{refused}");
    // Also one in a field of their own, which makes no new version.
    repo.put("b.md", &PLAIN.replace("value: 1", "value: 1\ntags: [mine]"));
    let refused = go(&store, &[("b", "c")]).unwrap_err();
    assert!(matches!(refused, StoreError::NotRecorded(_)), "{refused}");
}

/// What an id names must not depend on what else is a fact. Before, each id after the new one in its commit meant the
/// next page, and with it what hangs on an id, such as the limit of a mandate.
///
/// Scenario: identity: The first commit gets one more fact
#[test]
fn a_setting_that_makes_one_more_fact_changes_no_id() {
    let repo = Repo::new();
    for name in ["b", "c", "d/e"] {
        repo.put(&format!("{name}.md"), PLAIN);
    }
    // Both stand before one of the others, and are no facts until a setting knows this word.
    for name in ["a", "b2"] {
        repo.put(&format!("{name}.md"), "---\nstatus: sure\n---\nWords.\n");
    }
    repo.commit_all();
    let ids = |store: &VaultStore, names: &[&str]| -> Vec<String> {
        names.iter().map(|name| get(store, name, At::Latest).unwrap().id.unwrap().to_string()).collect()
    };
    let store = repo.open();
    assert_eq!(names(&store, At::Latest), ["b", "c", "d/e"]);
    let first = ids(&store, &["b", "c", "d/e"]);
    drop(store);

    repo.put("factkeep.toml", "[status]\nsure = \"supported\"\n");
    let store = repo.open();
    assert_eq!(names(&store, At::Latest), ["a", "b", "b2", "c", "d/e"]);
    assert_eq!(ids(&store, &["b", "c", "d/e"]), first);
    for (name, id) in ["b", "c", "d/e"].into_iter().zip(&first) {
        let found = get(&store, &format!("sys/ids/{}", id.to_lowercase()), At::Latest).unwrap();
        assert_eq!(found.key, key(name), "{id}");
    }
}
