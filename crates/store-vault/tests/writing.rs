//! What a commit does to a repository, and what it leaves alone.
#![allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]

mod common;

use common::*;

fn with_other_work() -> Repo {
    let repo = Repo::new();
    repo.put("spend.md", "---\nstatus: supported\nvalue: 1\nkind: observed\n---\n");
    repo.put("edited.md", "one\n");
    repo.put("staged.md", "one\n");
    repo.put("gone.md", "one\n");
    repo.put("both.txt", "one\n");
    repo.commit_all();
    repo.put("staged.md", "two\n");
    repo.put("both.txt", "two\n");
    repo.put("staged new.md", "new\n");
    repo.git(&["add", "staged.md", "both.txt", "staged new.md"]);
    repo.git(&["rm", "-q", "--cached", "gone.md"]);
    repo.put("both.txt", "three\n");
    repo.put("edited.md", "two\n");
    repo.put("untracked.md", "new\n");
    repo
}

/// Scenario: vault-store: Other work is waiting
#[test]
fn leaves_other_work_alone() {
    let repo = with_other_work();
    let (_, _, status, files) = repo.snapshot();
    write(&repo.open(), &[("spend", number(2), Some(1)), ("deep/fresh", number(3), None)]).unwrap();
    assert_eq!(repo.git(&["show", "--format=", "--name-only", "HEAD"]), "deep/fresh.md\nspend.md\n");
    let (_, staged, status_after, files_after) = repo.snapshot();
    assert_eq!(status_after, status);
    assert!(staged.contains("deep/fresh.md"));
    let others = |files: Vec<(std::path::PathBuf, Vec<u8>)>| -> Vec<_> {
        files
            .into_iter()
            .filter(|(path, _)| !path.ends_with("spend.md") && !path.ends_with("deep/fresh.md"))
            .collect()
    };
    assert_eq!(others(files_after), others(files));
}

/// Scenario: vault-store: A commit hook refuses
#[test]
fn a_refused_commit_leaves_no_trace() {
    // The second hook also rewrites the note, as formatters do.
    for hook in
        ["echo 'not today' >&2; exit 1", "echo x >> spend.md; git add -A; echo 'not today' >&2; exit 1"]
    {
        let repo = with_other_work();
        let store = repo.open();
        repo.hook("pre-commit", hook);
        let before = repo.snapshot();
        let refused = write(&store, &[("spend", number(2), Some(1)), ("deep/er/fresh", number(3), None)]);
        assert!(refused.unwrap_err().to_string().contains("not today"));
        assert_eq!(repo.snapshot(), before);
        assert!(!repo.vault.join("deep").exists());
        assert_eq!(get(&store, "spend", At::Latest).unwrap().fact.value, 1);
    }
}

/// The words are those of Git and of the system. A hook says them here instead of a full disk.
#[test]
fn a_full_disk_is_named() {
    let repo = with_other_work();
    let store = repo.open();
    repo.hook(
        "pre-commit",
        "echo 'fatal: unable to write new index file: No space left on device' >&2; exit 1",
    );
    let before = repo.snapshot();
    let refused = write(&store, &[("spend", number(2), Some(1))]).unwrap_err().to_string();
    for word in ["the disk of the store is full", "was not written", "make room", "unable to write"] {
        assert!(refused.contains(word), "{word}: {refused}");
    }
    assert_eq!(repo.snapshot(), before);
    let left = |entry: std::io::Result<std::fs::DirEntry>| entry.unwrap().file_name().into_string().unwrap();
    let mut names = std::fs::read_dir(repo.dir.path().join(".git")).unwrap().map(left);
    assert!(!names.any(|name| name.starts_with(".factkeep") || name.starts_with("factkeep-writing")));
    repo.hook("pre-commit", "exit 0");
    write(&store, &[("spend", number(2), Some(1))]).unwrap();
}

