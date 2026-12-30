//! The steps of a run: when the next one is ready, what one must give before it ends, and what a no opens again.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Act, Artifact, Body, Dependency, Expected, Input, Key, Lock, Recipe, Record, Review, Run, State, Stays,
    StepOf, Store, Task, Version, Write,
};
use factkeep_core::{Verdicts, barred, counts_as, has_begun, is_stuck, needs_a_yes, passed_on, verdicts};

use crate::Error;
use crate::asking::{LONGEST_TEXT, too_long};
use crate::claiming::the_end;
use crate::index::by_a_person;
use crate::shapes::{StepAt, Who};
use crate::team::Team;

/// What the tasks that come first mean for the one after them.
#[derive(Default)]
pub(crate) struct First {
    /// How each of them counts.
    pub states: BTreeMap<Key, State>,
    /// What they pass on, at exact versions.
    pub given: Vec<Dependency>,
    /// What a person has yet to approve.
    pub undecided: Vec<Dependency>,
    /// What of it a person refused, so that nobody is asked about it any more.
    pub stuck: Vec<Dependency>,
    /// What must not have moved so that this still holds.
    pub unmoved: Vec<Expected>,
}

/// What a no does to the steps that gave what it refuses.
#[derive(Default)]
pub(crate) struct No {
    pub writes: Vec<Write>,
    /// The version of each task and run that this was worked out from.
    pub expected: BTreeMap<Key, Option<Version>>,
    pub opened: Vec<StepAt>,
    pub begun: Vec<StepAt>,
    pub opened_tasks: Vec<Key>,
    pub begun_tasks: Vec<Key>,
}

/// What people said about an artifact, and the newest version of it and of the decision.
pub(crate) struct Judged {
    pub said: Verdicts,
    newest: Option<Version>,
    decision: Expected,
}

/// The step that this task is, if it is a whole one.
fn whole(task: &Task) -> Option<&StepOf> {
    task.step.as_ref().filter(|step| !step.part)
}

fn is_over(state: &State) -> bool {
    matches!(state, State::Done | State::Dropped(_))
}

/// What a step reads and changes, each in the newest version unless the step before says otherwise.
pub(crate) fn wanted(step: &StepOf) -> Vec<Input> {
    let all: BTreeSet<&Key> = step.reads.iter().chain(&step.gives).collect();
    all.into_iter().map(|key| Input { key: key.clone(), version: None, newest: false }).collect()
}

impl First {
    /// The same for a task that begins as soon as the work before it is there, because it reads the drafts. What a person
    /// refused is not passed on.
    pub fn waits_for_work_only(mut self, before: &BTreeMap<Key, Task>) -> Self {
        self.states = before.iter().map(|(key, task)| (key.clone(), task.state.clone())).collect();
        let stuck = std::mem::take(&mut self.stuck);
        let open = std::mem::take(&mut self.undecided);
        self.given.extend(open.into_iter().filter(|one| !stuck.contains(one)));
        self
    }
}

impl<S: Store> Team<S> {
    pub(crate) async fn judged(&self, keys: BTreeSet<Key>) -> Result<BTreeMap<Key, Judged>, Error> {
        let both: Vec<Key> = keys.iter().flat_map(|key| [key.clone(), Review::decision_key(key)]).collect();
        let histories = self.history(&both).await?;
        let judged = |(key, both): (Key, &[Vec<Record>])| {
            let [versions, decisions] = both else { return None };
            let last = |all: &[Record]| all.last().map(|record| record.version);
            let decision = Expected { key: Review::decision_key(&key), version: last(decisions) };
            let said = verdicts(versions, decisions, by_a_person);
            Some((key, Judged { said, newest: last(versions), decision }))
        };
        Ok(keys.into_iter().zip(histories.chunks(2)).filter_map(judged).collect())
    }

    /// How the results of this step are made: by the playbook in the version that its run follows.
    pub(crate) async fn made_by_step(&self, step: &StepOf) -> Result<Option<Recipe>, Error> {
        let run = self.runs_at([step.run.clone()].into()).await?.remove(&step.run);
        Ok(run.map(|(_, run)| Recipe::Step {
            playbook: self.index().names.link(&run.playbook),
            step: step.name.clone(),
            run: step.run.clone(),
        }))
    }

