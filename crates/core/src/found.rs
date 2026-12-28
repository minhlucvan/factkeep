//! What a search shows first. How well something fits and how far it can be trusted are never one number.
//!
//! Not used yet: it waits for the new `find`, part 2 of the change `find-and-explore`.

use std::collections::{BTreeMap, HashMap};

use crate::plain::plain;

/// At most this many of one source stand among the first [`FIRST`].
const MOST_OF_ONE: usize = 3;
/// How many hits people and agents look at first.
const FIRST: usize = 10;
/// Softens how much the first places count when two lists are joined. The usual number for this.
const SOFT: u64 = 60;

/// How far something can be trusted. Only the store says it, and never what is written in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Trust {
    /// A person approved it in a place that everyone works by.
    Rule,
    /// A person approved it.
    Approved,
    /// Nobody did yet.
    Open,
}

/// Something that fits a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fitting<'a> {
    /// How far it can be trusted.
    pub trust: Trust,
    /// Its words, for finding the same text twice.
    pub text: &'a str,
    /// The source that brought it, if one did.
    pub source: Option<&'a str>,
}

/// A hit, by its place in what was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// Which one.
    pub place: usize,
    /// Others with the same text.
    pub also: Vec<usize>,
}

/// The hits in two groups. Whoever shows a part of them says how many there are in both.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sorted {
    /// What a person approved.
    pub approved: Vec<Hit>,
    /// What nobody approved.
    pub open: Vec<Hit>,
}