/// Scenario: vault-store: A commit hook refuses
#[test]
fn a_hook_that_refuses_does_not_blame_the_disk() {
    let repo = Repo::new();
    repo.hook("pre-commit", "echo 'not today' >&2; exit 1");
    let refused = write(&repo.open(), &[("a", number(1), None)]).unwrap_err().to_string();
    assert!(!refused.contains("full"), "{refused}");
    // It tried whether there is room, and left nothing behind.
    let mut names =
        std::fs::read_dir(repo.dir.path().join(".git")).unwrap().map(|entry| entry.unwrap().file_name());
    assert!(!names.any(|name| name.to_string_lossy().starts_with(".factkeep")));
}

#[test]
fn a_refused_commit_leaves_no_trace_in_a_larger_repository() {
    // Windows allows no such sign in a name.
    let repo = Repo::with_vault(if cfg!(windows) { "docs/my 'vault'" } else { "docs/my \"vault\"" });
    repo.put("a.md", "---\nstatus: supported\nkind: observed\nvalue: 1\n---\n");
    repo.commit_all();
    let store = repo.open();
    repo.hook("pre-commit", "exit 1");
    let before = repo.snapshot();
    assert!(write(&store, &[("a", number(2), Some(1)), ("deep/new", number(3), None)]).is_err());
    assert_eq!(repo.snapshot(), before);
}

/// What someone wrote while a slow hook ran must not be lost when the commit is undone.
#[test]
fn keeps_what_was_written_meanwhile() {
    let repo = Repo::new();
    repo.hook("pre-commit", "echo precious >> a.md; exit 1");
    let refused = write(&repo.open(), &[("a", number(1), None)]).unwrap_err().to_string();
    assert!(refused.contains("factkeep-kept"), "{refused}");
    assert!(!repo.vault.join("a.md").exists());
    assert!(repo.text(".git/factkeep-kept/1-a.md").ends_with("precious\n"));
}

#[cfg(unix)]
#[test]
fn respects_and_keeps_file_rights() {
    use std::os::unix::fs::PermissionsExt;
    let repo = Repo::new();
    repo.put("a.md", "---\nstatus: supported\nvalue: 1\n---\n");
    repo.commit_all();
    let path = repo.vault.join("a.md");
    let store = repo.open();
    let set = |mode| std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
    set(0o444);
    let refused = write(&store, &[("a", number(2), Some(1))]).unwrap_err().to_string();
    assert!(refused.contains("read-only"), "{refused}");
    set(0o600);
    write(&store, &[("a", number(2), Some(1))]).unwrap();
    assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
}

#[test]
fn a_partial_copy_does_not_fetch_when_read() {
    let repo = Repo::new();
    for value in [1, 2] {
        repo.put("a.md", &format!("---\nstatus: supported\nvalue: {value}\n---\n"));
        repo.commit_all();
    }
    repo.git(&["config", "uploadpack.allowFilter", "true"]);
    let copy = tempfile::tempdir().unwrap();
    let source = format!("file://{}", repo.dir.path().display());
    repo.git(&["clone", "-q", "--filter=blob:none", &source, copy.path().to_str().unwrap()]);
    let refused = VaultStore::open(copy.path(), repo.clock.clock()).err().unwrap().to_string();
    assert!(refused.contains("--filter"), "{refused}");
}

#[test]
fn refuses_a_path_that_git_ignores() {
    let repo = Repo::new();
    repo.put(".gitignore", "drafts\n");
    repo.commit_all();
    let before = repo.snapshot();
    let refused = write(&repo.open(), &[("drafts/a", number(1), None), ("b", number(1), None)]);
    assert!(refused.unwrap_err().to_string().contains("drafts"));
    assert_eq!(repo.snapshot(), before);
}

