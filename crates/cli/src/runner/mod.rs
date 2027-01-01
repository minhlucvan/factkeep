//! Answers the questions to the tools of a team, on the computer of a person who allows it.
//!
//! A script runs only if a person approved its version, which the team checks when the question is taken, and if the
//! settings of this computer name exactly its files. An agent starts under the same two conditions, and only with the
//! program that those settings name for it.

mod addresses;
mod agent;
pub mod guard;
mod harness;
mod profile;
pub mod proxy;
mod rules;
mod script;
mod session;
mod setup;
mod shift;
mod staff;
pub mod trial;
pub mod wall;
pub mod walls;

use std::collections::{BTreeMap, BTreeSet};
use std::mem::replace;
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use factkeep_app::visible;
use factkeep_contract::wire::Refusal;
use factkeep_contract::{
    Artifact, Body, Bundle, CommitId, Dependency, GivenAnswer, GivenFact, Key, Question, Record, Task, Tool,
    ToolAnswer, ToolRequest,
};
use factkeep_team::shapes::{ClaimAsk, Claimed, GiveUp, Made, Push, TriggerAsk};
use factkeep_team::workspace::{self, Desk};
use factkeep_team::{answer_problem, folder_of};
use serde_json::{Value, json};

use self::agent::{Agent, End};
use self::rules::Rules;
use self::script::{Hidden, Script};
use crate::Said;
use crate::problem::Problem;
use crate::settings;
use crate::team::{Desktop, Office, RunnerCommand, Waits};

/// How many minutes a question is held beyond the time of its script. If the runner dies, another one waits so long.
const MORE: u32 = 2;
/// After a failure of the network it is tried again so soon.
const AGAIN: Duration = Duration::from_secs(5);
/// After each more failure in a row it waits twice as long, up to this.
const LONGEST_PAUSE: Duration = Duration::from_secs(60);
/// So many characters of a question are in the title of its answer.
const TITLE: usize = 100;

/// Does what was typed after `factkeep runner`.
pub fn run(
    command: Option<RunnerCommand>,
    once: bool,
    file: Option<PathBuf>,
    desktop: &Desktop,
) -> Result<Said, Problem> {
    let file = rules::place(file.map(|file| desktop.here.join(file)))?;
    match command {
        Some(RunnerCommand::Allow { bundle, saw }) => {
            rules::allow(&desktop.office_here()?, &desktop.author, &file, &bundle, saw)
        }
        Some(RunnerCommand::Setup { agent, address, computer, with }) => {
            setup::run(desktop, &file, &agent, address.as_deref(), computer.as_deref(), with.as_ref())
        }
        Some(RunnerCommand::Check) => check(desktop, &file),
        Some(RunnerCommand::On { agent }) => staff::turn_on(desktop, &agent),
        Some(RunnerCommand::Guard | RunnerCommand::Proxy | RunnerCommand::Keeper | RunnerCommand::Probe) => {
            Err(Problem::new("usage", "only `factkeep runner` starts this"))
        }
        None => Runner { office: &desktop.office_of_runner()?, file: &file, desktop }.go_on(once),
    }
}

/// Tries the wall around each agent with a harness, and says what held.
fn check(desktop: &Desktop, file: &Path) -> Result<Said, Problem> {
    let me = desktop.office_of_runner()?.me()?;
    let rules = Rules::read(file, &me)?;
    let boxed = rules.iter().flat_map(|rules| &rules.agents).filter(|(_, start)| start.harness.is_some());
    let (mut text, mut all, mut is_open) = (String::new(), Vec::new(), false);
    for (name, _) in boxed {
        text += &format!("{name}\n");
        let found = match Agent::find(desktop, rules.as_ref(), &me, name, file)? {
            Ok(agent) => agent.check(),
            Err(why) => Err(why),
        };
        match found {
            Ok(walls) => {
                for wall in &walls {
                    let word = if wall.held { "held" } else { "OPEN" };
                    text += &format!("  {word}  {}: {}\n", visible(&wall.wall), visible(&wall.seen));
                    is_open |= !wall.held;
                }
                all.push(json!({"agent": name, "walls": walls}));
            }
            Err(why) => {
                text += &format!("  not tried: {}\n", visible(&why));
                is_open = true;
                all.push(json!({"agent": name, "problem": why}));
            }
        }
    }
    if all.is_empty() {
        text = "No agent on this computer has a harness, so there are no walls to try.\n".into();
    }
    Ok(Said { found_problems: is_open, ..Said::new(text, json!({"agents": all})) })
}

