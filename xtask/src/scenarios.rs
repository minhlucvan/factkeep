use std::collections::BTreeSet;
use std::io;
use std::path::Path;

use crate::{Finding, notes, web};

/// Every scenario in a living spec needs a test marked `/// Scenario: <capability>: <name>`, and the reverse.
/// A change that is still open may have tests before its spec is archived. It may also retire a requirement, if it
/// names it and gives a reason: the owner allowed that on 25 December 2026.
pub fn covered(root: &Path) -> io::Result<Vec<Finding>> {
    let mut living = specified(&root.join("knowledge/specs"))?;
    let mut known = living.clone();
    for folder in notes::folders(&root.join("knowledge/changes"))? {
        if folder.file_name().is_some_and(|name| name != "archive") {
            known.extend(specified(&folder.join("specs"))?);
            for scenario in retired(root, &folder.join("specs"))? {
                living.remove(&scenario);
            }
        }
    }
    let mut tested = BTreeSet::new();
    for file in notes::files(&root.join("crates"), "rs")? {
        tested.extend(marked(&std::fs::read_to_string(file)?));
    }
    // The build's own checks are tests too: a budget or a guard can be the test of a scenario.
    for file in notes::files(&root.join("xtask/src"), "rs")? {
        tested.extend(marked(&std::fs::read_to_string(file)?));
    }
    for test in web::tests(root)? {
        tested.extend(marked(&test));
    }
    // The shell and the repository's own commands keep promises too. Only their code and tests are read, never a
    // build folder that may stand beside them.
    for folder in ["desktop/src", "desktop/tests", "xtask/src", "xtask/tests"] {
        for file in notes::files(&root.join(folder), "rs")? {
            tested.extend(marked(&std::fs::read_to_string(file)?));
        }
    }
    Ok(compare(&living, &known, &tested))
}

fn specified(folder: &Path) -> io::Result<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    for file in notes::files(folder, "md")? {
        let capability = file.parent().map(|parent| notes::relative(folder, parent)).unwrap_or_default();
        found.extend(titles(&capability, &std::fs::read_to_string(&file)?));
    }
    Ok(found)
}

/// The scenarios of every living requirement that this change removes with a reason.
fn retired(root: &Path, change: &Path) -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    for file in notes::files(change, "md")? {
        let living = root.join("knowledge/specs").join(notes::relative(change, &file));
        let delta = std::fs::read_to_string(&file)?;
        let Some((_, removed)) = delta.split_once("## REMOVED Requirements\n") else { continue };
        let removed = removed.split("\n## ").next().unwrap_or_default();
        if !living.exists() {
            continue;
        }
        let capability = file.parent().map(|parent| notes::relative(change, parent)).unwrap_or_default();
        let living = std::fs::read_to_string(living)?;
        for (name, body) in requirements(removed) {
            let has_reason = body
                .lines()
                .any(|line| line.strip_prefix("**Reason**:").is_some_and(|reason| !reason.trim().is_empty()));
            if has_reason {
                let same = requirements(&living).into_iter().filter(|(living, _)| *living == name);
                found.extend(same.flat_map(|(_, body)| titles(&capability, body)));
            }
        }
    }
    Ok(found)
}

/// Each requirement's name and the text below it.
fn requirements(spec: &str) -> Vec<(&str, &str)> {
    let parts = spec.split("### Requirement:").skip(1);
    parts
        .map(|part| part.split_once('\n').unwrap_or((part, "")))
        .map(|(name, body)| (name.trim(), body))
        .collect()
}

fn titles(capability: &str, spec: &str) -> Vec<String> {
    spec.lines()
        .filter_map(|line| line.strip_prefix("#### Scenario:"))
        .map(|title| format!("{capability}: {}", title.trim()))
        .collect()
}

fn marked(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| line.trim().strip_prefix("/// Scenario:"))
        .map(|title| title.trim().to_owned())
        .collect()
}

