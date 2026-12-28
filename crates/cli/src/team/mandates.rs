//! Mandates on the command line: what a person approves ahead of time.

use std::path::Path;

use factkeep_app::{Error, in_words, visible};
use factkeep_contract::{Dependency, Key, Mandate, Record, Timestamp, Version, Word};
use factkeep_team::files::Hash;
use factkeep_team::shapes::{
    AcceptedAsk, AcceptedList, MandateLine, MandateList, PauseMandate, Push, ResumeMandate, Tried,
    TryMandate, UndoMandate, Undone,
};
use factkeep_team::workspace::{self, Desk};
use factkeep_team::{folder_of, read_mandate};
use serde_json::json;

use super::args::{ClaimArg, MandateCommand};
use super::{Desktop, Grip, Office};
use crate::Said;
use crate::locate;
use crate::problem::Problem;
use crate::runner::trial::Here;

/// How many lines of one kind are shown as text. As JSON they are all there.
const SHOWN: usize = 50;

pub fn run(command: MandateCommand, desktop: &Desktop) -> Result<Said, Problem> {
    Ok(match command {
        MandateCommand::Suggest { folder, name, saw } => suggest(&folder, name, saw, desktop)?,
        MandateCommand::Try { folder, name, days } => {
            let at = place(&folder, name)?;
            let says = read(&folder, &at)?;
            let ask = TryMandate { says, at: Some(at), days };
            let tried = desktop.office()?.0.try_mandate(&ask)?;
            Said::new(trial(&tried, days), json!(tried))
        }
        MandateCommand::List { name: None } => {
            let list = desktop.office()?.0.mandates()?;
            Said::new(all(&list), json!(list))
        }
        MandateCommand::List { name: Some(name) } => {
            let ask = AcceptedAsk { mandate: key(&name)?, since: None };
            let list = desktop.office()?.0.accepted(&ask)?;
            Said::new(accepted(&ask.mandate, &list), json!(list))
        }
        MandateCommand::Pause { name, all: _, why } => {
            let mandate = name.map(|name| key(&name)).transpose()?;
            let list = desktop.office_to_write()?.pause_mandates(&PauseMandate { mandate, why })?;
            Said::new(all(&list), json!(list))
        }
        MandateCommand::Resume { name } => {
            let list = desktop.office_to_write()?.resume_mandate(&ResumeMandate { mandate: key(&name)? })?;
            Said::new(all(&list), json!(list))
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

/// Where a folder goes: by the name that was given, or by its own.
fn place(folder: &Path, name: Option<String>) -> Result<Key, Problem> {
    let name = match name {
        Some(name) => name,
        None => {
            let whole = folder.canonicalize().map_err(|error| {
                Error::Invalid(format!(
                    "{} cannot be read: {error}. Name the folder of a mandate",
                    folder.display()
                ))
            })?;
            whole.file_name().unwrap_or_default().to_string_lossy().into_owned()
        }
    };
    let key = key(&name)?;
    if Mandate::is_old(&key) {
        return Err(Error::Invalid(format!(
            "`{key}` is a place from before mandates were folders: hand it in at `{}/{}`",
            Mandate::FOLDER,
            key.as_str().rsplit('/').next().unwrap_or_default()
        ))
        .into());
    }
    Ok(key)
}

/// Reads the folder as it would be handed in, and what it would mean at that place.
fn read(folder: &Path, at: &Key) -> Result<Mandate, Problem> {
    let wrong = |why: String| Problem::from(Error::Invalid(format!("{}: {why}", folder.display())));
    if !folder.is_dir() {
        return Err(wrong(format!("it is no folder: make one with `{}` in it", Mandate::FILE)));
    }
    let (_place, here) = Here::new()?;
    let made = workspace::made(&here, at.clone(), folder, None, None)?;
    let files = folder_of(&made.artifact).unwrap_or_default();
    let read = read_mandate(at, &files, |sha256| here.small(sha256));
    read.map(|read| read.mandate).map_err(|unread| wrong(unread.why))
}

fn suggest(
    folder: &Path,
    name: Option<String>,
    saw: Option<Version>,
    desktop: &Desktop,
) -> Result<Said, Problem> {
    let key = place(folder, name)?;
    let mandate = read(folder, &key)?;
    // In the folder of a task it is the result of that task.
    let (office, mut grip) = if desktop.around()?.is_some_and(|(_, list)| !list.finished) {
        let (office, grip) = desktop.grip(ClaimArg { claim: None })?;
        (office, Some(grip))
    } else {
        (desktop.office_to_write()?, None)
    };
    let before = saw.map(|saw| office.record(&key, Some(saw))).transpose()?;
    let made = workspace::made(&office, key.clone(), folder, None, before.as_ref())?;
    let pushed = office.push(&Push { held: grip.as_ref().map(Grip::held), ..super::only(made) })?;
    if let (Some(grip), Some(held)) = (&mut grip, pushed.held) {
        grip.hold(held)?;
    }
    let version = pushed.written.first().map(|one| one.version);
    let version = version.ok_or_else(|| Problem::new("storage", "the store named no version"))?;
    let end = if grip.is_some() {
        "It is a result of your task. To finish that:\n  factkeep push --done\n"
    } else {
        ""
    };
    let text = format!(
        "{key}  version {}\nA yes to it means: {}\nIt accepts nothing before a person {}\nTo see what it would have done:\n  factkeep mandate \
         try {}\n{end}",
        version.0,
        visible(&in_words(&mandate)),
        office.how_to_approve(&key, version),
        folder.display()
    );
    Ok(Said::new(text, json!({"mandate": key, "version": version})))
}

/// What a person types for it: its name, or its key if it is not at the top of the space.
fn short(key: &Key) -> &str {
    if Mandate::home(key).is_none() { Mandate::name(key) } else { key.as_str() }
}

/// Words that name places, as text.
fn told(words: &[Word]) -> String {
    let one = |word: &Word| match word {
        Word::Text(text) | Word::Day(text) => visible(text),
        Word::Place(key) => key.to_string(),
    };
    words.iter().map(one).collect()
}

/// That each of these must say yes too, for whoever decides.
fn only_with(around: &[Key]) -> String {
    if around.is_empty() {
        return String::new();
    }
    let all: Vec<String> = around.iter().map(Key::to_string).collect();
    format!("It stands inside {}, and a change counts only where that says yes too.\n", all.join(" and "))
}

/// Who decides in place of this mandate, if a person takes it away. Nothing if nobody does.
pub fn without(office: &Office, key: &Key) -> Result<Option<String>, Problem> {
    let list = office.mandates()?.mandates;
    let line = list.into_iter().find(|line| line.mandate == *key);
    Ok(line.map(|line| told(&line.without)).filter(|words| !words.is_empty()))
}

/// All of a version that a person has to see before they say yes. It decides nothing.
pub fn whole(office: &Office, record: &Record) -> Result<Said, Problem> {
    let Record { key, version, .. } = record;
    let wrong = |why: String| Problem::from(Error::Invalid(why));
    let files = folder_of(&record.fact.value).ok_or_else(|| {
        wrong(format!("`{key}` is a page that holds no mandate, so there is nothing to approve"))
    })?;
    let fetch = |sha256: &str| -> Result<Vec<u8>, String> {
        let hash: Hash = sha256.parse().map_err(|_| format!("`{sha256}` is no SHA-256"))?;
        let mut bytes = Vec::new();
        office.fetch(&hash, &mut bytes).map_err(|refusal| refusal.message)?;
        if Hash::of(&bytes) != hash {
            return Err("it came with other bytes than were handed in".into());
        }
        Ok(bytes)
    };
    let read = read_mandate(key, &files, fetch)
        .map_err(|unread| wrong(format!("version {} of `{key}` cannot count: {}", version.0, unread.why)))?;
    let properties = files.get(Mandate::FILE).map(|file| fetch(&file.sha256)).transpose().map_err(wrong)?;
    let properties = String::from_utf8_lossy(&properties.unwrap_or_default()).into_owned();
    let names: Vec<&str> = files.keys().map(String::as_str).collect();
    let words = in_words(&read.mandate);
    let line = office.mandates()?.mandates.into_iter().find(|line| line.mandate == *key);
    let around = line.map(|line| line.around).unwrap_or_default();
    let part = |title: &str, text: &str| {
        let lines: String = text.lines().map(|line| format!("  {}\n", visible(line))).collect();
        format!("{title}:\n{lines}")
    };
    let mut text = format!(
        "{key}  version {}. Nothing is decided yet.\nA yes to it means: {}\n",
        version.0,
        visible(&words)
    );
    text += &only_with(&around);
    text += &part("Its properties, which decide", &properties);
    if !read.words.trim().is_empty() {
        text += &part("The words of whoever wrote it, which decide nothing", &read.words);
    }
    text += &format!(
        "Its files: {}\nTo say yes to this version:\n  factkeep approve {key} --saw {}\n",
        names.join(", "),
        version.0
    );
    let json = json!({
        "key": key, "version": version, "decided": false, "in_words": words, "properties": properties,
        "words": read.words, "files": names, "around": around,
    });
    Ok(Said::new(text, json))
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

fn all(MandateList { mandates, old }: &MandateList) -> String {
    let mut text = String::new();
    if mandates.is_empty() {
        text += "There are no mandates here. To suggest one:\n  factkeep mandate suggest FOLDER\n";
    }
    text.extend(mandates.iter().map(line));
    if !old.is_empty() {
        let (count, is) = if old.len() == 1 {
            ("1 old one".into(), "is")
        } else {
            (format!("{} old ones", old.len()), "are")
        };
        text += &format!("{count} from before mandates were folders {is} here, and accepts nothing:\n");
        text += &some(old, |key| format!("  {key}\n"));
        text += "To use one again, write it as a folder with a mandate.toml, and hand that in:\n  factkeep mandate suggest FOLDER\n";
    }
    text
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
    if !one.around.is_empty() {
        text += &format!("  {}", only_with(&one.around));
    }
    if !one.held.is_empty() {
        text += &format!("  {}\n", told(&one.held));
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
    if let Some(why) = &one.without_giver {
        text += &format!("  It accepts nothing: {}\n", visible(why));
        if one.waits.is_some() {
            text += &format!(
                "  To go on with it, as a person who may approve, look at it and say yes:\n    factkeep approve {}\n",
                one.mandate
            );
        }
    }
    if let Some(paused) = &one.paused {
        text += &format!("  paused at {}: {}\n", paused.at, visible(&paused.why));
        for one in &paused.corrected {
            text += &format!("    {}\n", at(one));
        }
        let name = short(&one.mandate);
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
    text += &only_with(&tried.around);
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
