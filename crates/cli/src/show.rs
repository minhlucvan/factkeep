//! Turns answers into text.
//!
//! Stored text may come from anyone, so nothing here prints it as it is: [`visible`] takes out what a terminal would
//! obey, and every line of it is indented, so it cannot pass for a line of ours.

use std::fmt::Write;
use std::path::PathBuf;

use factkeep_app::{
    Built, Check, Decision, Explanation, Finding, Found, Moved, Problem, Read, Reason, Seen, UnderMandate,
    Went, Written, WrittenFact, visible, visible_json,
};
use factkeep_contract::{Act, Dependency, Edge, Fact, Key, Record, Says};
use serde_json::{Value, json};

use crate::Said;

const SHORT: usize = 60;

/// One line of JSON.
pub fn json(value: &Value) -> String {
    visible_json(&value.to_string()) + "\n"
}

pub fn failure(report: &crate::problem::Problem) -> String {
    let mut text = format!("error: {}\n", visible(&report.message).replace("\\u{a}", "\n"));
    if let Some(current) = &report.current {
        text += "\nThe fact as it is now:\n";
        text += &record(current);
    }
    text
}

/// A value as text: strings without quotes, the rest as JSON.
fn plain(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), str::to_owned)
}

fn short(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut cut: String = line.chars().take(SHORT).collect();
    if cut.len() < line.len() {
        cut.push('…');
    }
    visible(&cut)
}

/// The JSON word of a kind or a status.
fn word(value: Value) -> String {
    plain(&value)
}

fn names(keys: &[Key]) -> String {
    keys.iter().map(Key::as_str).collect::<Vec<_>>().join(", ")
}

fn reason(reason: &Reason) -> String {
    match reason {
        Reason::Stale { sources } if sources.is_empty() => "marked stale".into(),
        Reason::Stale { sources } => format!("stale, because of {}", names(sources)),
        Reason::WeakSource { sources } => {
            format!("rests on wrong, superseded or disputed {}", names(sources))
        }
        Reason::Unsupported => "supported, but with no evidence".into(),
        Reason::Due { date } => format!("look again by {date}"),
        Reason::Proposed => "proposed, so someone must accept or refuse it".into(),
        Reason::Refused { by, why } => decision("refused", by.as_deref(), why.as_deref()),
        Reason::Disputed => "disputed".into(),
        Reason::Unreadable { problem } => format!("cannot be read: {}", visible(problem)),
    }
}

/// Who decided, and what they said with it.
fn decision(word: &str, by: Option<&str>, why: Option<&str>) -> String {
    let by = by.map(|by| format!(" by {}", short(by))).unwrap_or_default();
    let why = why.map(|why| format!(": {}", short(why))).unwrap_or_default();
    format!("{word}{by}{why}")
}

/// A refusal is already among the reasons.
fn approval(fact: &Seen) -> Option<String> {
    let Decision { act, by, why } = fact.decision.as_ref()?;
    match act {
        Act::Approve => Some(decision("approved", by.as_deref(), why.as_deref())),
        Act::LetOn => Some(Act::let_on(by.as_deref().map(short).as_deref())),
        Act::Refuse | Act::Comment | Act::TakeBack => None,
    }
}

/// What a mandate said, in the words that tell it apart from an approval.
fn under(fact: &Seen) -> Option<String> {
    let given = |said: &UnderMandate| {
        let around: String = said.around.iter().map(|one| format!(", inside `{}`", one.key)).collect();
        format!("`{}` version {}{around}, given by {}", said.mandate, said.version.0, short(&said.given_by))
    };
    let accepted = fact.accepted.as_ref().map(|said| match said.again {
        Some(version) => format!("accepted again as version {} was, under {}", version.0, given(said)),
        None => format!("accepted under {}", given(said)),
    });
    accepted.or_else(|| {
        let said = fact.held.as_ref()?;
        let why = said.why.as_deref().map(|why| format!(": {}", visible(why))).unwrap_or_default();
        let also = said.also.iter().map(|one| {
            let Dependency { key, version, .. } = &one.mandate;
            format!(", and under `{key}` version {}: {}", version.0, visible(&one.stopped.why))
        });
        Some(format!("waits for a person under {}{why}{}", given(said), also.collect::<String>()))
    })
}