/// A person's Git settings change what Git prints. They must not change what the store reads.
#[test]
fn works_with_any_git_settings() {
    let repo = Repo::with_vault("vault");
    for (name, value) in [
        ("log.showRoot", "false"),
        ("log.showSignature", "true"),
        ("log.follow", "true"),
        ("log.diffMerges", "off"),
        ("log.decorate", "full"),
        ("format.pretty", "oneline"),
        ("diff.renames", "copies"),
        ("diff.relative", "true"),
        ("diff.external", "false"),
        ("core.quotepath", "true"),
        ("core.pager", "false"),
        ("color.ui", "always"),
        ("status.short", "true"),
        ("status.relativePaths", "true"),
        ("status.showUntrackedFiles", "no"),
        ("commit.verbose", "true"),
        ("commit.cleanup", "scissors"),
    ] {
        repo.git(&["config", name, value]);
    }
    let store = repo.open();
    write(&store, &[("e/1", number(1), None)]).unwrap();
    repo.put("Đ.md", "---\nstatus: supported\nvalue: 5\n---\n");
    assert_eq!(names(&store, At::Latest), ["d", "e/1"]);
    repo.commit_all();
    std::fs::rename(repo.vault.join("Đ.md"), repo.vault.join("Ê.md")).unwrap();
    assert_eq!(names(&store, At::Latest), ["e", "e/1"]);
    repo.commit_all();
    assert_eq!(names(&store, At::Commit(CommitId(3))), ["e", "e/1"]);
    write(&store, &[("e", number(6), Some(1))]).unwrap();
    assert_eq!(versions(&store, "e"), [(1, 3), (2, 4)]);
}

#[test]
fn hooks_run_as_they_would_for_a_person() {
    let repo = Repo::new();
    repo.hook("pre-commit", "env > .git/seen; git diff --cached --name-only -- '*.md' > .git/names");
    write(&repo.open(), &[("a", number(1), None)]).unwrap();
    assert_eq!(repo.text(".git/names"), "a.md\n");
    let seen = repo.text(".git/seen");
    for name in ["GIT_LITERAL_PATHSPECS", "GIT_OPTIONAL_LOCKS", "GIT_CONFIG_PARAMETERS"] {
        assert!(!seen.contains(name), "{name} reached the hook");
    }
}

#[test]
fn says_so_when_a_hook_changes_the_note() {
    let repo = Repo::new();
    repo.hook("pre-commit", "sed 's/value: 1/value: 9/' a.md > t && mv t a.md && git add a.md");
    let store = repo.open();
    let told = write(&store, &[("a", number(1), None)]).unwrap_err().to_string();
    assert!(told.contains("hook"), "{told}");
    assert_eq!(get(&store, "a", At::Latest).unwrap().fact.value, 9);
}

/// Scenario: vault-store: One field changes
#[test]
fn changes_only_the_field_that_differs() {
    let repo = Repo::new();
    let before = "---\r\n# mine\r\ntags:\r\n- x\r\n  # deep\r\nstatus:   proposed   # why: not sure\r\nowner: 'Ann'\r\n\
                  note: >\r\n  two\r\n\r\n  lines\r\nkind: observed\r\ndue: 2026-05-01\r\n---\r\n# T  \r\n\r\nend";
    repo.put("a.md", before);
    repo.commit_all();
    let store = repo.open();
    let mut fact = get(&store, "a", At::Latest).unwrap().fact;
    fact.status = Status::Supported;
    write(&store, &[("a", fact.clone(), Some(1))]).unwrap();
    let expected = before.replace("status:   proposed   # why", "status: supported   # why");
    assert_eq!(repo.text("a.md"), expected);

    // New fields go last, and a field that is now empty goes away. The title is still the value.
    fact.due = None;
    fact.public_at = Some(time("2026-01-02T00:00:00Z"));
    write(&store, &[("a", fact.clone(), Some(2))]).unwrap();
    let expected = expected.replace("due: 2026-05-01\r\n---", "public: 2026-01-02T00:00:00Z\r\n---");
    assert_eq!(repo.text("a.md"), expected);

    // A text without the title would lose the value, so the value is written out.
    fact.text = "no title\n---\nstatus: wrong\n---".into();
    write(&store, &[("a", fact.clone(), Some(3))]).unwrap();
    assert_eq!(get(&store, "a", At::Latest).unwrap().fact, fact);
}

