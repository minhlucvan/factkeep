use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::Finding;

/// Folder, note type, file prefix and allowed statuses.
const TYPES: &[(&str, &str, &str, &[&str])] = &[
    ("claims", "claim", "C-", &["measured", "sourced", "lore", "stale", "wrong"]),
    ("decisions", "decision", "D-", &["proposed", "active", "superseded"]),
    ("lessons", "lesson", "L-", &["open", "absorbed"]),
    ("questions", "question", "Q-", &["open", "answered", "declined"]),
];
const MAX_CONSTITUTION_LINES: usize = 100;
const MAX_OPEN_LESSONS: usize = 20;
const START: &str = "<!-- auto:start -->";
const END: &str = "<!-- auto:end -->";

pub fn relative(root: &Path, file: &Path) -> String {
    // With `/` on every system, because the rules and the messages name paths in this way.
    file.strip_prefix(root).unwrap_or(file).to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/")
}

/// The folders directly inside `folder`. Links are skipped, so nothing is read twice.
pub fn folders(folder: &Path) -> io::Result<Vec<PathBuf>> {
    entries(folder, fs::FileType::is_dir)
}

/// The files directly inside `folder`, without links.
pub fn plain_files(folder: &Path) -> io::Result<Vec<PathBuf>> {
    entries(folder, fs::FileType::is_file)
}

fn entries(folder: &Path, keep: fn(&fs::FileType) -> bool) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    if folder.exists() {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            if keep(&entry.file_type()?) {
                found.push(entry.path());
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Every file below `folder` with this extension.
pub fn files(folder: &Path, extension: &str) -> io::Result<Vec<PathBuf>> {
    let mut found = entries(folder, fs::FileType::is_file)?;
    found.retain(|file| file.extension().is_some_and(|found| found == extension));
    for inner in folders(folder)? {
        found.extend(files(&inner, extension)?);
    }
    Ok(found)
}

fn front_matter(text: &str) -> BTreeMap<&str, &str> {
    let Some((block, _)) = text.strip_prefix("---\n").and_then(|rest| rest.split_once("\n---")) else {
        return BTreeMap::new();
    };
    block
        .lines()
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim(), value.trim().trim_matches('"')))
        .collect()
}

fn section<'a>(text: &'a str, heading: &str) -> &'a str {
    let Some((_, rest)) = text.split_once(&format!("\n## {heading}\n")) else { return "" };
    rest.split("\n## ").next().unwrap_or_default().trim()
}

pub fn well_formed(root: &Path) -> io::Result<Vec<Finding>> {
    let mut findings = Vec::new();
    let mut open_lessons = 0;
    for &(folder, kind, prefix, statuses) in TYPES {
        for file in files(&root.join("knowledge").join(folder), "md")? {
            let name = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let text = fs::read_to_string(&file)?;
            open_lessons +=
                usize::from(kind == "lesson" && front_matter(&text).get("status") == Some(&"open"));
            findings.extend(judge(&relative(root, &file), &name, &text, kind, prefix, statuses));
        }
    }
    if open_lessons > MAX_OPEN_LESSONS {
        findings.push(Finding::new(
            "knowledge/lessons",
            format!("{open_lessons} lessons are open; the limit is {MAX_OPEN_LESSONS}"),
            "absorb the oldest ones into a check, a tool or a skill step",
        ));
    }
    Ok(findings)
}

fn judge(at: &str, name: &str, text: &str, kind: &str, prefix: &str, statuses: &[&str]) -> Vec<Finding> {
    let front = front_matter(text);
    let get = |field| front.get(field).copied().unwrap_or_default();
    let mut findings = Vec::new();
    let mut add = |problem: String, fix: String| findings.push(Finding::new(at, problem, fix));
    if !name.starts_with(prefix) || get("id") != name {
        add(
            format!("its id is `{}`", get("id")),
            format!("start the name with `{prefix}` and use it as the id"),
        );
    }
    if get("type") != kind {
        add(format!("its type is `{}`", get("type")), format!("set `type: {kind}`"));
    }
    if !statuses.contains(&get("status")) {
        add(format!("its status is `{}`", get("status")), format!("use one of: {}", statuses.join(", ")));
    }
    if get("title").is_empty() || get("date").is_empty() {
        add("it has no title or date".into(), "add both to the front matter".into());
    }
    if kind == "decision" && section(text, "What would reverse it").is_empty() {
        add("nothing says when to change it".into(), "fill in `## What would reverse it`".into());
    }
    if kind == "claim" && section(text, "Basis").is_empty() {
        add("nothing says how it is known".into(), "fill in `## Basis`".into());
    }
    if get("status") == "absorbed" && section(text, "Step changed").is_empty() {
        add(
            "a lesson that changed nothing is only a note".into(),
            "name the file in `## Step changed`".into(),
        );
    }
    findings
}