struct Runner<'a> {
    office: &'a Office,
    file: &'a Path,
    desktop: &'a Desktop,
}

/// A tool that may run here, with all that is known before its question is taken.
struct Ready {
    record: Record,
    tool: Tool,
    env: BTreeMap<String, String>,
    /// The agent that answers, if it is no script.
    agent: Option<Agent>,
}

/// Why something stays for others, or for later.
struct Left {
    /// The tool that is asked, or the agent that a task or a message is for.
    tool: Key,
    why: String,
    is_question: bool,
}

/// What starts in a thread of its own.
enum Job {
    Question(Box<Ready>, Box<Claimed>),
    Task(Box<Agent>, Box<Claimed>),
    Messages(Box<Agent>),
}

impl Job {
    /// Under which key it is busy.
    fn key(&self) -> &Key {
        match self {
            Self::Question(_, claimed) | Self::Task(_, claimed) => &claimed.held.task,
            Self::Messages(agent) => &agent.name,
        }
    }
}

impl Runner<'_> {
    /// Takes what waits, again and again, or only once.
    fn go_on(&self, once: bool) -> Result<Said, Problem> {
        let me = self.office.me()?;
        if !me.name.starts_with("agents/") {
            return Err(Problem::new(
                "forbidden",
                format!(
                    "a runner works as an agent of its own, and you are `{}`. Run `factkeep login --as agents/runner` \
                     once, and then `FACTKEEP_AGENT=agents/runner factkeep runner`",
                    visible(&me.name)
                ),
            ));
        }
        let none = Rules::read(self.file, &me)?.is_none();
        if none && !once {
            eprintln!(
                "Nothing may run here yet: `factkeep runner allow BUNDLE` shows a bundle and allows it."
            );
        }
        let (mut answered, mut failed, mut asked) = (0, 0, 0);
        let mut quiet = BTreeMap::new();
        let mut left: BTreeMap<Key, Left> = BTreeMap::new();
        let (tell, told) = channel();
        thread::scope(|scope| -> Result<(), Problem> {
            let mut busy = Busy::new();
            // Up to where the look before this one saw everything.
            let mut seen = CommitId(0);
            let mut tried = BTreeSet::new();
            let mut pause = AGAIN;
            let mut end = |busy: &mut Busy, (task, end): (Key, End)| {
                busy.remove(&task);
                *match end {
                    End::Answered => &mut answered,
                    End::Failed => &mut failed,
                    End::Asked => &mut asked,
                } += 1;
            };
            loop {
                while let Ok(ended) = told.try_recv() {
                    end(&mut busy, ended);
                }
                self.trigger(&me, &mut quiet, !once);
                let start = |job: Job| {
                    let (tell, key) = (tell.clone(), job.key().clone());
                    scope.spawn(move || {
                        let end = match &job {
                            Job::Question(ready, claimed) => match &ready.agent {
                                Some(agent) => agent.answer(&ready.tool, claimed, !once),
                                None => self.answer(ready, claimed, !once),
                            },
                            Job::Task(agent, claimed) => agent.work(Some(claimed), !once),
                            Job::Messages(agent) => agent.work(None, !once),
                        };
                        tell.send((key, end)).ok();
                    });
                };
                let looked = self.look(&me, &mut busy, &mut left, !once, |ready, claimed| {
                    start(Job::Question(Box::new(ready), Box::new(claimed)));
                });
                let looked = looked.and_then(|look| {
                    if look.is_full {
                        return Ok(look);
                    }
                    // One time each is enough if it shall end.
                    let tried = once.then_some(&mut tried);
                    let more = self.look_for_agents(&me, &mut busy, &mut left, tried, start)?;
                    Ok(Look { is_full: more.is_full, holds_back: look.holds_back || more.holds_back, ..look })
                });
                let look = match looked {
                    Ok(look) => {
                        pause = AGAIN;
                        look
                    }
                    Err(problem) if once => return Err(problem),
                    Err(problem) => {
                        eprintln!("{}", visible(&problem.message));
                        thread::sleep(pause);
                        pause = (pause * 2).min(LONGEST_PAUSE);
                        continue;
                    }
                };
                if look.holds_back && !once {
                    // Others may come meanwhile that can run at once.
                    if let Ok(ended) = told.recv_timeout(AGAIN) {
                        end(&mut busy, ended);
                    }
                } else if !busy.is_empty() && (once || look.is_full) {
                    // Those that run hold a copy of `tell`, so this cannot fail.
                    if let Ok(ended) = told.recv() {
                        end(&mut busy, ended);
                    }
                } else if once {
                    return Ok(());
                } else if let Err(refusal) = self.office.changed(replace(&mut seen, look.upto)) {
                    // It waits from the look before. What came between the events and the questions of this one was
                    // seen by none of them, so it ends the wait at once.
                    eprintln!("{}", visible(&refusal.message));
                    thread::sleep(AGAIN);
                }
            }
        })?;
        let mut text = format!("{answered} answered, {failed} failed, {} left\n", left.len());
        if asked > 0 {
            text += &format!("{asked} waiting for a person: factkeep inbox\n");
        }
        for (task, Left { tool, why, .. }) in &left {
            text += &format!("{task}  {tool}\n  {}\n", visible(why));
        }
        let left: Vec<Value> = left
            .into_iter()
            .map(|(task, left)| json!({"task": task, "tool": left.tool, "why": left.why}))
            .collect();
        let mut json = json!({"answered": answered, "failed": failed, "left": left});
        if asked > 0 {
            json["asked"] = json!(asked);
        }
        Ok(Said::new(text, json))
    }

    /// Lets the triggers ask of the bundles that may run here. What goes wrong here holds up no question.
    fn trigger(&self, me: &crate::team::Me, quiet: &mut BTreeMap<Key, String>, loud: bool) {
        // The same mistake in the settings stops the questions, and is told there.
        let bundles = Rules::read(self.file, me).ok().flatten().map(|rules| rules.allowed());
        let Some(bundles) = bundles.filter(|bundles| !bundles.is_empty()) else { return };
        match self.office.trigger(&TriggerAsk { bundles }) {
            Ok(done) => {
                if loud {
                    done.asked.iter().for_each(|task| eprintln!("triggered {task}"));
                    done.stopped
                        .iter()
                        .for_each(|task| eprintln!("stopped   {task}  a person must look at it"));
                    let new = done.quiet.iter().filter(|(key, why)| quiet.get(*key) != Some(*why));
                    new.for_each(|(key, why)| eprintln!("no events {key}\n  {}", visible(why)));
                }
                *quiet = done.quiet;
            }
            Err(refusal) if refusal.code == "busy" => {}
            Err(refusal) => eprintln!("The triggers did not ask: {}", visible(&refusal.message)),
        }
    }

    /// Takes each waiting question that may run here, the oldest first, until enough run at once.
    fn look(
        &self,
        me: &crate::team::Me,
        busy: &mut Busy,
        left: &mut BTreeMap<Key, Left>,
        loud: bool,
        start: impl Fn(Ready, Claimed),
    ) -> Result<Look, Problem> {
        // Read each time, so that what a person allows counts at once.
        let rules = Rules::read(self.file, me)?;
        let at_once = rules.as_ref().map_or(1, |rules| rules.at_once);
        let (waiting, upto) = self.office.waiting()?;
        left.retain(|task, old| !old.is_question || waiting.iter().any(|waits| waits.task == *task));
        let mut holds_back = false;
        for Waits { task, question, agent } in waiting {
            if busy.contains_key(&task) {
                continue;
            }
            if busy.len() >= at_once {
                return Ok(Look { upto, is_full: true, holds_back: false });
            }
            if let Some(agent) = &agent
                && let Some(start) = rules.as_ref().and_then(|rules| rules.agents.get(agent))
                && busy.values().flatten().filter(|works| *works == agent).count() >= start.at_once
            {
                holds_back = true;
                continue;
            }
            let mut leave = |why: String| {
                let is_new = left.get(&task).is_none_or(|old| old.why != why);
                if loud && is_new {
                    eprintln!("left      {task}  {}\n  {}", question.key(), visible(&why));
                }
                left.insert(task.clone(), Left { tool: question.key(), why, is_question: true });
            };
            let ready = match self.ready(rules.as_ref(), me, &question)? {
                Ok(ready) => ready,
                Err(why) => {
                    leave(why);
                    continue;
                }
            };
            let minutes = Some(ready.tool.seconds().div_ceil(60) + MORE);
            // It is counted before, so that nothing starts uncounted.
            if let Some(why) = ready.agent.as_ref().map(Agent::count).transpose()?.flatten() {
                leave(why);
                continue;
            }
            let office = ready.agent.as_ref().map_or(self.office, |agent| &agent.office);
            let taken = office.claim(&ClaimAsk { task: Some(task.clone()), minutes, runner: true });
            if let (Some(agent), Ok(None) | Err(_)) = (&ready.agent, &taken) {
                agent.uncount()?;
            }
            match taken {
                Ok(Some(claimed)) => {
                    left.remove(&task);
                    busy.insert(task, ready.agent.as_ref().map(|agent| agent.name.clone()));
                    start(ready, claimed);
                }
                Ok(None) => {}
                Err(refusal) => match refusal.code.as_str() {
                    // Another runner was faster.
                    "taken" | "not_ready" | "busy" | "conflict" => {}
                    "network" => return Err(refusal.into()),
                    _ => leave(refusal.message),
                },
            }
        }
        Ok(Look { upto, is_full: false, holds_back })
    }

    /// Whether the settings of this computer let this version run, and give it all it needs. The inner error says why
    /// not.
    fn ready(
        &self,
        rules: Option<&Rules>,
        me: &crate::team::Me,
        question: &Question,
    ) -> Result<Result<Ready, String>, Problem> {
        let Dependency { key, version, .. } = &question.bundle;
        let record = self.office.record(key, Some(*version))?;
        let files = folder_of(&record.fact.value).unwrap_or_default();
        let Some(allowed) = rules.and_then(|rules| rules.allows(key, &files)) else {
            return Ok(Err(format!(
                "version {} of this bundle may not run on this computer yet. Read what is in it, and allow it, with \
                 `factkeep runner allow {key}`",
                version.0
            )));
        };
        let bundle = match rules::bundle_of(self.office, key, &files) {
            Ok(bundle) => bundle,
            Err(problem) if problem.code == "invalid" => return Ok(Err(problem.message)),
            Err(problem) => return Err(problem),
        };
        let Some(tool) = bundle.tools.get(&question.tool).cloned() else {
            return Ok(Err(format!("version {} has no tool `{}`", version.0, question.tool)));
        };
        let agent = match &tool.agent {
            None => None,
            Some(name) => match Agent::find(self.desktop, rules, me, name, self.file)? {
                // A Stop holds for a question as it does for a task.
                Ok(agent) => match agent.is_held()?.or_else(|| agent.problem()) {
                    None => Some(agent),
                    Some(why) => return Ok(Err(why)),
                },
                Err(why) => return Ok(Err(why)),
            },
        };
        let mut env = BTreeMap::new();
        if agent.is_none() && !tool.env.is_empty() {
            // A script's settings come from the profile of the agent whose tool runs it (in `first`), or for an
            // older bundle from `env` under its entry in runner.toml.
            let owners: Vec<Key> = match rules {
                None => Vec::new(),
                Some(rules) => script_owners(&bundle, &question.tool)
                    .into_iter()
                    .filter(|owner| {
                        rules.agents.get(owner).is_some_and(|start| {
                            start.model.is_none() && start.model_at.is_none() && start.key.is_none()
                        })
                    })
                    .collect(),
            };
            if owners.is_empty() {
                for name in &tool.env {
                    let Some(value) = allowed.env.get(name) else {
                        return Ok(Err(format!(
                            "it needs the setting `{name}`: write it in `env` for this bundle in {}",
                            self.file.display()
                        )));
                    };
                    env.insert(name.clone(), value.clone());
                }
            } else {
                let instance = settings::instance();
                let mut missing = Vec::new();
                let mut failed = Vec::new();
                for name in &tool.env {
                    let mut found = None;
                    for owner in &owners {
                        match profile::resolve(&me.store, owner, &instance) {
                            Ok(run) => {
                                if let Some(value) = run.tools.get(name).or_else(|| run.environment.get(name))
                                {
                                    found = Some(value.clone());
                                    break;
                                }
                            }
                            Err(problem) if problem.code == "network" => return Err(problem),
                            Err(problem) => failed.push(problem.message),
                        }
                    }
                    match found {
                        Some(value) => {
                            env.insert(name.clone(), value);
                        }
                        None => missing.push(name.clone()),
                    }
                }
                if !missing.is_empty() {
                    let names = missing.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ");
                    let who = owners.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
                    let more = failed.first().map(|why| format!(" ({why})")).unwrap_or_default();
                    return Ok(Err(format!(
                        "it needs the settings {names}: grant them to the profile of {who} in Factkeep (Settings → \
                         Profiles){more}"
                    )));
                }
            }
        }
        Ok(Ok(Ready { record, tool, env, agent }))
    }

    /// Runs the script and hands in what it answered, or why it did not.
    fn answer(&self, ready: &Ready, claimed: &Claimed, loud: bool) -> End {
        let hidden = Hidden::new(&ready.env);
        let task = &claimed.held.task;
        let done = self.try_answer(ready, claimed, &hidden).map_err(|why| {
            let note = hidden.failure(&why);
            let give_up = GiveUp { held: claimed.held.clone(), note: note.clone(), drop: true };
            match self.office.give_up(&give_up) {
                Ok(_) => note,
                Err(refusal) => format!("{note}\n  Nobody could be told: {}", refusal.message),
            }
        });
        if loud {
            match &done {
                Ok(()) => eprintln!("answered  {task}"),
                Err(why) => eprintln!("failed    {task}\n  {}", visible(why)),
            }
        }
        if done.is_ok() { End::Answered } else { End::Failed }
    }

    /// The answers of the tools that ran before, each with its facts, and the facts that the tool reads.
    fn before(
        &self,
        claimed: &Claimed,
        given: Vec<Record>,
    ) -> Result<(Vec<GivenAnswer>, Vec<GivenFact>), String> {
        let after: Vec<_> = claimed.task.after.iter().map(|key| (key.clone(), None)).collect();
        let after = self.office.records(&after).map_err(|problem| problem.message)?;
        let (mut answers, mut others) = (Vec::new(), given);
        for record in after.into_iter().flatten() {
            let Some(question) = Task::read(&record.fact).and_then(|task| task.question) else { continue };
            let place = question.answer(&record.key);
            let (own, rest): (Vec<_>, Vec<_>) = others.into_iter().partition(|one| one.key.is_within(&place));
            others = rest;
            let (report, facts): (Vec<_>, Vec<_>) = own.into_iter().partition(|one| one.key == place);
            let report = report.into_iter().next().and_then(|record| {
                let Some(Ok(Artifact { body: Body::Markdown(report), .. })) = Artifact::read(&record.fact)
                else {
                    return None;
                };
                Some((record.version, report))
            });
            let (version, report) =
                report.ok_or_else(|| format!("the answer of `{}` did not come", question.tool))?;
            let facts = facts.into_iter().map(given_fact).collect();
            answers.push(GivenAnswer { tool: question.tool, key: place, version, report, facts });
        }
        Ok((answers, others.into_iter().map(given_fact).collect()))
    }

    fn try_answer(&self, ready: &Ready, claimed: &Claimed, hidden: &Hidden) -> Result<(), String> {
        let question = claimed.task.question.as_ref().ok_or("the task asks no tool")?;
        let failed = |what: &str, problem: String| format!("{what}: {problem}");
        let refused = |what: &str, refusal: &Refusal| failed(what, refusal.message.clone());
        let wanted: Vec<_> =
            claimed.task.inputs.iter().map(|input| (input.key.clone(), input.version)).collect();
        let given =
            self.office.records(&wanted).map_err(|problem| refused("the facts did not come", &problem))?;
        let given: Vec<Record> = given.into_iter().flatten().collect();
        if given.len() != wanted.len() {
            return Err("some of the facts that the tool reads did not come".into());
        }
        let versions: BTreeMap<Key, u64> =
            given.iter().map(|record| (record.key.clone(), record.version.0)).collect();
        let (inputs, facts) = self.before(claimed, given)?;
        let request = ToolRequest {
            protocol: Bundle::PROTOCOL,
            tool: question.tool.clone(),
            question: claimed.task.goal.clone(),
            event: question.event.clone(),
            facts,
            inputs,
        };

        let answer = asked(
            &Asked {
                desk: self.office,
                record: &ready.record,
                tool: &ready.tool,
                env: &ready.env,
                given: &versions.keys().collect(),
            },
            json!(request).to_string(),
        )?;
        let push = handed_in(claimed, question, answer, &versions, hidden)?;
        self.office.push(&push).map(|_| ()).map_err(|refusal| refused("the answer was not taken", &refusal))
    }
}