    async fn runs_at(&self, keys: BTreeSet<Key>) -> Result<BTreeMap<Key, (Version, Run)>, Error> {
        let found = self.newest(keys).await?.into_values();
        Ok(found.filter_map(|one| Some((one.key, (one.version, Run::read(&one.fact)?)))).collect())
    }

    /// What these tasks mean for one that comes after them, as the store has it now.
    pub(crate) async fn first(&self, before: &BTreeMap<Key, Task>) -> Result<First, Error> {
        let steps = || before.values().filter_map(whole);
        let runs = self.runs_at(steps().map(|step| step.run.clone()).collect()).await?;
        let gave = before.values().flat_map(waits_for).map(|one| one.key).collect();
        let judged = self.judged(gave).await?;
        let mut first = First::default();
        for (key, task) in before {
            let step = whole(task);
            let skipped = step.is_some_and(|step| {
                runs.get(&step.run).is_some_and(|(_, run)| run.skipped.contains_key(&step.name))
            });
            let mut given = if skipped { Vec::new() } else { task.outputs.clone() };
            let mut open = Vec::new();
            if !skipped && task.state == State::Done {
                for one in waits_for(task) {
                    let Some(judged) = judged.get(&one.key) else { continue };
                    first.unmoved.push(judged.decision.clone());
                    given.retain(|output| output.key != one.key);
                    match passed_on(one.version, &judged.said) {
                        Some(version) => given.push(Dependency { version, ..one }),
                        None => {
                            if judged.newest.is_some_and(|newest| is_stuck(one.version, newest, &judged.said))
                            {
                                first.stuck.push(one.clone());
                            }
                            open.push(one);
                        }
                    }
                }
            }
            first.states.insert(key.clone(), counts_as(&task.state, skipped, !open.is_empty()).clone());
            first.given.extend(given);
            first.undecided.extend(open);
        }
        Ok(first)
    }

    /// What anyone may have written, so that it is no order: what was said in the thread before a question, or the text that
    /// came with the start of the run and what stands on its own page, for a whole step of it.
    pub(crate) async fn said_at_start(&self, task: &Task) -> Result<Option<String>, Error> {
        if let Some(under) = task.under.as_ref().filter(|under| !under.so_far.is_empty()) {
            return Ok(Some(under.so_far.clone()));
        }
        let Some(step) = whole(task) else { return Ok(None) };
        let run = self.runs_at([step.run.clone()].into()).await?.remove(&step.run);
        let Some((_, Run { why, page, .. })) = run else { return Ok(None) };
        let mut said = vec![why];
        if let Some(page) = page {
            let at = self.index().names.link(&page).key;
            let found = self.readable([at.clone()].into()).await?.0.remove(&at);
            let page = found.and_then(|record| Artifact::read(&record.fact)?.ok());
            if let Some(Artifact { body: Body::Markdown(text), trashed: false, .. }) = page {
                said.push(text.trim().chars().take(LONGEST_TEXT).collect());
            }
        }
        said.retain(|text| !text.is_empty());
        Ok((!said.is_empty()).then(|| said.join("\n\n")))
    }

    /// Refuses whoever worked on a step that this one must not be done by. Else gives what must not have moved so that
    /// this still holds.
    pub(crate) async fn unbarred(&self, who: &Who, key: &Key, task: &Task) -> Result<Vec<Expected>, Error> {
        if let Some(planned) = task.planned.as_ref().filter(|planned| !planned.not_by.is_empty()) {
            return self.unbarred_by_plan(&who.name, key, planned).await;
        }
        let Some(step) = task.step.as_ref().filter(|step| !step.not_by.is_empty() && task.question.is_none())
        else {
            return Ok(Vec::new());
        };
        let tasks = self.index().tasks_of(&step.run, Some(&step.not_by));
        let found = self.newest(tasks.into_iter().collect()).await?;
        let read = found.values().filter_map(|record| Task::read(&record.fact));
        let read: Vec<Task> = read.filter(|task| task.question.is_none()).collect();
        let held = read.iter().filter_map(|task| Some((task.step.as_ref()?, task.held_by.as_slice())));
        if let Some(did) = barred(&step.not_by, held).get(who.name.as_str()) {
            return Err(Error::NotReady {
                task: key.clone(),
                why: format!(
                    "`{}` worked on the step `{did}` of this run, and who did that must not do `{}`: claim another one",
                    who.name, step.name
                ),
            });
        }
        let unmoved = |(key, record): (Key, Record)| Expected { key, version: Some(record.version) };
        Ok(found.into_iter().map(unmoved).collect())
    }