#[test]
fn hostile_values_come_back_exactly() {
    let repo = Repo::new();
    let store = repo.open();
    let values = [
        serde_json::json!(0.1 + 0.2),
        serde_json::json!(2.638_344_616_030_823e-256),
        serde_json::json!(f64::MAX),
        serde_json::json!(-0.0),
        serde_json::json!("12"),
        serde_json::json!("null"),
        serde_json::json!(" # x: [y]\u{85}\u{2028}\u{feff}\0"),
        serde_json::json!([[], {}, "", {"": {"a\"b": [null]}}]),
    ];
    let texts = ["---", "\r\n---\r\n", "\u{feff}\r", "\n\n \t"];
    for (index, value) in values.into_iter().enumerate() {
        let mut fact = Fact::new(value, Kind::Derived, Status::Wrong);
        fact.text = texts[index % texts.len()].into();
        fact.valid = Some(Period { from: None, until: None });
        let name = format!("v{index}");
        write(&store, &[(&name, fact.clone(), None)]).unwrap();
        assert_eq!(get(&store, &name, At::Latest).unwrap().fact, fact);
        fact.text.push('x');
        fact.valid = None;
        write(&store, &[(&name, fact.clone(), Some(1))]).unwrap();
        assert_eq!(get(&store, &name, At::Latest).unwrap().fact, fact);
    }
}

/// Scenario: vault-store: A note has uncommitted edits
#[test]
fn refuses_to_write_over_an_edit() {
    let edit = "---\nstatus: supported\nvalue: 5\nkind: observed\n---\nmine\n";
    for only_staged in [false, true] {
        let repo = with_other_work();
        repo.put("spend.md", edit);
        if only_staged {
            repo.git(&["add", "spend.md"]);
            repo.put("spend.md", "---\nstatus: supported\nvalue: 1\nkind: observed\n---\n");
        }
        let store = repo.open();
        let seen = get(&store, "spend", At::Latest).map(|record| record.version.0);
        let before = repo.snapshot();
        let refused = write(&store, &[("spend", number(9), seen)]).unwrap_err().to_string();
        assert!(refused.contains("spend.md") && refused.contains("commit"), "{refused}");
        assert_eq!(repo.snapshot(), before);
    }
}

/// Scenario: vault-store: A page is in the way
#[test]
fn never_overwrites_a_page() {
    for (name, ignored) in [("cost.md", false), ("Cost.md", false), ("cost.md", true)] {
        let repo = Repo::new();
        if ignored {
            repo.put(".gitignore", "cost.md\n");
        }
        repo.put(name, "# My page\n");
        repo.put("x", "x");
        repo.commit_all();
        let before = repo.snapshot();
        let refused = write(&repo.open(), &[("cost", number(1), None)]).unwrap_err().to_string();
        // The page's own spelling shows that it was found by its name, also where case makes two files.
        assert!(refused.contains(name), "{refused}");
        assert_eq!(repo.snapshot(), before);
    }
}

/// Scenario: vault-store: A symbolic link leads elsewhere
#[cfg(unix)]
#[test]
fn never_follows_a_symbolic_link() {
    let outside = tempfile::tempdir().unwrap();
    let secret = "---\nstatus: supported\nvalue: 1\n---\n";
    std::fs::write(outside.path().join("secret.md"), secret).unwrap();
    let repo = Repo::new();
    std::os::unix::fs::symlink(outside.path(), repo.vault.join("out")).unwrap();
    std::os::unix::fs::symlink(outside.path().join("secret.md"), repo.vault.join("note.md")).unwrap();
    let store = repo.open();
    for committed in [false, true] {
        if committed {
            repo.commit_all();
        }
        assert!(names(&store, At::Latest).is_empty());
        let before = repo.snapshot();
        for name in ["out/new", "out/secret", "note"] {
            let refused = write(&store, &[(name, number(2), None)]).unwrap_err().to_string();
            // Git would refuse too, but only after the file had been written outside.
            let before_writing = ["symbolic link", "already there", "not committed"];
            assert!(before_writing.iter().any(|reason| refused.contains(reason)), "{refused}");
        }
        assert_eq!(repo.snapshot(), before);
    }
    assert_eq!(std::fs::read_dir(outside.path()).unwrap().count(), 1);
    assert_eq!(std::fs::read_to_string(outside.path().join("secret.md")).unwrap(), secret);
}

