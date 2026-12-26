//! What people see of the bundles of tools: which version answers, what waits, what was asked, and why a trigger
//! stopped. It only reads.
//!
//! No runner says that it is there. What is known is who took a question last, or asked one for a trigger, and only a
//! runner does that.

use std::collections::BTreeMap;

use factkeep_contract::{
    Act, Artifact, At, Dependency, Event, FileRef, Key, Marks, Question, Record, Review, State, Store,
    StoreError, Version,
};
use factkeep_core::{MOST_DEPTH, MOST_FAILURES, MOST_PER_DAY, Standing, Stop, day_of, standing, stop};

use crate::Error;
use crate::asking::key_of_reason;
use crate::index::by_a_person;
use crate::querying::{folder_of, read_bundle};
use crate::reviewing::approved_version;
use crate::shapes::{
    Asked, FileChange, Judged, PluginFile, PluginLine, PluginList, PluginVersion, Role, Seen, Stage, Stopped,
    StoppedBy, TriggerLine, Who,
};
use crate::team::Team;
use crate::triggering::note;

/// So many of the last questions are shown, and so many of each trigger.
const LAST: usize = 5;
const LAST_OF_TRIGGER: usize = 3;

impl<S: Store> Team<S> {
    /// Every bundle of tools, with what it did lately. Needs `read`.
    pub async fn plugins(&self, who: &Who) -> Result<PluginList, Error> {
        self.may(who, Role::Read, "looking at the bundles of tools")?;
        self.refresh().await?;
        let keys = self.index().bundles();
        let mut asked = self.asked_tools();
        let mut plugins = Vec::with_capacity(keys.len());
        for key in keys {
            let questions = asked.remove(&key).unwrap_or_default();
            plugins.extend(self.plugin(key, questions).await?);
        }
        self.mark_refused(&mut plugins).await?;
        Ok(PluginList { plugins })
    }

    /// Every question to each bundle, the newest first.
    fn asked_tools(&self) -> BTreeMap<Key, Vec<Told>> {
        let (now, index) = (self.now(), self.index());
        let mut all: BTreeMap<Key, Vec<Told>> = BTreeMap::new();
        for (key, entry) in index.questions_asked() {
            let (Some(question), Some(shown)) = (&entry.question, index.line(key, now)) else { continue };
            let why = match shown.line.state {
                State::Waiting(why) | State::Dropped(why) => Some(why),
                _ => None,
            };
            // Only a runner takes a question to a script, and only it asks for a trigger.
            let took = entry.held_by.last().filter(|_| entry.agent.is_none());
            let took = took.map(|holder| Seen { by: holder.by.clone(), at: holder.at });
            let fired = question.event.as_ref().is_some_and(|event| trigger_of(event).is_some());
            let fired = fired.then(|| Seen { by: entry.asked_by.clone(), at: entry.asked_at });
            all.entry(question.bundle.key.clone()).or_default().push(Told {
                after: entry.after.clone(),
                seen: took.into_iter().chain(fired).max_by_key(|seen| seen.at),
                asked: Asked {
                    task: key.clone(),
                    version: question.bundle.version,
                    tool: question.tool.clone(),
                    title: entry.title.clone(),
                    event: question.event.clone(),
                    asked_by: entry.asked_by.clone(),
                    asked_at: entry.asked_at,
                    stage: shown.stage,
                    why,
                    refused: false,
                },
            });
        }
        all
    }

