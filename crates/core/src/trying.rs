//! What can be done with a suggestion now, given what people said about its results.

use factkeep_contract::{Act, Suggestion, Tried, TryAct, TryState, Version};

use crate::tips::Verdicts;

/// Why something cannot be done with a suggestion now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotNow {
    /// It is over, or there is no yes to take back.
    Stands(TryState),
    /// It has fewer results than a person wants to read.
    TooFew {
        /// How many it has.
        has: usize,
        /// How many they want.
        wants: usize,
    },
    /// Nobody judged these results, by their place from 0.
    Unread(Vec<usize>),
    /// It cannot want more results.
    NoMore,
}

/// What a person said about a result of a suggestion: the version, and whether they approved it.
///
/// It is the first version from the named one on that a person judged. What the agent made better after a no does not
/// change how good the first try was. One that they only let on is judged when it is signed.
pub fn judged(named: Version, said: &Verdicts) -> Option<(Version, bool)> {
    let mut said = said.range(named..).filter(|(_, (act, _))| *act != Act::LetOn);
    said.next().map(|(version, (act, _))| (*version, *act == Act::Approve))
}

/// Whether it asks a person now. It does so with all the results that they want to read, and not before.
pub fn asks(one: &Suggestion) -> bool {
    one.state() == TryState::Open && one.results.len() >= one.wants as usize
}

/// Whether a person can do this now. `good` has what [`judged`] says of each result, in their order.
pub fn can(one: &Suggestion, act: TryAct, good: &[Option<bool>]) -> Result<(), NotNow> {
    let state = one.state();
    let needs = if act == TryAct::TakeBack { TryState::Yes } else { TryState::Open };
    if state != needs {
        return Err(NotNow::Stands(state));
    }
    if matches!(act, TryAct::No | TryAct::TakeBack) {
        return Ok(());
    }
    let (has, wants) = (one.results.len(), one.wants as usize);
    if has < wants {
        return Err(NotNow::TooFew { has, wants });
    }
    // One that `good` does not have is one that nobody judged.
    let unread: Vec<usize> = (0..has).filter(|&at| good.get(at).copied().flatten().is_none()).collect();
    if !unread.is_empty() {
        return Err(NotNow::Unread(unread));
    }
    if act == TryAct::Longer && one.wants + Suggestion::RESULTS > Suggestion::MOST_RESULTS {
        return Err(NotNow::NoMore);
    }
    Ok(())
}

