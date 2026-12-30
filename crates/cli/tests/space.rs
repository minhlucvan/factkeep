//! A space as files, got and checked with the built program.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

/// Runs it, and gives its code with its JSON, or with the JSON of its error.
fn run(folder: &Path, args: &[&str]) -> (i32, Value) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_factkeep"));
    command.args(args).arg("--json").current_dir(folder).stdin(Stdio::null());
    for name in ["XDG_CONFIG_HOME", "APPDATA"] {
        command.env(name, concat!(env!("CARGO_TARGET_TMPDIR"), "/nobody"));
    }
    for name in ["STORE", "AGENT", "MODEL", "SESSION", "PERSON", "INSTANCE"] {
        command.env_remove(format!("FACTKEEP_{name}"));
    }
    command.env_remove("AI_AGENT").env_remove("CLAUDE_CODE_SESSION_ID");
    let done = command.output().unwrap();
    let text = if done.stdout.is_empty() { &done.stderr } else { &done.stdout };
    (done.status.code().unwrap(), serde_json::from_slice(text).unwrap())
}

fn page(title: &str, body: &Value) -> Value {
    json!({"value": {"_artifact": {"title": title, "body": body}}, "kind": "derived"})
}

fn beside(limit: u64) -> Value {
    page(
        "Views",
        &json!({"json": {"format": 3, "properties": [
        {"id": "p-1", "name": "Stock", "field": "stock", "type": "number", "max": limit},
        {"id": "p-2", "name": "Color", "field": "color", "type": "words"}]}}),
    )
}

/// A store with one kind, and a folder that got it.
fn nursery() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let here = folder.path();
    apply(
        here,
        &json!([
            {"key": "types/variety", "set": page("Variety", &json!({"markdown": "What we grow.\n"}))},
            {"key": "types/variety/collection.views", "set": beside(100)},
        ]),
    );
    let (code, said) = run(here, &["space", "get", "nursery", "--store", "sqlite://facts.db"]);
    assert_eq!(code, 0, "{said}");
    folder
}

fn apply(here: &Path, batch: &Value) {
    fs::write(here.join("batch.json"), batch.to_string()).unwrap();
    let (code, said) = run(here, &["apply", "batch.json", "--store", "sqlite://facts.db"]);
    assert_eq!(code, 0, "{said}");
}

fn space(here: &Path, what: &str) -> (i32, Value) {
    run(here, &["space", what, "nursery", "--store", "sqlite://facts.db"])
}

fn edit(file: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(file).unwrap();
    assert!(text.contains(from), "{from} in\n{text}");
    fs::write(file, text.replace(from, to)).unwrap();
}

/// Scenario: space-code: There and back
#[test]
fn a_folder_that_nobody_changed() {
    let folder = nursery();
    let here = folder.path();
    let kind = here.join("nursery/types/variety");
    assert_eq!(fs::read_to_string(kind.join("README.md")).unwrap(), "What we grow.\n");
    assert!(fs::read_to_string(kind.join("kind.toml")).unwrap().starts_with("title = \"Variety\"\n"));
    assert!(here.join("nursery/space.toml").exists() && !kind.join("rules.toml").exists());
    let (code, said) = space(here, "check");
    assert_eq!((code, &said["wrong"], &said["differs"]), (0, &json!([]), &json!([])));
    let (code, said) = space(here, "get");
    assert_eq!((code, &said["written"]), (0, &json!([])));
}

/// Scenario: space-code: Changed in the app
#[test]
fn a_change_is_told_and_a_newer_space_comes() {
    let folder = nursery();
    let here = folder.path();
    let kind = here.join("nursery/types/variety/kind.toml");
    edit(&kind, "name = \"Color\"", "# As the buyers say it.\nname = \"Colour\"");
    let (code, said) = space(here, "check");
    assert_eq!((code, said["differs"].as_array().unwrap().len()), (0, 1), "{said}");
    assert_eq!(said["differs"][0]["says"], "Variety: Color is now called Colour.");

    apply(here, &json!([{"key": "types/variety/collection.views", "saw": 1, "set": beside(90)}]));
    assert_eq!(space(here, "check").1["came"], json!(["types/variety/kind.toml"]));
    assert_eq!(space(here, "get").0, 0);
    let text = fs::read_to_string(&kind).unwrap();
    assert!(text.contains("max = 90") && text.contains("# As the buyers say it."), "{text}");
}

/// Scenario: space-code: Both changed the same line
#[test]
fn both_sides_stand_in_the_file() {
    let folder = nursery();
    let here = folder.path();
    let kind = here.join("nursery/types/variety/kind.toml");
    edit(&kind, "max = 100", "max = 80");
    apply(here, &json!([{"key": "types/variety/collection.views", "saw": 1, "set": beside(90)}]));
    let (code, said) = space(here, "get");
    assert_eq!((code, &said["both"]), (1, &json!(["types/variety/kind.toml"])));
    let text = fs::read_to_string(&kind).unwrap();
    assert!(text.contains("max = 80\n=======\nmax = 90\n"), "{text}");
    let (code, said) = space(here, "check");
    assert_eq!((code, &said["wrong"][0]["file"]), (1, &json!("types/variety/kind.toml")));
    // A person or an agent chose, and it is a change like any other.
    edit(&kind, "<<<<<<< in this folder\nmax = 80\n=======\nmax = 90\n>>>>>>> in the space\n", "max = 80\n");
    let (code, said) = space(here, "check");
    assert_eq!((code, said["differs"].as_array().unwrap().len()), (0, 1), "{said}");
}

/// Scenario: space-code: One part does not fit
#[test]
fn a_mistake_is_named_with_its_line() {
    let folder = nursery();
    let here = folder.path();
    let kind = here.join("nursery/types/variety/kind.toml");
    edit(&kind, "type = \"words\"", "type = \"word\"");
    let text = fs::read_to_string(&kind).unwrap();
    let line = text.lines().position(|line| line == "type = \"word\"").unwrap() + 1;
    let (code, said) = space(here, "check");
    assert_eq!((code, &said["wrong"][0]["line"]), (1, &json!(line)), "{said}");
}

/// Nothing of somebody else is written over.
#[test]
fn a_folder_with_other_things_is_left_alone() {
    let folder = nursery();
    let here = folder.path();
    fs::create_dir(here.join("notes")).unwrap();
    fs::write(here.join("notes/README.md"), "Mine\n").unwrap();
    let (code, said) = run(here, &["space", "get", "notes", "--store", "sqlite://facts.db"]);
    assert_eq!((code, &said["code"]), (2, &json!("folder")), "{said}");
    assert_eq!(fs::read_dir(here.join("notes")).unwrap().count(), 1);
    // Nor is one of another space, nor one inside a vault.
    let (code, said) = run(here, &["space", "check", "nursery", "--store", "sqlite://other.db"]);
    assert_eq!(code, 2, "{said}");
    fs::create_dir(here.join("vault")).unwrap();
    let (code, said) = run(here, &["space", "get", "vault/space", "--store", "vault://vault"]);
    assert_eq!(code, 2, "{said}");
    assert!(!here.join("vault/space").exists());
}
