//! What someone says about a version, and which task made it.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Act, Artifact, At, Dependency, Expected, Fact, Key, Kind, Page, Record, Review, State, Status, Store,
    Task, Version, Write, is_kept,
};
use factkeep_core::{Approval, approval, blocks, find};

use crate::Error;
use crate::asking::too_long;
use crate::index::{by_a_person, is_below};
use crate::shapes::{Judge, Origin, Role, Who};
use crate::team::{ROUNDS, Team};

/// How many keys one listing gives.
const PAGE: usize = 1_000;

impl<S: Store> Team<S> {
    /// Approves or refuses one exact version, or says something about it. A decision needs `approve`, and a comment
    /// `work`. Gives the decision, or the comment.
    pub async fn review(&self, who: &Who, judge: &Judge) -> Result<Dependency, Error> {
        let Judge { key, saw, act, text, at } = judge;
        match act {
            Act::Comment => self.may_work(who, "saying something about a version")?,
            Act::Approve | Act::Refuse => self.may(who, Role::Approve, "approving or refusing a version")?,
        }
        too_long(text, "the text")?;
        let text = text.trim();
        if text.is_empty() && *act != Act::Approve {
            return Err(Error::Invalid("the text is empty: say what is wrong, or what you mean".into()));
        }
        if text.is_empty() && at.is_some() {
            return Err(Error::Invalid("there is a place without a text: say what you mean there".into()));
        }
        if is_kept(key) {
            return Err(Error::Invalid(format!(
                "`{key}` belongs to the team itself: name a fact or an artifact"
            )));
        }
        for _ in 0..ROUNDS {
            let decision = Review::decision_key(key);
            let histories = self.store().history(&[key.clone(), decision.clone()], At::Latest).await?;
            let [versions, decisions] = histories.as_slice() else {
                return Err(Error::NotFound(key.clone()));
            };
            if versions.is_empty() {
                return Err(Error::NotFound(key.clone()));
            }
            let record = versions.iter().find(|record| record.version == *saw).ok_or_else(|| {
                Error::Invalid(format!("`{key}` has no version {}: name the version you read", saw.0))
            })?;
            let about = |act, at, status, text: &str| {
                let value = Review { act, at, by: who.name.to_string(), seal: None }.to_value();
                let mut fact = Fact::new(value, Kind::Asserted, status);
                fact.rests_on = vec![Dependency { key: key.clone(), version: *saw }];
                text.clone_into(&mut fact.text);
                fact
            };
            let (mut writes, mut expected) = (Vec::new(), Vec::new());
            if *act != Act::Comment {
                let (status, words) = match act {
                    Act::Refuse => (
                        Status::Disputed,
                        format!(
                            "Refused. The open comments below `{}` say what is wrong.",
                            Review::scope(key)
                        ),
                    ),
                    _ => (Status::Supported, String::new()),
                };
                let last = decisions.last().map(|record| record.version);
                expected.push(Expected { key: decision.clone(), version: last });
                writes.push(Write { key: decision, fact: about(*act, None, status, &words) });
            }
            if !text.is_empty() {
                if let Some(at) = at {
                    stands(record, at)?;
                }
                let comment = self.free_comment(key).await?;
                expected.push(Expected { key: comment.clone(), version: None });
                let fact = about(Act::Comment, at.clone(), Status::Proposed, text);
                writes.push(Write { key: comment, fact });
            }
            let first = writes.first().map(|write| write.key.clone());
            if let (Some(done), Some(key)) = (self.commit(who, writes, expected).await?, first) {
                return Ok(Dependency { key, version: done.versions[0] });
            }
        }
        Err(Error::Busy)
    }

    /// The first number that no comment has.
    async fn free_comment(&self, of: &Key) -> Result<Key, Error> {
        let scope = Review::scope(of);
        let mut taken = BTreeSet::new();
        let mut after = None;
        loop {
            let page = Page { after, limit: PAGE };
            let keys = self.store().scan(Some(&scope), page, At::Latest).await?;
            after = keys.last().cloned();
            let last = keys.len() < PAGE;
            taken.extend(keys);
            if last {
                break;
            }
        }
        let free = (1..).map(|number| Review::comment_key(of, number)).find(|key| !taken.contains(key));
        free.ok_or(Error::Busy)
    }

    /// Which task made each version of an artifact, the newest first. A version that no task made is left out. Needs
    /// `read`.
    ///
    /// An artifact only says which task it is from. Here the task must name that version too.
    pub async fn made_by(&self, who: &Who, key: &Key) -> Result<Vec<Origin>, Error> {
        self.may(who, Role::Read, "asking where an artifact comes from")?;
        let versions = self.store().history(std::slice::from_ref(key), At::Latest).await?.pop();
        let versions = versions.filter(|all| !all.is_empty()).ok_or_else(|| Error::NotFound(key.clone()))?;
        let task_of = |record: &Record| {
            let sources =
                record.fact.evidence.iter().filter_map(|evidence| Key::parse(&evidence.source).ok());
            sources.into_iter().find(|key| is_below(key, Task::SCOPE))
        };
        let tasks: BTreeSet<Key> = versions.iter().filter_map(task_of).collect();
        let tasks: Vec<Key> = tasks.into_iter().collect();
        let histories: BTreeMap<Key, Vec<Record>> =
            tasks.iter().cloned().zip(self.store().history(&tasks, At::Latest).await?).collect();
        let origin = |record: &Record| {
            let task = task_of(record)?;
            let steps = histories.get(&task)?;
            let pushed = steps.iter().position(|step| step.commit == record.commit)?;
            let output = Dependency { key: key.clone(), version: record.version };
            Task::read(&steps[pushed].fact).filter(|task| task.outputs.contains(&output))?;
            // The version before it holds the claim, also if this push finished the task.
            let before = Task::read(&steps[pushed.checked_sub(1)?].fact)?;
            let State::Claimed(claim) = before.state else { return None };
            Some(Origin {
                version: record.version,
                task,
                by: claim.by,
                instance: claim.instance,
                agent: claim.agent,
                inputs: before.inputs,
            })
        };
        Ok(versions.iter().rev().filter_map(origin).collect())
    }
}

/// The newest version of an agent that a person approved and did not take back, given every version of it and of the
/// decision about it, oldest first. A claim works with the same one.
pub fn approved_version(versions: &[Record], decisions: &[Record]) -> Option<Version> {
    let artifact = |record: &&Record| Artifact::read(&record.fact).is_some();
    let versions: Vec<Record> = versions.iter().filter(artifact).cloned().collect();
    match approval(&versions, decisions, by_a_person) {
        Approval::Version(version) => Some(version),
        Approval::Never | Approval::TakenBack => None,
    }
}

/// Refuses a place that is not in this version, because nobody could find it again.
fn stands(record: &Record, at: &factkeep_contract::Place) -> Result<(), Error> {
    let artifact = Artifact::read(&record.fact).and_then(Result::ok);
    let found = artifact.and_then(|artifact| find(&artifact.body, &blocks(&artifact.body), at));
    found.map(|_| ()).ok_or_else(|| {
        Error::Invalid(
            "this place is not in that version, or could be more than one: speak about the whole artifact"
                .into(),
        )
    })
}
