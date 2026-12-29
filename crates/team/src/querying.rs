//! Bundles of tools, and the questions to them.
//!
//! Nothing here runs a tool. A question is a task that only a runner takes, and a runner runs what a person approved
//! on a computer that allows it.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Act, Artifact, Body, Bundle, Dependency, Event, Expected, FileRef, Input, Key, Question, Ran, Recipe,
    Record, Review, State, Status, Store, StoreError, Task, Tool, Version, Write,
};
use factkeep_core::{about, bundle_problem};
use serde_json::{Value, json};

use crate::Error;
use crate::asking::{Making, Origin, event_reason, too_long};
use crate::claiming::the_end;
use crate::files::Hash;
use crate::index::by_a_person;
use crate::reviewing::{approved_version, is_approved};
use crate::shapes::{Answered, AnsweredFact, NewTask, Queried, Query, Role, Stage, ToolLine, ToolList, Who};
use crate::team::{ROUNDS, Team};

/// How many facts a tool can get. The answer rests on each of them.
const MOST_GIVEN: usize = 1_000;
/// So many characters of a question are in the title of its task.
const SHOWN: usize = 100;

/// The longest name of an event, in characters.
const LONGEST_EVENT: usize = 200;

/// A version of a bundle that a person approved.
pub(crate) struct Approved {
    pub at: Dependency,
    pub bundle: Bundle,
    pub files: BTreeMap<String, FileRef>,
    /// The newest decision that approves this version.
    pub approval: Option<Record>,
    /// What the agent of a tool does.
    instructions: BTreeMap<String, String>,
    /// The decision must still be the newest when something is written.
    pub unmoved: Expected,
}

/// What a question follows from.
pub(crate) enum From<'a> {
    /// The work of whoever asks: this task, or what they worked on lately.
    Caller(Option<(&'a Key, &'a Task)>),
    /// An event, and the task whose work it was if there is one.
    Event(Option<Box<Origin>>),
}

impl Approved {
    pub fn tool(&self, name: &str) -> Result<&Tool, Error> {
        let Dependency { key, version, .. } = &self.at;
        self.bundle.tools.get(name).ok_or_else(|| {
            let has: Vec<&str> = self.bundle.tools.keys().map(String::as_str).collect();
            Error::Invalid(format!(
                "`{key}` has no tool `{name}` in version {}: it has {}",
                version.0,
                has.join(", ")
            ))
        })
    }
}

/// What a claim of a question adds to it.
pub(crate) struct Taking {
    pub inputs: Vec<Input>,
    pub instructions: Option<String>,
    pub unmoved: Expected,
}

/// The files of a bundle, or `None` if this value is no folder.
pub fn folder_of(value: &Value) -> Option<BTreeMap<String, FileRef>> {
    let fact =
        factkeep_contract::Fact::new(value.clone(), factkeep_contract::Kind::Derived, Status::Proposed);
    match Artifact::read(&fact)?.ok()?.body {
        Body::Folder(files) => Some(files),
        _ => None,
    }
}

/// Reads the bundle at this key, with the instructions of each tool that an agent answers, and says what is wrong with
/// it. `file` reads one of its files by the SHA-256.
pub fn read_bundle(
    key: &Key,
    value: &Value,
    file: impl Fn(&str) -> Result<Vec<u8>, String>,
) -> Result<(Bundle, BTreeMap<String, String>), String> {
    let files = folder_of(value).ok_or("it is no folder of files: hand in the folder of the bundle")?;
    let named = Bundle::FILE;
    let text = files.get(named).ok_or_else(|| {
        format!("a folder below `plugins/` is a bundle, and it has no `{named}`: add one, or use another key")
    })?;
    let read = |name: &str, given: &FileRef| -> Result<String, String> {
        let text = file(&given.sha256).map_err(|problem| format!("`{name}`: {problem}"))?;
        String::from_utf8(text).map_err(|_| format!("`{name}` is no text in UTF-8"))
    };
    let bundle = bundle_from(key, &read(named, text)?)?;
    let mut instructions = BTreeMap::new();
    for (tool, name) in bundle.tools.iter().filter_map(|(tool, is)| Some((tool, is.instructions.as_ref()?))) {
        let given = files.get(name).ok_or_else(|| {
            format!("`{named}`: `tools.{tool}`: `instructions` names `{name}`, which is not in the folder")
        })?;
        let text = read(name, given)?;
        if text.trim().is_empty() {
            return Err(format!("`{name}` is empty: say what the agent does"));
        }
        instructions.insert(tool.clone(), text);
    }
    Ok((bundle, instructions))
}

