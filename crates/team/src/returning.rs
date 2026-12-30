//! A new window of an agent takes the place of a running copy: what that one held goes on, and it writes nothing more.

use factkeep_contract::{Key, State, Store, Task, Timestamp};

use crate::Error;
use crate::claiming::{MINUTES, is_mine, later};
use crate::shapes::{CopyHolds, Held, LeftBehind, TookOver, Who};
use crate::team::{ROUNDS, Team};

/// What came of one task of the copy whose place is taken.
enum Went {
    Over(CopyHolds),
    Nowhere(LeftBehind),
}

impl<S: Store> Team<S> {
    /// The tasks that the running copies of an agent hold, the oldest first. A claim that ended stands here as long as
    /// nobody else took the task.
    pub async fn copies_hold(&self, agent: &Key) -> Result<Vec<CopyHolds>, Error> {
        self.refresh().await?;
        let tasks = self.index().ever_claimed(agent);
        let mut all = Vec::new();
        for key in tasks {
            let (_, task) = self.read_task(&key).await?;
            if let State::Claimed(claim) = &task.state
                && claim.by == agent.as_str()
            {
                all.push(holds(&key, &task, &claim.instance, claim.until));
            }
        }
        Ok(all)
    }

    /// Gives this copy what another one of the same name holds. The caller has made sure that the other one writes nothing
    /// more. It can be asked again: what went over stays.
    ///
    /// `held` are tasks that it had a moment ago. What became of those that it finished or lost since is said too.
    pub async fn take_over(&self, who: &Who, old: &str, held: &[Key]) -> Result<TookOver, Error> {
        self.may_answer(who, "going on for another window").await?;
        let old = Who { instance: old.to_owned(), ..who.clone() };
        let mut took = TookOver::default();
        let mut tasks = self.copies_hold(&who.name).await?;
        tasks.retain(|one| one.instance == old.instance);
        let mut tasks: Vec<Key> = tasks.into_iter().map(|one| one.task).collect();
        let more = held.iter().filter(|one| !tasks.contains(one)).cloned().collect::<Vec<_>>();
        tasks.extend(more);
        for task in tasks {
            let went = match self.hand_on(who, &old, &task).await {
                // One that a person took away since is no reason to lose the others.
                Err(Error::NotFound(task)) => {
                    let (title, why) = (task.to_string(), "it is not there any more".into());
                    took.left.push(LeftBehind { task, title, why });
                    continue;
                }
                went => went?,
            };
            match went {
                Went::Over(one) => took.took.push(one),
                Went::Nowhere(one) => took.left.push(one),
            }
        }
        Ok(took)
    }

    async fn hand_on(&self, who: &Who, old: &Who, key: &Key) -> Result<Went, Error> {
        for _ in 0..ROUNDS {
            let (version, task) = self.read_task(key).await?;
            // The folder of the task has this number, and the new copy can go on in it.
            let number = match &task.state {
                State::Claimed(claim) if is_mine(claim, old) => claim.claim.unwrap_or(version),
                // This says what became of it.
                _ => version,
            };
            let mut holding = match self.held(old, &Held { task: key.clone(), claim: number }).await {
                Err(Error::Lost { why, .. }) => {
                    return Ok(Went::Nowhere(LeftBehind { task: key.clone(), title: task.title, why }));
                }
                holding => holding?,
            };
            let until = later(self.now(), MINUTES)?;
            if let State::Claimed(claim) = &mut holding.task.state {
                claim.instance.clone_from(&who.instance);
                claim.claim = Some(number);
                claim.until = until;
            }
            self.now_held(&mut holding.task);
            if self.write_held(who, &holding, Some(until)).await?.is_some() {
                return Ok(Went::Over(holds(key, &holding.task, &who.instance, until)));
            }
        }
        Err(Error::Busy)
    }
}

fn holds(key: &Key, task: &Task, instance: &str, until: Timestamp) -> CopyHolds {
    let mut given = task.given.clone();
    given.extend(task.outputs.iter().map(|one| one.key.clone()));
    given.sort();
    given.dedup();
    CopyHolds { instance: instance.to_owned(), task: key.clone(), title: task.title.clone(), given, until }
}
