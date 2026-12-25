use std::collections::BTreeMap;

use factkeep_contract::{Act, CommitId, Key, Record, Review, Status, Version};

/// Where a fact stands with the person who reviews it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// Nobody has decided on this version. An earlier decision is named if there is one.
    Waiting(Option<Version>),
    /// A person accepted this version.
    Approved,
    /// A person asked for a better version.
    Refused,
}

/// Where a fact stands, and why.
///
/// This knows only the fact and its decisions. It does not say whether the facts underneath still hold, or whether they
/// can be read at all. Whoever shows or uses a standing must look at both too: an approved artifact with a source that
/// nobody can read is not known to hold. The review app gives the second as `unchecked`, beside `standing`.
#[derive(Clone, Debug, PartialEq)]
pub struct Stand<'a> {
    /// The result.
    pub standing: Standing,
    /// The newest trusted decision on this version, or else on another one.
    pub decision: Option<&'a Record>,
    /// How many later decisions could not be trusted and were ignored.
    pub ignored: usize,
}

/// Works out where a record stands, given every version of it and of its decision, oldest first.
///
/// `trusted` says whether a person really made a decision. Anyone who can write facts can write one that looks
/// right, so do not pass a function that is always true. `accepts` says whether writing a version already approved
/// it, because only who may approve could write it so. Where anyone can write any status, it is always false.
///
/// A decision about a version counts more than how it was written, and decisions about others do not change it.
/// [`approval`] follows the same rule.
pub fn standing<'a>(
    record: &Record,
    versions: &[Record],
    decisions: &'a [Record],
    trusted: impl Fn(&Record) -> bool,
    accepts: impl Fn(&Record) -> bool,
) -> Stand<'a> {
    let about = |decision: &Record| decided(decision, &record.key).filter(|_| trusted(decision));
    let find = |wanted: &dyn Fn(Version) -> bool| {
        let known = decisions.iter().enumerate().rev();
        known.into_iter().find_map(|(place, decision)| {
            about(decision)
                .filter(|(_, version)| wanted(*version))
                .map(|(act, version)| (place, act, version))
        })
    };
    let own = find(&|version| version == record.version);
    let shown = own.or_else(|| find(&|_| true));
    let ignored =
        decisions.iter().skip(shown.map_or(0, |(place, ..)| place + 1)).filter(|one| about(one).is_none());
    let earlier = versions.iter().filter(|one| one.version < record.version && accepts(one));
    let earlier = earlier.map(|one| one.version).max();
    let decision = own.map(|(place, act, _)| (act, decisions[place].commit));
    let standing = match decision {
        Some((Act::Refuse, _)) => Standing::Refused,
        _ if approved(record, versions, decision, &accepts) => Standing::Approved,
        _ => Standing::Waiting(
            earlier.max(shown.map(|(.., version)| version).filter(|one| *one != record.version)),
        ),
    };
    Stand { standing, decision: shown.map(|(place, ..)| &decisions[place]), ignored: ignored.count() }
}

/// What a decision says about which version. `None` if it is a comment, or no decision about this fact.
fn decided(decision: &Record, of: &Key) -> Option<(Act, Version)> {
    let act = Review::read(&decision.fact)?.ok()?.act;
    let version = Review::version_of(decision, of)?;
    (act != Act::Comment).then_some((act, version))
}

/// Whether a version is approved, given the last decision about it. An approval ends if a later version with the same
/// value is `wrong` or `superseded`.
fn approved(
    record: &Record,
    versions: &[Record],
    decision: Option<(Act, CommitId)>,
    accepts: impl Fn(&Record) -> bool,
) -> bool {
    let since = match decision {
        Some((Act::Approve, commit)) => commit,
        None if accepts(record) => record.commit,
        _ => return false,
    };
    !versions.iter().any(|later| {
        later.commit > since
            && matches!(later.fact.status, Status::Wrong | Status::Superseded)
            && later.fact.value == record.fact.value
    })
}

/// Which version of something a person has approved, such as the agent that works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Approval {
    /// No version was ever approved.
    Never,
    /// The newest version whose approval still counts.
    Version(Version),
    /// Some were approved, and a person took back all of them.
    TakenBack,
}