    /// One bundle, or nothing if no version at this key is a folder.
    async fn plugin(&self, key: Key, told: Vec<Told>) -> Result<Option<PluginLine>, Error> {
        let seen_of = |version: Version| {
            let own = told.iter().filter(|one| one.asked.version == version);
            own.filter_map(|one| one.seen.clone()).max_by_key(|seen| seen.at)
        };
        // A tool that ran for another one is a part of that question.
        let parts: Vec<&Key> = told.iter().flat_map(|one| &one.after).collect();
        let whole: Vec<&Asked> =
            told.iter().map(|one| &one.asked).filter(|asked| !parts.contains(&&asked.task)).collect();
        let count = |stage: Stage| whole.iter().filter(|asked| asked.stage == stage).count();
        let (answered, failed) = (count(Stage::Done), count(Stage::Dropped));
        let others = whole.iter().filter(|asked| asked.event.as_ref().and_then(trigger_of).is_none());
        let mut line = PluginLine {
            versions: Vec::new(),
            problem: None,
            answered,
            failed,
            open: whole.len() - answered - failed,
            last: others.take(LAST).map(|asked| (*asked).clone()).collect(),
            triggers: BTreeMap::new(),
            seen: None,
            key: key.clone(),
        };
        let marks = Marks::key(&key);
        let both = [key.clone(), Review::decision_key(&key), marks];
        let mut histories = match self.store().history(&both, At::Latest).await {
            Ok(histories) => histories,
            Err(error @ StoreError::Unreadable(_)) => {
                line.problem = Some(error.to_string());
                return Ok(Some(line));
            }
            Err(error) => return Err(error.into()),
        };
        let marks = histories.pop().unwrap_or_default().pop();
        let marks = marks.and_then(|record| Marks::read(&record.fact)).unwrap_or_default();
        let decisions = histories.pop().unwrap_or_default();
        let versions = histories.pop().unwrap_or_default();
        let folder = |record: &Record| folder_of(&record.fact.value);
        let approved = approved_version(&versions, &decisions);
        let before = versions.iter().find(|record| Some(record.version) == approved);
        let newest = versions.iter().rev().find(|record| folder(record).is_some());
        // If a person approved it, it works until one agrees that it goes.
        let is_there = |newest: &&Record| approved.is_some() || !Artifact::is_trashed(&newest.fact);
        let Some(newest) = newest.filter(is_there) else { return Ok(None) };
        let old = before.and_then(folder);
        for record in before.into_iter().chain(Some(newest).filter(|newest| Some(newest.version) != approved))
        {
            let is_newer = Some(record.version) != approved;
            let compared = old.as_ref().filter(|_| is_newer);
            line.versions.push(self.version_of(record, &versions, &decisions, compared));
        }
        let Some(approved) = approved else { return Ok(Some(line)) };
        line.seen = seen_of(approved);
        let Some(bundle) = line.versions.first().and_then(|version| version.bundle.as_ref()) else {
            return Ok(Some(line));
        };
        let is_it = |said: &&Record| {
            let review = Review::read(&said.fact).and_then(Result::ok);
            review.is_some_and(|review| review.act == Act::Approve)
                && by_a_person(said)
                && Review::version_of(said, &key) == Some(approved)
        };
        let approval = decisions.iter().rev().find(is_it).map(|record| record.version);
        let today = day_of(self.now());
        for (name, trigger) in &bundle.triggers {
            let own = whole.iter().filter(|asked| asked.event.as_ref().and_then(trigger_of) == Some(name));
            let own = own.take(LAST_OF_TRIGGER).map(|asked| (*asked).clone()).collect();
            let mark = marks.0.get(name).cloned();
            let asked = mark.as_ref().filter(|mark| mark.day == today).map_or(0, |mark| mark.asked);
            let most = trigger.per_day.unwrap_or(MOST_PER_DAY);
            // What it did before the last approval stops it no more.
            let (ended, why) = match mark.filter(|mark| Some(mark.approval) == approval) {
                Some(mut mark) => self.ended(&mut mark).await?,
                None => Default::default(),
            };
            let stopped = match stop(&ended, asked, trigger.per_day, None) {
                Some(Stop::Failures) => Some(Stopped {
                    by: StoppedBy::Failures,
                    why: format!(
                        "its last {MOST_FAILURES} questions failed, or people refused the answers: {why}"
                    ),
                }),
                Some(Stop::Day) => Some(Stopped {
                    by: StoppedBy::Day,
                    why: format!(
                        "it asked {asked} times today, and at most {most} are allowed. It goes on tomorrow"
                    ),
                }),
                _ => {
                    let depth = key_of_reason(&note(&key, name, "depth", &today));
                    let is_told = self.index().line(&depth, self.now()).is_some();
                    is_told.then(|| Stopped {
                        by: StoppedBy::Depth,
                        why: format!(
                            "tasks asked for each other {MOST_DEPTH} deep today, so it left out what came after them"
                        ),
                    })
                }
            };
            line.triggers.insert(name.clone(), TriggerLine { asked, most, last: own, stopped });
        }
        Ok(Some(line))
    }