/// Puts what fits into two groups. It expects the best first, and keeps that order in each group.
#[must_use]
pub fn sorted(found: &[Fitting<'_>]) -> Sorted {
    // Who speaks for a text: the one that can be trusted most, and of those the first.
    let mut speaks: HashMap<String, usize> = HashMap::new();
    let words: Vec<String> = found.iter().map(|one| same(one.text)).collect();
    for (place, one) in found.iter().enumerate().filter(|(place, _)| !words[*place].is_empty()) {
        let first = speaks.entry(words[place].clone()).or_insert(place);
        if one.trust < found[*first].trust {
            *first = place;
        }
    }
    let mut also: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut alone = Vec::new();
    for (place, words) in words.iter().enumerate() {
        match speaks.get(words) {
            Some(first) if *first != place => also.entry(*first).or_default().push(place),
            _ => alone.push(place),
        }
    }
    let (approved, open) = alone.into_iter().partition(|place| found[*place].trust != Trust::Open);
    let hits = |places| {
        let hit = |place| Hit { place, also: also.get(&place).cloned().unwrap_or_default() };
        spread_out(places, found).into_iter().map(hit).collect()
    };
    Sorted { approved: hits(approved), open: hits(open) }
}

/// The same text, however its spaces and capitals are.
fn same(text: &str) -> String {
    plain(text).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Holds back what one source has too many of, until the first places are filled. The rest keeps its order.
fn spread_out(places: Vec<usize>, found: &[Fitting<'_>]) -> Vec<usize> {
    let mut seen: HashMap<&str, usize> = HashMap::new();
    let (mut first, mut later, mut rest) = (Vec::new(), Vec::new(), Vec::new());
    for place in places {
        if first.len() == FIRST {
            rest.push(place);
            continue;
        }
        let many = found[place].source.map(|source| seen.entry(source).or_default());
        match many {
            Some(many) if *many == MOST_OF_ONE => later.push(place),
            many => {
                if let Some(many) = many {
                    *many += 1;
                }
                first.push(place);
            }
        }
    }
    // What was held back stands before what comes after the first places, because it fits better.
    first.into_iter().chain(later).chain(rest).collect()
}

/// Joins lists of the same things, each with the best first, by their places and not by their scores.
#[must_use]
pub fn joined_by_place(lists: &[&[usize]]) -> Vec<usize> {
    // Whole numbers, so that the order is the same on every computer.
    const WHOLE: u64 = 1 << 32;
    let mut sums: Vec<(usize, u64)> = Vec::new();
    let mut at: HashMap<usize, usize> = HashMap::new();
    for list in lists {
        for (rank, one) in (1_u64..).zip(list.iter()) {
            let place = *at.entry(*one).or_insert_with(|| {
                sums.push((*one, 0));
                sums.len() - 1
            });
            sums[place].1 += WHOLE / (SOFT + rank);
        }
    }
    sums.sort_by_key(|(_, sum)| std::cmp::Reverse(*sum));
    sums.into_iter().map(|(one, _)| one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(trust: Trust, text: &str) -> Fitting<'_> {
        Fitting { trust, text, source: None }
    }

    fn places(hits: &[Hit]) -> Vec<usize> {
        hits.iter().map(|hit| hit.place).collect()
    }

    /// Scenario: finding: A busy feed
    #[test]
    fn a_policy_stands_apart_from_a_busy_feed() {
        let texts: Vec<String> = (0..500).map(|n| format!("travel news {n}")).collect();
        let mut all: Vec<_> =
            texts.iter().map(|text| Fitting { source: Some("news"), ..one(Trust::Open, text) }).collect();
        all.push(one(Trust::Rule, "travel policy"));
        let got = sorted(&all);
        assert_eq!(places(&got.approved), [500]);
        assert_eq!(got.open.len(), 500);
    }

    /// Scenario: finding: Nothing is approved
    #[test]
    fn an_empty_first_group_is_seen() {
        let got = sorted(&[one(Trust::Open, "a"), one(Trust::Open, "b")]);
        assert!(got.approved.is_empty());
        assert_eq!(places(&got.open), [0, 1]);
    }

    /// Scenario: finding: Three sources copy one message
    #[test]
    fn the_same_text_is_one_hit() {
        let got = sorted(&[
            one(Trust::Open, "Frost  tonight"),
            one(Trust::Open, "other"),
            one(Trust::Open, "frost tonight\n"),
        ]);
        assert_eq!(got.open, [Hit { place: 0, also: vec![2] }, Hit { place: 1, also: vec![] }]);
    }

    #[test]
    fn an_approved_text_speaks_for_its_copies() {
        let got = sorted(&[one(Trust::Open, "same"), one(Trust::Approved, "same")]);
        assert_eq!(got.approved, [Hit { place: 1, also: vec![0] }]);
        assert!(got.open.is_empty());
    }

    #[test]
    fn hits_without_words_are_not_the_same() {
        assert_eq!(sorted(&[one(Trust::Open, ""), one(Trust::Open, " ")]).open.len(), 2);
    }

    #[test]
    fn one_source_does_not_fill_the_first_places() {
        let texts: Vec<String> = (0..20).map(|n| n.to_string()).collect();
        let from = |n: usize| if n < 8 { Some("feed") } else { None };
        let all: Vec<_> = texts
            .iter()
            .enumerate()
            .map(|(n, text)| Fitting { source: from(n), ..one(Trust::Open, text) })
            .collect();
        let got = places(&sorted(&all).open);
        assert_eq!(got[..10], [0, 1, 2, 8, 9, 10, 11, 12, 13, 14]);
        assert_eq!(got[10..15], [3, 4, 5, 6, 7]);
        // With nothing else to show, nothing is held back.
        assert_eq!(places(&sorted(&all[..8]).open), [0, 1, 2, 3, 4, 5, 6, 7]);
    }

    #[test]
    fn two_lists_are_joined_by_their_places() {
        assert_eq!(joined_by_place(&[&[1, 2, 3], &[3, 4]]), [3, 1, 2, 4]);
        assert_eq!(joined_by_place(&[&[5, 6], &[]]), [5, 6]);
        // As good as each other: the first list decides.
        assert_eq!(joined_by_place(&[&[7], &[8]]), [7, 8]);
        assert!(joined_by_place(&[]).is_empty());
    }
}
