//! Who gets a playbook with a task, in which order, and how it did so far.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Act, CommitId, Key, Playbook, Version};

/// How many playbooks come with one task.
pub const MOST_PLAYBOOKS: usize = 5;
/// After so many judged uses in a row that did not help, a playbook is given to nobody.
pub const FADES_AFTER: usize = 5;

/// What a person said last about each version, and in which commit. [`verdicts`](crate::verdicts) works it out.
pub type Verdicts = BTreeMap<Version, (Act, CommitId)>;

/// The folders whose playbooks come with a task: that of the workspace, that of each scope above, and its own.
pub fn playbook_places(scope: Option<&Key>) -> Vec<Key> {
    let scope = scope.map(Key::as_str).unwrap_or_default();
    let ends = scope.match_indices('/').map(|(end, _)| end);
    let ends = ends.chain((!scope.is_empty()).then_some(scope.len()));
    let above = ends.filter_map(|end| Key::parse(&scope[..end]).ok());
    std::iter::once(Playbook::place(None)).chain(above.map(|scope| Playbook::place(Some(&scope)))).collect()
}

/// Which version of a playbook a reader gets, and whether a person approved it. The versions come oldest first, each
/// with whether the reader wrote it.
///
/// Every reader gets the newest approved version. Who wrote a newer one that no person decided about gets that. But a
/// refusal also ends what was proposed before it, because its writer had replaced that.
pub fn version_for(versions: &[(Version, bool)], verdicts: &Verdicts) -> Option<(Version, bool)> {
    let last = |act| verdicts.iter().rev().find(|(_, said)| said.0 == act).map(|(version, _)| *version);
    let (approved, refused) = (last(Act::Approve), last(Act::Refuse));
    let own = versions.iter().rev().find(|(version, is_own)| {
        *is_own && Some(*version) > approved.max(refused) && !verdicts.contains_key(version)
    });
    own.map(|(version, _)| (*version, false)).or(approved.map(|version| (version, true)))
}

/// How one task that used a playbook ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Whether a person approved a result and refused none.
    pub helped: bool,
    /// The decision that says so.
    pub at: CommitId,
}

/// How a task ended, given what a person said last about each of its results. `None` as long as nobody decided.
pub fn outcome(said: impl IntoIterator<Item = (Act, CommitId)>) -> Option<Outcome> {
    let mut last = BTreeMap::new();
    for (act, at) in said {
        let last = last.entry(act == Act::Approve).or_insert(at);
        *last = at.max(*last);
    }
    // `false` comes first, and one refused result counts more than all approved ones.
    last.into_iter().next().map(|(helped, at)| Outcome { helped, at })
}

/// Whether a playbook no longer helps: its last uses, judged since a person last approved it, all did not help.
pub fn fades(uses: &[Outcome], verdicts: &Verdicts) -> bool {
    let approved = verdicts.values().filter(|said| said.0 == Act::Approve).map(|said| said.1).max();
    let mut since: Vec<_> = uses.iter().filter(|one| Some(one.at) > approved).collect();
    since.sort_by_key(|one| Reverse(one.at));
    since.len() >= FADES_AFTER && since[..FADES_AFTER].iter().all(|one| !one.helped)
}

/// A playbook that fits a task.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fitting {
    /// Where it is.
    pub key: Key,
    /// Whether the version was approved.
    pub approved: bool,
    /// How many words it shares with the task.
    pub shared: usize,
    /// How many uses helped.
    pub helped: usize,
    /// How many were judged.
    pub judged: usize,
}

impl Fitting {
    /// Smaller comes first: an approved one, then one with more words of the task, then one that helped more often
    /// than not, then by key.
    pub fn place(&self) -> impl Ord + use<> {
        let failed = self.judged - self.helped;
        // Never below zero: one is judged less than `usize::MAX` times.
        let record = (self.helped + (usize::MAX / 2)) - failed;
        (Reverse(self.approved), Reverse(self.shared), Reverse(record), self.key.clone())
    }
}

