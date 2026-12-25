//! Talks to the `git` program. Nothing else in this crate starts a program.

use std::collections::{BTreeMap, HashMap};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use factkeep_contract::{Author, StoreError, Timestamp};

/// Set for the hooks of our own commits, so that a hook can read the store while we hold its lock.
pub const COMMITTING: &str = "FACTKEEP_COMMITTING";

/// How a commit message names its author, in the order of [`Author::names`].
pub const TRAILERS: [&str; 4] = ["Factkeep-Agent", "Factkeep-Model", "Factkeep-Session", "Factkeep-Person"];

/// Stands between the parts of a commit in the log. No name of an author can hold it.
const BETWEEN: char = '\u{1f}';

/// Settings a caller may have inherited, for example from a hook, that would point Git somewhere else.
const INHERITED: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_NAMESPACE",
    "GIT_PREFIX",
    "GIT_GRAFT_FILE",
    "GIT_SHALLOW_FILE",
    "GIT_LITERAL_PATHSPECS",
    "GIT_GLOB_PATHSPECS",
    "GIT_NOGLOB_PATHSPECS",
    "GIT_ICASE_PATHSPECS",
    "GIT_AUTHOR_DATE",
    "GIT_COMMITTER_DATE",
    "GIT_EXTERNAL_DIFF",
];

/// One vault folder inside one repository.
pub struct Git {
    root: PathBuf,
    /// The vault's folder from the top of the repository: empty, or ending in `/`.
    pub prefix: String,
    /// The Git folder of this working copy.
    pub dir: PathBuf,
}

/// One commit that touches the vault.
pub struct RawCommit {
    pub recorded_at: Timestamp,
    pub by: Author,
    /// Each changed note, and the object that now holds it. `None` means that it is gone.
    pub changes: Vec<(String, Option<String>)>,
}

/// How the files on disk differ from the last commit.
#[derive(Default)]
pub struct Status {
    pub head: Option<String>,
    pub on_branch: bool,
    /// Each changed note, and whether it has an unsolved merge conflict.
    pub changed: BTreeMap<String, bool>,
}

pub fn failed(message: impl Into<String>) -> StoreError {
    StoreError::Backend(message.into())
}

/// Whether a path is one that may hold a note. Editors keep their own files in hidden folders.
pub fn may_be_note(path: &str) -> bool {
    path.ends_with(".md") && !path.split('/').any(|part| part.starts_with('.'))
}

impl Git {
    pub fn open(root: &Path) -> Result<Self, StoreError> {
        let shown = root.display();
        let mut git = Self { root: root.to_owned(), prefix: String::new(), dir: PathBuf::new() };
        let asked = git.read(
            &["rev-parse", "--is-bare-repository", "--is-inside-work-tree", "--is-shallow-repository"],
            None,
        )?;
        if !asked.status.success() {
            let reason = stderr(&asked);
            return Err(failed(if reason.contains("not a git repository") {
                format!(
                    "{shown} is not in a Git repository: run `git init` in it, or in a folder above it, first"
                )
            } else {
                format!("Git cannot use {shown}: {reason}")
            }));
        }
        let answers = String::from_utf8_lossy(&asked.stdout).into_owned();
        let mut answers = answers.lines();
        if answers.next() == Some("true") || answers.next() != Some("true") {
            return Err(failed(format!(
                "{shown} has no files checked out: run `git clone {shown}` and open the copy"
            )));
        }
        if answers.next() == Some("true") {
            return Err(failed(format!(
                "{shown} holds only part of its history, so versions cannot be counted: \
                 run `git fetch --unshallow`"
            )));
        }
        git.dir = PathBuf::from(git.answer(&["rev-parse", "--absolute-git-dir"])?);
        git.prefix = git.answer(&["rev-parse", "--show-prefix"])?;
        Ok(git)
    }

    fn command(&self) -> Command {
        let mut command = Command::new("git");
        command.arg("-C").arg(&self.root).env("GIT_TERMINAL_PROMPT", "0").stdin(Stdio::null());
        for name in INHERITED {
            command.env_remove(name);
        }
        command
    }