    /// One version, with each file that differs from the approved one.
    fn version_of(
        &self,
        record: &Record,
        versions: &[Record],
        decisions: &[Record],
        old: Option<&BTreeMap<String, FileRef>>,
    ) -> PluginVersion {
        let files = folder_of(&record.fact.value).unwrap_or_default();
        let read = read_bundle(&record.key, &record.fact.value, |sha256| self.small_file(sha256));
        let (bundle, problem) = match read {
            Ok((bundle, _)) => (Some(bundle), None),
            Err(problem) => (None, Some(problem)),
        };
        let stand = standing(record, versions, decisions, by_a_person);
        let judged = match stand.standing {
            Standing::Approved => Judged::Approved,
            Standing::Refused => Judged::Refused,
            Standing::Waiting(_) => Judged::Waiting,
        };
        let decision = stand.decision.filter(|_| judged != Judged::Waiting);
        let change = |path: &String, file: &FileRef| {
            old.map(|old| match old.get(path) {
                None => FileChange::New,
                Some(before) if before == file => FileChange::Same,
                Some(_) => FileChange::Changed,
            })
        };
        let now = files.iter().map(|(path, file)| PluginFile {
            path: path.clone(),
            size: file.size,
            change: change(path, file),
        });
        let gone = old.into_iter().flatten().filter(|(path, _)| !files.contains_key(*path));
        let gone = gone.map(|(path, file)| PluginFile {
            path: path.clone(),
            size: file.size,
            change: Some(FileChange::Gone),
        });
        PluginVersion {
            version: record.version,
            state: judged,
            by: record.by.agent.clone().or_else(|| record.by.person.clone()),
            at: record.recorded_at,
            decided_by: decision.and_then(|decision| decision.by.person.clone()),
            decided_at: decision.map(|decision| decision.recorded_at),
            bundle,
            problem,
            files: now.chain(gone).collect(),
        }
    }

    /// An answer that a person refused is there, and looks good only to who does not know that.
    async fn mark_refused(&self, plugins: &mut [PluginLine]) -> Result<(), Error> {
        let place = |bundle: &Key, asked: &Asked| {
            let bundle = Dependency { key: bundle.clone(), version: asked.version };
            let question = Question { bundle, tool: asked.tool.clone(), event: None };
            question.answer(&asked.task)
        };
        let done = |line: &PluginLine| {
            let all = line.last.iter().chain(line.triggers.values().flat_map(|trigger| &trigger.last));
            all.filter(|asked| asked.stage == Stage::Done)
                .map(|asked| place(&line.key, asked))
                .collect::<Vec<_>>()
        };
        let places: Vec<Key> = plugins.iter().flat_map(done).collect();
        let refused = self.refused(&places).await?;
        for line in plugins {
            let key = line.key.clone();
            let all =
                line.last.iter_mut().chain(line.triggers.values_mut().flat_map(|trigger| &mut trigger.last));
            all.for_each(|asked| {
                asked.refused = asked.stage == Stage::Done && refused.contains(&place(&key, asked));
            });
        }
        Ok(())
    }
}

/// A question, and what is not shown of it.
struct Told {
    asked: Asked,
    /// The tools that ran before.
    after: Vec<Key>,
    /// Which runner was there for it.
    seen: Option<Seen>,
}

/// The trigger that asked, if one did.
fn trigger_of(event: &Event) -> Option<&String> {
    match event {
        Event::Changed { trigger, .. } | Event::Approved { trigger, .. } | Event::Time { trigger, .. } => {
            Some(trigger)
        }
        Event::Query { .. } => None,
    }
}
