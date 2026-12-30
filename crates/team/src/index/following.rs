//! Work that follows a page, as the index knows it: whose turn it is, what a yes is about, and where a result goes.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    CommitId, Dependency, Drafted, FactId, Key, MAX_KEY, Mandate, PageStep, Run, Stands, State, StepOf,
    Steps, Timestamp,
};
use factkeep_core::{
    RunStage, Signs, StepStage, Turn, first_sentence, gave_up, has_power, is_left_out, nobody_signs,
    signed_at, step_is_over, work_stage,
};

use super::{Entry, Index, below};
use crate::members::{ONLY_READS, is_an_agent};
use crate::shapes::{OfWork, PageAt, ResultOfWork, RunIs, SeenBy, ToSign, WaitsForMe, WorkAt};

/// So much of a text is looked at for its first sentence. The index reads every page, and a page can be very long.
const BEGINNING: usize = 2_000;

/// The first sentence near the beginning of a text.
pub(super) fn about(text: &str) -> Option<String> {
    // Its properties do not count. Whether these lines are some, `first_sentence` says itself.
    let front = text.starts_with("---").then(|| text.find("\n---")).flatten().unwrap_or_default();
    let end = text[front..].char_indices().nth(BEGINNING).map_or(text.len(), |(at, _)| front + at);
    first_sentence(&text[..end])
}

/// Who signs what a step of work that follows a page made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Signer {
    /// No yes comes after it.
    Nobody,
    /// The person whose step this is. It is not over yet.
    Later(Key),
    /// The yes was given already, or the work was stopped before it.
    Past,
}

/// Work in which something was written since a person looked.
pub(crate) struct Touched {
    pub run: Key,
    /// Its page, and what that is wherever it stands.
    pub page: Dependency,
    pub id: FactId,
    /// The page that it follows. The words of the steps come from there.
    pub follows: FactId,
    pub title: String,
    /// The name, the task and the few words of each step, in their order.
    pub steps: Vec<(String, Key, String)>,
    /// Up to where that person has seen it.
    pub seen: CommitId,
}

fn last_part(address: &str) -> &str {
    address.rsplit('/').next().unwrap_or_default()
}

pub(super) fn below_people(key: &Key) -> bool {
    key.as_str().starts_with("people/")
}

/// Who worked on it, each once, in the order in which they first began.
pub(super) fn who_tried(entry: &Entry) -> Vec<&String> {
    let mut all: Vec<&String> = Vec::new();
    for holder in &entry.held_by {
        if !all.contains(&&holder.by) {
            all.push(&holder.by);
        }
    }
    all
}