    /// Runs a command whose output does not depend on the person's language, pager or settings.
    pub fn read(&self, args: &[&str], input: Option<&[u8]>) -> Result<Output, StoreError> {
        let mut command = self.command();
        command
            .args(["--no-pager", "--literal-pathspecs", "-c", "core.quotepath=false"])
            .args(["-c", "log.showSignature=false", "-c", "log.follow=false", "-c", "log.showRoot=true"])
            .args(["-c", "status.renames=false"])
            .args(["-c", "trailer.separators=:"])
            .args(args)
            .env("LC_ALL", "C")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            // Reading never opens a connection, not even in a copy that fetches old content when asked.
            .env("GIT_NO_LAZY_FETCH", "1");
        run(command, input)
    }

    /// Like `read`, but a failure is an error.
    pub fn output(&self, args: &[&str], input: Option<&[u8]>) -> Result<Vec<u8>, StoreError> {
        let output = self.read(args, input)?;
        if output.status.success() {
            Ok(output.stdout)
        } else {
            Err(failed(format!("`git {}` failed: {}", args.first().unwrap_or(&""), stderr(&output))))
        }
    }

    fn answer(&self, args: &[&str]) -> Result<String, StoreError> {
        let mut text = String::from_utf8(self.output(args, None)?).map_err(|_| {
            failed(format!("the path of {} is not UTF-8: rename the folder", self.root.display()))
        })?;
        if text.ends_with('\n') {
            text.pop();
        }
        Ok(text)
    }

