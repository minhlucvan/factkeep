use std::collections::BTreeSet;
use std::io;
use std::path::Path;

use crate::{Finding, notes};

/// Every scenario in a living spec needs a test marked `/// Scenario: <capability>: <name>`, and the reverse.
/// A change that is still open may have tests before its spec is archived.
pub fn covered(root: &Path) -> io::Result<Vec<Finding>> {
    let living = specified(&root.join("knowledge/specs"))?;
    let mut known = living.clone();
    for folder in notes::folders(&root.join("knowledge/changes"))? {
        if folder.file_name().is_some_and(|name| name != "archive") {
            known.extend(specified(&folder.join("specs"))?);
        }
    }
    let mut tested = BTreeSet::new();
    for file in notes::files(&root.join("crates"), "rs")? {
        tested.extend(marked(&std::fs::read_to_string(file)?));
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
            format!("crates, {scenario}"),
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
}
