//! Mandates on the command line: what a person approves ahead of time.

use std::path::Path;

use factkeep_app::{Error, from_toml, in_words, visible};
use factkeep_contract::{Dependency, Fact, Key, Kind, Mandate, Status, Timestamp};
use factkeep_team::shapes::{
    AcceptedAsk, AcceptedList, MandateLine, PauseMandate, ResumeMandate, Tried, TryMandate, UndoMandate,
    Undone,
};
use serde_json::{Map, Value, json};

use super::Desktop;
use super::args::MandateCommand;
use crate::Said;
use crate::args::input;
use crate::locate;
use crate::problem::Problem;

/// How many lines of one kind are shown as text. As JSON they are all there.
const SHOWN: usize = 50;

pub fn run(command: MandateCommand, desktop: &Desktop) -> Result<Said, Problem> {
    Ok(match command {
        MandateCommand::Suggest { file } => suggest(&file, desktop)?,
        MandateCommand::Try { file, days } => {
            let (_, says) = read(&file)?;
            let tried = desktop.office()?.0.try_mandate(&TryMandate { says, days })?;
            Said::new(trial(&tried, days), json!(tried))
        }
        MandateCommand::List { name: None } => {
            let list = desktop.office()?.0.mandates()?;
            Said::new(all(&list.mandates), json!(list))
        }
        MandateCommand::List { name: Some(name) } => {
            let ask = AcceptedAsk { mandate: key(&name)?, since: None };
            let list = desktop.office()?.0.accepted(&ask)?;
            Said::new(accepted(&ask.mandate, &list), json!(list))
        }
        MandateCommand::Pause { name, all: _, why } => {
            let mandate = name.map(|name| key(&name)).transpose()?;
            let list = desktop.office_to_write()?.pause_mandates(&PauseMandate { mandate, why })?;
            Said::new(all(&list.mandates), json!(list))
        }
        MandateCommand::Resume { name } => {
            let list = desktop.office_to_write()?.resume_mandate(&ResumeMandate { mandate: key(&name)? })?;
            Said::new(all(&list.mandates), json!(list))
        }
        MandateCommand::Undo { name, since, only, why, yes } => {
            let since = since.map(|since| start(&since, desktop)).transpose()?;
            let only = only
                .map(|one| one.version.map(|version| Dependency::new(one.key.clone(), version)).ok_or(one));
            let only = only.transpose().map_err(|one| {
                Error::Invalid(format!("name the version too, such as `--only {}@2`", one.key))
            })?;
            let mandate = key(&name)?;
            let undone = desktop.office_to_write()?.undo_mandate(&UndoMandate {
                mandate,
                since,
                only,
                why,
                yes,
                saw: None,
            })?;
            Said::new(undo(&undone), json!(undone))
        }
    })
}

/// The key of a mandate, by its name or as it is.
fn key(name: &str) -> Result<Key, Problem> {
    Mandate::key(name).ok_or_else(|| {
        Error::Invalid(format!("`{name}` cannot be the name of a mandate: use one such as `tea-prices`"))
            .into()
    })
}

/// A day begins where the project is, and a moment is what it says.
fn start(text: &str, desktop: &Desktop) -> Result<Timestamp, Problem> {
    const DAY: i64 = 24 * 3_600_000;
    if let Ok(moment) = text.parse() {
        return Ok(moment);
    }
    let ahead = locate::locate(desktop.typed.as_deref(), &desktop.here)?.utc_offset;
    let ends = Timestamp::end_of_day(text, ahead).map_err(|error| Error::Invalid(error.to_string()))?;
    Timestamp::from_millis(ends.as_millis() - DAY + 1)
        .map_err(|_| Error::Invalid(format!("`{text}` cannot be used: give a day such as 2026-05-04")).into())
}

/// Reads the file: the name, and what the mandate says.
fn read(file: &Path) -> Result<(String, Mandate), Problem> {
    let wrong = |why: String| Problem::from(Error::Invalid(format!("{}: {why}", file.display())));
    let mut all: Map<String, Value> = from_toml(&input(file)?).map_err(wrong)?;
    let name = match all.remove("name") {
        Some(Value::String(name)) => name,
        _ => return Err(wrong("`name` is missing: give it one, such as name = \"tea-prices\"".into())),
    };
    // TOML has days of its own, and they come as an object with one text.
    if let Some(day) = all.get("until").and_then(Value::as_object).and_then(|day| day.values().next()) {
        let day = day.clone();
        all.insert("until".into(), day);
    }
    let fact = Fact::new(json!({"_mandate": all}), Kind::Asserted, Status::Proposed);
    match Mandate::read(&fact) {
        Some(Ok(mandate)) => Ok((name, mandate)),
        Some(Err(problem)) => Err(wrong(problem.to_string())),
        None => Err(wrong("it holds no mandate".into())),
    }
}

fn suggest(file: &Path, desktop: &Desktop) -> Result<Said, Problem> {
    let (name, mandate) = read(file)?;
    let key = key(&name)?;
    let office = desktop.office_to_write()?;
    let fact = Fact::new(mandate.to_value(), Kind::Asserted, Status::Proposed);
    let version = office.suggest(&key, fact)?;
    let text = format!(
        "{key}  version {}\nA yes to it means: {}\nIt accepts nothing before a person {}\nTo see what it would have done:\n  factkeep mandate \
         try {}\n",
        version.0,
        visible(&in_words(&mandate)),
        office.how_to_approve(&key, version),
        file.display()
    );
    Ok(Said::new(text, json!({"mandate": key, "version": version})))
}

