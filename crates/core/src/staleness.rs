use std::collections::BTreeSet;

use factkeep_contract::{Key, Record};

use crate::sources::Sources;
use crate::spread::spread;

/// Returns the facts that can no longer be relied on, given the latest record of each fact.
///
/// A fact is stale when something it rests on has a different version now, is missing, or is stale itself. Another
/// address of a source changes nothing, and neither does a new fact at the address that the source left.
pub fn stale(latest: &[Record]) -> BTreeSet<Key> {
    let sources = Sources::new(latest.iter().collect());
    let behind = |record: &Record| {
        let is_behind =
            |source: Option<usize>, version| source.is_none_or(|place| latest[place].version != version);
        record.fact.rests_on.iter().any(|link| is_behind(sources.nearest(link), link.version))
    };
    let start = latest.iter().enumerate().filter(|(_, record)| behind(record)).map(|(place, _)| place);
    let rests = latest.iter().enumerate().flat_map(|(place, record)| {
        let sources = record.fact.rests_on.iter().filter_map(|link| sources.nearest(link));
        sources.map(move |source| (place, source))
    });
    stale_through(rests, start.collect()).into_iter().map(|place| latest[place].key.clone()).collect()
}

/// The same for whoever knows already what rests on what, each as a dependent and its source, and which of them hold an
/// older version of a source than the newest.
pub fn stale_through<N: Ord + Copy>(rests: impl Iterator<Item = (N, N)>, behind: BTreeSet<N>) -> BTreeSet<N> {
    spread(rests.map(|(dependent, source)| (source, dependent)), behind)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{after, id, moved, record};

    fn stale_names(latest: &[Record]) -> Vec<String> {
        stale(latest).into_iter().map(String::from).collect()
    }

    /// Scenario: staleness: Nothing has changed
    #[test]
    fn current_facts_are_not_stale() {
        assert!(stale_names(&[record("spend", 2, &[]), record("pace", 1, &[("spend", 2)])]).is_empty());
    }

    /// Scenario: staleness: A source gets a new version
    #[test]
    fn a_new_source_version_makes_its_dependent_stale() {
        let latest = [record("spend", 3, &[]), record("pace", 1, &[("spend", 2)]), record("other", 1, &[])];
        assert_eq!(stale_names(&latest), ["pace"]);
    }

    /// Scenario: staleness: The change reaches facts further up
    #[test]
    fn staleness_travels_through_the_chain() {
        let latest = [
            record("report", 1, &[("alert", 1)]),
            record("alert", 1, &[("pace", 1)]),
            record("pace", 1, &[("spend", 2)]),
            record("spend", 3, &[]),
        ];
        assert_eq!(stale_names(&latest), ["alert", "pace", "report"]);
    }

    /// Scenario: staleness: A source is missing
    #[test]
    fn a_missing_source_makes_its_dependent_stale() {
        assert_eq!(stale_names(&[record("pace", 1, &[("spend", 1)])]), ["pace"]);
    }

    /// Scenario: staleness: A source has another address
    #[test]
    fn another_address_makes_nothing_stale() {
        let latest = |version| {
            [
                moved(1, record("costs/spend", version, &[]), &[("team/spend", 2, 5), ("spend", 2, 6)]),
                record("pace", 1, &[("team/spend", 2)]),
                record("later", 1, &[("costs/spend", 2)]),
                record("by-id", 1, &[(id(1).address().as_str(), 2)]),
                record("old", 1, &[("spend", 1)]),
                record("above", 1, &[("old", 1)]),
            ]
        };
        assert_eq!(stale_names(&latest(2)), ["above", "old"]);
        assert_eq!(stale_names(&latest(3)), ["above", "by-id", "later", "old", "pace"]);
    }

    /// Scenario: staleness: A new fact has the address of the source
    #[test]
    fn a_new_fact_at_the_address_changes_nothing() {
        for version in [3, 4] {
            let latest = [
                moved(1, record("costs/spend", 2, &[]), &[("spend", 2, 5)]),
                after(record("spend", version, &[]), 2, "spend", 2, 1),
                record("pace", 1, &[("spend", 2)]),
                record("old", 1, &[("spend", 1)]),
                record("new", 1, &[("spend", 3)]),
            ];
            let expected: &[&str] = if version == 3 { &["old"] } else { &["new", "old"] };
            assert_eq!(stale_names(&latest), expected);
            // If nobody read the fact that left, the new one never stands in for it.
            assert!(stale_names(&latest[1..]).contains(&"pace".to_owned()));
        }
    }

    /// Scenario: staleness: Facts rest on each other
    #[test]
    fn a_cycle_ends() {
        let latest =
            [record("a", 1, &[("b", 1), ("spend", 1)]), record("b", 1, &[("a", 1)]), record("spend", 2, &[])];
        assert_eq!(stale_names(&latest), ["a", "b"]);
    }
}
