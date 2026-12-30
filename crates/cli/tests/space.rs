//! A space as files, got and checked with the built program.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

const VIEW: &str = r#"# What Ana looks at each morning.
view = 1
title = 'What to order'

[read.low]
kind = "variety"
only = [ { property = 'Stock', test = "under", value = 100 } ]
fields = ["title", "Stock"]   # the number that counts

[[show]]
look = "table"
rows = "low"
"#;

const MANDATE: &str = "covers = { from = [\"agents\"] }\nuntil = \"2027-06-30\"\n";

fn keep_file(here: &Path, text: &str) -> Value {
    let hash = factkeep_team::files::Hash::of(text.as_bytes()).to_string();
    let folder = here.join("facts.db.files").join(&hash[..2]);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(&hash), text).unwrap();
    json!({"sha256": hash, "size": text.len()})
}

fn folder(title: &str, files: &[(&str, &str)], here: &Path) -> Value {
    let all: serde_json::Map<String, Value> =
        files.iter().map(|(name, text)| ((*name).to_owned(), keep_file(here, text))).collect();
    page(title, &json!({"folder": all}))
}

/// A view and a mandate in the store of this folder, with their files kept beside it.
fn with_view_and_mandate(here: &Path) -> Value {
    json!([
        {"key": "views/to-order", "set": folder("What to order", &[("README.md", "# What to order\n"), ("view.toml", VIEW)], here)},
        {"key": "mandates/small-orders", "set": folder("Small orders", &[("README.md", "# Small orders\n"), ("mandate.toml", MANDATE)], here)},
    ])
}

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

/// Scenario: space-code: There and back
#[test]
fn views_and_mandates_come_as_files_and_are_handed_in() {
    let folder = nursery();
    let here = folder.path();
    apply(here, &with_view_and_mandate(here));
    let (code, said) = space(here, "get");
    assert_eq!(code, 0, "{said}");
    let view = here.join("nursery/views/to-order/view.toml");
    let mandate = here.join("nursery/mandates/small-orders/mandate.toml");
    assert_eq!(fs::read_to_string(&view).unwrap(), VIEW);
    assert_eq!(fs::read_to_string(&mandate).unwrap(), MANDATE);
    let (code, said) = space(here, "check");
    assert_eq!((code, &said["wrong"], &said["differs"]), (0, &json!([]), &json!([])), "{said}");
    edit(&view, "# What Ana", "# What Bo");
    edit(&here.join("nursery/mandates/small-orders/README.md"), "# Small", "# Tiny");
    let as_one = |name, args: &[&str]| {
        let all = [&["space"], args, &["--store", "sqlite://facts.db"]].concat();
        run_as(here, Some(name), &all)
    };
    let (agent, person) = (("FACTKEEP_AGENT", "writer"), ("FACTKEEP_PERSON", "ana"));
    let (code, said) = as_one(agent, &["hand-in", "A view and a mandate", "nursery"]);
    let on = said["hand_in"]["key"].as_str().unwrap();
    assert_eq!(code, 0, "{said}");
    let shown = as_one(person, &["show", on]).1;
    let says: String = shown["differs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["says"].as_str().unwrap_or_default())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        says.contains("The view What to order changes") && says.contains("asks for its own yes"),
        "{says}"
    );
    let word = shown["shown"].as_str().unwrap();
    let (code, said) = as_one(person, &["yes", on, "--shown", word]);
    assert_eq!(code, 0, "{said}");
    let (code, said) = space(here, "get");
    assert_eq!(code, 0, "{said}");
    assert!(fs::read_to_string(&view).unwrap().contains("# What Bo"));
    assert_eq!(
        fs::read_to_string(here.join("nursery/mandates/small-orders/README.md")).unwrap(),
        "# Tiny orders\n"
    );
    let (code, said) = space(here, "check");
    assert_eq!((code, &said["wrong"], &said["differs"]), (0, &json!([]), &json!([])), "{said}");
}

