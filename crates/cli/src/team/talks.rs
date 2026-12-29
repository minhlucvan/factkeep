//! Writing to an agent that a harness runs, stopping it, and looking at what it does.

use std::fmt::Write as _;

use factkeep_app::{Error, visible};
use factkeep_contract::{Halt, Heard, Key, Message, Saying};
use factkeep_team::shapes::{MessageLine, Messages, StepGoes, Work, WriteMessage};
use serde_json::json;

use super::Desktop;
use super::args::AgentCommand;
use crate::Said;
use crate::problem::Problem;

fn named(name: &str) -> Result<Key, Problem> {
    let name = name.strip_prefix("agents/").unwrap_or(name);
    Ok(Key::parse(&format!("agents/{name}")).map_err(|error| Error::Invalid(error.to_string()))?)
}

pub fn run(command: AgentCommand, desktop: &Desktop) -> Result<Said, Problem> {
    let say = |name: &str, says: Saying, after: &str| -> Result<Said, Problem> {
        let agent = named(name)?;
        let written =
            desktop.office_to_write()?.write_message(&WriteMessage { agent: agent.clone(), says })?;
        Ok(Said::new(
            format!("{agent}  {after}\nSee what became of it: factkeep agent talk {name}\n"),
            json!(written),
        ))
    };
    match command {
        AgentCommand::Say { name, words, now } => {
            let after =
                if now { "stops its turn and hears this" } else { "hears this when its turn is over" };
            say(&name, Saying::Words { text: words, now }, after)
        }
        AgentCommand::Stop { name, why } => say(&name, Saying::Stop { why }, "shall stop"),
        AgentCommand::GoOn { name } => say(&name, Saying::GoOn {}, "may work again"),
        AgentCommand::Off { name } => say(&name, Saying::Off {}, "shall stop, and stay off"),
        AgentCommand::Talk { name } => {
            let talk = desktop.office_here()?.messages(&named(&name)?, false)?;
            Ok(Said::new(talk_in_words(&talk), json!(talk)))
        }
        AgentCommand::Work { name } => {
            let agent = named(&name)?;
            let work = desktop.office_here()?.work(&agent)?;
            Ok(Said::new(work_in_words(&agent, &work), json!(work)))
        }
        AgentCommand::Pull { .. } | AgentCommand::Take { .. } => {
            Err(Error::Invalid("this command works with a folder".into()).into())
        }
    }
}

fn talk_in_words(talk: &Messages) -> String {
    let mut text = String::new();
    if talk.more {
        text += "There are older messages: `factkeep find --scope sys/messages` lists them.\n";
    }
    if talk.messages.is_empty() {
        text += "Nobody has written to it yet.\n";
    }
    for MessageLine { message: Message { says, by, at, state }, .. } in &talk.messages {
        let what = match says {
            Saying::Words { text, now: false } => visible(text),
            Saying::Words { text, now: true } => format!("(at once) {}", visible(text)),
            Saying::Stop { why } if why.is_empty() => "Stop".into(),
            Saying::Stop { why } => format!("Stop: {}", visible(why)),
            Saying::GoOn {} => "Go on".into(),
            Saying::Off {} => "Turn off".into(),
            Saying::On {} => "Turned on".into(),
        };
        _ = writeln!(text, "{at}  {}\n  {}", visible(by), what.replace('\n', "\n  "));
        let answer = match state {
            Heard::Waits {} => "waits".into(),
            Heard::Given { at } => format!("the agent has it since {at}"),
            Heard::Done { text, .. } if text.is_empty() => "done".into(),
            Heard::Done { text, .. } => visible(text),
            Heard::Lost { why, .. } => format!("not answered: {}", visible(why)),
        };
        _ = writeln!(text, "    > {}", answer.replace('\n', "\n    > "));
    }
    if let Some(Halt { off, by, why, arrived, .. }) = &talk.halted {
        let how = if *off { "It was turned off" } else { "It was stopped" };
        let why = if why.is_empty() { String::new() } else { format!(": {}", visible(why)) };
        let way = if *off {
            format!("Someone at its computer turns it on: factkeep runner on {}", talk.agent)
        } else {
            format!("It goes on when you write to it, or with: factkeep agent go-on {}", talk.agent)
        };
        _ = writeln!(text, "\n{how} by {}{why}. {way}", visible(by));
        if !arrived {
            text += "Its runner has not done that yet. An agent that cannot be reached goes on until its claim ends.\n";
        }
    }
    match talk.heard_at {
        Some(at) if talk.quiet => {
            _ = writeln!(text, "\nIts runner was last heard from at {at}, so it seems to be off.")
        }
        None => text += "\nNo runner of it was ever heard from.\n",
        Some(_) => {}
    }
    text
}

fn work_in_words(agent: &Key, work: &Work) -> String {
    let at = work.at.as_ref().map(|at| format!(" on {at}")).unwrap_or_default();
    let mut text = match (work.runs, work.told_at) {
        (true, _) => format!("{agent} works{at}\n"),
        (false, Some(told)) => format!("{agent} does nothing now. It ended{at} at {told}\n"),
        (false, None) => format!("{agent} has done nothing since the server started\n"),
    };
    for step in &work.steps {
        let is = match step.is {
            StepGoes::Runs => "runs  ",
            StepGoes::Done => "done  ",
            StepGoes::Failed => "failed",
        };
        _ = writeln!(text, "  {is}  {}", visible(&step.what));
    }
    text
}
