//! Bundles of tools, and the questions to them.
//!
//! Nothing here runs a tool. A question is a task that only a runner takes, and a runner runs what a person approved
//! on a computer that allows it.

use std::collections::BTreeMap;

use factkeep_contract::{
    Artifact, At, Body, Bundle, Dependency, Expected, FileRef, Input, Key, Question, Record, Review, State,
    Status, Store, StoreError, Task, Tool, Version,
};
use factkeep_core::bundle_problem;
use serde_json::Value;

use crate::Error;
use crate::asking::too_long;
use crate::files::Hash;
use crate::reviewing::{approved_version, is_approved};
use crate::shapes::{Answered, AnsweredFact, NewTask, Queried, Query, Role, Stage, ToolLine, ToolList, Who};
use crate::team::{ROUNDS, Team};

/// How many facts a tool can get. The answer rests on each of them.
const MOST_GIVEN: usize = 1_000;
/// So many characters of a question are in the title of its task.
const SHOWN: usize = 100;

/// A version of a bundle that a person approved.
struct Approved {
    at: Dependency,
    bundle: Bundle,
    /// The decision must still be the newest when something is written.
    unmoved: Expected,
}

impl Approved {
    fn tool(&self, name: &str) -> Result<&Tool, Error> {
        let Dependency { key, version } = &self.at;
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

/// Reads the bundle at this key and says what is wrong with it. `file` reads one of its files by the SHA-256.
fn read_bundle(
    key: &Key,
    value: &Value,
    file: impl Fn(&str) -> Result<Vec<u8>, String>,
) -> Result<Bundle, String> {
    let files = folder_of(value).ok_or("it is no folder of files: hand in the folder of the bundle")?;
    let named = Bundle::FILE;
    let text = files.get(named).ok_or_else(|| {
        format!("a folder below `plugins/` is a bundle, and it has no `{named}`: add one, or use another key")
    })?;
    let text = file(&text.sha256).map_err(|problem| format!("`{named}`: {problem}"))?;
    let text = String::from_utf8(text).map_err(|_| format!("`{named}` is no text in UTF-8"))?;
    bundle_from(key, &text)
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

/// The SHA-256 of a whole folder: of the paths, sizes and hashes of its files. A runner allows a version by it, so a
/// change of any file changes it.
pub fn fingerprint(files: &BTreeMap<String, FileRef>) -> Hash {
    let files: BTreeMap<&str, (&str, u64)> =
        files.iter().map(|(path, file)| (path.as_str(), (file.sha256.as_str(), file.size))).collect();
    Hash::of(serde_json::json!(files).to_string().as_bytes())
}

impl<S: Store> Team<S> {
    /// Refuses a folder that lies where bundles are and is none, before it is written.
    pub(crate) fn is_bundle(&self, key: &Key, value: &Value) -> Result<(), Error> {
        if !Bundle::is_place(key) || folder_of(value).is_none() {
            return Ok(());
        }
        let read = read_bundle(key, value, |sha256| self.small_file(sha256));
        read.map(|_| ()).map_err(|problem| Error::Invalid(format!("`{key}`: {problem}")))
    }

    /// The version of a bundle that answers: this one, or the newest that a person approved.
    async fn approved(&self, key: &Key, version: Option<Version>) -> Result<Approved, Error> {
        let decision = Review::decision_key(key);
        let both = [key.clone(), decision.clone()];
        let mut histories = self.store().history(&both, At::Latest).await?;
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
            let read = version.unwrap_or(newest).0;
            Error::Invalid(format!(
                "{which} of `{key}` {is}, so its tools answer nothing: read it with `factkeep artifact get \
                 {key}@{read}`, and ask a person to run `factkeep approve {key} --saw {read}`"
            ))
        })?;
        let at = Dependency { key: key.clone(), version: record.version };
        let bundle = read_bundle(key, &record.fact.value, |sha256| self.small_file(sha256))
            .map_err(|problem| Error::Invalid(format!("`{key}` version {}: {problem}", at.version.0)))?;
        let unmoved = Expected { key: decision, version: decisions.last().map(|record| record.version) };
        Ok(Approved { at, bundle, unmoved })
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
                let key = Question { bundle: bundle.clone(), tool: name.clone() }.key();
                tools.push(ToolLine { tool: key, about: tool.about.trim().to_owned(), bundle });
            }
        }
        Ok(ToolList { tools })
    }

    /// Asks a tool, which makes a task for a runner. Needs `work`.
    ///
    /// Whoever works on a task may ask without naming the claim: the question then counts as asked from that task.
    pub async fn query(&self, who: &Who, ask: &Query) -> Result<Queried, Error> {
        self.may_work(who, "asking a tool")?;
        let question = ask.question.trim();
        if question.is_empty() {
            return Err(Error::Invalid("the question is empty: say what you want to know".into()));
        }
        too_long(question, "the question")?;
        let parts = ask.tool.as_str().rsplit_once('/');
        let parts = parts.and_then(|(bundle, name)| Some((Key::parse(bundle).ok()?, name)));
        let Some((bundle, name)) = parts.filter(|(bundle, _)| Bundle::is_place(bundle)) else {
            return Err(Error::Invalid(format!(
                "`{}` is no tool: one has a key such as `shop/plugins/sales/lines`. Ask for the list of tools",
                ask.tool
            )));
        };
        for _ in 0..ROUNDS {
            let approved = self.approved(&bundle, None).await?;
            let tool = approved.tool(name)?;
            self.refresh().await?;
            self.read_by(&bundle, tool)?;
            let held = self.index().held(&who.name, &who.instance, self.now()).next().cloned();
            let parent = match held {
                Some(key) => Some((self.read_task(&key).await?.1, key)),
                None => None,
            };
            let start: String = question.chars().filter(|c| !c.is_control()).take(SHOWN).collect();
            let new = NewTask {
                name: name.to_owned(),
                title: format!("{name}: {start}"),
                goal: question.to_owned(),
                agent: None,
                after: Vec::new(),
                inputs: Vec::new(),
                scope: Some(Question::answers(&bundle)),
                locks: Vec::new(),
                needs_playbook: false,
                reason: None,
            };
            let parent = parent.as_ref().map(|(task, key)| (key, task));
            let mut making = self.make(who, &[new], parent).await?;
            let mut asked = None;
            for write in &mut making.writes {
                let Some(mut task) = Task::read(&write.fact) else { continue };
                let question = Question { bundle: approved.at.clone(), tool: name.to_owned() };
                task.scope = Some(question.answer(&write.key));
                task.question = Some(question);
                write.fact = task.fact();
                asked = Some(write.key.clone());
            }
            making.expected.push(approved.unmoved);
            if self.commit(who, making.writes, making.expected).await?.is_some()
                && let Some(task) = asked
            {
                return self.queried(who, &task).await;
            }
        }
        Err(Error::Busy)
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
        let Dependency { key, version } = &question.bundle;
        let approved = self.approved(key, Some(*version)).await?;
        self.refresh().await?;
        let given = self.read_by(key, approved.tool(&question.tool)?)?;
        let input = |key: Key| Input { key, version: None, newest: false };
        Ok(Taking { inputs: given.into_iter().map(input).collect(), unmoved: approved.unmoved })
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
            self.answered(&question.answer(task), &asked.outputs).await?
        } else {
            None
        };
        let tool = question.key();
        Ok(Queried { task: task.clone(), tool, bundle: question.bundle, stage: shown.stage, why, answer })
    }

    /// The answer, as it was given.
    async fn answered(&self, place: &Key, outputs: &[Dependency]) -> Result<Option<Answered>, Error> {
        let keys: Vec<Key> = outputs.iter().map(|one| one.key.clone()).collect();
        let histories = self.store().history(&keys, At::Latest).await?;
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
