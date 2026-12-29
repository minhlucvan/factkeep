//! Starting work from the steps of a page: the run, its page, the page that lists all such work, and the task of each step
//! in one commit.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Artifact, Body, Dependency, Evidence, Expected, Fact, FactId, Key, Kind, MAX_KEY, PageStep, Run, Status,
    StepOf, Steps, Store, Task, Version, Write,
};
use factkeep_core::{above_power, has_power};

use super::reading::Known;
use crate::Error;
use crate::asking::is_agent;
use crate::index::below;
use crate::playbooks::run_of;
use crate::shapes::{Follow, Followed, NewTask, PageAt, Role, Who};
use crate::steps::wanted;
use crate::team::{ROUNDS, Team};

const LONGEST_LINE: usize = 200;
/// The longest last part of the address of a page that is made here.
const LONGEST_NAME: usize = 60;
/// How many pages with one title may stand below one list.
pub(crate) const MOST_ALIKE: usize = 1_000;

/// The page below which the page of the work goes.
struct List {
    key: Key,
    /// Nothing if it is made with this work.
    version: Option<Version>,
}

/// What an agent reads of a step. All of it is from the approved words, or it is an address.
fn goal(page: &Key, place: usize, steps: &Steps, uses: &BTreeMap<FactId, Option<Key>>) -> String {
    let step = &steps.steps[place];
    let (number, all) = (place + 1, steps.steps.len());
    let mut goal = format!(
        "Step {number} of {all} of `{page}`, in the words that a person approved:\n\n{}\n",
        step.says.trim()
    );
    if let Some(role) = &step.role {
        goal += &format!("\nThe role in it is {role}.\n");
    }
    let at = |id: &Option<FactId>| id.as_ref().map(|id| uses.get(id).cloned().flatten());
    match at(&step.uses) {
        Some(Some(key)) => goal += &format!("\nWork with the page `{key}`, which is among the inputs.\n"),
        Some(None) => {
            goal += "\nThe page that it should work with is in the trash or gone. Say so in the note.\n"
        }
        None => {}
    }
    match at(&step.to) {
        Some(Some(key)) => goal += &format!("\nA page that you make goes below `{key}`.\n"),
        _ => goal += "\nWhat you make stays with this work.\n",
    }
    goal
}

/// The one line that says what the work is about.
fn one_line(line: &str) -> Result<&str, Error> {
    let line = line.trim();
    if line.is_empty() || line.chars().count() > LONGEST_LINE || line.chars().any(char::is_control) {
        return Err(Error::Invalid(format!(
            "say in one line of 1 to {LONGEST_LINE} characters what this work is about, such as `Release 14`"
        )));
    }
    Ok(line)
}

/// The last part of an address for this title.
pub(crate) fn name_for(title: &str) -> String {
    let words = title.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty());
    let name = words.map(str::to_ascii_lowercase).collect::<Vec<_>>().join("-");
    let name: String = name.chars().take(LONGEST_NAME).collect();
    let name = name.trim_end_matches('-');
    if name.is_empty() { "work".into() } else { name.into() }
}

/// A page with no more than its sign. One that an agent makes is a proposal, like everything of an agent.
fn empty_page(who: &Who, title: String, sign: String, run: &Key) -> Fact {
    let body = Body::Markdown(sign);
    let page = Artifact { title, body, cites: Vec::new(), from_file: None, trashed: false, asks: None };
    let is_proposal = who.role < Role::Approve || is_agent(who);
    let kind = if is_agent(who) { Kind::Derived } else { Kind::Asserted };
    let status = if is_proposal { Status::Proposed } else { Status::Supported };
    let mut fact = Fact::new(page.to_value(), kind, status);
    fact.evidence = vec![Evidence { source: run.to_string(), quote: None }];
    fact
}

