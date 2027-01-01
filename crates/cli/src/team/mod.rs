//! What an agent does with its tasks, on a server or on a store without one.

mod args;
mod briefs;
mod canvas;
mod jobs;
mod mandates;
pub(crate) mod office;
mod playbooks;
mod show;
mod suggestions;
mod talks;

use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::time::Duration;

use factkeep_app::{Address, Error, Place, Source, visible};
use factkeep_contract::{
    Act, Artifact, Author, CellAt, CellValue, Clock, Dependency, DocumentEdit, Key, Mandate, State, Version,
};
use factkeep_server::offered;
use factkeep_team::folder_of;
use factkeep_team::shapes::{
    Answer, Ask, Assign, ClaimAsk, Edit, EditedPage, GiveUp, HandOver, Held, Inbox, Judge, Made, NewTask,
    Push, Pushed, Query, ReadDocument, Reply, Stage, TakeBack, TipsAsk,
};
use factkeep_team::workspace::{self, Desk, From, List, Workspace};
use serde_json::{Value, json};

use args::PluginCommand;
use args::{AgentCommand, ArtifactCommand, ClaimArg};
pub use args::{RunnerCommand, TeamCommand};
use office::Answered;
pub use office::{Beside, Me, Office, Waits, files_of, page_of, refusal, text_page, whole_pages};

use crate::args::input;
use crate::locate::{self, Located};
use crate::problem::Problem;
use crate::settings;
use crate::{Said, runner};

/// So many seconds does a new question wait for its answer. Many programs of agents stop a command after two minutes.
const ANSWER: u64 = 100;

/// Who types, and where.
pub struct Desktop {
    pub here: PathBuf,
    /// The store on the command line.
    pub typed: Option<String>,
    pub author: Author,
    pub clock: Clock,
}

/// What waits for an agent.
#[derive(Default)]
pub struct Work {
    /// How many tasks it could claim now.
    pub ready: usize,
    /// How many it holds.
    pub holds: usize,
    /// The agents without a window that have work, with their tasks. Only admin looks after them.
    pub beside: Beside,
}

impl Work {
    fn is_some(&self) -> bool {
        self.ready + self.holds + self.beside.len() > 0
    }
}

/// The agent that comes with a space, and looks after the ones without a window.
pub const ADMIN: &str = "agents/admin";

/// What waits for this agent. With `waits` it can take a while, and still find nothing.
/// `is_new` says of an agent and its tasks whether admin should hear of them now.
fn work(
    office: &Office,
    is_admin: bool,
    waits: bool,
    is_new: impl Fn(&Key, &[String]) -> bool,
) -> Answered<Work> {
    let one = |inbox: Inbox, beside| Work { ready: inbox.ready_total, holds: inbox.holds.len(), beside };
    if !is_admin {
        return Ok(one(office.inbox(waits.then_some(None))?, Beside::new()));
    }
    let (mut beside, upto) = office.beside()?;
    beside.retain(|agent, tasks| is_new(agent, tasks));
    let found = one(office.inbox(None)?, beside);
    if waits && !found.is_some() {
        // What was written while it looked ends this at once.
        office.changed(upto)?;
    }
    Ok(found)
}

/// A task that is held: by the folder around us, or by a claim that was named.
enum Grip {
    Folder(Box<Workspace>),
    Named(Held),
}

impl Grip {
    fn held(&self) -> Held {
        match self {
            Self::Folder(folder) => folder.held().clone(),
            Self::Named(held) => held.clone(),
        }
    }

    fn hold(&mut self, held: Held) -> Result<(), Problem> {
        match self {
            Self::Folder(folder) => folder.hold(held)?,
            Self::Named(old) => *old = held,
        }
        Ok(())
    }
}

impl Desktop {
    /// The store that is named, and this running copy.
    fn office(&self) -> Result<(Office, From), Problem> {
        let Located { address, .. } = locate::locate(self.typed.as_deref(), &self.here)?;
        self.at(address, locate::instance(&self.author)?, &self.here)
    }

    /// The store around this folder, as this running copy.
    pub fn office_here(&self) -> Result<Office, Problem> {
        Ok(self.office()?.0)
    }

    /// The same as a runner. Each has a name of its own, so that two on one computer do not take the same question.
    pub fn office_of_runner(&self) -> Result<Office, Problem> {
        let Located { address, .. } = locate::locate(self.typed.as_deref(), &self.here)?;
        Ok(self.at(address, settings::new_instance("runner"), &self.here)?.0)
    }

    /// The same as an agent that the runner starts, with the login of that agent, or `None` if it has none here.
    pub fn office_of_agent(&self, agent: &Key) -> Result<Option<(Office, From)>, Problem> {
        self.office_of_agent_as(agent, settings::new_instance("runner"))
    }