/// The words of a text, without regard to case. Words of one or two letters say too little.
pub fn words(text: &str) -> BTreeSet<String> {
    let all = text.split(|c: char| !c.is_alphanumeric()).filter(|word| word.chars().count() > 2);
    all.map(str::to_lowercase).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::key;

    fn said(all: &[(u64, Act, u64)]) -> Verdicts {
        all.iter().map(|(version, act, at)| (Version(*version), (*act, CommitId(*at)))).collect()
    }

    #[test]
    fn places_go_from_the_workspace_down() {
        let names = |scope: Option<&str>| -> Vec<String> {
            playbook_places(scope.map(key).as_ref()).iter().map(Key::to_string).collect()
        };
        assert_eq!(names(None), ["playbooks"]);
        assert_eq!(
            names(Some("prices/energy")),
            ["playbooks", "prices/playbooks", "prices/energy/playbooks"]
        );
    }

    /// Scenario: playbooks: A better version waits
    #[test]
    fn a_reader_gets_one_version() {
        use Act::{Approve, Refuse};
        let mine = |own: &[bool]| -> Vec<_> { (1..).map(Version).zip(own.iter().copied()).collect() };
        for (own, verdicts, gets) in [
            (vec![false], vec![], None),
            (vec![true], vec![], Some((1, false))),
            (vec![true, true], vec![], Some((2, false))),
            // Another agent proposed something newer.
            (vec![true, false], vec![], Some((1, false))),
            (vec![true, true], vec![(1, Approve, 5)], Some((2, false))),
            (vec![false, false], vec![(1, Approve, 5)], Some((1, true))),
            // Its own older proposal is replaced by what was approved.
            (vec![true, false], vec![(2, Approve, 5)], Some((2, true))),
            (vec![true], vec![(1, Refuse, 5)], None),
            (vec![true, true], vec![(2, Refuse, 5)], None),
            (vec![true, true], vec![(1, Approve, 5), (2, Refuse, 6)], Some((1, true))),
            (vec![true, true, true], vec![(2, Refuse, 6)], Some((3, false))),
        ] {
            let got = version_for(&mine(&own), &said(&verdicts));
            assert_eq!(got, gets.map(|(version, is)| (Version(version), is)), "{own:?} {verdicts:?}");
        }
    }

    #[test]
    fn one_refused_result_counts_more_than_the_others() {
        let ended = |said: &[(Act, u64)]| outcome(said.iter().map(|(act, at)| (*act, CommitId(*at))));
        assert_eq!(ended(&[]), None);
        assert_eq!(
            ended(&[(Act::Approve, 4), (Act::Approve, 9)]),
            Some(Outcome { helped: true, at: CommitId(9) })
        );
        let mixed = ended(&[(Act::Approve, 9), (Act::Refuse, 3), (Act::Refuse, 5)]);
        assert_eq!(mixed, Some(Outcome { helped: false, at: CommitId(5) }));
    }

    /// Scenario: playbooks: Five in a row
    #[test]
    fn five_in_a_row_end_it_until_it_is_approved_again() {
        // Not in the order in which they were judged.
        let uses = |helped: &[(u64, bool)]| -> Vec<Outcome> {
            helped.iter().map(|(at, helped)| Outcome { helped: *helped, at: CommitId(*at) }).collect()
        };
        let five = uses(&[(9, false), (5, false), (8, false), (6, false), (7, false), (4, true)]);
        assert!(fades(&five, &said(&[])));
        assert!(!fades(&five[1..], &said(&[])));
        assert!(fades(&five, &said(&[(1, Act::Approve, 4)])));
        assert!(!fades(&five, &said(&[(1, Act::Approve, 5)])), "only four are later");
        assert!(!fades(
            &uses(&[(9, true), (8, false), (7, false), (6, false), (5, false), (4, false)]),
            &said(&[])
        ));
    }

    /// Scenario: playbooks: Many playbooks fit
    #[test]
    fn the_better_ones_come_first() {
        let one = |name: &str, approved, shared, helped, judged| Fitting {
            key: key(name),
            approved,
            shared,
            helped,
            judged,
        };
        let order = [
            one("f", true, 0, 0, 5),
            one("e", false, 2, 0, 1),
            one("d", false, 1, 3, 3),
            one("c", false, 1, 4, 6),
            one("a", false, 1, 0, 0),
            one("b", false, 1, 0, 0),
            one("0", false, 1, 0, 1),
        ];
        assert!(order.windows(2).all(|pair| pair[0].place() < pair[1].place()));
        assert_eq!(words("Đơn giá: a 5% of THE price."), words("price the đơn GIÁ"));
    }
}
