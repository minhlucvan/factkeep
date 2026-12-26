use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Key, Record};

use crate::spread::spread;

/// Returns the facts that can no longer be relied on, given the latest record of each fact.
///
/// A fact is stale when something it rests on has a different version now, is missing, or is stale itself.
pub fn stale(latest: &[Record]) -> BTreeSet<Key> {
    let current: BTreeMap<_, _> = latest.iter().map(|record| (&record.key, record.version)).collect();
    let moved = latest.iter().filter(|record| {
        record.fact.rests_on.iter().any(|source| current.get(&source.key) != Some(&source.version))
    });
    let links = latest
        .iter()
        .flat_map(|record| record.fact.rests_on.iter().map(move |source| (&source.key, &record.key)));
    spread(links, moved.map(|record| &record.key).collect()).into_iter().cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::record;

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

    /// Scenario: staleness: Facts rest on each other
    #[test]
    fn a_cycle_ends() {
        let latest =
            [record("a", 1, &[("b", 1), ("spend", 1)]), record("b", 1, &[("a", 1)]), record("spend", 2, &[])];
        assert_eq!(stale_names(&latest), ["a", "b"]);
    }
}