    /// The same under the name of an earlier running copy, to end what that one began.
    pub fn office_of_agent_as(
        &self,
        agent: &Key,
        instance: String,
    ) -> Result<Option<(Office, From)>, Problem> {
        let Located { address, .. } = locate::locate(self.typed.as_deref(), &self.here)?;
        let office = Office::open_as(agent, &address, &self.here, &instance, self.clock.clone())?;
        let from = From { store: address.to_string(), instance, agent: Some(agent.clone()) };
        Ok(office.map(|office| (office, from)))
    }

    /// Asks a tool, or looks at an earlier question, or lists the tools.
    fn query(
        &self,
        tool: Option<Key>,
        question: Option<String>,
        no_wait: bool,
        wait: Option<u64>,
        event: Option<String>,
    ) -> Result<Said, Problem> {
        let office = self.office_to_write()?;
        let Some(tool) = tool else {
            let list = office.tools()?;
            return Ok(Said::new(show::tools(&list), json!(list)));
        };
        let (asked, wait) = if tool.as_str().starts_with("sys/tasks/") {
            if question.is_some() {
                let problem = "a task has its question already: name the tool to ask another one";
                return Err(Error::Invalid(problem.into()).into());
            }
            if event.is_some() {
                let problem = "an event belongs to a new question: name the tool to ask";
                return Err(Error::Invalid(problem.into()).into());
            }
            (office.queried(&tool, 0)?, wait.unwrap_or(0))
        } else {
            let question = question.ok_or_else(|| {
                Error::Invalid(format!("say what you want to know: factkeep query {tool} 'YOUR QUESTION'"))
            })?;
            (office.query(&Query { tool, question, event })?, wait.unwrap_or(ANSWER))
        };
        let asked = if no_wait || asked.is_over() { asked } else { office.queried(&asked.task, wait)? };
        if let Some(why) = asked.why.as_ref().filter(|_| asked.stage != Stage::Done) {
            let says = format!("`{}` gave no answer to {}: {why}", asked.tool, asked.task);
            return Err(Problem::new("failed", says));
        }
        Ok(Said {
            found_problems: !no_wait && !asked.is_over(),
            ..Said::new(show::asked(&asked), json!(asked))
        })
    }

    /// What waits for this agent now.
    pub fn waiting(&self) -> Result<Work, Problem> {
        let office = self.office()?.0;
        Ok(work(&office, office.me()?.name == ADMIN, false, |_, _| true)?)
    }

    /// Waits until there is work, and counts it for this day. `None` means that this agent began `most` today already.
    /// If the window is not this agent any more, it finds nothing.
    pub fn wait_for_work(&self, most: u32, is_still: impl Fn() -> bool) -> Result<Option<Work>, Problem> {
        let office = self.office()?.0;
        let me = office.me()?;
        let place = |agent: &Key| {
            ["woken", &me.store, me.workspace.as_deref().unwrap_or_default(), agent.as_str()].join(" ")
        };
        // If admin was told of an agent and nothing came of it, telling it at once again would only cost.
        let is_new = |agent: &Key, tasks: &[String]| {
            !settings::was_told(&place(agent), tasks, (self.clock)()).unwrap_or_default()
        };
        let mut pause = 1;
        let found = loop {
            let looked = work(&office, me.name == ADMIN, true, is_new);
            if !is_still() {
                return Ok(Some(Work::default()));
            }
            match looked {
                Ok(found) if found.is_some() => break found,
                Ok(_) => pause = 1,
                // The server may only have been started again, and nobody is here to look.
                Err(refusal) if refusal.code == "network" => {
                    std::thread::sleep(Duration::from_secs(pause));
                    pause = (pause * 2).min(60);
                }
                Err(refusal) => return Err(refusal.into()),
            }
        };
        if found.ready == 0 && found.beside.is_empty() {
            return Ok(Some(found));
        }
        if !self.count_one(&me, most)? {
            return Ok(None);
        }
        // It hears of the others only if it has no work of its own.
        if found.ready == 0 {
            let told = found.beside.iter().map(|(agent, tasks)| (place(agent), tasks.clone()));
            settings::tell(told, (self.clock)())?;
        }
        Ok(Some(found))
    }