/// Scenario: vault-store: Git would store something else
#[test]
fn refuses_when_git_would_change_the_note() {
    let repo = Repo::new();
    repo.put(".gitattributes", "*.md text\n");
    repo.commit_all();
    let store = repo.open();
    write(&store, &[("plain", number(1), None)]).unwrap();
    let before = repo.snapshot();
    let mut fact = number(1);
    fact.text = "a\r\nb".into();
    let refused = write(&store, &[("windows", fact, None)]).unwrap_err().to_string();
    assert!(refused.contains(".gitattributes"), "{refused}");
    assert_eq!(repo.snapshot(), before);
}

/// Scenario: vault-store: Git checked the notes out with Windows line endings
#[test]
fn keeps_windows_line_endings_that_git_made() {
    let repo = Repo::new();
    repo.put("a.md", "---\nstatus: proposed\ntags: x\n---\n# T\nwords\n");
    repo.commit_all();
    repo.git(&["config", "core.autocrlf", "true"]);
    std::fs::remove_file(repo.vault.join("a.md")).unwrap();
    repo.git(&["checkout", "-q", "--", "a.md"]);
    assert!(repo.text("a.md").contains("words\r\n"), "Git did not change the line endings");
    let store = repo.open();
    let mut fact = get(&store, "a", At::Latest).unwrap().fact;
    assert_eq!(fact.text, "# T\nwords\n");
    fact.status = Status::Supported;
    write(&store, &[("a", fact.clone(), Some(1)), ("b", fact.clone(), None)]).unwrap();
    assert_eq!(repo.text("a.md"), "---\r\nstatus: supported\r\ntags: x\r\n---\r\n# T\r\nwords\r\n");
    assert_eq!(repo.git(&["show", "HEAD:a.md"]), "---\nstatus: supported\ntags: x\n---\n# T\nwords\n");
    assert_eq!(get(&store, "a", At::Latest).unwrap().fact, fact);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

/// Scenario: vault-store: The repository is in the middle of something
#[test]
fn refuses_to_commit_in_the_middle_of_something() {
    let repo = with_other_work();
    let store = repo.open();
    let head = repo.git(&["rev-parse", "HEAD"]);
    std::fs::write(repo.dir.path().join(".git/MERGE_HEAD"), head).unwrap();
    let before = repo.snapshot();
    let refused = write(&store, &[("spend", number(2), Some(1))]).unwrap_err().to_string();
    assert!(refused.contains("a merge is not finished"), "{refused}");
    assert_eq!(repo.snapshot(), before);
    std::fs::remove_file(repo.dir.path().join(".git/MERGE_HEAD")).unwrap();

    repo.git(&["checkout", "-q", "--detach"]);
    let before = repo.snapshot();
    let refused = write(&store, &[("spend", number(2), Some(1))]).unwrap_err().to_string();
    assert!(refused.contains("branch"), "{refused}");
    assert_eq!(repo.snapshot(), before);
    assert_eq!(get(&store, "spend", At::Latest).unwrap().fact.value, 1);
}

/// Scenario: vault-store: A source is not committed yet
#[test]
fn refuses_to_build_on_an_edit() {
    let repo = with_other_work();
    repo.put("spend.md", "---\nstatus: supported\nvalue: 7\n---\n");
    let store = repo.open();
    let mut pace = Fact::new(1, Kind::Derived, Status::Supported);
    pace.rests_on = vec![Dependency::new(key("spend"), Version(2))];
    let before = repo.snapshot();
    let refused = write(&store, &[("pace", pace.clone(), None)]).unwrap_err().to_string();
    assert!(refused.contains("spend.md"), "{refused}");
    assert_eq!(repo.snapshot(), before);
    // The recorded version is safe to build on.
    pace.rests_on[0].version = Version(1);
    write(&store, &[("pace", pace, None)]).unwrap();
}

/// Scenario: vault-store: Several programs write at once
#[test]
fn eight_programs_lose_nothing() {
    let repo = Repo::new();
    std::thread::scope(|scope| {
        for writer in 0..8 {
            let store = repo.open();
            scope.spawn(move || {
                loop {
                    let seen = get(&store, "count", At::Latest).map(|record| record.version.0);
                    match write(&store, &[("count", number(writer), seen)]) {
                        Ok(_) => break,
                        Err(StoreError::Conflict { .. }) => {}
                        Err(other) => panic!("{other}"),
                    }
                }
            });
        }
    });
    let store = repo.open();
    assert_eq!(versions(&store, "count"), (1..=8).map(|n| (n, n)).collect::<Vec<_>>());
    let all = block_on(store.history(&[key("count")], At::Latest)).unwrap().remove(0);
    let mut writers: Vec<_> = all.iter().map(|record| record.fact.value.as_i64().unwrap()).collect();
    writers.sort_unstable();
    assert_eq!(writers, [0, 1, 2, 3, 4, 5, 6, 7]);
}

/// Scenario: vault-store: Git is busy
#[test]
fn gives_up_when_git_stays_busy() {
    let repo = with_other_work();
    let store = repo.open();
    let before = repo.snapshot();
    let lock = repo.dir.path().join(".git/index.lock");
    std::fs::write(&lock, "").unwrap();
    let refused = write(&store, &[("spend", number(2), Some(1)), ("fresh", number(1), None)]);
    std::fs::remove_file(&lock).unwrap();
    assert!(refused.unwrap_err().to_string().contains("index.lock"));
    assert_eq!(repo.snapshot(), before);

    std::fs::write(&lock, "").unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(300));
            std::fs::remove_file(&lock).unwrap();
        });
        write(&store, &[("spend", number(2), Some(1))]).unwrap();
    });
}

