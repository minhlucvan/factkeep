//! Briefs and threads on the command line.

use std::fmt::Write as _;
use std::path::Path;

use factkeep_app::{Error, Source, visible};
use factkeep_contract::{BriefPage, Key, Place, Version};
use factkeep_team::shapes::{
    AskBrief, BeginThread, BriefIs, BriefShown, ChangeBrief, DropBrief, ReplyInThread, SaidInThread,
    SuggestPages, Thread, ThreadsAsk, TurnThread, WriteBrief,
};
use serde_json::json;

use super::Desktop;
use super::args::{BriefCommand, ThreadCommand};
use crate::Said;
use crate::args::input;
use crate::problem::Problem;

pub fn run(command: BriefCommand, desktop: &Desktop) -> Result<Said, Problem> {
    let shown = match command {
        BriefCommand::Ask { place, text, agent } => {
            let place = match place.as_str() {
                "-" => None,
                place => Some(Key::parse(place).map_err(|error| Error::Invalid(error.to_string()))?),
            };
            desktop.office_to_write()?.ask_brief(&AskBrief { text, place, agent })?
        }
        BriefCommand::Show { brief } => desktop.office()?.0.brief(&brief)?,
        BriefCommand::Suggest { file, note, claim } => {
            let pages = pages(&file)?;
            let (office, grip) = desktop.grip(claim)?;
            office.suggest_pages(&SuggestPages { held: grip.held(), pages, note })?
        }
        BriefCommand::Change { brief, text, saw } => {
            desktop.office_to_write()?.change_brief(&ChangeBrief { brief, saw, text })?
        }
        BriefCommand::Write { brief, saw, pages: file } => {
            let office = desktop.office_to_write()?;
            let pages = match file {
                Some(file) => pages(&file)?,
                None => office.brief(&brief)?.pages,
            };
            office.write_brief(&WriteBrief { brief, saw, pages })?
        }
        BriefCommand::Drop { brief, saw } => {
            desktop.office_to_write()?.drop_brief(&DropBrief { brief, saw })?
        }
    };
    Ok(Said::new(whole(&shown), json!(shown)))
}

fn pages(file: &Path) -> Result<Vec<BriefPage>, Problem> {
    let read = serde_json::from_str(&input(file)?);
    Ok(read.map_err(|error| {
        Error::Invalid(format!(
            "the list of pages cannot be read: {error}. Write it as [{{\"key\": \"shop/porto/plan\", \"title\": \"Plan\", \
             \"about\": \"Who does what\"}}]"
        ))
    })?)
}

/// A brief in words, with what can be done next.
fn whole(brief: &BriefShown) -> String {
    let BriefShown {
        brief: key,
        version,
        is,
        text,
        place,
        agent,
        heard_at,
        quiet,
        pages,
        note,
        writes,
        reads,
    } = brief;
    let is = match is {
        BriefIs::Asked => "waits for the agent",
        BriefIs::Thinks => "the agent looks at it",
        BriefIs::Suggested => "its pages wait for you",
        BriefIs::Writes => "the agent writes",
        BriefIs::Written => "the drafts are there",
        BriefIs::Dropped => "dropped",
    };
    let whose = agent.as_ref().map_or("whoever takes it".to_owned(), Key::to_string);
    let mut said =
        format!("{key}  version {}, {is}\n  {}\n  for {whose}, below {place}\n", version.0, visible(text));
    if let Some(agent) = agent.as_ref().filter(|_| *quiet) {
        said += &match heard_at {
            Some(at) => format!("  {agent} was last heard from at {at}, so it may take long\n"),
            None => format!("  nobody has heard from {agent} yet: it begins when someone starts it\n"),
        };
    }
    for BriefPage { key, title, about } in pages {
        let about = if about.is_empty() { String::new() } else { format!(": {}", visible(about)) };
        let _ = writeln!(said, "- {key}  {}{about}", visible(title));
    }
    if !note.is_empty() {
        let _ = writeln!(said, "  {}", visible(note));
    }
    for (what, task) in [("writes them", writes), ("is for you, to read the drafts", reads)] {
        if let Some(task) = task {
            let _ = writeln!(said, "  {task} {what}");
        }
    }
    if brief.is == BriefIs::Suggested {
        let _ = writeln!(said, "Next:\n  factkeep brief write {key} --saw {}", version.0);
    }
    said
}

pub fn thread(command: ThreadCommand, desktop: &Desktop) -> Result<Said, Problem> {
    Ok(match command {
        ThreadCommand::List { page, resolved } => {
            let all = desktop.office()?.0.threads(&ThreadsAsk { page, resolved })?;
            let mut said: String = all.threads.iter().map(one).collect();
            let _ = writeln!(said, "{} open, {} resolved", all.open, all.resolved);
            Said::new(said, json!(all))
        }
        ThreadCommand::Begin { page: Source { key, version }, text, quote, element, names } => {
            let saw = version.ok_or_else(|| {
                Error::Invalid(format!("say which version of `{key}` you read, such as {key}@3"))
            })?;
            let at = if let Some(element) = element {
                Some(Place::Element(element))
            } else {
                quote.map(|quote| Place::Passage { quote, before: String::new(), after: String::new() })
            };
            let ask = BeginThread { id: None, key: Some(key), saw, text, at, mentions: names, shown: None };
            said(&desktop.office_to_write()?.begin_thread(&ask)?)
        }
        ThreadCommand::Reply { thread, text, names } => {
            let ask = ReplyInThread { thread, text, mentions: names };
            said(&desktop.office_to_write()?.reply_in_thread(&ask)?)
        }
        ThreadCommand::Resolve { thread } => turned(desktop, thread, true)?,
        ThreadCommand::OpenAgain { thread } => turned(desktop, thread, false)?,
    })
}

fn turned(desktop: &Desktop, thread: Key, resolve: bool) -> Result<Said, Problem> {
    let ask = TurnThread { thread };
    let office = desktop.office_to_write()?;
    let now = if resolve { office.resolve_thread(&ask)? } else { office.open_thread_again(&ask)? };
    Ok(Said::new(one(&now), json!(now)))
}

fn said(done: &SaidInThread) -> Said {
    let mut text = format!("{}  said about {}\n", done.thread, done.page.key);
    for question in &done.questions {
        let _ = writeln!(text, "  asked in {question}");
    }
    Said::new(text, json!(done))
}

fn one(thread: &Thread) -> String {
    let Version(about) = thread.about;
    let is = thread.resolved.as_ref().map(|by| format!(", resolved by {}", visible(&by.by)));
    let mut text = format!("{}  about version {about}{}\n", thread.thread, is.unwrap_or_default());
    if let Some(Place::Element(id)) = &thread.at {
        let _ = writeln!(text, "  on the part “{}”", visible(id));
    } else if let Some(Place::Passage { quote, .. }) = &thread.at {
        let _ = writeln!(text, "  on “{}”", visible(quote));
    }
    for said in &thread.said {
        let _ = writeln!(text, "- {}: {}", visible(&said.by), visible(&said.text));
    }
    for asked in &thread.asked {
        let _ = writeln!(text, "  {} has not answered yet", asked.agent);
    }
    text
}
