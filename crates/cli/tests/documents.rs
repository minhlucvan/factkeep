//! Runs the commands in the documents for users, so that a document cannot go out of date unnoticed.
//!
//! Each document gets an empty folder and is followed from top to bottom, as a reader would:
//!
//! - A `sh` block is run. It must end with 0, or with the code in a comment above it: `<!-- ends with 1 -->`.
//! - A `text` block after it must be what it printed. `...` stands for anything within a line, and the recorded
//!   date is not compared.
//! - A `json` block after it must mean the same as what it printed. Its layout is free.
//! - Every command and flag of `factkeep` named in the text must exist.
//!
//! What it does not prove: that the sentences around the commands are true.
#![cfg(unix)]
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;

/// Blocks that a test cannot run, and why. Keep this short: nothing checks them.
const NOT_RUN: &[(&str, &str)] = &[
    ("cargo install --path crates/cli --locked\n", "it builds the program that this test already has"),
    ("pnpm install\n", "it downloads tools for work on this repository"),
    ("cargo xtask verify\n", "it runs this test"),
];

/// Documents for the people who make Factkeep, not for its users.
const NOT_FOR_USERS: &[&str] = &["releasing.md"];

#[derive(Debug, PartialEq)]
struct Block {
    line: usize,
    language: String,
    text: String,
    /// The code that the comment above it names.
    ends_with: i32,
}

fn blocks(document: &str) -> Result<Vec<Block>, String> {
    let mut blocks = Vec::new();
    let mut ends_with = 0;
    let mut lines = document.lines().enumerate();
    while let Some((index, line)) = lines.next() {
        if let Some(code) = line.strip_prefix("<!-- ends with ").and_then(|rest| rest.strip_suffix(" -->")) {
            ends_with = code.parse().map_err(|_| format!("line {}: `{code}` is not a code", index + 1))?;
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
            blocks.push(Block { line: index + 1, language, text, ends_with: std::mem::take(&mut ends_with) });
        } else if line.trim_start().starts_with("```") {
            return Err(format!("line {}: start the block at the edge, or it is not checked", index + 1));
        } else if !line.is_empty() && ends_with != 0 {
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

/// Follows one document in an empty folder. Returns what a reader would trip over.
fn follow(document: &str) -> Vec<String> {
    let blocks = match blocks(document) {
        Ok(blocks) => blocks,
        Err(problem) => return vec![problem],
    };
    let place = tempfile::tempdir().unwrap();
    let home = place.path().join("home");
    let mut folder = place.path().join("work");
    fs::create_dir(&home).unwrap();
    fs::create_dir(&folder).unwrap();

    let mut problems = Vec::new();
    let mut said: Option<String> = None;
    for Block { line, language, text, ends_with } in &blocks {
        match language.as_str() {
            "sh" if NOT_RUN.iter().any(|(known, _)| known == text) => said = None,
            "sh" => {
                let after = home.join("folder");
                let output = run(text, &folder, &home, &after);
                let printed = String::from_utf8_lossy(&output.stdout).into_owned();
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

/// Runs lines of shell as someone with nothing set up. The first line that fails ends them.
fn run(lines: &str, folder: &Path, home: &Path, after: &Path) -> Output {
    let path = std::env::var("PATH").unwrap();
    let script = format!("exec 2>&1\ntrap 'pwd > \"$AFTER\"' EXIT\nset -e\n{lines}");
    Command::new("sh")
        .args(["-c", &script])
        .current_dir(folder)
        .stdin(Stdio::null())
        .env_clear()
        .env("PATH", format!("{}:{path}", factkeep().parent().unwrap().display()))
        .env("HOME", home)
        .env("AFTER", after)
        // Some computers let Git guess a name. A document must work on the others too.
        .envs([("GIT_CONFIG_NOSYSTEM", "1"), ("GIT_CONFIG_COUNT", "1")])
        .envs([("GIT_CONFIG_KEY_0", "user.useConfigOnly"), ("GIT_CONFIG_VALUE_0", "true")])
        .output()
        .unwrap()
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
    // A deeper line is an example.
    let names = list.lines().skip(1).filter(|line| !line.starts_with("   "));
    let names = names.map(|line| line.split_whitespace().next().unwrap());
    let known: BTreeMap<_, _> =
        names.filter(|name| *name != "help").map(|name| (name.to_owned(), flags(&help(&[name])))).collect();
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
        let name = typed.and_then(|typed| typed.split_whitespace().next()).unwrap_or_default();
        let is_name = name.starts_with(|c: char| c.is_ascii_lowercase());
        if is_name && !known.contains_key(name) {
            problems.push(format!("`{code}`: there is no command `{name}`"));
        }
        let has = known.get(name).unwrap_or(&all);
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
    let all: String = documents().into_iter().map(|(_, document)| document).collect();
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
                ```json\n{\"facts\": [{\"key\": \"a\", \"version\": 1, \"commit\": 1, \"recorded_at\": \"\",\n\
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
        ("```sh\nfactkeep find", "```bash\nfactkeep find"),
        ("```sh\nfactkeep check\n```", "  ```sh\n  factkeep check\n  ```"),
    ] {
        assert!(good.contains(right), "{right}");
        assert!(!follow(&good.replace(right, wrong)).is_empty(), "nobody noticed {wrong:?}");
    }
    for (right, wrong) in
        [("--limit 5", "--most 5"), ("`factkeep find", "`factkeep search"), ("`--json`", "`--yaml`")]
    {
        assert!(!unknown_names(&good.replace(right, wrong)).is_empty(), "nobody noticed {wrong:?}");
    }
}
