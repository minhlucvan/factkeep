//! Starts the program of an agent for one question, in a folder with that task, and looks at what became of it.
//!
//! The program and its words come only from the settings of this computer. The question, the facts and the earlier answers
//! are files in the folder. The agent hands its answer in by itself, with its own login.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use factkeep_app::{Error, visible};
use factkeep_contract::{Clock, Key, State, Task, Tool};
use factkeep_team::shapes::{Claimed, GiveUp, Held};
use factkeep_team::workspace::{From, Workspace};

use super::guard::Plan;
use super::harness::Harnessed;
use super::rules::{Rules, Start, how_to_start};
use super::script::{Ended, tail, watch};
use super::walls::Wall;
use crate::problem::Problem;
use crate::settings;
use crate::team::{Desktop, Me, Office};

/// What says which agent or session a program is. One that starts here is neither the runner nor who started that.
const NAMES: [&str; 2] = ["AI_AGENT", "CLAUDE_CODE_SESSION_ID"];
const OURS: &str = "FACTKEEP_";

/// What became of a question.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum End {
    Answered,
    Failed,
    /// The agent asked a person, and starts again after the answer.
    Asked,
}

/// An agent that can start here.
pub struct Agent {
    pub name: Key,
    /// The same place as that of the runner, with the login of the agent.
    pub office: Office,
    from: From,
    start: Start,
    /// What runs it in a container, if that is no program of this computer.
    boxed: Option<Harnessed>,
    /// Under which name its starts are counted.
    counted: String,
    clock: Clock,
}

impl Agent {
    /// The agent with its program and its login. The inner error says what is missing on this computer.
    pub fn find(
        desktop: &Desktop,
        rules: Option<&Rules>,
        me: &Me,
        name: &Key,
        file: &Path,
    ) -> Result<Result<Self, String>, Problem> {
        let Some(start) = rules.and_then(|rules| rules.agents.get(name)).cloned() else {
            return Ok(Err(how_to_start(name, file)));
        };
        let login = || {
            format!(
                "`{name}` works with a login of its own, and has none for this place on this computer: run `factkeep login \
                 --as {name}`"
            )
        };
        let Some((office, from)) = desktop.office_of_agent(name)? else { return Ok(Err(login())) };
        match office.me() {
            Ok(is) if is.name == name.as_str() && is.workspace == me.workspace => {}
            Ok(_) => return Ok(Err(login())),
            Err(refusal) if refusal.code == "no_key" => return Ok(Err(login())),
            Err(refusal) => return Err(refusal.into()),
        }
        let counted = [&*me.store, me.workspace.as_deref().unwrap_or_default(), name.as_str()].join(" ");
        let boxed = match rules.filter(|_| start.harness.is_some()) {
            None => None,
            Some(rules) => match Harnessed::find(&office, rules, file, name, &counted, &from)? {
                Ok(boxed) => Some(boxed),
                Err(why) => return Ok(Err(why)),
            },
        };
        Ok(Ok(Self { name: name.clone(), office, from, start, boxed, counted, clock: desktop.clock.clone() }))
    }

    /// Why it cannot start now, if so.
    pub fn problem(&self) -> Option<String> {
        self.boxed.as_ref()?.problem()
    }

    /// Tries the walls around it.
    pub fn check(&self) -> Result<Vec<Wall>, String> {
        self.boxed.as_ref().map_or_else(|| Ok(Vec::new()), Harnessed::check)
    }

    /// Counts one more start, or says why there is none today.
    pub fn count(&self) -> Result<Option<String>, Error> {
        let most = self.start.per_day;
        let may = settings::count(&self.counted, &self.day(), most, true)?;
        Ok((!may).then(|| {
            format!(
                "`{}` was started {most} times today, which is its `per_day`: it goes on tomorrow in UTC, or with a \
                 larger number",
                self.name
            )
        }))
    }

    /// Takes the last count back, because nothing was started.
    pub fn uncount(&self) -> Result<(), Error> {
        settings::count(&self.counted, &self.day(), self.start.per_day, false).map(|_| ())
    }

