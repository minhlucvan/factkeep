use std::io;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use crate::{Finding, notes};

/// Which crates each crate may use. This is the one home of the import rules.
const MAY_USE: &[(&str, &[&str])] = &[
    ("factkeep-contract", &["jiff", "schemars", "serde", "serde_json", "thiserror"]),
    // `toml_edit` changes the files of a kind and keeps the comments in them. It reads text and no file.
    ("factkeep-core", &["factkeep-contract", "pulldown-cmark", "similar", "toml_edit"]),
    ("factkeep-store-memory", &["factkeep-contract"]),
    ("factkeep-store-sqlite", &["factkeep-contract", "rusqlite", "serde_json"]),
    ("factkeep-store-vault", &["factkeep-contract", "serde", "serde_json", "toml"]),
    ("factkeep-store-remote", &["factkeep-contract", "rustls", "serde", "serde_json", "ureq"]),
    (
        "factkeep-app",
        &[
            "factkeep-contract",
            "factkeep-core",
            "factkeep-office",
            "factkeep-store-memory",
            "factkeep-store-remote",
            "factkeep-store-sqlite",
            "factkeep-store-vault",
            "serde",
            "serde_json",
            "sha2",
            "thiserror",
            "toml",
        ],
    ),
    (
        "factkeep-mcp",
        &[
            "factkeep-app",
            "factkeep-contract",
            "pollster",
            "rmcp",
            "schemars",
            "serde",
            "serde_json",
            "tokio",
        ],
    ),
    // `rustix` asks whether the window that a program waits for still runs.
    (
        "factkeep",
        &[
            "clap",
            "factkeep-app",
            "factkeep-contract",
            "factkeep-mcp",
            "factkeep-review",
            "factkeep-server",
            "factkeep-store-remote",
            "factkeep-sync",
            "factkeep-team",
            "pollster",
            "rustix",
            "serde",
            "serde_json",
            "tempfile",
        ],
    ),
    // `axum` has the routes and `hyper` with `hyper-util` the connections, with a time limit for slow headers.
    // `tokio-util` sends files without reading them whole. `sha2` and `getrandom` are for keys and files, and
    // `rusqlite` keeps the keys, which are no facts. `rustix` asks the system for enough open files.
    // `unicode-normalization` makes `zoe` from "Zoë": see D-names-in-every-alphabet-we-can.
    // `store-remote`'s `Forward` is the router's way to a provider: its TLS, its look at the address, and its stream.
    (
        "factkeep-server",
        &[
            "axum",
            "aws-lc-rs",
            "base64",
            "factkeep-app",
            "factkeep-contract",
            "factkeep-mcp",
            "factkeep-review",
            "factkeep-store-remote",
            "factkeep-store-sqlite",
            "factkeep-team",
            "getrandom",
            "hmac",
            "hyper",
            "hyper-util",
            "pollster",
            "rmcp",
            "rusqlite",
            "rustix",
            "schemars",
            "serde",
            "serde_json",
            "sha2",
            "tokio",
            "tokio-util",
            "unicode-normalization",
        ],
    ),
    (
        "factkeep-team",
        &[
            "base64",
            "factkeep-app",
            "factkeep-contract",
            "factkeep-core",
            "schemars",
            "serde",
            "serde_json",
            "sha2",
            "tempfile",
            "thiserror",
            "tokio",
        ],
    ),
    // It touches files of a person. `rustix` swaps two files in one step, so that no edit is lost.
    (
        "factkeep-sync",
        &[
            "base64",
            "factkeep-app",
            "factkeep-contract",
            "factkeep-core",
            "rustix",
            "serde",
            "serde_json",
            "sha2",
            "thiserror",
        ],
    ),
    (
        "factkeep-review",
        &[
            "base64",
            "factkeep-contract",
            "factkeep-core",
            "getrandom",
            "hmac",
            "pollster",
            "rustix",
            "schemars",
            "serde",
            "serde_json",
            "sha2",
            "similar",
            "thiserror",
        ],
    ),
    // It reads bytes from strangers, so it stays small and pure: see D-office-files-stay-whole.
    ("factkeep-office", &["factkeep-contract", "miniz_oxide", "thiserror"]),
    ("factkeep-conformance", &["factkeep-contract", "pollster", "schemars", "serde", "serde_json"]),
    // It writes a folder for tests, and knows nothing of Factkeep.
    ("factkeep-example", &[]),
    ("xtask", &["base64", "ed25519-dalek", "getrandom", "jiff", "serde", "serde_json", "sha2"]),
];

