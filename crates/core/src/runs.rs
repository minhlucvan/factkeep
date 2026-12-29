//! How far a run of a playbook is. None of it is stored: it follows from the tasks and from what people decided.

use std::collections::BTreeMap;

use factkeep_contract::{Act, Dependency, Holder, State, StepOf, Timestamp, Version};

use crate::{Turn, Verdicts, holds};

/// What a step stands by: of each artifact that it promised, the version it gave or the one it left as it was.
pub fn stands_by(step: &StepOf, outputs: &[Dependency]) -> Vec<Dependency> {
    let gave = outputs.iter().filter(|output| step.gives.contains(&output.key)).cloned();
    let stays = step.stays.iter().map(|one| Dependency::new(one.key.clone(), one.version));
    gave.chain(stays).collect()
}

/// What of a task a person must approve before it has passed: what a step stands by, or all that a task gave which needs
/// a yes itself. Nothing if none is needed.
pub fn needs_a_yes(step: Option<&StepOf>, needs_yes: bool, outputs: &[Dependency]) -> Vec<Dependency> {
    let mut all = step.filter(|step| step.needs_yes).map_or_else(Vec::new, |step| stands_by(step, outputs));
    if needs_yes {
        let more: Vec<_> = outputs.iter().filter(|one| !all.contains(one)).cloned().collect();
        all.extend(more);
    }
    all
}

/// Who must not do a step, each with the step that they worked on. It goes by the name, so another instance is the
/// same, and whoever gave a task back did a part of it. `tasks` are those of the same run.
pub fn barred<'a>(
    not_by: &[String],
    tasks: impl IntoIterator<Item = (&'a StepOf, &'a [Holder])>,
) -> BTreeMap<String, String> {
    let mut barred = BTreeMap::new();
    for (step, holders) in tasks.into_iter().filter(|(step, _)| not_by.contains(&step.name)) {
        for holder in holders {
            barred.entry(holder.by.clone()).or_insert_with(|| step.name.clone());
        }
    }
    barred
}

/// The version that a step passes on, if a person must approve what it gave: the newest one that a person approved or
/// let on, and that is not older than what it gave. A later version contains it. `None` if a person has yet to decide.
pub fn passed_on(gave: Version, said: &Verdicts) -> Option<Version> {
    said.range(gave..).rev().find(|(_, (act, _))| act.goes_on()).map(|(version, _)| *version)
}

/// Whether a step has begun, so that a no to what came before it is too late: someone holds it, or it gave something.
pub fn has_begun(state: &State, gave: bool, now: Timestamp) -> bool {
    match state {
        State::Done => true,
        State::Claimed(claim) if holds(claim.until, now) => true,
        _ => gave,
    }
}

/// Whether nothing is left to decide about what a step gave, although the next one waits for a yes: a person refused
/// the newest version, and approved none that counts.
pub fn is_stuck(gave: Version, newest: Version, said: &Verdicts) -> bool {
    let refused = said.get(&newest).is_some_and(|(act, _)| *act == Act::Refuse);
    refused && passed_on(gave, said).is_none()
}

/// How a task counts for one that comes after it. A step that a person skipped is as good as done, and one that waits
/// for a yes is not.
pub fn counts_as(state: &State, skipped: bool, undecided: bool) -> &State {
    match state {
        _ if skipped => &State::Done,
        State::Done if undecided => &State::Open,
        state => state,
    }
}

/// How far a step is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepStage {
    /// An agent can take it.
    Ready,
    /// Another step comes first, or another task holds what it gives.
    Blocked,
    /// An agent works on it.
    Claimed,
    /// It is done, and a person must approve what it gave.
    Undecided,
    /// Only a person can say how it goes on.
    Waiting,
    /// It is done, and approved where that is needed.
    Passed,
    /// A person skipped it.
    Skipped,
    /// It will not be done.
    Dropped,
}