    /// Waits for a task or a message that this window was not told of, and gives all that are there then, each with its
    /// version. Whoever holds a task waits only for messages. `None` means that it waits no more: it holds
    /// one and reads no messages here, it is another agent now, or it began `most` today.
    pub fn wait_for_news(
        &self,
        most: u32,
        told: &[String],
        is_still: impl Fn() -> bool,
    ) -> Result<Option<Vec<String>>, Problem> {
        let office = self.office()?.0;
        let me = office.me()?;
        let is_admin = me.name == ADMIN;
        let own = locate::agent(&me.name)?;
        let hears = office.hears(&me.name);
        let look = || -> Answered<Option<Vec<String>>> {
            // First up to where it is known, so that nothing is missed between the two.
            let (beside, upto) =
                if is_admin { office.beside()? } else { (Beside::new(), office.ready(1)?.upto) };
            let unread = if hears { office.unread(&own)? } else { Vec::new() };
            let inbox = office.inbox(None)?;
            let holds = !inbox.holds.is_empty();
            if holds && !hears {
                return Ok(None);
            }
            let ready = inbox.ready.into_iter().map(|line| format!("{}@{}", line.key, line.version.0));
            let ready = ready.chain(beside.into_values().flatten());
            // A task that it was not told of stays news until it holds none.
            let ready = ready.filter(|task| !holds || told.contains(task));
            let ready: Vec<_> = ready.chain(unread).collect();
            if ready.iter().all(|task| told.contains(task)) {
                office.changed(upto)?;
                return Ok(Some(Vec::new()));
            }
            Ok(Some(ready))
        };
        let mut pause = 1;
        while is_still() {
            match look() {
                Ok(None) => return Ok(None),
                Ok(Some(ready)) if ready.is_empty() => pause = 1,
                Ok(Some(ready)) if is_still() => {
                    return Ok(self.count_one(&office.me()?, most)?.then_some(ready));
                }
                Ok(Some(_)) => {}
                Err(refusal) if refusal.code == "network" => {
                    std::thread::sleep(Duration::from_secs(pause));
                    pause = (pause * 2).min(60);
                }
                Err(refusal) => return Err(refusal.into()),
            }
        }
        Ok(None)
    }

    /// Counts that this agent begins once more today, unless it did so `most` times.
    fn count_one(&self, me: &Me, most: u32) -> Result<bool, Problem> {
        let counted = ["waits", &me.store, me.workspace.as_deref().unwrap_or_default(), &me.name].join(" ");
        let day: String = (self.clock)().to_string().chars().take_while(|letter| *letter != 'T').collect();
        Ok(settings::count(&counted, &day, most, true)?)
    }

    /// The same for a write that names no claim.
    fn office_to_write(&self) -> Result<Office, Problem> {
        let Located { address, .. } = locate::locate(self.typed.as_deref(), &self.here)?;
        let instance = locate::instance_at(&self.here, &address, &self.author)?;
        Ok(self.at(address, instance, &self.here)?.0)
    }

    fn at(&self, address: Address, instance: String, here: &Path) -> Result<(Office, From), Problem> {
        let office =
            Office::open(&address, self.typed.as_deref(), here, &self.author, &instance, self.clock.clone())?;
        let agent = office.agent.clone();
        Ok((office, From { store: address.to_string(), instance, agent }))
    }

    /// The store of a task that lies in a folder, as the copy that claimed it.
    fn office_of(&self, root: &Path, from: &From) -> Result<Office, Problem> {
        if self.typed.is_some() {
            let problem = format!("this task belongs to {}: leave --store out", from.store);
            return Err(Error::Invalid(problem).into());
        }
        let address = Address::parse(&from.store, root)?;
        let instance = locate::instance_of(from, &address, &self.author)?;
        Ok(self.at(address, instance, root)?.0)
    }

    fn around(&self) -> Result<Option<(PathBuf, List)>, Problem> {
        Ok(Workspace::around(&self.here)?)
    }

    fn folder(&self) -> Result<(Office, Workspace), Problem> {
        let Some((root, list)) = self.around()? else {
            return Err(Problem::new(
                "folder",
                "there is no task in this folder or above it: go to the folder that `factkeep pull` made",
            ));
        };
        Ok((self.office_of(&root, &list.from)?, Workspace::open(&root)?))
    }

    fn grip(&self, ClaimArg { claim }: ClaimArg) -> Result<(Office, Grip), Problem> {
        if let Some(Source { key: task, version }) = claim {
            let claim = version.ok_or_else(|| {
                Error::Invalid(format!("`--claim {task}` has no version: write it as `claim` shows it"))
            })?;
            return Ok((self.office()?.0, Grip::Named(Held { task, claim })));
        }
        if self.around()?.is_none() {
            return Err(Problem::new(
                "folder",
                "there is no task in this folder or above it: go to the folder that `factkeep pull` made, or name \
                 the claim with --claim",
            ));
        }
        let (office, folder) = self.folder()?;
        Ok((office, Grip::Folder(Box::new(folder))))
    }

