//! How far each run is, worked out from its tasks and from what people decided.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Dependency, Drafted, FactId, Key, Run, Stands, State, StepOf, Timestamp};
use factkeep_core::{
    StepRecord, StepStage, Turn, barred, counts_as, is_stuck, passed_on, run_stage, stands_by, step_stage,
};

use super::{Entry, Index};
use crate::shapes::{RunCount, RunIs, RunLine, RunStory, StepCount, StepLine, ToSign, TrialCount};
use crate::steps::way_out;

impl Index {
    fn is_skipped(&self, entry: &Entry) -> bool {
        let step = entry.step.as_ref();
        step.is_some_and(|step| {
            self.runs.get(&step.run).is_some_and(|run| run.skipped.contains_key(&step.name))
        })
    }

    /// What this task gave and a person must approve before the next one starts.
    pub fn waits_for_yes(&self, entry: &Entry) -> Vec<Dependency> {
        if entry.state != State::Done || self.is_skipped(entry) {
            return Vec::new();
        }
        let mut open = entry.needs_a_yes();
        // What nobody could read is not approved.
        open.retain(|one| {
            self.known(&one.key).is_none_or(|(_, known)| passed_on(one.version, &known.said).is_none())
        });
        open
    }

    /// Why a task waits for a yes that nobody is asked for any more.
    pub(super) fn stuck(&self, entry: &Entry) -> Option<String> {
        let mut stuck = self.to_decide(entry);
        stuck.retain(|one| {
            self.known(&one.key).is_some_and(|(_, known)| {
                let newest = known.written.last_key_value();
                newest.is_some_and(|(newest, _)| is_stuck(one.version, *newest, &known.said))
            })
        });
        way_out(&stuck, entry.outputs.is_empty())
    }

    /// How a task counts for those that come after it.
    pub(super) fn counts_as(&self, key: &Key) -> Option<&State> {
        let entry = self.tasks.get(key)?;
        Some(counts_as(&entry.state, self.is_skipped(entry), !self.waits_for_yes(entry).is_empty()))
    }

    /// What a person must approve before this task starts, or before the one after it does.
    pub(super) fn to_decide(&self, entry: &Entry) -> Vec<Dependency> {
        match entry.state {
            State::Done => self.waits_for_yes(entry),
            State::Dropped(_) => Vec::new(),
            _ => {
                let before = entry.after.iter().filter_map(|key| self.tasks.get(key));
                let all: BTreeSet<Dependency> = before.flat_map(|entry| self.waits_for_yes(entry)).collect();
                all.into_iter().collect()
            }
        }
    }

    /// Who must not do this task, each with the step that they worked on in the same run. A question to a tool is asked
    /// by no agent, and nobody judges with it.
    pub(super) fn barred(&self, entry: &Entry) -> BTreeMap<String, String> {
        let over = matches!(entry.state, State::Done | State::Dropped(_));
        let Some(step) = entry.step.as_ref().filter(|step| !step.not_by.is_empty() && !over) else {
            return BTreeMap::new();
        };
        if entry.question.is_some() {
            return BTreeMap::new();
        }
        let tasks = self.steps_of(&step.run).filter(|(_, entry)| entry.question.is_none());
        barred(
            &step.not_by,
            tasks.filter_map(|(_, entry)| Some((entry.step.as_ref()?, entry.held_by.as_slice()))),
        )
    }

    /// Every task of a run, the oldest first.
    fn steps_of(&self, run: &Key) -> impl Iterator<Item = (&Key, &Entry)> {
        let tasks = self.steps.get(run).into_iter().flatten();
        tasks.filter_map(|(.., key)| Some((key, self.tasks.get(key)?)))
    }

    /// The tasks of some steps of a run, or of all if none is named.
    pub fn tasks_of(&self, run: &Key, steps: Option<&[String]>) -> Vec<Key> {
        let named = |entry: &Entry| {
            let step = entry.step.as_ref().map(|step| &step.name);
            steps.is_none_or(|steps| step.is_some_and(|step| steps.contains(step)))
        };
        self.steps_of(run).filter(|(_, entry)| named(entry)).map(|(key, _)| key.clone()).collect()
    }

    /// The artifacts on which a person's yes decides whether some step is ready.
    pub fn judged(&self) -> Vec<Key> {
        let needs = |key: &Key| {
            let entry = self.tasks.get(key).filter(|entry| entry.state == State::Done);
            entry.is_some_and(|entry| !entry.needs_a_yes().is_empty())
        };
        self.promised
            .iter()
            .filter(|(_, steps)| steps.iter().any(needs))
            .map(|(artifact, _)| artifact.clone())
            .collect()
    }

