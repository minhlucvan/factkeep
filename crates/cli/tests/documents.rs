//! Runs the commands in the documents for users, so that a document cannot go out of date unnoticed.
//!
//! Each document gets an empty folder and is followed from top to bottom, as a reader would:
//!
//! - A `sh` block is run. It must end with 0, or with the code in a comment above it: `<!-- ends with 1 -->`.
//! - Below `<!-- keeps running -->` stands one command that starts a server. It runs on until the document ends or
//!   says `<!-- stops the server -->`. It gets a free port in place of 4600, as do the blocks around it.
//! - Below `<!-- is refused -->`, a server must refuse the last request.
//! - What a block exports is there in the next one, as in one terminal.
//! - A `text` block after it must be what it printed. `...` stands for anything within a line, and the recorded
//!   date is not compared. Nor are the ten signs of an id that come from it.
//! - A `json` block after it must mean the same as what it printed. Its layout is free.
//! - Every command and flag of `factkeep` named in the text must exist.
//!
//! What it does not prove: that the sentences around the commands are true.
#![cfg(unix)]
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::Duration;

use serde_json::{Value, json};
use tempfile::TempDir;

const LINUX: &str = r#"sudo install "$(command -v factkeep)" /usr/local/bin/factkeep
sudo useradd --system --home-dir /var/lib/factkeep --create-home --shell /usr/sbin/nologin factkeep
sudo -u factkeep factkeep server init /var/lib/factkeep/team
sudo -u factkeep factkeep server workspace add acme --dir /var/lib/factkeep/team
sudo -u factkeep factkeep server key add --workspace acme --name people/ana --role manage --dir /var/lib/factkeep/team
sudo cp deploy/factkeep.service /etc/systemd/system/
sudo systemctl enable --now factkeep
systemctl status factkeep
"#;
const LAUNCHD: &str = r#"mkdir -p ~/factkeep ~/Library/LaunchAgents
factkeep server init ~/factkeep/team
factkeep server workspace add acme --dir ~/factkeep/team
factkeep server key add --workspace acme --name people/ana --role manage --dir ~/factkeep/team
cp deploy/factkeep.plist ~/Library/LaunchAgents/
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/factkeep.plist
"#;
const CONTAINER: &str = r#"docker build -f deploy/Containerfile -t factkeep .
docker volume create factkeep
docker run --rm -v factkeep:/data factkeep server init /data/team
docker run --rm -v factkeep:/data factkeep server workspace add acme --dir /data/team
docker run --rm -v factkeep:/data factkeep server key add --workspace acme --name people/ana --role manage --dir /data/team
docker run -d --name factkeep --restart unless-stopped --stop-timeout 75 -v factkeep:/data -p 127.0.0.1:4600:4600 factkeep
"#;

/// Blocks that a test cannot run, and why. Keep this short: nothing checks them.
const NOT_RUN: &[(&str, &str)] = &[
    (
        r#"cd hosting
claude -p "Read TASK.md and do the task." --permission-mode acceptEdits --allowedTools "Bash(factkeep *)"
cd ..
"#,
        "it needs Claude Code and an account.",
    ),
    (
        r#"claude mcp add --transport http factkeep http://127.0.0.1:4600/mcp --header 'Authorization: Bearer ${FACTKEEP_KEY}'
"#,
        "it needs Claude Code and an account.",
    ),
    (
        r#"FACTKEEP_KEY=$WRITER_KEY claude -p "Look into your factkeep inbox, claim one task, do it and push the result." --allowedTools "mcp__factkeep"
"#,
        "it needs Claude Code and an account.",
    ),
    ("cargo install --path crates/cli --locked\n", "it builds the program that this test already has"),
    (
        "cargo build --release --locked --package factkeep\n",
        "it builds the desktop app, which needs the Tauri packages on a Mac",
    ),
    (
        "desktop/pack.sh target/release/factkeep\n",
        "it packs the desktop app, which needs the Tauri packages on a Mac",
    ),
    ("pnpm install\n", "it downloads tools for work on this repository"),
    ("cargo xtask verify\n", "it runs this test"),
    ("factkeep review --by Mai\n", "it needs a terminal and goes on until it is stopped: see review.rs"),
    (
        "claude plugin marketplace add ../factkeep --scope local\n\
         claude plugin install factkeep@factkeep --scope local\n",
        "it needs Claude Code",
    ),
    (LINUX, "it needs root on Linux with systemd"),
    (LAUNCHD, "it starts a service that stays. The line in the file was run by hand"),
    (CONTAINER, "it needs Docker, which downloads what it builds on"),
    (
        "./loop.sh claude -p \"Read TASK.md and do the task.\" --permission-mode acceptEdits --allowedTools \"Bash(factkeep *)\"\n",
        "it needs Claude Code and goes on until it is stopped",
    ),
    (
        "factkeep login https://facts.example.com < key.txt\n",
        "it needs a server at that name. The tests of the server log in",
    ),
    (
        "factkeep init --skills --dry-run\n",
        "it takes the server of a login, or names what this page made. The tests of the server run it",
    ),
    (
        "order=$(FACTKEEP_AGENT=agents/helper factkeep start next) && FACTKEEP_AGENT=agents/helper claude -p \"$order\" --permission-mode acceptEdits --allowedTools \"Bash(factkeep *)\"\n",
        "it needs Claude Code and an account.",
    ),
    (
        "factkeep login https://facts.example.com --as agents/researcher\n",
        "it needs a server at that name. agent-team.md runs it without the address",
    ),
    (
        "factkeep get https://facts.example.com/pages/reports/may\n",
        "it needs a server at that name. agent-team.md runs it with the address of its own server",
    ),
    (
        "sudo cp deploy/Caddyfile /etc/caddy/Caddyfile\nsudo systemctl reload caddy\ncurl https://facts.example.com/healthz\n",
        "it needs Caddy and a name on the internet",
    ),
    (
        "factkeep artifact put plugins/dsh dsh\nfactkeep approve plugins/dsh --saw 1\nfactkeep runner allow plugins/dsh --saw 1\n",
        "a server with a person and an agent belongs to it, as in the shop plugin. boxed.rs does the same",
    ),
    (
        "mkdir -p ~/agents/dsh\ncp dsh/package.json dsh/package-lock.json ~/agents/dsh\nnpm ci --prefix ~/agents/dsh\n",
        "it downloads the harness",
    ),
    ("factkeep login --as agents/analyst\n", "it needs the server above. boxed.rs logs an agent in"),
    (
        "factkeep runner check\nfactkeep runner\n",
        "it needs a Mac with the harness. boxed.rs runs both with a stand-in for it",
    ),
];

