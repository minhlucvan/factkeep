//! What mandates that stand inside each other say together.
//!
//! An inner one is only stricter. So all that cover a change and belong together must say yes, and one that nobody can
//! read, or that reaches outside of the one around it, holds the change.

use std::collections::BTreeMap;

use factkeep_contract::{Key, Mandate, StoppedBy};

/// What one approved mandate says about a change, by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alone {
    /// It covers the change, and nothing stops it. Or this does.
    Covers(Option<StoppedBy>),
    /// It does not cover the change.
    Outside,
    /// Nobody can read it, so nobody can tell.
    Unread,
}

/// Why a mandate cannot say yes, although nothing of its own stops it. Each has the place of the other one in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unfit {
    /// This one stands around it and does not cover the change.
    OutsideOf(usize),
    /// This one stands around it or inside it, and nobody can read it.
    Unread(usize),
}

/// What they say together. The numbers are places in the list that was given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Together {
    /// Those that accept the change, the innermost first. Empty if it waits, or if none covers it.
    pub accept: Vec<usize>,
    /// Those that left it to a person, the one whose reason goes first. Empty if it is accepted.
    pub left: Vec<usize>,
    /// Those that are held by another one, and why.
    pub unfit: BTreeMap<usize, Unfit>,
}

/// What these approved mandates say about one change. Each key comes once. One without a yes is not among them, and is
/// passed over.
///
/// Two that are in none together are asked apart, and one yes is enough. But a check that says no holds the change,
/// whatever others say.
#[must_use]
pub fn together(all: &[(&Key, Alone)]) -> Together {
    let places: BTreeMap<&Key, usize> =
        all.iter().enumerate().map(|(place, (key, _))| (*key, place)).collect();
    // Those around each, the nearest first.
    let around: Vec<Vec<usize>> = all
        .iter()
        .map(|(key, _)| Mandate::around(key).filter_map(|key| places.get(&key).copied()).collect())
        .collect();
    let covering: Vec<(usize, Option<StoppedBy>)> = all
        .iter()
        .enumerate()
        .filter_map(|(place, (_, says))| match says {
            Alone::Covers(by) => Some((place, *by)),
            Alone::Outside | Alone::Unread => None,
        })
        .collect();

    let mut unfit = BTreeMap::new();
    for (place, _) in &covering {
        let above = around[*place].iter().find_map(|above| match all[*above].1 {
            Alone::Covers(_) => None,
            Alone::Outside => Some(Unfit::OutsideOf(*above)),
            Alone::Unread => Some(Unfit::Unread(*above)),
        });
        let inside = || {
            let is_inside = |one: &usize| all[*one].1 == Alone::Unread && around[*one].contains(place);
            (0..all.len()).find(is_inside).map(Unfit::Unread)
        };
        if let Some(why) = above.or_else(inside) {
            unfit.insert(*place, why);
        }
    }
    let stop = |place: usize, own: Option<StoppedBy>| match own {
        // A check that says no holds the change everywhere, so its word stays.
        Some(StoppedBy::Check) => own,
        _ if unfit.contains_key(&place) => Some(StoppedBy::Nested),
        own => own,
    };
    let said: Vec<(usize, Option<StoppedBy>)> =
        covering.into_iter().map(|(place, own)| (place, stop(place, own))).collect();
    unfit.retain(|place, _| said.contains(&(*place, Some(StoppedBy::Nested))));

    let outermost = |place: usize| around[place].last().copied().unwrap_or(place);
    let mut trees: BTreeMap<usize, Vec<(usize, Option<StoppedBy>)>> = BTreeMap::new();
    for one in &said {
        trees.entry(outermost(one.0)).or_default().push(*one);
    }
    let is_refused = said.iter().any(|(_, by)| *by == Some(StoppedBy::Check));
    let agreed = trees.into_values().find(|tree| tree.iter().all(|(_, by)| by.is_none()));
    if let Some(tree) = agreed.filter(|_| !is_refused) {
        let mut accept: Vec<usize> = tree.into_iter().map(|(place, _)| place).collect();
        accept.sort_by_key(|place| (usize::MAX - around[*place].len(), all[*place].0));
        return Together { accept, left: Vec::new(), unfit: BTreeMap::new() };
    }
    let mut left: Vec<(usize, StoppedBy)> =
        said.into_iter().filter_map(|(place, by)| Some((place, by?))).collect();
    // Of two with the same kind of reason, the inner one is nearer to the change.
    left.sort_by_key(|(place, by)| (rank(*by), usize::MAX - around[*place].len(), all[*place].0));
    Together { accept: Vec::new(), left: left.into_iter().map(|(place, _)| place).collect(), unfit }
}

/// Whether a mandate covers something that the one around it does not. What is there waits for a person.
#[must_use]
pub fn reaches_outside(inner: &Mandate, outer: &Mandate) -> bool {
    let is_within = match (&inner.covers.scope, &outer.covers.scope) {
        (_, None) => true,
        (None, Some(_)) => false,
        (Some(inner), Some(outer)) => inner.is_within(outer),
    };
    let is_from = |from: &Key| outer.covers.from.iter().any(|outer| from.is_within(outer));
    !is_within || !inner.covers.from.iter().all(is_from)
}