    /// How the results of an agent did that it gave since its trial began. A result is all that one task gave.
    pub fn trial(&self, agent: &Key, since: Timestamp, results: u32) -> TrialCount {
        let mut count = TrialCount { results, ..TrialCount::default() };
        let worked = self.worked.get(agent.as_str()).into_iter().flatten();
        let tasks: BTreeSet<&Key> = worked.map(|(_, task, _)| task).collect();
        for entry in tasks.into_iter().filter_map(|key| self.tasks.get(key)) {
            let is_theirs = entry.held_by.last().is_some_and(|last| last.by == agent.as_str());
            if !is_theirs || entry.changed_at < since {
                continue;
            }
            let is_read = entry.state == State::Done && !entry.needs_a_yes().is_empty();
            if is_read && self.waits_for_yes(entry).is_empty() {
                count.good += 1;
            } else if entry.noes > 0 {
                count.sent_back += 1;
            }
        }
        count.decide = count.good >= results;
        count
    }

    /// The tasks that come right after this one.
    pub fn next_of(&self, key: &Key) -> Vec<Key> {
        let below = self.below.get(key).into_iter().flatten().map(|(.., next)| next);
        let next = |next: &&Key| self.tasks.get(*next).is_some_and(|entry| entry.after.contains(key));
        below.filter(next).cloned().collect()
    }

    /// The tasks that a no to this version can concern: those that stand by it, and those that someone works on, because
    /// they can end with it at any moment.
    pub fn concerned(&self, about: &Dependency) -> Vec<Key> {
        let concerned = |key: &&Key| {
            let Some(entry) = self.tasks.get(*key) else { return false };
            let stands = |step| stands_by(step, &entry.outputs).contains(about);
            matches!(entry.state, State::Claimed(_))
                || entry.needs_a_yes().contains(about)
                || entry.step.as_ref().is_some_and(stands)
        };
        self.promised.get(&about.key).into_iter().flatten().filter(concerned).cloned().collect()
    }

    /// Every task of the runs that these tasks belong to.
    pub fn same_runs(&self, tasks: &[Key]) -> Vec<Key> {
        let run = |key| Some(&self.tasks.get(key)?.step.as_ref()?.run);
        let runs: BTreeSet<&Key> = tasks.iter().filter_map(run).collect();
        runs.into_iter().flat_map(|run| self.tasks_of(run, None)).collect()
    }

    /// What lies where playbooks are, in this scope or anywhere.
    pub fn all_playbooks(&self, scope: Option<&Key>) -> Vec<Key> {
        let is_in = |key: &&Key| scope.is_none_or(|scope| key.is_within(scope));
        self.playbooks.iter().filter(is_in).cloned().collect()
    }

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

    /// What the next yes of this work is about, if that is what comes next.
    fn to_sign(&self, run: &Run, now: Timestamp) -> Vec<ToSign> {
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
        let mut all: BTreeMap<&Key, ToSign> = BTreeMap::new();
        let mut order = Vec::new();
        for (_, _, entry) in steps[first..next].iter().filter(|(name, ..)| !run.skipped.contains_key(*name)) {
            for output in &entry.outputs {
                let Some(page) = self.pages.get(&output.key).filter(|page| !page.trashed) else { continue };
                let draft = entry.drafts.iter().find(|draft| draft.key == output.key);
                let step = entry.step.as_ref();
                let (place, why) =
                    draft.zip(step).map_or((None, None), |(draft, step)| self.goes_to(step, draft));
                let sign = ToSign {
                    what: Dependency::new(output.key.clone(), page.version),
                    title: page.title.clone(),
                    is_draft: draft.is_some(),
                    place,
                    chosen_by: draft.and_then(|draft| Some(draft.chosen.as_ref()?.by.clone())),
                    why,
                };
                if all.insert(&output.key, sign).is_none() {
                    order.push(&output.key);
                }
            }
        }
        order.into_iter().filter_map(|key| all.remove(key)).collect()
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

    /// Every run, the newest first.
    pub fn runs(&self) -> impl Iterator<Item = (&Key, &Run)> {
        self.runs.iter().rev()
    }

    /// The artifacts that the steps of these runs stand by.
    pub fn artifacts_of(&self, runs: &[Key]) -> Vec<Key> {
        let steps =
            runs.iter().flat_map(|run| self.steps_of(run)).filter_map(|(_, entry)| entry.step.as_ref());
        let all: BTreeSet<&Key> = steps.flat_map(|step| &step.gives).collect();
        all.into_iter().cloned().collect()
    }

    /// The task of each step of a run, in the order of the playbook.
    fn main_steps<'a>(&'a self, run: &'a Run) -> Vec<(&'a str, &'a Key, &'a Entry)> {
        let steps = run.tasks.iter().filter_map(|(name, key)| {
            let (key, entry) = self.tasks.get_key_value(key)?;
            Some((name.as_str(), key, entry))
        });
        let mut steps: Vec<_> = steps.collect();
        steps.sort_by_key(|(.., entry)| entry.number);
        steps
    }

