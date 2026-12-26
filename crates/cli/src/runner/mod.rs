//! Answers the questions to the tools of a team, on the computer of a person who allows it.
//!
//! A script runs only if a person approved its version, which the team checks when the question is taken, and if the
//! settings of this computer name exactly its files.

pub mod guard;
mod rules;
mod script;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use factkeep_app::visible;
use factkeep_contract::wire::Refusal;
use factkeep_contract::{
    Bundle, Dependency, GivenFact, Key, Question, Record, Tool, ToolAnswer, ToolRequest,
};
use factkeep_team::shapes::{ClaimAsk, Claimed, GiveUp, Made, Push};
use factkeep_team::workspace::{self, Desk};
use factkeep_team::{answer_problem, folder_of};
use serde_json::{Value, json};

use self::rules::Rules;
use self::script::{Hidden, Script};
use crate::Said;
use crate::problem::Problem;
use crate::team::{Desktop, Office, RunnerCommand};

/// How many minutes a question is held beyond the time of its script. If the runner dies, another one waits so long.
const MORE: u32 = 2;
/// After a failure of the network it is tried again so soon.
const AGAIN: Duration = Duration::from_secs(5);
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
        Some(RunnerCommand::Guard) => Err(Problem::new("usage", "only `factkeep runner` starts this")),
        None => Runner { office: &desktop.office_of_runner()?, file: &file }.go_on(once),
    }
}

struct Runner<'a> {
    office: &'a Office,
    file: &'a Path,
}

/// A tool that may run here, with all that is known before its question is taken.
struct Ready {
    record: Record,
    files: BTreeSet<String>,
    tool: Tool,
    env: BTreeMap<String, String>,
}

