//! Playbooks and their runs on the command line.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use factkeep_app::{Error, Place, visible};
use factkeep_contract::{Dependency, Key, Run, Said as Because};
use factkeep_team::shapes::{
    Decided, PlaybookLine, PlaybooksAsk, RunIs, RunLine, RunStory, RunsAsk, Skip, Start, StepAt, StepIs,
    StepLine, Stop,
};
use serde_json::json;

use super::Desktop;
use super::args::PlaybookCommand;
use crate::Said;
use crate::problem::Problem;

/// How many runs the list shows as text. As JSON it has them all.
const SHOWN: usize = 50;

pub fn run(command: PlaybookCommand, desktop: &Desktop) -> Result<Said, Problem> {
    Ok(match command {
        PlaybookCommand::List { scope } => {
            let office = desktop.office()?.0;
            let scope = scope.map(Place::into_key);
            let all = office.playbooks(&PlaybooksAsk { scope: scope.clone() })?.playbooks;
            let runs = office.runs(&RunsAsk { scope, going: true, of: None })?.runs;
            Said::new(list(&all, &runs), json!({"playbooks": all, "runs": runs}))
        }
        PlaybookCommand::Show { key } if is_run(&key) => told(&desktop.office()?.0.run(&key)?),
        PlaybookCommand::Show { key } => {
            let line = desktop.office()?.0.playbook(&key)?;
            Said::new(whole(&line), json!(line))
        }
        PlaybookCommand::Start { name, scope, on, why } => {
            let mut works_on = BTreeMap::new();
            for (kind, key) in on {
                if works_on.insert(kind.clone(), key).is_some() {
                    let problem =
                        format!("--on names `{kind}` twice: a run works on one artifact of each kind");
                    return Err(Error::Invalid(problem).into());
                }
            }
            let ask = Start { playbook: name, scope: scope.into_key(), works_on, why };
            let started = desktop.office_to_write()?.start(&ask)?;
            let mut text = format!("{}  started from {}\n", started.run, at(&started.playbook));
            for (step, task) in &started.tasks {
                text += &format!("  {step}  {task}\n");
            }
            text += &format!("Next:\n  factkeep playbook show {}\n", started.run);
            Said::new(text, json!(started))
        }
        PlaybookCommand::Skip { run, step, why } => {
            told(&desktop.office()?.0.skip(&Skip { run, step, why })?)
        }
        PlaybookCommand::Stop { run, why } => told(&desktop.office()?.0.stop(&Stop { run, why })?),
    })
}

/// Whether this names a run and not a playbook.
fn is_run(key: &Key) -> bool {
    key.as_str().strip_prefix(Run::SCOPE).is_some_and(|rest| rest.starts_with('/'))
}

/// What a no did to the steps of runs and to other tasks.
pub fn after_a_decision(
    Decided { opened, begun, opened_tasks, begun_tasks, stands, mandates, .. }: &Decided,
) -> String {
    let mut text = String::new();
    if let Some(stands) = stands {
        text += &format!("It stands at {} as version {}\n", stands.key, stands.version.0);
    }
    for one in mandates {
        text += &format!(
            "It brought the mandate {} as version {}, which accepts nothing before a yes of its own. To see it:\n  \
             factkeep approve {}\n",
            one.key, one.version.0, one.key
        );
    }
    for task in opened_tasks {
        text += &format!("The task {task} is open again, with what you said\n");
    }
    for task in begun_tasks {
        text += &format!("Nothing is open again, because {task} comes after it and has begun\n");
    }
    for StepAt { run, step } in opened {
        text += &format!("The step `{step}` of {run} is open again, with what you said\n");
    }
    for StepAt { run, step } in begun {
        text += &format!(
            "Nothing is open again in {run}, because its step `{step}` has begun. To end it:\n  factkeep playbook stop \
             {run} WHY\n"
        );
    }
    text
}

fn told(story: &RunStory) -> Said {
    Said::new(show(story), json!(story))
}

fn at(Dependency { key, version, .. }: &Dependency) -> String {
    format!("{key}  version {}", version.0)
}

fn because(Because { by, at, why }: &Because) -> String {
    format!("by {}: {}, at {at}", visible(by), visible(why))
}

fn list(all: &[PlaybookLine], runs: &[RunLine]) -> String {
    let mut text = if all.is_empty() {
        "There are no playbooks here. One is a folder such as sales/playbooks/win with a playbook.toml.\n"
            .into()
    } else {
        all.iter().map(line).collect::<String>()
    };
    if !runs.is_empty() {
        text += "\nThese runs go on:\n";
        for RunLine { run, playbook, scope, decide, .. } in runs.iter().take(SHOWN) {
            _ = writeln!(text, "{run}  {} for {scope}", at(playbook));
            text += &waits(decide);
        }
        if runs.len() > SHOWN {
            _ = writeln!(text, "and {} more", runs.len() - SHOWN);
        }
    }
    if let Some(ready) = all.iter().find(|line| line.approved.is_some()) {
        text += &format!("\nNext:\n  factkeep playbook show {}\n", ready.key);
        text += &how_to_start(ready);
    }
    text
}

fn how_to_start(line: &PlaybookLine) -> String {
    let name = line.key.as_str().rsplit('/').next().unwrap_or_default();
    let kinds = line.playbook.iter().flat_map(|playbook| playbook.works_on.keys());
    let on: String = kinds.map(|kind| format!(" --on {kind}=KEY")).collect();
    format!("  factkeep playbook start {name} --scope SCOPE{on}\n")
}