/// Works out how far a step is, given its task and what is not decided.
pub fn step_stage(turn: &Turn, state: &State, skipped: bool, undecided: bool) -> StepStage {
    match turn {
        _ if skipped => StepStage::Skipped,
        Turn::Ready => StepStage::Ready,
        Turn::Blocked(_) => StepStage::Blocked,
        Turn::Held => StepStage::Claimed,
        Turn::Person(_) => StepStage::Waiting,
        Turn::Over if *state != State::Done => StepStage::Dropped,
        Turn::Over if undecided => StepStage::Undecided,
        Turn::Over => StepStage::Passed,
    }
}

/// How far a run is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStage {
    /// Some step is not passed yet.
    Going,
    /// Every step was passed.
    Kept,
    /// It came to its end, and a person skipped a step.
    Skipped,
    /// A person stopped it.
    Stopped,
}

/// Works out how far a run is.
pub fn run_stage(stopped: bool, steps: &[StepStage]) -> RunStage {
    if stopped {
        RunStage::Stopped
    } else if !steps.iter().all(|step| matches!(step, StepStage::Passed | StepStage::Skipped)) {
        RunStage::Going
    } else if steps.contains(&StepStage::Skipped) {
        RunStage::Skipped
    } else {
        RunStage::Kept
    }
}

/// How often a step was refused, and how long it waited for people.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StepRecord {
    /// The versions it gave that a person refused, and did not approve later.
    pub noes: usize,
    /// The versions that a person has decided about, if the step needs a yes.
    pub decided: usize,
    /// How long those waited, all together, in milliseconds.
    pub waited: i64,
}