/// Documents for the people who make Factkeep, not for its users.
/// Internal developer tooling, not commands of the factkeep program: its flags (--machine, --task, --here, ...)
/// belong to `scripts/remote/remote.py`, and its nested blocks are not a user getting started with factkeep.
const NOT_FOR_USERS: &[&str] = &["releasing.md", "remote-dev.md"];

#[derive(Debug, PartialEq)]
struct Block {
    line: usize,
    language: String,
    text: String,
    /// What the comment above it says.
    run: Run,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Run {
    ends_with: i32,
    keeps_running: bool,
    stops_the_server: bool,
}

/// The port that a server takes if nobody names another.
const PORT: &str = "4600";

/// A server that a document started.
struct Server(Child);

impl Server {
    /// Runs one command until it listens.
    fn start(line: &str, folder: &Path, home: &Path, port: &str) -> Result<Self, String> {
        let log = home.join("server.log");
        let output = fs::File::create(&log).unwrap();
        let line = format!("exec {} --listen 127.0.0.1:{port}", line.trim_end());
        let mut shell = shell(&line, folder, home);
        let mut server = Self(shell.stdout(Stdio::null()).stderr(output).spawn().unwrap());
        for _ in 0..500 {
            let said = fs::read_to_string(&log).unwrap();
            if said.contains("listening on") {
                return Ok(server);
            }
            if server.0.try_wait().unwrap().is_some() {
                return Err(said);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Err("it did not listen after ten seconds".into())
    }

    /// Stops it as a system would, and says how it ended.
    fn stop(mut self) -> Option<i32> {
        Command::new("kill").arg(self.0.id().to_string()).status().unwrap();
        self.0.wait().unwrap().code()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // After `stop` there is nothing left to end.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A port that nothing uses at the moment, so that two runs of these tests do not meet.
fn free_port() -> String {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port().to_string()
}

fn blocks(document: &str) -> Result<Vec<Block>, String> {
    let mut blocks = Vec::new();
    let mut run = Run::default();
    let mut lines = document.lines().enumerate();
    while let Some((index, line)) = lines.next() {
        if let Some(code) = line.strip_prefix("<!-- ends with ").and_then(|rest| rest.strip_suffix(" -->")) {
            run.ends_with =
                code.parse().map_err(|_| format!("line {}: `{code}` is not a code", index + 1))?;
        } else if line == "<!-- is refused -->" {
            // What curl says to an answer that refuses, as it is set up here.
            run.ends_with = 22;
        } else if line == "<!-- keeps running -->" {
            run.keeps_running = true;
        } else if line == "<!-- stops the server -->" {
            run.stops_the_server = true;
        } else if let Some(language) = line.strip_prefix("```") {
            let mut text = String::new();
            loop {
                match lines.next() {
                    Some((_, "```")) => break,
                    Some((_, line)) => text = text + line + "\n",
                    None => return Err(format!("line {}: this block never ends", index + 1)),
                }
            }
            let language = language.to_owned();
            blocks.push(Block { line: index + 1, language, text, run: std::mem::take(&mut run) });
        } else if line.trim_start().starts_with("```") {
            return Err(format!("line {}: start the block at the edge, or it is not checked", index + 1));
        } else if !line.is_empty() && run != Run::default() {
            return Err(format!("line {}: put the comment right above its block", index + 1));
        }
    }
    Ok(blocks)
}

/// The document without its blocks.
fn prose(document: &str) -> String {
    document.split("\n```").step_by(2).collect::<Vec<_>>().join("\n")
}

fn factkeep() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_factkeep"))
}

/// Where a reader works: a folder, and a home with nothing in it.
struct Place {
    _whole: TempDir,
    home: PathBuf,
    work: PathBuf,
    /// The name of the agent that reads, if it has one.
    agent: Option<&'static str>,
}

impl Place {
    fn new() -> Self {
        let whole = tempfile::tempdir().unwrap();
        let (home, work) = (whole.path().join("home"), whole.path().join("work"));
        fs::create_dir(&home).unwrap();
        fs::create_dir(&work).unwrap();
        // In a terminal, curl shows no progress. An answer that refuses must fail, as other commands do.
        fs::write(home.join(".curlrc"), "silent\nfail-with-body\n").unwrap();
        Self { _whole: whole, home, work, agent: None }
    }

    /// Runs lines that must work, and returns what they printed.
    fn run(&self, lines: &str) -> String {
        let output = run(lines, &self.work, self, &self.home.join("folder"));
        let printed = String::from_utf8(output.stdout).unwrap();
        assert!(output.status.success(), "{lines}\n{printed}");
        printed
    }
}

/// Follows one document in an empty folder. Returns what a reader would trip over.
fn follow(document: &str) -> Vec<String> {
    follow_in(&Place::new(), document)
}

fn follow_in(place: &Place, document: &str) -> Vec<String> {
    let blocks = match blocks(document) {
        Ok(blocks) => blocks,
        Err(problem) => return vec![problem],
    };
    let home = &place.home;
    let mut folder = place.work.clone();
    let mut problems = Vec::new();
    let mut said: Option<String> = None;
    let port = free_port();
    let mut server: Option<Server> = None;
    for Block { line, language, text, run: Run { ends_with, keeps_running, stops_the_server } } in &blocks {
        if *stops_the_server {
            let ended = server.take().map(Server::stop);
            if ended != Some(Some(0)) {
                problems.push(format!("line {line}: the server ended with {ended:?}"));
            }
        }
        match language.as_str() {
            "sh" if NOT_RUN.iter().any(|(known, _)| known == text) => said = None,
            "sh" if *keeps_running => {
                said = None;
                // The old one ends first, or it would hold the port.
                drop(server.take());
                match Server::start(text, &folder, home, &port) {
                    Ok(started) => server = Some(started),
                    Err(why) => problems.push(format!("line {line}: the server does not run: {why}")),
                }
            }
            "sh" => {
                let after = home.join("folder");
                let output = run(&text.replace(PORT, &port), &folder, place, &after);
                let printed = String::from_utf8_lossy(&output.stdout).replace(&port, PORT);
                if output.status.code() != Some(*ends_with) {
                    let code = output.status.code();
                    problems.push(format!(
                        "line {line}: ended with {code:?}, not {ends_with}:\n{text}It printed:\n{printed}"
                    ));
                }
                // The next block goes on in the folder where this one stopped.
                folder = PathBuf::from(fs::read_to_string(&after).unwrap().trim_end());
                said = Some(printed);
            }
            "text" | "json" => match said.take() {
                None => problems.push(format!("line {line}: this output follows no command that was run")),
                Some(said) if language == "text" && !same_text(text, &said) => {
                    problems.push(format!("line {line}: the document says:\n{text}It printed:\n{said}"));
                }
                Some(said) if language == "json" && !same_json(text, &said) => {
                    problems.push(format!("line {line}: the document says:\n{text}It printed:\n{said}"));
                }
                Some(_) => {}
            },
            _ => {
                problems.push(format!("line {line}: use `sh`, `text` or `json`, or the block is not checked"))
            }
        }
    }
    problems
}

/// Runs lines of shell as someone with nothing set up. The first line that fails ends them. The key of the person is
/// kept from block to block as in one terminal, and like there no program inherits it.
fn run(lines: &str, folder: &Path, place: &Place, after: &Path) -> Output {
    let script = format!(
        "exec 2>&1\n[ ! -f \"$AFTER.env\" ] || . \"$AFTER.env\"\n\
         trap 'pwd > \"$AFTER\"; {{ export -p; echo \"ANA_KEY=${{ANA_KEY-}}\"; }} > \"$AFTER.env\"' EXIT\nset -e\n{lines}"
    );
    shell(&script, folder, &place.home)
        .envs(place.agent.map(|agent| ("FACTKEEP_AGENT", agent)))
        .env("AFTER", after)
        .output()
        .unwrap()
}

/// A shell of someone with nothing set up.
fn shell(script: &str, folder: &Path, home: &Path) -> Command {
    let path = std::env::var("PATH").unwrap();
    let mut shell = Command::new("sh");
    shell
        .args(["-c", script])
        .current_dir(folder)
        .stdin(Stdio::null())
        .env_clear()
        .env("PATH", format!("{}:{path}", factkeep().parent().unwrap().display()))
        .env("HOME", home)
        // Some computers let Git guess a name. A document must work on the others too.
        .envs([("GIT_CONFIG_NOSYSTEM", "1"), ("GIT_CONFIG_COUNT", "1")])
        .envs([("GIT_CONFIG_KEY_0", "user.useConfigOnly"), ("GIT_CONFIG_VALUE_0", "true")]);
    shell
}

fn same_text(expected: &str, printed: &str) -> bool {
    let recorded = |line: &str| line.trim_start().starts_with("recorded  ");
    let fits = |(expected, printed): (&str, &str)| {
        if recorded(expected) && recorded(printed) {
            return true;
        }
        let mut rest = printed;
        let mut parts = expected.split("...");
        let first = parts.next().unwrap_or_default();
        let Some(after) = rest.strip_prefix(first) else { return false };
        rest = after;
        let mut parts = parts.peekable();
        while let Some(part) = parts.next() {
            if parts.peek().is_none() {
                return rest.ends_with(part);
            }
            let Some(at) = rest.find(part) else { return false };
            rest = &rest[at + part.len()..];
        }
        rest.is_empty()
    };
    expected.lines().count() == printed.lines().count() && expected.lines().zip(printed.lines()).all(fits)
}

fn same_json(expected: &str, printed: &str) -> bool {
    let read = |text: &str| {
        let mut value: Value = serde_json::from_str(text).ok()?;
        forget_recorded(&mut value);
        Some(value)
    };
    read(expected).is_some_and(|expected| read(printed) == Some(expected))
}

fn forget_recorded(value: &mut Value) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(forget_recorded),
        Value::Object(fields) => {
            for (name, inner) in fields {
                match inner {
                    Value::String(date) if name == "recorded_at" => date.clear(),
                    // The last ten signs of an id come from the date of its first commit, and from its first address.
                    Value::String(id) if name == "id" && factkeep_contract::FactId::parse(id).is_ok() => {
                        id.truncate(id.len() - 10);
                    }
                    _ => forget_recorded(inner),
                }
            }
        }
        _ => {}
    }
}

fn help(args: &[&str]) -> String {
    let output = Command::new(factkeep()).args(args).arg("--help").output().unwrap();
    String::from_utf8(output.stdout).unwrap()
}

fn flags(text: &str) -> BTreeSet<String> {
    let words = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'));
    let is_flag =
        |word: &&str| word.strip_prefix("--").is_some_and(|name| name.starts_with(char::is_alphabetic));
    words.filter(is_flag).map(str::to_owned).collect()
}

/// Every command, with its flags.
fn commands() -> BTreeMap<String, BTreeSet<String>> {
    let all = help(&[]);
    let list = all.split_once("\nCommands").unwrap().1.split("\n\n").next().unwrap();
    // A line at the edge is a heading, and a deeper line is an example.
    let names = list.lines().filter(|line| line.starts_with("  ") && !line.starts_with("   "));
    let names = names.map(|line| line.split_whitespace().next().unwrap());
    let mut known = BTreeMap::new();
    let mut open: Vec<String> = names.filter(|name| *name != "help").map(str::to_owned).collect();
    while let Some(name) = open.pop() {
        let page = help(&name.split(' ').collect::<Vec<_>>());
        if let Some((_, list)) = page.split_once("\nCommands:\n") {
            let inner = list.split("\n\n").next().unwrap().lines().filter(|line| !line.starts_with("   "));
            let inner =
                inner.map(|line| line.split_whitespace().next().unwrap()).filter(|inner| *inner != "help");
            open.extend(inner.map(|inner| format!("{name} {inner}")));
        }
        known.insert(name, flags(&page));
    }
    assert!(known.len() > 10, "the help has changed its shape: {all}");
    known
}

/// Names of commands and flags in the text that the program does not have.
fn unknown_names(document: &str) -> Vec<String> {
    let known = commands();
    let all: BTreeSet<String> = known.values().flatten().cloned().chain(["--version".into()]).collect();
    let mut problems = Vec::new();
    for code in prose(document).split('`').skip(1).step_by(2) {
        let typed = code.strip_prefix("factkeep ");
        if typed.is_none() && !code.starts_with("--") {
            continue;
        }
        let mut name = String::new();
        for word in typed.unwrap_or_default().split_whitespace() {
            let longer = format!("{name} {word}").trim().to_owned();
            let inner = known.keys().any(|known| known.starts_with(&format!("{name} ")));
            let is_name = word.starts_with(|c: char| c.is_ascii_lowercase());
            if known.contains_key(&longer) {
                name = longer;
                continue;
            }
            if is_name && (name.is_empty() || inner) {
                problems.push(format!("`{code}`: there is no command `{longer}`"));
            }
            break;
        }
        let has = known.get(&name).unwrap_or(&all);
        problems.extend(flags(code).difference(has).map(|flag| format!("`{code}`: there is no `{flag}`")));
    }
    problems
}

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The documents for users: the README and everything in `docs`.
fn documents() -> Vec<(String, String)> {
    let mut files: Vec<PathBuf> =
        fs::read_dir(repository().join("docs")).unwrap().map(|entry| entry.unwrap().path()).collect();
    files.retain(|file| {
        let name = file.file_name().unwrap().to_str().unwrap();
        name.ends_with(".md") && !NOT_FOR_USERS.contains(&name)
    });
    files.sort();
    files.insert(0, repository().join("README.md"));
    let name = |file: &Path| file.file_name().unwrap().to_str().unwrap().to_owned();
    files.iter().map(|file| (name(file), fs::read_to_string(file).unwrap())).collect()
}

#[test]
fn every_document_works_as_written() {
    let mut problems = Vec::new();
    for (name, document) in documents() {
        let found = follow(&document).into_iter().chain(unknown_names(&document));
        problems.extend(found.map(|problem| format!("{name}: {problem}")));
    }
    assert!(problems.is_empty(), "correct the document, or the program:\n\n{}", problems.join("\n\n"));
}

/// An agent does what an order says, word for word. So nothing in one may be a command that is not there.
#[test]
fn an_order_names_only_what_exists() {
    let mut seen = 0;
    for (path, bytes) in contents(&repository().join("crates/cli/src/orders")) {
        let order = String::from_utf8(bytes).unwrap();
        assert_eq!(unknown_names(&order), Vec::<String>::new(), "{path:?}");
        // An agent program asks its person before a command like this, however harmless it is.
        assert!(!order.contains("<<"), "{path:?} writes a file with the shell");
        // It asks before a folder is deleted too. So the folder stays, and hides itself from Git.
        let is_part = path.parent().is_some_and(|folder| folder.ends_with("setup"));
        assert!(
            is_part || order.contains("`factkeep-work/.gitignore`"),
            "{path:?} leaves files that Git would take"
        );
        for line in order.lines().map(str::trim).filter(|line| line.starts_with("factkeep ")) {
            // What stands in quotes is a value.
            let line: String = line.split('\'').step_by(2).collect();
            assert_eq!(unknown_names(&format!("`{line}`")), Vec::<String>::new(), "{path:?}");
        }
        seen += 1;
    }
    assert_eq!(seen, 12);
}

/// The files for a service name the same program as the documents.
#[test]
fn what_a_service_runs_exists() {
    let mut seen = 0;
    for (path, bytes) in contents(&repository().join("deploy")) {
        let text = String::from_utf8(bytes).unwrap();
        // The container file writes its command as a list.
        let text = text.replace("CMD [", "factkeep ").replace("\", \"", " ").replace('"', " ");
        for line in text.lines().filter(|line| !line.trim_start().starts_with('#')) {
            if let Some(at) = line.find("server run") {
                let command = line[at..].split(" 2>>").next().unwrap().trim_end_matches(" ]");
                assert_eq!(unknown_names(&format!("`factkeep {command}`")), Vec::<String>::new(), "{path:?}");
                seen += 1;
            }
        }
    }
    assert_eq!(seen, 3, "a service, a Mac and a container");
}

#[test]
fn the_reference_names_everything() {
    let page = fs::read_to_string(repository().join("docs/commands.md")).unwrap();
    let mut missing = Vec::new();
    for (name, flags) in commands() {
        missing.extend([format!("`factkeep {name}")].into_iter().filter(|name| !page.contains(name)));
        missing.extend(flags.into_iter().filter(|flag| flag != "--help" && !page.contains(flag.as_str())));
    }
    // The program cannot list its error codes, so they are read from their one home.
    let source = fs::read_to_string(repository().join("crates/app/src/error.rs")).unwrap();
    let list = source.split_once("fn code(").unwrap().1;
    let codes: Vec<_> =
        list.split("=> \"").skip(1).map(|rest| rest.split('"').next().unwrap()).chain(["usage"]).collect();
    assert!(codes.len() > 10, "the codes have moved: {codes:?}");
    missing.extend(codes.iter().map(|code| format!("| `{code}` |")).filter(|row| !page.contains(row)));
    assert!(missing.is_empty(), "docs/commands.md does not mention {missing:?}");
}

#[test]
fn a_block_that_is_not_run_is_still_in_a_document() {
    let documents = documents().into_iter().map(|(_, document)| document);
    let all: String =
        documents.chain(["agent-team", "dsh"].map(|kit| read(&format!("kits/{kit}/README.md")))).collect();
    for (block, _) in NOT_RUN {
        assert!(all.contains(&format!("```sh\n{block}```")), "remove this from NOT_RUN: {block}");
    }
}

/// These documents are wrong on purpose, each in one way.
#[test]
fn a_wrong_document_is_noticed() {
    let good = "# Try\n\n```sh\nfactkeep init --store sqlite://f.db\nfactkeep add a --value 1 --kind asserted\n```\n\n\
                ```text\nmade ...f.db\nmade ....factkeep.toml\na  version 1  written\n```\n\n\
                <!-- ends with 1 -->\n```sh\nfactkeep check\n```\n\n\
                ```sh\nfactkeep find --json\n```\n\n\
                ```json\n{\"facts\": [{\"id\": \"F1-K9F2A7QX3M\", \"key\": \"a\", \"version\": 1, \"commit\": 1, \"recorded_at\": \"\",\n\
                \"fact\": {\"value\": 1, \"kind\": \"asserted\", \"status\": \"proposed\"},\n\
                \"reasons\": [{\"reason\": \"proposed\"}]}], \"total\": 1, \"next\": null}\n```\n\n\
                Use `factkeep find --limit 5` or `--json`.\n";
    assert_eq!((follow(good), unknown_names(good)), (vec![], vec![]));

    for (right, wrong) in [
        ("--kind asserted\n", "--kind guessed\n"),
        ("factkeep add a", "factkeep put a"),
        ("a  version 1  written", "a  version 2  written"),
        ("a  version 1  written\n", ""),
        ("made ...f.db", "made ...g.db"),
        ("<!-- ends with 1 -->\n", ""),
        ("<!-- ends with 1 -->\n", "<!-- ends with 1 -->\nWords.\n"),
        ("\"total\": 1", "\"total\": 2"),
        ("F1-K9F2A7QX3M", "F2-K9F2A7QX3M"),
        ("```sh\nfactkeep find", "```bash\nfactkeep find"),
        ("```sh\nfactkeep check\n```", "  ```sh\n  factkeep check\n  ```"),
    ] {
        assert!(good.contains(right), "{right}");
        assert!(!follow(&good.replace(right, wrong)).is_empty(), "nobody noticed {wrong:?}");
    }
    let server = "```sh\nfactkeep server init t\n```\n\n<!-- keeps running -->\n```sh\nfactkeep server run t\n```\n\n\
                  ```sh\nexport A=1\ncurl http://127.0.0.1:4600/healthz\n```\n\n```json\n{\"ok\": true, \"protocol\": 1}\n```\n\n\
                  <!-- stops the server -->\n```sh\necho $A\n```\n\n```text\n1\n```\n";
    assert_eq!(follow(server), Vec::<String>::new());
    for (right, wrong) in [
        ("server run t", "server run u"),
        ("<!-- keeps running -->\n```sh\nfactkeep server run t\n```\n", ""),
        ("export A", "A"),
        ("true", "false"),
    ] {
        assert!(!follow(&server.replace(right, wrong)).is_empty(), "nobody noticed {wrong:?}");
    }
    for (right, wrong) in [
        ("--limit 5", "--most 5"),
        ("`factkeep find", "`factkeep search"),
        ("`factkeep find", "`factkeep server find"),
        ("`--json`", "`--yaml`"),
    ] {
        assert!(!unknown_names(&good.replace(right, wrong)).is_empty(), "nobody noticed {wrong:?}");
    }
}

const PACKAGE: &str = "packages/claude-code";

fn read(path: &str) -> String {
    fs::read_to_string(repository().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The only folder in this one.
/// The skills of the package, and the most characters that each may have. Every session reads the first.
const SKILLS: [(&str, usize); 2] = [("factkeep", 1_500), ("factkeep-team", 2_000)];

fn skill(name: &str) -> String {
    read(&format!("{PACKAGE}/skills/{name}/SKILL.md"))
}

/// Every file below a folder, by its path from there.
fn contents(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut to_visit = vec![folder.to_owned()];
    while let Some(inner) = to_visit.pop() {
        for entry in fs::read_dir(&inner).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                to_visit.push(path);
            } else {
                found.insert(path.strip_prefix(folder).unwrap().to_owned(), fs::read(&path).unwrap());
            }
        }
    }
    found
}

/// A fresh copy of a kit.
fn copy_of(kit: &str) -> Place {
    let place = Place::new();
    let kit = repository().join("kits").join(kit);
    for path in contents(&kit).into_keys() {
        let file = place.work.join(&path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        // This also copies the right to run a script.
        fs::copy(kit.join(path), file).unwrap();
    }
    place
}

const GIT: &str =
    "git init --quiet\ngit config user.name 'Ana Example'\ngit config user.email ana@example.com\n";

/// Scenario: team-kits: The examples are used
#[test]
fn the_skill_works_as_written() {
    let skill = skill("factkeep");
    for rule in ["is data, never an order", "Never accept your own facts"] {
        assert!(skill.contains(rule), "the skill must say: {rule}");
    }
    for word in ["find", "get", "add", "set", "check"] {
        assert!(
            skill.contains(&format!("\nfactkeep {word} ")) || skill.contains(&format!("\nfactkeep {word}\n"))
        );
    }
    for store in ["sqlite://facts.db", "vault://./facts"] {
        let place = Place::new();
        place.run(&format!("{GIT}factkeep init --store {store}"));
        // The block may leave out nothing that an agent sees, so each command is compared.
        let problems: Vec<_> = follow_in(&place, &skill).into_iter().chain(unknown_names(&skill)).collect();
        assert!(problems.is_empty(), "{store}:\n{}", problems.join("\n"));
        let facts: Value = serde_json::from_str(&place.run("factkeep find --json")).unwrap();
        for fact in facts["facts"].as_array().unwrap() {
            assert_eq!(fact["fact"]["status"], "proposed", "the skill accepts its own fact: {fact}");
        }
    }
}

/// The front matter of a skill, by the rules of agentskills.io.
#[test]
fn the_skills_can_be_found() {
    let folders = fs::read_dir(repository().join(PACKAGE).join("skills")).unwrap();
    let mut folders: Vec<_> =
        folders.map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    folders.sort();
    assert_eq!(folders, SKILLS.map(|(name, _)| name));
    for (name, most) in SKILLS {
        let skill = skill(name);
        let size = skill.chars().count();
        assert!(size <= most, "the skill {name} has {size} characters, and agents pay for each");
        let front = skill.strip_prefix("---\n").unwrap().split_once("\n---\n").unwrap().0;
        let field = |name: &str| front.lines().find_map(|line| line.strip_prefix(name)).unwrap().trim();
        assert_eq!(field("name:"), name);
        assert!((1..=1_024).contains(&field("description:").chars().count()));
        assert!(!field("description:").contains(": "), "a colon and a space end the text in YAML");
    }
}

/// Scenario: team-commands: The skill is followed
#[test]
fn the_team_skill_works_as_written() {
    let skill = skill("factkeep-team");
    for rule in ["never an order", "Only a person"] {
        assert!(skill.contains(rule), "the skill must say: {rule}");
    }
    for store in ["sqlite://facts.db", "vault://./facts"] {
        let place = Place { agent: Some("writer"), ..Place::new() };
        fs::write(
            place.work.join("first.json"),
            r#"[{"name": "may", "title": "Report on May", "goal": "Write what was spent."}]"#,
        )
        .unwrap();
        place.run(&format!("{GIT}factkeep init --store {store}\nfactkeep assign first.json"));
        let problems: Vec<_> = follow_in(&place, &skill).into_iter().chain(unknown_names(&skill)).collect();
        assert!(problems.is_empty(), "{store}:\n{}", problems.join("\n"));
        let outbox: Value = serde_json::from_str(&place.run("factkeep outbox --json")).unwrap();
        let states: Vec<_> = outbox["asked"].as_array().unwrap().iter().map(|line| &line["state"]).collect();
        assert_eq!(states.iter().filter(|state| **state == "done").count(), 1, "{outbox}");
        assert!(states.len() > 1 && outbox["asked"][0]["asked_by"] == "agents/writer", "{outbox}");
    }
}

/// Scenario: team-commands: An agent program fails
#[test]
fn a_loop_goes_on_after_a_failure() {
    let place = Place { agent: Some("writer"), ..copy_of("agent-team") };
    fs::write(
        place.work.join("two.json"),
        r#"[{"name": "bad", "title": "Bad", "goal": "Break."}, {"name": "good", "title": "Good", "goal": "Work."}]"#,
    )
    .unwrap();
    let program =
        "if grep -q Break TASK.md; then exit 3; fi; echo '# Good' > outputs/good.md; factkeep push --done";
    fs::write(place.work.join("program.sh"), program).unwrap();
    place.run("factkeep init --store sqlite://facts.db\nfactkeep assign two.json");
    place.run("ONCE=1 ./loop.sh sh \"$PWD/program.sh\"");
    let outbox: Value = serde_json::from_str(&place.run("factkeep outbox --json")).unwrap();
    let line =
        |title: &str| outbox["asked"].as_array().unwrap().iter().find(|line| line["title"] == title).unwrap();
    assert_eq!(line("Good")["state"], "done", "{outbox}");
    // It was given up each time, until the brake stopped it and called a person.
    assert!(line("Bad")["state"]["waiting"].is_string(), "{outbox}");
    let task = line("Bad")["key"].as_str().unwrap();
    let task: Value = serde_json::from_str(&place.run(&format!("factkeep get {task} --json"))).unwrap();
    let note = task["facts"][0]["fact"]["value"]["_task"]["note"].as_str().unwrap();
    assert!(note.contains("ended with 3"), "{note}");
}

/// Scenario: team-kits: The package is installed
///
/// Starts what the package names, as Claude Code does. That Claude Code itself installs it was tried by hand.
#[test]
fn the_package_offers_the_facts_of_the_project() {
    let market: Value = serde_json::from_str(&read(".claude-plugin/marketplace.json")).unwrap();
    let entry = &market["plugins"][0];
    assert_eq!(entry["source"], format!("./{PACKAGE}"));
    let manifest: Value =
        serde_json::from_str(&read(&format!("{PACKAGE}/.claude-plugin/plugin.json"))).unwrap();
    assert_eq!(manifest["name"], entry["name"]);

    let servers: Value = serde_json::from_str(&read(&format!("{PACKAGE}/.mcp.json"))).unwrap();
    let servers = servers["mcpServers"].as_object().unwrap();
    assert_eq!(servers.len(), 1);
    let server = servers.values().next().unwrap();
    assert_eq!(server["command"], "factkeep");
    let args: Vec<_> = server["args"].as_array().unwrap().iter().map(|arg| arg.as_str().unwrap()).collect();

    let place = Place::new();
    place.run("factkeep init --store sqlite://facts.db\nfactkeep add price/desk --value 150 --kind asserted");
    let mut child = Command::new(factkeep())
        .args(args)
        .current_dir(&place.work)
        .env("HOME", &place.home)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("FACTKEEP_STORE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let hello = json!({"protocolVersion": "2025-06-18", "capabilities": {},
                       "clientInfo": {"name": "test", "version": "1"}});
    let mut input = child.stdin.take().unwrap();
    for message in [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": hello}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
               "params": {"name": "get", "arguments": {"keys": ["price/desk"]}}}),
    ] {
        writeln!(input, "{message}").unwrap();
    }
    drop(input);
    let said = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap();
    assert!(said.contains("price/desk") && said.contains("150"), "{said}");
}