    /// Refuses to end a step that did not give what it promised, and notes what it left as it was. Gives what must not
    /// have moved.
    pub(crate) async fn ends(
        &self,
        task: &mut Task,
        stays: &BTreeMap<Key, String>,
    ) -> Result<Vec<Expected>, Error> {
        let wrong = |what: String| Err(Error::Invalid(what));
        let Some(step) = task.step.as_mut().filter(|step| !step.part) else {
            if let Some(key) = stays.keys().next() {
                return wrong(format!(
                    "`stays` names `{key}`, and this task is no step of a run, so it promised nothing: leave that out"
                ));
            }
            // A step of a plan can end with words alone. Nobody has to make a page so that there is one.
            // The last look at a plan can too: what there was to approve came from its steps.
            let had_a_plan = task.plan.as_ref().is_some_and(|plan| plan.approved.is_some());
            if task.needs_yes && task.outputs.is_empty() && task.planned.is_none() && !had_a_plan {
                return wrong(
                    "this task needs the yes of a person, and it gave nothing that a person could approve: push a \
                     result, or give the task back and say why there is none"
                        .into(),
                );
            }
            let gave = waits_for(task);
            let judged = self.judged(gave.iter().map(|one| one.key.clone()).collect()).await?;
            return not_refused(&gave, &judged);
        };
        let gave = |key: &Key| task.outputs.iter().any(|output| output.key == *key);
        for (key, why) in stays {
            if !step.gives.contains(key) {
                return wrong(format!(
                    "`stays` names `{key}`, which the step `{}` does not have to give: leave that out",
                    step.name
                ));
            }
            if gave(key) {
                return wrong(format!(
                    "`{key}` has a new version from you, so it does not stay: leave that out"
                ));
            }
            if why.trim().is_empty() {
                return wrong(format!("`stays` gives no reason for `{key}`: say why it needs no change"));
            }
            too_long(why, "the reason why something stays")?;
        }
        let missing: Vec<String> = step
            .gives
            .iter()
            .filter(|key| !gave(key) && !stays.contains_key(*key))
            .map(|key| format!("`{key}`"))
            .collect();
        if !missing.is_empty() {
            return wrong(format!(
                "the step `{}` must give {}: push a new version, or say in `stays` why it needs no change",
                step.name,
                missing.join(", ")
            ));
        }
        let given = task.outputs.iter().map(|one| one.key.clone());
        let judged = self.judged(step.gives.iter().cloned().chain(given).collect()).await?;
        step.stays.clear();
        for (key, why) in stays {
            let Some(version) = judged.get(key).and_then(|judged| judged.newest) else {
                return wrong(format!(
                    "`{key}` does not exist, so it cannot stay as it is: push a first version"
                ));
            };
            step.stays.push(Stays { key: key.clone(), version, why: why.trim().to_owned() });
        }
        let mut unmoved: Vec<Expected> = step
            .stays
            .iter()
            .map(|one| Expected { key: one.key.clone(), version: Some(one.version) })
            .collect();
        unmoved.extend(not_refused(&waits_for(task), &judged)?);
        Ok(unmoved)
    }