/// The agents of a bundle whose tool needs this script, directly or through `first`.
fn script_owners(bundle: &Bundle, script: &str) -> Vec<Key> {
    let reaches = |tool: &Tool| -> bool {
        let mut seen = BTreeSet::new();
        let mut next: Vec<&str> = tool.first.iter().map(String::as_str).collect();
        while let Some(name) = next.pop() {
            if name == script {
                return true;
            }
            if !seen.insert(name) {
                continue;
            }
            if let Some(tool) = bundle.tools.get(name) {
                next.extend(tool.first.iter().map(String::as_str));
            }
        }
        false
    };
    let owners: BTreeSet<Key> = bundle
        .tools
        .values()
        .filter_map(|tool| tool.agent.as_ref().filter(|_| reaches(tool)))
        .cloned()
        .collect();
    owners.into_iter().collect()
}

/// A script with all that one run of it needs beside the request.
struct Asked<'a> {
    /// Where the files of the bundle come from.
    desk: &'a dyn Desk,
    record: &'a Record,
    tool: &'a Tool,
    env: &'a BTreeMap<String, String>,
    /// The facts in the request. An answer may rest on no other.
    given: &'a BTreeSet<&'a Key>,
}

/// Runs a script once and gives its answer, or why that is none. Both can still hold the settings.
fn asked(Asked { desk, record, tool, env, given }: &Asked, request: String) -> Result<ToolAnswer, String> {
    let failed = |what: &str, problem: String| format!("{what}: {problem}");
    // Each run has new folders, which are gone with it.
    let place = tempfile::Builder::new().prefix("factkeep-run-").tempdir();
    let place =
        place.map_err(|error| failed("this computer has no place for the script", error.to_string()))?;
    let (bundle, work) = (place.path().join("bundle"), place.path().join("work"));
    std::fs::create_dir(&work).map_err(|error| failed("this computer has no place", error.to_string()))?;
    workspace::save(*desk, (*record).clone(), Some(&bundle))
        .map_err(|stopped| failed("the bundle could not be unpacked", stopped.to_string()))?;
    let files = folder_of(&record.fact.value).unwrap_or_default();
    let script = Script {
        run: &tool.run,
        env,
        limit: Duration::from_secs(tool.seconds().into()),
        files: files.keys().map(String::as_str).collect(),
    };
    let answer = script::run(&script, &bundle, &work, request)?;
    let answer: ToolAnswer = serde_json::from_slice(&answer)
        .map_err(|error| format!("the answer of the script is not the JSON that is asked for: {error}"))?;
    match answer_problem(&answer, given) {
        Some(problem) => Err(format!("the answer of the script is wrong: {problem}")),
        None => Ok(answer),
    }
}