impl<S: Store> Team<S> {
    /// Starts work that follows the approved steps of a page. The work keeps these steps, whatever comes later. Needs
    /// `work`.
    pub async fn follow(&self, who: &Who, ask: &Follow) -> Result<Followed, Error> {
        self.may_work(who, "starting work").await?;
        let line = one_line(&ask.line)?;
        for _ in 0..ROUNDS {
            let known = self.known_steps(&ask.key).await?;
            let (version, steps) = to_follow(&known)?;
            let at = Dependency::new(Steps::key(&known.id), version);
            // As with a playbook, whoever works on a task need not name the claim.
            let parent = self.works_on(who).await?;
            let scope = above_power(&ask.key);
            let list = self.list_for(ask, &at.key, scope.as_ref()).await?;
            let page = self.free_below(Some(&list.key), &name_for(line))?;
            let uses = self.where_now(&steps.steps).await?;
            let new: Vec<NewTask> = (0..steps.steps.len())
                .map(|place| self.task_of(place, steps, goal(&ask.key, place, steps, &uses), scope.as_ref()))
                .collect();
            let making = self.make_as(who, &new, parent.as_ref().map(|(key, _, task)| (key, task))).await?;
            let Some(run_key) = making.keys.first().and_then(run_of) else { continue };
            let names = new.iter().map(|task| task.name.clone());
            let tasks: BTreeMap<String, Key> = names.zip(making.keys).collect();
            let run = Run {
                playbook: at.clone(),
                scope: scope.unwrap_or_else(|| list.key.clone()),
                works_on: BTreeMap::new(),
                started_by: who.name.to_string(),
                started_at: self.now(),
                why: line.to_owned(),
                tasks: tasks.clone(),
                skipped: BTreeMap::new(),
                stopped: None,
                page: Some(Dependency::new(page.clone(), Version(1))),
                list: Some(Dependency::new(list.key.clone(), list.version.unwrap_or(Version(1)))),
                sent_back: Vec::new(),
            };
            let mut writes = vec![
                Write::new(run_key.clone(), run.fact()),
                Write::new(
                    page.clone(),
                    empty_page(who, line.to_owned(), self.sign_of_work(&page).await?, &run_key),
                ),
            ];
            if list.version.is_none() {
                let title = format!("Work: {}", known.title());
                let sign = self.sign_of_work(&list.key).await?;
                writes.push(Write::new(list.key.clone(), empty_page(who, title, sign, &run_key)));
            }
            for ((write, step), new) in making.writes.into_iter().zip(&steps.steps).zip(&new) {
                let Some(mut task) = Task::read(&write.fact) else { continue };
                let reads = step.uses.as_ref().and_then(|id| uses.get(id).cloned().flatten());
                let of = StepOf {
                    run: run_key.clone(),
                    name: new.name.clone(),
                    part: false,
                    reads: reads.into_iter().collect(),
                    gives: Vec::new(),
                    needs_yes: false,
                    not_by: Vec::new(),
                    stays: Vec::new(),
                    earlier: Vec::new(),
                    is_yes: step.is_yes,
                    to: step.to.clone(),
                };
                task.inputs = wanted(&of);
                task.step = Some(of);
                writes.push(Write::new(write.key, task.fact()));
            }
            let made: Vec<Key> = std::iter::once(page.clone())
                .chain(list.version.is_none().then(|| list.key.clone()))
                .collect();
            let mut expected = making.expected;
            expected.extend(self.in_scope(who, &made, None).await?);
            expected.extend(self.unlocked(&made, None).await?);
            expected.extend([
                Expected { key: run_key.clone(), version: None },
                Expected { key: page.clone(), version: None },
                Expected { key: list.key.clone(), version: list.version },
                known.unmoved(),
            ]);
            if ask.key != list.key {
                expected.push(Expected { key: ask.key.clone(), version: Some(known.page.version) });
            }
            if self.commit(who, writes, expected).await?.is_some() {
                let mut found = self.newest([page.clone(), list.key.clone()].into()).await?;
                let mut at_now = |key: Key| {
                    let record = found.remove(&key);
                    let version = record.as_ref().map_or(Version(1), |record| record.version);
                    PageAt { id: record.and_then(|record| record.id), key, version }
                };
                let (page, list) = (at_now(page), at_now(list.key));
                return Ok(Followed { run: run_key, page, list, steps: at, tasks });
            }
        }
        Err(Error::Busy)
    }

    /// The task of a step. It comes after all steps before it, so it gets the results of each.
    fn task_of(&self, place: usize, steps: &Steps, goal: String, scope: Option<&Key>) -> NewTask {
        let step = &steps.steps[place];
        NewTask {
            name: name_of(place),
            title: step.title.clone(),
            goal,
            agent: step.who.clone(),
            after: (0..place).map(name_of).collect(),
            inputs: Vec::new(),
            scope: scope.cloned(),
            locks: Vec::new(),
            needs_tip: false,
            needs_yes: false,
            gives: Vec::new(),
            page: None,
            until: None,
            reason: None,
        }
    }

