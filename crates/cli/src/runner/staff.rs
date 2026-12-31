//! What waits for the agents with a harness beside the questions to tools: messages of people, and tasks.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, create_dir_all};
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use factkeep_app::visible;
use factkeep_contract::{CommitId, Key, Saying};
use factkeep_team::shapes::{Messages, TellWork, Uses, WriteMessage};
use serde_json::json;

use super::agent::{Agent, counted_as};
use super::harness::{box_of, uses};
use super::rules::Rules;
use super::wall::clear;
use super::{Busy, Job, Left, Look, Runner, shift};
use crate::Said;
use crate::problem::Problem;
use crate::team::{Desktop, Me, Office};

const AGAIN: Duration = Duration::from_secs(60);

/// Turns an agent on again, at its own computer. No page and no server does this.
pub fn turn_on(desktop: &Desktop, name: &Key) -> Result<Said, Problem> {
    let Some((office, _)) = desktop.office_of_agent(name)? else {
        return Err(Problem::new(
            "no_key",
            format!(
                "`{name}` has no login on this computer, so it does not run here: `factkeep login --as {name}`"
            ),
        ));
    };
    let (_, folder) = box_of(name, &counted_as(&office.me()?, name))?;
    let was_off = shift::turn_on(&folder).map_err(|why| Problem::new("io", why))?;
    let is_halted = office.messages(name, true)?.halted.is_some();
    if is_halted {
        office.write_message(&WriteMessage { agent: name.clone(), says: Saying::On {} })?;
    }
    let text = if was_off || is_halted { "is on again" } else { "was on already" };
    Ok(Said::new(format!("{name}  {text}\n"), json!({"agent": name, "was_off": was_off || is_halted})))
}

/// Tells the server what an agent that rests used today, and its limits: when that changes, and now and then because a
/// server that began anew has forgotten it.
fn tell_limits(office: &Office, name: &Key, uses: Uses) {
    static TOLD: Mutex<BTreeMap<Key, (Uses, Instant)>> = Mutex::new(BTreeMap::new());
    let mut told = TOLD.lock().unwrap_or_else(PoisonError::into_inner);
    if told.get(name).is_some_and(|(old, at)| *old == uses && at.elapsed() < AGAIN) {
        return;
    }
    let tells = TellWork { runs: false, at: None, steps: Vec::new(), uses: Some(uses.clone()) };
    // Nobody waits for this, and it comes again.
    if office.tell_work(&tells).is_ok() {
        told.insert(name.clone(), (uses, Instant::now()));
    }
}

/// Nobody else on this computer has the agent, as long as the file is open.
fn alone(folder: &Path) -> Result<Option<File>, Problem> {
    let lost =
        |error: std::io::Error| Problem::new("io", format!("{} cannot be used: {error}", folder.display()));
    create_dir_all(folder).map_err(lost)?;
    // Windows locks no file that is open only to append.
    let file =
        File::options().create(true).truncate(false).write(true).open(folder.join("lock")).map_err(lost)?;
    Ok(file.try_lock().is_ok().then_some(file))
}

/// How an agent is that has a harness and does nothing here now.
pub enum Rests {
    /// Another runner on this computer has it.
    AtWork,
    /// It must not start, for this reason.
    Not(String),
    /// With its messages that wait.
    Yes(Option<Messages>),
}

/// Does what people ordered of an agent, and ends what a killed runner left behind of it. This comes before each start,
/// whatever it is for. `label` is its name on this computer.
pub fn rests(office: &Office, name: &Key, label: &str, folder: &Path) -> Result<Rests, Problem> {
    /// Those of whom this runner knows that nothing was left when it began.
    static ENDED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    let Some(_alone) = alone(folder)? else { return Ok(Rests::AtWork) };
    let is_known = ENDED.lock().unwrap_or_else(PoisonError::into_inner).contains(label);
    // Also when the server is away.
    let ended = if is_known { Ok(()) } else { clear(folder) };
    if ended.is_ok() {
        ENDED.lock().unwrap_or_else(PoisonError::into_inner).insert(label.to_owned());
    }
    match (shift::settle(office, name, folder, || clear(folder)), ended) {
        (Err(problem), _) if problem.code == "network" => Err(problem),
        (Err(problem), _) => Ok(Rests::Not(problem.message)),
        (Ok(_), Err(why)) => Ok(Rests::Not(why)),
        (Ok(talk), Ok(())) => Ok(Rests::Yes(talk)),
    }
}

