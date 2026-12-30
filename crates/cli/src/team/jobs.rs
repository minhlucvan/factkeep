//! Jobs and their plans on the command line.

use std::fmt::Write as _;
use std::path::Path;

use factkeep_app::{Error, Source, visible};
use factkeep_contract::Dependency;
use factkeep_team::shapes::{
    AnswerPlan, BeginJob, ChangePlan, GivePlan, GiveTask, JobIs, JobShown, PlanShown, PlanStep, PlanWill,
    StartPlan, ThreadAnswer,
};
use serde_json::json;

use super::args::{JobCommand, PlanCommand};
use super::{Desktop, show};
use crate::Said;
use crate::args::input;
use crate::problem::Problem;

pub fn job(command: JobCommand, desktop: &Desktop) -> Result<Said, Problem> {
    let shown = match command {
        JobCommand::Begin { text, title, writing, done_when, below, inputs, plan } => desktop
            .office_to_write()?
            .begin_job(&BeginJob { text, title, writing, done_when, below, inputs, plan })?,
        JobCommand::Give { task, saw, plan } => {
            let line = desktop.office_to_write()?.give_task(&GiveTask { task, saw, plan })?;
            return Ok(Said::new(show::line(&line), json!(line)));
        }
        JobCommand::Show { task } => desktop.office()?.0.job(&task)?,
    };
    Ok(Said::new(whole(&shown), json!(shown)))
}

pub fn plan(command: PlanCommand, desktop: &Desktop) -> Result<Said, Problem> {
    let shown = match command {
        PlanCommand::Give { file, saw, answers, note, claim } => {
            let text = input(&file)?;
            let answers = answers.map(|file| said(&file)).transpose()?.unwrap_or_default();
            let (office, grip) = desktop.grip(claim)?;
            office.give_plan(&GivePlan { held: grip.held(), text, saw, answers, note })?
        }
        PlanCommand::Change { task, text, saw, thread } => {
            desktop.office_to_write()?.change_plan(&ChangePlan { task, saw, text, at: None, thread })?
        }
        PlanCommand::Answer { task, question, answer } => {
            desktop.office_to_write()?.answer_plan(&AnswerPlan { task, question, answer })?
        }
        PlanCommand::Start { task, saw, seal, agents } => {
            let agents = agents.into_iter().map(|Source { key, version }| {
                let version = version.ok_or_else(|| {
                    Error::Invalid(format!("say which version of `{key}` you read, such as {key}@1"))
                });
                version.map(|version| Dependency::new(key, version))
            });
            let agents = agents.collect::<Result<_, _>>()?;
            desktop.office_to_write()?.start_plan(&StartPlan { task, saw, seal, agents })?
        }
    };
    Ok(Said::new(whole(&shown), json!(shown)))
}

fn said(file: &Path) -> Result<Vec<ThreadAnswer>, Problem> {
    let read = serde_json::from_str(&input(file)?);
    Ok(read.map_err(|error| {
        Error::Invalid(format!(
            "the answers cannot be read: {error}. Write them as [{{\"thread\": \"sys/reviews/...\", \"text\": \"...\"}}]"
        ))
    })?)
}

/// Words of a person or an agent, each line with this space before it. An empty line stays empty.
fn in_lines(space: &str, words: &str) -> String {
    let line = |line: &str| if line.is_empty() { "\n".into() } else { format!("{space}{}\n", visible(line)) };
    words.lines().map(line).collect()
}

/// A job in words, with what can be done next.
fn whole(job: &JobShown) -> String {
    let is = match job.is {
        JobIs::Asked => "nobody has begun",
        JobIs::Plans => "an agent works on it",
        JobIs::PlanWaits => "its plan waits for a yes",
        JobIs::Works => "its tasks go on",
        JobIs::LastLook => "its tasks are over, and an agent looks at what came of them",
        JobIs::Done => "done",
        JobIs::Dropped => "dropped",
    };
    let mut text = format!("{}  version {}, {is}\n{}", job.task, job.version.0, in_lines("  ", &job.want));
    if let Some(page) = &job.page {
        let _ = writeln!(text, "  its page is {}", page.key);
    }
    for line in &job.done_when {
        let _ = writeln!(text, "  done when: {}", visible(line));
    }
    if !job.note.is_empty() {
        text += &in_lines("  ", &job.note);
    }
    if let Some(plan) = &job.plan {
        text += &planned(plan);
    }
    for task in &job.tasks {
        let who = task.who.as_ref().map(|who| format!(", {who}")).unwrap_or_default();
        let _ = writeln!(text, "- {}  {}{who}", task.line.key, visible(&task.line.title));
        if let Some(why) = &task.why {
            text += &in_lines("    ", why);
        }
    }
    if let Some(plan) = job.plan.as_ref().filter(|plan| plan.may_start) {
        let _ = write!(
            text,
            "Next:\n  factkeep plan start {} --saw {} --seal {}",
            job.task, plan.page.version.0, plan.seal
        );
        for agent in &plan.agents {
            let _ = write!(text, " --agent {}@{}", agent.key, agent.version.0);
        }
        text.push('\n');
    }
    text
}

fn planned(plan: &PlanShown) -> String {
    let mut text = format!("  the plan is {}, version {}\n", plan.page.key, plan.page.version.0);
    let unsure = |step: usize| {
        let all = plan.unsure.iter().chain(&plan.stops).filter(|one| one.step == step);
        all.map(|one| format!("     ? {}\n", visible(&one.why))).collect::<String>()
    };
    for (at, step) in plan.steps.iter().enumerate() {
        text += &one(at + 1, step);
        text += &unsure(at + 1);
    }
    text += &unsure(0);
    for question in &plan.questions {
        let answer = question.answer.as_ref();
        let answer = answer.map_or("no answer yet".to_owned(), |one| format!("{}: {}", one.by, one.answer));
        if answer.contains('\n') {
            let _ = write!(text, "  it asks: {}\n{}", visible(&question.text), in_lines("    ", &answer));
        } else {
            let _ = writeln!(text, "  it asks: {} ({})", visible(&question.text), visible(&answer));
        }
    }
    for agent in &plan.agents {
        let _ =
            writeln!(text, "  a yes lets in {}, by its handbook in version {}", agent.key, agent.version.0);
    }
    for goes in &plan.goes {
        let _ = writeln!(text, "  a yes takes away {}  {}", goes.task, visible(&goes.title));
    }
    text
}

fn one(number: usize, step: &PlanStep) -> String {
    let will = match step.will {
        PlanWill::Begin => "",
        PlanWill::Stay => " (goes on)",
        PlanWill::Change => " (changes)",
        PlanWill::IsDone => " (done)",
    };
    let mut text = format!("  {number}. {}{will}\n", visible(&step.title));
    if let Some(who) = &step.who {
        let _ = writeln!(text, "     only {who}");
    }
    if !step.writes.is_empty() {
        let places: Vec<String> = step.writes.iter().map(|place| place.key.to_string()).collect();
        let _ = writeln!(text, "     writes at {}", places.join(", "));
    }
    let numbers = |all: &[usize]| all.iter().map(usize::to_string).collect::<Vec<_>>().join(", ");
    if !step.after.is_empty() {
        let _ = writeln!(text, "     after {}", numbers(&step.after));
    }
    text
}
