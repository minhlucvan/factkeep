//! Jobs and their plans, as far as lists and claims need them.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Dependency, Key, State, Timestamp, Version};
use factkeep_core::{MOST_DEPTH, Turn};

use super::following::below_people;
use super::{BriefPart, Entry, Index};
use crate::planning::PLAN_WAITS;
use crate::shapes::{Line, NeedsYes, PartOfJob, Wants};

/// After so long, Today says that nobody took a task.
const TOO_LONG: i64 = 60 * 60 * 1_000;

impl Entry {
    /// Whether its plan waits for a yes.
    pub fn plan_waits(&self) -> bool {
        let has_plan = self.job.as_ref().is_some_and(|plan| plan.page.is_some());
        has_plan && matches!(&self.state, State::Waiting(why) if why == PLAN_WAITS)
    }

    /// Whether it begins once the work before it is there. Drafts are read before anyone says yes to them.
    pub(super) fn waits_for_work_only(&self) -> bool {
        self.brief == Some(BriefPart::Reads) || self.job.is_some() || self.planned.is_some()
    }

    /// Where whoever holds it may write, if a plan says so.
    pub(super) fn may_write(&self) -> Option<Vec<Key>> {
        if let Some(planned) = &self.planned {
            return Some(planned.places.clone());
        }
        let plan = self.job.as_ref().filter(|plan| plan.first || plan.page.is_some())?;
        let own = self.by_hand.as_ref().and_then(|hand| hand.own_page.clone());
        Some(own.into_iter().filter(|_| plan.approved.is_some()).collect())
    }
}

impl Index {
    /// Whether this page holds the plan of a job.
    pub fn is_plan(&self, page: &Key) -> bool {
        self.plans.contains_key(page)
    }

    /// The job of which this is the page or the plan, also if it is over.
    pub fn job_with_page(&self, page: &Key) -> Option<(&Key, PartOfJob)> {
        let own =
            || self.opened.get(page).filter(|task| self.entry(task).is_some_and(|one| one.job.is_some()));
        let plan = self.plans.get(page).map(|job| (job, PartOfJob::Plan));
        plan.or_else(|| own().map(|job| (job, PartOfJob::Task)))
    }

    /// The job whose plan this page holds, while it is not over.
    pub fn job_of_plan(&self, page: &Key) -> Option<&Key> {
        let job = self.plans.get(page)?;
        let is_over = matches!(self.entry(job)?.state, State::Done | State::Dropped(_));
        (!is_over).then_some(job)
    }

    /// Whether it is known that these two versions of a plan have the same words.
    fn says_the_same(&self, plan: &Key, yes: Version, now: Version) -> bool {
        self.same_plan.get(plan).is_some_and(|(of, by, same)| (*of, *by) == (yes, now) && *same)
    }

    /// The plans with a version after the yes, if nobody has compared the two yet. With both versions.
    pub fn plans_to_compare(&self) -> Vec<(Key, Version, Version)> {
        let newer = self.plans.keys().filter_map(|plan| {
            let yes = self.entry(self.job_of_plan(plan)?)?.job.as_ref()?.approved.as_ref()?.page.version;
            let now = self.pages.get(plan)?.version;
            let is_known = self.same_plan.get(plan).is_some_and(|(of, by, _)| (*of, *by) == (yes, now));
            (now > yes && !is_known).then(|| (plan.clone(), yes, now))
        });
        newer.collect()
    }

    pub fn compared_plan(&mut self, plan: Key, yes: Version, now: Version, same: bool) {
        self.same_plan.insert(plan, (yes, now, same));
    }

    /// Whether the plan that waits for a yes is in the trash.
    pub(super) fn plan_is_away(&self, entry: &Entry) -> bool {
        let plan = entry.job.as_ref().and_then(|plan| plan.page.as_ref());
        entry.plan_waits() && plan.is_some_and(|page| self.is_trashed(page))
    }

    /// The plans that wait for a yes, each once.
    pub(super) fn plans_that_wait(&self) -> impl Iterator<Item = NeedsYes> {
        self.plans.values().filter_map(|job| self.plan_that_waits(job))
    }