/// Scenario: space-code: A view that needs something that is gone
#[test]
fn a_view_that_loses_a_property_keeps_its_word_and_names_the_line() {
    let folder = nursery();
    let here = folder.path();
    apply(here, &with_view_and_mandate(here));
    assert_eq!(space(here, "get").0, 0);
    let mut gone = beside(100);
    let properties = gone["value"]["_artifact"]["body"]["json"]["properties"].as_array_mut().unwrap();
    properties[0]["removed"] = json!(true);
    apply(here, &json!([{"key": "types/variety/collection.views", "saw": 1, "set": gone}]));
    let (code, said) = space(here, "get");
    assert_eq!(code, 0, "{said}");
    let view = here.join("nursery/views/to-order/view.toml");
    assert_eq!(fs::read_to_string(&view).unwrap(), VIEW, "the old word stays");
    let fault = &said["faults"][0];
    assert_eq!((&fault["file"], &fault["line"]), (&json!("views/to-order/view.toml"), &json!(7)), "{said}");
    assert!(fault["why"].as_str().unwrap().contains("Stock"), "{fault}");
    let (code, said) = space(here, "check");
    assert_eq!(code, 1, "{said}");
    assert!(
        said["wrong"]
            .as_array()
            .unwrap()
            .iter()
            .any(|one| one["file"] == "views/to-order/view.toml" && one["line"] == json!(7)),
        "{said}"
    );
}

/// Scenario: space-code: Back
#[test]
fn an_approved_change_is_taken_back_with_space_back() {
    let folder = nursery();
    let here = folder.path();
    let kind = here.join("nursery/types/variety/kind.toml");
    let text = fs::read_to_string(&kind).unwrap();
    fs::write(&kind, format!("{text}\n[[property]]\nname = \"Size\"\nfield = \"size\"\ntype = \"number\"\n"))
        .unwrap();
    let one = |title: &str, size: u64| {
        page(title, &json!({"markdown": format!("---\ntype: variety\nsize: {size}\n---\n")}))
    };
    apply(
        here,
        &json!([
            {"key": "varieties/a", "set": one("A", 4)},
            {"key": "varieties/b", "set": one("B", 7)},
        ]),
    );
    let as_one = |name, args: &[&str]| {
        let all = [&["space"], args, &["--store", "sqlite://facts.db"]].concat();
        run_as(here, Some(name), &all)
    };
    let (agent, person) = (("FACTKEEP_AGENT", "writer"), ("FACTKEEP_PERSON", "ana"));
    let (code, said) = as_one(agent, &["hand-in", "Add Size", "nursery"]);
    let on = said["hand_in"]["key"].as_str().unwrap();
    assert_eq!(code, 0, "{said}");
    let shown = as_one(person, &["show", on]).1;
    let word = shown["shown"].as_str().unwrap();
    let (code, said) = as_one(person, &["yes", on, "--shown", word]);
    assert_eq!(code, 0, "{said}");
    let (code, said) = as_one(person, &["back", on]);
    assert_eq!((code, &said["done"]), (0, &json!(false)), "{said}");
    assert_eq!(said["pages"].as_array().unwrap().len(), 2, "{said}");
    assert!(fs::read_to_string(&kind).unwrap().contains("field = \"size\""), "nothing was written yet");
    let (code, said) = as_one(person, &["back", on, "--yes"]);
    assert_eq!((code, &said["done"]), (0, &json!(true)), "{said}");
    let kind_now = run(here, &["get", "types/variety/collection.views", "--store", "sqlite://facts.db"]).1;
    assert!(!kind_now.to_string().contains("\"field\":\"size\""), "{kind_now}");
    let a_now = run(here, &["get", "varieties/a", "--store", "sqlite://facts.db"]).1;
    assert!(a_now.to_string().contains("size: 4"), "{a_now}");
}
