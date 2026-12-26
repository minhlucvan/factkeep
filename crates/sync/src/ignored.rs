//! What Git ignores. Git itself says so, because only it knows all its rules.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::Error;

/// Names of the environment that would lead Git somewhere else.
const INHERITED: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_NAMESPACE",
    "GIT_PREFIX",
    "GIT_LITERAL_PATHSPECS",
    "GIT_GLOB_PATHSPECS",
    "GIT_NOGLOB_PATHSPECS",
    "GIT_ICASE_PATHSPECS",
];

/// Asks Git about paths of one folder.
pub(crate) struct Ignored {
    root: PathBuf,
    /// Whether the folder is in a repository.
    in_git: bool,
    /// A repository of ours without a file. With it Git reads the rules of a folder that is in none.
    empty: PathBuf,
}

impl Ignored {
    pub fn new(root: &Path, state: &Path) -> Self {
        let in_git = root.ancestors().any(|above| above.join(".git").symlink_metadata().is_ok());
        Self { root: root.to_owned(), in_git, empty: state.join("git-rules") }
    }

    /// Those of these paths that Git ignores. Each comes with the path of the repository inside the folder that it is
    /// in, or an empty one. `has_rules` says that there is a `.gitignore`.
    pub fn among(&self, paths: &[(String, String)], has_rules: bool) -> Result<BTreeSet<String>, Error> {
        let mut found = BTreeSet::new();
        let mut by_repository: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (repository, path) in paths {
            // The rules of the outer one hold for a repository inside too. Git would not say so, but it is safer.
            by_repository.entry("").or_default().push(path);
            if !repository.is_empty() {
                by_repository.entry(repository).or_default().push(path);
            }
        }
        for (repository, paths) in by_repository {
            if repository.is_empty() && !self.in_git && !has_rules {
                continue;
            }
            let own = !repository.is_empty() || self.in_git;
            let cut = if repository.is_empty() { 0 } else { repository.len() + 1 };
            let below: Vec<&str> = paths.iter().map(|path| &path[cut..]).collect();
            let ignored = self.ask(&self.root.join(repository), own, &below)?;
            found.extend(paths.into_iter().filter(|path| ignored.contains(&path[cut..])).map(str::to_owned));
        }
        Ok(found)
    }

    fn ask(&self, at: &Path, own: bool, paths: &[&str]) -> Result<BTreeSet<String>, Error> {
        let mut args: Vec<&std::ffi::OsStr> = Vec::new();
        let (git, tree) = (self.empty.join(".git"), at.as_os_str());
        if !own {
            self.make_empty()?;
            args.extend(["--git-dir".as_ref(), git.as_os_str(), "--work-tree".as_ref(), tree]);
        }
        let mut command = git_at(at);
        // Settings of a repository can name programs to run. This question needs none.
        command.args(["-c", "core.fsmonitor=false"]).args(args);
        command.args(["check-ignore", "--no-index", "-z", "--stdin"]);
        command.env("GIT_OPTIONAL_LOCKS", "0");
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = command.spawn().map_err(not_there)?;
        let input = paths.iter().flat_map(|path| path.bytes().chain([0])).collect::<Vec<_>>();
        let stdin = child.stdin.take();
        // Git answers while it still reads, so both must go on at once.
        let writer = std::thread::spawn(move || stdin.map(|mut stdin| stdin.write_all(&input)));
        let output = child.wait_with_output().map_err(not_there)?;
        writer.join().ok();
        // 1 says that it ignores none of them.
        if !matches!(output.status.code(), Some(0 | 1)) {
            return Err(Error::Wrong(format!(
                "Git could not say what it ignores in `{}`, so nothing was sent: {}",
                at.display(),
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        Ok(text.split('\0').filter(|path| !path.is_empty()).map(str::to_owned).collect())
    }

    fn make_empty(&self) -> Result<(), Error> {
        if self.empty.join(".git/HEAD").is_file() {
            return Ok(());
        }
        let done = git_at(Path::new(".")).args(["init", "-q", "--template="]).arg(&self.empty).output();
        let done = done.map_err(not_there)?;
        if done.status.success() {
            return Ok(());
        }
        Err(Error::Wrong(format!("Git could not start: {}", String::from_utf8_lossy(&done.stderr).trim())))
    }
}

fn git_at(at: &Path) -> Command {
    let mut command = Command::new("git");
    command.arg("-C").arg(at).stdin(Stdio::null());
    for name in INHERITED {
        command.env_remove(name);
    }
    command
}

fn not_there(error: std::io::Error) -> Error {
    if error.kind() == ErrorKind::NotFound {
        return Error::Wrong(
            "this folder has rules for Git, and the program `git` was not found: install Git, so that files it \
             ignores stay here"
                .into(),
        );
    }
    Error::Wrong(format!("`git` could not run: {error}"))
}
