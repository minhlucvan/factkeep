//! Starts the program of an agent for one question, in a folder with that task, and looks at what became of it.
//!
//! The program and its words come only from the settings of this computer. The question, the facts and the earlier answers
//! are files in the folder. The agent hands its answer in by itself, with its own login.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use factkeep_app::{Error, visible};
use factkeep_contract::{Clock, Key, Saying, State, Task, Tool};
use factkeep_team::shapes::{ClaimAsk, Claimed, GiveUp, Held, WriteMessage};
use factkeep_team::workspace::{From, Workspace};

use super::guard::Plan;
use super::harness::Harnessed;
use super::proxy;
use super::rules::{Rules, Start, how_to_start};
use super::script::{Ended, tail, watch};
use super::shift::{self, Shift, Work};
use super::staff::{self, Rests};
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
    /// What runs it behind a wall, if it is not started as it is.
    boxed: Option<Harnessed>,
    /// Under which name its starts are counted.
    counted: String,
    clock: Clock,
}

/// After so many sessions in a row that brought nothing, it stops until a person looks.
const MOST_EMPTY: u32 = 5;

/// Under which name an agent is counted and has its folder on this computer.
pub fn counted_as(me: &Me, name: &Key) -> String {
    [&*me.store, me.workspace.as_deref().unwrap_or_default(), name.as_str()].join(" ")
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
        let counted = counted_as(me, name);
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

    /// Why its model takes no more calls of it today, if so: no tokens are left, or too many calls failed.
    pub fn is_spent(&self) -> Option<String> {
        let boxed = self.boxed.as_ref()?;
        if proxy::is_failing(&boxed.place.state()) {
            return Some(format!("`{}` stopped: {}", self.name, shift::failing()));
        }
        let limit = boxed.plan.limit;
        shift::is_spent(&boxed.place.folder, &self.day(), limit).then(|| {
            format!(
                "`{}` used its {limit} tokens for today: it goes on tomorrow in UTC, or with a larger `tokens_per_day`",
                self.name
            )
        })
    }

    /// Does what people ordered of it, and says why it must not start for anything now, if so.
    pub fn is_held(&self) -> Result<Option<String>, Problem> {
        let Some(boxed) = &self.boxed else { return Ok(None) };
        let place = &boxed.place;
        Ok(match staff::rests(&self.office, &self.name, &place.agent, &place.folder)? {
            Rests::AtWork => Some("another runner on this computer has this agent at work".into()),
            Rests::Not(why) => Some(why),
            Rests::Yes(talk) => {
                shift::halted(talk.as_ref(), &place.folder, &self.name).or_else(|| self.is_spent())
            }
        })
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

    /// Claims a task for it, for as long as it may work or for an hour, which is then renewed.
    pub fn claim(&self, task: &Key) -> Result<Option<Claimed>, Problem> {
        let longest = self.boxed.as_ref().map(|boxed| boxed.longest).unwrap_or_default();
        let minutes = Some(shift::claim_minutes(longest));
        Ok(self.office.claim(&ClaimAsk { task: Some(task.clone()), minutes, runner: false })?)
    }

    /// Does a task that is no question, or answers the messages that wait if there is none.
    pub fn work(&self, claimed: Option<&Claimed>, loud: bool) -> End {
        let Some(boxed) = &self.boxed else { return End::Failed };
        let shift = self.shift(boxed);
        let ran = shift.go(claimed.map_or(Work::Talk, Work::Task));
        let (why, last, answered, counts, refused) = match ran {
            Ok(ended) => {
                self.remember(boxed, &ended);
                (ended.why, ended.last, ended.answered, ended.counts, ended.refused)
            }
            Err(why) => (why, String::new(), 0, true, None),
        };
        let (end, said) = match claimed {
            Some(claimed) => self.look(&claimed.held.task, &why, false),
            None if answered > 0 => (End::Answered, String::new()),
            None => (End::Failed, why),
        };
        self.give_rest_back(&shift, &said);
        let at = claimed.map_or(&self.name, |claimed| &claimed.held.task);
        if loud || end == End::Failed {
            say_end(end, at, &said, &last);
        }
        let folder = &boxed.place.folder;
        if let Some(why) = refused {
            self.stop_itself(why.to_owned());
        } else if end != End::Failed || answered > 0 {
            shift::without_a_result(folder, false);
        } else if counts && shift::without_a_result(folder, true) >= MOST_EMPTY {
            shift::without_a_result(folder, false);
            let why = format!("{MOST_EMPTY} sessions in a row brought nothing. The last one: {said}");
            self.stop_itself(why);
        }
        end
    }

    /// Starts nothing more until a person lets it go on.
    fn stop_itself(&self, why: String) {
        let stop = WriteMessage { agent: self.name.clone(), says: Saying::Stop { why } };
        if let Err(refusal) = self.office.write_message(&stop) {
            eprintln!("{} could not be stopped: {}", self.name, visible(&refusal.message));
        }
    }

    /// What the agent took by itself goes back too, because nothing of it is left.
    fn give_rest_back(&self, shift: &Shift<'_>, why: &str) {
        let why = if why.is_empty() { "the agent ended before it was done" } else { why };
        // If nobody could be told, it goes back when the server is there again.
        if shift::give_all_back(&self.office, why).is_ok() {
            shift.let_go();
        }
    }

    /// Does not start it again today if a call was over the limit.
    fn remember(&self, boxed: &Harnessed, ended: &shift::Ended) {
        if ended.is_spent && !proxy::is_failing(&boxed.place.state()) {
            shift::spend(&boxed.place.folder, &self.day(), boxed.plan.limit);
        }
    }

    fn shift<'a>(&'a self, boxed: &'a Harnessed) -> Shift<'a> {
        Shift { name: &self.name, boxed, office: &self.office, from: &self.from }
    }

    /// Starts the program in a new folder with the task, and says what became of it.
    pub fn answer(&self, tool: &Tool, claimed: &Claimed, loud: bool) -> End {
        let task = &claimed.held.task;
        let limit = Duration::from_secs(tool.seconds().into());
        let mut refused = None;
        let ran = match &self.boxed {
            Some(boxed) => {
                let ended = self.shift(boxed).go(Work::Question(claimed, limit));
                ended.map(|ended| {
                    self.remember(boxed, &ended);
                    refused = ended.refused;
                    (ended.why, ended.last)
                })
            }
            None => self.run(claimed, limit).map(|Ended { wrong, code, last, .. }| {
                (
                    wrong.unwrap_or_else(|| format!("the agent ended with code {code}, without an answer")),
                    last,
                )
            }),
        };
        let (why, last) = ran.unwrap_or_else(|why| (why, String::new()));
        let (end, said) = self.look(task, &why, true);
        if let Some(boxed) = &self.boxed {
            self.give_rest_back(&self.shift(boxed), &said);
        }
        if let Some(why) = refused {
            self.stop_itself(why.to_owned());
        }
        if loud || end == End::Failed {
            say_end(end, task, &said, &last);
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
    /// A question to a tool is then over, and any other task is given back.
    fn look(&self, task: &Key, why: &str, is_over: bool) -> (End, String) {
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
                match self.office.give_up(&GiveUp { held, note: why.to_owned(), drop: is_over }) {
                    Ok(_) => (End::Failed, why.to_owned()),
                    Err(refusal) => untold(&refusal.message),
                }
            }
            _ => (End::Failed, format!("{why}. Someone else has the task now")),
        }
    }
}

fn say_end(end: End, at: &Key, said: &str, last: &str) {
    match end {
        End::Answered => eprintln!("answered  {at}"),
        End::Asked => eprintln!("asked     {at}\n  {}", visible(said)),
        End::Failed => {
            eprintln!("failed    {at}\n  {}", visible(said));
            // They can hold whatever it read here, so nobody else gets them.
            if !last.trim().is_empty() {
                eprintln!("  Its last words, which stay on this computer:");
                tail(last.trim_end()).lines().for_each(|line| eprintln!("  {}", visible(line)));
            }
        }
    }
}