    /// Works out what a no does: it opens each task again that needs a yes and gave this version, or as a step stands by
    /// it, unless a task after it has begun.
    pub(crate) async fn no(&self, who: &Who, about: &Dependency, words: &str) -> Result<No, Error> {
        self.refresh().await?;
        let mut no = No::default();
        let concerned = self.index().concerned(about);
        if concerned.is_empty() {
            return Ok(no);
        }
        let all = {
            let index = self.index();
            let mut all = index.same_runs(&concerned);
            all.extend(concerned.iter().flat_map(|key| index.next_of(key)));
            all
        };
        let found = self.newest(all.into_iter().chain(concerned.iter().cloned()).collect()).await?;
        let tasks: BTreeMap<&Key, Task> =
            found.iter().filter_map(|(key, record)| Some((key, self.task_in(record)?))).collect();
        let runs = tasks.values().filter_map(|task| Some(task.step.as_ref()?.run.clone())).collect();
        let runs = self.runs_at(runs).await?;
        for key in &concerned {
            let Some(task) = tasks.get(key) else { continue };
            no.expected.insert(key.clone(), found.get(key).map(|record| record.version));
            if task.state != State::Done || !waits_for(task).contains(about) {
                continue;
            }
            let step = whole(task);
            let nexts = if let Some(step) = step {
                let Some((version, run)) = runs.get(&step.run) else { continue };
                no.expected.insert(step.run.clone(), Some(*version));
                if run.stopped.is_some() || run.skipped.contains_key(&step.name) {
                    continue;
                }
                after(key, step, run, &tasks)
            } else {
                let next = tasks.iter().filter(|(_, next)| next.after.contains(key));
                next.map(|(next, task)| (*next, task)).collect()
            };
            let (mut begun, mut begun_tasks, mut late) = (BTreeSet::new(), Vec::new(), Vec::new());
            for (next, after) in nexts {
                no.expected.insert(next.clone(), found.get(next).map(|record| record.version));
                // What it split off goes on, so it has given something.
                let split = match whole(after) {
                    Some(other) => tasks.values().any(|task| {
                        task.question.is_none()
                            && !matches!(task.state, State::Dropped(_))
                            && task.step.as_ref().is_some_and(|part| {
                                part.part && part.run == other.run && part.name == other.name
                            })
                    }),
                    None => after.asked > 0,
                };
                if has_begun(&after.state, split || !after.outputs.is_empty(), self.now()) {
                    match whole(after) {
                        Some(other) => _ = begun.insert(at(other)),
                        None => begun_tasks.push(next.clone()),
                    }
                } else if matches!(after.state, State::Claimed(_)) {
                    // Its claim ran out. Whoever had it could still end it if nobody took it from them.
                    let free = Task { state: State::Open, ..after.clone() };
                    late.push(Write::new(next.clone(), free.fact()));
                }
            }
            if !begun.is_empty() || !begun_tasks.is_empty() {
                no.begun.extend(begun);
                no.begun_tasks.extend(begun_tasks);
                continue;
            }
            match step {
                Some(step) => no.opened.push(at(step)),
                None => no.opened_tasks.push(key.clone()),
            }
            no.writes.extend(late);
            no.writes.push(Write::new(key.clone(), opened(task, who, about, words).fact()));
        }
        Ok(no)
    }

    /// The end of the tasks of some steps, or of all, because a person said so: those that are not over are dropped, and
    /// what they hold is free. None of them may have moved. `None` means that one came meanwhile.
    pub(crate) async fn dropped(
        &self,
        run: &Key,
        steps: Option<&[String]>,
        why: &str,
    ) -> Result<Option<(Vec<Write>, Vec<Expected>)>, Error> {
        let keys = self.index().tasks_of(run, steps);
        let found = self.newest(keys.iter().cloned().collect()).await?;
        // Whoever splits a task writes that one too. So a part that is not in the list yet either shows now, or changes
        // a version from above.
        self.refresh().await?;
        if self.index().tasks_of(run, steps) != keys {
            return Ok(None);
        }
        let mut open = Vec::new();
        for (key, record) in &found {
            open.extend(self.task_in(record).filter(|task| !is_over(&task.state)).map(|task| (key, task)));
        }
        let locks = open.iter().flat_map(|(_, task)| &task.locks).map(Lock::key).collect();
        let locks = self.newest(locks).await?;
        let mut writes = Vec::new();
        for (key, mut task) in open {
            for of in &task.locks {
                let lock = locks.get(&Lock::key(of));
                let mine = lock.filter(|record| {
                    Lock::read(&record.fact).is_some_and(|lock| lock.task.as_ref() == Some(key))
                });
                writes.extend(mine.map(|record| {
                    Write::new(record.key.clone(), Lock { task: None, until: self.now() }.fact())
                }));
            }
            task.state = State::Dropped(why.to_owned());
            why.clone_into(&mut task.note);
            writes.push(Write::new(key.clone(), task.fact()));
        }
        let unmoved = found.into_values().chain(locks.into_values());
        let unmoved = unmoved.map(|one| Expected { key: one.key, version: Some(one.version) }).collect();
        Ok(Some((writes, unmoved)))
    }
}