/// Extra crates allowed in tests only.
const MAY_USE_IN_TESTS: &[(&str, &[&str])] = &[
    ("factkeep-contract", &["factkeep-conformance"]),
    ("factkeep-core", &["serde_json"]),
    // To see that the check for keys finds one in a comment and in a chart.
    ("factkeep-office", &["factkeep-core"]),
    ("factkeep-store-memory", &["factkeep-conformance"]),
    ("factkeep-store-sqlite", &["factkeep-conformance", "tempfile"]),
    ("factkeep-store-vault", &["factkeep-conformance", "tempfile"]),
    (
        "factkeep-store-remote",
        &["factkeep-conformance", "factkeep-server", "factkeep-store-memory", "tempfile"],
    ),
    ("factkeep-app", &["pollster", "tempfile"]),
    // A test breaks the file of the keys with `rusqlite`, to see what a server says that cannot write there.
    ("factkeep", &["factkeep-conformance", "factkeep-example", "rusqlite"]),
    ("factkeep-example", &["tempfile"]),
    ("factkeep-review", &["factkeep-store-memory", "tempfile"]),
    (
        "factkeep-sync",
        // The invented Office files are made with it.
        &["factkeep-example", "factkeep-office", "factkeep-store-memory", "pollster", "tempfile"],
    ),
    (
        "factkeep-team",
        &[
            "factkeep-conformance",
            "factkeep-store-memory",
            "factkeep-store-sqlite",
            "factkeep-store-vault",
            "pollster",
            "rusqlite",
            "tempfile",
        ],
    ),
    ("xtask", &["tempfile"]),
];

const PURE: &[&str] = &["crates/contract/src", "crates/core/src", "crates/office/src"];
const IMPURE: &[&str] =
    &["std::fs", "std::net", "std::process", "std::env", "std::thread", "std::io", "SystemTime", "Instant"];

pub fn imports(root: &Path) -> io::Result<Vec<Finding>> {
    let output = Command::new("cargo")
        .args(["metadata", "--no-deps", "--format-version", "1", "--locked"])
        .current_dir(root)
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr).into_owned()));
    }
    Ok(judge(&serde_json::from_slice(&output.stdout)?))
}

fn judge(metadata: &Value) -> Vec<Finding> {
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let allowed = |table: &[(&str, &[&str])], name: &str, used: &str| {
        table.iter().any(|(owner, uses)| *owner == name && uses.contains(&used))
    };
    let mut findings = Vec::new();
    for package in list(&metadata["packages"]) {
        let name = text(&package["name"]);
        if !MAY_USE.iter().any(|(owner, _)| *owner == name) {
            findings.push(Finding::new(
                &name,
                "this crate has no import rule",
                "add it to MAY_USE in xtask/src/boundaries.rs, in the change that needs the crate",
            ));
            continue;
        }
        for dependency in list(&package["dependencies"]) {
            let used = text(&dependency["name"]);
            let in_tests = dependency["kind"] == "dev";
            if !allowed(MAY_USE, &name, &used) && !(in_tests && allowed(MAY_USE_IN_TESTS, &name, &used)) {
                findings.push(Finding::new(
                    &name,
                    format!("it may not use `{used}`"),
                    "move the code to a crate that may use it, or pass the result in as a plain value; \
                     widening the rule needs a decision note",
                ));
            }
        }
    }
    findings
}

pub fn purity(root: &Path) -> io::Result<Vec<Finding>> {
    let mut findings = Vec::new();
    for folder in PURE {
        for file in notes::files(&root.join(folder), "rs")? {
            let source = std::fs::read_to_string(&file)?;
            findings.extend(impure_lines(&source).into_iter().map(|(line, used)| {
                Finding::new(
                    format!("{}:{line}", notes::relative(root, &file)),
                    format!("`{used}` reaches outside the program"),
                    "do it in a store or an app, and pass the result in as an argument",
                )
            }));
        }
    }
    Ok(findings)
}

/// Comments are skipped, so explaining the rule never breaks it.
fn impure_lines(source: &str) -> Vec<(usize, &'static str)> {
    let mut found = Vec::new();
    for (index, line) in source.lines().enumerate() {
        let code = line.split("//").next().unwrap_or_default();
        found.extend(IMPURE.iter().filter(|name| code.contains(**name)).map(|name| (index + 1, *name)));
    }
    found
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn problems(name: &str, used: &str, kind: Value) -> usize {
        judge(&json!({"packages": [{"name": name, "dependencies": [{"name": used, "kind": kind}]}]})).len()
    }

    #[test]
    fn core_may_not_use_a_store() {
        assert_eq!(problems("factkeep-core", "factkeep-store-memory", Value::Null), 1);
        assert_eq!(problems("factkeep-core", "factkeep-contract", Value::Null), 0);
    }

    #[test]
    fn test_only_crates_stay_in_tests() {
        assert_eq!(problems("factkeep-store-memory", "factkeep-conformance", json!("dev")), 0);
        assert_eq!(problems("factkeep-store-memory", "factkeep-conformance", Value::Null), 1);
    }

    #[test]
    fn a_new_crate_needs_a_rule() {
        assert_eq!(problems("factkeep-mystery", "serde", Value::Null), 1);
    }

    #[test]
    fn purity_reads_code_and_not_comments() {
        assert_eq!(impure_lines("let a = 1;\nstd::fs::read(p);"), [(2, "std::fs")]);
        assert!(impure_lines("// never use std::fs here").is_empty());
    }
}