/// Which reason goes first.
fn rank(by: StoppedBy) -> u8 {
    match by {
        StoppedBy::Check => 0,
        StoppedBy::Day => 1,
        StoppedBy::Pause => 2,
        StoppedBy::Person => 3,
        StoppedBy::End => 4,
        StoppedBy::Giver => 5,
        StoppedBy::Nested => 6,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const YES: Alone = Alone::Covers(None);
    const CHECK: Alone = Alone::Covers(Some(StoppedBy::Check));

    fn keys(all: &[(&str, Alone)]) -> Vec<(Key, Alone)> {
        all.iter().map(|(name, says)| (Key::parse(&format!("mandates/{name}")).unwrap(), *says)).collect()
    }

    fn ask(all: &[(&str, Alone)]) -> Together {
        let all = keys(all);
        together(&all.iter().map(|(key, says)| (key, *says)).collect::<Vec<_>>())
    }

    /// Scenario: mandates: Tea is stricter
    /// Scenario: mandates: The inner one allows more
    #[test]
    fn each_must_say_yes() {
        assert_eq!(ask(&[("a", YES), ("a/tea", YES)]).accept, [1, 0], "the innermost first");
        assert_eq!(ask(&[("a", YES), ("a/tea", CHECK)]).left, [1]);
        assert_eq!(ask(&[("a", CHECK), ("a/tea", YES)]).left, [0]);
        assert_eq!(
            ask(&[("a", YES), ("a/tea", Alone::Outside)]).accept,
            [0],
            "the inner one is about another place"
        );
        assert_eq!(ask(&[("a", Alone::Outside)]), Together::default());
    }

    /// Scenario: mandates: The outer one covers less
    #[test]
    fn an_inner_one_does_not_reach_further() {
        let told = ask(&[("a", Alone::Outside), ("a/stock", YES)]);
        assert_eq!((told.left, told.unfit[&1]), (vec![1], Unfit::OutsideOf(0)));
        assert_eq!(ask(&[("a", Alone::Outside), ("a/b", YES), ("a/b/c", YES)]).left, [2, 1]);
    }

    /// Scenario: mandates: The outer one is paused
    /// Scenario: mandates: The inner one is paused
    /// Scenario: mandates: The last day of the inner one is over
    /// Scenario: mandates: Who gave the inner one may no longer approve
    #[test]
    fn one_that_does_not_work_holds_the_change() {
        for by in [StoppedBy::Pause, StoppedBy::End, StoppedBy::Giver, StoppedBy::Day, StoppedBy::Person] {
            assert_eq!(ask(&[("a", YES), ("a/tea", Alone::Covers(Some(by)))]).left, [1], "{by:?}");
            assert_eq!(ask(&[("a", Alone::Covers(Some(by))), ("a/tea", YES)]).left, [0], "{by:?}");
        }
    }

    /// Scenario: mandates: The file of the inner one is damaged
    #[test]
    fn nobody_can_tell_what_a_damaged_one_would_hold() {
        let told = ask(&[("a", YES), ("a/tea", Alone::Unread)]);
        assert_eq!((told.left, told.unfit[&0]), (vec![0], Unfit::Unread(1)));
        let told = ask(&[("a", Alone::Unread), ("a/tea", YES)]);
        assert_eq!((told.left, told.unfit[&1]), (vec![1], Unfit::Unread(0)));
        // Beside another one, it holds what is around both.
        let told = ask(&[("a", YES), ("a/cup", Alone::Unread), ("a/tea", YES)]);
        assert_eq!((told.left, told.accept), (vec![0], vec![]));
        assert_eq!(ask(&[("a", Alone::Unread)]), Together::default(), "alone it covers nothing");
    }

    /// Scenario: mandates: The inner one waits for its yes
    #[test]
    fn a_place_between_without_a_yes_is_passed_over() {
        assert_eq!(ask(&[("a", CHECK), ("a/b/c", YES)]).left, [0]);
        assert_eq!(ask(&[("a/b", YES), ("a/c", CHECK)]).left, [1], "a check holds it everywhere");
        let day = Alone::Covers(Some(StoppedBy::Day));
        assert_eq!(
            ask(&[("a/b", YES), ("a/c", day)]).accept,
            [0],
            "nothing approved holds both, so one is enough"
        );
        assert_eq!(ask(&[("a", YES), ("a/b", YES), ("a/c", day)]).left, [2]);
    }

    /// However they stand, one more inside another never lets more through.
    ///
    /// Scenario: mandates: The inner one allows more
    #[test]
    fn one_more_inside_never_accepts_more() {
        let mut state = 7_u64;
        let mut any = |below: usize| {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            usize::try_from((state >> 33) % below as u64).unwrap()
        };
        let says = [
            YES,
            YES,
            YES,
            CHECK,
            Alone::Covers(Some(StoppedBy::Day)),
            Alone::Covers(Some(StoppedBy::Pause)),
            Alone::Outside,
            Alone::Unread,
        ];
        let (mut accepted, mut held) = (0, 0);
        for _ in 0..50_000 {
            let mut all: BTreeMap<String, Alone> = BTreeMap::new();
            for _ in 0..=any(5) {
                let names: Vec<&str> = (0..=any(3)).map(|_| ["a", "b"][any(2)]).collect();
                all.insert(names.join("/"), says[any(says.len())]);
            }
            let outer = all.keys().nth(any(all.len())).unwrap().clone();
            let inner = format!("{outer}/{}", ["a", "b", "c"][any(3)]);
            if all.contains_key(&inner) {
                continue;
            }
            let was = ask(&all.iter().map(|(name, says)| (name.as_str(), *says)).collect::<Vec<_>>());
            all.insert(inner.clone(), says[any(says.len())]);
            let now = ask(&all.iter().map(|(name, says)| (name.as_str(), *says)).collect::<Vec<_>>());
            assert!(now.accept.is_empty() || !was.accept.is_empty(), "{inner} lets more through: {all:?}");
            assert!(now.accept.is_empty() || now.left.is_empty());
            match (was.accept.is_empty(), now.accept.is_empty()) {
                (false, true) => held += 1,
                (false, false) => accepted += 1,
                _ => {}
            }
        }
        assert!(accepted > 1_000 && held > 1_000, "{accepted} and {held}: too few to mean something");
    }
}
