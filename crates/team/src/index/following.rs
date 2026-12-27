//! Work that follows a page, as the index knows it: whose turn it is, what a yes is about, and where a result goes.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Dependency, Drafted, FactId, Key, Run, Stands, State, StepOf, Steps, Timestamp};
use factkeep_core::{RunStage, StepStage, Turn, run_stage, work_stage};

use super::{Entry, Index};
use crate::members::is_an_agent;
use crate::shapes::{PageAt, RunIs, ToSign, WaitsForMe, WorkAt};

impl Index {
    /// Why no agent gets this step of work that follows a page: its words name nobody, or somebody who has left since.
    pub fn for_nobody(&self, step: &StepOf, agent: Option<&Key>) -> Option<String> {
        if step.part || self.runs.get(&step.run)?.page.is_none() {
            return None;
        }
        let Some(agent) = agent else {
            return Some("this step names nobody, so a person must say who does it".into());
        };
        let is_out = self.member(agent).is_some_and(|(_, member)| member.stands == Stands::Out);
        is_out.then(|| format!("`{agent}` has left the team, so a person must say who does this step"))
    }

    /// Whether a person still signs what this task makes. `None` means that it is no step of work that follows a page.
    pub fn is_signed_later(&self, task: &Key) -> Option<bool> {
        let entry = self.tasks.get(task)?;
        let step = entry.step.as_ref().filter(|step| !step.part)?;
        let run = self.runs.get(&step.run).filter(|run| run.page.is_some())?;
        let signs = |(name, _, other): &(&str, &Key, &Entry)| {
            other.number > entry.number
                && other.step.as_ref().is_some_and(|step| step.is_yes)
                && other.state != State::Done
                && !run.skipped.contains_key(*name)
        };
        Some(run.stopped.is_none() && self.main_steps(run).iter().any(signs))
    }

    /// Where a draft of this step goes: where a person said, or else below the page that the approved words name. If it
    /// cannot go there, this says why.
    pub fn goes_to(&self, step: &StepOf, draft: &Drafted) -> (Option<Key>, Option<String>) {
        if let Some(chosen) = &draft.chosen {
            return (chosen.place.clone(), None);
        }
        let Some(to) = &step.to else { return (None, None) };
        let stays = |why: &str| (None, Some(format!("{why}, so this stays with the work")));
        let Some(page) = self.page_with(to) else {
            return stays("the page where it should go is in the trash or gone");
        };
        let name = draft.place.as_str().rsplit('/').next().unwrap_or_default();
        match Key::parse(&format!("{page}/{name}")) {
            Ok(place) => (Some(place), None),
            Err(_) => stays("its address there would be too long"),
        }
    }

    /// The pages that a step made, and where each goes. One that nobody signs any more goes nowhere by itself.
    pub(super) fn made(&self, task: &Key, entry: &Entry) -> Vec<ToSign> {
        let is_signed = self.is_signed_later(task) == Some(true);
        let made = |output: &Dependency| {
            let page = self.pages.get(&output.key).filter(|page| !page.trashed)?;
            let draft = entry.drafts.iter().find(|draft| draft.key == output.key);
            let (place, why) = draft
                .zip(entry.step.as_ref())
                .map_or((None, None), |(draft, step)| self.goes_to(step, draft));
            Some(ToSign {
                what: Dependency::new(output.key.clone(), page.version),
                title: page.title.clone(),
                is_draft: draft.is_some(),
                place: place.filter(|_| is_signed),
                chosen_by: draft.and_then(|draft| Some(draft.chosen.as_ref()?.by.clone())),
                why,
            })
        };
        entry.outputs.iter().filter_map(made).collect()
    }

