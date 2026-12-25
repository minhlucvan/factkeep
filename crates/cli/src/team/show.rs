use std::path::Path;

use factkeep_app::visible;
use factkeep_contract::{Dependency, State};
use factkeep_team::shapes::{Assigned, Claimed, Inbox, Line, Outbox};
use factkeep_team::workspace::{Changes, Pulled, Sent};

pub fn nothing_ready() -> String {
    "No task is ready. To wait for one: factkeep inbox --wait\n".into()
}

fn tasks(number: usize) -> String {
    if number == 1 { "1 task".into() } else { format!("{number} tasks") }
}

fn state(state: &State) -> String {
    match state {
        State::Open => "open".into(),
        State::Claimed(claim) => format!("claimed by {} until {}", visible(&claim.by), claim.until),
        State::Waiting(why) => format!("waits for a person: {}", visible(why)),
        State::Done => "done".into(),
        State::Dropped(why) => format!("dropped: {}", visible(why)),
    }
}

pub fn line(line: &Line) -> String {
    let mut text = format!(
        "{}  version {}, {}\n  {}\n",
        line.key,
        line.version.0,
        state(&line.state),
        visible(&line.title)
    );
    if !line.blocked_by.is_empty() {
        let first: Vec<_> = line.blocked_by.iter().map(ToString::to_string).collect();
        text += &format!("  after {}\n", first.join(", "));
    }
    text
}

fn lines(all: &[Line]) -> String {
    all.iter().map(line).collect()
}

pub fn inbox(inbox: &Inbox) -> String {
    let Inbox { you, holds, ready, ready_total, .. } = inbox;
    let mut text = format!("You are {}\n", you.name);
    if !holds.is_empty() {
        text += &format!("\nYou hold {}:\n{}", tasks(holds.len()), lines(holds));
    }
    if ready.is_empty() {
        return text + "\n" + &nothing_ready();
    }
    let is = if *ready_total == 1 { "is" } else { "are" };
    text += &format!("\n{} {is} ready:\n{}", tasks(*ready_total), lines(ready));
    if *ready_total > ready.len() {
        text += &format!("and {} more\n", ready_total - ready.len());
    }
    text + "\nNext:\n  factkeep pull\n"
}

pub fn outbox(outbox: &Outbox) -> String {
    let Outbox { asked, asked_total, waits_for_approval } = outbox;
    let mut text = if asked.is_empty() {
        "You asked for nothing.\n".into()
    } else {
        format!("You asked for {}:\n{}", tasks(*asked_total), lines(asked))
    };
    if *asked_total > asked.len() {
        text += &format!("and {} more\n", asked_total - asked.len());
    }
    if !waits_for_approval.is_empty() {
        text += "\nThis waits until a person approves it:\n";
        for Dependency { key, version } in waits_for_approval {
            text += &format!("  {key}  version {}\n", version.0);
        }
    }
    text
}

pub fn claimed(claimed: &Claimed) -> String {
    let (held, task) = (&claimed.held, &claimed.task);
    let until = if let State::Claimed(claim) = &task.state { claim.until.to_string() } else { "?".into() };
    format!(
        "You hold {}@{} until {until}\n  {}\nTo work on it in a folder: factkeep pull {}\n",
        held.task,
        held.claim.0,
        visible(&task.title),
        held.task
    )
}

pub fn pulled(root: &Path, claimed: &Claimed, pulled: &Pulled) -> String {
    let mut text = format!(
        "{}\n  is in {}, with {}. Read TASK.md there first.\n",
        visible(&claimed.task.title),
        visible(&root.display().to_string()),
        if pulled.brought.len() == 1 {
            "1 new file".into()
        } else {
            format!("{} new files", pulled.brought.len())
        }
    );
    if !pulled.left.is_empty() {
        text += "You have changed these, so they stay as they are:\n";
        text += &paths(&pulled.left);
    }
    text
}

fn paths(all: &[String]) -> String {
    all.iter().map(|path| format!("  {}\n", visible(path))).collect()
}

pub fn changes(changes: &Changes) -> String {
    let Changes { new, changed, facts, next, not_sent, asides } = changes;
    let mut text = String::new();
    let some =
        [("New:", new), ("Changed:", changed), ("These stay here, because they are no results:", not_sent)];
    for (words, all) in some.into_iter().filter(|(_, all)| !all.is_empty()) {
        text += &format!("{words}\n{}", paths(all));
    }
    if *facts > 0 {
        text += &format!("facts.json: {facts} not sent yet\n");
    }
    if *next > 0 {
        text += &format!("next.json: {next} not sent yet\n");
    }
    for aside in asides {
        text += &format!("Look at {} first: it is the version of someone else\n", visible(&aside.path));
    }
    if text.is_empty() { "Nothing has changed.\n".into() } else { text }
}

pub fn written(all: &[Dependency]) -> String {
    all.iter().map(|one| format!("{}  version {}  written\n", one.key, one.version.0)).collect()
}

pub fn sent(sent: &Sent) -> String {
    let Sent { written: all, tasks, not_sent, finished } = sent;
    let mut text = written(all);
    for task in tasks {
        text += &format!("{task}  asked for\n");
    }
    if !not_sent.is_empty() {
        text += &format!("These stay here, because they are no results:\n{}", paths(not_sent));
    }
    text += match (finished, all.is_empty() && tasks.is_empty()) {
        (true, _) => "The task is finished.\n",
        (false, true) => "Nothing has changed.\n",
        (false, false) => "You still hold the task. When its goal is reached: factkeep push --done\n",
    };
    text
}

pub fn assigned(assigned: &Assigned) -> String {
    assigned.tasks.iter().map(|task| format!("{task}  asked for\n")).collect()
}