/// Whether agents would work by a new page below this one.
fn gives_power_below(page: &Key) -> bool {
    has_power(&below(page.as_str(), "work"))
}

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
        is_out.then(|| {
            format!(
                "{} has left the team, so a person must say who does this step",
                last_part(agent.as_str())
            )
        })
    }

    /// Why the agent of this task may never take it as things stand, and what a person can do. Until then it is nobody's
    /// turn, or whoever starts agents would start this one again and again for nothing.
    pub fn no_one_takes(&self, step: Option<&StepOf>, agent: Option<&Key>, is_under: bool) -> Option<String> {
        if let Some(why) = step.and_then(|step| self.for_nobody(step, agent)) {
            return Some(why);
        }
        let agent = agent?;
        let is_out = self.member(agent).is_some_and(|(_, member)| member.stands == Stands::Out);
        // A question under a page is all that such an agent takes.
        if !is_out && (is_under || !self.only_sees(agent)) {
            return None;
        }
        let name = last_part(agent.as_str());
        let is_step =
            |step: &&StepOf| !step.part && self.runs.get(&step.run).is_some_and(|run| run.page.is_some());
        let (what, way) = if is_out {
            ("has left the team", "take it back into the team")
        } else {
            (ONLY_READS, "give it a place that writes")
        };
        Some(if step.filter(is_step).is_some() {
            format!("{name} {what}, so a person must say who does this step")
        } else {
            format!("{name} {what}, so it cannot do this: drop it and ask another agent, or {way}")
        })
    }

    /// Why a task waits for a person, as people say it. What an agent wrote itself stays as it is.
    pub fn for_people(&self, entry: &Entry, why: String) -> String {
        if matches!(entry.state, State::Waiting(_)) {
            return why;
        }
        let mut why = why;
        if let Some(rest) = why.strip_prefix(&gave_up(entry.tries)) {
            let who = match who_tried(entry).as_slice() {
                [only] => format!("{} tried it {} times", last_part(only), entry.tries),
                _ => format!("it was tried {} times", entry.tries),
            };
            why = format!("{who}, and nothing came{rest}");
        }
        let follows_a_page = |step: &StepOf| self.runs.get(&step.run).is_some_and(|run| run.page.is_some());
        if entry.step.as_deref().is_some_and(follows_a_page) { self.without_addresses(&why) } else { why }
    }

    /// The same sentence with what people call each page, task and agent in it, where its address stood as code.
    fn without_addresses(&self, said: &str) -> String {
        let parts = said.split('`').enumerate();
        let in_words = |(at, part): (usize, &str)| {
            if at % 2 == 0 { part.to_owned() } else { self.called(part) }
        };
        parts.map(in_words).collect()
    }

    /// What people call the page, the task or the agent at this address.
    fn called(&self, address: &str) -> String {
        let plain = address.split_once('@').map_or(address, |(key, _)| key);
        let Ok(key) = Key::parse(plain) else { return format!("“{address}”") };
        if is_an_agent(&key) || below_people(&key) {
            return last_part(plain).to_owned();
        }
        let title = self.entry(&key).map(|entry| &entry.title);
        let title = title.or_else(|| self.pages.get(&key).map(|page| &page.title));
        format!("“{}”", title.map_or(last_part(plain), String::as_str).replace('`', ""))
    }

    /// Whether this step ends only by the hand of the person whom it names. A claim would let the login of a computer do it,
    /// which has the name of that person.
    pub fn is_by_hand(&self, step: &StepOf, agent: Option<&Key>) -> bool {
        let follows_a_page = || self.runs.get(&step.run).is_some_and(|run| run.page.is_some());
        !step.part && agent.is_some_and(|agent| !is_an_agent(agent)) && follows_a_page()
    }

    fn stand(&self, run: &Run, steps: &[(&str, &Key, &Entry)]) -> Vec<Signs> {
        let one = |(name, _, entry): &(&str, &Key, &Entry)| Signs {
            is_yes: entry.step.as_ref().is_some_and(|step| step.is_yes),
            is_left_out: is_left_out(&entry.state, run.skipped.contains_key(*name)),
        };
        steps.iter().map(one).collect()
    }

    /// Who signs what this task makes. What a step split off belongs to the yes of that step. `None` means that it is no
    /// task of work that follows a page.
    pub fn signer(&self, task: &Key) -> Option<Signer> {
        let step = self.entry(task)?.step.as_ref()?;
        let run = self.runs.get(&step.run).filter(|run| run.page.is_some())?;
        if run.stopped.is_some() {
            return Some(Signer::Past);
        }
        let steps = self.main_steps(run);
        let at = steps.iter().position(|(name, ..)| *name == step.name)?;
        Some(match signed_at(&self.stand(run, &steps), at).map(|yes| steps[yes]) {
            None => Signer::Nobody,
            Some((.., yes)) if yes.state == State::Done => Signer::Past,
            Some((_, yes, _)) => Signer::Later(yes.clone()),
        })
    }

    /// What to say of these steps if nobody signs what some of them make, before a person says yes to them.
    pub fn nobody_signs(&self, steps: &[PageStep]) -> Option<String> {
        let stand: Vec<Signs> =
            steps.iter().map(|step| Signs { is_yes: step.is_yes, is_left_out: false }).collect();
        let stays = steps.iter().enumerate().filter_map(|(at, step)| {
            let to = self.page_with(step.to.as_ref()?)?;
            (signed_at(&stand, at).is_none() && gives_power_below(&to)).then(|| {
                format!(
                    "What step {} makes stays with the work until a person puts it somewhere: nobody signs after it, and \
                     agents work by what stands below {}.",
                    at + 1,
                    self.called(to.as_str())
                )
            })
        });
        let all: Vec<String> = nobody_signs(steps).map(str::to_owned).into_iter().chain(stays).collect();
        (!all.is_empty()).then(|| all.join(" "))
    }

    /// Where a draft of this step goes: where a person said, or else below the page that the approved words name. If it
    /// cannot go there, this says why.
    pub fn goes_to(&self, step: &StepOf, draft: &Drafted, signer: &Signer) -> (Option<Key>, Option<String>) {
        if let Some(chosen) = &draft.chosen {
            return (chosen.place.clone(), None);
        }
        let Some(to) = &step.to else { return (None, None) };
        let stays = |why: &str| (None, Some(format!("{why}, so this stays with the work")));
        let Some(page) = self.page_with(to) else {
            return stays("the page where it should go is in the trash or gone");
        };
        if *signer == Signer::Nobody && gives_power_below(&page) {
            return stays(&format!(
                "nobody signs this, and agents work by what stands below {}",
                self.called(page.as_str())
            ));
        }
        let name = draft.place.as_str().rsplit('/').next().unwrap_or_default();
        match Key::parse(&format!("{page}/{name}")) {
            Ok(place) if place.as_str().len() <= MAX_KEY => (Some(place), None),
            _ => stays("its address there would be too long"),
        }
    }

    /// The pages that a step made, and where each goes. One that nobody signs any more goes nowhere by itself.
    pub(super) fn made(&self, task: &Key, entry: &Entry) -> Vec<ToSign> {
        self.shown(task, entry, &entry.outputs)
    }

    /// What went along with sending this work back, and is a result all the same, because one of these rests on it. Each with
    /// the task that made it.
    pub(super) fn brought<'a>(
        &'a self,
        run: &Key,
        results: impl Iterator<Item = &'a Dependency>,
    ) -> Vec<(&'a Key, &'a Entry, Dependency)> {
        let one = |draft: &Key| {
            let (task, entry) = self.tasks.get_key_value(&Drafted::task(draft)?)?;
            let is_one = entry.step.as_ref().is_some_and(|step| step.run == *run)
                && entry.drafts.iter().any(|one| one.key == *draft && one.went_back);
            is_one.then_some((task, &**entry, Dependency::new(draft.clone(), self.newest(draft)?)))
        };
        let mut found = BTreeMap::new();
        let mut left: Vec<&Key> = results.map(|one| &one.key).collect();
        while let Some(key) = left.pop() {
            for draft in self.rests_on_drafts.get(key).into_iter().flatten() {
                if let Some(one) = one(draft).filter(|_| !found.contains_key(draft)) {
                    found.insert(draft, one);
                    left.push(draft);
                }
            }
        }
        found.into_values().collect()
    }

    /// Whether something that this work gave rests on a draft that went along with sending it back.
    pub fn is_brought(&self, run: &Key, draft: &Key) -> bool {
        let results = self.steps_of(run).flat_map(|(_, entry)| &entry.outputs);
        self.brought(run, results).iter().any(|(.., one)| one.key == *draft)
    }

    pub(super) fn shown(&self, task: &Key, entry: &Entry, outputs: &[Dependency]) -> Vec<ToSign> {
        let signer = self.signer(task).unwrap_or(Signer::Past);
        let made = |output: &Dependency| {
            let page = self.pages.get(&output.key).filter(|page| !page.trashed)?;
            let draft = entry.drafts.iter().find(|draft| draft.key == output.key);
            // It waits where its agent put it, for whoever sees there what it means.
            let own = Mandate::is_place(&output.key)
                .then(|| "a mandate needs a yes of its own, at the place where it stands".to_owned());
            let (place, why) = draft
                .zip(entry.step.as_ref())
                .map_or((None, None), |(draft, step)| self.goes_to(step, draft, &signer));
            Some(ToSign {
                what: Dependency::new(output.key.clone(), page.version),
                title: page.title.clone(),
                is_draft: draft.is_some(),
                place: place.filter(|_| matches!(signer, Signer::Later(_))),
                chosen_by: draft.and_then(|draft| Some(draft.chosen.as_ref()?.by.clone())),
                why: why.or(own),
            })
        };
        outputs.iter().filter_map(made).collect()
    }

    /// The tasks that a step split off.
    pub(super) fn parts_of<'a>(&'a self, step: &'a StepOf) -> impl Iterator<Item = (&'a Key, &'a Entry)> {
        let is_its = |(_, part): &(&Key, &Entry)| {
            part.step.as_ref().is_some_and(|part| part.part && part.name == step.name)
        };
        self.steps_of(&step.run).filter(is_its)
    }

    /// What the next yes of this work is about, if that is what comes next.
    pub(super) fn to_sign(&self, key: &Key, run: &Run, now: Timestamp) -> Vec<ToSign> {
        let steps = self.main_steps(run);
        let stand = self.stand(run, &steps);
        let is_over = |(name, _, entry): &(&str, &Key, &Entry)| {
            step_is_over(&entry.state, run.skipped.contains_key(*name))
        };
        let Some(next) = steps.iter().position(|step| !is_over(step)) else {
            return Vec::new();
        };
        let (_, task, entry) = steps[next];
        let waits = matches!(self.turn(task, entry, now), Turn::Blocked(_))
            || steps[..next].iter().any(|(.., entry)| !self.waits_for_yes(entry).is_empty());
        if run.page.is_none() || run.stopped.is_some() || !stand[next].is_yes || waits {
            return Vec::new();
        }
        let its = steps.iter().enumerate().filter(|(at, _)| signed_at(&stand, *at) == Some(next));
        let makers = its.flat_map(|(_, (_, task, entry))| {
            let parts = entry.step.iter().flat_map(|step| self.parts_of(step));
            std::iter::once((*task, *entry)).chain(parts.filter(|(_, part)| part.state == State::Done))
        });
        let makers: Vec<(&Key, &Entry)> = makers.collect();
        let made = makers.iter().flat_map(|(task, entry)| self.made(task, entry));
        let brought = self.brought(key, makers.iter().flat_map(|(_, entry)| &entry.outputs)).into_iter();
        let made = made.chain(brought.flat_map(|(task, entry, one)| self.shown(task, entry, &[one])));
        let (mut all, mut order) = (BTreeMap::new(), Vec::new());
        for one in made.filter(|one| !Mandate::is_place(&one.what.key)) {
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
        steps.find(|(_, stage, name, entry)| {
            // A step that is done still waits if a person has to approve what it gave.
            *stage == StepStage::Undecided || !step_is_over(&entry.state, run.skipped.contains_key(*name))
        })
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
            about: page.about.clone(),
            stage: stage.into(),
            step: at.map(|(_, _, name, _)| name.to_owned()),
            doing: at.map(|(.., entry)| entry.title.clone()),
            who: who.filter(|_| at.is_some()).cloned(),
            trashed: page.trashed,
        })
    }

    /// The results that stand only with their work, that of the newest work first, each with the page that the work follows.
    /// Not those of work whose page is in the trash.
    pub fn results_of_work(&self) -> Vec<(ResultOfWork, FactId)> {
        let of_a_run = |(key, run): (&Key, &Run)| {
            let own = self.names.link(run.page.as_ref()?).key;
            let page = self.pages.get(&own).filter(|page| !page.trashed)?;
            let follows = Steps::page(&run.playbook.key)?;
            let at = PageAt { id: page.id.clone(), key: own, version: page.version };
            let work = OfWork { page: at, title: page.title.clone() };
            let drafts = self.steps_of(key).flat_map(|(_, entry)| {
                entry.drafts.iter().filter(|draft| entry.outputs.iter().any(|gave| gave.key == draft.key))
            });
            let result = |key: &Key| {
                let title = self.pages.get(key).filter(|page| !page.trashed)?.title.clone();
                Some((ResultOfWork { key: key.clone(), title, work: work.clone() }, follows.clone()))
            };
            // A draft that a step was given to do again can stand with two tasks.
            let once: BTreeSet<&Key> = drafts.map(|draft| &draft.key).collect();
            Some(once.into_iter().filter_map(result).collect::<Vec<_>>())
        };
        self.runs().filter_map(of_a_run).flatten().collect()
    }

    fn goes_on(&self, run: &Run, now: Timestamp) -> bool {
        self.run_stage(run, now) == RunStage::Going
    }

    /// For each work with these steps that goes on: the version of the steps that it began with, and the place of the step
    /// that it is at.
    pub fn standing(&self, steps: &Key, now: Timestamp) -> Vec<(Dependency, usize)> {
        let runs = self.runs.values().filter(|run| run.playbook.key == *steps && self.goes_on(run, now));
        runs.filter_map(|run| Some((run.playbook.clone(), self.step_now(run, now)?.0))).collect()
    }

    /// The work that follows a page in which something was written since this person looked, the newest first. Not that
    /// whose page is in the trash.
    pub fn touched(&self, seen: &SeenBy) -> Vec<Touched> {
        let one = |(run, last): (&Key, &CommitId)| {
            let run_now = self.runs.get(run)?;
            let key = self.names.link(run_now.page.as_ref()?).key;
            let page = self.pages.get(&key).filter(|page| !page.trashed)?;
            let (id, follows) = (page.id.clone()?, Steps::page(&run_now.playbook.key)?);
            let upto = seen.of(&key, Some(&id), self.upto);
            (*last > upto).then(|| {
                let steps = self.main_steps(run_now).into_iter();
                let steps =
                    steps.map(|(name, task, entry)| (name.to_owned(), task.clone(), entry.title.clone()));
                let (page, title) = (Dependency::new(key, page.version), page.title.clone());
                (
                    *last,
                    Touched {
                        run: run.clone(),
                        page,
                        id,
                        follows,
                        title,
                        steps: steps.collect(),
                        seen: upto,
                    },
                )
            })
        };
        let mut all: Vec<_> = self.last_in_run.iter().filter_map(one).collect();
        all.sort_by(|(one, a), (other, b)| (other, &a.run).cmp(&(one, &b.run)));
        all.into_iter().map(|(_, work)| work).collect()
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
                Turn::Person(why) => Some(self.for_people(entry, why)),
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
            let before = entry.after.iter().filter_map(|key| Some(self.entry(key)?.changed_at));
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