/// Reads the text of a `plugin.toml`, and says what is wrong with it.
pub fn bundle_from(key: &Key, text: &str) -> Result<Bundle, String> {
    let named = Bundle::FILE;
    let bundle = factkeep_app::from_toml(text).map_err(|error| format!("`{named}`: {error}"))?;
    match bundle_problem(key, &bundle) {
        Some(problem) => Err(format!("`{named}`: {problem}")),
        None => Ok(bundle),
    }
}

/// The name in the text of a `plugin.toml`, which is the last part of the key where it belongs.
pub fn bundle_name(text: &str) -> Result<String, String> {
    let bundle: Bundle =
        factkeep_app::from_toml(text).map_err(|error| format!("`{}`: {error}", Bundle::FILE))?;
    Ok(bundle.name)
}

/// The SHA-256 of a whole folder: of the paths, sizes and hashes of its files. A runner allows a version by it, so a
/// change of any file changes it.
pub fn fingerprint(files: &BTreeMap<String, FileRef>) -> Hash {
    let files: BTreeMap<&str, (&str, u64)> =
        files.iter().map(|(path, file)| (path.as_str(), (file.sha256.as_str(), file.size))).collect();
    Hash::of(json!(files).to_string().as_bytes())
}

/// This tool, and before it each one that must run first, also for those. One that several need is there once.
fn with_first<'a>(bundle: &'a Bundle, name: &'a str, tool: &'a Tool) -> Vec<(&'a str, &'a Tool)> {
    let mut found: Vec<(&str, &Tool)> = vec![(name, tool)];
    let mut next = 0;
    while let Some((_, tool)) = found.get(next) {
        for first in &tool.first {
            if let Some((name, tool)) = bundle.tools.get_key_value(first)
                && found.iter().all(|(known, _)| known != name)
            {
                found.push((name, tool));
            }
        }
        next += 1;
    }
    found.reverse();
    found
}

impl<S: Store> Team<S> {
    /// Refuses a folder that lies where bundles are and is none, before it is written.
    pub(crate) fn is_bundle(&self, key: &Key, value: &Value) -> Result<(), Error> {
        if !Bundle::is_place(key) || folder_of(value).is_none() {
            return Ok(());
        }
        let read = read_bundle(key, value, |sha256| self.small_file(sha256));
        read.map_err(|problem| Error::Invalid(format!("`{key}`: {problem}")))?;
        self.carries_mandates(key, value)
    }

    /// The version of a bundle that answers: this one, or the newest that a person approved.
    pub(crate) async fn approved(&self, key: &Key, version: Option<Version>) -> Result<Approved, Error> {
        let decision = Review::decision_key(key);
        let both = [key.clone(), decision.clone()];
        let mut histories = self.history(&both).await?;
        let decisions = histories.pop().unwrap_or_default();
        let versions = histories.pop().unwrap_or_default();
        let newest = versions.last().ok_or_else(|| Error::NotFound(key.clone()))?.version;
        let found = match version {
            Some(version) => Some(version).filter(|version| is_approved(*version, &versions, &decisions)),
            None => approved_version(&versions, &decisions),
        };
        let record = versions.iter().find(|record| Some(record.version) == found).ok_or_else(|| {
            let which = version.map_or("no version".into(), |version| format!("version {}", version.0));
            let is = if version.is_some() { "is not approved" } else { "is approved" };
            let read = version.unwrap_or(newest);
            let how = self.how_to_approve(key, read);
            Error::Invalid(format!(
                "{which} of `{key}` {is}, so its tools answer nothing: read it with `factkeep artifact get \
                 {key}@{}`, and ask a person to {how}",
                read.0
            ))
        })?;
        let at = Dependency::new(key.clone(), record.version);
        let (bundle, instructions) =
            read_bundle(key, &record.fact.value, |sha256| self.small_file(sha256))
                .map_err(|problem| Error::Invalid(format!("`{key}` version {}: {problem}", at.version.0)))?;
        let unmoved = Expected { key: decision, version: decisions.last().map(|record| record.version) };
        let files = folder_of(&record.fact.value).unwrap_or_default();
        let approves = |said: &&Record| {
            let review = Review::read(&said.fact).and_then(Result::ok);
            review.is_some_and(|review| review.act == Act::Approve)
                && by_a_person(said)
                && versions.last().and_then(|newest| about(said, newest)) == Some(at.version)
        };
        let approval = decisions.iter().rev().find(approves).cloned();
        Ok(Approved { at, bundle, files, approval, instructions, unmoved })
    }