    /// The plan of this job, if it waits for a yes: the agent handed it in, or someone changed it since the last yes.
    pub(super) fn plan_that_waits(&self, job: &Key) -> Option<NeedsYes> {
        let entry = self.entry(job)?;
        let plan = entry.job.as_ref()?;
        let key = plan.page.as_ref()?;
        // Whether it may go is asked first. A no writes the same words again, and they need no other yes.
        let page = self.pages.get(key).filter(|page| !page.trashed && page.asks.is_none())?;
        // Without tasks that come first, the agent works on another version now.
        let goes_on = matches!(entry.state, State::Open | State::Claimed(_)) && !entry.after.is_empty();
        let is_newer = plan.approved.as_ref().is_some_and(|yes| {
            page.version > yes.page.version && !self.says_the_same(key, yes.page.version, page.version)
        });
        (entry.plan_waits() || (goes_on && is_newer)).then(|| NeedsYes {
            kind: Wants::Plan,
            what: Dependency::new(key.clone(), page.version),
            title: page.title.clone(),
            by: page.by.clone(),
            at: page.at,
            task: Some(job.clone()),
            place: None,
            folder: None,
            trashed: false,
            asks: None,
            why: None,
            checks: Vec::new(),
            steps: None,
            questions: None,
        })
    }

    /// The jobs and the tasks from plans that an agent could have taken for an hour. Each line says so. They can still be
    /// taken.
    pub fn nobody_took(&self, now: Timestamp) -> Vec<Line> {
        let waits = self.live().filter(|(key, entry)| {
            let is_told = entry.job.is_some()
                || entry.planned.is_some()
                || (entry.brief.is_some() && entry.agent.is_none());
            let before = entry.after.iter().filter_map(|key| Some(self.entry(key)?.changed_at));
            let since = before.fold(entry.changed_at, Ord::max);
            is_told
                && !entry.agent.as_ref().is_some_and(below_people)
                && !entry.by_hand.as_ref().is_some_and(|hand| hand.begun.is_some())
                && now.as_millis() - since.as_millis() >= TOO_LONG
                && self.turn(key, entry, now) == Turn::Ready
        });
        let told = waits.filter_map(|(key, entry)| {
            let mut line = self.line(key, now)?.line;
            let why = match &entry.agent {
                Some(agent) => format!(
                    "Nobody took it for an hour: it is for {}",
                    agent.as_str().rsplit('/').next().unwrap_or_default()
                ),
                None => "Nobody took it for an hour".into(),
            };
            line.state = State::Waiting(why);
            line.nobody_took = true;
            Some(line)
        });
        told.collect()
    }

    /// The job that a task from a plan belongs to.
    pub fn job_of<'a>(&'a self, task: &'a Key) -> Option<&'a Key> {
        let mut at = task;
        // Each parent is older than its child, but a store can be changed by hand.
        for _ in 0..=MOST_DEPTH + 1 {
            let entry = self.entry(at)?;
            if entry.job.is_some() {
                return Some(at);
            }
            entry.planned.as_ref()?;
            at = entry.parent.as_ref()?;
        }
        None
    }

    /// Every task that the work on this one asked for, and the work on those.
    pub fn split_from(&self, task: &Key) -> BTreeSet<Key> {
        let (mut all, mut next) = (BTreeSet::new(), vec![task.clone()]);
        while let Some(above) = next.pop() {
            for (.., key) in self.below.get(&above).into_iter().flatten() {
                let is_part = self.entry(key).is_some_and(|entry| entry.parent.as_ref() == Some(&above));
                if is_part && key != task && all.insert(key.clone()) {
                    next.push(key.clone());
                }
            }
        }
        all
    }

    /// The tasks whose doers must not do this one, each with the title of its step.
    pub fn not_with(&self, entry: &Entry) -> BTreeMap<Key, String> {
        let mut all = BTreeMap::new();
        let Some(planned) = entry.planned.as_ref().filter(|planned| !planned.not_by.is_empty()) else {
            return all;
        };
        let job = entry.parent.as_ref().and_then(|parent| self.job_of(parent));
        let yes = job.and_then(|job| self.entry(job)?.job.as_ref()?.approved.as_ref());
        for step in yes.iter().flat_map(|yes| planned.not_by.iter().filter_map(|name| yes.tasks.get(name))) {
            let Some(title) = self.entry(step).map(|entry| entry.title.clone()) else { continue };
            all.extend(self.split_from(step).into_iter().map(|part| (part, title.clone())));
            all.insert(step.clone(), title);
        }
        all
    }

    /// Who must not do this task, each with the step that they worked on.
    pub(super) fn barred_by_plan(&self, entry: &Entry) -> BTreeMap<String, String> {
        let mut barred = BTreeMap::new();
        for (task, title) in self.not_with(entry) {
            for holder in self.entry(&task).into_iter().flat_map(|entry| &entry.held_by) {
                barred.insert(holder.by.clone(), title.clone());
            }
        }
        barred
    }
}