impl Runner<'_> {
    /// Does what people ordered, and starts each agent with a harness for which something waits. `tried` holds what was
    /// started before, if each thing shall start only once.
    pub(super) fn look_for_agents(
        &self,
        me: &Me,
        busy: &mut Busy,
        left: &mut BTreeMap<Key, Left>,
        mut tried: Option<&mut BTreeSet<Key>>,
        start: impl Fn(Job),
    ) -> Result<Look, Problem> {
        let nothing = |is_full, holds_back| Look { upto: CommitId(0), holds_back, is_full };
        let rules = Rules::read(self.file, me)?;
        let Some(rules) = &rules else { return Ok(nothing(false, false)) };
        let staff: Vec<_> = rules.agents.iter().filter(|(_, start)| start.harness.is_some()).collect();
        if staff.is_empty() {
            return Ok(nothing(false, false));
        }
        // Before the tasks are read, so that one which goes back is among them.
        for (name, _) in &staff {
            if !busy.values().flatten().any(|works| works == *name) {
                let (_, folder) = box_of(name, &counted_as(me, name))?;
                if let Some(_held) = alone(&folder)? {
                    match shift::give_back(self.desktop, name, &folder, || clear(&folder)) {
                        // It stays held here, and is tried again.
                        Err(problem) if problem.code == "io" => eprintln!("{}", visible(&problem.message)),
                        done => done?,
                    }
                }
            }
        }
        let takers = staff.iter().filter(|(_, start)| start.takes.is_some()).map(|(name, _)| (*name).clone());
        let tasks = self.office.tasks_for(&takers.collect())?;
        left.retain(|key, old| {
            old.is_question || *key == old.tool || tasks.iter().any(|(task, _)| task == key)
        });
        let loud = tried.is_none();
        let mut holds_back = false;
        for (name, start_of) in staff {
            // A message can come while it ends, and nothing else says so.
            if busy.values().flatten().any(|works| works == name) {
                holds_back = true;
                continue;
            }
            if busy.len() >= rules.at_once {
                return Ok(nothing(true, false));
            }
            let is_new = |key: &Key| tried.as_ref().is_none_or(|tried| !tried.contains(key));
            let task = tasks.iter().find(|(task, agent)| agent == name && is_new(task)).map(|(task, _)| task);
            let mut leave = |key: &Key, why: String| {
                if loud && left.get(key).is_none_or(|old| old.why != why) {
                    eprintln!("left      {key}  {name}\n  {}", visible(&why));
                }
                left.insert(key.clone(), Left { tool: name.clone(), why, is_question: false });
            };
            let Some((office, _)) = self.desktop.office_of_agent(name)? else {
                if let Some(task) = task {
                    leave(
                        task,
                        format!("`{name}` has no login on this computer: `factkeep login --as {name}`"),
                    );
                }
                continue;
            };
            let (label, folder) = box_of(name, &counted_as(me, name))?;
            let talk = match rests(&office, name, &label, &folder)? {
                Rests::Yes(talk) => talk,
                Rests::AtWork => {
                    holds_back = true;
                    continue;
                }
                // The others go on without it.
                Rests::Not(why) => {
                    // Whoever sets it up sees its limits before they say yes to it.
                    if let Some(uses) = uses(start_of, &folder) {
                        tell_limits(&office, name, uses);
                    }
                    leave(name, why);
                    continue;
                }
            };
            if let Some(uses) = uses(start_of, &folder) {
                tell_limits(&office, name, uses);
            }
            let has_words = is_new(name) && talk.as_ref().is_some_and(|talk| !talk.messages.is_empty());
            let Some(waits) = (if has_words { Some(name) } else { task }) else {
                left.remove(name);
                continue;
            };
            if let Some(why) = shift::halted(talk.as_ref(), &folder, name) {
                leave(waits, why);
                continue;
            }
            let agent = match Agent::find(self.desktop, Some(rules), me, name, self.file)? {
                Ok(agent) => agent,
                Err(why) => {
                    leave(waits, why);
                    continue;
                }
            };
            // It is counted before, so that nothing starts uncounted.
            let why = agent.problem().or_else(|| agent.is_spent());
            if let Some(why) = why.map_or_else(|| agent.count(), |why| Ok(Some(why)))? {
                leave(waits, why);
                continue;
            }
            let job = if has_words {
                Job::Messages(Box::new(agent))
            } else {
                match agent.claim(waits) {
                    Ok(Some(claimed)) => Job::Task(Box::new(agent), Box::new(claimed)),
                    taken => {
                        agent.uncount()?;
                        match taken {
                            Err(problem) if problem.code == "network" => return Err(problem),
                            // Someone else was faster.
                            Err(problem)
                                if !matches!(&*problem.code, "taken" | "not_ready" | "busy" | "conflict") =>
                            {
                                leave(waits, problem.message);
                            }
                            _ => {}
                        }
                        continue;
                    }
                }
            };
            if let Some(tried) = &mut tried {
                tried.insert(waits.clone());
            }
            left.remove(waits);
            busy.insert(job.key().clone(), Some(name.clone()));
            holds_back = true;
            start(job);
        }
        Ok(nothing(false, holds_back))
    }
}