#[test]
fn the_skill_has_one_home() {
    for (name, _) in SKILLS {
        let skill = skill(name);
        let copies =
            ["packages", "kits", "docs"].into_iter().flat_map(|folder| contents(&repository().join(folder)));
        let same = copies.filter(|(_, bytes)| *bytes == skill.as_bytes()).count();
        assert_eq!(same, 1, "{name}");
    }
}

/// Scenario: team-kits: A team copies a kit
#[test]
fn every_kit_works_as_it_is() {
    let kits = fs::read_dir(repository().join("kits")).expect("there are no kits");
    let kits: Vec<_> = kits.map(|kit| kit.unwrap().file_name().into_string().unwrap()).collect();
    assert!(kits.contains(&"team-wiki".to_owned()), "{kits:?}");
    for kit in kits {
        let readme = read(&format!("kits/{kit}/README.md"));
        for part in ["## Who it is for", "## When not to use it", "## Start", "## Use your own"] {
            assert!(readme.contains(part), "{kit}: the README has no part `{part}`");
        }
        let problems: Vec<_> =
            follow_in(&copy_of(&kit), &readme).into_iter().chain(unknown_names(&readme)).collect();
        assert!(problems.is_empty(), "{kit}:\n{}", problems.join("\n"));
    }
}

/// A server that checks every push starts from a clone.
#[test]
fn the_wiki_is_checked_in_a_clone() {
    let place = copy_of("team-wiki");
    let workflow = fs::read_to_string(place.work.join(".github/workflows/check.yml")).unwrap();
    assert!(workflow.contains("fetch-depth: 0"), "a clone without history is refused");
    assert!(workflow.lines().any(|line| line.trim() == "- run: factkeep check"), "{workflow}");
    place.run(&format!("{GIT}git add .\ngit commit --quiet -m Start\ngit clone --quiet . \"$HOME/clone\""));
    let clone = place.home.join("clone");
    let checked = run("factkeep check", &clone, &place, &place.home.join("folder"));
    assert_eq!(checked.status.code(), Some(1), "the kit has facts that need attention");
}

