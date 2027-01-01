//! The built program, run the way a person, an agent or a script runs it.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

fn command(folder: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_factkeep"));
    command.args(args).current_dir(folder).stdin(Stdio::null());
    // The one who runs the tests may be logged in somewhere, and no test may write there.
    for name in ["XDG_CONFIG_HOME", "APPDATA"] {
        command.env(name, concat!(env!("CARGO_TARGET_TMPDIR"), "/nobody"));
    }
    // The tests may themselves be run by an agent.
    for name in ["STORE", "AGENT", "MODEL", "SESSION", "PERSON"] {
        command.env_remove(format!("FACTKEEP_{name}"));
    }
    command.env_remove("AI_AGENT").env_remove("CLAUDE_CODE_SESSION_ID");
    for (name, value) in [("AUTHOR", "Test"), ("COMMITTER", "Test")] {
        command.env(format!("GIT_{name}_NAME"), value).env(format!("GIT_{name}_EMAIL"), "test@example.com");
    }
    command
}

fn run(folder: &Path, args: &[&str]) -> Output {
    command(folder, args).output().unwrap()
}

fn out(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn err(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

fn code(output: &Output) -> i32 {
    output.status.code().unwrap()
}

/// Runs a command that must work, and reads its JSON.
fn json(folder: &Path, args: &[&str]) -> Value {
    let output = run(folder, &[args, &["--json"]].concat());
    assert_eq!(code(&output), 0, "{args:?}: {}", err(&output));
    serde_json::from_slice(&output.stdout).unwrap()
}

fn folder() -> TempDir {
    tempfile::tempdir().unwrap()
}

/// Scenario: command-line: The version is asked
#[test]
fn says_its_version() {
    let output = run(folder().path(), &["--version"]);
    assert_eq!((code(&output), out(&output)), (0, format!("factkeep {}\n", env!("CARGO_PKG_VERSION"))));
}

/// Scenario: command-line: The command runs in a folder below
#[test]
fn finds_the_project_file_above() {
    let folder = folder();
    let below = folder.path().join("a/b");
    fs::create_dir_all(&below).unwrap();
    fs::write(folder.path().join(".factkeep.toml"), "store = \"sqlite://./missing.db\"\n").unwrap();
    let message = err(&run(&below, &["find"]));
    // Windows writes a resolved path in another way than the one that the command began in.
    let root =
        if cfg!(windows) { folder.path().to_owned() } else { fs::canonicalize(folder.path()).unwrap() };
    let expected = root.join("missing.db");
    assert!(message.contains(&expected.display().to_string()), "{message}");

    fs::write(folder.path().join(".factkeep.toml"), "store = \"memory://\"\n").unwrap();
    assert_eq!(json(&below, &["find"])["total"], 0);
}

/// Scenario: command-line: Several stores are named
#[test]
fn the_nearest_name_wins() {
    let folder = folder();
    fs::write(folder.path().join(".factkeep.toml"), "store = \"file://one\"\n").unwrap();
    let said = |env: Option<&str>, args: &[&str]| {
        let mut command = command(folder.path(), args);
        env.map(|store| command.env("FACTKEEP_STORE", store));
        err(&command.output().unwrap())
    };
    assert!(said(None, &["find"]).contains("`file`"));
    assert!(said(Some("env://two"), &["find"]).contains("`env`"));
    assert!(said(Some("env://two"), &["find", "--store", "flag://three"]).contains("`flag`"));
    assert_eq!(said(Some("env://two"), &["--store", "memory://", "find"]), "");
}

#[test]
fn no_store_is_an_error_that_helps() {
    let output = run(folder().path(), &["find"]);
    assert_eq!(code(&output), 2);
    assert!(err(&output).contains("factkeep init --store"), "{}", err(&output));
}

/// Scenario: command-line: The project file has a mistake
#[test]
fn a_wrong_project_file_stops_the_command() {
    let folder = folder();
    for (text, wrong) in [
        ("store = \"memory://\"\ncolour = \"red\"\n", "colour"),
        ("utc_offset = \"+07:00\"\n", "store"),
        ("store = \"memory://\"\nutc_offset = \"7\"\n", "utc_offset"),
        ("store = \n", ".factkeep.toml"),
    ] {
        fs::write(folder.path().join(".factkeep.toml"), text).unwrap();
        let output = run(folder.path(), &["find", "--json"]);
        let error: Value = serde_json::from_slice(&output.stderr).unwrap();
        assert_eq!((code(&output), &error["code"]), (2, &json!("project")));
        let message = error["message"].as_str().unwrap();
        assert!(message.contains(wrong) && message.contains(".factkeep.toml"), "{message}");
    }
}

/// Scenario: command-line: The address is wrong
#[test]
fn a_wrong_address_makes_nothing() {
    let folder = folder();
    for (address, help) in [
        ("postgres://db", "vault://"),
        ("facts.db", "sqlite://"),
        ("sqlite://", "path"),
        ("vault://~/notes", "whole path"),
        ("sqlite://typo.db", "factkeep init"),
        ("vault://typo", "factkeep init"),
    ] {
        let output = run(folder.path(), &["find", "--store", address]);
        assert_eq!(code(&output), 2);
        assert!(err(&output).contains(help), "{address}: {}", err(&output));
    }
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
}

/// Scenario: command-line: A project is started twice
#[test]
fn init_never_replaces_a_project_file() {
    let folder = folder();
    let file = folder.path().join(".factkeep.toml");
    fs::write(&file, "store = \"memory://\"\n").unwrap();
    let output = run(folder.path(), &["init", "--store", "sqlite://facts.db"]);
    assert_eq!(code(&output), 2);
    assert_eq!(fs::read_to_string(&file).unwrap(), "store = \"memory://\"\n");
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn init_can_be_tried_and_needs_a_lasting_store() {
    let folder = folder();
    let made = json(folder.path(), &["init", "--store", "vault://./notes", "--dry-run"]);
    assert_eq!(made["made"].as_array().unwrap().len(), 3);
    for wrong in [
        &["init"][..],
        &["init", "--store", "memory://"],
        &["init", "--store", "vault://n", "--as-of", "2026-01-01"],
    ] {
        assert_eq!(code(&run(folder.path(), wrong)), 2, "{wrong:?}");
    }
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
}

/// Scenario: command-line: A new vault is started
#[test]
fn a_new_vault_follows_a_rename_by_hand() {
    let folder = folder();
    let here = folder.path();
    git(here, &["init", "--quiet"]);
    let made = json(here, &["init", "--store", "vault://./notes"]);
    assert!(made["made"][1].as_str().unwrap().ends_with("factkeep.toml"), "{made}");
    json(here, &["add", "spend", "--value", "1", "--kind", "asserted"]);
    json(here, &["set", "spend", "--saw", "1", "--value", "2"]);
    fs::rename(here.join("notes/spend.md"), here.join("notes/costs.md")).unwrap();
    git(here, &["add", "--all"]);
    git(here, &["commit", "--quiet", "-m", "Rename by hand"]);
    assert_eq!(json(here, &["get", "spend"])["facts"][0]["key"], "costs");
    assert_eq!(json(here, &["get", "costs"])["facts"][0]["version"], 2);
}

/// Scenario: command-line: Notes are there already
#[test]
fn init_changes_nothing_in_a_vault_with_notes() {
    let folder = folder();
    let here = folder.path();
    git(here, &["init", "--quiet"]);
    let notes = here.join("notes");
    fs::create_dir(&notes).unwrap();
    fs::write(notes.join("spend.md"), "---\nstatus: supported\nvalue: 1\nkind: asserted\n---\n# Spend\n")
        .unwrap();
    git(here, &["add", "--all"]);
    git(here, &["commit", "--quiet", "-m", "Notes"]);
    json(here, &["init", "--store", "vault://./notes"]);
    assert_eq!(fs::read_dir(&notes).unwrap().count(), 1);
    fs::rename(notes.join("spend.md"), notes.join("costs.md")).unwrap();
    git(here, &["add", "--all"]);
    git(here, &["commit", "--quiet", "-m", "Rename by hand"]);
    assert_eq!(code(&run(here, &["get", "spend"])), 2);
    assert_eq!(json(here, &["get", "costs"])["facts"][0]["version"], 1);
}

/// Scenario: command-line: An agent asks for JSON
#[test]
fn json_is_one_document() {
    let folder = folder();
    let store = ["--store", "memory://"];
    for args in [
        &["find", "words"][..],
        &["check"],
        &["due", "--within", "3"],
        &["add", "spend", "--value", "-5", "--kind", "observed"],
        &["add", "spend", "--value", "1", "--kind", "observed", "--dry-run"],
    ] {
        let output = run(folder.path(), &[args, &store, &["--json"]].concat());
        assert_eq!((code(&output), err(&output).as_str()), (0, ""), "{args:?}");
        assert!(serde_json::from_slice::<Value>(&output.stdout).unwrap().is_object());
        assert_eq!(out(&output).lines().count(), 1);
    }
}

/// Scenario: command-line: A command fails in JSON
#[test]
fn failures_are_json_too() {
    let folder = folder();
    for (args, expected) in [
        (&["get", "none"][..], "not_found"),
        (&["add", "spend", "--value", "1"], "invalid"),
        (&["get", "Not A Key"], "usage"),
        (&["fly"], "usage"),
        (&["set", "spend", "--value", "1"], "usage"),
        (&["apply", "missing.json"], "invalid"),
        (&["build"], "not_a_vault"),
        (&["add", "spend", "--value", "1", "--as-of", "2026-01-01"], "past_view"),
    ] {
        let output = run(folder.path(), &[args, &["--store", "memory://", "--json"]].concat());
        assert_eq!((code(&output), out(&output).as_str()), (2, ""), "{args:?}");
        let error: Value = serde_json::from_slice(&output.stderr).unwrap();
        assert_eq!(error["code"], expected, "{args:?}: {error}");
        assert!(!error["message"].as_str().unwrap().is_empty());
    }
}

/// Scenario: command-line: The reader stops early
#[cfg(unix)]
#[test]
fn a_closed_pipe_is_no_crash() {
    let folder = folder();
    let program = env!("CARGO_BIN_EXE_factkeep");
    for args in ["--store memory:// find", "--help", "find --help"] {
        // The reader is gone before the program starts to write.
        let line = format!("{{ sleep 0.2; '{program}' {args}; echo \"ended $?\" >&2; }} | true");
        let mut shell = Command::new("sh");
        shell.args(["-c", &line]).current_dir(folder.path());
        shell.env("XDG_CONFIG_HOME", folder.path()).env("APPDATA", folder.path());
        let output = shell.output().unwrap();
        assert_eq!(err(&output), "ended 0\n", "{args}");
    }
}

#[test]
fn a_check_that_cannot_run_ends_with_2() {
    assert_eq!(code(&run(folder().path(), &["check", "--store", "sqlite://missing.db"])), 2);
    assert_eq!(code(&run(folder().path(), &["check", "--store", "memory://"])), 0);
}

/// Scenario: command-line: Two past views are asked for
#[test]
fn one_past_view_at_most() {
    let folder = folder();
    for args in [
        &["find", "--as-of", "2026-01-01", "--public-by", "2026-01-01"][..],
        &["--as-of", "2026-01-01", "find", "--public-by", "2026-01-01"],
    ] {
        let output = run(folder.path(), &[args, &["--store", "memory://"]].concat());
        assert_eq!(code(&output), 2);
        assert!(err(&output).contains("--public-by"), "{}", err(&output));
    }
}

/// Runs Git. A new vault gets a name of its own, because a build machine has none.
fn said_by_git(folder: &Path, args: &[&str]) -> String {
    let output = Command::new("git").args(args).current_dir(folder).output().unwrap();
    assert!(output.status.success(), "{args:?}: {}", err(&output));
    out(&output)
}

fn git(folder: &Path, args: &[&str]) {
    let run = |args: &[&str]| {
        assert!(Command::new("git").args(args).current_dir(folder).status().unwrap().success());
    };
    run(args);
    if args[0] == "init" {
        run(&["config", "user.name", "Ana"]);
        run(&["config", "user.email", "ana@example.com"]);
    }
}

/// A vault with one good fact and two notes that cannot be read.
fn vault_with_bad_notes() -> TempDir {
    let folder = folder();
    let here = folder.path();
    git(here, &["init", "--quiet"]);
    json(here, &["init", "--store", "vault://./notes"]);
    json(here, &["add", "good", "--value", "1", "--kind", "asserted", "--due", "2026-01-01"]);
    for name in ["bad", "worse"] {
        let note = "---\nstatus: supported\ndue: soon\n---\n# Bad\n";
        fs::write(here.join(format!("notes/{name}.md")), note).unwrap();
    }
    folder
}

fn keys(findings: &Value) -> Vec<&str> {
    findings.as_array().unwrap().iter().map(|finding| finding["key"].as_str().unwrap()).collect()
}

/// Scenario: command-line: A note cannot be read
#[test]
fn a_check_lists_every_note_to_fix() {
    let folder = vault_with_bad_notes();
    let output = run(folder.path(), &["check", "--json"]);
    assert_eq!(code(&output), 1, "{}", err(&output));
    let check: Value = serde_json::from_slice(&output.stdout).unwrap();
    let paths: Vec<_> = check["problems"].as_array().unwrap().iter().map(|found| &found["path"]).collect();
    assert_eq!(paths, ["bad.md", "worse.md"]);
    assert_eq!(keys(&check["findings"]), ["bad", "good", "worse"]);
    assert_eq!(check["findings"][0]["reasons"][0]["reason"], "unreadable");
}

/// Scenario: asking: A search meets a fact that cannot be read
#[test]
fn answers_go_around_a_bad_note() {
    let folder = vault_with_bad_notes();
    let here = folder.path();
    let found = json(here, &["find", "1"]);
    assert_eq!((&found["total"], keys(&found["unreadable"])), (&json!(1), vec!["bad", "worse"]));
    let next = json(here, &["find", "--after", "a"]);
    assert_eq!(
        (&next["total"], &next["unreadable"]),
        (&json!(1), &Value::Null),
        "only the first page says it"
    );
    assert_eq!(keys(&json(here, &["explain", "good"])["unreadable"]), ["bad", "worse"]);
    assert_eq!(keys(&json(here, &["due"])["findings"]), ["bad", "good", "worse"]);
    for args in [&["find", "nothing"][..], &["find", "1"], &["explain", "good"], &["due"]] {
        let text = out(&run(here, args));
        assert!(text.contains("worse") && text.contains("bad.md:3") && text.contains("2026-12-25"), "{text}");
    }
}

/// Scenario: asking: The bad fact itself is asked for
#[test]
fn a_bad_note_is_not_a_missing_fact() {
    let folder = vault_with_bad_notes();
    for args in [["get", "bad"], ["explain", "bad"]] {
        let output = run(folder.path(), &[&args[..], &["--json"]].concat());
        let refused: Value = serde_json::from_slice(&output.stderr).unwrap();
        assert_eq!((code(&output), &refused["code"]), (2, &json!("unreadable")), "{refused}");
        assert!(refused["message"].as_str().unwrap().contains("bad.md:3"), "{refused}");
    }
}

/// A move writes nothing but the page, so a damaged note elsewhere is no reason to refuse it.
#[test]
fn a_move_needs_only_its_own_note() {
    let folder = vault_with_bad_notes();
    let refused = run(folder.path(), &["mv", "bad", "worst", "--json"]);
    let refused: Value = serde_json::from_slice(&refused.stderr).unwrap();
    assert_eq!(refused["code"], "unreadable", "{refused}");
    let bad = fs::read(folder.path().join("notes/bad.md")).unwrap();
    json(folder.path(), &["mv", "good", "better"]);
    assert!(folder.path().join("notes/better.md").exists() && !folder.path().join("notes/good.md").exists());
    assert_eq!(fs::read(folder.path().join("notes/bad.md")).unwrap(), bad);
}

/// Scenario: asking: A public view meets a fact that cannot be read
#[test]
fn a_public_view_does_not_name_a_bad_note() {
    let folder = vault_with_bad_notes();
    for args in [&["find"][..], &["get", "bad"], &["explain", "good"], &["check"]] {
        let output = run(folder.path(), &[args, &["--public-by", "2020-01-01"]].concat());
        let said = out(&output) + &err(&output);
        assert_eq!(code(&output), 2, "{args:?}: {said}");
        assert!(
            said.contains("factkeep check") && !said.contains("bad") && !said.contains("worse"),
            "{said}"
        );
    }
}

/// Scenario: command-line: A project cannot be started
#[test]
fn a_failed_init_leaves_nothing() {
    let folder = folder();
    let output = run(folder.path(), &["init", "--store", "vault://./deep/notes"]);
    assert_eq!(code(&output), 2);
    assert!(err(&output).contains("git init"), "{}", err(&output));
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
}

/// Scenario: command-line: The vault says where its days end
#[test]
fn a_day_counts_where_the_vault_is() {
    let folder = folder();
    let here = folder.path();
    git(here, &["init", "--quiet"]);
    json(here, &["init", "--store", "vault://./notes"]);
    fs::write(here.join("notes/factkeep.toml"), "utc_offset = \"+07:00\"\n").unwrap();
    json(here, &["add", "rent", "--value", "9", "--kind", "asserted", "--due", "2027-03-01"]);
    let note = fs::read_to_string(here.join("notes/rent.md")).unwrap();
    assert!(note.contains("due: 2027-03-01\n"), "{note}");
    assert_eq!(json(here, &["get", "rent"])["facts"][0]["fact"]["due"], "2027-03-01T16:59:59.999Z");
}

/// A batch takes the same dates as the options do.
#[test]
fn a_batch_takes_plain_days() {
    let folder = folder();
    let here = folder.path();
    json(here, &["init", "--store", "sqlite://facts.db"]);
    fs::write(here.join(".factkeep.toml"), "store = \"sqlite://facts.db\"\nutc_offset = \"+07:00\"\n")
        .unwrap();
    let apply = |set: Value| {
        fs::write(here.join("batch.json"), json!([{"key": "rent", "set": set}]).to_string()).unwrap();
        run(here, &["--json", "apply", "batch.json"])
    };
    let days = json!({"from": "2027-01-01", "until": "2027-01-31T10:00:00Z"});
    let output = apply(json!({"value": 9, "kind": "asserted", "due": "2027-03-01",
        "public_at": "2026-04-06", "valid": days}));
    assert_eq!(code(&output), 0, "{}", err(&output));
    let fact = json(here, &["get", "rent"])["facts"][0]["fact"].clone();
    assert_eq!(fact["due"], "2027-03-01T16:59:59.999Z");
    assert_eq!(fact["public_at"], "2026-04-06T16:59:59.999Z");
    assert_eq!(fact["valid"], json!({"from": "2026-12-31T17:00:00Z", "until": "2027-01-31T10:00:00Z"}));
    for wrong in [json!("2027-02-30"), json!("soon"), json!("T"), json!(5)] {
        let output = apply(json!({"value": 9, "kind": "asserted", "due": wrong}));
        assert_eq!(code(&output), 2, "{wrong}");
    }
}

fn run_with(folder: &Path, variables: &[(&str, &str)], args: &[&str]) -> Output {
    let all = [&["--json", "--store", "sqlite://facts.db"], args].concat();
    command(folder, &all).envs(variables.iter().copied()).output().unwrap()
}

/// Scenario: command-line: An agent writes without naming itself
#[test]
fn the_environment_names_the_author() {
    let folder = folder();
    let here = folder.path();
    json(here, &["init", "--store", "sqlite://facts.db"]);
    let add = |key, variables: &[(&str, &str)]| {
        let output = run_with(here, variables, &["add", key, "--value", "1", "--kind", "asserted"]);
        assert_eq!(code(&output), 0, "{}", err(&output));
        json(here, &["get", key])["facts"][0]["by"].clone()
    };
    let found = [("AI_AGENT", "some-agent"), ("CLAUDE_CODE_SESSION_ID", "s1")];
    assert_eq!(add("a", &found), json!({"agent": "some-agent", "session": "s1"}));
    let given = [("AI_AGENT", "some-agent"), ("FACTKEEP_AGENT", "importer"), ("FACTKEEP_PERSON", "Ana")];
    assert_eq!(add("b", &given), json!({"agent": "importer", "person": "Ana"}));
    assert_eq!(add("c", &[("AI_AGENT", "a\nb"), ("FACTKEEP_AGENT", "")]), Value::Null);
    let text = out(&run(here, &["history", "b"]));
    assert!(text.contains("importer") && text.contains("Ana"), "{text}");
}

/// Scenario: command-line: A given name cannot be used
#[test]
fn a_wrong_name_is_refused() {
    let folder = folder();
    let here = folder.path();
    json(here, &["init", "--store", "sqlite://facts.db"]);
    let wrong = [("FACTKEEP_AGENT", "a\nb")];
    let output = run_with(here, &wrong, &["add", "a", "--value", "1", "--kind", "asserted"]);
    assert_eq!(code(&output), 2);
    assert!(err(&output).contains("FACTKEEP_AGENT"), "{}", err(&output));
    assert_eq!(json(here, &["find"])["total"], 0);
}

/// Scenario: asking: The facts of one agent are wanted
#[test]
fn facts_are_found_by_their_author() {
    let folder = folder();
    let here = folder.path();
    json(here, &["init", "--store", "sqlite://facts.db"]);
    for (agent, args) in [
        ("importer", &["add", "a", "--value", "1", "--kind", "asserted"][..]),
        ("importer", &["add", "b", "--value", "1", "--kind", "asserted"]),
        ("Chécker 2", &["set", "b", "--saw", "1", "--value", "2"]),
    ] {
        assert_eq!(code(&run_with(here, &[("FACTKEEP_AGENT", agent)], args)), 0);
    }
    let by = |name| {
        let found = json(here, &["find", "--by", name]);
        found["facts"].as_array().unwrap().iter().map(|fact| fact["key"].clone()).collect::<Vec<_>>()
    };
    assert_eq!((by("import"), by("checker"), by("nobody")), (vec![json!("a")], vec![json!("b")], vec![]));
}

/// Every step is its own process, so this shows that facts last, over any address.
fn a_project_from_start_to_finish(address: &str) {
    let folder = folder();
    let here = folder.path();
    if address.starts_with("vault") {
        git(here, &["init", "--quiet"]);
    }
    json(here, &["init", "--store", address]);
    assert!(here.join(".factkeep.toml").is_file());
    assert_eq!(json(here, &["find"])["total"], 0);

    let spend = ["add", "team/spend", "--value", "100", "--kind", "observed", "--status", "supported"];
    json(here, &[&spend[..], &["--source", "ledger", "--quote", "EUR 100"]].concat());
    let pace = ["add", "team/pace", "--value", "50", "--kind", "derived", "--status", "supported"];
    json(here, &[&pace[..], &["--rests-on", "team/spend"]].concat());
    assert_eq!(code(&run(here, &["check"])), 0, "{}", out(&run(here, &["check"])));

    let more = ["set", "team/spend", "--saw", "1", "--value", "120"];
    json(here, &[&more[..], &["--source", "ledger", "--quote", "EUR 120"]].concat());
    let late = run(here, &["set", "team/spend", "--saw", "1", "--value", "130", "--json"]);
    let refused: Value = serde_json::from_slice(&late.stderr).unwrap();
    assert_eq!((code(&late), &refused["code"]), (2, &json!("conflict")));
    assert_eq!(refused["current"]["fact"]["value"], 120);
    let check = run(here, &["check", "--json"]);
    assert_eq!(code(&check), 1);
    let check: Value = serde_json::from_slice(&check.stdout).unwrap();
    assert_eq!(check["findings"][0]["reasons"][0]["sources"], json!(["team/spend"]));

    let explained = json(here, &["explain", "team/pace"]);
    assert_eq!(explained["rests_on"][0]["fact"]["value"], 100);
    json(here, &["link", "team/pace", "team/spend"]);
    json(here, &["mv", "team/spend", "costs/spend"]);
    assert_eq!(code(&run(here, &["check"])), 0, "{}", out(&run(here, &["check"])));
    assert_eq!(json(here, &["history", "team/spend"])["versions"].as_array().unwrap().len(), 2);

    let batch = here.join("batch.json");
    fs::write(&batch, r#"[{"key": "team/days", "set": {"value": 30, "kind": "asserted"}}]"#).unwrap();
    json(here, &["apply", "batch.json"]);
    assert_eq!(json(here, &["find", "--status", "proposed"])["facts"][0]["key"], "team/days");
    assert_eq!(json(here, &["find", "--as-of", "2020-01-01"])["total"], 0);
    assert_eq!(json(here, &["find", "--public-by", "2020-01-01"])["total"], 0);
}

#[test]
fn a_project_in_sqlite() {
    a_project_from_start_to_finish("sqlite://facts.db");
}

#[test]
fn a_project_in_a_vault() {
    a_project_from_start_to_finish("vault://./knowledge");
}

/// Scenario: review: Someone reads what was approved
/// Scenario: review: Someone reads what was refused
#[test]
fn deciding_an_older_version_again_hides_no_decision() {
    for (newest, older, act) in [
        (&["refuse", "price", "Wrong.", "--saw", "2"][..], &["approve", "price", "--saw", "1"][..], "refuse"),
        (&["approve", "price", "--saw", "2"], &["refuse", "price", "Old.", "--saw", "1"], "approve"),
    ] {
        let folder = folder();
        let here = folder.path();
        let ana = |args: &[&str]| {
            let output = run_with(here, &[("FACTKEEP_PERSON", "ana")], args);
            assert_eq!(code(&output), 0, "{args:?}: {}", err(&output));
        };
        json(here, &["init", "--store", "sqlite://facts.db"]);
        ana(&["add", "price", "--value", "1", "--kind", "asserted"]);
        ana(&["set", "price", "--saw", "1", "--value", "2"]);
        ana(newest);
        let answers = || {
            let check: Value = serde_json::from_slice(&run(here, &["check", "--json"]).stdout).unwrap();
            [
                json(here, &["get", "price"])["facts"][0].clone(),
                json(here, &["find", "price"])["facts"][0].clone(),
                json(here, &["explain", "price"])["fact"].clone(),
                check,
            ]
        };
        let before = answers();
        assert_eq!(before[0]["decision"]["act"], act, "{}", before[0]);
        assert_eq!(before[3].to_string().contains("Wrong."), act == "refuse", "{}", before[3]);
        ana(older);
        assert_eq!(answers(), before);
    }
}

/// Scenario: review: There is nothing to check
#[test]
fn an_empty_check_does_not_look_clean() {
    let folder = folder();
    let here = folder.path();
    json(here, &["init", "--store", "sqlite://facts.db"]);
    let empty = |args: &[&str]| {
        let output = run(here, args);
        assert_eq!(code(&output), 0, "{}", err(&output));
        assert!(out(&output).contains("no facts here"), "{args:?}: {}", out(&output));
        assert!(!out(&output).contains("nothing needs attention"), "{args:?}: {}", out(&output));
        assert_eq!(json(here, args)["checked"], 0, "{args:?}");
    };
    empty(&["check"]);
    json(here, &["add", "team/spend", "--value", "1", "--kind", "asserted", "--status", "supported"]);
    empty(&["check", "other"]);
    empty(&["check", "--as-of", "2026-01-01"]);
}

/// Scenario: review: Sound facts are checked
#[test]
fn a_clean_check_says_how_much_it_looked_at() {
    let folder = folder();
    let here = folder.path();
    json(here, &["init", "--store", "sqlite://facts.db"]);
    for (key, status) in [("team/spend", "supported"), ("team/old", "wrong"), ("other", "supported")] {
        json(here, &["add", key, "--value", "1", "--kind", "asserted", "--status", status]);
    }
    assert_eq!(out(&run(here, &["check", "team"])), "nothing needs attention\n");
    assert_eq!(json(here, &["check", "team"])["checked"], 2);
    assert_eq!(json(here, &["check"])["checked"], 3);
}

/// Scenario: review: There is nothing to check
#[test]
fn a_check_of_plain_pages_does_not_look_clean() {
    let folder = folder();
    let here = folder.path();
    let git = Command::new("git").args(["init", "-q"]).current_dir(here).status().unwrap();
    assert!(git.success());
    fs::write(here.join("page.md"), "# A page\n").unwrap();
    let said = |args: &[&str]| out(&run(here, args));
    assert!(said(&["check", "--store", "vault://."]).contains("no facts here"));
    // A problem in a page does not show that any fact was looked at.
    fs::write(here.join("page.md"), "# A page\n\n[[nowhere]]\n").unwrap();
    let text = said(&["check", "--store", "vault://."]);
    assert!(text.contains("nowhere") && text.contains("no facts here"), "{text}");
    // A fact that cannot be read is one all the same.
    fs::write(here.join("page.md"), "---\nstatus: supported\ndue: soon\n---\n# Bad\n").unwrap();
    let text = said(&["check", "--store", "vault://."]);
    assert!(text.contains("soon") && !text.contains("no facts here"), "{text}");
}

/// A folder whose store has a table and pages. The two ways to keep facts must give the same files.
fn with_files(store: &str) -> TempDir {
    let folder = folder();
    let here = folder.path();
    git(here, &["init", "--quiet"]);
    assert_eq!(code(&run(here, &["init", "--store", store])), 0);
    let mut settings = fs::read_to_string(here.join(".factkeep.toml")).unwrap();
    settings += "[[surface]]\npath = \"out/all.csv\"\n[[surface]]\npath = \"out/pages\"\nscope = \"price\"\n";
    fs::write(here.join(".factkeep.toml"), settings).unwrap();
    folder
}

/// Scenario: file-surface: Two programs write at once
#[test]
fn programs_that_write_at_once_leave_complete_files() {
    for store in ["sqlite://facts.db", "vault://./notes"] {
        let folder = with_files(store);
        let here = folder.path();
        let keys: Vec<String> = (0..12).map(|number| format!("price/p{number}")).collect();
        let add = |key: &String| {
            command(here, &["add", key, "--value", "1", "--kind", "asserted"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap()
        };
        let mut running: Vec<_> = keys.iter().map(add).collect();
        let done: Vec<bool> = running.iter_mut().map(|one| one.wait().unwrap().success()).collect();
        assert!(done.iter().any(|done| *done), "{store}");
        let (table, page) = (
            fs::read_to_string(here.join("out/all.csv")),
            fs::read_to_string(here.join("out/pages/price.md")),
        );
        let (table, page) = (table.unwrap(), page.unwrap());
        for (key, done) in keys.iter().zip(done) {
            assert_eq!(table.contains(&format!("{key},")), done, "{store}: {key}\n{table}");
            assert_eq!(page.contains(&format!("- {key}:")), done, "{store}: {key}\n{page}");
        }
        assert_eq!(out(&run(here, &["build"])), "every list and file is up to date\n", "{store}");
    }
}

/// Scenario: file-surface: Two programs write at once
#[test]
fn whoever_makes_the_files_last_shows_every_fact() {
    for store in ["sqlite://facts.db", "vault://./notes"] {
        let folder = with_files(store);
        let here = folder.path();
        json(here, &["add", "price/a", "--value", "1", "--kind", "asserted"]);
        let lock = fs::File::options().write(true).open(here.join(".factkeep.lock")).unwrap();
        lock.lock().unwrap();
        // Both facts are stored while neither program can make files. Then they do so in any order.
        let writers = ["price/b", "price/c"].map(|key| {
            let mut add = command(here, &["add", key, "--value", "1", "--kind", "asserted"]);
            let writer = add.stdout(Stdio::null()).spawn().unwrap();
            while code(&run(here, &["get", key])) != 0 {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            writer
        });
        assert!(!fs::read_to_string(here.join("out/all.csv")).unwrap().contains("price/b"));
        lock.unlock().unwrap();
        for mut writer in writers {
            assert!(writer.wait().unwrap().success());
        }
        let table = fs::read_to_string(here.join("out/all.csv")).unwrap();
        assert!(
            ["price/a,", "price/b,", "price/c,"].iter().all(|key| table.contains(key)),
            "{store}: {table}"
        );
        assert_eq!(code(&run(here, &["check"])), 1, "only because the facts are proposed");
        assert_eq!(out(&run(here, &["build"])), "every list and file is up to date\n");
    }
}

/// Scenario: file-surface: Another store is asked
#[test]
fn a_store_named_by_hand_makes_no_files() {
    let folder = with_files("sqlite://facts.db");
    let here = folder.path();
    assert_eq!(code(&run(here, &["add", "mine", "--value", "1", "--kind", "asserted"])), 0);
    let before = fs::read_to_string(here.join("out/all.csv")).unwrap();
    fs::create_dir(here.join("else")).unwrap();
    run(&here.join("else"), &["init", "--store", "sqlite://other.db"]);
    let other = ["--store", "sqlite://else/other.db", "add", "foreign", "--value", "1", "--kind", "asserted"];
    assert_eq!(code(&run(here, &other)), 0);
    let mut named = command(here, &["add", "foreign-too", "--value", "1", "--kind", "asserted"]);
    assert_eq!(code(&named.env("FACTKEEP_STORE", "sqlite://else/other.db").output().unwrap()), 0);
    assert_eq!(fs::read_to_string(here.join("out/all.csv")).unwrap(), before);
}

/// Scenario: file-surface: Someone edits a made file
#[test]
fn commands_name_a_file_that_was_edited() {
    let folder = with_files("sqlite://facts.db");
    let here = folder.path();
    let batch = r#"[{"key": "price/a", "set": {"value": 1, "kind": "asserted", "status": "supported"}}]"#;
    fs::write(here.join("batch.json"), batch).unwrap();
    assert_eq!(out(&run(here, &["apply", "batch.json"])), "price/a  version 1  written\n");
    assert!(fs::read_to_string(here.join("out/pages/price.md")).unwrap().contains("- price/a: 1 (v1)"));
    assert_eq!(code(&run(here, &["check"])), 0);

    fs::write(here.join("out/all.csv"), "mine").unwrap();
    let set = run(here, &["set", "price/a", "--saw", "1", "--value", "2"]);
    assert_eq!(code(&set), 0, "the fact is stored");
    assert!(
        out(&set).contains("warning: the facts are stored") && out(&set).contains("out/all.csv"),
        "{}",
        out(&set)
    );
    for args in [&["check"][..], &["build"], &["build", "--dry-run"]] {
        let named = run(here, args);
        assert_eq!(code(&named), 1, "{args:?}");
        assert!(out(&named).contains("out/all.csv  was changed by hand"), "{}", out(&named));
    }
    assert_eq!(
        json(here, &["set", "price/a", "--saw", "2", "--value", "3"])["warnings"].as_array().unwrap().len(),
        1
    );
    // A past view has no files, so it says nothing of them.
    assert_eq!(code(&run(here, &["check", "--as-of", "2020-01-01"])), 0);
}

/// Scenario: command-line: A command uses a reserved name
#[test]
fn every_command_keeps_reserved_names_free() {
    for store in ["vault://./notes", "sqlite://./facts.db"] {
        let folder = folder();
        let here = folder.path();
        git(here, &["init", "--quiet"]);
        json(here, &["init", "--store", store]);
        json(here, &["add", "spend", "--value", "1", "--kind", "asserted"]);
        let batch =
            |key: &str, value: &Value| json!([{"key": key, "set": {"value": value, "kind": "asserted"}}]);
        let later = json!({"_later": 1});
        fs::write(here.join("value.json"), batch("a", &later).to_string()).unwrap();
        fs::write(here.join("key.json"), batch("sys/later/a", &json!(1)).to_string()).unwrap();
        let before = json(here, &["find"]);
        let later = later.to_string();
        for args in [
            &["add", "a", "--value", &later, "--kind", "asserted"][..],
            &["add", "sys/later/a", "--value", "1", "--kind", "asserted"],
            &["set", "spend", "--saw", "1", "--value", &later],
            &["apply", "value.json"],
            &["apply", "key.json"],
            &["mv", "spend", "sys/later/a"],
            &["mv", "spend", "sys/reviews/a"],
        ] {
            for extra in [&["--json"][..], &["--json", "--dry-run"]] {
                let output = run(here, &[args, extra].concat());
                assert_eq!(code(&output), 2, "{store} {args:?} {extra:?}: {}", out(&output));
                let refused: Value = serde_json::from_slice(&output.stderr).unwrap();
                let message = refused["message"].as_str().unwrap();
                assert_eq!(refused["code"], "invalid", "{message}");
                assert!(message.contains("reserved for Factkeep"), "{message}");
                assert!(message.contains("use a ") || message.contains("add a new one"), "{message}");
            }
        }
        assert_eq!(json(here, &["find"]), before);
    }
}

/// Scenario: command-line: A vault already has a folder sys
#[test]
fn a_vault_with_a_folder_sys_can_be_used() {
    let folder = folder();
    let here = folder.path();
    git(here, &["init", "--quiet"]);
    json(here, &["init", "--store", "vault://./notes"]);
    json(here, &["add", "spend", "--value", "1", "--kind", "asserted", "--status", "supported"]);
    fs::create_dir_all(here.join("notes/sys/notes")).unwrap();
    let note = "---\nstatus: supported\nvalue: 2\nrests_on: [\"[[spend]]\"]\n---\n# Twice\n";
    fs::write(here.join("notes/sys/notes/a.md"), note).unwrap();
    git(here, &["add", "."]);
    git(here, &["commit", "--quiet", "-m", "A note"]);

    assert_eq!(json(here, &["find", "--scope", "sys"])["total"], 1);
    assert_eq!(json(here, &["get", "sys/notes/a"])["facts"][0]["fact"]["value"], 2);
    json(here, &["explain", "sys/notes/a"]);
    assert_eq!(code(&run(here, &["check"])), 0);
    let file = here.join("notes/sys/notes/a.md");
    let head = || said_by_git(here, &["rev-parse", "HEAD"]);
    let before = head();
    json(here, &["mv", "spend", "costs", "--dry-run"]);
    assert_eq!(head(), before);
    json(here, &["mv", "spend", "costs"]);
    assert_eq!(fs::read(&file).unwrap(), note.as_bytes());
    // All that Git has since then: the note is in none of it, and nothing waits for a commit.
    let touched = said_by_git(here, &["diff", "--name-only", "--no-renames", before.trim(), "HEAD"]);
    assert!(touched.contains("notes/costs.md") && !touched.contains("sys"), "{touched}");
    let commits =
        said_by_git(here, &["log", "--format=", "--name-only", &format!("{}..HEAD", before.trim())]);
    assert!(!commits.contains("sys/notes"), "{commits}");
    assert_eq!(said_by_git(here, &["status", "--porcelain", "--", "notes"]), "");
    assert_eq!(code(&run(here, &["check"])), 0, "a move makes nothing stale");
    json(here, &["set", "costs", "--saw", "1", "--value", "5"]);
    assert_eq!(fs::read(&file).unwrap(), note.as_bytes());
    let check: Value = serde_json::from_slice(&run(here, &["check", "--json"]).stdout).unwrap();
    assert_eq!(keys(&check["findings"]), ["sys/notes/a"]);
}

/// A store that holds a fact with a due date for each key.
fn holding(keys: &[&str]) -> TempDir {
    let folder = folder();
    json(folder.path(), &["init", "--store", "sqlite://facts.db"]);
    if keys.is_empty() {
        return folder;
    }
    let set = json!({"value": 1, "kind": "asserted", "due": "2020-01-01"});
    let batch: Vec<Value> = keys.iter().map(|key| json!({"key": key, "set": set})).collect();
    fs::write(folder.path().join("batch.json"), json!(batch).to_string()).unwrap();
    json(folder.path(), &["apply", "batch.json"]);
    folder
}

/// Scenario: asking: Everything is wanted
#[test]
fn get_without_a_key_gives_everything() {
    let folder = holding(&["b", "a/c"]);
    let all = json(folder.path(), &["get"]);
    let typed = json(folder.path(), &["get", "a/c", "b"]);
    assert_eq!(typed.as_object().unwrap().keys().collect::<Vec<_>>(), ["facts", "missing"]);
    assert_eq!(all, json!({"facts": typed["facts"], "missing": [], "total": 2}));
    assert_eq!(keys(&all["facts"]), ["a/c", "b"]);
    assert!(out(&run(folder.path(), &["get"])).ends_with("\n\n2 facts\n"));
    assert!(!out(&run(folder.path(), &["get", "b"])).contains("1 fact"));
    assert_eq!(json(folder.path(), &["get", "--as-of", "2020-01-01"])["facts"], json!([]));
    assert_eq!(json(holding(&[]).path(), &["get"]), json!({"facts": [], "missing": [], "total": 0}));
    assert_eq!(out(&run(holding(&[]).path(), &["get"])), "no facts found\n");
}

/// Scenario: asking: A folder of keys is wanted
#[test]
fn a_slash_means_everything_below() {
    let folder = holding(&["birch/price", "birch/seats", "birchwood"]);
    let here = folder.path();
    let two = ["birch/price", "birch/seats"];
    assert_eq!(keys(&json(here, &["get", "birch/"])["facts"]), two);
    assert_eq!(keys(&json(here, &["find", "--scope", "birch/"])["facts"]), two);
    assert_eq!(keys(&json(here, &["due", "birch/"])["findings"]), two);
    let check = run(here, &["check", "birch/", "--json"]);
    assert_eq!(keys(&serde_json::from_slice::<Value>(&check.stdout).unwrap()["findings"]), two);
    for wrong in ["/", "birch//", "/birch/", "Birch/"] {
        for args in [["get", wrong], ["check", wrong]] {
            let output = run(here, &args);
            assert!(
                code(&output) == 2 && err(&output).contains("is not a key"),
                "{args:?}: {}",
                err(&output)
            );
        }
    }
    for one in ["explain", "history"] {
        assert_eq!(code(&run(here, &[one, "birch/"])), 2, "{one} takes one fact");
    }
}

/// Scenario: asking: A folder overlaps with a key
#[test]
fn a_folder_and_a_key_give_each_fact_once() {
    let folder = holding(&["a/b", "a/c", "ab", "d"]);
    let here = folder.path();
    let some = json(here, &["get", "d", "a/c", "a/", "a/x", "no/"]);
    assert_eq!(keys(&some["facts"]), ["d", "a/c", "a/b"]);
    assert_eq!((&some["missing"], &some["total"]), (&json!(["a/x", "no/"]), &json!(3)));
    let text = out(&run(here, &["get", "a/", "no/"]));
    assert!(text.contains("no/  not in this view"), "{text}");
    // A key after its folder is not missing, and `ab` is not below `a`.
    let some = json(here, &["get", "a/", "a/b", "ab/"]);
    assert_eq!((keys(&some["facts"]), &some["missing"]), (vec!["a/b", "a/c", "ab"], &json!([])));
    let some = json(here, &["get", "a/", "d"]);
    assert_eq!(keys(&some["facts"]), ["a/b", "a/c", "d"]);
    let nothing = run(here, &["get", "no/", "--json"]);
    let error: Value = serde_json::from_slice(&nothing.stderr).unwrap();
    assert_eq!((code(&nothing), &error["code"]), (2, &json!("not_found")));
}

/// Scenario: asking: A folder holds too many facts
#[test]
fn a_large_folder_is_never_cut_off() {
    let names: Vec<String> = (10..61).map(|number| format!("many/n{number}")).collect();
    let folder = holding(&names.iter().map(String::as_str).collect::<Vec<_>>());
    let here = folder.path();
    for (args, command) in
        [(&["get", "many/"][..], "factkeep find --scope many"), (&["get"], "factkeep find`")]
    {
        let refused = run(here, args);
        assert!(code(&refused) == 2 && out(&refused).is_empty());
        assert!(err(&refused).contains(command) && err(&refused).contains("51"), "{}", err(&refused));
    }
    let listed = json(here, &["find", "--scope", "many"]);
    assert_eq!((&listed["total"], &listed["next"]), (&json!(51), &json!("many/n59")));
    // Keys that someone typed out are not a surprise.
    let typed: Vec<&str> = ["get"].into_iter().chain(names.iter().map(String::as_str)).collect();
    assert_eq!(json(here, &typed)["facts"].as_array().unwrap().len(), 51);
}

/// Scenario: asking: A folder holds a fact that cannot be read
#[test]
fn a_folder_names_what_it_cannot_read() {
    let folder = vault_with_bad_notes();
    let here = folder.path();
    let all = json(here, &["get"]);
    assert_eq!((keys(&all["facts"]), keys(&all["unreadable"])), (vec!["good"], vec!["bad", "worse"]));
    assert!(out(&run(here, &["get"])).contains("bad.md"));
    for args in [&["get", "bad"][..], &["get", "good", "bad"], &["get", "bad", "good/"]] {
        let refused = run(here, args);
        assert!(code(&refused) == 2 && err(&refused).contains("bad.md"), "{args:?}: {}", err(&refused));
    }
}

fn help_json(folder: &Path, args: &[&str]) -> Value {
    let output = run(folder, args);
    assert_eq!((code(&output), err(&output)), (0, String::new()));
    serde_json::from_slice(&output.stdout).unwrap()
}

/// Scenario: command-line: The help is asked for in JSON
#[test]
fn help_is_json_too() {
    let here = folder();
    for (args, plain) in [
        (&["--help", "--json"][..], &["--help"][..]),
        (&["add", "--help", "--json"], &["add", "--help"]),
        (&["--json", "help", "add"], &["help", "add"]),
    ] {
        let text = out(&run(here.path(), plain));
        assert_eq!(help_json(here.path(), args), json!({"help": text}), "{args:?}");
    }
    assert_eq!(
        help_json(here.path(), &["--version", "--json"]),
        json!({"version": env!("CARGO_PKG_VERSION")})
    );
}

/// Scenario: command-line: An agent follows the help
#[cfg(unix)]
#[test]
fn every_example_in_the_help_works() {
    let folder = folder();
    let here = folder.path();
    git(here, &["init", "--quiet"]);
    let help = out(&run(here, &["--help"]));
    let examples: Vec<&str> =
        help.lines().map(str::trim_start).filter(|line| line.starts_with("factkeep ")).collect();
    assert!(examples.len() >= 8, "{help}");
    // The page shows reading first, but there is nothing to read before the first write.
    let (writes, reads): (Vec<&str>, Vec<&str>) = examples
        .into_iter()
        .partition(|line| ["add", "set", "apply"].contains(&line.split(' ').nth(1).unwrap()));
    json(here, &["init", "--store", "vault://./knowledge"]);
    let program = env!("CARGO_BIN_EXE_factkeep");
    let folder_of = Path::new(program).parent().unwrap().display().to_string();
    let batch = help.split_once("batch.json:\n").unwrap().1.split_once("\n\n").unwrap().0;
    fs::write(here.join("batch.json"), batch).unwrap();
    for line in writes.into_iter().chain(reads) {
        let mut shell = Command::new("sh");
        shell.args(["-c", line]).current_dir(here);
        shell.env("XDG_CONFIG_HOME", here).env("APPDATA", here);
        for name in ["AUTHOR", "COMMITTER"] {
            shell
                .env(format!("GIT_{name}_NAME"), "Test")
                .env(format!("GIT_{name}_EMAIL"), "test@example.com");
        }
        shell.env("PATH", format!("{folder_of}:{}", std::env::var("PATH").unwrap()));
        let output = shell.output().unwrap();
        let fine = code(&output) == 0 || (code(&output) == 1 && line.starts_with("factkeep check"));
        assert!(fine, "{line}: {}", err(&output));
    }
}

/// Scenario: command-line: An agent reads the help once
#[test]
fn the_help_is_short_and_whole() {
    let here = folder();
    let help = out(&run(here.path(), &["--help"]));
    // The owner approved 3,300 on 1 January 2027 for the canvas command.
    assert!(help.chars().count() < 3_300, "{} characters", help.chars().count());
    assert!(help.contains("canvas"), "the help names the canvas command");
    assert!(help.lines().all(|line| line.chars().count() <= 120), "{help}");
    let add = out(&run(here.path(), &["add", "--help"]));
    for list in add.split("[possible values: ").skip(1) {
        for word in list.split(']').next().unwrap().split(", ") {
            assert!(help.contains(word), "the help has no `{word}`");
        }
    }
    assert_eq!(out(&run(here.path(), &["help"])), help);
}