/// Every finished change keeps the runs that prove it.
pub fn evidence(root: &Path) -> io::Result<Vec<Finding>> {
    let mut findings = Vec::new();
    for change in folders(&root.join("knowledge/changes/archive"))? {
        let file = change.join("verification.md");
        let text = if file.exists() { fs::read_to_string(&file)? } else { String::new() };
        findings.extend(missing_runs(&text).into_iter().map(|heading| {
            Finding::new(
                relative(root, &file),
                format!("`## {heading}` is missing or empty"),
                "paste the output of the real run; if there was none, the change is not finished",
            )
        }));
    }
    Ok(findings)
}

pub fn missing_runs(text: &str) -> Vec<&'static str> {
    let is_empty = |heading: &&str| {
        let body = section(text, heading);
        body.is_empty() || body.starts_with("<!--")
    };
    ["Red", "Green", "Not run"].into_iter().filter(is_empty).collect()
}

/// The new specs of a change that do not say what they are for. Archiving would leave a placeholder there, and
/// OpenSpec refuses fewer than 50 characters, but only after it has moved the change.
pub fn without_purpose(root: &Path, change: &Path) -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    for file in files(&change.join("specs"), "md")? {
        let is_new = !root.join("knowledge/specs").join(relative(&change.join("specs"), &file)).exists();
        let purpose = fs::read_to_string(&file)?;
        let purpose = section(&purpose, "Purpose");
        if is_new && (purpose.trim().chars().count() < 50 || purpose.starts_with("<!--")) {
            found.push(relative(root, &file));
        }
    }
    Ok(found)
}

fn documents(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = entries(root, fs::FileType::is_file)?;
    found.retain(|file| file.extension().is_some_and(|extension| extension == "md"));
    found.extend(files(&root.join("docs"), "md")?);
    found.extend(files(&root.join("knowledge"), "md")?);
    found.extend(files(&root.join(".agents/skills/factkeep-change"), "md")?);
    found.retain(|file| {
        let path = relative(root, file);
        !path.starts_with("knowledge/templates/") && !path.starts_with("knowledge/schemas/")
    });
    Ok(found)
}

pub fn links(root: &Path) -> io::Result<Vec<Finding>> {
    let vault = root.join("knowledge");
    let mut names = BTreeSet::new();
    for file in files(&vault, "md")? {
        names.insert(file.file_stem().unwrap_or_default().to_string_lossy().into_owned());
        names.insert(relative(&vault, &file.with_extension("")));
    }
    let mut findings = Vec::new();
    for file in documents(root)? {
        let text = without_code(&fs::read_to_string(&file)?);
        for target in between(&text, "[[", "]]") {
            let name = target.split(['|', '#']).next().unwrap_or_default().trim_end_matches('\\');
            if !names.contains(name) {
                findings.push(broken(root, &file, &format!("[[{target}]]")));
            }
        }
        for target in between(&text, "](", ")") {
            let path = target.split('#').next().unwrap_or_default().replace("%20", " ");
            let inside = !path.is_empty() && !path.contains("://") && !path.starts_with("mailto:");
            if inside && !file.parent().unwrap_or(root).join(&path).exists() {
                findings.push(broken(root, &file, target));
            }
        }
    }
    Ok(findings)
}

fn broken(root: &Path, file: &Path, target: &str) -> Finding {
    Finding::new(
        relative(root, file),
        format!("`{target}` leads nowhere"),
        "correct the link, or write the note",
    )
}

/// Drops fenced blocks and inline code, where links are only examples.
fn without_code(text: &str) -> String {
    let mut fenced = false;
    let mut kept = String::new();
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            line.split('`').step_by(2).for_each(|part| kept.push_str(part));
            kept.push('\n');
        }
    }
    kept
}

fn between<'a>(text: &'a str, open: &str, close: &str) -> Vec<&'a str> {
    text.split(open).skip(1).filter_map(|rest| rest.split_once(close)).map(|(inside, _)| inside).collect()
}