/// Each check of a mandate, one in a line.
fn checks(text: &mut String, fact: &Seen) {
    for said in fact.accepted.iter().chain(&fact.held).flat_map(|under| &under.checks) {
        let answer = match said.says {
            Says::Yes => "yes",
            Says::No => "no",
            Says::Unsure => "not sure",
        };
        part(text, "check", &format!("{}: {answer}, {}", said.check, said.why));
    }
}

fn reasons(all: &[Reason]) -> String {
    all.iter().map(reason).collect::<Vec<_>>().join("; ")
}

/// Rows with columns as wide as their widest cell. The last column may be of any width.
fn table(rows: &[Vec<String>]) -> String {
    let mut widths: Vec<usize> = Vec::new();
    for row in rows {
        for (column, cell) in row.iter().enumerate() {
            let width = cell.chars().count();
            match widths.get_mut(column) {
                Some(widest) => *widest = width.max(*widest),
                None => widths.push(width),
            }
        }
    }
    let mut text = String::new();
    for row in rows {
        let cells = row.iter().zip(&widths).map(|(cell, width)| format!("{cell:<width$}"));
        text += cells.collect::<Vec<_>>().join("  ").trim_end();
        text.push('\n');
    }
    text
}

/// A name and its lines, all indented.
fn part(text: &mut String, name: &str, content: &str) {
    for (index, line) in content.lines().enumerate() {
        let name = if index == 0 { name } else { "" };
        text.push_str(format!("  {name:<9} {}", visible(line)).trim_end());
        text.push('\n');
    }
}

fn record(record: &Record) -> String {
    let Record { key, version, recorded_at, by, fact, .. } = record;
    let mut text =
        format!("{key}  version {}, {}, {}\n", version.0, word(json!(fact.status)), word(json!(fact.kind)));
    part(&mut text, "value", &plain(&fact.value));
    part(&mut text, "text", &fact.text);
    sources(&mut text, fact);
    if let Some(valid) = fact.valid {
        let end =
            |end: Option<factkeep_contract::Timestamp>| end.map_or("open".into(), |end| end.to_string());
        part(&mut text, "valid", &format!("{} to {}", end(valid.from), end(valid.until)));
    }
    if let Some(public) = fact.public_at {
        part(&mut text, "public", &public.to_string());
    }
    if let Some(due) = fact.due {
        part(&mut text, "due", &due.to_string());
    }
    part(&mut text, "recorded", &recorded_at.to_string());
    let names = by.names().into_iter().filter_map(|(what, name)| Some(format!("{what} {}", name?)));
    part(&mut text, "by", &names.collect::<Vec<_>>().join(", "));
    text
}

fn sources(text: &mut String, fact: &Fact) {
    for evidence in &fact.evidence {
        part(text, "source", &evidence.source);
        part(text, "quote", evidence.quote.as_deref().unwrap_or_default());
    }
    let links = fact.rests_on.iter().map(|link| format!("{}@{}", link.key, link.version.0));
    part(text, "rests on", &links.collect::<Vec<_>>().join(", "));
}

fn seen(fact: &Seen) -> String {
    let mut text = record(&fact.record);
    part(&mut text, "decision", &approval(fact).unwrap_or_default());
    part(&mut text, "mandate", &under(fact).unwrap_or_default());
    checks(&mut text, fact);
    part(&mut text, "attention", &reasons(&fact.reasons));
    let not_here = fact.not_here.iter().map(|link| format!("{}@{}", link.key, link.version.0));
    part(&mut text, "not here", &not_here.collect::<Vec<_>>().join(", "));
    text
}

