use std::collections::BTreeMap;

use factkeep_contract::{Act, Artifact, CommitId, Key, Record, Review, Status, Version};

/// Where a fact stands with the person who reviews it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// No decision on this version counts. If there is one on another version, that one is named.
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
/// right, so do not pass a function that is always true.
///
/// Each version has its own decision, and one about another version does not change it. [`approval`] follows the same
/// rule.
pub fn standing<'a>(
    record: &Record,
    versions: &[Record],
    decisions: &'a [Record],
    trusted: impl Fn(&Record) -> bool,
) -> Stand<'a> {
    let about = |decision: &Record| decided(decision, &record.key).filter(|_| trusted(decision));
    let known = || {
        let all = decisions.iter().enumerate().rev();
        all.filter_map(|(place, one)| about(one).map(|(act, version)| (place, act, version)))
    };
    let own = known().find(|(.., version)| *version == record.version);
    let Some((place, act, version)) = own.or_else(|| known().next()) else {
        return Stand { standing: Standing::Waiting(None), decision: None, ignored: decisions.len() };
    };
    let decision = &decisions[place];
    let standing = match act {
        _ if version != record.version => Standing::Waiting(Some(version)),
        Act::Refuse => Standing::Refused,
        _ if holds(record, versions, decision.commit) => Standing::Approved,
        _ => Standing::Waiting(None),
    };
    let ignored = decisions[place + 1..].iter().filter(|one| about(one).is_none()).count();
    Stand { standing, decision: Some(decision), ignored }
}

/// What a decision says about which version. `None` if it is a comment, or no decision about this fact.
fn decided(decision: &Record, of: &Key) -> Option<(Act, Version)> {
    let act = Review::read(&decision.fact)?.ok()?.act;
    let version = Review::version_of(decision, of)?;
    (act != Act::Comment).then_some((act, version))
}

/// Whether an approval from this commit still counts. It ends if a later version with the same value is `wrong` or
/// `superseded`.
fn holds(record: &Record, versions: &[Record], since: CommitId) -> bool {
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
    /// Some were approved, and a person took back all of them, or agreed that it goes to the trash.
    TakenBack,
}

/// Finds the newest approved version, given every version and every decision, oldest first. The rule and `trusted` are
/// those of [`standing`].
pub fn approval(versions: &[Record], decisions: &[Record], trusted: impl Fn(&Record) -> bool) -> Approval {
    let Some(key) = versions.first().map(|record| &record.key) else { return Approval::Never };
    let said = verdicts(versions, decisions, &trusted);
    let ever = |decision: &Record| {
        trusted(decision) && decided(decision, key).is_some_and(|(act, _)| act == Act::Approve)
    };
    let is_trashed = |version: &Version| {
        versions.iter().any(|record| record.version == *version && Artifact::is_trashed(&record.fact))
    };
    match said.iter().rev().find(|(_, said)| said.0 == Act::Approve) {
        // A person agreed that it goes, and what they approved before must not come back by that.
        Some((version, _)) if is_trashed(version) => Approval::TakenBack,
        Some((version, _)) => Approval::Version(*version),
        None if decisions.iter().any(ever) => Approval::TakenBack,
        None => Approval::Never,
    }
}

/// Whether this person gave the approval that counts and also wrote every version after it. Then nobody has to ask them
/// to look again. It approves nothing: the newest version still waits for a yes. The rule and `trusted` are those of
/// [`standing`]. `brought` tells what a program carried in, also under the name of this person.
pub fn is_all_their_own(
    versions: &[Record],
    decisions: &[Record],
    trusted: impl Fn(&Record) -> bool,
    brought: impl Fn(Version) -> bool,
    name: &str,
) -> bool {
    let said = verdicts(versions, decisions, &trusted);
    let Approval::Version(approved) = approval(versions, decisions, &trusted) else { return false };
    let commit = said.get(&approved).map(|(_, commit)| *commit);
    let is_theirs = |record: &Record| record.by.agent.is_none() && record.by.person.as_deref() == Some(name);
    let mut since = versions.iter().filter(|record| record.version > approved).peekable();
    since.peek().is_some()
        && since.all(|record| is_theirs(record) && !brought(record.version))
        && decisions.iter().any(|one| Some(one.commit) == commit && is_theirs(one))
}

/// Whether a person made a decision. On a server the key proves the name, and the role lets nobody else decide.
pub fn by_a_person(record: &Record) -> bool {
    record.by.person.is_some() && record.by.agent.is_none()
}