    /// The tools that can be asked: those of every bundle with an approved version. Needs `read`.
    pub async fn tools(&self, who: &Who) -> Result<ToolList, Error> {
        self.may(who, Role::Read, "looking at the tools")?;
        self.refresh().await?;
        let bundles = self.index().bundles();
        let mut tools = Vec::new();
        for key in bundles {
            let approved = match self.approved(&key, None).await {
                Ok(approved) => approved,
                // Whoever asks for a tool of this one hears why it cannot be asked.
                Err(Error::Invalid(_) | Error::NotFound(_) | Error::Store(StoreError::Unreadable(_))) => {
                    continue;
                }
                Err(error) => return Err(error),
            };
            for (name, tool) in &approved.bundle.tools {
                let bundle = approved.at.clone();
                let key = Question { bundle: bundle.clone(), tool: name.clone(), event: None }.key();
                tools.push(ToolLine { tool: key, about: tool.about.trim().to_owned(), bundle });
            }
        }
        Ok(ToolList { tools })
    }

    /// Asks a tool, which makes a task for a runner. Needs `work`.
    ///
    /// Whoever works on a task may ask without naming the claim: the question then counts as asked from that task.
    pub async fn query(&self, who: &Who, ask: &Query) -> Result<Queried, Error> {
        self.may_work(who, "asking a tool").await?;
        let question = ask.question.trim();
        if question.is_empty() {
            return Err(Error::Invalid("the question is empty: say what you want to know".into()));
        }
        too_long(question, "the question")?;
        let event = ask.event.as_ref().map(|name| Event::Query { name: name.clone() });
        if ask.event.as_ref().is_some_and(|name| {
            name.trim().is_empty()
                || name.chars().count() > LONGEST_EVENT
                || name.chars().any(char::is_control)
        }) {
            return Err(Error::Invalid(format!(
                "the event needs a name: one line of 1 to {LONGEST_EVENT} characters, such as `change-41`"
            )));
        }
        let parts = ask.tool.as_str().rsplit_once('/');
        let parts = parts.and_then(|(bundle, name)| Some((Key::parse(bundle).ok()?, name)));
        let Some((bundle, name)) = parts.filter(|(bundle, _)| Bundle::is_place(bundle)) else {
            return Err(Error::Invalid(format!(
                "`{}` is no tool: one has a key such as `shop/plugins/sales/lines`. Ask for the list of tools",
                ask.tool
            )));
        };
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let bundle = self.index().place_now(&bundle);
            let approved = self.approved(&bundle, None).await?;
            let from = self.works_on(who).await?;
            // If a person drops that task meanwhile, the question must not outlive it.
            let unmoved =
                from.as_ref().map(|(key, version, _)| Expected { key: key.clone(), version: Some(*version) });
            let from = From::Caller(from.as_ref().map(|(key, _, task)| (key, task)));
            let mut making = self.question(who, &approved, name, question, event.as_ref(), from).await?;
            // The tool that was asked comes last.
            let Some(asked) = making.keys.pop() else { continue };
            if making.known.contains(&asked) {
                return self.queried(who, &asked).await;
            }
            making.expected.extend(unmoved.into_iter().chain([approved.unmoved]));
            if self.commit(who, making.writes, making.expected).await?.is_some() {
                return self.queried(who, &asked).await;
            }
        }
        Err(Error::Busy)
    }

    /// Plans the tasks of one question: one for each tool that must run first, and that of the tool itself, the last.
    /// The same event always leads to the same tasks, also with a newer version of the bundle.
    pub(crate) async fn question(
        &self,
        who: &Who,
        approved: &Approved,
        name: &str,
        question: &str,
        event: Option<&Event>,
        from: From<'_>,
    ) -> Result<Making, Error> {
        let bundle = &approved.at.key;
        let parts = with_first(&approved.bundle, name, approved.tool(name)?);
        for (_, tool) in &parts {
            self.read_by(bundle, tool)?;
        }
        let start: String = question.chars().filter(|c| !c.is_control()).take(SHOWN).collect();
        let new = |(part, tool): &(&str, &Tool)| NewTask {
            name: (*part).to_owned(),
            title: format!("{part}: {start}"),
            goal: question.to_owned(),
            agent: tool.agent.clone(),
            after: tool.first.iter().collect::<BTreeSet<_>>().into_iter().cloned().collect(),
            inputs: Vec::new(),
            scope: Some(Question::answers(bundle)),
            locks: Vec::new(),
            needs_tip: false,
            needs_yes: false,
            gives: Vec::new(),
            page: None,
            until: None,
            reason: None,
        };
        let mut new: Vec<NewTask> = parts.iter().map(new).collect();
        if let Some(event) = event {
            for task in &mut new {
                task.reason = Some(event_reason(&json!([bundle, name, task.name, event])));
            }
        }
        let mut making = match from {
            From::Event(origin) => self.make_from(who, &new, origin.map(|origin| *origin), None).await?,
            From::Caller(parent) => self.make_as(who, &new, parent).await?,
        };
        for write in &mut making.writes {
            let part = making.keys.iter().zip(&parts).find(|(key, _)| **key == write.key);
            let (Some((_, (part, _))), Some(mut task)) = (part, Task::read(&write.fact)) else { continue };
            let question =
                Question { bundle: approved.at.clone(), tool: (*part).to_owned(), event: event.cloned() };
            task.scope = Some(question.answer(&write.key));
            task.question = Some(question);
            write.fact = task.fact();
        }
        Ok(making)
    }

    /// The facts that a tool gets, by key: all in the scopes that it reads, but nothing of its own bundle.
    fn read_by(&self, bundle: &Key, tool: &Tool) -> Result<Vec<Key>, Error> {
        let given = self.index().within(&tool.reads, bundle);
        if given.len() > MOST_GIVEN {
            return Err(Error::Invalid(format!(
                "this tool reads {} facts, and at most {MOST_GIVEN} can be given: let `reads` in its `{}` name \
                 smaller scopes",
                given.len(),
                Bundle::FILE
            )));
        }
        Ok(given)
    }

    /// What a runner takes with a question: the facts that it gives to the tool. The version must still be approved.
    pub(crate) async fn taking(&self, question: &Question) -> Result<Taking, Error> {
        self.refresh().await?;
        let Dependency { key, version, .. } = &self.index().names.link(&question.bundle);
        let approved = self.approved(key, Some(*version)).await?;
        let given = self.read_by(key, approved.tool(&question.tool)?)?;
        let input = |key: Key| Input { key, version: None, newest: false };
        Ok(Taking {
            inputs: given.into_iter().map(input).collect(),
            instructions: approved.instructions.get(&question.tool).cloned(),
            unmoved: approved.unmoved,
        })
    }

    /// What the agent of this question does, for one who holds it already.
    pub(crate) async fn instructions(&self, question: &Question) -> Result<Option<String>, Error> {
        let Dependency { key, version, .. } = &self.index().names.link(&question.bundle);
        let mut approved = self.approved(key, Some(*version)).await?;
        Ok(approved.instructions.remove(&question.tool))
    }

    /// The end of every question that comes after this one, which was dropped: nobody will answer it, so they would wait
    /// for ever. Other tasks that come after it wait for a person, as always.
    pub(crate) async fn end_after(
        &self,
        key: &Key,
        task: &Task,
    ) -> Result<(Vec<Write>, Vec<Expected>), Error> {
        let (Some(question), State::Dropped(why)) = (&task.question, &task.state) else {
            return Ok(Default::default());
        };
        self.refresh().await?;
        let after = self.index().questions_after(key);
        let known = self.newest(after.into_iter().collect()).await?;
        let why = the_end(format!("the tool `{}`, which runs before, gave no answer: {why}", question.tool));
        let (mut writes, mut expected) = (Vec::new(), Vec::new());
        for (key, record) in known {
            let Some(mut task) = self.task_in(&record).filter(|task| task.state == State::Open) else {
                continue;
            };
            task.state = State::Dropped(why.clone());
            task.note.clone_from(&why);
            expected.push(Expected { key: key.clone(), version: Some(record.version) });
            writes.push(Write::new(key, task.fact()));
        }
        Ok((writes, expected))
    }

    /// How the answer to this question is made. The tool got its facts when the task was claimed, so what came later,
    /// also while the claim was renewed, is not in it. A tool that needs a setting reads a source outside.
    pub(crate) async fn made_by_query(
        &self,
        key: &Key,
        task: &Task,
        question: &Question,
    ) -> Result<Option<Recipe>, Error> {
        let history = self.history(std::slice::from_ref(key)).await?.pop().unwrap_or_default();
        let is_this_claim = |record: &&Record| {
            Task::read(&record.fact)
                .is_some_and(|then| matches!(then.state, State::Claimed(_)) && then.tries == task.tries)
        };
        let Some(claimed) = history.iter().rev().take_while(is_this_claim).last() else { return Ok(None) };
        // Someone may have taken back the yes since. The answer can come all the same, and is made as it was.
        let Dependency { key, version, .. } = self.index().names.link(&question.bundle);
        let versions = self.history(std::slice::from_ref(&key)).await?.pop().unwrap_or_default();
        let record = versions.iter().find(|record| record.version == version);
        let bundle = record
            .and_then(|record| read_bundle(&key, &record.fact.value, |sha256| self.small_file(sha256)).ok());
        let Some(tool) = bundle.and_then(|(mut bundle, _)| bundle.tools.remove(&question.tool)) else {
            return Ok(None);
        };
        let ran =
            if tool.env.is_empty() { Ran::Commit(claimed.commit) } else { Ran::Time(claimed.recorded_at) };
        Ok(Some(Recipe::Query { words: task.goal.clone(), ran }))
    }

    /// How far a question is, and its answer. Needs `read`.
    pub async fn queried(&self, who: &Who, task: &Key) -> Result<Queried, Error> {
        self.may(who, Role::Read, "looking at an answer")?;
        let (_, asked) = self.read_task(task).await?;
        let question = asked.question.ok_or_else(|| {
            Error::Invalid(format!("`{task}` asks no tool: look at it with `task` or on the board"))
        })?;
        self.refresh().await?;
        let shown = self.index().line(task, self.now()).ok_or_else(|| Error::NotFound(task.clone()))?;
        let why = match shown.line.state {
            State::Waiting(why) | State::Dropped(why) => Some(why),
            _ => None,
        };
        let answer = if shown.stage == Stage::Done {
            let place = self.index().place_now(&question.answer(task));
            self.answered(&place, &asked.outputs).await?
        } else {
            None
        };
        let tool = question.key();
        Ok(Queried {
            task: task.clone(),
            tool,
            bundle: question.bundle,
            stage: shown.stage,
            why,
            agent: asked.agent,
            blocked_by: shown.line.blocked_by,
            answer,
        })
    }

    /// The answer, as it was given.
    async fn answered(&self, place: &Key, outputs: &[Dependency]) -> Result<Option<Answered>, Error> {
        let keys: Vec<Key> = outputs.iter().map(|one| one.key.clone()).collect();
        let histories = self.history(&keys).await?;
        let records = outputs.iter().zip(histories).filter_map(|(output, versions)| {
            versions.into_iter().find(|record| record.version == output.version)
        });
        let (report, facts): (Vec<Record>, Vec<Record>) = records.partition(|record| record.key == *place);
        let Some(record) = report.into_iter().next() else { return Ok(None) };
        let report = match Artifact::read(&record.fact) {
            Some(Ok(Artifact { body: Body::Markdown(text), .. })) => text,
            _ => return Ok(None),
        };
        let fact =
            |Record { key, version, fact, .. }: Record| AnsweredFact { key, version, value: fact.value };
        Ok(Some(Answered {
            key: record.key,
            version: record.version,
            report,
            rests_on: record.fact.rests_on,
            facts: facts.into_iter().map(fact).collect(),
        }))
    }
}