/// Facts, each with the address of its page if it has one.
pub fn facts(read: &Read, page: impl Fn(&Seen) -> Option<String>) -> String {
    let block = |fact: &Seen| {
        let mut text = seen(fact);
        part(&mut text, "page", &page(fact).unwrap_or_default());
        text
    };
    let mut blocks: Vec<String> = read.facts.iter().map(block).collect();
    blocks.extend(read.missing.iter().map(|place| format!("{place}  not in this view\n")));
    blocks.extend(Some(findings(&read.unreadable)).filter(|text| !text.is_empty()));
    if blocks.is_empty() {
        return "no facts found\n".into();
    }
    let total = read.total.map(|total| format!("{total} {}\n", if total == 1 { "fact" } else { "facts" }));
    blocks.extend(total);
    blocks.join("\n")
}

pub fn found(found: &Found) -> String {
    if found.facts.is_empty() {
        return format!("no facts found\n{}", findings(&found.unreadable));
    }
    let row = |fact: &Seen| {
        let Record { key, version, fact: content, .. } = &fact.record;
        vec![
            key.to_string(),
            format!("v{}", version.0),
            word(json!(content.status)),
            short(&plain(&content.value)),
            approval(fact)
                .into_iter()
                .chain(under(fact))
                .chain(fact.reasons.iter().map(reason))
                .collect::<Vec<_>>()
                .join("; "),
        ]
    };
    let mut text = table(&found.facts.iter().map(row).collect::<Vec<_>>());
    if let Some(next) = &found.next {
        let _ = writeln!(text, "{} of {}. For more, add --after {next}", found.facts.len(), found.total);
    }
    text + &findings(&found.unreadable)
}

pub fn explanation(explained: &Explanation) -> String {
    let mut text = seen(&explained.fact);
    if !explained.rests_on.is_empty() {
        text += "\nRests on:\n";
    }
    for source in &explained.rests_on {
        // A very long chain would otherwise run off every screen.
        let indent = "  ".repeat(source.depth.min(20));
        let now = match source.current {
            None if source.not_here => "not here, because it lies outside this copy".into(),
            None if source.reasons.is_empty() => "is gone".into(),
            None => "now unreadable".into(),
            Some(current) if current == source.used => "still current".into(),
            Some(current) => format!("now at version {}", current.0),
        };
        let value = match &source.fact {
            Some(fact) => short(&plain(&fact.value)),
            None if source.not_here => String::new(),
            None => "cannot be found".into(),
        };
        let value = if value.is_empty() { value } else { value + "  " };
        let _ = writeln!(text, "{indent}{}@{}  {value}({now})", source.key, source.used.0);
        for evidence in source.fact.iter().flat_map(|fact| &fact.evidence) {
            let quote = evidence.quote.as_ref().map(|quote| format!(", \"{}\"", short(quote)));
            let _ =
                writeln!(text, "{indent}  source: {}{}", short(&evidence.source), quote.unwrap_or_default());
        }
        if !source.reasons.is_empty() {
            let _ = writeln!(text, "{indent}  attention: {}", reasons(&source.reasons));
        }
        if source.repeated {
            let _ = writeln!(text, "{indent}  its sources are listed above");
        }
    }
    if !explained.used_by.is_empty() {
        text += "\nUsed by:\n";
        let row = |user: &factkeep_app::Dependent| {
            vec![
                format!("  {}", user.key),
                format!("built on version {}", user.used.0),
                reasons(&user.reasons),
            ]
        };
        text += &table(&explained.used_by.iter().map(row).collect::<Vec<_>>());
    }
    if !explained.unreadable.is_empty() {
        text += "\nThese may rest on it too:\n";
        text += &findings(&explained.unreadable);
    }
    text
}

pub fn history(versions: &[Record]) -> String {
    versions.iter().map(record).collect::<Vec<_>>().join("\n")
}

pub fn written(written: &Written) -> String {
    let row = |fact: &factkeep_app::WrittenFact| {
        let done = match (fact.changed, written.commit) {
            (false, _) => "unchanged",
            (true, None) => "would be written",
            (true, Some(_)) => "written",
        };
        vec![fact.key.to_string(), format!("version {}", fact.version.0), done.into()]
    };
    let mut text = table(&written.facts.iter().map(row).collect::<Vec<_>>());
    for warning in &written.warnings {
        let _ = writeln!(text, "warning: {}", visible(warning));
    }
    text
}

