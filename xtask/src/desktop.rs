//! The desktop app in `desktop/` is a workspace of its own, so the other steps do not see it.

use std::path::Path;
use std::process::Command;
use std::{fs, io};

use serde_json::Value;

use crate::{Finding, step};

const SETTINGS: &str = "desktop/tauri.conf.json";
const PACKAGE: &str = "desktop/Cargo.toml";
const MAIN: &str = "desktop/src/main.rs";

/// Whatever would let a page of a server reach the computer.
pub fn run(root: &Path) -> io::Result<Vec<Finding>> {
    if !root.join(PACKAGE).exists() {
        return Ok(Vec::new());
    }
    let mut found = rights(&fs::read_to_string(root.join(SETTINGS))?);
    found.extend(
        ["capabilities", "permissions"]
            .into_iter()
            .map(|folder| format!("desktop/{folder}"))
            .filter(|folder| root.join(folder).exists())
            .map(|folder| Finding::new(folder, "a file here can give a page a right", "delete it")),
    );
    if !fs::read_to_string(root.join(PACKAGE))?.contains("unsafe_code = \"forbid\"") {
        found.push(Finding::new(
            PACKAGE,
            "unsafe code is not forbidden",
            "ask the owner before you allow it",
        ));
    }
    found.extend(commands(&fs::read_to_string(root.join(MAIN))?));
    Ok(found)
}

fn rights(settings: &str) -> Vec<Finding> {
    let wrong = |problem: &str| {
        vec![Finding::new(SETTINGS, problem, "no page gets a right over the computer: take it out")]
    };
    let Ok(settings) = serde_json::from_str::<Value>(settings) else { return wrong("it is not JSON") };
    // Without this list, Tauri takes every file in `capabilities`.
    if settings["app"]["security"]["capabilities"] != Value::Array(Vec::new()) {
        return wrong("`capabilities` is not the empty list");
    }
    if settings["app"]["withGlobalTauri"] == Value::Bool(true) {
        return wrong("`withGlobalTauri` gives every page the calls of the shell");
    }
    Vec::new()
}

/// A command may be there only for a test.
fn commands(main: &str) -> Vec<Finding> {
    let lines: Vec<&str> = main.lines().map(str::trim).collect();
    let is_for_tests = |at: usize| at > 0 && lines[at - 1] == "#[cfg(feature = \"trial\")]";
    (0..lines.len())
        .filter(|at| lines[*at].contains("invoke_handler") && !is_for_tests(*at))
        .map(|at| {
            let fix = "do it in the shell, or put `#[cfg(feature = \"trial\")]` before it";
            Finding::new(format!("{MAIN}:{}", at + 1), "the shell has a command that a page could call", fix)
        })
        .collect()
}

/// Lints and tests the app. It gives why that was not done, if this computer cannot.
pub fn verify(root: &Path) -> Result<Option<&'static str>, String> {
    if !cfg!(target_os = "macos") {
        return Ok(Some("the desktop app is for macOS only"));
    }
    let known = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--locked", "--offline", "--manifest-path", PACKAGE])
        .current_dir(root)
        .output();
    if !known.is_ok_and(|known| known.status.success()) {
        return Ok(Some("the packages of Tauri are not on this computer"));
    }
    let run = |name: &str, what: &[&str], end: &[&str]| {
        let args = [what, &["--manifest-path", PACKAGE], end].concat();
        step(root, name, "cargo", &args)
    };
    run("desktop format", &["fmt", "--check"], &[])?;
    let all = ["--quiet", "--locked", "--offline", "--all-targets", "--all-features", "--", "-D", "warnings"];
    run("desktop lint", &["clippy"], &all)?;
    run("desktop tests", &["test"], &["--quiet", "--locked", "--offline"])?;
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::{commands, rights};

    #[test]
    fn a_right_for_a_page_is_found() {
        let app = |security: &str| format!("{{\"app\": {security}}}");
        assert!(rights(&app(r#"{"security": {"capabilities": []}}"#)).is_empty());
        for bad in [
            r#"{"security": {}}"#,
            r#"{"security": {"capabilities": ["main"]}}"#,
            r#"{"withGlobalTauri": true, "security": {"capabilities": []}}"#,
        ] {
            assert_eq!(rights(&app(bad)).len(), 1, "{bad}");
        }
        assert_eq!(rights("no").len(), 1);
    }

    #[test]
    fn a_command_is_only_for_a_test() {
        let line = "let app = app.invoke_handler(handler);";
        assert!(commands(&format!("#[cfg(feature = \"trial\")]\n{line}")).is_empty());
        assert_eq!(commands(&format!("let a = 1;\n{line}")).len(), 1);
    }
}