    fn pull(&self, task: Option<Key>, into: Option<PathBuf>, minutes: Option<u32>) -> Result<Said, Problem> {
        let known = match &into {
            Some(into) => {
                let root = self.here.join(into);
                Workspace::around(&root)?.filter(|(found, _)| *found == root)
            }
            None => self.around()?,
        };
        let (office, from, root, ask) = if let Some((root, list)) = known {
            let held = list.held.task;
            if let Some(other) = task.filter(|task| *task != held) {
                let problem = format!("this folder holds `{held}`: leave it, or use --into for `{other}`");
                return Err(Problem::new("folder", problem));
            }
            if list.finished {
                let problem =
                    format!("`{held}` was finished from this folder: leave it to pull another task");
                return Err(Problem::new("folder", problem));
            }
            (self.office_of(&root, &list.from)?, list.from, Some(root), Some(held))
        } else {
            // Before the claim, or a task would be held for nothing.
            let root = into.map(|into| self.here.join(into));
            if root
                .as_ref()
                .is_some_and(|root| std::fs::read_dir(root).is_ok_and(|mut all| all.next().is_some()))
            {
                let problem = "there is something else in this folder: name a new one with --into";
                return Err(Problem::new("folder", problem));
            }
            let (office, from) = self.office()?;
            (office, from, root, task)
        };
        let Some(claimed) = office.claim(&ClaimAsk { task: ask, minutes, runner: false })? else {
            return Ok(Said::new(show::nothing_ready(), json!({"folder": null})));
        };
        let root = root.unwrap_or_else(|| free(&self.here, &claimed.held.task));
        let (folder, pulled) = Workspace::pull(&office, &root, &claimed, &from).map_err(|stopped| {
            let mut problem = Problem::from(stopped);
            problem.message += &format!(
                ". You hold `{}` as version {}, and can pull it again",
                claimed.held.task, claimed.held.claim.0
            );
            problem
        })?;
        let until = if let State::Claimed(claim) = &claimed.task.state { Some(claim.until) } else { None };
        let json = json!({
            "until": until, "folder": folder.root(), "held": folder.held(), "brought": pulled.brought, "left": pulled.left,
        });
        Ok(Said::new(show::pulled(&folder.root(), &claimed, &pulled), json))
    }

    fn push(
        &self,
        done: bool,
        note: &str,
        (words, order): (Option<u64>, Option<u64>),
        dry: bool,
    ) -> Result<Said, Problem> {
        if dry {
            let (_, folder) = self.folder()?;
            let changes = folder.changes()?;
            return Ok(Said::new(show::changes(&changes), json!(changes)));
        }
        let (office, mut folder) = self.folder()?;
        folder.follow(words.map(Version), order.map(Version));
        let sent = folder.push(&office, done, note)?;
        let mut json = json!(sent);
        json["held"] = json!(folder.held());
        Ok(Said::new(show::sent(&sent), json))
    }

    fn assign(&self, file: &Path, claim: ClaimArg) -> Result<Said, Problem> {
        let text = input(file)?;
        let wrong = |error: serde_json::Error| {
            Error::Invalid(format!(
                "{} is no list of tasks: {error}. `factkeep assign --help` shows one",
                file.display()
            ))
        };
        let given: Value = serde_json::from_str(&text).map_err(wrong)?;
        // A list is enough, and `{"tasks": [...]}` is what a server takes.
        let tasks: Vec<NewTask> = match given {
            Value::Object(mut fields) if fields.len() == 1 && fields.contains_key("tasks") => {
                serde_json::from_value(fields["tasks"].take()).map_err(wrong)?
            }
            given => serde_json::from_value(given).map_err(wrong)?,
        };
        let holds = claim.claim.is_some() || self.around()?.is_some_and(|(_, list)| !list.finished);
        let (office, mut grip) = if holds {
            let (office, grip) = self.grip(claim)?;
            (office, Some(grip))
        } else {
            (self.office()?.0, None)
        };
        let assigned = office.assign(&Assign { tasks, from: grip.as_ref().map(Grip::held) })?;
        if let (Some(grip), Some(held)) = (&mut grip, &assigned.held) {
            grip.hold(held.clone())?;
        }
        Ok(Said::new(show::assigned(&assigned), json!(assigned)))
    }
}

/// A list from a file in JSON.
fn listed<T: serde::de::DeserializeOwned>(file: &Path, what: &str, form: &str) -> Result<Vec<T>, Problem> {
    let read = serde_json::from_str(&input(file)?);
    Ok(read.map_err(|error| {
        Error::Invalid(format!("the {what} cannot be read: {error}. Write them as {form}"))
    })?)
}

/// A new folder with the name of the task.
fn free(here: &Path, task: &Key) -> PathBuf {
    let name = task.as_str().rsplit('/').next().unwrap_or("task");
    let first = here.join(name);
    let others = (2..).map(|number| here.join(format!("{name}-{number}")));
    std::iter::once(first.clone()).chain(others).find(|folder| !folder.exists()).unwrap_or(first)
}

