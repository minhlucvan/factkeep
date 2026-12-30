use std::collections::BTreeMap;

use factkeep_contract::{Act, Artifact, Asks, CommitId, Dependency, Meant, Record, Review, Status, Version};

use crate::power::came_to_power;

/// Where a fact stands with the person who reviews it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// No decision on this version counts. If there is one on another version, that one is named.
    Waiting(Option<Version>),
    /// A person accepted this version.
    Approved,
    /// A person let work go on with this version, and it is not signed yet. Nobody approved it.
    LetOn,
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
/// rule. A decision goes with its page when that moves. In a place where agents work by what stands there, only an
/// approval counts that was given after the page came: see [`has_power`](crate::has_power).
pub fn standing<'a>(
    record: &Record,
    versions: &[Record],
    decisions: &'a [Record],
    trusted: impl Fn(&Record) -> bool,
) -> Stand<'a> {
    let fact = newest(record, versions);
    let about = |decision: &Record| decided(decision, fact).filter(|_| trusted(decision));
    let known = places_that_stand(decisions, fact, &trusted);
    let own = known.iter().rev().find(|(.., version)| *version == record.version);
    let Some(&(place, act, version)) = own.or_else(|| known.last()) else {
        let ignored = decisions.iter().filter(|one| about(one).is_none()).count();
        return Stand { standing: Standing::Waiting(None), decision: None, ignored };
    };
    let decision = &decisions[place];
    let standing = match act {
        _ if version != record.version => Standing::Waiting(Some(version)),
        Act::Refuse => Standing::Refused,
        _ if !counts(fact, decision.commit) || !holds(record, versions, decision.commit) => {
            Standing::Waiting(None)
        }
        Act::LetOn => Standing::LetOn,
        _ => Standing::Approved,
    };
    let ignored = decisions[place + 1..].iter().filter(|one| about(one).is_none()).count();
    Stand { standing, decision: Some(decision), ignored }
}

/// The version that knows where the fact stands and stood. Only the newest one names its addresses.
fn newest<'a>(record: &'a Record, versions: &'a [Record]) -> &'a Record {
    let last = versions
        .last()
        .filter(|last| (last.version, last.addresses.len()) >= (record.version, record.addresses.len()));
    last.unwrap_or(record)
}

/// The artifacts among all versions of a fact, for [`standing`] and the rules like it. The last one still knows where the
/// fact stands and stood. Without that, a yes from before a move would count in a place where it does not.
pub fn artifacts(versions: &[Record]) -> Vec<Record> {
    kept(versions, |record| Artifact::read(&record.fact).is_some())
}

pub(crate) fn kept(versions: &[Record], keep: impl Fn(&Record) -> bool) -> Vec<Record> {
    let mut kept: Vec<Record> = versions.iter().filter(|record| keep(record)).cloned().collect();
    if let (Some(last), Some(newest)) = (kept.last_mut(), versions.last()) {
        last.addresses.clone_from(&newest.addresses);
        last.before.clone_from(&newest.before);
    }
    kept
}

/// What a decision says about which version. `None` if it is a comment, or no decision about this fact.
fn decided(decision: &Record, of: &Record) -> Option<(Act, Version)> {
    let act = Review::read(&decision.fact)?.ok()?.act;
    let version = about(decision, of)?;
    (act != Act::Comment).then_some((act, version))
}

/// What people decided about a fact, the oldest first, with the version that each is about. A decision that whoever made it
/// took back is not there, and neither is the taking back. The rule and `trusted` are those of [`standing`].
pub fn that_stand<'a>(
    decisions: &'a [Record],
    newest: &Record,
    trusted: impl Fn(&Record) -> bool,
) -> Vec<(&'a Record, Act, Version)> {
    let stand = places_that_stand(decisions, newest, trusted);
    stand.into_iter().map(|(place, act, version)| (&decisions[place], act, version)).collect()
}

fn places_that_stand(
    decisions: &[Record],
    newest: &Record,
    trusted: impl Fn(&Record) -> bool,
) -> Vec<(usize, Act, Version)> {
    let mut stand: Vec<(usize, Act, Version)> = Vec::new();
    for (place, decision) in decisions.iter().enumerate().filter(|(_, one)| trusted(one)) {
        let Some((act, version)) = decided(decision, newest) else { continue };
        if act != Act::TakeBack {
            stand.push((place, act, version));
            continue;
        }
        let last = stand.iter().rposition(|(.., about)| *about == version);
        // Nobody takes back what somebody else said.
        let is_own = |at: &usize| decisions[stand[*at].0].by.person == decision.by.person;
        if let Some(last) = last.filter(is_own) {
            stand.remove(last);
        }
    }
    stand
}