/// Why a question stays for others, or for later.
struct Left {
    tool: Key,
    why: String,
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
        let (mut answered, mut failed) = (0, 0);
        let mut left: BTreeMap<Key, Left> = BTreeMap::new();
        let (tell, told) = channel();
        thread::scope(|scope| -> Result<(), Problem> {
            let mut busy = BTreeSet::new();
            let mut end = |busy: &mut BTreeSet<Key>, (task, done): (Key, bool)| {
                busy.remove(&task);
                *(if done { &mut answered } else { &mut failed }) += 1;
            };
            loop {
                while let Ok(ended) = told.try_recv() {
                    end(&mut busy, ended);
                }
                let looked = self.look(&me, &mut busy, &mut left, !once, |ready, claimed| {
                    let (tell, task) = (tell.clone(), claimed.held.task.clone());
                    scope.spawn(move || {
                        let done = self.answer(&ready, &claimed, !once);
                        tell.send((task, done)).ok();
                    });
                });
                let look = match looked {
                    Ok(look) => look,
                    Err(problem) if once => return Err(problem),
                    Err(problem) => {
                        eprintln!("{}", visible(&problem.message));
                        thread::sleep(AGAIN);
                        continue;
                    }
                };
                if !busy.is_empty() && (once || look.is_full) {
                    // Those that run hold a copy of `tell`, so this cannot fail.
                    if let Ok(ended) = told.recv() {
                        end(&mut busy, ended);
                    }
                } else if once {
                    return Ok(());
                } else if let Err(refusal) = self.office.changed(look.upto) {
                    eprintln!("{}", visible(&refusal.message));
                    thread::sleep(AGAIN);
                }
            }
        })?;
        let mut text = format!("{answered} answered, {failed} failed, {} left\n", left.len());
        for (task, Left { tool, why }) in &left {
            text += &format!("{task}  {tool}\n  {}\n", visible(why));
        }
        let left: Vec<Value> = left
            .into_iter()
            .map(|(task, left)| json!({"task": task, "tool": left.tool, "why": left.why}))
            .collect();
        Ok(Said::new(text, json!({"answered": answered, "failed": failed, "left": left})))
    }

    /// Takes each waiting question that may run here, the oldest first, until enough run at once.
    fn look(
        &self,
        me: &crate::team::Me,
        busy: &mut BTreeSet<Key>,
        left: &mut BTreeMap<Key, Left>,
        loud: bool,
        start: impl Fn(Ready, Claimed),
    ) -> Result<Look, Problem> {
        // Read each time, so that what a person allows counts at once.
        let rules = Rules::read(self.file, me)?;
        let at_once = rules.as_ref().map_or(1, |rules| rules.at_once);
        let (waiting, upto) = self.office.waiting()?;
        left.retain(|task, _| waiting.iter().any(|(waits, _)| waits == task));
        for (task, question) in waiting {
            if busy.contains(&task) {
                continue;
            }
            if busy.len() >= at_once {
                return Ok(Look { upto, is_full: true });
            }
            let mut leave = |why: String| {
                let is_new = left.get(&task).is_none_or(|old| old.why != why);
                if loud && is_new {
                    eprintln!("left      {task}  {}\n  {}", question.key(), visible(&why));
                }
                left.insert(task.clone(), Left { tool: question.key(), why });
            };
            let ready = match self.ready(rules.as_ref(), &question)? {
                Ok(ready) => ready,
                Err(why) => {
                    leave(why);
                    continue;
                }
            };
            let minutes = Some(ready.tool.seconds().div_ceil(60) + MORE);
            match self.office.claim(&ClaimAsk { task: Some(task.clone()), minutes, runner: true }) {
                Ok(Some(claimed)) => {
                    left.remove(&task);
                    busy.insert(task);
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
        Ok(Look { upto, is_full: false })
    }

    /// Whether the settings of this computer let this version run, and give it all it needs. The inner error says why
    /// not.
    fn ready(&self, rules: Option<&Rules>, question: &Question) -> Result<Result<Ready, String>, Problem> {
        let Dependency { key, version } = &question.bundle;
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
        let mut env = BTreeMap::new();
        for name in &tool.env {
            let Some(value) = allowed.env.get(name) else {
                return Ok(Err(format!(
                    "it needs the setting `{name}`: write it in `env` for this bundle in {}",
                    self.file.display()
                )));
            };
            env.insert(name.clone(), value.clone());
        }
        Ok(Ok(Ready { record, files: files.into_keys().collect(), tool, env }))
    }

    /// Runs the script and hands in what it answered, or why it did not. Says whether there is an answer.
    fn answer(&self, ready: &Ready, claimed: &Claimed, loud: bool) -> bool {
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
        done.is_ok()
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
        let fact = |Record { key, version, fact, .. }: Record| GivenFact {
            key,
            version,
            value: fact.value,
            text: Some(fact.text).filter(|text| !text.is_empty()),
            status: fact.status,
        };
        let request = ToolRequest {
            protocol: Bundle::PROTOCOL,
            tool: question.tool.clone(),
            question: claimed.task.goal.clone(),
            event: None,
            facts: given.into_iter().map(fact).collect(),
            inputs: Vec::new(),
        };

        // Each run has new folders, which are gone with it.
        let place = tempfile::Builder::new().prefix("factkeep-run-").tempdir();
        let place =
            place.map_err(|error| failed("this computer has no place for the script", error.to_string()))?;
        let (bundle, work) = (place.path().join("bundle"), place.path().join("work"));
        std::fs::create_dir(&work)
            .map_err(|error| failed("this computer has no place", error.to_string()))?;
        workspace::save(self.office, ready.record.clone(), Some(&bundle))
            .map_err(|stopped| failed("the bundle could not be unpacked", stopped.to_string()))?;
        let script = Script {
            run: &ready.tool.run,
            env: &ready.env,
            limit: Duration::from_secs(ready.tool.seconds().into()),
            files: ready.files.iter().map(String::as_str).collect(),
        };
        let answer = script::run(&script, &bundle, &work, json!(request).to_string())?;
        let answer: ToolAnswer = serde_json::from_slice(&answer).map_err(|error| {
            format!("the answer of the script is not the JSON that is asked for: {error}")
        })?;
        if let Some(problem) = answer_problem(&answer, &versions.keys().collect()) {
            return Err(format!("the answer of the script is wrong: {problem}"));
        }
        let push = handed_in(claimed, question, answer, &versions, hidden)?;
        self.office.push(&push).map(|_| ()).map_err(|refusal| refused("the answer was not taken", &refusal))
    }
}

struct Look {
    upto: factkeep_contract::CommitId,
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
        facts,
        done: true,
        note: format!("Answered by {} version {}", question.bundle.key, question.bundle.version.0),
        next: Vec::new(),
    })
}