fn compare(living: &BTreeSet<String>, known: &BTreeSet<String>, tested: &BTreeSet<String>) -> Vec<Finding> {
    let untested = living.difference(tested).map(|scenario| {
        Finding::new(
            format!("knowledge/specs, {scenario}"),
            "no test is marked with this scenario",
            format!("write the test and mark it `/// Scenario: {scenario}`"),
        )
    });
    let unspecified = tested.difference(known).map(|scenario| {
        Finding::new(
            format!("a test, {scenario}"),
            "a test names a scenario that no spec has",
            "use the scenario's exact name, or add the scenario through a change",
        )
    });
    untested.chain(unspecified).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn finds_an_untested_scenario_and_an_unknown_marker() {
        let living = set(&["store: A", "store: B"]);
        let found = compare(&living, &living, &set(&["store: A", "store: C"]));
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn an_open_change_may_have_tests_before_its_spec_is_archived() {
        assert!(compare(&set(&[]), &set(&["store: A"]), &set(&["store: A"])).is_empty());
    }

    #[test]
    fn reads_titles_and_markers() {
        assert_eq!(titles("store", "#### Scenario: One\n### Scenario: not one"), ["store: One"]);
        assert_eq!(marked("    /// Scenario: store: One\n// Scenario: store: Two"), ["store: One"]);
    }

    /// The browser part marks its tests in the same way.
    #[test]
    fn a_test_below_web_keeps_a_promise_too() {
        let root = std::env::temp_dir().join(format!("factkeep-web-tests-{}", std::process::id()));
        let write = |file: &str, text: &str| {
            let file = root.join(file);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        };
        write("knowledge/specs/web/spec.md", "#### Scenario: A\n\n#### Scenario: B\n\n#### Scenario: C\n");
        write("web/client/a.test.ts", "/// Scenario: web: A\n");
        write("web/design/b.test.tsx", "  /// Scenario: web: B\n");
        // Only a test keeps a promise, and nobody else's test does.
        write("web/client/c.ts", "/// Scenario: web: C\n");
        write("web/node_modules/x/c.test.ts", "/// Scenario: web: C\n");
        let found = covered(&root).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
        let found: Vec<_> = found.iter().map(|finding| &*finding.at).collect();
        assert_eq!(found, ["knowledge/specs, web: C"]);
    }

    /// The shell and the repository's own commands mark their tests in the same way.
    #[test]
    fn a_test_above_the_desktop_or_xtask_keeps_a_promise_too() {
        let root = std::env::temp_dir().join(format!("factkeep-desktop-tests-{}", std::process::id()));
        let write = |file: &str, text: &str| {
            let file = root.join(file);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        };
        write(
            "knowledge/specs/shell/spec.md",
            "#### Scenario: A\n\n#### Scenario: B\n\n#### Scenario: C\n\n#### Scenario: D\n",
        );
        write("desktop/src/update.rs", "/// Scenario: shell: A\n");
        write("desktop/tests/packed.rs", "  /// Scenario: shell: B\n");
        write("xtask/src/update.rs", "/// Scenario: shell: C\n");
        // A build folder beside them is not read, and neither is a marker in another kind of file.
        write("desktop/target/debug/x.rs", "/// Scenario: shell: D\n");
        write("desktop/src/notes.md", "/// Scenario: shell: D\n");
        let found = covered(&root).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
        let found: Vec<_> = found.iter().map(|finding| &*finding.at).collect();
        assert_eq!(found, ["knowledge/specs, shell: D"]);
    }

    /// A promise may go only when an open change names it and says why.
    #[test]
    fn a_change_may_retire_a_promise_with_a_reason() {
        let root = std::env::temp_dir().join(format!("factkeep-retire-{}", std::process::id()));
        let write = |file: &str, text: &str| {
            let file = root.join(file);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        };
        let untested = |delta: &str| {
            write("knowledge/changes/a/specs/store/spec.md", delta);
            covered(&root).unwrap().into_iter().map(|finding| finding.at).collect::<Vec<_>>()
        };
        write(
            "knowledge/specs/store/spec.md",
            "## Requirements\n\n### Requirement: Old\n#### Scenario: A\n\n### Requirement: Kept\n#### Scenario: B\n",
        );
        let both = ["knowledge/specs, store: A", "knowledge/specs, store: B"];
        let with_reason = "## REMOVED Requirements\n\n### Requirement: Old\n**Reason**: It moved.\n";
        let found = [
            untested(with_reason),
            untested("## REMOVED Requirements\n\n### Requirement: Old\n**Reason**:\n**Migration**: None.\n"),
            untested("## REMOVED Requirements\n\n### Requirement: Old\n"),
            untested("## MODIFIED Requirements\n\n### Requirement: Old\n**Reason**: It moved.\n"),
            untested("## REMOVED Requirements\n\n### Requirement: Other\n**Reason**: It moved.\n"),
        ];
        write("knowledge/changes/archive/b/specs/store/spec.md", with_reason);
        let archived = untested("");
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(found[0], both[1..], "only the named promise goes");
        for still_strict in found[1..].iter().chain([&archived]) {
            assert_eq!(*still_strict, both);
        }
    }
}