    /// What the next yes of this work is about, if that is what comes next.
    pub(super) fn to_sign(&self, run: &Run, now: Timestamp) -> Vec<ToSign> {
        let steps = self.main_steps(run);
        let is_over =
            |name: &str, entry: &Entry| entry.state == State::Done || run.skipped.contains_key(name);
        let is_yes = |entry: &Entry| entry.step.as_ref().is_some_and(|step| step.is_yes);
        let Some(next) = steps.iter().position(|(name, _, entry)| !is_over(name, entry)) else {
            return Vec::new();
        };
        let (_, task, entry) = steps[next];
        let waits = matches!(self.turn(task, entry, now), Turn::Blocked(_));
        if run.page.is_none() || run.stopped.is_some() || !is_yes(entry) || waits {
            return Vec::new();
        }
        let first = steps[..next].iter().rposition(|(.., entry)| is_yes(entry)).map_or(0, |last| last + 1);
        let since = steps[first..next].iter().filter(|(name, ..)| !run.skipped.contains_key(*name));
        let (mut all, mut order) = (BTreeMap::new(), Vec::new());
        for one in since.flat_map(|(_, task, entry)| self.made(task, entry)) {
            let key = one.what.key.clone();
            if all.insert(key.clone(), one).is_none() {
                order.push(key);
            }
        }
        order.into_iter().filter_map(|key| all.remove(&key)).collect()
    }

    /// The page below which the last work with these steps stands, if it is still there.
    pub fn last_list(&self, steps: &Key) -> Option<Key> {
        // The key of a run has only the day, and two can start at the same moment. The id of a page has its commit.
        let began = |run: &&Run| Some(self.pages.get(&run.page.as_ref()?.key)?.id.as_ref()?.commit());
        let last = self.runs.values().filter(|run| run.playbook.key == *steps).max_by_key(began)?;
        let list = self.names.link(last.list.as_ref()?).key;
        self.pages.get(&list).is_some_and(|page| !page.trashed).then_some(list)
    }

    /// Where the page with this id stands now, if it is not in the trash.
    pub fn page_with(&self, id: &FactId) -> Option<Key> {
        let mut pages = self.pages.iter().filter(|(_, page)| page.id.as_ref() == Some(id) && !page.trashed);
        pages.next().map(|(key, _)| key.clone())
    }