fn given_fact(Record { key, version, fact, .. }: Record) -> GivenFact {
    let text = Some(fact.text).filter(|text| !text.is_empty());
    GivenFact { key, version, value: fact.value, text, status: fact.status }
}

/// The questions that are worked on, each with its agent if it has one.
type Busy = BTreeMap<Key, Option<Key>>;

struct Look {
    upto: factkeep_contract::CommitId,
    /// One waits only because its agent has enough to do.
    holds_back: bool,
    /// More wait than may run at once.
    is_full: bool,
}

/// The answer as one document and its facts, without the values of the settings.
fn handed_in(
    claimed: &Claimed,
    question: &Question,
    answer: ToolAnswer,
    versions: &BTreeMap<Key, u64>,
    hidden: &Hidden,
) -> Result<Push, String> {
    let task = &claimed.held.task;
    let place = question.answer(task);
    let mut facts = Vec::new();
    for fact in answer.facts {
        if hidden.text(&fact.name) != fact.name {
            return Err("the name of a fact in the answer holds a setting, and names are kept".into());
        }
        let on: Vec<String> =
            fact.rests_on.iter().filter_map(|key| Some(format!("{key}@{}", versions.get(key)?))).collect();
        // What rests on no fact was read by the script itself, such as from a database.
        let kind = if on.is_empty() { "observed" } else { "derived" };
        let mut set = json!({"value": hidden.value(fact.value), "kind": kind, "rests_on": on,
            "evidence": [{"source": task}]});
        if let Some(text) = fact.text.filter(|text| !text.is_empty()) {
            set["text"] = json!(hidden.text(&text));
        }
        facts.push(json!({"key": format!("{place}/{}", fact.name), "set": set}));
    }
    let start: String = claimed.task.goal.chars().filter(|letter| !letter.is_control()).take(TITLE).collect();
    let title = format!("{}: {start}", question.tool);
    let artifact = json!({"_artifact": {"title": title, "body": {"markdown": hidden.text(&answer.report)}}});
    Ok(Push {
        held: Some(claimed.held.clone()),
        used: Vec::new(),
        artifacts: vec![Made { key: place, saw: None, artifact }],
        edits: Vec::new(),
        rests_on: std::collections::BTreeMap::new(),
        facts,
        done: true,
        note: format!("Answered by {} version {}", question.bundle.key, question.bundle.version.0),
        stays: BTreeMap::new(),
        next: Vec::new(),
        words: None,
        order: None,
        seen: Vec::new(),
        dry_run: false,
    })
}