fn index(root: &Path) -> io::Result<String> {
    let vault = root.join("knowledge");
    let mut text = String::new();
    for &(folder, ..) in TYPES {
        text += &format!("\n## {}{}\n\n", folder[..1].to_uppercase(), &folder[1..]);
        for file in files(&vault.join(folder), "md")? {
            let note = fs::read_to_string(&file)?;
            let front = front_matter(&note);
            let name = file.file_stem().unwrap_or_default().to_string_lossy();
            let field = |name| front.get(name).copied().unwrap_or("missing");
            text += &format!("- [[{name}]]: {} ({})\n", field("title"), field("status"));
        }
    }
    text += "\n## Specs\n\n";
    for file in files(&vault.join("specs"), "md")? {
        let name = relative(&vault, &file.with_extension(""));
        let capability = name.trim_start_matches("specs/").trim_end_matches("/spec");
        let scenarios = fs::read_to_string(&file)?.matches("\n#### Scenario:").count();
        text += &format!("- [[{name}|{capability}]]: {scenarios} scenarios\n");
    }
    text += "\n## Open changes\n\n";
    for folder in folders(&vault.join("changes"))? {
        if folder.file_name().is_some_and(|name| name != "archive") {
            let name = relative(&vault, &folder);
            text += &format!("- [[{name}/proposal|{}]]\n", name.trim_start_matches("changes/"));
        }
    }
    Ok(text)
}

fn with_index(page: &str, index: &str) -> Option<String> {
    let (before, rest) = page.split_once(START)?;
    let (_, after) = rest.split_once(END)?;
    Some(format!("{before}{START}\n{index}\n{END}{after}"))
}

pub fn write_index(root: &Path) -> io::Result<()> {
    let path = root.join("knowledge/00 Index.md");
    let page = fs::read_to_string(&path)?;
    let new =
        with_index(&page, &index(root)?).ok_or_else(|| io::Error::other("the index has no auto block"))?;
    fs::write(path, new)
}

pub fn index_is_current(root: &Path) -> io::Result<Vec<Finding>> {
    let page = fs::read_to_string(root.join("knowledge/00 Index.md"))?;
    if with_index(&page, &index(root)?).as_ref() == Some(&page) {
        return Ok(Vec::new());
    }
    Ok(vec![Finding::new("knowledge/00 Index.md", "it does not match the notes", "run `cargo xtask index`")])
}

pub fn constitution(root: &Path) -> io::Result<Vec<Finding>> {
    let lines = fs::read_to_string(root.join("AGENTS.md"))?.lines().count();
    let mut findings = Vec::new();
    if lines > MAX_CONSTITUTION_LINES {
        findings.push(Finding::new(
            "AGENTS.md",
            format!("{lines} lines; the limit is {MAX_CONSTITUTION_LINES}"),
            "move procedures to a skill, knowledge to the vault, and rules to a check",
        ));
    }
    if fs::read_to_string(root.join("CLAUDE.md"))?.trim() != "@AGENTS.md" {
        findings.push(Finding::new(
            "CLAUDE.md",
            "it says more than `@AGENTS.md`",
            "keep one home: move it to AGENTS.md",
        ));
    }
    Ok(findings)
}

pub fn private_paths(root: &Path) -> io::Result<Vec<Finding>> {
    let mut findings = Vec::new();
    let mut to_visit = vec![root.to_owned()];
    while let Some(folder) = to_visit.pop() {
        to_visit.extend(folders(&folder)?.into_iter().filter(|inner| {
            let built = inner.ends_with("target") || inner.ends_with("node_modules");
            !built && !inner.ends_with(".git") && !inner.ends_with(".claude/worktrees")
        }));
        for file in entries(&folder, fs::FileType::is_file)? {
            // In a worktree `.git` is a file that names its home. Git never commits it.
            if file.ends_with(".git") {
                continue;
            }
            let text = String::from_utf8_lossy(&fs::read(&file)?).into_owned();
            findings.extend(home_paths(&text).into_iter().map(|line| {
                Finding::new(
                    format!("{}:{line}", relative(root, &file)),
                    "it shows a path in someone's home folder",
                    "use a path inside this repository, or describe the source without locating it",
                )
            }));
        }
    }
    Ok(findings)
}

