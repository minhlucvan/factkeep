//! Fills in the lists that a note asks for between two marks.

use std::path::Path;

use factkeep_contract::{Key, Status, StoreError, Timestamp};
use serde_json::Value;

use crate::config::word;
use crate::git::failed;
use crate::note::Mistake;
use crate::{Latest, files, links, names, note};

const OPEN: &str = "<!-- factkeep:list";
const CLOSE: &str = "<!-- factkeep:end -->";
const LONGEST: usize = 120;

/// One list in a note.
#[derive(Debug)]
pub struct Block {
    /// Where the rows go, between the two marks.
    rows: std::ops::Range<usize>,
    eol: &'static str,
    scope: Option<Key>,
    status: Option<Status>,
}

/// Finds the lists in a note, or says what is wrong with the first bad one.
pub fn blocks(source: &str) -> Result<Vec<Block>, Mistake> {
    let start = note::text_start(source);
    let before = source[..start].lines().count();
    let mut blocks = Vec::new();
    let mut open: Option<(usize, Block)> = None;
    let mistake = |line, problem: String, fix: &str| Mistake { line: Some(line), problem, fix: fix.into() };
    let unclosed = |line| {
        mistake(
            line,
            "this list has no end mark".into(),
            "add a line `<!-- factkeep:end -->` where the list ends",
        )
    };
    for line in links::prose(&source[start..]) {
        let (number, at) = (before + line.number, start + line.start);
        let mark = line.raw.trim();
        if mark == CLOSE {
            let Some((_, mut block)) = open.take() else {
                return Err(mistake(
                    number,
                    "this end mark has no list".into(),
                    "remove it, or add the start mark",
                ));
            };
            block.rows.end = at;
            blocks.push(block);
        } else if let Some(rest) = mark.strip_prefix(OPEN) {
            if let Some((line, _)) = open {
                return Err(unclosed(line));
            }
            let eol = if line.raw.ends_with("\r\n") { "\r\n" } else { "\n" };
            let rows = at + line.raw.len();
            let mut block = Block { rows: rows..rows, eol, scope: None, status: None };
            let fix = "write it as `<!-- factkeep:list scope=team status=supported -->`";
            let asked = rest
                .strip_suffix("-->")
                .filter(|asked| asked.starts_with(char::is_whitespace))
                .ok_or_else(|| mistake(number, "this list mark is not complete".into(), fix))?;
            for part in asked.split_whitespace() {
                let read = match part.split_once('=') {
                    Some(("scope", scope)) => {
                        Key::parse(scope).map(|scope| block.scope = Some(scope)).is_ok()
                    }
                    Some(("status", status)) => {
                        block.status = serde_json::from_value(status.into()).ok();
                        block.status.is_some()
                    }
                    _ => false,
                };
                if !read {
                    return Err(mistake(
                        number,
                        format!("this list asks for `{part}`, which is not known"),
                        fix,
                    ));
                }
            }
            open = Some((number, block));
        }
    }
    open.map_or(Ok(blocks), |(line, _)| Err(unclosed(line)))
}

pub fn build(root: &Path, latest: &Latest, dry_run: bool) -> Result<Vec<String>, StoreError> {
    let mut changes = Vec::new();
    for path in latest.state().files.keys() {
        let Some(old) = files::read(&root.join(path))? else { continue };
        let Ok(source) = std::str::from_utf8(&old) else { continue };
        if !source.contains(OPEN) {
            continue;
        }
        let blocks = blocks(source).map_err(|Mistake { line, problem, fix }| {
            failed(format!("{path}:{}: {problem}: {fix}", line.unwrap_or(1)))
        })?;
        let mut made = source.to_owned();
        for block in blocks.iter().rev() {
            made.replace_range(block.rows.clone(), &table(latest, path, block)?);
        }
        if made != source {
            changes.push((path.clone(), old, made));
        }
    }
    if !dry_run {
        for (path, old, made) in &changes {
            files::check_folders(root, path)?;
            files::write(&root.join(path), Some(old), made.as_bytes())?;
        }
    }
    Ok(changes.into_iter().map(|(path, _, _)| path).collect())
}

fn table(latest: &Latest, from: &str, block: &Block) -> Result<String, StoreError> {
    let state = latest.state();
    let mut lines =
        vec!["| Fact | Value | Status | Due |".to_owned(), "| --- | --- | --- | --- |".to_owned()];
    for (key, timeline) in &state.facts {
        if !block.scope.as_ref().is_none_or(|scope| key.is_within(scope)) {
            continue;
        }
        let Some(record) = timeline.record(latest.at())? else { continue };
        let fact = &record.fact;
        if block.status.is_some_and(|status| status != fact.status) {
            continue;
        }
        let path = state.owner(key).unwrap_or_default();
        let title = state.files.get(path).and_then(|file| file.note.title.as_deref());
        let title = title.unwrap_or_else(|| names::title(path));
        let value = match &fact.value {
            Value::String(text) if text == title => String::new(),
            Value::String(text) => cell(text),
            other => cell(&other.to_string()),
        };
        let due = fact.due.map(|due| day(due, latest.history.config.minutes_ahead)).unwrap_or_default();
        let link = links::encoded(&relative(from, path));
        lines.push(format!("| [{}]({link}) | {value} | {} | {due} |", cell(title), word(fact.status)));
    }
    Ok(lines.into_iter().map(|line| format!("{line}{}", block.eol)).collect())
}

/// Text that can neither leave its cell nor close the list.
fn cell(text: &str) -> String {
    let mut made = String::new();
    for c in text.chars().take(LONGEST) {
        match c {
            '\\' | '|' | '[' | ']' | '`' => made.extend(['\\', c]),
            '<' => made.push_str("&lt;"),
            c if c.is_whitespace() || c.is_control() => made.push(' '),
            c => made.push(c),
        }
    }
    if text.chars().nth(LONGEST).is_some() {
        made.push('…');
    }
    made
}

fn day(moment: Timestamp, minutes_ahead: i32) -> String {
    let local = Timestamp::from_millis(moment.as_millis() + i64::from(minutes_ahead) * 60_000);
    local.unwrap_or(moment).to_string().chars().take(10).collect()
}

/// The path of a note as seen from another one.
fn relative(from: &str, to: &str) -> String {
    let from: Vec<_> = from.split('/').collect();
    let to: Vec<_> = to.split('/').collect();
    let folders = from.len() - 1;
    let shared = from[..folders].iter().zip(&to[..to.len() - 1]).take_while(|(a, b)| a == b).count();
    let mut parts = vec![".."; folders - shared];
    parts.extend(&to[shared..]);
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_relative_to_the_note() {
        for (from, to, expected) in
            [("a.md", "b.md", "b.md"), ("x/a.md", "x/b.md", "b.md"), ("x/y/a.md", "x/z/b.md", "../z/b.md")]
        {
            assert_eq!(relative(from, to), expected);
        }
    }

    #[test]
    fn a_cell_cannot_break_out() {
        assert_eq!(cell("a|b\n<!-- factkeep:end -->"), "a\\|b &lt;!-- factkeep:end -->");
        assert_eq!(cell(&"é".repeat(200)).chars().count(), 121);
    }
}