/// The steps that come after this one in its run. Of one that a person skipped, those after it too.
fn after<'a>(
    key: &'a Key,
    step: &StepOf,
    run: &Run,
    tasks: &'a BTreeMap<&'a Key, Task>,
) -> Vec<(&'a Key, &'a Task)> {
    let (mut found, mut look) = (Vec::new(), vec![key]);
    while let Some(first) = look.pop() {
        for (next, task) in tasks {
            let of_run = whole(task).filter(|other| other.run == step.run && task.after.contains(first));
            let Some(other) = of_run.filter(|_| !found.iter().any(|(known, _)| known == next)) else {
                continue;
            };
            found.push((*next, task));
            if run.skipped.contains_key(&other.name) {
                look.push(next);
            }
        }
    }
    found
}

/// Why a step after these cannot go on, and what a person can do. `is_free` says that it has not begun.
pub(crate) fn way_out(stuck: &[Dependency], is_free: bool) -> Option<String> {
    if stuck.is_empty() {
        return None;
    }
    let all = |form: fn(&Dependency) -> String| stuck.iter().map(form).collect::<Vec<_>>().join(", ");
    let again = if is_free {
        format!(", refuse {} to open its step again", all(|one| format!("`{}@{}`", one.key, one.version.0)))
    } else {
        String::new()
    };
    Some(format!(
        "a person refused the newest version of {}, and this step needs a yes: approve {}{again}, skip a step, or stop \
         the run",
        all(|one| format!("`{}`", one.key)),
        all(|one| format!("version {} or a later one of `{}`", one.version.0, one.key)),
    ))
}

/// What a person refused of what a task gave. A step keeps it, and any other task by itself.
pub(crate) fn refused(task: &Task) -> impl Iterator<Item = &Dependency> {
    task.earlier.iter().chain(task.step.iter().flat_map(|step| &step.earlier))
}

/// How often a person refused what a task gave.
pub(crate) fn noes(task: &Task) -> usize {
    refused(task).count()
}

/// Says with the reason why a task waits for a person how often its result was refused, because a try that ended
/// without a result counts too.
pub(crate) fn with_noes(why: String, noes: usize) -> String {
    match noes {
        0 => why,
        1 => format!("{why}, and a person refused what it gave once in all"),
        times => format!("{why}, and a person refused what it gave {times} times in all"),
    }
}

fn at(step: &StepOf) -> StepAt {
    StepAt { run: step.run.clone(), step: step.name.clone() }
}

/// What this task gave and a person must approve before it has passed.
pub(crate) fn waits_for(task: &Task) -> Vec<Dependency> {
    needs_a_yes(task.step.as_ref(), task.needs_yes, &task.outputs)
}

/// Refuses to end a task with something that a person refused. Else gives what must not have moved.
fn not_refused(gave: &[Dependency], judged: &BTreeMap<Key, Judged>) -> Result<Vec<Expected>, Error> {
    let mut unmoved = Vec::new();
    for one in gave {
        let Some(judged) = judged.get(&one.key) else { continue };
        if judged.said.get(&one.version).is_some_and(|(act, _)| *act == Act::Refuse) {
            return Err(Error::Invalid(format!(
                "a person refused `{}@{}`, so this cannot end with it: read what they said, and push a better version",
                one.key, one.version.0
            )));
        }
        unmoved.push(judged.decision.clone());
    }
    Ok(unmoved)
}

/// The task after a person refused what it gave.
fn opened(task: &Task, who: &Who, about: &Dependency, words: &str) -> Task {
    let mut task = task.clone();
    task.outputs.retain(|output| output != about);
    if let Some(step) = &mut task.step {
        step.stays.retain(|one| one.key != about.key);
        step.earlier.push(about.clone());
    } else {
        task.earlier.push(about.clone());
    }
    let said = format!("{} refused `{}@{}`: {words}", who.name, about.key, about.version.0);
    let last = [task.note.as_str(), &said].into_iter().filter(|text| !text.is_empty());
    task.note = the_end(last.collect::<Vec<_>>().join("\n\n"));
    // Each claim counted as a try, so after the third one it waits for a person like any other task.
    task.state = State::Open;
    task
}