pub fn run(command: TeamCommand, desktop: &Desktop) -> Result<Said, Problem> {
    Ok(match command {
        TeamCommand::Inbox { wait } => {
            let inbox = desktop.office()?.0.inbox(wait)?;
            Said::new(show::inbox(&inbox), json!(inbox))
        }
        TeamCommand::Outbox => {
            let outbox = desktop.office()?.0.outbox()?;
            Said::new(show::outbox(&outbox), json!(outbox))
        }
        TeamCommand::Claim { task, minutes } => {
            let claimed = desktop.office()?.0.claim(&ClaimAsk { task, minutes, runner: false })?;
            let text = claimed.as_ref().map_or_else(show::nothing_ready, show::claimed);
            Said::new(text, json!({"claimed": claimed}))
        }
        TeamCommand::Pull { task, into, minutes } => desktop.pull(task, into, minutes)?,
        TeamCommand::Push { done, note, words, order, dry } => {
            desktop.push(done, &note, (words, order), dry)?
        }
        TeamCommand::Renew { minutes, claim } => {
            let (office, mut grip) = desktop.grip(claim)?;
            let claimed = office.renew(&grip.held(), minutes)?;
            grip.hold(claimed.held.clone())?;
            Said::new(show::claimed(&claimed), json!({"claimed": claimed}))
        }
        TeamCommand::Ask { question, questions, claim } => {
            let form = r#"[{"text": "Who signs?", "answers": ["Ana", "The shop"]}]"#;
            let questions = questions.map(|file| listed(&file, "questions", form)).transpose()?;
            let (office, grip) = desktop.grip(claim)?;
            let ask = Ask { held: grip.held(), question, questions: questions.unwrap_or_default() };
            let line = office.ask(&ask)?;
            Said::new(show::line(&line), json!(line))
        }
        TeamCommand::GiveUp { note, drop, claim } => {
            let (office, grip) = desktop.grip(claim)?;
            let line = office.give_up(&GiveUp { held: grip.held(), note, drop })?;
            Said::new(show::line(&line), json!(line))
        }
        TeamCommand::HandOver { to, why, claim } => {
            let (office, grip) = desktop.grip(claim)?;
            let line = office.hand_over(&HandOver { held: grip.held(), to, why })?;
            Said::new(show::line(&line), json!(line))
        }
        TeamCommand::Reply { file, rests_on, claim } => {
            let text = input(&file)?;
            let rests_on = rests_on.into_iter().map(|Source { key, version }| {
                let version = version.ok_or_else(|| {
                    Error::Invalid(format!("`--rests-on {key}` has no version: write it as {key}@3"))
                });
                version.map(|version| Dependency::new(key, version))
            });
            let rests_on = rests_on.collect::<Result<_, _>>()?;
            let (office, grip) = desktop.grip(claim)?;
            let line = office.reply(&Reply { held: grip.held(), text, rests_on })?;
            Said::new(show::line(&line), json!(line))
        }
        TeamCommand::Answer { task, text, answers, saw, drop } => {
            let form = r#"[{"question": "Who signs?", "answer": "Ana"}]"#;
            let answers = answers.map(|file| listed(&file, "answers", form)).transpose()?;
            let office = desktop.office()?.0;
            let answer = Answer { task, saw, text, drop, answers: answers.unwrap_or_default() };
            let line = office.answer(&answer).map_err(|refusal| office.not_decided(refusal, &answer.task))?;
            Said::new(show::line(&line), json!(line))
        }
        TeamCommand::Approve { key, saw, place, leave } => {
            decided(desktop, key, saw, Act::Approve, String::new(), (place, leave))?
        }
        TeamCommand::Refuse { key, why, saw } => decided(desktop, key, saw, Act::Refuse, why, (None, false))?,
        TeamCommand::Assign { file, claim } => desktop.assign(&file, claim)?,
        TeamCommand::Query { tool, question, no_wait, wait, event } => {
            desktop.query(tool, question, no_wait, wait, event)?
        }
        TeamCommand::Runner { once, settings, command } => runner::run(command, once, settings, desktop)?,
        TeamCommand::Plugin { command: PluginCommand::Test { folder } } => {
            if desktop.typed.is_some() {
                return Err(Error::Invalid("a test opens no store: leave --store out".into()).into());
            }
            runner::trial::run(&folder, (desktop.clock)())?
        }
        TeamCommand::Tips { scope } => {
            let ask = TipsAsk { scope: scope.map(Place::into_key) };
            let all = desktop.office()?.0.tips(&ask)?;
            Said::new(show::tips(&all.tips), json!(all))
        }
        TeamCommand::Playbook { command } => playbooks::run(command, desktop)?,
        TeamCommand::Suggestion { command } => suggestions::run(command, desktop)?,
        TeamCommand::Brief { command } => briefs::run(command, desktop)?,
        TeamCommand::Job { command } => jobs::job(command, desktop)?,
        TeamCommand::Plan { command } => jobs::plan(command, desktop)?,
        TeamCommand::Thread { command } => briefs::thread(command, desktop)?,
        TeamCommand::Canvas { command } => canvas::run(command, desktop)?,
        TeamCommand::TakeBack { key, decision } => {
            let ask = TakeBack { id: None, key: Some(key.clone()), decision };
            let back = desktop.office_to_write()?.take_back(&ask)?;
            Said::new(format!("{key}  your decision is taken back\n"), json!(back))
        }
        TeamCommand::Mandate { command } => mandates::run(command, desktop)?,
        TeamCommand::Agent { command: AgentCommand::Pull { name, into } } => {
            let office = desktop.office()?.0;
            saved(&office, office.agent(&name)?, into)?
        }
        TeamCommand::Agent { command: AgentCommand::Take { offer, name } } => {
            taken(&desktop.office_to_write()?, &offer, name.as_deref())?
        }
        TeamCommand::Agent { command } => talks::run(command, desktop)?,
        TeamCommand::Artifact { command: ArtifactCommand::Get { key: Source { key, version }, into } } => {
            let office = desktop.office()?.0;
            saved(&office, office.record(&key, version)?, into)?
        }
        TeamCommand::Artifact { command: ArtifactCommand::Put { key, path, saw, title, approve } } => {
            let office = desktop.office_to_write()?;
            if approve && Mandate::is_place(&key) {
                return Err(Error::Invalid(format!(
                    "a mandate gets no yes together with its writing, because nobody was shown yet what it means: hand \
                     it in without --approve, then look at it with `factkeep approve {key}`. Nothing was written"
                ))
                .into());
            }
            if approve {
                office.may_approve(&key)?;
            }
            let before = saw.map(|saw| office.record(&key, Some(saw))).transpose()?;
            let made = workspace::made(&office, key, &path, title, before.as_ref())?;
            put(&office, made, approve)?
        }
        TeamCommand::Artifact {
            command: ArtifactCommand::Read { key: Source { key, version }, part, file },
        } => {
            let read = desktop.office()?.0.read_document(&ReadDocument { key, version, file, part })?;
            Said::new(show::document(&read), json!(read))
        }
        TeamCommand::Artifact {
            command: ArtifactCommand::Edit { key, saw, old, new, cell, value, file, slide, edits, claim, dry },
        } => {
            let typed = Typed { old, new, cell, value, file, slide };
            let edits = typed.edits(&key, saw, edits.as_deref())?;
            let (office, held) = match claim {
                Some(claim) => {
                    if desktop.around()?.is_some_and(|(_, list)| list.held.task == claim.key) {
                        return Err(Problem::new(
                            "folder",
                            "this folder holds that task: change the file in it, then run `factkeep push`",
                        ));
                    }
                    let (office, grip) = desktop.grip(ClaimArg { claim: Some(claim) })?;
                    (office, Some(grip.held()))
                }
                None => (desktop.office_to_write()?, None),
            };
            edited(&office, EditedPage { key, saw, edits }, held, dry.run)?
        }
    })
}