    fn day(&self) -> String {
        (self.clock)().to_string().chars().take_while(|letter| *letter != 'T').collect()
    }

    /// Starts the program in a new folder with the task, and says what became of it.
    pub fn answer(&self, tool: &Tool, claimed: &Claimed, loud: bool) -> End {
        let task = &claimed.held.task;
        let limit = Duration::from_secs(tool.seconds().into());
        let ran = match &self.boxed {
            Some(boxed) => boxed.work(&self.office, &self.from, claimed, limit),
            None => self.run(claimed, limit).map(|Ended { wrong, code, last, .. }| {
                (
                    wrong.unwrap_or_else(|| format!("the agent ended with code {code}, without an answer")),
                    last,
                )
            }),
        };
        let (why, last) = ran.unwrap_or_else(|why| (why, String::new()));
        let (end, said) = self.look(task, &why);
        match end {
            End::Answered if loud => eprintln!("answered  {task}"),
            End::Asked if loud => eprintln!("asked     {task}\n  {}", visible(&said)),
            End::Answered | End::Asked => {}
            End::Failed => {
                eprintln!("failed    {task}\n  {}", visible(&said));
                // They can hold whatever it read here, so nobody else gets them.
                if !last.trim().is_empty() {
                    eprintln!("  Its last words, which stay on this computer:");
                    tail(last.trim_end()).lines().for_each(|line| eprintln!("  {}", visible(line)));
                }
            }
        }
        end
    }

    fn run(&self, claimed: &Claimed, limit: Duration) -> Result<Ended, String> {
        // Each run has a new folder, which is gone with it.
        let place = tempfile::Builder::new().prefix("factkeep-task-").tempdir();
        let place = place.map_err(|error| format!("this computer has no place for the task: {error}"))?;
        let root = place.path().join("task");
        Workspace::pull(&self.office, &root, claimed, &self.from)
            .map_err(|stopped| format!("the task could not be put into a folder: {stopped}"))?;
        let mut words = self.start.start.iter().cloned();
        let plan = Plan {
            program: words.next().unwrap_or_default(),
            words: words.collect(),
            env: self.env(),
            folder: root,
            input: String::new(),
        };
        watch("the agent", &plan, limit, false)
    }

    /// The environment of the runner, because an agent program needs its own login and settings, but without a key, a
    /// name or a session of ours.
    fn env(&self) -> BTreeMap<String, String> {
        let env = std::env::vars_os();
        let env = env.filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?)));
        let is_ours = |name: &str| name.to_ascii_uppercase().starts_with(OURS) || NAMES.contains(&name);
        let mut env: BTreeMap<_, _> = env.filter(|(name, _)| !is_ours(name)).collect();
        env.insert("FACTKEEP_AGENT".into(), self.name.to_string());
        env
    }

    /// What became of the task. One that the agent still holds ends here, or it would wait for nobody.
    fn look(&self, task: &Key, why: &str) -> (End, String) {
        let untold = |problem: &str| (End::Failed, format!("{why}\n  Nobody could be told: {problem}"));
        let record = match self.office.record(task, None) {
            Ok(record) => record,
            Err(problem) => return untold(&problem.message),
        };
        match Task::read(&record.fact).map(|task| task.state) {
            Some(State::Done) => (End::Answered, String::new()),
            Some(State::Waiting(question)) => (End::Asked, question),
            Some(State::Dropped(why)) => (End::Failed, why),
            Some(State::Claimed(claim)) if claim.instance == self.from.instance => {
                let held = Held { task: task.clone(), claim: record.version };
                match self.office.give_up(&GiveUp { held, note: why.to_owned(), drop: true }) {
                    Ok(_) => (End::Failed, why.to_owned()),
                    Err(refusal) => untold(&refusal.message),
                }
            }
            _ => (End::Failed, format!("{why}. Someone else has the task now")),
        }
    }
}