    /// Where the pages stand now that these steps name. Nothing for one in the trash.
    async fn where_now(&self, steps: &[PageStep]) -> Result<BTreeMap<FactId, Option<Key>>, Error> {
        let ids: BTreeSet<&FactId> = steps.iter().flat_map(|step| step.uses.iter().chain(&step.to)).collect();
        self.refresh().await?;
        let index = self.index();
        Ok(ids.into_iter().map(|id| (id.clone(), index.page_with(id))).collect())
    }

    /// The page below which this work goes: the one that the start names, or that of the last work of this kind, or else a
    /// new one.
    async fn list_for(&self, ask: &Follow, steps: &Key, scope: Option<&Key>) -> Result<List, Error> {
        self.refresh().await?;
        let last = self.index().last_list(steps).filter(|list| !gives_power(list));
        if let Some(key) = ask.list.clone().or(last) {
            let page = self.newest([key.clone()].into()).await?.remove(&key);
            let page = page.ok_or_else(|| Error::NotFound(key.clone()))?;
            let wrong = |why: &str| {
                Err(Error::Invalid(format!("`{key}` {why}: name another page for the list of this work")))
            };
            if gives_power(&key) {
                return wrong(
                    "is a place by which agents work, and the pages of this work would be there too",
                );
            }
            if Artifact::read(&page.fact).is_none() || crate::team::is_ours(&key) {
                return wrong("is no page");
            }
            if Artifact::is_trashed(&page.fact) {
                return wrong("is in the trash");
            }
            return Ok(List { key, version: Some(page.version) });
        }
        let page = ask.key.as_str().rsplit('/').next().unwrap_or_default();
        Ok(List { key: self.free_below(scope, &name_for(&format!("work {page}")))?, version: None })
    }

    /// This address, or one like it with a number, where nothing stands or stood.
    pub(crate) fn free_like(&self, key: &Key) -> Result<Key, Error> {
        match key.as_str().rsplit_once('/') {
            Some((place, name)) => self.free_below(Key::parse(place).ok().as_ref(), name),
            None => self.free_below(None, key.as_str()),
        }
    }

    /// An address below this place where nothing stands or stood, and by which no agent works.
    pub(crate) fn free_below(&self, place: Option<&Key>, name: &str) -> Result<Key, Error> {
        let index = self.index();
        for number in 1..=MOST_ALIKE {
            let name = if number == 1 { name.to_owned() } else { format!("{name}-{number}") };
            let key = match place {
                Some(place) if place.as_str().len() + 1 + name.len() > MAX_KEY => {
                    return Err(Error::Invalid(format!(
                        "the address of `{place}` is too long for a page below it: name another page for the list"
                    )));
                }
                Some(place) => below(place.as_str(), &name),
                None => Key::parse(&name).map_err(|error| Error::Invalid(error.to_string()))?,
            };
            if index.newest(&key).is_none() && index.went(&key).is_none() && !has_power(&key) {
                return Ok(key);
            }
        }
        Err(Error::Invalid(format!("{MOST_ALIKE} pages here have this title: say in the line what is new")))
    }
}

fn name_of(place: usize) -> String {
    format!("step-{}", place + 1)
}

/// Whether agents would work by a page below this one.
fn gives_power(list: &Key) -> bool {
    has_power(list) || has_power(&below(list.as_str(), "work"))
}

/// The steps that new work follows, or what is missing.
fn to_follow(known: &Known) -> Result<(Version, &Steps), Error> {
    let page = &known.page.key;
    let wrong = |why: String| Err(Error::Invalid(why));
    if Artifact::is_trashed(&known.page.fact) {
        return wrong(format!("`{page}` is in the trash, so no work starts from it: bring it back first"));
    }
    if let Some((version, steps)) =
        known.versions.iter().find(|(version, _)| Some(*version) == known.approved)
    {
        return Ok((*version, steps));
    }
    let Some((newest, _)) = known.versions.last() else {
        return wrong(format!(
            "nobody has read the steps of `{page}` yet: read them, and ask a person to say yes"
        ));
    };
    wrong(if known.decided >= Some(*newest) {
        format!("no version of the steps of `{page}` has a yes: change the words, and read them again")
    } else {
        format!("version {} of the steps of `{page}` waits for the yes of a person", newest.0)
    })
}