    /// The last commit, or `None` if there is none yet.
    pub fn head(&self) -> Result<Option<String>, StoreError> {
        let output = self.read(&["rev-parse", "--verify", "--quiet", "HEAD^{commit}"], None)?;
        Ok(output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned()))
    }

    /// The commits on the main line of `head` that touch the vault, oldest first.
    pub fn log(&self, head: &str) -> Result<Vec<RawCommit>, StoreError> {
        // A trailer that stands twice gives both, so only the first counts. The Git name comes last, because it
        // may hold anything.
        let trailers = TRAILERS.map(|name| format!("%x1f%(trailers:key={name},valueonly,separator=%x1e)"));
        let format = format!("--format=%ct{}%x1f%an", trailers.concat());
        let output = self.output(
            &[
                "log",
                "--first-parent",
                "-m",
                "--raw",
                "-z",
                "--no-abbrev",
                "--no-renames",
                "--no-relative",
                "--no-color",
                "--no-ext-diff",
                "-O/dev/null",
                "--encoding=UTF-8",
                &format,
                "--end-of-options",
                head,
                "--",
                ".",
            ],
            None,
        )?;
        let strange = || failed("`git log` gave an answer the store does not understand: update Git");
        let mut commits: Vec<RawCommit> = Vec::new();
        let mut parts = output.split(|byte| *byte == 0);
        while let Some(part) = parts.next() {
            // Only a name can hold bytes that are not text, and it must not make the history unreadable.
            let part = String::from_utf8_lossy(part);
            let part = part.trim_start_matches('\n');
            if part.is_empty() {
                continue;
            }
            let Some(change) = part.strip_prefix(':') else {
                let mut parts = part.splitn(TRAILERS.len() + 2, BETWEEN);
                let date = parts.next().unwrap_or_default();
                let millis = date.parse::<i64>().ok().and_then(|seconds| seconds.checked_mul(1000));
                let recorded_at = millis
                    .and_then(|millis| Timestamp::from_millis(millis).ok())
                    .ok_or_else(|| failed(format!("a commit has a date the store cannot use: `{date}`")))?;
                commits.push(RawCommit { recorded_at, by: author(parts), changes: Vec::new() });
                continue;
            };
            let path = parts.next().ok_or_else(strange)?;
            let fields: Vec<_> = change.split(' ').collect();
            let [_, mode, _, object, _] = fields[..] else { return Err(strange()) };
            if let Some(path) = self.note(path) {
                let object = mode.starts_with("100").then(|| object.to_owned());
                commits.last_mut().ok_or_else(strange)?.changes.push((path, object));
            }
        }
        commits.reverse();
        Ok(commits)
    }

    /// A path from the top of the repository, as one from the vault, if it may be a note.
    fn note(&self, path: &[u8]) -> Option<String> {
        let path = std::str::from_utf8(path).ok()?.strip_prefix(&self.prefix)?;
        may_be_note(path).then(|| path.to_owned())
    }

    /// Reads many objects with one program.
    pub fn objects(&self, names: &[String]) -> Result<HashMap<String, Vec<u8>>, StoreError> {
        let mut found = HashMap::with_capacity(names.len());
        if names.is_empty() {
            return Ok(found);
        }
        let mut input = names.join("\n");
        input.push('\n');
        let output = self.output(&["cat-file", "--batch", "--buffer"], Some(input.as_bytes()))?;
        let strange = || {
            failed(
                "an old version of a note is not in this copy of the repository: clone it again without `--filter`, or run `git fsck` if you did not use that",
            )
        };
        let mut rest = &output[..];
        for name in names {
            let end = rest.iter().position(|byte| *byte == b'\n').ok_or_else(strange)?;
            let header = std::str::from_utf8(&rest[..end]).map_err(|_| strange())?;
            let size: usize =
                header.rsplit(' ').next().and_then(|size| size.parse().ok()).ok_or_else(strange)?;
            let content = rest.get(end + 1..end + 1 + size).ok_or_else(strange)?;
            found.insert(name.clone(), content.to_vec());
            rest = rest.get(end + 2 + size..).ok_or_else(strange)?;
        }
        Ok(found)
    }

    /// The last commit and every note on disk that differs from it, both from one look.
    pub fn status(&self) -> Result<Status, StoreError> {
        let output = self.output(
            &[
                "status",
                "--porcelain=v2",
                "--branch",
                "-z",
                "--untracked-files=all",
                "--ignore-submodules=all",
                "--no-renames",
                "--",
                ".",
            ],
            None,
        )?;
        let mut status = Status { on_branch: true, ..Status::default() };
        let mut parts = output.split(|byte| *byte == 0);
        while let Some(part) = parts.next() {
            // A path may hold any byte, so only the fields before it are text.
            let field = |count: usize| part.splitn(count + 1, |byte| *byte == b' ').nth(count);
            let (path, conflict) = match part.first() {
                Some(b'#') => {
                    let line = String::from_utf8_lossy(part);
                    if let Some(head) = line.strip_prefix("# branch.oid ") {
                        status.head = (head != "(initial)").then(|| head.to_owned());
                    } else if line == "# branch.head (detached)" {
                        status.on_branch = false;
                    }
                    continue;
                }
                Some(b'1') => (field(8), false),
                Some(b'2') => {
                    parts.next();
                    (field(9), false)
                }
                Some(b'u') => (field(10), true),
                Some(b'?') => (field(1), false),
                _ => continue,
            };
            if let Some(path) = path.and_then(|path| self.note(path)) {
                status.changed.insert(path, conflict);
            }
        }
        Ok(status)
    }

    /// The names Git would give these files, with or without the filters it is set to use.
    pub fn hashes(&self, paths: &[&str], filters: bool) -> Result<Vec<String>, StoreError> {
        // This command reads one path per line, from the top of the repository.
        let quoted = |path: &&str| {
            let path = format!("{}{path}", self.prefix).replace('\\', "\\\\").replace('"', "\\\"");
            format!("\"{}\"\n", path.replace('\n', "\\n"))
        };
        let input: String = paths.iter().map(quoted).collect();
        let mut args = vec!["hash-object", "--stdin-paths"];
        if !filters {
            args.push("--no-filters");
        }
        let output = self.output(&args, Some(input.as_bytes()))?;
        Ok(String::from_utf8_lossy(&output).lines().map(str::to_owned).collect())
    }

    /// The name Git would give this content.
    pub fn hash(&self, content: &[u8]) -> Result<String, StoreError> {
        let output = self.output(&["hash-object", "--no-filters", "--stdin"], Some(content))?;
        Ok(String::from_utf8_lossy(&output).trim().to_owned())
    }

    /// Tells Git that these files will be added, without staging what is in them.
    pub fn intend_to_add(&self, paths: &[&str]) -> Result<Output, StoreError> {
        let mut args = vec!["add", "--intent-to-add", "--"];
        args.extend(paths);
        self.read(&args, None)
    }

    /// Undoes `intend_to_add`. It never touches the files.
    pub fn forget(&self, paths: &[&str]) -> Result<Output, StoreError> {
        let input: String = paths.iter().map(|path| format!("{path}\0")).collect();
        self.read(&["update-index", "--force-remove", "-z", "--stdin"], Some(input.as_bytes()))
    }

    /// Commits only these files, as the person would: with their hooks, signing and language.
    pub fn commit(&self, paths: &[&str], message: &str, date: &str) -> Result<Output, StoreError> {
        let input: String =
            paths.iter().map(|path| format!(":(top,literal){}{path}\0", self.prefix)).collect();
        let mut command = self.command();
        command
            .args(["commit", "--quiet", "--only", "-m", message])
            .args(["--pathspec-from-file=-", "--pathspec-file-nul"])
            .env("GIT_AUTHOR_DATE", date)
            .env("GIT_COMMITTER_DATE", date)
            .env(COMMITTING, &self.dir);
        run(command, Some(input.as_bytes()))
    }

    /// The encoding that Git is set to give commit messages, if it is not UTF-8. Setting another for our own
    /// commits would reach the person's hooks.
    pub fn other_encoding(&self) -> Result<Option<String>, StoreError> {
        let output = self.read(&["config", "--get", "i18n.commitEncoding"], None)?;
        let name = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        let usual = name.is_empty() || ["utf-8", "utf8"].contains(&name.to_lowercase().as_str());
        Ok((!usual).then_some(name))
    }

    /// What the repository is in the middle of, if anything.
    pub fn unfinished(&self) -> Option<&'static str> {
        let markers = [
            ("MERGE_HEAD", "merge"),
            ("rebase-merge", "rebase"),
            ("rebase-apply", "rebase"),
            ("CHERRY_PICK_HEAD", "cherry-pick"),
            ("REVERT_HEAD", "revert"),
        ];
        markers.into_iter().find(|(file, _)| self.dir.join(file).exists()).map(|(_, name)| name)
    }
}