fn decided(
    desktop: &Desktop,
    key: Key,
    saw: Option<Version>,
    act: Act,
    text: String,
    (place, leave): (Option<Key>, bool),
) -> Result<Said, Problem> {
    let office = desktop.office()?.0;
    let Some(saw) = saw else {
        office.may_decide_here(&key)?;
        let newest = office.record(&key, None)?;
        if act == Act::Approve && Mandate::is_place(&key) && folder_of(&newest.fact.value).is_some() {
            return mandates::whole(&office, &newest);
        }
        let without = if act == Act::Refuse && Mandate::is_place(&key) {
            mandates::without(&office, &key)?
                .map(|words| format!(". {words} Refuse it only if you want that"))
        } else {
            None
        };
        let read = if Artifact::read(&newest.fact).is_some() { "artifact get" } else { "get" };
        let act = if act == Act::Approve { format!("approve {key}") } else { format!("refuse {key} WHY") };
        return Err(Error::Invalid(format!(
            "say which version you read. The newest is {}: read it with `factkeep {read} {key}`, then run \
             `factkeep {act} --saw {}`{}",
            newest.version.0,
            newest.version.0,
            without.unwrap_or_default()
        ))
        .into());
    };
    let judge = Judge { key: key.clone(), saw, act, text, at: None, unmoved: Vec::new(), place, leave };
    let decision = office.review(&judge).map_err(|refusal| office.not_decided(refusal, &key))?;
    let word = match act {
        _ if decision.let_on => Act::let_on(Some("you")),
        Act::Approve => "approved".to_owned(),
        _ => "refused".to_owned(),
    };
    let shown = format!("{key}  version {}  {word}\n{}", saw.0, playbooks::after_a_decision(&decision));
    Ok(Said::new(shown, json!({"key": key, "version": saw, "decision": decision})))
}

