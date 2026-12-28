//! Talks to the `git` program. Nothing else in this crate starts a program.

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use factkeep_contract::{Author, StoreError, Timestamp};

/// Set for the hooks of our own commits, so that a hook can read the store while we hold its lock.
pub const COMMITTING: &str = "FACTKEEP_COMMITTING";

/// How a commit message names its author, in the order of [`Author::names`].
pub const TRAILERS: [&str; 4] = ["Factkeep-Agent", "Factkeep-Model", "Factkeep-Session", "Factkeep-Person"];

/// The line for each fact that moved, with the old key and the new one.
pub const MOVED: &str = "Factkeep-Moved";

/// The line for each fact that says how it was made, with its key.
pub const MADE: &str = "Factkeep-Made";

/// So many paths fit into one command on every system.
const PART: usize = 500;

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
    /// What its lines say about moves, and about how facts were made. People can write anything there.
    pub moved: Vec<String>,
    pub made: Vec<String>,
    pub changes: Vec<RawChange>,
}

/// One changed note, and the objects that held it before and hold it now. `None` means that it was not there.
pub struct RawChange {
    pub path: String,
    pub before: Option<String>,
    pub now: Option<String>,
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
        run(self.plain(args), input)
    }

    /// The same for a command that changes something. Git holds the lock of the store, as in [`Git::add`].
    fn change(&self, lock: &File, args: &[&str]) -> Result<Output, StoreError> {
        let mut command = self.plain(args);
        command.stdin(held(lock)?);
        run(command, None)
    }

    fn plain(&self, args: &[&str]) -> Command {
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
        command
    }

    /// Like `read`, but a failure is an error.
    pub fn output(&self, args: &[&str], input: Option<&[u8]>) -> Result<Vec<u8>, StoreError> {
        succeeded(args, self.read(args, input)?)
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

    /// Whether `head` has this earlier commit on its main line, so that the commits after it are all that is new.
    ///
    /// It is not enough that `head` holds it: a merge can hold it as its other side, with another main line before.
    pub fn continues(&self, earlier: &str, head: &str) -> Result<bool, StoreError> {
        let range = format!("{earlier}..{head}");
        let output =
            self.read(&["rev-list", "--first-parent", "--parents", "--end-of-options", &range], None)?;
        let lines = String::from_utf8_lossy(&output.stdout).into_owned();
        // If the earlier commit is gone, Git fails, and that is no.
        let first = lines.lines().last().filter(|_| output.status.success());
        Ok(first.and_then(|line| line.split(' ').nth(1)) == Some(earlier))
    }

    /// The commits on this main line that touch the vault, oldest first. `line` is a commit, or `earlier..later`.
    pub fn log(&self, line: &str) -> Result<Vec<RawCommit>, StoreError> {
        // A trailer that stands twice gives both, so only the first counts. The Git name comes last, because it
        // may hold anything.
        let trailer = |name: &str| format!("%x1f%(trailers:key={name},valueonly,separator=%x1e)");
        let trailers = [MOVED, MADE].into_iter().chain(TRAILERS).map(trailer).collect::<String>();
        let format = format!("--format=%ct{trailers}%x1f%an");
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
                line,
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
                let mut parts = part.splitn(TRAILERS.len() + 4, BETWEEN);
                let date = parts.next().unwrap_or_default();
                let millis = date.parse::<i64>().ok().and_then(|seconds| seconds.checked_mul(1000));
                let recorded_at = millis
                    .and_then(|millis| Timestamp::from_millis(millis).ok())
                    .ok_or_else(|| failed(format!("a commit has a date the store cannot use: `{date}`")))?;
                let mut lines = || {
                    let all = parts.next().unwrap_or_default().split('\u{1e}').map(str::trim);
                    all.filter(|line| !line.is_empty()).map(str::to_owned).collect()
                };
                let (moved, made) = (lines(), lines());
                commits.push(RawCommit { recorded_at, by: author(parts), moved, made, changes: Vec::new() });
                continue;
            };
            let path = parts.next().ok_or_else(strange)?;
            let fields: Vec<_> = change.split(' ').collect();
            let [mode_before, mode, before, now, _] = fields[..] else { return Err(strange()) };
            if let Some(path) = self.note(path) {
                // A link or another repository is no note.
                let held = |mode: &str, object: &str| mode.starts_with("100").then(|| object.to_owned());
                let (before, now) = (held(mode_before, before), held(mode, now));
                commits.last_mut().ok_or_else(strange)?.changes.push(RawChange { path, before, now });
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

    /// Writes a file that a command reads, because one with many keys does not fit into an argument.
    fn list(&self, name: &str, content: &str) -> Result<PathBuf, StoreError> {
        let list = self.dir.join(name);
        std::fs::write(&list, content)
            .map_err(|error| failed(format!("{} cannot be written: {error}", list.display())))?;
        Ok(list)
    }

    /// A list of these paths for Git.
    fn listed(&self, paths: &[&str]) -> Result<OsString, StoreError> {
        let listed: String =
            paths.iter().map(|path| format!(":(top,literal){}{path}\0", self.prefix)).collect();
        let mut from = OsString::from("--pathspec-from-file=");
        from.push(self.list("factkeep-paths", &listed)?);
        Ok(from)
    }

    /// Puts these files, as they are on disk, into this index. One that is no longer on disk is taken out.
    ///
    /// Git holds the lock of the store too, as its standard input. If this program is killed, Git goes on alone, and
    /// nobody may touch the files before it has ended.
    pub fn add(&self, lock: &File, index: &Path, paths: &[&str]) -> Result<Output, StoreError> {
        let mut command = self.command();
        command.stdin(held(lock)?);
        command.args(["add", "--all"]).arg(self.listed(paths)?).arg("--pathspec-file-nul");
        command.env("GIT_INDEX_FILE", index);
        run(command, None)
    }

    /// Commits only these files, as the person would: with their hooks, signing and language.
    /// Git holds the lock of the store, as in [`Git::add`].
    pub fn commit(
        &self,
        lock: &File,
        index: &Path,
        paths: &[&str],
        message: &str,
        date: &str,
    ) -> Result<Output, StoreError> {
        let message = self.list("factkeep-message", message)?;
        let mut command = self.command();
        command
            .args(["commit", "--quiet", "--only", "--file"])
            .arg(message)
            .arg(self.listed(paths)?)
            .arg("--pathspec-file-nul")
            .stdin(held(lock)?)
            .env("GIT_AUTHOR_DATE", date)
            .env("GIT_COMMITTER_DATE", date)
            .env("GIT_INDEX_FILE", index)
            .env(COMMITTING, &self.dir);
        run(command, None)
    }

    /// What the index holds of these files, by its name in Git.
    pub fn staged(&self, paths: &[&str]) -> Result<HashMap<String, String>, StoreError> {
        let entry = |line: &str| {
            let (about, path) = line.split_once('\t')?;
            Some((path.to_owned(), about.split(' ').nth(1)?.to_owned()))
        };
        let mut staged = HashMap::new();
        for paths in paths.chunks(PART) {
            let output = self.output(&[&["ls-files", "--stage", "-z", "--"], paths].concat(), None)?;
            staged.extend(String::from_utf8_lossy(&output).split('\0').filter_map(entry));
        }
        Ok(staged)
    }

    /// Lets the index hold these files as the last commit has them. The files on disk stay. Says what Git said if someone
    /// else holds the index.
    pub fn unstage(&self, lock: &File, paths: &[&str]) -> Result<Option<String>, StoreError> {
        for paths in paths.chunks(PART) {
            let args = [&["reset", "--quiet", "--"], paths].concat();
            let output = self.change(lock, &args)?;
            let reason = stderr(&output);
            // Where one may only read, Git names this file too, and says "Permission denied".
            let is_held = reason.contains("index.lock") && reason.contains("File exists");
            if !output.status.success() && is_held {
                return Ok(Some(reason));
            }
            succeeded(&args, output)?;
        }
        Ok(None)
    }

    /// Writes files on disk as the index has them, without running a hook.
    pub fn put_back(&self, lock: &File, paths: &[&str]) -> Result<(), StoreError> {
        for paths in paths.chunks(PART) {
            let args = [&["checkout-index", "--force", "--quiet", "--"], paths].concat();
            succeeded(&args, self.change(lock, &args)?)?;
        }
        Ok(())
    }

    /// The name of the commit with this number, counted as [`Git::log`] does.
    pub fn name(&self, number: u64) -> Result<Option<String>, StoreError> {
        let args = ["rev-list", "--first-parent", "--reverse", "--end-of-options", "HEAD", "--", "."];
        let names = String::from_utf8_lossy(&self.output(&args, None)?).into_owned();
        let index = usize::try_from(number).ok().and_then(|number| number.checked_sub(1));
        Ok(index.and_then(|index| names.lines().nth(index)).map(str::to_owned))
    }

    /// The name of the branch that is checked out.
    pub fn branch(&self) -> Result<Option<String>, StoreError> {
        let output = self.read(&["symbolic-ref", "--quiet", "--short", "HEAD"], None)?;
        Ok(output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned()))
    }

    /// Where this branch goes: as it is set, or else the only remote, or `origin`.
    pub fn remote(&self, branch: &str) -> Result<Option<String>, StoreError> {
        let set = self.read(&["config", "--get", &format!("branch.{branch}.remote")], None)?;
        let set = String::from_utf8_lossy(&set.stdout).trim().to_owned();
        if !set.is_empty() && set != "." {
            return Ok(Some(set));
        }
        let all = String::from_utf8_lossy(&self.output(&["remote"], None)?).into_owned();
        let all: Vec<&str> = all.lines().collect();
        let one =
            if let [one] = all[..] { Some(one) } else { all.into_iter().find(|name| *name == "origin") };
        Ok(one.map(str::to_owned))
    }

    /// Sends this commit, and what is below it, to this one branch. It never forces, and sends no tag and no other
    /// branch, whatever the settings say. Git asks for no password here, so the login must be one that Git keeps.
    pub fn push(&self, remote: &str, commit: &str, branch: &str) -> Result<Output, StoreError> {
        let mut command = self.command();
        command
            .args(["push", "--porcelain", "--no-follow-tags", "--recurse-submodules=no", "--", remote])
            .arg(format!("{commit}:refs/heads/{branch}"))
            .env("LC_ALL", "C");
        run(command, None)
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

fn held(lock: &File) -> Result<Stdio, StoreError> {
    let copy = lock.try_clone();
    copy.map(Stdio::from).map_err(|error| failed(format!("the lock of the store cannot be shared: {error}")))
}

fn succeeded(args: &[&str], output: Output) -> Result<Vec<u8>, StoreError> {
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(failed(format!("`git {}` failed: {}", args.first().unwrap_or(&""), stderr(&output))))
    }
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