fn line(line: &PlaybookLine) -> String {
    let mut text = match (line.approved, line.newer) {
        (Some(version), None) => format!("{}  version {}\n", line.key, version.0),
        (Some(version), Some(newer)) => {
            format!("{}  version {}, and version {} waits for approval\n", line.key, version.0, newer.0)
        }
        (None, newer) => {
            let newest = newer.map_or(0, |newer| newer.0);
            format!("{}  version {newest}, not approved, so nobody can start it\n", line.key)
        }
    };
    if let Some(playbook) = &line.playbook {
        _ = writeln!(text, "  {}", visible(&playbook.title));
        let kinds: Vec<_> = playbook.works_on.keys().map(|kind| visible(kind)).collect();
        if !kinds.is_empty() {
            _ = writeln!(text, "  works on {}", kinds.join(", "));
        }
    }
    if let Some(problem) = &line.problem {
        _ = writeln!(text, "  cannot be read: {}", visible(problem));
    }
    let runs = line.runs;
    if runs.going + runs.kept + runs.skipped + runs.stopped > 0 {
        _ = writeln!(
            text,
            "  runs: {} going, {} kept every step, {} skipped one, {} stopped",
            runs.going, runs.kept, runs.skipped, runs.stopped
        );
    }
    text
}

/// One playbook with its steps.
fn whole(all: &PlaybookLine) -> String {
    let mut text = line(all);
    let Some(playbook) = &all.playbook else { return text };
    _ = writeln!(text, "  when: {}", visible(&playbook.when));
    if let Some(owner) = &playbook.owner {
        _ = writeln!(text, "  {owner} looks after it");
    }
    for never in &playbook.never {
        _ = writeln!(text, "  never: {}", visible(never));
    }
    for (kind, about) in &playbook.works_on {
        _ = writeln!(text, "  {}: {}", visible(kind), visible(about));
    }
    for step in &playbook.steps {
        _ = writeln!(text, "\n{}  {}", step.name, visible(&step.title));
        _ = writeln!(text, "  done when: {}", visible(&step.done_when));
        let agent: Vec<String> = step.agent.iter().map(ToString::to_string).collect();
        for (what, names) in [
            ("for", &agent),
            ("after", &step.after),
            ("reads", &step.reads),
            ("gives", &step.gives),
            ("not by who did", &step.not_by),
        ] {
            if !names.is_empty() {
                _ = writeln!(text, "  {what} {}", visible(&names.join(", ")));
            }
        }
        if step.needs_yes {
            text += "  a person must approve what it gave\n";
        }
        let count = all.steps.get(&step.name).copied().unwrap_or_default();
        if count.noes > 0 {
            _ = writeln!(text, "  refused {} of {}", count.noes, count.decided);
        }
    }
    if all.approved.is_some() {
        text += "\nNext:\n";
        text += &how_to_start(all);
    }
    text
}

fn waits(decide: &[Dependency]) -> String {
    let one = |Dependency { key, version, .. }: &Dependency| {
        format!("  waits for a yes: factkeep approve {key} --saw {}\n", version.0)
    };
    decide.iter().map(one).collect()
}

/// One run with its steps.
fn show(story: &RunStory) -> String {
    let RunStory { line, works_on, why, steps, stopped, .. } = story;
    let stage = match line.stage {
        RunIs::Going => "goes on",
        RunIs::Kept => "kept every step",
        RunIs::Skipped => "ended, and a step was skipped",
        RunIs::Stopped => "stopped",
    };
    let mut text = format!("{}  {stage}\n  {} for {}\n", line.run, at(&line.playbook), line.scope);
    _ = writeln!(text, "  started by {} at {}", visible(&line.started_by), line.started_at);
    if let Some(stopped) = stopped {
        _ = writeln!(text, "  stopped {}", because(stopped));
    }
    if !why.is_empty() {
        // Anyone may have written it.
        _ = writeln!(text, "  began with: {}", visible(why));
    }
    for (kind, key) in works_on {
        _ = writeln!(text, "  {}: {key}", visible(kind));
    }
    text += "\n";
    steps.iter().for_each(|one| text += &step(one));
    if line.stage == RunIs::Going {
        text += &format!("\nOnly a person can end it early:\n  factkeep playbook stop {} WHY\n", line.run);
    }
    text
}

fn step(line: &StepLine) -> String {
    let stage = match line.stage {
        StepIs::Ready => "ready",
        StepIs::Blocked => "waits for something before it",
        StepIs::Claimed => "someone works on it",
        StepIs::Undecided => "done, and waits for a yes",
        StepIs::Waiting => "waits for a person",
        StepIs::Passed => "passed",
        StepIs::Skipped => "skipped",
        StepIs::Dropped => "will not be done",
    };
    let mut text = format!("{}  {stage}\n  {}\n", line.name, visible(&line.title));
    if let Some(agent) = &line.agent {
        _ = writeln!(text, "  for {agent}");
    }
    if !line.by.is_empty() {
        _ = writeln!(text, "  done by {}", visible(&line.by.join(", ")));
    }
    for gave in &line.gave {
        _ = writeln!(text, "  gave {}", at(gave));
    }
    for stays in &line.stays {
        _ = writeln!(text, "  left {} as it is: {}", stays.key, visible(&stays.why));
    }
    if line.noes > 0 {
        _ = writeln!(text, "  refused {} times", line.noes);
    }
    if !line.not_for.is_empty() {
        _ = writeln!(text, "  not for {}", visible(&line.not_for.join(", ")));
    }
    if let Some(why) = line.why.as_ref().filter(|_| line.skipped.is_none()) {
        _ = writeln!(text, "  {}", visible(why));
    }
    if let Some(skipped) = &line.skipped {
        _ = writeln!(text, "  skipped {}", because(skipped));
    }
    text + &waits(&line.decide)
}
