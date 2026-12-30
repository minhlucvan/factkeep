//! A space as files, got and checked with the built program.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

/// Runs it, and gives its code with its JSON, or with the JSON of its error.
fn run(folder: &Path, args: &[&str]) -> (i32, Value) {
    run_as(folder, None, args)
}

/// The same as a person, or as an agent if the name says so.
fn run_as(folder: &Path, name: Option<(&str, &str)>, args: &[&str]) -> (i32, Value) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_factkeep"));
    command.args(args).arg("--json").current_dir(folder).stdin(Stdio::null());
    for name in ["XDG_CONFIG_HOME", "APPDATA"] {
        command.env(name, concat!(env!("CARGO_TARGET_TMPDIR"), "/nobody"));
    }
    for name in ["STORE", "AGENT", "MODEL", "SESSION", "PERSON", "INSTANCE"] {
        command.env_remove(format!("FACTKEEP_{name}"));
    }
    command.env_remove("AI_AGENT").env_remove("CLAUDE_CODE_SESSION_ID");
    command.envs(name);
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
    let (code, said) = run(here, &["init", "--store", "sqlite://facts.db"]);
    assert_eq!(code, 0, "{said}");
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

/// Scenario: space-code: The yes
/// Scenario: space-code: Not what was read
#[test]
fn a_folder_is_handed_in_and_gets_a_yes() {
    let folder = nursery();
    let here = folder.path();
    let as_one = |name, args: &[&str]| {
        let all = [&["space"], args, &["--store", "sqlite://facts.db"]].concat();
        run_as(here, Some(name), &all)
    };
    let (agent, person) = (("FACTKEEP_AGENT", "writer"), ("FACTKEEP_PERSON", "ana"));
    let (code, said) = as_one(agent, &["hand-in", "Nothing", "nursery"]);
    assert_eq!((code, &said["hand_in"]), (0, &Value::Null), "{said}");
    edit(&here.join("nursery/types/variety/kind.toml"), "max = 100", "max = 80");
    let (code, said) = as_one(agent, &["hand-in", "Less stock", "nursery"]);
    let on = said["hand_in"]["key"].as_str().unwrap();
    assert_eq!(code, 0, "{said}");
    assert_eq!(as_one(person, &["list"]).1["hand_ins"][0]["title"], "Less stock");
    let shown = as_one(person, &["show", on]).1;
    assert_eq!(shown["differs"].as_array().unwrap().len(), 1, "{shown}");
    let word = shown["shown"].as_str().unwrap();
    assert_eq!(as_one(person, &["yes", on]).1["code"], "invalid");
    assert_eq!(as_one(person, &["yes", on, "--shown", "0123456789abcdef"]).1["code"], "out_of_date");
    assert_eq!(as_one(agent, &["yes", on, "--shown", word]).1["code"], "forbidden");
    let (code, said) = as_one(person, &["yes", on, "--shown", word]);
    assert_eq!(code, 0, "{said}");
    assert_eq!(space(here, "get").0, 0);
    let (code, said) = space(here, "check");
    assert_eq!((code, &said["differs"]), (0, &json!([])), "{said}");
}

/// Scenario: space-code: A rule in the copy
#[test]
fn a_folder_is_tried_and_nothing_of_it_is_real() {
    let folder = nursery();
    let here = folder.path();
    let krim = page("Krim", &json!({"markdown": "---\ntype: variety\nstock: 60\n---\n"}));
    apply(here, &json!([{"key": "varieties/krim", "set": krim}]));
    let rules = here.join("nursery/types/variety/rules.toml");
    let rule = "[[rule]]\nsays = \"Order in time\"\nwhen = { property = \"stock\", becomes = \"under\", value = \"50\" }\n\
                then = { task = \"Order again\" }\n";
    fs::write(&rules, rule).unwrap();
    let before = fs::read(here.join("facts.db")).unwrap();
    let as_one = |args: &[&str]| {
        let all = [&["space", "try", "nursery"], args, &["--store", "sqlite://facts.db"]].concat();
        run(here, &all)
    };
    let (code, said) = as_one(&["--set", "varieties/krim:stock=40"]);
    assert_eq!((code, said["would"].as_array().unwrap().len()), (0, 1), "{said}");
    assert_eq!(
        (&said["would"][0]["title"], &said["would"][0]["page"]),
        (&json!("Order again"), &json!("varieties/krim"))
    );
    assert_eq!(said["differs"].as_array().unwrap().len(), 1, "{said}");
    // What cannot be there is said, and nothing is right about it.
    let (code, said) = as_one(&["--set", "varieties/krim:stock=400"]);
    assert_eq!((code, &said["refused"][0]["page"]), (1, &json!("varieties/krim")), "{said}");
    assert_eq!(as_one(&["--set", "varieties/krim"]).0, 2);
    let waits = run(here, &["get", "sys/tasks/", "--store", "sqlite://facts.db"]).1;
    assert_eq!(waits["facts"].as_array().map_or(0, Vec::len), 0, "{waits}");
    assert_eq!(fs::read(here.join("facts.db")).unwrap(), before);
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