/// The edits that someone typed, or gave as JSON.
fn pairs(
    command: &str,
    key: &Key,
    saw: Version,
    old: Vec<String>,
    new: Vec<String>,
    file: Option<&Path>,
) -> Result<Vec<Edit>, Error> {
    let wrong = |problem: &str| {
        Error::Invalid(format!(
            "{problem}. Nothing was sent. An example: factkeep {command} {key} --saw {} --old 'old words' --new \
             'new words', or --edits - with [{{\"old\": \"…\", \"new\": \"…\"}}] on standard input",
            saw.0
        ))
    };
    match file {
        Some(_) if !old.is_empty() || !new.is_empty() => {
            Err(wrong("the edits come from --old and --new or from --edits, not from both"))
        }
        Some(file) => serde_json::from_str(&input(file)?)
            .map_err(|error| wrong(&format!("the edits in {} cannot be read: {error}", file.display()))),
        None if old.is_empty() && new.is_empty() => Err(wrong("there is no edit")),
        None if old.len() != new.len() => {
            Err(wrong(&format!("--old is there {} times and --new {} times", old.len(), new.len())))
        }
        None => Ok(old.into_iter().zip(new).map(|(old, new)| Edit { old, new }).collect()),
    }
}

/// The edits of a document as somebody typed them.
struct Typed {
    old: Vec<String>,
    new: Vec<String>,
    cell: Vec<CellAt>,
    value: Vec<String>,
    file: Option<String>,
    slide: Option<NonZeroU32>,
}

impl Typed {
    fn edits(self, key: &Key, saw: Version, given: Option<&Path>) -> Result<Vec<DocumentEdit>, Error> {
        let Self { old, new, cell, value, file, slide } = self;
        let example = if cell.is_empty() && value.is_empty() {
            r#"--old 'old words' --new 'new words', or --edits - with [{"old": "…", "new": "…"}]"#
        } else {
            r#"--cell 'May!B7' --value 443, or --edits - with [{"cell": "May!B7", "value": 443}]"#
        };
        let wrong = |problem: &str| {
            Error::Invalid(format!(
                "{problem}. Nothing was sent. An example: factkeep artifact edit {key} --saw {} {example} on standard input",
                saw.0
            ))
        };
        if let Some(given) = given {
            if !(old.is_empty() && new.is_empty() && cell.is_empty() && value.is_empty()) {
                return Err(wrong("the edits come from --edits or are typed, not both"));
            }
            return serde_json::from_str(&input(given)?).map_err(|error| {
                wrong(&format!("the edits in {} cannot be read: {error}", given.display()))
            });
        }
        if cell.len() != value.len() {
            let (cells, values) = (cell.len(), value.len());
            return Err(wrong(&format!("--cell is there {cells} times and --value {values} times")));
        }
        if slide.is_some() && !cell.is_empty() {
            return Err(wrong("--slide goes with --old and --new, not with --cell"));
        }
        let words = if cell.is_empty() || !old.is_empty() || !new.is_empty() {
            pairs("artifact edit", key, saw, old, new, None)?
        } else {
            Vec::new()
        };
        let words = words
            .into_iter()
            .map(|Edit { old, new }| Ok(DocumentEdit::Words { file: file.clone(), slide, old, new }));
        let cells = cell.into_iter().zip(value).map(|(cell, value)| {
            let value = typed_value(value).map_err(|problem| wrong(&format!("{cell}: {problem}")))?;
            Ok(DocumentEdit::Cell { file: file.clone(), cell, value })
        });
        words.chain(cells).collect()
    }
}

/// A number is a number, and `"7"` in quotes is words. Whatever is no JSON is words as it stands, such as `007`.
fn typed_value(typed: String) -> Result<CellValue, String> {
    if typed.is_empty() {
        return Ok(CellValue::Empty);
    }
    match serde_json::from_str::<serde_json::Value>(&typed) {
        Ok(serde_json::Value::Array(_) | serde_json::Value::Object(_)) | Err(_) => {
            Ok(CellValue::Words(typed))
        }
        Ok(value) => value.try_into(),
    }
}