fn home_paths(text: &str) -> Vec<usize> {
    let homes = [concat!("/Us", "ers/"), concat!("/ho", "me/")];
    let shows = |line: &str| homes.iter().any(|home| line.contains(home));
    text.lines().enumerate().filter(|(_, line)| shows(line)).map(|(index, _)| index + 1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DECISION: &str = "---\nid: D-a\ntype: decision\nstatus: active\ntitle: A\ndate: 2026-12-25\n---\n\
                            # A\n\n## What would reverse it\n\nA reason.\n";

    fn decision(text: &str) -> usize {
        judge("a", "D-a", text, "decision", "D-", &["active"]).len()
    }

    #[test]
    fn a_decision_must_say_what_would_reverse_it() {
        assert_eq!(decision(DECISION), 0);
        assert_eq!(decision(&DECISION.replace("A reason.", "")), 1);
        assert_eq!(decision(&DECISION.replace("active", "done")), 1);
        assert_eq!(decision("# No front matter\n"), 5);
    }

    #[test]
    fn an_absorbed_lesson_must_name_its_step() {
        let lesson = "---\nid: L-a\ntype: lesson\nstatus: absorbed\ntitle: A\ndate: 2026-12-25\n---\n# A\n";
        let count = |text: &str| judge("a", "L-a", text, "lesson", "L-", &["open", "absorbed"]).len();
        assert_eq!(count(lesson), 1);
        assert_eq!(count(&format!("{lesson}\n## Step changed\n\nAGENTS.md\n")), 0);
    }

    #[test]
    fn a_finished_change_needs_its_runs() {
        assert_eq!(missing_runs("").len(), 3);
        let text = "# V\n\n## Red\n\nfailed\n\n## Green\n\n<!-- later -->\n\n## Not run\n\nNothing\n";
        assert_eq!(missing_runs(text), ["Green"]);
    }

    #[test]
    fn a_new_spec_must_say_what_it_is_for() {
        let root = std::env::temp_dir().join(format!("factkeep-purpose-{}", std::process::id()));
        let change = root.join("knowledge/changes/a");
        let write = |file: PathBuf, text: &str| {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        };
        write(root.join("knowledge/specs/old/spec.md"), "# Old\n");
        write(change.join("specs/old/spec.md"), "# Old\n");
        write(
            change.join("specs/good/spec.md"),
            "# Good\n\n## Purpose\n\nA reason that is long enough for the strict check of OpenSpec.\n",
        );
        write(change.join("specs/short/spec.md"), "# Short\n\n## Purpose\n\nA reason.\n");
        write(change.join("specs/bad/spec.md"), "# Bad\n\n## ADDED Requirements\n");
        let found = without_purpose(&root, &change).unwrap();
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            found,
            ["knowledge/changes/a/specs/bad/spec.md", "knowledge/changes/a/specs/short/spec.md"]
        );
    }

    #[test]
    fn links_in_code_are_examples() {
        let text = without_code("[[a]] `[[b]]`\n```\n[[c]]\n```\n[[d|name]]");
        assert_eq!(between(&text, "[[", "]]"), ["a", "d|name"]);
    }

    #[test]
    fn finds_home_paths() {
        let line = format!("see {}ann/notes", concat!("/Us", "ers/"));
        assert_eq!(home_paths(&format!("fine\n{line}")), [2]);
    }

    #[test]
    fn only_git_and_other_checkouts_may_show_a_home_path() {
        let root = std::env::temp_dir().join(format!("factkeep-private-{}", std::process::id()));
        let line = format!("gitdir: {}ann/x", concat!("/Us", "ers/"));
        for file in [".git", ".claude/worktrees/one/a.md", "docs/worktrees/b.md", "docs/.git-notes"] {
            let file = root.join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, &line).unwrap();
        }
        let mut found: Vec<_> = private_paths(&root).unwrap().into_iter().map(|finding| finding.at).collect();
        found.sort();
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, ["docs/.git-notes:1", "docs/worktrees/b.md:1"]);
    }

    #[test]
    fn the_index_replaces_only_its_own_block() {
        let page = format!("mine\n{START}\nold\n{END}\nalso mine\n");
        assert_eq!(with_index(&page, "new").unwrap(), format!("mine\n{START}\nnew\n{END}\nalso mine\n"));
        assert!(with_index("no block", "new").is_none());
    }
}
