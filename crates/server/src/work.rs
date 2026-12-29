//! What each agent with a harness does right now, as its runner tells it.
//!
//! It is held in memory and nowhere else: what a tool works on can hold anything, and nothing that is stored is ever
//! deleted. After a new start of the server it goes on from there.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use factkeep_contract::{Key, Timestamp};
use factkeep_team::shapes::{TellWork, Work, WorkStep};

/// So many steps of one agent are held.
const MOST: usize = 200;
/// So many characters of what a step works on.
const LONGEST: usize = 300;
/// So many come with one call.
pub(crate) const AT_ONCE: usize = 500;

/// By workspace and agent.
#[derive(Default)]
pub(crate) struct Works(Mutex<HashMap<(String, Key), Work>>);

fn short(text: &str, most: usize) -> String {
    let line: String = text.chars().map(|one| if one.is_control() { ' ' } else { one }).take(most).collect();
    if text.chars().nth(most).is_some() { line + "…" } else { line }
}

impl Works {
    /// Takes in what a runner told. The caller has checked that it speaks for this agent.
    pub(crate) fn told(&self, workspace: &str, agent: &Key, told: TellWork, now: Timestamp) {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let work = all.entry((workspace.to_owned(), agent.clone())).or_default();
        let TellWork { runs, at, steps } = told;
        if runs && (at != work.at || !work.runs) {
            work.steps.clear();
        }
        if at.is_some() {
            work.at = at;
        }
        (work.runs, work.told_at) = (runs, Some(now));
        for WorkStep { id, what, is } in steps {
            let (id, what) = (short(&id, 100), short(&what, LONGEST));
            match work.steps.iter_mut().rev().find(|old| old.id == id) {
                // A later word often says only how it ended.
                Some(old) => {
                    if !what.is_empty() {
                        old.what = what;
                    }
                    old.is = is;
                }
                None => work.steps.push(WorkStep { id, what, is }),
            }
        }
        let over = work.steps.len().saturating_sub(MOST);
        work.steps.drain(..over);
    }

    pub(crate) fn of(&self, workspace: &str, agent: &Key) -> Work {
        let all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.get(&(workspace.to_owned(), agent.clone())).cloned().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use factkeep_team::shapes::StepGoes;

    use super::*;

    fn step(id: usize, what: &str, is: StepGoes) -> WorkStep {
        WorkStep { id: id.to_string(), what: what.into(), is }
    }

    #[test]
    fn only_the_last_steps_are_held_and_a_later_word_says_how_one_ended() {
        let works = Works::default();
        let (agent, now) = (Key::parse("agents/builder").unwrap(), Timestamp::from_millis(0).unwrap());
        let tell = |at: &str, steps| TellWork { runs: true, at: Some(Key::parse(at).unwrap()), steps };
        works.told("acme", &agent, tell("a", vec![step(1, "ls\nrm", StepGoes::Runs)]), now);
        works.told("acme", &agent, tell("a", vec![step(1, "", StepGoes::Failed)]), now);
        assert_eq!(works.of("acme", &agent).steps, [step(1, "ls rm", StepGoes::Failed)]);
        assert_eq!(works.of("other", &agent), Work::default(), "each space has its own");
        let many = (0..MOST + 5).map(|id| step(id, &"x".repeat(LONGEST + 9), StepGoes::Done)).collect();
        works.told("acme", &agent, tell("b", many), now);
        let steps = works.of("acme", &agent).steps;
        assert_eq!(
            (steps.len(), steps[0].id.as_str(), steps[0].what.chars().count()),
            (MOST, "5", LONGEST + 1)
        );
    }
}