    fn stage(&self, turn: &Turn, entry: &Entry) -> StepStage {
        step_stage(turn, &entry.state, self.is_skipped(entry), !self.waits_for_yes(entry).is_empty())
    }

    /// How often a step was refused and how long it waited, over all that it ever ended with.
    fn record(&self, entry: &Entry) -> StepRecord {
        let mut record = StepRecord::default();
        let Some(step) = &entry.step else { return record };
        for one in stands_by(step, &entry.outputs).iter().chain(&step.earlier) {
            if let Some((_, known)) = self.known(&one.key) {
                record.count(one.version, step.needs_yes, &known.said, &known.written, &known.decided);
            }
        }
        record
    }

    /// A run at a glance.
    pub fn run_line(&self, key: &Key, now: Timestamp) -> Option<RunLine> {
        let run = self.runs.get(key)?;
        let steps = self.main_steps(run);
        let stages: Vec<_> =
            steps.iter().map(|(_, key, entry)| self.stage(&self.turn(key, entry, now), entry)).collect();
        let stage = RunIs::from(run_stage(run.stopped.is_some(), &stages));
        let decide: BTreeSet<Dependency> = match stage {
            RunIs::Stopped => BTreeSet::new(),
            _ => steps.iter().flat_map(|(.., entry)| self.waits_for_yes(entry)).collect(),
        };
        Some(RunLine {
            run: key.clone(),
            playbook: run.playbook.clone(),
            scope: run.scope.clone(),
            stage,
            started_by: run.started_by.clone(),
            started_at: run.started_at,
            decide: decide.into_iter().collect(),
        })
    }

    /// A run with each of its steps.
    pub fn run_story(&self, key: &Key, now: Timestamp) -> Option<RunStory> {
        let (line, run) = (self.run_line(key, now)?, self.runs.get(key)?);
        let step = |(name, key, entry): (&str, &Key, &Entry)| {
            let turn = self.turn(key, entry, now);
            let stage = self.stage(&turn, entry).into();
            let skipped = run.skipped.get(name).cloned();
            let (mut why, mut blocked_by) = (None, Vec::new());
            match (turn, &entry.state) {
                _ if skipped.is_some() => {}
                (Turn::Person(reason), _) => why = Some(reason),
                (_, State::Dropped(reason)) => why = Some(reason.clone()),
                (Turn::Blocked(first), _) => blocked_by = first,
                _ => {}
            }
            let names: BTreeSet<&String> = entry.held_by.iter().map(|holder| &holder.by).collect();
            let promised = entry.step.as_ref();
            let is_promised = |one: &&Dependency| promised.is_some_and(|step| step.gives.contains(&one.key));
            StepLine {
                name: name.to_owned(),
                title: entry.title.clone(),
                task: key.clone(),
                stage,
                agent: entry.agent.clone(),
                by: names.into_iter().cloned().collect(),
                gave: entry.outputs.iter().filter(is_promised).cloned().collect(),
                stays: promised.map(|step| step.stays.clone()).unwrap_or_default(),
                blocked_by,
                decide: if run.stopped.is_some() { Vec::new() } else { self.waits_for_yes(entry) },
                not_for: self.barred(entry).into_keys().collect(),
                why,
                skipped,
                noes: self.record(entry).noes,
            }
        };
        Some(RunStory {
            line,
            works_on: run.works_on.clone(),
            why: run.why.clone(),
            steps: self.main_steps(run).into_iter().map(step).collect(),
            sign: self.to_sign(run, now),
            stopped: run.stopped.clone(),
        })
    }

    /// The runs of a playbook, in any version.
    pub fn runs_of(&self, playbook: &Key) -> Vec<Key> {
        self.runs().filter(|(_, run)| run.playbook.key == *playbook).map(|(key, _)| key.clone()).collect()
    }

    /// What became of the runs of a playbook, and of each step in them.
    pub fn counted(&self, runs: &[Key], now: Timestamp) -> (RunCount, BTreeMap<String, StepCount>) {
        let (mut count, mut steps) = (RunCount::default(), BTreeMap::<String, StepCount>::new());
        for key in runs {
            let (Some(line), Some(run)) = (self.run_line(key, now), self.runs.get(key)) else { continue };
            *match line.stage {
                RunIs::Going => &mut count.going,
                RunIs::Kept => &mut count.kept,
                RunIs::Skipped => &mut count.skipped,
                RunIs::Stopped => &mut count.stopped,
            } += 1;
            for (name, _, entry) in self.main_steps(run) {
                let StepRecord { noes, decided, waited } = self.record(entry);
                let step = steps.entry(name.to_owned()).or_default();
                step.noes += noes;
                step.decided += decided;
                step.waited += waited;
            }
        }
        (count, steps)
    }
}
