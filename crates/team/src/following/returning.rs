//! Sending work back to an earlier step, because something in it is not right.

use std::collections::BTreeSet;

use factkeep_contract::{Dependency, Expected, Key, Run, Said, SentBack, State, Store, Task, Version, Write};
use factkeep_core::{OnlyPeople, is_left_out, opened_again, step_is_over};

use super::doing::Free;
use crate::Error;
use crate::claiming::the_end;
use crate::members::is_an_agent;
use crate::playbooks::reason;
use crate::shapes::{RunStory, SendBack, Who};
use crate::team::{ROUNDS, Team};

/// A step of a run, in its order.
struct Step {
    name: String,
    key: Key,
    version: Version,
    task: Task,
}

impl Step {
    fn is_left_out(&self, run: &Run) -> bool {
        is_left_out(&self.task.state, run.skipped.contains_key(&self.name))
    }
}

impl<S: Store> Team<S> {
    /// Sends work back from the step that it is at to an earlier one. That step and all after it are open again, and each
    /// keeps what it gave: a new version takes its place when there is one. Needs `work`, and whoever has the step.
    pub async fn send_back(&self, who: &Who, ask: &SendBack) -> Result<RunStory, Error> {
        self.may_work(who, "sending work back").await?;
        let why = reason(&ask.why, "sending work back")?;
        for _ in 0..ROUNDS {
            let (version, mut run) = self.step_run(&ask.run).await?;
            let mut steps = self.steps_in_order(&run).await?;
            let (at, mut expected) = self.where_it_is(who, ask, &run, &steps).await?;
            let to = steps.iter().position(|step| step.name == ask.to);
            let Some(again) = to.and_then(|to| opened_again(at, to)) else {
                return Err(Error::Invalid(no_way_back(&run, &steps, at, &ask.to)));
            };
            if steps.iter().any(|step| step.name == ask.to && step.is_left_out(&run)) {
                return Err(Error::Invalid(format!(
                    "the step `{}` was skipped or dropped, and the work goes on without it: name another one",
                    ask.to
                )));
            }
            let said =
                format!("{} sent the work back from `{}` to `{}`: {why}", who.name, steps[at].name, ask.to);
            expected.retain(|one| {
                one.key != ask.run && steps[again.clone()].iter().all(|step| step.key != one.key)
            });
            expected.push(Expected { key: ask.run.clone(), version: Some(version) });
            let mut writes = Vec::new();
            let gave = if ask.held.is_some() && is_an_agent(&who.name) {
                self.goes_along(&mut steps[at]).await?
            } else {
                Vec::new()
            };
            for step in &mut steps[again] {
                expected.push(Expected { key: step.key.clone(), version: Some(step.version) });
                if step.is_left_out(&run) {
                    continue;
                }
                let task = &mut step.task;
                let last = [task.note.as_str(), &said].into_iter().filter(|words| !words.is_empty());
                task.note = the_end(last.collect::<Vec<_>>().join("\n\n"));
                task.state = State::Open;
                if !is_an_agent(&who.name) {
                    // A person said how it goes on. Two agents alone come to an end after a few claims.
                    task.tries = 0;
                }
                writes.push(Write::new(step.key.clone(), task.fact()));
            }
            run.sent_back.push(SentBack {
                from: steps[at].name.clone(),
                to: ask.to.clone(),
                said: Said { by: who.name.to_string(), at: self.now(), why: why.clone() },
                gave,
            });
            writes.push(Write::new(ask.run.clone(), run.fact()));
            if self.commit(who, writes, expected).await?.is_some() {
                return self.story(&ask.run).await;
            }
        }
        Err(Error::Busy)
    }

    /// Takes the drafts out of the results of this step that its agent wrote since it has the step, and gives them. A change
    /// of a page that is there, or of a result from before, stays a result, or it would get past whoever signs.
    async fn goes_along(&self, step: &mut Step) -> Result<Vec<Dependency>, Error> {
        let versions = self.history(std::slice::from_ref(&step.key)).await?.pop().unwrap_or_default();
        let free = versions.iter().rev().filter_map(|record| self.task_in(record));
        let had = free.into_iter().find(|task| !matches!(task.state, State::Claimed(_)));
        let had: BTreeSet<Key> = had.into_iter().flat_map(|task| task.outputs).map(|one| one.key).collect();
        let Task { outputs, drafts, .. } = &mut step.task;
        let mut gave = Vec::new();
        for draft in drafts.iter_mut().filter(|draft| draft.stands.is_none() && !had.contains(&draft.key)) {
            if let Some(at) = outputs.iter().position(|output| output.key == draft.key) {
                gave.push(outputs.remove(at));
                draft.went_back = true;
            }
        }
        Ok(gave)
    }

    async fn steps_in_order(&self, run: &Run) -> Result<Vec<Step>, Error> {
        let found = self.newest(run.tasks.values().cloned().collect()).await?;
        let read = |(name, key): (&String, &Key)| {
            let record = found.get(key)?;
            let task = self.task_in(record)?;
            Some(Step { name: name.clone(), key: key.clone(), version: record.version, task })
        };
        let mut steps: Vec<Step> = run.tasks.iter().filter_map(read).collect();
        steps.sort_by_key(|step| step.task.number);
        Ok(steps)
    }

    /// The place of the step that the work is at, if this caller has it: by a claim, or as the person whose turn it is.
    async fn where_it_is(
        &self,
        who: &Who,
        ask: &SendBack,
        run: &Run,
        steps: &[Step],
    ) -> Result<(usize, Vec<Expected>), Error> {
        if let Some(held) = &ask.held {
            let holding = self.held(who, held).await?;
            let at = steps.iter().position(|step| step.key == holding.key).ok_or_else(|| {
                Error::Invalid(format!("`{}` is a task of another work, or no step of one", held.task))
            })?;
            return Ok((at, holding.expected()));
        }
        let is_over = |step: &Step| step_is_over(&step.task.state, run.skipped.contains_key(&step.name));
        let Some(at) = steps.iter().position(|step| !is_over(step)) else {
            return Err(Error::Invalid("this work is done, so nothing goes back: start a new one".into()));
        };
        let whose = steps[at].task.agent.as_ref();
        if is_an_agent(&who.name) || whose != Some(&who.name) {
            let whose = whose.map_or_else(|| "nobody yet".to_owned(), |name| format!("`{name}`"));
            return Err(Error::Invalid(format!(
                "the work is at `{}`, which is for {whose}: only whoever has that step sends it back. Only a \
                 person does {}, so an agent names its claim",
                steps[at].name,
                OnlyPeople::SendBack.words()
            )));
        }
        let free: Free = self.free_step(&ask.run, &steps[at].name).await?;
        let (_, more) = self.its_turn(&free).await?;
        Ok((at, more))
    }
}

/// Whoever has only tools learns from this which steps there are.
fn no_way_back(run: &Run, steps: &[Step], at: usize, to: &str) -> String {
    let now = &steps[at].name;
    let earlier = steps[..at].iter().filter(|step| !step.is_left_out(run));
    let earlier: Vec<String> = earlier.map(|step| format!("`{}` ({})", step.name, step.task.title)).collect();
    if earlier.is_empty() {
        return format!("the work is at `{now}`, and there is no earlier step to which it could go back");
    }
    format!("the work is at `{now}`, and `{to}` is no step before that: name {}", earlier.join(" or "))
}