/// Finds the newest approved version, given every version and every decision, oldest first. The rule and the functions
/// are those of [`standing`].
pub fn approval(
    versions: &[Record],
    decisions: &[Record],
    trusted: impl Fn(&Record) -> bool,
    accepts: impl Fn(&Record) -> bool,
) -> Approval {
    let Some(key) = versions.first().map(|record| &record.key) else { return Approval::Never };
    let mut last: BTreeMap<Version, (Act, CommitId)> = BTreeMap::new();
    let mut ever = versions.iter().any(&accepts);
    for decision in decisions.iter().filter(|decision| trusted(decision)) {
        if let Some((act, version)) = decided(decision, key) {
            ever |= act == Act::Approve;
            last.insert(version, (act, decision.commit));
        }
    }
    let holds = |record: &&Record| approved(record, versions, last.get(&record.version).copied(), &accepts);
    match versions.iter().rev().find(holds) {
        Some(record) => Approval::Version(record.version),
        None if ever => Approval::TakenBack,
        None => Approval::Never,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{decision, key, record, time};
    use crate::{Reason, review, stale};

    /// Scenario: artifact-reviews: A version is approved
    #[test]
    fn an_approval_counts_for_its_version() {
        let decisions = [decision("report", 1, Act::Approve, 2)];
        let stand = standing(&record("report", 2, &[]), &[], &decisions, |_| true, |_| false);
        assert_eq!((stand.standing, stand.ignored), (Standing::Approved, 0));
        assert_eq!(stand.decision, decisions.last());
        let stand = standing(&record("report", 2, &[]), &[], &[], |_| true, |_| false);
        assert_eq!(stand.standing, Standing::Waiting(None));
    }

    /// Scenario: artifact-reviews: An approved artifact gets a new version
    #[test]
    fn a_new_version_waits_again() {
        let decisions = [decision("report", 1, Act::Approve, 1)];
        let stand = standing(&record("report", 2, &[]), &[], &decisions, |_| true, |_| false);
        assert_eq!(stand.standing, Standing::Waiting(Some(Version(1))));
    }

    /// Scenario: artifact-reviews: A source of an approved artifact moves
    #[test]
    fn a_moved_source_reaches_the_approval() {
        let approval = decision("report", 1, Act::Approve, 1);
        let latest = [record("spend", 2, &[]), record("report", 1, &[("spend", 1)]), approval.clone()];
        assert_eq!(stale(&latest).into_iter().collect::<Vec<_>>(), [key("report"), approval.key]);
    }

    /// Scenario: artifact-reviews: An agent writes its own approval
    #[test]
    fn an_untrusted_decision_is_ignored() {
        let decisions = [
            decision("report", 1, Act::Approve, 1),
            decision("report", 2, Act::Refuse, 1),
            decision("report", 3, Act::Approve, 1),
            decision("report", 4, Act::Approve, 1),
        ];
        let stand = standing(
            &record("report", 1, &[]),
            &[],
            &decisions,
            |decision| decision.version.0 < 3,
            |_| false,
        );
        assert_eq!((stand.standing, stand.ignored), (Standing::Refused, 2));
        assert_eq!(stand.decision, Some(&decisions[1]));
        let none = standing(&record("report", 1, &[]), &[], &decisions, |_| false, |_| false);
        assert_eq!((none.standing, none.decision, none.ignored), (Standing::Waiting(None), None, 4));
    }

    #[test]
    fn the_newest_approval_that_still_counts() {
        let at = |mut record: Record, commit| {
            record.commit = CommitId(commit);
            record
        };
        let version = |number, commit| {
            let mut record = at(record("a", number, &[]), commit);
            record.fact.value = format!("text {}", number.min(2)).into();
            record
        };
        let mut wrong = version(3, 9);
        wrong.fact.status = Status::Wrong;
        let two = [version(1, 1), version(2, 2)];
        let three = [version(1, 1), version(2, 2), wrong];
        let said = |all: &[(u64, Act, u64)]| -> Vec<Record> {
            let one = |(n, (about, act, commit)): (usize, &(u64, Act, u64))| {
                at(decision("a", n as u64 + 1, *act, *about), *commit)
            };
            all.iter().enumerate().map(one).collect()
        };
        let (yes, no) = (Act::Approve, Act::Refuse);
        let is = |number| Approval::Version(Version(number));
        for (versions, decisions, expected) in [
            (&two[..], said(&[]), Approval::Never),
            (&two, said(&[(2, no, 3)]), Approval::Never),
            (&two, said(&[(1, yes, 3)]), is(1)),
            (&two, said(&[(2, yes, 3), (1, yes, 4)]), is(2)),
            (&two, said(&[(1, yes, 3), (2, yes, 4), (2, no, 5)]), is(1)),
            (&two, said(&[(1, yes, 3), (1, no, 4)]), Approval::TakenBack),
            (&two, said(&[(1, yes, 3), (1, Act::Comment, 4)]), is(1)),
            (&three, said(&[(1, yes, 3), (2, yes, 4)]), is(1)),
            (&three, said(&[(2, yes, 4)]), Approval::TakenBack),
            (&three, said(&[(2, yes, 10)]), is(2)),
        ] {
            assert_eq!(approval(versions, &decisions, |_| true, |_| false), expected, "{decisions:?}");
            assert_eq!(approval(versions, &decisions, |_| false, |_| false), Approval::Never);
        }
        assert_eq!(approval(&[], &said(&[(1, yes, 3)]), |_| true, |_| true), Approval::Never);
    }

    /// Scenario: artifact-reviews: A decision about an older version comes later
    #[test]
    fn each_version_has_its_own_decision() {
        let decisions = [decision("report", 1, Act::Approve, 2), decision("report", 2, Act::Refuse, 1)];
        let versions = [record("report", 1, &[]), record("report", 2, &[])];
        let stand = |n: usize| standing(&versions[n], &versions, &decisions, |_| true, |_| false);
        assert_eq!((stand(1).standing, stand(1).decision), (Standing::Approved, Some(&decisions[0])));
        assert_eq!((stand(0).standing, stand(0).decision), (Standing::Refused, Some(&decisions[1])));
        assert_eq!(approval(&versions, &decisions, |_| true, |_| false), Approval::Version(Version(2)));
    }

    /// Scenario: agent-tasks: A person refuses what a person wrote
    #[test]
    fn who_may_approve_approves_by_writing() {
        let versions = [record("report", 1, &[]), record("report", 2, &[]), record("report", 3, &[])];
        let says = |decisions: &[Record], accepted: &[u64]| {
            let accepts = |record: &Record| accepted.contains(&record.version.0);
            let stand = |n: usize| standing(&versions[n], &versions, decisions, |_| true, accepts).standing;
            // Both must give the same answer for every version.
            let newest = (0..3).rev().find(|&n| stand(n) == Standing::Approved).map(|n| versions[n].version);
            let approval = approval(&versions, decisions, |_| true, accepts);
            assert_eq!(matches!(approval, Approval::Version(_)), newest.is_some());
            assert!(newest.is_none_or(|version| approval == Approval::Version(version)));
            (stand(2), approval)
        };
        let is = |number| Approval::Version(Version(number));
        let waits = |number| Standing::Waiting(Some(Version(number)));
        let refused = |about| [decision("report", 1, Act::Refuse, about)];
        assert_eq!(says(&[], &[2]), (waits(2), is(2)));
        assert_eq!(says(&[], &[2, 3]), (Standing::Approved, is(3)));
        assert_eq!(says(&refused(3), &[2, 3]), (Standing::Refused, is(2)));
        assert_eq!(says(&refused(1), &[1, 3]), (Standing::Approved, is(3)));
        assert_eq!(says(&refused(2), &[2]), (waits(2), Approval::TakenBack));
        assert_eq!(says(&[decision("report", 1, Act::Approve, 1)], &[]), (waits(1), is(1)));
    }

    #[test]
    fn a_decision_must_be_a_decision_about_this_fact() {
        let mut other = decision("other", 1, Act::Approve, 1);
        other.key = Review::decision_key(&key("report"));
        let comment = decision("report", 1, Act::Comment, 1);
        for strange in [other, comment, record("sys/reviews/report/decision", 1, &[("report", 1)])] {
            let decisions = [strange];
            let stand = standing(&record("report", 1, &[]), &[], &decisions, |_| true, |_| false);
            assert_eq!((stand.standing, stand.ignored), (Standing::Waiting(None), 1));
        }
    }

    /// Scenario: artifact-reviews: A person refused with a comment
    #[test]
    fn agents_find_open_reviews_in_the_list() {
        let comment = |number, status| {
            let mut comment = decision("report", 1, Act::Comment, 1);
            comment.key = Review::comment_key(&key("report"), number);
            comment.fact.status = status;
            comment
        };
        let latest = [
            record("report", 1, &[]),
            decision("report", 1, Act::Refuse, 1),
            comment(1, Status::Proposed),
            comment(2, Status::Superseded),
        ];
        let found: Vec<_> =
            review(&latest, time(1)).into_iter().filter(|finding| finding.key != key("report")).collect();
        let seen: Vec<_> =
            found.iter().map(|finding| (finding.key.as_str(), finding.reasons.as_slice())).collect();
        assert_eq!(
            seen,
            [
                ("sys/reviews/report/c1", [Reason::Proposed].as_slice()),
                ("sys/reviews/report/decision", [Reason::Disputed].as_slice()),
            ]
        );
    }
}