/// `git commit` reads the last commit first and the index second. If a person starts it when our commit is the last
/// and the index does not hold our notes yet, their commit takes our notes out again.
///
/// Scenario: vault-store: Another program commits
#[test]
fn the_index_holds_a_note_before_the_branch_does() {
    let repo = with_other_work();
    let store = repo.open();
    // Git calls this hook when the branch has just moved.
    repo.hook(
        "reference-transaction",
        "[ \"$1\" = committed ] || exit 0\nunset GIT_INDEX_FILE\ngit ls-files -s > .git/index-then\n\
         git ls-tree -r HEAD > .git/branch-then\nls .git/index.lock > .git/lock-then",
    );
    write(&store, &[("spend", number(2), Some(1)), ("fresh", number(1), None)]).unwrap();
    let blob = |list: &str, name: &str, field: usize| {
        let line =
            repo.text(list).lines().find(|line| line.ends_with(&format!("\t{name}"))).map(str::to_owned);
        line.and_then(|line| line.split_whitespace().nth(field).map(str::to_owned))
    };
    for name in ["spend.md", "fresh.md"] {
        let branch = blob(".git/branch-then", name, 2);
        assert!(branch.is_some(), "{name}");
        assert_eq!(blob(".git/index-then", name, 1), branch, "{name}");
    }
    // Nobody else can write the index in between.
    assert!(repo.text(".git/lock-then").contains("index.lock"));
    assert!(!repo.dir.path().join(".git/index.lock").exists());
}

