//! Code that decides by the key of a link which page it means. A page can have moved, and another one can stand at its old
//! key. Then a yes, a warning or a right would go to the wrong page.

use std::io;
use std::path::Path;

use crate::{Finding, notes};

const LOOK_IN: &str = "crates";
/// Where the key is what is meant.
const HOMES: &[&str] = &[
    // The rule itself, and what finds the records to ask it about.
    "crates/contract/",
    "crates/conformance/",
    "crates/core/src/artifact/standing.rs",
    "crates/core/src/past.rs",
    "crates/core/src/sources.rs",
    // Two links of one version, which were written together.
    "crates/core/src/artifact/places.rs",
    // Whether the file at a key has an edit that nobody committed.
    "crates/store-vault/src/store.rs",
];
/// What code here calls a link to a version of a page.
const NAMES: &[&str] = &["about", "link", "source"];
/// It looks for the key of a page in a decision.
const OLD_WAY: &str = "Review::version_of(";

/// How many such lines each file still has. A number only gets smaller, and a file goes when it has none. The change
/// `keep-identity` ends with an empty list.
const LEFT: &[(&str, usize)] = &[
    ("crates/app/src/ask.rs", 3),
    ("crates/app/src/change.rs", 8),
    ("crates/app/src/load.rs", 3),
    ("crates/review/src/act.rs", 2),
    ("crates/review/src/desk.rs", 3),
    ("crates/review/src/view.rs", 6),
    ("crates/server/src/holds.rs", 1),
    ("crates/team/src/index.rs", 2),
    ("crates/team/src/index/runs.rs", 1),
    ("crates/team/src/journal.rs", 1),
    ("crates/team/src/members.rs", 1),
    ("crates/team/src/placing.rs", 1),
    ("crates/team/src/plugins.rs", 1),
    ("crates/team/src/querying.rs", 1),
    ("crates/team/src/reviewing.rs", 3),
    ("crates/team/src/steps.rs", 1),
    ("crates/team/src/triggering.rs", 1),
    ("crates/team/src/under.rs", 2),
    ("crates/team/src/writing.rs", 1),
];

pub fn by_the_page(root: &Path) -> io::Result<Vec<Finding>> {
    let mut found = Vec::new();
    for file in notes::files(&root.join(LOOK_IN), "rs")? {
        let name = notes::relative(root, &file);
        let is_test =
            ["/tests/", "/examples/", "/tests.rs", "/testing.rs"].iter().any(|part| name.contains(part));
        if !is_test && !HOMES.iter().any(|home| name.starts_with(home)) {
            found.push((name, by_key(&std::fs::read_to_string(&file)?)));
        }
    }
    Ok(judge(&found, LEFT))
}

fn judge(found: &[(String, Vec<usize>)], left: &[(&str, usize)]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (name, lines) in found {
        let most = left.iter().find(|(file, _)| file == name).map_or(0, |(_, most)| *most);
        let all: Vec<String> = lines.iter().map(ToString::to_string).collect();
        if lines.len() > most {
            findings.push(Finding::new(
                name,
                format!(
                    "{} lines decide by the key of a link which page it means, and {most} may: {}",
                    lines.len(),
                    all.join(", ")
                ),
                "ask `Record::meant_by`, or a rule of the core that does, such as `standing` or `stale`",
            ));
        }
    }
    for (file, most) in left {
        let now = found.iter().find(|(name, _)| name == file).map_or(0, |(_, lines)| lines.len());
        if now < *most {
            findings.push(Finding::new(
                *file,
                format!("the list says {most} lines, and only {now} are left"),
                "lower the number in LEFT in xtask/src/links.rs, or take the file out if there is none",
            ));
        }
    }
    findings
}

/// The lines that compare or look up the key of a link. Comments, and the tests at the end of a file, are skipped.
fn by_key(source: &str) -> Vec<usize> {
    let code = source.split("#[cfg(test)]\nmod ").next().unwrap_or_default();
    let is_one = |line: &str| {
        let line = line.split("//").next().unwrap_or_default();
        line.contains(OLD_WAY)
            || keys(line).any(|(name, before, after)| {
                (NAMES.contains(&name) || line.contains("rests_on"))
                    && (is_compared(before, after) || is_looked_up(before, after))
            })
    };
    code.lines().enumerate().filter(|(_, line)| is_one(line)).map(|(index, _)| index + 1).collect()
}

/// Each `NAME.key` in a line, with what stands before and after it.
fn keys(line: &str) -> impl Iterator<Item = (&str, &str, &str)> {
    line.match_indices(".key").filter_map(|(at, word)| {
        let after = &line[at + word.len()..];
        let is_part = |sign: char| sign.is_alphanumeric() || sign == '_';
        let start = line[..at].rfind(|sign: char| !is_part(sign)).map_or(0, |before| before + 1);
        (!after.starts_with(is_part)).then_some((&line[start..at], &line[..start], after))
    })
}

fn is_compared(before: &str, after: &str) -> bool {
    let is_sign = |text: &str| text == "==" || text == "!=";
    let before = before.trim_end_matches(['*', '&', ' ']);
    let last = before.get(before.len().saturating_sub(2)..).unwrap_or_default();
    is_sign(after.trim_start().get(..2).unwrap_or_default()) || is_sign(last)
}

fn is_looked_up(before: &str, after: &str) -> bool {
    let calls = ["get(&", "contains(&", "contains_key(&", "remove(&"];
    after.starts_with(')') && calls.iter().any(|call| before.ends_with(call))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_that_goes_by_the_key_is_found() {
        for line in [
            "if link.key == *from {",
            "sources.any(|source| key != source.key)",
            "*key == *source.key",
            "facts.get(&source.key)",
            "stale.contains(&link.key)",
            "record.fact.rests_on.iter().find(|one| one.key == of)",
            "Review::version_of(decision, key)",
        ] {
            assert_eq!(by_key(&format!("\n{line}\n")), [2], "{line}");
        }
        for line in [
            "// link.key == key",
            "write.key == key",
            "resource.key == key",
            "source.key.clone()",
            "source.keys == all",
            "let source = Source { key: link.key.clone(), version };",
            "self.version_of(record)",
            "record.meant_by(link) == Meant::This",
            "#[cfg(test)]\nmod tests {\nlink.key == key",
        ] {
            assert!(by_key(line).is_empty(), "{line}");
        }
    }

    #[test]
    fn the_list_only_gets_shorter() {
        let found = |count| [("a.rs".to_owned(), vec![7; count])];
        let said = |count, left: &[(&str, usize)]| judge(&found(count), left).len();
        assert_eq!((said(0, &[]), said(2, &[("a.rs", 2)])), (0, 0));
        assert_eq!((said(1, &[]), said(3, &[("a.rs", 2)])), (1, 1));
        assert_eq!((said(1, &[("a.rs", 2)]), said(0, &[("gone.rs", 1)])), (1, 1));
    }
}
