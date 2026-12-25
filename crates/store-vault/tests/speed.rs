//! Measures reading and writing on invented notes. Run it on a release build:
//! `cargo test --release -p factkeep-store-vault --test speed -- --ignored --nocapture`
#![allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]

mod common;

use std::fmt::Write as _;
use std::io::Write as _;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use common::*;

const NOTES: usize = 3_300;
const COMMITS: usize = 500;
const EDITS_PER_COMMIT: usize = 20;

fn note(index: usize, value: usize) -> String {
    let words = "An invented sentence about something that was counted. ".repeat(30);
    let source =
        index.checked_sub(1).map(|source| format!("rests_on: [\"[[note {source}]]\"]\n")).unwrap_or_default();
    format!(
        "---\ntags: [made, up]\nstatus: supported\nvalue: {value}\n{source}---\n# Note {index}\n\n{words}\n"
    )
}

/// Builds the repository in one go, because making 500 commits one by one takes longer than the test.
fn repository() -> Repo {
    let repo = Repo::new();
    let mut stream = String::new();
    for commit in 0..COMMITS {
        let date = 1_600_000_000 + commit * 3_600;
        writeln!(stream, "commit refs/heads/main\ncommitter T <t@example.com> {date} +0000\ndata 1\nx")
            .unwrap();
        let notes: Vec<_> = if commit == 0 {
            (0..NOTES).collect()
        } else {
            (0..EDITS_PER_COMMIT).map(|edit| (commit * 7919 + edit * 104_729) % NOTES).collect()
        };
        for index in notes {
            let text = note(index, commit);
            let folder = index % 40;
            writeln!(stream, "M 100644 inline folder {folder}/note {index}.md\ndata {}\n{text}", text.len())
                .unwrap();
        }
    }
    let mut import = Command::new("git")
        .arg("-C")
        .arg(repo.dir.path())
        .args(["fast-import", "--quiet"])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    import.stdin.take().unwrap().write_all(stream.as_bytes()).unwrap();
    assert!(import.wait().unwrap().success());
    repo.git(&["reset", "-q", "--hard"]);
    repo
}

fn timed<T>(what: &str, limit: Duration, run: impl FnOnce() -> T) -> T {
    let started = Instant::now();
    let result = run();
    let took = started.elapsed();
    println!("{what}: {} ms", took.as_millis());
    assert!(took < limit, "{what} took {took:?}");
    result
}

#[test]
#[ignore = "it measures time, so it needs a release build and a quiet machine"]
fn is_fast_enough() {
    let repo = repository();
    let second = Duration::from_secs(1);
    let everything = |store: &VaultStore, at, count| {
        let keys: Vec<_> = names(store, at).iter().map(|name| key(name)).collect();
        assert_eq!(keys.len(), count);
        block_on(store.get_many(&keys, at)).unwrap();
        keys
    };
    timed("open, list and read all, first time", second, || everything(&repo.open(), At::Latest, NOTES));
    let store = repo.open();
    timed("list and read all again", second, || everything(&store, At::Latest, NOTES));
    timed("list and read all at commit 250", second, || everything(&store, At::Commit(CommitId(250)), NOTES));
    let versions = timed("open and read every version", 5 * second, || {
        let store = repo.open();
        let keys = everything(&store, At::Latest, NOTES);
        block_on(store.history(&keys, At::Latest)).unwrap().iter().map(Vec::len).sum::<usize>()
    });
    println!("versions: {versions}");
    assert!(versions > NOTES + COMMITS);
    timed("commit one fact", second, || write(&store, &[("new", number(1), None)]).unwrap());
    repo.put("folder 0/note 0.md", &note(0, 9_999));
    timed("list and read all with an edit", second, || everything(&store, At::Latest, NOTES + 1));
    timed("find problems", 5 * second, || assert_eq!(store.problems().unwrap(), []));
}