/// Whether a suggestion asks again for all that a person said no to, also beside something else. Spaces and capitals make
/// no other idea.
pub fn asks_the_same(new: &Suggestion, refused: &Suggestion) -> bool {
    let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let both = |edit: &Tried| (words(&edit.old), words(&edit.new));
    let asked: Vec<_> = new.edits.iter().map(both).collect();
    new.path == refused.path && refused.edits.iter().all(|edit| asked.contains(&both(edit)))
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{CommitId, Dependency, SaidOfTry, Timestamp};

    use super::*;
    use crate::testing::key;

    fn edit(old: &str, new: &str) -> Tried {
        Tried { old: old.into(), new: new.into() }
    }

    fn tries(edits: Vec<Tried>, results: usize, wants: u32) -> Suggestion {
        let result = Dependency::new(key("a"), Version(1));
        let results = vec![result; results];
        Suggestion { path: None, edits, why: "w".into(), wants, results, withdrawn: false, said: None }
    }

    fn said(one: &Suggestion, act: TryAct) -> Suggestion {
        let at = Timestamp::from_millis(0).unwrap();
        let said = SaidOfTry { act, by: "people/ana".into(), at, text: "no".into(), wrote: None };
        Suggestion { said: Some(said), ..one.clone() }
    }

    /// Scenario: suggestions: A better version comes after a no
    /// Scenario: suggestions: A person changes their mind
    #[test]
    fn the_first_version_that_a_person_judged_counts() {
        let all = |said: &[(u64, Act)]| -> Verdicts {
            said.iter().map(|(version, act)| (Version(*version), (*act, CommitId(9)))).collect()
        };
        let of = |said: &[(u64, Act)]| judged(Version(2), &all(said));
        assert_eq!(of(&[]), None);
        assert_eq!(of(&[(1, Act::Approve)]), None, "an older version is another result");
        assert_eq!(of(&[(2, Act::Refuse), (3, Act::Approve)]), Some((Version(2), false)));
        assert_eq!(of(&[(2, Act::Approve), (3, Act::Refuse)]), Some((Version(2), true)));
        assert_eq!(of(&[(4, Act::Approve)]), Some((Version(4), true)), "nobody read those before it");
    }

    /// Scenario: suggestions: Two of three
    /// Scenario: suggestions: A result was not read
    #[test]
    fn it_asks_with_all_results_and_goes_on_when_all_are_read() {
        use TryAct::{Longer, No, TakeBack, Yes};
        let (good, back) = (Some(true), Some(false));
        let two = tries(vec![edit("a", "b")], 2, 3);
        assert!(!asks(&two));
        for act in [Yes, Longer] {
            assert_eq!(can(&two, act, &[good, good]), Err(NotNow::TooFew { has: 2, wants: 3 }));
        }
        assert_eq!(can(&two, No, &[None, None]), Ok(()), "a no is possible at any time");
        let three = tries(vec![edit("a", "b")], 3, 3);
        assert!(asks(&three));
        for act in [Yes, Longer] {
            assert_eq!(can(&three, act, &[good, None, back]), Err(NotNow::Unread(vec![1])));
            assert_eq!(can(&three, act, &[good]), Err(NotNow::Unread(vec![1, 2])));
            // A person decides, and not the count.
            assert_eq!(can(&three, act, &[back, back, back]), Ok(()));
        }
        assert_eq!(can(&three, TakeBack, &[good; 3]), Err(NotNow::Stands(TryState::Open)));
        let most = tries(vec![edit("a", "b")], 30, 30);
        assert_eq!(can(&most, Longer, &[good; 30]), Err(NotNow::NoMore));
        assert_eq!(can(&most, Yes, &[good; 30]), Ok(()));
    }

    #[test]
    fn what_is_over_stays_over() {
        use TryAct::{Longer, No, TakeBack, Yes};
        let three = tries(vec![edit("a", "b")], 3, 3);
        let all = [Some(true); 3];
        let withdrawn = Suggestion { withdrawn: true, ..three.clone() };
        for (one, state) in [
            (said(&three, Yes), TryState::Yes),
            (said(&three, No), TryState::No),
            (withdrawn, TryState::Withdrawn),
        ] {
            assert!(!asks(&one));
            for act in [Yes, Longer, No] {
                assert_eq!(can(&one, act, &all), Err(NotNow::Stands(state)), "{act:?}");
            }
            let back = if state == TryState::Yes { Ok(()) } else { Err(NotNow::Stands(state)) };
            assert_eq!(can(&one, TakeBack, &all), back);
        }
        assert!(asks(&said(&three, TakeBack)), "it is open again with its results");
    }

    /// Scenario: suggestions: The agent asks the same again
    #[test]
    fn the_same_words_are_the_same_idea() {
        let refused = tries(vec![edit("one text", "two texts")], 0, 3);
        let is_same = |edits| asks_the_same(&tries(edits, 0, 3), &refused);
        assert!(is_same(vec![edit("one text", "two texts")]));
        assert!(is_same(vec![edit("One\n  text", " two Texts ")]));
        assert!(
            is_same(vec![edit("x", "y"), edit("one text", "two texts")]),
            "something beside it hides nothing"
        );
        assert!(!is_same(vec![edit("one text", "three texts")]));
        assert!(!is_same(vec![edit("two texts", "one text")]));
        let elsewhere = Suggestion { path: Some("AGENTS.md".into()), ..refused.clone() };
        assert!(!asks_the_same(&elsewhere, &refused));
        // Half of a refused idea is another one.
        let both = tries(vec![edit("a", "b"), edit("c", "d")], 0, 3);
        assert!(!asks_the_same(&tries(vec![edit("a", "b")], 0, 3), &both));
    }
}