pub fn moved(moved: &Moved) -> String {
    let Moved { written, went, along, needs_yes, still_stale, files } = moved;
    let row = |(went, now): (&Went, &WrittenFact)| {
        let done = if written.commit.is_some() { "moved" } else { "would move" };
        vec![went.from.to_string(), went.to.to_string(), format!("version {}", now.version.0), done.into()]
    };
    let mut text = table(&went.iter().zip(&written.facts).map(row).collect::<Vec<_>>());
    if *along > 0 {
        let _ = writeln!(text, "with what belongs to it: {along} comments, decisions and views");
    }
    if !needs_yes.is_empty() {
        let _ = writeln!(
            text,
            "needs a new yes there, because the one from before does not count: {}",
            names(needs_yes)
        );
    }
    if !still_stale.is_empty() {
        let _ = writeln!(text, "still stale, built on an older version: {}", names(still_stale));
    }
    if !files.is_empty() {
        let files: Vec<_> = files.iter().map(|path| visible(path)).collect();
        let _ = writeln!(
            text,
            "also a file in a folder, which {} along when the folder is next compared: {}",
            if written.commit.is_some() { "goes" } else { "would go" },
            files.join(", ")
        );
    }
    for warning in &written.warnings {
        let _ = writeln!(text, "warning: {}", visible(warning));
    }
    text
}

fn findings(findings: &[Finding]) -> String {
    let row = |finding: &Finding| vec![finding.key.to_string(), reasons(&finding.reasons)];
    table(&findings.iter().map(row).collect::<Vec<_>>())
}

pub fn due(due: &[Finding]) -> String {
    if due.is_empty() { "nothing is due\n".into() } else { findings(due) }
}

fn problem(text: &mut String, found: &Problem) {
    let line = found.line.map(|line| format!(":{line}")).unwrap_or_default();
    let _ = writeln!(text, "{}{line}  {}", visible(&found.path), visible(&found.problem));
    part(text, "fix", &found.fix);
}

pub fn check(check: &Check) -> String {
    let copy = check.edge.as_ref().map(|Edge { ledger, workspace, scope, commit, recorded_at, left }| {
        let whole = match left {
            0 => "",
            _ => "The copy stopped while a fact came into the scope. Run `factkeep edge` again, or some facts are not whole\n",
        };
        format!(
            "This is a copy of `{scope}` from the workspace {} at {}. It goes up to commit {} there, of {recorded_at}\n{whole}",
            visible(workspace),
            visible(ledger),
            commit.0
        )
    });
    copy.unwrap_or_default() + &found_in(check)
}

fn found_in(check: &Check) -> String {
    let empty = "there are no facts here, so none was checked: look at the store and the scope\n";
    if check.is_clean() {
        return if check.checked == 0 { empty } else { "nothing needs attention\n" }.into();
    }
    let mut text = String::new();
    check.problems.iter().flatten().chain(&check.files).for_each(|found| problem(&mut text, found));
    let problems = check.problems.as_ref().map_or(0, Vec::len);
    text += &findings(&check.findings);
    let files = if check.files.is_empty() { "" } else { ", and files that do not follow the facts" };
    let _ = writeln!(
        text,
        "{} facts need attention, and {problems} problems in notes{files}",
        check.findings.len()
    );
    if check.checked == 0 {
        text += empty;
    }
    text
}

pub fn built(built: &Built, dry_run: bool) -> String {
    let done = if dry_run { "would change" } else { "changed" };
    let mut text: String = built.files.iter().map(|file| format!("{done} {}\n", visible(file))).collect();
    built.problems.iter().for_each(|found| problem(&mut text, found));
    if text.is_empty() { "every list and file is up to date\n".into() } else { text }
}

pub fn init(made: &[PathBuf], dry_run: bool) -> Said {
    let paths: Vec<String> = made.iter().map(|path| path.display().to_string()).collect();
    let done = if dry_run { "would make" } else { "made" };
    let text = paths.iter().map(|path| format!("{done} {}\n", visible(path))).collect();
    Said::new(text, json!({"made": paths, "dry_run": dry_run}))
}
