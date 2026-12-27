//! What a person does with a step that nobody works on: say who does it, or that it is done.

use std::collections::BTreeMap;

use factkeep_contract::{Expected, Holder, Key, Run, Stands, State, Store, Task, Version, Write};
use factkeep_core::{Turn, holds, turn};

use crate::Error;
use crate::asking::too_long;
use crate::claiming::{holder, the_end};
use crate::index::is_below;
use crate::members::is_an_agent;
use crate::shapes::{GiveStep, RunStory, StepDone, Who};
use crate::team::{ROUNDS, Team};

/// A step that nobody works on, with what must not have moved.
struct Free {
    key: Key,
    task: Task,
    is_yes: bool,
    unmoved: Vec<Expected>,
}

impl<S: Store> Team<S> {
    /// Says who does a step, also before it is its turn. Whoever holds it keeps it. Needs `work`, and no agent can do it.
    pub async fn give_step(&self, who: &Who, ask: &GiveStep) -> Result<RunStory, Error> {
        self.may_as_a_person(who, "saying who does a step")?;
        for _ in 0..ROUNDS {
            let Free { key, mut task, is_yes, unmoved } = self.free_step(&ask.run, &ask.step).await?;
            self.can_do(&ask.to, is_yes)?;
            let asked = match &task.state {
                State::Waiting(question) => question.as_str(),
                _ => "",
            };
            let given = format!("{} gave this step to {}", who.name, ask.to);
            let words = [task.note.as_str(), asked, &given].into_iter().filter(|words| !words.is_empty());
            task.note = the_end(words.collect::<Vec<_>>().join("\n\n"));
            task.agent = Some(ask.to.clone());
            task.state = State::Open;
            // A person said how it goes on, so the claims before count no more.
            task.tries = 0;
            if self.commit(who, vec![Write::new(key, task.fact())], unmoved).await?.is_some() {
                return self.run_now(&ask.run).await;
            }
        }
        Err(Error::Busy)
    }

    /// Says that a person did a step whose turn it is. A yes ends only with a signature. Needs `work`, and no agent can do
    /// it.
    pub async fn step_done(&self, who: &Who, ask: &StepDone) -> Result<RunStory, Error> {
        self.may_as_a_person(who, "saying that a step is done")?;
        too_long(&ask.note, "the note")?;
        for _ in 0..ROUNDS {
            let Free { key, mut task, is_yes, mut unmoved } = self.free_step(&ask.run, &ask.step).await?;
            if is_yes {
                return Err(Error::Invalid(format!(
                    "the step `{}` is a yes: sign it, and name each result that you saw",
                    ask.step
                )));
            }
            let known = self.newest(task.after.iter().cloned().collect()).await?;
            let before = known.iter().filter_map(|(key, record)| Some((key.clone(), self.task_in(record)?)));
            let first = self.first(&before.collect::<BTreeMap<_, _>>()).await?;
            let states = task.after.iter().map(|key| (key, first.states.get(key)));
            if let Turn::Blocked(first) = turn(&key, &task.state, task.tries, states, [], self.now()) {
                let first: Vec<_> = first.iter().take(5).map(|key| format!("`{key}`")).collect();
                return Err(Error::NotReady { task: key, why: format!("it waits for {}", first.join(", ")) });
            }
            unmoved.extend(first.unmoved);
            unmoved.extend(
                known.into_iter().map(|(key, record)| Expected { key, version: Some(record.version) }),
            );
            let by = who.name.to_string();
            task.held_by.retain(|holder| holder.by != by);
            task.held_by.push(Holder { by, instance: who.instance.clone(), at: self.now() });
            if !ask.note.trim().is_empty() {
                ask.note.trim().clone_into(&mut task.note);
            }
            task.state = State::Done;
            if self.commit(who, vec![Write::new(key, task.fact())], unmoved).await?.is_some() {
                return self.run_now(&ask.run).await;
            }
        }
        Err(Error::Busy)
    }

    /// A step of work that follows a page, if it is not over and nobody holds it.
    async fn free_step(&self, run: &Key, step: &str) -> Result<Free, Error> {
        let (version, run_now) = self.step_run(run).await?;
        let wrong = |why: String| Err(Error::Invalid(why));
        let Some(key) = run_now.tasks.get(step) else {
            let names: Vec<_> = run_now.tasks.keys().map(|name| format!("`{name}`")).collect();
            return wrong(format!("this work has no step `{step}`: it has {}", names.join(", ")));
        };
        if run_now.skipped.contains_key(step) {
            return wrong(format!("a person skipped the step `{step}`"));
        }
        let (at, task) = self.read_task(key).await?;
        match &task.state {
            State::Done | State::Dropped(_) => return wrong(format!("the step `{step}` is over")),
            State::Claimed(claim) if holds(claim.until, self.now()) => {
                return Err(Error::Taken { task: key.clone(), by: holder(claim), until: claim.until });
            }
            _ => {}
        }
        let unmoved = vec![
            Expected { key: run.clone(), version: Some(version) },
            Expected { key: key.clone(), version: Some(at) },
        ];
        let is_yes = task.step.as_ref().is_some_and(|step| step.is_yes);
        Ok(Free { key: key.clone(), task, is_yes, unmoved })
    }

    /// Work that follows a page and goes on.
    pub(super) async fn step_run(&self, key: &Key) -> Result<(Version, Run), Error> {
        let (version, run) = self.read_run(key).await?;
        if run.page.is_none() {
            return Err(Error::Invalid(format!(
                "`{key}` follows a playbook in a file, and there an agent claims each step"
            )));
        }
        if let Some(said) = &run.stopped {
            return Err(Error::Invalid(format!("{} stopped this work: {}", said.by, said.why)));
        }
        Ok((version, run))
    }

    pub(super) async fn run_now(&self, key: &Key) -> Result<RunStory, Error> {
        self.story(key).await
    }

    /// Refuses whoever cannot do a step. The team does not know which people there are.
    fn can_do(&self, to: &Key, is_yes: bool) -> Result<(), Error> {
        let wrong = |why: &str| Err(Error::Invalid(format!("`{to}` {why}")));
        if is_below(to, "people") {
            return Ok(());
        }
        if !is_an_agent(to) {
            return wrong("does no step: name an agent such as `agents/writer`, or a person");
        }
        if is_yes {
            return wrong("is an agent, and only a person signs: name a person");
        }
        let index = self.index();
        if !index.agents().contains(to) {
            return wrong("is no agent that is known here: name another one");
        }
        if index.member(to).is_some_and(|(_, member)| member.stands == Stands::Out) {
            return wrong("has left the team: name another one");
        }
        Ok(())
    }
}