/// If Factkeep is killed during a commit, no one is left to take its lock away.
///
/// Scenario: vault-store: Git is busy
#[test]
fn takes_away_only_a_lock_of_its_own() {
    let repo = with_other_work();
    let store = repo.open();
    let lock = repo.dir.path().join(".git/index.lock");
    std::fs::write(&lock, "factkeep\n").unwrap();
    std::fs::write(repo.dir.path().join(".git/factkeep-index.lock"), "half").unwrap();
    write(&store, &[("spend", number(2), Some(1))]).unwrap();
    assert!(!lock.exists());

    // Git writes the new index into its own lock.
    std::fs::copy(repo.dir.path().join(".git/index"), &lock).unwrap();
    let before = std::fs::read(&lock).unwrap();
    assert!(write(&store, &[("spend", number(3), Some(2))]).is_err());
    assert_eq!(std::fs::read(&lock).unwrap(), before);
}

/// A person commits while the store does.
#[test]
fn works_beside_a_person() {
    let repo = Repo::new();
    let store = repo.open();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            for _ in 0..10 {
                // A person tries again when Git says that it is busy.
                while !std::process::Command::new("git")
                    .arg("-C")
                    .arg(repo.dir.path())
                    .args(["commit", "-qm", "person", "--allow-empty"])
                    .output()
                    .unwrap()
                    .status
                    .success()
                {}
            }
        });
        for index in 0..10 {
            write(&store, &[(&format!("n{index}"), number(index), None)]).unwrap();
        }
    });
    assert_eq!(names(&store, At::Latest).len(), 10);
    assert_eq!(repo.git(&["log", "--oneline"]).lines().count(), 20);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

/// Scenario: vault-store: A hook reads the store
#[test]
fn a_hook_can_read_the_store() {
    let repo = Repo::new();
    let me = std::env::current_exe().unwrap();
    let vault = repo.vault.display();
    let run = format!(
        "FACTKEEP_TEST_VAULT='{vault}' '{}' --ignored --exact read_inside_a_hook >&2 && touch .git/ran",
        me.display()
    );
    repo.hook("pre-commit", &run);
    let started = std::time::Instant::now();
    write(&repo.open(), &[("a", number(1), None)]).unwrap();
    assert!(started.elapsed().as_secs() < 10);
    assert!(repo.vault.join(".git/ran").exists());
}

/// Started by the hook above, in its own program.
#[test]
#[ignore = "only the hook in the test above runs it"]
fn read_inside_a_hook() {
    let Some(vault) = std::env::var_os("FACTKEEP_TEST_VAULT") else { return };
    let store = VaultStore::open(std::path::Path::new(&vault), TestClock::new().clock()).unwrap();
    assert_eq!(get(&store, "a", At::Latest).unwrap().fact, number(1));
    assert!(write(&store, &[("b", number(1), None)]).is_err());
}

/// A program started by a hook of another repository inherits settings that point there.
#[test]
fn ignores_git_settings_meant_for_another_repository() {
    let (repo, other) = (Repo::new(), with_other_work());
    let before = other.snapshot();
    let elsewhere = other.dir.path().join(".git");
    let done = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "write_from_another_program"])
        .env("FACTKEEP_TEST_VAULT", &repo.vault)
        .env("GIT_INDEX_FILE", elsewhere.join("index"))
        .env("GIT_WORK_TREE", other.dir.path())
        .env("GIT_DIR", &elsewhere)
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stdout));
    assert_eq!(other.snapshot(), before);
    assert_eq!(get(&repo.open(), "b", At::Latest).unwrap().fact, number(1));
}

/// Started by the test above, in its own program.
#[test]
#[ignore = "only the test above runs it"]
fn write_from_another_program() {
    let Some(vault) = std::env::var_os("FACTKEEP_TEST_VAULT") else { return };
    let store = VaultStore::open(std::path::Path::new(&vault), TestClock::new().clock()).unwrap();
    write(&store, &[("b", number(1), None)]).unwrap();
}
