//! The repository's own checks. `cargo xtask verify` runs everything a change must pass.

mod app;
mod boundaries;
mod checks;
mod desktop;
mod links;
mod notes;
mod routes;
mod scenarios;
mod update;
mod web;

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// One problem, where it is, and how to fix it.
#[derive(Debug, PartialEq, Eq)]
pub struct Finding {
    at: String,
    problem: String,
    fix: String,
}

impl Finding {
    fn new(at: impl Into<String>, problem: impl Into<String>, fix: impl Into<String>) -> Self {
        Self { at: at.into(), problem: problem.into(), fix: fix.into() }
    }
}

fn main() -> ExitCode {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let command = env::args().nth(1).unwrap_or_default();
    let done = match command.as_str() {
        "verify" => verify(&root),
        "check" => run_checks(&root),
        "app" if env::args().nth(2).as_deref() == Some("--check") => app::compare(&root),
        "app" => app::write(&root),
        "index" => notes::write_index(&root).map_err(|error| error.to_string()),
        "openapi" => step(
            &root,
            "openapi",
            "cargo",
            &[
                "test",
                "--quiet",
                "--package",
                "factkeep-server",
                "--lib",
                "--",
                "--ignored",
                "api::openapi::tests::write",
            ],
        ),
        "archive" => archive(&root, env::args().nth(2)),
        "update-key" => update::update_key_command(&root, env::args().skip(2).collect()),
        "release-manifest" => update::release_manifest_command(&root, env::args().skip(2).collect()),
        _ => {
            Err("usage: cargo xtask verify | check | app [--check] | index | openapi | archive <change> | update-key [--replace] [--key-file <path>] | release-manifest [--version <version>] [--dist <folder>] [--notes <file>] [--published-at <RFC 3339>]"
                .into())
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run_checks(root: &Path) -> Result<(), String> {
    let mut failed = 0;
    for check in checks::ALL {
        let findings = (check.run)(root).map_err(|error| format!("{} could not run: {error}", check.name))?;
        if findings.is_empty() {
            println!("ok    {:<12} does not prove: {}", check.name, check.blind_spot);
            continue;
        }
        failed += 1;
        println!("FAIL  {}: {}", check.name, check.why);
        for Finding { at, problem, fix } in findings {
            println!("  {at}\n    problem: {problem}\n    fix: {fix}");
        }
    }
    if failed == 0 { Ok(()) } else { Err(format!("{failed} checks failed")) }
}

fn verify(root: &Path) -> Result<(), String> {
    step(root, "format", "cargo", &["fmt", "--all", "--check"])?;
    step(
        root,
        "lint",
        "cargo",
        &["clippy", "--quiet", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"],
    )?;
    println!("== checks");
    run_checks(root)?;
    app::compare(root)?;
    step(root, "tests", "cargo", &["test", "--quiet", "--workspace", "--locked"])?;
    let left = desktop::verify(root)?;
    let openspec = root.join("node_modules/.bin/openspec");
    if !openspec.exists() {
        return Err(
            "== specs\nOpenSpec is not installed, so the specs were not checked: run `pnpm install`".into()
        );
    }
    let openspec = openspec.to_string_lossy();
    step(root, "specs", &openspec, &["validate", "--all", "--strict", "--no-interactive"])?;
    println!("not run: the walks of the packed desktop app, see desktop/tests/packed.rs");
    if let Some(why) = left {
        println!("not run: the lint and the tests of desktop/, because {why}");
    }
    println!("verify passed");
    Ok(())
}

/// Archives a change, but only once everything passes and its test runs are recorded.
fn archive(root: &Path, change: Option<String>) -> Result<(), String> {
    let change = change.ok_or("usage: cargo xtask archive <change>")?;
    let folder = root.join("knowledge/changes").join(&change);
    let record = folder.join("verification.md");
    let missing = notes::missing_runs(&std::fs::read_to_string(&record).unwrap_or_default());
    if !missing.is_empty() {
        return Err(format!("{}: fill in {} first", record.display(), missing.join(", ")));
    }
    let unnamed = notes::without_purpose(root, &folder).map_err(|error| error.to_string())?;
    if !unnamed.is_empty() {
        return Err(format!(
            "{}: say what the capability is for, under `## Purpose`, in at least 50 characters",
            unnamed.join(", ")
        ));
    }
    verify(root)?;
    let openspec = root.join("node_modules/.bin/openspec");
    step(root, "archive", &openspec.to_string_lossy(), &["archive", &change, "--yes"])?;
    notes::write_index(root).map_err(|error| error.to_string())?;
    verify(root)
}

fn step(root: &Path, name: &str, program: &str, args: &[&str]) -> Result<(), String> {
    println!("== {name}");
    let status = Command::new(program)
        .args(args)
        .current_dir(root)
        .env("OPENSPEC_TELEMETRY", "0")
        .status()
        .map_err(|error| format!("{name}: `{program}` did not start: {error}"))?;
    if status.success() { Ok(()) } else { Err(format!("{name} failed")) }
}
