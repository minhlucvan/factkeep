//! An agent sees a mistake of its own right after it ended a task.
//!
//! As long as no person decided about the result, whoever handed it in may hand the same page in again. The task stays
//! finished: the new version takes the place of the one that waits, and the note says so. All else needs a new task.

use factkeep_contract::{Key, State, Store, Task};

use crate::Error;
use crate::claiming::{Holding, is_mine, the_end};
use crate::shapes::{Held, Push, Who};
use crate::steps::waits_for;
use crate::team::Team;

impl<S: Store> Team<S> {
    /// What a push under a claim that ended its task means, if it only corrects what still waits there for a yes: the task
    /// as whoever ended it held it, and the push that ends it once more. `None` if it is no correction by them.
    pub(crate) async fn corrects(
        &self,
        who: &Who,
        held: &Held,
        push: &Push,
    ) -> Result<Option<(Holding, Push)>, Error> {
        if push.artifacts.is_empty()
            || !(push.facts.is_empty() && push.next.is_empty() && push.used.is_empty())
        {
            return Ok(None);
        }
        let versions = self.history(std::slice::from_ref(&held.task)).await?.pop().unwrap_or_default();
        let read: Vec<_> = versions.iter().rev().map(|one| (one.version, Task::read(&one.fact))).collect();
        // Each correction left one more version that is finished. Below them stands the claim that ended it.
        let before = read.iter().find(|(_, task)| task.as_ref().is_none_or(|task| task.state != State::Done));
        let Some((version, Some(Task { state: State::Claimed(claim), .. }))) = before else {
            return Ok(None);
        };
        if !is_mine(claim, who) || (*version != held.claim && claim.claim != Some(held.claim)) {
            return Ok(None);
        }
        let (version, mut task) = self.read_task(&held.task).await?;
        // Somebody may have read what a step gave, and gone on from it. An answer is no page that waits.
        let goes_on = task.step.is_some() || task.planned.is_some() || task.brief.is_some();
        if task.state != State::Done || goes_on || task.question.is_some() || task.under.is_some() {
            return Ok(None);
        }
        let waits = waits_for(&task);
        let judged = self.judged(waits.iter().map(|one| one.key.clone()).collect()).await?;
        let mut note = task.note.clone();
        for made in &push.artifacts {
            let draft = task.drafts.iter().find(|one| made.key == one.key || made.key == one.place);
            let key = draft.filter(|draft| draft.stands.is_none()).map_or(&made.key, |draft| &draft.key);
            let place: &Key = draft.map_or(&made.key, |draft| &draft.place);
            let stands = draft.and_then(|draft| draft.stands.as_ref());
            let gave = task.outputs.iter().find(|one| one.key == *key).or(stands);
            let Some(gave) = gave else {
                return Err(Error::Invalid(format!(
                    "`{}` is finished, and `{}` is none of its results, so nothing was written. Correct only what you handed \
                     in, and leave all else to a new task",
                    held.task, made.key
                )));
            };
            let is_open =
                |one| judged.get(&one).is_some_and(|judged| !judged.said.contains_key(&gave.version));
            if stands.is_some() || !waits.contains(gave) || !is_open(gave.key.clone()) {
                return Err(Error::Invalid(format!(
                    "`{}` is finished, and no yes is open for `{place}`, because a person decided or nobody had to: nothing was \
                     written. Say what is wrong where people read it: `factkeep thread begin {}@{} 'WHAT IS WRONG'`",
                    held.task, gave.key, gave.version.0
                )));
            }
            note += &format!(
                "\n\nCorrected after it was handed in: `{place}`. Version {} is how it was before.",
                gave.version.0
            );
        }
        // Whoever hands in the same words again has said them already.
        let more = push.note.trim();
        if !more.is_empty() && !task.note.contains(more) {
            note += &format!(" {more}");
        }
        task.state = State::Claimed(claim.clone());
        let push = Push {
            done: true,
            note: the_end(note.trim_start().to_owned()),
            stays: Default::default(),
            seen: Vec::new(),
            ..push.clone()
        };
        Ok(Some((Holding { key: held.task.clone(), version, task, locks: Vec::new() }, push)))
    }
}