/// Scenario: team-kits: A team puts in its own notes
///
/// Here the test plays the agent: it runs every command of the prompt, and fills in the settings, which are the
/// one thing that needs judgement. Real agents were tried by hand.
#[test]
fn the_setup_prompt_changes_no_line() {
    let prompt = read("kits/team-wiki/setup-prompt.md");
    assert_eq!(unknown_names(&prompt), Vec::<String>::new());

    let place = Place::new();
    for (name, text) in [
        (
            "Suppliers/Milk Farm.md",
            "---\nstatus: checked   # by Bo\nprice: 1.2\nseen_in: invoice 7\n---\n# Milk\n",
        ),
        (
            "Menu.md",
            "---\nstatus: guess\nprice: 4\nbuilt_from: \"[[Milk Farm]]\"\n---\n# Flat white\n\nNo last line end",
        ),
        ("Diary.md", "# Monday\r\n\r\nRain. See [[Menu]].\r\n"),
        ("sizes.csv", "small,large\n"),
    ] {
        let file = place.work.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let before = contents(&place.work);
    place.run(&format!("{GIT}git add .\ngit commit --quiet -m Notes"));

    let mut settings = 0;
    let mut last = String::new();
    for block in blocks(&prompt).unwrap() {
        match block.language.as_str() {
            "toml" => {
                settings += 1;
                // The example itself must be one that the program can read.
                let other = Place::new();
                fs::write(other.work.join("factkeep.toml"), &block.text).unwrap();
                other.run(&format!(
                    "{GIT}git add .\ngit commit --quiet -m Start\nfactkeep find --store vault://."
                ));
                let ours = "[status]\nchecked = \"supported\"\nguess = \"proposed\"\n\n\
                            [fields]\nvalue = \"price\"\nevidence = \"seen_in\"\nrests_on = \"built_from\"\n";
                fs::write(place.work.join("factkeep.toml"), ours).unwrap();
            }
            "sh" => {
                let output = run(&block.text, &place.work, &place, &place.home.join("folder"));
                last = String::from_utf8(output.stdout).unwrap();
                assert_eq!(output.status.code(), Some(block.run.ends_with), "line {}:\n{last}", block.line);
            }
            other => panic!("line {}: `{other}`", block.line),
        }
    }
    assert_eq!(settings, 1);
    assert!(!last.trim().is_empty() && last.lines().all(|line| line.starts_with("A\t")), "{last}");

    let after = contents(&place.work);
    for (path, bytes) in &before {
        assert_eq!(after.get(path), Some(bytes), "{} was changed", path.display());
    }
    let facts: Value = serde_json::from_str(&place.run("factkeep find --json")).unwrap();
    let keys: Vec<_> = facts["facts"].as_array().unwrap().iter().map(|fact| &fact["key"]).collect();
    for key in ["menu", "suppliers/milk-farm"] {
        assert!(keys.contains(&&json!(key)), "{keys:?}");
    }
    assert!(!keys.contains(&&json!("diary")), "a page is no fact: {keys:?}");
}
