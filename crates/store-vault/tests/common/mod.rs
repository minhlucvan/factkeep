//! A throwaway repository to test in. Nothing here touches a folder that is not temporary.
#![allow(
    dead_code,
    clippy::unwrap_used,
    reason = "these are test helpers, and not every test file uses all of them"
)]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub use factkeep_conformance::{TestClock, block_on};
pub use factkeep_contract::*;
pub use factkeep_store_vault::VaultStore;

pub struct Repo {
    pub dir: tempfile::TempDir,
    pub vault: PathBuf,
    pub clock: TestClock,
}

/// What a person would notice: the last commit, what is staged, the status, and every file.
pub type Snapshot = (String, String, String, Vec<(PathBuf, Vec<u8>)>);

impl Repo {
    /// A repository whose vault is the whole repository.
    pub fn new() -> Self {
        Self::with_vault("")
    }

    /// A repository whose vault is this folder inside it.
    pub fn with_vault(folder: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let vault = dir.path().join(folder);
        std::fs::create_dir_all(&vault).unwrap();
        let repo = Self { dir, vault, clock: TestClock::new() };
        repo.git(&["init", "-q", "-b", "main"]);
        for (name, value) in [
            ("user.name", "Test"),
            ("user.email", "test@example.com"),
            ("commit.gpgsign", "false"),
            ("core.autocrlf", "false"),
            ("core.excludesFile", ""),
            ("core.hooksPath", ".git/hooks"),
            // docs/limits.md tells people on Windows to set this for long keys.
            ("core.longpaths", "true"),
        ] {
            repo.git(&["config", name, value]);
        }
        repo
    }

    pub fn open(&self) -> VaultStore {
        VaultStore::open(&self.vault, self.clock.clock()).unwrap()
    }

    pub fn git(&self, args: &[&str]) -> String {
        self.git_at("2026-01-01T00:00:00Z", args)
    }

    pub fn git_at(&self, date: &str, args: &[&str]) -> String {
        let output = Command::new("git")
            .arg("-C")
            .arg(self.dir.path())
            .args(args)
            .envs([("GIT_COMMITTER_DATE", date), ("GIT_AUTHOR_DATE", date)])
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).unwrap()
    }

    /// Writes a file in the vault.
    pub fn put(&self, name: &str, text: &str) {
        let path = self.vault.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    pub fn text(&self, name: &str) -> String {
        std::fs::read_to_string(self.vault.join(name)).unwrap()
    }

    pub fn commit_all(&self) {
        self.commit_all_at("2026-01-01T00:00:00Z");
    }

    pub fn commit_all_at(&self, date: &str) {
        self.git(&["add", "-A"]);
        self.git_at(date, &["commit", "-qm", "by hand"]);
    }

    pub fn hook(&self, name: &str, script: &str) {
        let path = self.dir.path().join(".git/hooks").join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        let head = Command::new("git")
            .arg("-C")
            .arg(self.dir.path())
            .args(["rev-parse", "-q", "--verify", "HEAD"])
            .output();
        let mut files = Vec::new();
        collect(self.dir.path(), &mut files);
        files.sort();
        (
            String::from_utf8(head.unwrap().stdout).unwrap(),
            self.git(&["ls-files", "--stage"]),
            self.git(&["status", "--porcelain=v2", "--untracked-files=all"]),
            files,
        )
    }
}

fn collect(folder: &Path, files: &mut Vec<(PathBuf, Vec<u8>)>) {
    for entry in std::fs::read_dir(folder).unwrap().map(Result::unwrap) {
        let kind = entry.file_type().unwrap();
        if kind.is_dir() && entry.file_name() != ".git" {
            collect(&entry.path(), files);
        } else if kind.is_file() {
            files.push((entry.path(), std::fs::read(entry.path()).unwrap()));
        }
    }
}

pub fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

pub fn time(text: &str) -> Timestamp {
    text.parse().unwrap()
}

pub fn number(value: i64) -> Fact {
    Fact::new(value, Kind::Observed, Status::Supported)
}

pub fn get(store: &VaultStore, name: &str, at: At) -> Option<Record> {
    try_get(store, name, at).unwrap()
}

pub fn try_get(store: &VaultStore, name: &str, at: At) -> Result<Option<Record>, StoreError> {
    block_on(store.get_many(&[key(name)], at)).map(|mut found| found.remove(0))
}

pub fn versions(store: &VaultStore, name: &str) -> Vec<(u64, u64)> {
    let found = block_on(store.history(&[key(name)], At::Latest)).unwrap().remove(0);
    found.iter().map(|record| (record.version.0, record.commit.0)).collect()
}

pub fn names(store: &VaultStore, at: At) -> Vec<String> {
    let page = Page { after: None, limit: usize::MAX };
    block_on(store.scan(None, page, at)).unwrap().into_iter().map(String::from).collect()
}

/// Writes facts, each with the version its author saw.
pub fn write(store: &VaultStore, facts: &[(&str, Fact, Option<u64>)]) -> Result<Committed, StoreError> {
    let writes = facts.iter().map(|(name, fact, _)| Write { key: key(name), fact: fact.clone() }).collect();
    let expected =
        facts.iter().map(|(name, _, seen)| Expected { key: key(name), version: seen.map(Version) }).collect();
    block_on(store.commit(writes, expected, Author::default()))
}