fn at(Dependency { key, version, .. }: &Dependency) -> String {
    format!("{key}  version {}", version.0)
}

fn some<T>(all: &[T], line: impl Fn(&T) -> String) -> String {
    let mut text: String = all.iter().take(SHOWN).map(line).collect();
    if all.len() > SHOWN {
        text += &format!("  and {} more\n", all.len() - SHOWN);
    }
    text
}

fn all(mandates: &[MandateLine]) -> String {
    if mandates.is_empty() {
        return "There are no mandates here. To suggest one:\n  factkeep mandate suggest FILE\n".into();
    }
    mandates.iter().map(line).collect()
}

fn line(one: &MandateLine) -> String {
    let mut text = match (one.approved, &one.given_by) {
        (Some(version), by) => {
            let by = by.as_deref().map(|by| format!(", given by {}", visible(by))).unwrap_or_default();
            format!("{}  version {}{by}\n", one.mandate, version.0)
        }
        (None, _) => format!("{}  nobody approved it, so it accepts nothing\n", one.mandate),
    };
    if let Some(problem) = &one.problem {
        text += &format!("  {}\n", visible(problem));
    }
    if let Some(words) = &one.in_words {
        text += &format!("  {}\n", visible(words));
    }
    if let Some(says) = &one.says {
        let scope = says.covers.scope.as_ref().map_or("the whole space".into(), |scope| format!("{scope}/"));
        let from: Vec<&str> = says.covers.from.iter().map(Key::as_str).collect();
        let over = if one.over { ", which is over" } else { "" };
        text += &format!("  covers {scope} from {}, until {}{over}\n", from.join(", "), says.until);
        let checks: Vec<String> = says.checks.iter().map(factkeep_contract::Check::name).collect();
        let checks =
            if checks.is_empty() { "none, so all it covers passes".into() } else { checks.join(", ") };
        text += &format!("  checks: {checks}\n");
    }
    if one.approved.is_some() {
        text += &format!(
            "  accepted {} today and {} in all, stopped {}, and people corrected {} of the last {}\n",
            one.today, one.accepted, one.stopped, one.corrected, one.of_last
        );
    }
    if let Some(paused) = &one.paused {
        text += &format!("  paused at {}: {}\n", paused.at, visible(&paused.why));
        for one in &paused.corrected {
            text += &format!("    {}\n", at(one));
        }
        let name = one.mandate.as_str().rsplit('/').next().unwrap_or_default();
        text += &format!("  To go on with it, as a person:\n    factkeep mandate resume {name}\n");
    }
    if let Some(waits) = one.waits {
        text += &format!("  version {} waits for a person\n", waits.0);
    }
    text
}

fn accepted(mandate: &Key, list: &AcceptedList) -> String {
    if list.accepted.is_empty() {
        return format!("Nothing that {mandate} accepted stands now.\n");
    }
    let mut text = format!("{mandate} accepted these {}, and no person approved them:\n", list.total);
    text += &some(&list.accepted, |one| format!("  {}  {}\n", at(&one.what), one.at));
    text
}

fn undo(undone: &Undone) -> String {
    let (back, kept) = (undone.back.len(), undone.kept.len());
    let mut text = match (undone.done, back) {
        (_, 0) => "Nothing is taken back.\n".to_owned(),
        (true, _) => format!("Took back {back}:\n"),
        (false, _) => format!("This would take back {back}. Nothing is written yet:\n"),
    };
    text += &some(&undone.back, |one| match one.again {
        Some(again) => format!("  {}, to the value of version {}\n", at(&one.from), again.0),
        None => format!("  {}, marked as wrong, because there was no value before\n", at(&one.from)),
    });
    if kept > 0 {
        text += &format!("These {kept} stay as they are:\n");
        text += &some(&undone.kept, |one| format!("  {}: {}\n", at(&one.now), visible(&one.why)));
    }
    if !undone.rests.is_empty() {
        let is = if undone.done { "is stale now" } else { "would be stale" };
        text += &format!("What rests on them {is}:\n");
        text += &some(&undone.rests, |one| format!("  {}\n", at(one)));
    }
    if !undone.done && back > 0 {
        text += "To do it, give the same command with --yes\n";
    }
    text
}

fn trial(tried: &Tried, days: u32) -> String {
    let mut text = format!(
        "A yes to it means: {}\nIn the last {days} days it would have accepted {} of {} changes. People decided about \
         {} of these.\n",
        visible(&tried.in_words),
        tried.accepted,
        tried.changes,
        tried.decided
    );
    if tried.mistakes_total > 0 {
        text += &format!("It would have accepted {} that a person did not:\n", tried.mistakes_total);
        text += &some(&tried.mistakes, |one| {
            format!("  {}, {}\n", at(&one.what), if one.refused { "refused" } else { "corrected" })
        });
    }
    if !tried.stopped.is_empty() {
        text += "It would have left these to a person:\n";
        text += &some(&tried.stopped, |one| format!("  {}: {}\n", at(&one.what), visible(&one.why)));
        let more = (tried.changes - tried.accepted).saturating_sub(tried.stopped.len());
        if more > 0 {
            text += &format!("  and {more} older ones\n");
        }
    }
    text
}