/// The version of a fact that a decision or a comment is about, wherever the fact stood when someone wrote it. `newest` is
/// the newest version of the fact that is known. One above it is named too: someone knew more.
pub fn about(review: &Record, newest: &Record) -> Option<Version> {
    let is_later = |link: &&Dependency| link.key == *newest.now() && link.version > newest.version;
    let mut links = review.fact.rests_on.iter();
    links.find(|link| newest.meant_by(link) == Meant::This || is_later(link)).map(|link| link.version)
}

/// Whether a yes from this commit is one for the place where the fact stands now.
pub(crate) fn counts(newest: &Record, since: CommitId) -> bool {
    came_to_power(newest).is_none_or(|came| since > came)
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
    let Some(newest) = versions.last() else { return Approval::Never };
    let said = verdicts(versions, decisions, &trusted);
    let was_yes = |(decision, act, _): &(&Record, Act, Version)| {
        *act == Act::Approve && counts(newest, decision.commit)
    };
    let ever = || that_stand(decisions, newest, &trusted).iter().any(was_yes);
    // Whoever says yes to the question whether it may go has agreed too, however the yes was written.
    let goes = |fact| Artifact::is_trashed(fact) || Artifact::asks(fact) == Some(Asks::Trash);
    let is_trashed =
        |version: &Version| versions.iter().any(|record| record.version == *version && goes(&record.fact));
    match said.iter().rev().find(|(_, said)| said.0 == Act::Approve) {
        // A person agreed that it goes, and what they approved before must not come back by that.
        Some((version, _)) if is_trashed(version) => Approval::TakenBack,
        Some((version, _)) => Approval::Version(*version),
        None if ever() => Approval::TakenBack,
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
    let Some(newest) = versions.last() else { return BTreeMap::new() };
    let said = that_stand(decisions, newest, trusted).into_iter();
    let mut last: BTreeMap<Version, (Act, CommitId)> =
        said.map(|(decision, act, of)| (of, (act, decision.commit))).collect();
    let still = |version: &Version, said: (Act, CommitId)| {
        let record = versions.iter().find(|record| record.version == *version);
        record.is_some_and(|record| {
            !said.0.goes_on() || (counts(newest, said.1) && holds(record, versions, said.1))
        })
    };
    last.retain(|version, said| still(version, *said));
    last
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{after, decision, key, moved, record, time, written_at};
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

    /// Scenario: decide-today: A yes is taken back
    #[test]
    fn what_was_taken_back_was_never_said() {
        let versions = [record("report", 7, &[]), record("report", 9, &[])];
        let said = |version, act, about, by: &str| {
            let mut one = decision("report", version, act, about);
            one.by.person = Some(by.into());
            one
        };
        let yes = said(1, Act::Approve, 7, "ana");
        let all = [yes.clone(), said(2, Act::Approve, 9, "ana"), said(3, Act::TakeBack, 9, "ana")];
        let stands = |decisions: &[Record], place: usize| {
            standing(&versions[place], &versions, decisions, |_| true).standing
        };
        assert_eq!(stands(&all, 1), Standing::Waiting(Some(Version(7))));
        assert_eq!(stands(&all, 0), Standing::Approved);
        assert_eq!(approval(&versions, &all, |_| true), Approval::Version(Version(7)));
        assert_eq!(verdicts(&versions, &all, |_| true).keys().collect::<Vec<_>>(), [&Version(7)]);
        assert_eq!(stands(&all[..2], 1), Standing::Approved, "as of the day before it counts");

        // Without an older one, it is as if nobody had ever approved it.
        assert_eq!(approval(&versions, &all[1..], |_| true), Approval::Never);
        // Only the last one goes, and what was said about that version before it counts again.
        let no = [
            said(1, Act::Refuse, 9, "ana"),
            said(2, Act::Approve, 9, "ana"),
            said(3, Act::TakeBack, 9, "ana"),
        ];
        assert_eq!(stands(&no, 1), Standing::Refused);
        // Nobody takes back what another person said.
        let other = [yes, said(2, Act::TakeBack, 7, "bo")];
        assert_eq!(stands(&other, 0), Standing::Approved);
        let agents = |decision: &Record| decision.version.0 < 3;
        assert_eq!(standing(&versions[1], &versions, &all, agents).standing, Standing::Approved);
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

    /// A yes in the commit `commit`, whose link names the page as it was called then.
    fn yes(of: &str, about: u64, commit: u64) -> Record {
        let mut yes = decision(of, commit, Act::Approve, about);
        yes.commit = CommitId(commit);
        yes
    }

    /// Scenario: artifact-reviews: An approved page moves
    #[test]
    fn a_yes_goes_with_its_page() {
        let newest = moved(1, record("old/plan", 2, &[]), &[("plan", 2, 5), ("archive/plan", 2, 7)]);
        let history = [record("plan", 1, &[]), written_at("plan", newest.clone())];
        for said in [yes("plan", 2, 3), yes("archive/plan", 2, 6), yes("old/plan", 2, 8)] {
            let decisions = [said];
            assert_eq!(standing(&newest, &[], &decisions, |_| true).standing, Standing::Approved);
            for record in &history {
                let expected = if record.version.0 == 2 {
                    Standing::Approved
                } else {
                    Standing::Waiting(Some(Version(2)))
                };
                assert_eq!(standing(record, &history, &decisions, |_| true).standing, expected);
            }
            assert_eq!(approval(&history, &decisions, |_| true), Approval::Version(Version(2)));
            assert_eq!(verdicts(&history, &decisions, |_| true).len(), 1);
            assert_eq!(standing(&newest, &history, &decisions, |_| false).standing, Standing::Waiting(None));
        }
    }

    /// Scenario: artifact-reviews: A new page has the address
    #[test]
    fn a_yes_never_goes_to_the_page_that_came_after() {
        let mut new = after(record("plan", 3, &[]), 2, "plan", 2, 1);
        new.fact = record("plan", 2, &[]).fact;
        let old = [yes("plan", 1, 2), yes("plan", 2, 3)];
        let stand = standing(&new, std::slice::from_ref(&new), &old, |_| true);
        assert_eq!((stand.standing, stand.decision, stand.ignored), (Standing::Waiting(None), None, 2));
        assert_eq!(approval(std::slice::from_ref(&new), &old, |_| true), Approval::Never);
        assert!(verdicts(std::slice::from_ref(&new), &old, |_| true).is_empty());
        // Its own yes stands in the same place, and says nothing about the page that left.
        let both = [&old[..], &[yes("plan", 3, 9)]].concat();
        assert_eq!(standing(&new, &[], &both, |_| true).standing, Standing::Approved);
        let left = moved(1, record("archive/plan", 2, &[]), &[("plan", 2, 5)]);
        assert_eq!(standing(&left, &[], &both, |_| true).decision, Some(&both[1]));
        assert_eq!(standing(&left, &[], &both[2..], |_| true).decision, None);
    }

    /// Scenario: artifact-reviews: An agent copies a decision
    #[test]
    fn a_copied_decision_is_about_the_other_page() {
        let mut copy = yes("notes/a", 1, 3);
        copy.key = Review::decision_key(&key("handbook/b"));
        for page in [record("handbook/b", 1, &[]), moved(1, record("handbook/b", 1, &[]), &[("b", 1, 2)])] {
            let decisions = [copy.clone()];
            let stand = standing(&page, &[], &decisions, |_| true);
            assert_eq!((stand.standing, stand.decision), (Standing::Waiting(None), None));
        }
    }

    /// Scenario: artifact-reviews: An approved page moves into the handbook
    #[test]
    fn a_yes_from_before_does_not_count_in_a_place_with_power() {
        let page = |to: &str| {
            let mut newest = moved(1, record(to, 3, &[]), &[("notes/a", 3, 5)]);
            newest.fact.value = "no artifact any more".into();
            let mut first = record("notes/a", 2, &[]);
            first.fact.value = serde_json::json!({"_artifact": {"title": "A", "body": {"markdown": "x"}}});
            [first, written_at("notes/a", newest)]
        };
        let which = |to: &str, decisions: &[Record]| {
            let versions = page(to);
            let found = approval(&versions, decisions, |_| true);
            let short = artifacts(&versions);
            assert_eq!(short.len(), 1);
            assert_eq!(approval(&short, decisions, |_| true), found, "without the newest version");
            let stand = standing(&versions[0], &versions, decisions, |_| true).standing;
            assert_eq!(standing(&versions[0], &short, decisions, |_| true).standing, stand);
            assert_eq!(stand == Standing::Approved, found == Approval::Version(Version(2)));
            assert_eq!(verdicts(&short, decisions, |_| true).is_empty(), stand != Standing::Approved);
            found
        };
        let (before, with, later) = (yes("notes/a", 2, 4), yes("handbook/a", 2, 5), yes("handbook/a", 2, 6));
        assert_eq!(which("handbook/a", std::slice::from_ref(&before)), Approval::Never);
        assert_eq!(which("handbook/a", &[before.clone(), with]), Approval::Never);
        assert_eq!(which("handbook/a", &[before.clone(), later]), Approval::Version(Version(2)));
        // Scenario: artifact-reviews: A page leaves such a place
        assert_eq!(which("archive/a", &[before]), Approval::Version(Version(2)));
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