/// The author of a commit from its trailers, or else from its Git name. People can write anything in either.
fn author<'a>(parts: impl Iterator<Item = &'a str>) -> Author {
    let first = |part: &str| part.split('\u{1e}').next().unwrap_or_default().trim().to_owned();
    let mut names = parts.map(first).map(|name| Some(name).filter(|name| Author::fits(name)));
    let mut next = || names.next().flatten();
    let said = Author { agent: next(), model: next(), session: next(), person: next() };
    if said.is_empty() { Author { person: next(), ..said } } else { said }
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).trim().to_owned()
}

fn run(mut command: Command, input: Option<&[u8]>) -> Result<Output, StoreError> {
    let broken = |error: std::io::Error| {
        failed(if error.kind() == std::io::ErrorKind::NotFound {
            "the program `git` was not found: install Git and make sure it is on your PATH".to_owned()
        } else {
            format!("`git` could not run: {error}")
        })
    };
    if input.is_some() {
        command.stdin(Stdio::piped());
    }
    let mut child = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(broken)?;
    let stdin = child.stdin.take();
    std::thread::scope(|scope| {
        if let (Some(mut stdin), Some(input)) = (stdin, input) {
            // Git may stop reading early. Its exit code and its message say why.
            scope.spawn(move || stdin.write_all(input).ok());
        }
        child.wait_with_output().map_err(broken)
    })
}