impl StepRecord {
    /// Counts one version that a step gave. `written` is when each version came, and `decisions` holds what people
    /// decided about each version and when, the oldest first.
    pub fn count(
        &mut self,
        gave: Version,
        needs_yes: bool,
        said: &Verdicts,
        written: &BTreeMap<Version, Timestamp>,
        decisions: &[(Version, Timestamp)],
    ) {
        self.noes += usize::from(said.get(&gave).is_some_and(|(act, _)| *act == Act::Refuse));
        let decided = decisions.iter().find(|(version, _)| *version >= gave);
        if let (true, Some((_, at)), Some(since)) = (needs_yes, decided, written.get(&gave)) {
            self.decided += 1;
            self.waited += (at.as_millis() - since.as_millis()).max(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{Claim, CommitId};

    use super::*;
    use crate::testing::time;

    #[test]
    fn a_step_begins_with_a_claim_that_holds_or_with_a_result() {
        let claimed = |until| {
            State::Claimed(Claim {
                by: "a".into(),
                instance: "1".into(),
                agent: None,
                until: time(until),
                claim: None,
                words: None,
            })
        };
        assert!(has_begun(&claimed(11), false, time(10)));
        assert!(!has_begun(&claimed(10), false, time(10)), "it ran out");
        assert!(has_begun(&claimed(10), true, time(10)), "it gave something");
        assert!(has_begun(&State::Done, false, time(10)));
        assert!(!has_begun(&State::Open, false, time(10)));
    }

    #[test]
    fn a_step_is_stuck_when_nobody_is_asked_any_more() {
        let stuck = |newest, all: &[(u64, Act)]| is_stuck(Version(2), Version(newest), &said(all));
        assert!(stuck(2, &[(2, Act::Refuse)]));
        assert!(stuck(3, &[(3, Act::Refuse)]), "a later one was refused, and nobody sees the first");
        assert!(!stuck(3, &[(2, Act::Refuse)]), "the later one waits for a person");
        assert!(!stuck(3, &[(2, Act::Approve), (3, Act::Refuse)]), "it goes on");
        assert!(!stuck(2, &[]));
    }

    fn said(all: &[(u64, Act)]) -> Verdicts {
        all.iter().map(|(version, act)| (Version(*version), (*act, CommitId(1)))).collect()
    }

    #[test]
    fn a_later_version_that_was_approved_passes_too() {
        let passed = |all: &[(u64, Act)]| passed_on(Version(6), &said(all)).map(|version| version.0);
        assert_eq!(passed(&[]), None);
        assert_eq!(passed(&[(5, Act::Approve)]), None, "an older one does not contain it");
        assert_eq!(passed(&[(6, Act::Approve)]), Some(6));
        assert_eq!(passed(&[(7, Act::Approve)]), Some(7));
        assert_eq!(passed(&[(6, Act::Approve), (7, Act::Approve)]), Some(7));
        assert_eq!(passed(&[(6, Act::Refuse)]), None);
        assert_eq!(passed(&[(6, Act::Approve), (7, Act::Refuse)]), Some(6), "a no is about its own version");
    }

    #[test]
    fn a_step_that_waits_for_a_yes_is_not_done_for_the_next() {
        assert_eq!(counts_as(&State::Done, false, false), &State::Done);
        assert_eq!(counts_as(&State::Done, false, true), &State::Open);
        assert_eq!(counts_as(&State::Done, true, true), &State::Done);
        let dropped = State::Dropped("Nobody asked for it".into());
        assert_eq!(counts_as(&dropped, false, false), &dropped);
        assert_eq!(counts_as(&dropped, true, false), &State::Done);
        assert_eq!(counts_as(&State::Open, false, true), &State::Open);
    }

    #[test]
    fn a_step_is_as_far_as_its_task_and_the_decisions_say() {
        let stage = |turn: &Turn, state: &State, undecided| step_stage(turn, state, false, undecided);
        assert_eq!(stage(&Turn::Ready, &State::Open, false), StepStage::Ready);
        assert_eq!(stage(&Turn::Blocked(Vec::new()), &State::Open, false), StepStage::Blocked);
        assert_eq!(stage(&Turn::Held, &State::Open, false), StepStage::Claimed);
        assert_eq!(stage(&Turn::Person(String::new()), &State::Open, false), StepStage::Waiting);
        assert_eq!(stage(&Turn::Over, &State::Done, true), StepStage::Undecided);
        assert_eq!(stage(&Turn::Over, &State::Done, false), StepStage::Passed);
        let dropped = State::Dropped(String::new());
        assert_eq!(stage(&Turn::Over, &dropped, false), StepStage::Dropped);
        assert_eq!(step_stage(&Turn::Over, &dropped, true, false), StepStage::Skipped);
    }

    #[test]
    fn a_run_ends_with_its_last_step() {
        use StepStage::{Dropped, Passed, Skipped, Undecided};
        assert_eq!(run_stage(false, &[Passed, Passed]), RunStage::Kept);
        assert_eq!(run_stage(false, &[Passed, Skipped]), RunStage::Skipped);
        assert_eq!(run_stage(true, &[Passed, Passed]), RunStage::Stopped);
        for open in [Undecided, Dropped, StepStage::Ready, StepStage::Waiting] {
            assert_eq!(run_stage(false, &[Skipped, open]), RunStage::Going);
        }
    }

    #[test]
    fn a_no_that_was_taken_back_is_not_counted() {
        let written = BTreeMap::from([(Version(1), time(10)), (Version(2), time(50))]);
        let decisions = [(Version(1), time(30)), (Version(2), time(55)), (Version(1), time(90))];
        let count = |said: &Verdicts, needs_yes| {
            let mut record = StepRecord::default();
            for version in 1..=2 {
                record.count(Version(version), needs_yes, said, &written, &decisions);
            }
            record
        };
        let refused = said(&[(1, Act::Refuse), (2, Act::Approve)]);
        assert_eq!(count(&refused, true), StepRecord { noes: 1, decided: 2, waited: 25 });
        assert_eq!(count(&refused, false), StepRecord { noes: 1, decided: 0, waited: 0 });
        let taken_back = said(&[(1, Act::Approve), (2, Act::Approve)]);
        assert_eq!(count(&taken_back, true), StepRecord { noes: 0, decided: 2, waited: 25 });
    }

    #[test]
    fn a_decision_about_a_later_version_ends_the_waiting() {
        let written = BTreeMap::from([(Version(6), time(10)), (Version(7), time(40))]);
        let mut record = StepRecord::default();
        record.count(Version(6), true, &said(&[(7, Act::Approve)]), &written, &[(Version(7), time(60))]);
        assert_eq!(record, StepRecord { noes: 0, decided: 1, waited: 50 });
        let mut open = StepRecord::default();
        open.count(Version(6), true, &said(&[]), &written, &[(Version(5), time(60))]);
        assert_eq!(open, StepRecord::default(), "nobody has decided");
    }
}