    /// The place of the step that this work is at, how far that is, and its task. `None` if every step is over.
    fn step_now<'a>(
        &'a self,
        run: &'a Run,
        now: Timestamp,
    ) -> Option<(usize, StepStage, &'a str, &'a Entry)> {
        let steps = self.main_steps(run).into_iter().enumerate();
        let mut steps = steps.map(|(place, (name, key, entry))| {
            (place, self.stage(&self.turn(key, entry, now), entry), name, entry)
        });
        steps.find(|(_, stage, ..)| !matches!(stage, StepStage::Passed | StepStage::Skipped))
    }

    /// Who has this step, if anyone.
    fn whose<'a>(&self, entry: &'a Entry) -> Option<&'a Key> {
        let step = entry.step.as_ref()?;
        entry.agent.as_ref().filter(|agent| self.for_nobody(step, Some(agent)).is_none())
    }

    /// The line of this work in its list.
    pub(super) fn work_at(&self, run: &Run, stage: RunIs, now: Timestamp) -> Option<WorkAt> {
        let key = self.names.link(run.page.as_ref()?).key;
        let page = self.pages.get(&key)?;
        let at = self.step_now(run, now);
        let who = at.and_then(|(.., entry)| self.whose(entry));
        let stage = work_stage(stage.into(), at.map(|(_, stage, ..)| (stage, who)));
        let at = at.filter(|_| run.stopped.is_none());
        Some(WorkAt {
            page: PageAt { id: page.id.clone(), key, version: page.version },
            title: page.title.clone(),
            stage: stage.into(),
            step: at.map(|(_, _, name, _)| name.to_owned()),
            doing: at.map(|(.., entry)| entry.title.clone()),
            who: who.filter(|_| at.is_some()).cloned(),
        })
    }

    fn goes_on(&self, run: &Run, now: Timestamp) -> bool {
        let steps = self.main_steps(run).into_iter();
        let stages: Vec<_> =
            steps.map(|(_, key, entry)| self.stage(&self.turn(key, entry, now), entry)).collect();
        run_stage(run.stopped.is_some(), &stages) == RunStage::Going
    }

    /// For each work with these steps that goes on: the version of the steps that it began with, and the place of the step
    /// that it is at.
    pub fn standing(&self, steps: &Key, now: Timestamp) -> Vec<(Dependency, usize)> {
        let runs = self.runs.values().filter(|run| run.playbook.key == *steps && self.goes_on(run, now));
        runs.filter_map(|run| Some((run.playbook.clone(), self.step_now(run, now)?.0))).collect()
    }

    /// The own page of this run, where it stands now.
    pub fn page_of_run(&self, run: &Key) -> Option<Key> {
        Some(self.names.link(self.runs.get(run)?.page.as_ref()?).key)
    }

    /// The run whose own page this is.
    pub fn run_with_page(&self, page: &Key) -> Option<&Key> {
        let is_its = |run: &Run| run.page.as_ref().is_some_and(|link| self.names.link(link).key == *page);
        self.runs.iter().find(|(_, run)| is_its(run)).map(|(key, _)| key)
    }

    /// Whether the page of this run was made below this page.
    pub fn is_listed(&self, run: &Run, page: &Key) -> bool {
        run.list.as_ref().is_some_and(|link| self.names.link(link).key == *page)
    }

    pub fn is_list(&self, page: &Key) -> bool {
        self.runs.values().any(|run| self.is_listed(run, page))
    }

    /// Whether this run follows this page, in any version of its steps, or stands in its list.
    pub fn is_run_of(&self, run: &Run, page: &Key) -> bool {
        let steps = self.pages.get(page).and_then(|page| page.id.as_ref()).map(Steps::key);
        steps.is_some_and(|steps| run.playbook.key == steps) || self.is_listed(run, page)
    }

    /// The pages that have steps, by the key of these.
    pub fn with_steps(&self) -> BTreeMap<Key, (PageAt, String)> {
        let page = |(key, page): (&Key, &super::Page)| {
            let id = page.id.clone().filter(|_| !page.trashed)?;
            let steps = Steps::key(&id);
            let at = PageAt { id: Some(id), key: key.clone(), version: page.version };
            self.versions.contains_key(&steps).then(|| (steps, (at, page.title.clone())))
        };
        self.pages.iter().filter_map(page).collect()
    }

    /// The work that waits for this person, the oldest first: at a step of theirs, or at one for nobody in work that they
    /// started. And each task that is told in that way to someone, so that nobody is asked the same as a question too.
    pub fn waits_for(&self, who: &Key, now: Timestamp) -> (Vec<WaitsForMe>, BTreeSet<Key>) {
        let (mut mine, mut told) = (Vec::new(), BTreeSet::new());
        for (key, run) in self.runs.iter().filter(|(_, run)| run.page.is_some() && self.goes_on(run, now)) {
            let Some((_, stage, name, entry)) = self.step_now(run, now) else { continue };
            // What a step gave waits for a yes, and Today asks for that by itself.
            let (Some(task), true) = (run.tasks.get(name), stage != StepStage::Undecided) else { continue };
            let why = match self.turn(task, entry, now) {
                Turn::Person(why) => Some(why),
                _ => None,
            };
            let whose = self.whose(entry).filter(|whose| !is_an_agent(whose));
            let is_mine = match whose {
                Some(whose) => whose == who,
                None if why.is_none() => continue,
                // An agent does not look at Today, so what it started is asked of everyone.
                None if Key::parse(&run.started_by).is_ok_and(|by| is_an_agent(&by)) => continue,
                None => run.started_by == who.as_str(),
            };
            told.insert(task.clone());
            let Some(work) = self.work_at(run, RunIs::Going, now).filter(|_| is_mine) else { continue };
            let before = entry.after.iter().filter_map(|key| Some(self.tasks.get(key)?.changed_at));
            mine.push(WaitsForMe {
                run: key.clone(),
                work,
                is_yes: entry.step.as_ref().is_some_and(|step| step.is_yes),
                why,
                at: before.fold(entry.changed_at, Ord::max),
            });
        }
        mine.sort_by(|one, other| (one.at, &one.run).cmp(&(other.at, &other.run)));
        (mine, told)
    }
}