/// What a person said last about each version, and in which commit. A version that nobody decided about, or whose
/// approval no longer counts, is left out. The rule and `trusted` are those of [`standing`].
pub fn verdicts(
    versions: &[Record],
    decisions: &[Record],
    trusted: impl Fn(&Record) -> bool,
) -> BTreeMap<Version, (Act, CommitId)> {
    let Some(key) = versions.first().map(|record| &record.key) else { return BTreeMap::new() };
    let said = decisions.iter().filter(|decision| trusted(decision));
    let mut last: BTreeMap<Version, (Act, CommitId)> = said
        .filter_map(|decision| decided(decision, key).map(|(act, of)| (of, (act, decision.commit))))
        .collect();
    let counts = |version: &Version, said: (Act, CommitId)| {
        let record = versions.iter().find(|record| record.version == *version);
        record.is_some_and(|record| said.0 != Act::Approve || holds(record, versions, said.1))
    };
    last.retain(|version, said| counts(version, *said));
    last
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
        let stand = standing(&record("report", 2, &[]), &[], &decisions, |_| true);
        assert_eq!((stand.standing, stand.ignored), (Standing::Approved, 0));
        assert_eq!(stand.decision, decisions.last());
        let stand = standing(&record("report", 2, &[]), &[], &[], |_| true);
        assert_eq!(stand.standing, Standing::Waiting(None));
    }

    /// Scenario: artifact-reviews: An approved artifact gets a new version
    #[test]
    fn a_new_version_waits_again() {
        let decisions = [decision("report", 1, Act::Approve, 1)];
        let stand = standing(&record("report", 2, &[]), &[], &decisions, |_| true);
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
        let stand = standing(&record("report", 1, &[]), &[], &decisions, |decision| decision.version.0 < 3);
        assert_eq!((stand.standing, stand.ignored), (Standing::Refused, 2));
        assert_eq!(stand.decision, Some(&decisions[1]));
        let none = standing(&record("report", 1, &[]), &[], &decisions, |_| false);
        assert_eq!((none.standing, none.decision, none.ignored), (Standing::Waiting(None), None, 4));
    }

    /// Scenario: trash: An approved page goes to the trash
    #[test]
    fn what_a_person_let_go_to_the_trash_counts_no_more() {
        let page = |version: u64, trashed: bool| {
            let mut one = record("report", version, &[]);
            one.fact.value = serde_json::json!({"_artifact": {"title": "R", "body": {"markdown": "x"}, "trashed": trashed}});
            one
        };
        let versions = [page(1, false), page(2, true)];
        let yes = |version| decision("report", version, Act::Approve, version);
        assert_eq!(
            approval(&versions, &[yes(1)], |_| true),
            Approval::Version(Version(1)),
            "nobody agreed yet"
        );
        let both = [yes(1), yes(2)];
        assert_eq!(approval(&versions, &both, |_| true), Approval::TakenBack);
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
            assert_eq!(approval(versions, &decisions, |_| true), expected, "{decisions:?}");
            assert_eq!(approval(versions, &decisions, |_| false), Approval::Never);
            // Both must give the same answer for every version.
            let stands =
                |one: &&Record| standing(one, versions, &decisions, |_| true).standing == Standing::Approved;
            let newest = versions.iter().rev().find(stands).map(|one| Approval::Version(one.version));
            assert_eq!(
                newest,
                Some(expected).filter(|one| matches!(one, Approval::Version(_))),
                "{decisions:?}"
            );
        }
        assert_eq!(approval(&[], &said(&[(1, yes, 3)]), |_| true), Approval::Never);
    }

    /// Scenario: artifact-reviews: A decision about an older version comes later
    #[test]
    fn each_version_has_its_own_decision() {
        let versions = [record("report", 1, &[]), record("report", 2, &[]), record("report", 3, &[])];
        let decisions = [decision("report", 1, Act::Approve, 2), decision("report", 2, Act::Refuse, 1)];
        let stand = |n: usize| standing(&versions[n], &versions, &decisions, |_| true);
        assert_eq!((stand(0).standing, stand(0).decision), (Standing::Refused, Some(&decisions[1])));
        assert_eq!((stand(1).standing, stand(1).decision), (Standing::Approved, Some(&decisions[0])));
        assert_eq!(
            (stand(2).standing, stand(2).decision),
            (Standing::Waiting(Some(Version(1))), Some(&decisions[1]))
        );
        assert_eq!([0, 1, 2].map(|n| stand(n).ignored), [0, 0, 0]);
        let first = standing(&versions[1], &versions, &decisions, |decision| decision.version.0 == 1);
        assert_eq!((first.standing, first.ignored), (Standing::Approved, 1));
    }

    #[test]
    fn a_decision_must_be_a_decision_about_this_fact() {
        let mut other = decision("other", 1, Act::Approve, 1);
        other.key = Review::decision_key(&key("report"));
        let comment = decision("report", 1, Act::Comment, 1);
        for strange in [other, comment, record("sys/reviews/report/decision", 1, &[("report", 1)])] {
            let decisions = [strange];
            let stand = standing(&record("report", 1, &[]), &[], &decisions, |_| true);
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
