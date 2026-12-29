//! What each agent with a harness does right now, as its runner tells it.
//!
//! It is held in memory and nowhere else: what a tool works on can hold anything, and nothing that is stored is ever
//! deleted. After a new start of the server it goes on from there.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use factkeep_contract::{Key, Timestamp};
use factkeep_team::day_of;
use factkeep_team::shapes::{TellWork, Work, WorkStep};

/// So many steps of one agent are held.
const MOST: usize = 200;
/// So many characters of what a step works on.
const LONGEST: usize = 300;
/// So many come with one call.
pub(crate) const AT_ONCE: usize = 500;

/// By workspace and agent.
#[derive(Default)]
pub(crate) struct Works(Mutex<HashMap<(String, Key), Held>>);

/// The work of one agent, and the day that its tokens count for.
#[derive(Default)]
struct Held {
    work: Work,
    day: String,
}

fn short(text: &str, most: usize) -> String {
    let line: String = text.chars().map(|one| if one.is_control() { ' ' } else { one }).take(most).collect();
    if text.chars().nth(most).is_some() { line + "…" } else { line }
}

impl Works {
    /// Takes in what a runner told. The caller has checked that it speaks for this agent, and names the computer by the
    /// login.
    pub(crate) fn told(
        &self,
        workspace: &str,
        agent: &Key,
        told: TellWork,
        computer: Option<String>,
        now: Timestamp,
    ) {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Held { work, day } = all.entry((workspace.to_owned(), agent.clone())).or_default();
        let TellWork { runs, at, steps, uses } = told;
        if uses.is_some() {
            (work.uses, *day) = (uses, day_of(now));
        }
        if computer.is_some() {
            work.computer = computer;
        }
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

    pub(crate) fn of(&self, workspace: &str, agent: &Key, now: Timestamp) -> Work {
        let all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(held) = all.get(&(workspace.to_owned(), agent.clone())) else { return Work::default() };
        let mut work = held.work.clone();
        // Each day begins with none, also before the runner says so.
        if let Some(uses) = work.uses.as_mut().filter(|_| held.day != day_of(now)) {
            (uses.tokens, uses.spent, uses.failing) = (0, false, false);
        }
        work
    }
}

#[cfg(test)]
mod tests {
    use factkeep_team::shapes::{StepGoes, Uses};

    use super::*;

    fn step(id: usize, what: &str, is: StepGoes) -> WorkStep {
        WorkStep { id: id.to_string(), what: what.into(), is }
    }

    #[test]
    fn only_the_last_steps_are_held_and_a_later_word_says_how_one_ended() {
        let works = Works::default();
        let (agent, now) = (Key::parse("agents/builder").unwrap(), Timestamp::from_millis(0).unwrap());
        let tell =
            |at: &str, steps| TellWork { runs: true, at: Some(Key::parse(at).unwrap()), steps, uses: None };
        works.told("acme", &agent, tell("a", vec![step(1, "ls\nrm", StepGoes::Runs)]), None, now);
        works.told("acme", &agent, tell("a", vec![step(1, "", StepGoes::Failed)]), None, now);
        assert_eq!(works.of("acme", &agent, now).steps, [step(1, "ls rm", StepGoes::Failed)]);
        assert_eq!(works.of("other", &agent, now), Work::default(), "each space has its own");
        let many = (0..MOST + 5).map(|id| step(id, &"x".repeat(LONGEST + 9), StepGoes::Done)).collect();
        works.told("acme", &agent, tell("b", many), None, now);
        let steps = works.of("acme", &agent, now).steps;
        assert_eq!(
            (steps.len(), steps[0].id.as_str(), steps[0].what.chars().count()),
            (MOST, "5", LONGEST + 1)
        );
    }

    /// Scenario: bundle-pages: The server began anew
    #[test]
    fn tokens_are_unknown_until_they_are_told_and_end_with_the_day() {
        const DAY: i64 = 86_400_000;
        let works = Works::default();
        let at = |millis| Timestamp::from_millis(millis).unwrap();
        let agent = Key::parse("agents/builder").unwrap();
        assert_eq!(works.of("acme", &agent, at(0)).uses, None);
        let uses = Uses {
            tokens: 900,
            tokens_per_day: 1_000,
            spent: true,
            failing: true,
            minutes: 240,
            starts_per_day: 50,
            memory_mb: 2_048,
            disk_mb: 10_240,
            hosts: Vec::new(),
        };
        let tell = |uses| TellWork { runs: false, at: None, steps: Vec::new(), uses };
        works.told("acme", &agent, tell(Some(uses)), Some("Office".into()), at(0));
        works.told("acme", &agent, tell(None), None, at(DAY + 1));
        let told =
            |now| works.of("acme", &agent, at(now)).uses.map(|uses| (uses.tokens, uses.spent, uses.failing));
        assert_eq!((told(DAY - 1), told(DAY)), (Some((900, true, true)), Some((0, false, false))));
        assert_eq!(works.of("acme", &agent, at(0)).computer.as_deref(), Some("Office"));
    }
}