fn edited(office: &Office, page: EditedPage, held: Option<Held>, dry_run: bool) -> Result<Said, Problem> {
    let Pushed { written, drafts, edited, locked, held, .. } = office.push(&Push {
        held,
        used: vec![],
        artifacts: vec![],
        edits: vec![page],
        rests_on: std::collections::BTreeMap::new(),
        facts: vec![],
        done: false,
        note: String::new(),
        stays: std::collections::BTreeMap::new(),
        next: vec![],
        words: None,
        order: None,
        seen: Vec::new(),
        dry_run,
    })?;
    let done = if dry_run { "would be written" } else { "written" };
    let one = |new: &Dependency| format!("{}  version {}  {done}\n", new.key, new.version.0);
    let mut shown: String = written.iter().map(one).collect();
    shown += &(show::edited(&edited, dry_run) + &show::drafts(&drafts));
    let mut json = json!({"written": written, "edited": edited});
    if !dry_run && !locked.is_empty() {
        shown += &show::locked(&locked);
        json["locked"] = json!(locked);
    }
    if !drafts.is_empty() {
        json["drafts"] = json!(drafts);
    }
    if dry_run {
        json["dry_run"] = true.into();
    } else if let Some(held) = held {
        shown += &format!("Name the claim from now on as --claim {}@{}\n", held.task, held.claim.0);
        json["held"] = json!(held);
    } else if let Some(page) = written.first().and_then(|made| office.page(&made.key, true)) {
        shown += &show::read_at(&written[0], &page);
        json["page"] = json!(page);
    }
    Ok(Said::new(shown, json))
}

/// A push of one artifact and nothing else.
fn only(made: Made) -> Push {
    Push {
        held: None,
        used: vec![],
        artifacts: vec![made],
        edits: vec![],
        rests_on: std::collections::BTreeMap::new(),
        facts: vec![],
        done: false,
        note: String::new(),
        stays: std::collections::BTreeMap::new(),
        next: vec![],
        words: None,
        order: None,
        seen: Vec::new(),
        dry_run: false,
    }
}

/// Hands in the folder of an agent that comes with this program. It waits for a yes like any other.
fn taken(office: &Office, wanted: &str, name: Option<&str>) -> Result<Said, Problem> {
    let offer = offered::offer(wanted).map_err(Error::Invalid)?;
    let name = name.unwrap_or(offer.name);
    let name = name.strip_prefix("agents/").unwrap_or(name);
    let key = Key::parse(&format!("agents/{name}")).map_err(|error| Error::Invalid(error.to_string()))?;
    if !office.history(&key)?.0.is_empty() {
        let help = format!(
            "there is an agent `{key}` already, and its handbook stays as it is: choose another name with --as NAME"
        );
        return Err(Problem::new("exists", help));
    }
    let lost = |error: std::io::Error| Problem::new("io", format!("its folder cannot be made here: {error}"));
    let place = tempfile::tempdir().map_err(lost)?;
    for (file, text) in offer.named(name) {
        let file = place.path().join(file);
        file.parent().map_or(Ok(()), std::fs::create_dir_all).map_err(lost)?;
        std::fs::write(&file, text).map_err(lost)?;
    }
    let made = workspace::made(office, key.clone(), place.path(), Some(name.to_owned()), None)?;
    let mut said = put(office, made, false)?;
    said.text += "It waits for a yes. Nothing of it runs before.\n";
    Ok(said)
}

fn put(office: &Office, made: Made, approve: bool) -> Result<Said, Problem> {
    let is_text = made.artifact["_artifact"]["body"]["markdown"].is_string();
    let Pushed { written, locked, unseen, .. } = office.push(&only(made))?;
    let mut shown = show::written(&written) + &show::locked(&locked) + &show::unseen(&unseen);
    let mut json = json!({"written": written});
    if !unseen.is_empty() {
        json["unseen"] = json!(unseen);
    }
    if !locked.is_empty() {
        json["locked"] = json!(locked);
    }
    if approve {
        let mut decisions = Vec::new();
        for Dependency { key, version, .. } in &written {
            let judge = Judge {
                key: key.clone(),
                saw: *version,
                act: Act::Approve,
                text: String::new(),
                at: None,
                unmoved: Vec::new(),
                place: None,
                leave: false,
            };
            let decision = office.review(&judge).map_err(|refusal| {
                let mut problem = Problem::from(refusal);
                problem.message += &format!(
                    ". Version {} of `{key}` is written, but not approved: run `factkeep approve {key} --saw {}`",
                    version.0, version.0
                );
                problem
            })?;
            decisions.push(decision);
            shown += &format!("{key}  version {}  approved\n", version.0);
        }
        json["decisions"] = json!(decisions);
    } else if let Some(page) = written.first().and_then(|made| office.page(&made.key, is_text)) {
        shown += &show::read_at(&written[0], &page);
        json["page"] = json!(page);
    }
    Ok(Said::new(shown, json))
}

fn saved(office: &Office, record: factkeep_contract::Record, into: Option<PathBuf>) -> Result<Said, Problem> {
    let (key, version) = (record.key.clone(), record.version);
    let path = workspace::save(office, record, into.as_deref())?;
    let text = format!("Version {} of {key} is in {}\n", version.0, visible(&path.display().to_string()));
    Ok(Said::new(text, json!({"key": key, "version": version, "path": path})))
}
