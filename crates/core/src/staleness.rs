use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Key, Record};

/// Returns the facts that can no longer be relied on, given the latest record of each fact.
///
/// A fact is stale when something it rests on has a different version now, is missing, or is stale itself.
pub fn stale(latest: &[Record]) -> BTreeSet<Key> {
    let current: BTreeMap<_, _> = latest.iter().map(|record| (&record.key, record.version)).collect();
    let mut dependents: BTreeMap<&Key, Vec<&Key>> = BTreeMap::new();
    let mut found = BTreeSet::new();
    let mut to_visit = Vec::new();
    for record in latest {
        for source in &record.fact.rests_on {
            dependents.entry(&source.key).or_default().push(&record.key);
            if current.get(&source.key) != Some(&source.version) && found.insert(record.key.clone()) {
                to_visit.push(&record.key);
            }
        }
    }
    while let Some(key) = to_visit.pop() {
        for dependent in dependents.get(key).into_iter().flatten().copied() {
            if found.insert(dependent.clone()) {
                to_visit.push(dependent);
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{CommitId, Dependency, Fact, Kind, Status, Version};

    use super::*;

    fn key(text: &str) -> Key {
        Key::parse(text).unwrap()
    }

    fn record(name: &str, version: u64, rests_on: &[(&str, u64)]) -> Record {
        let rests_on = rests_on
            .iter()
            .map(|&(name, version)| Dependency { key: key(name), version: Version(version) })
            .collect();
        Record {
            key: key(name),
            version: Version(version),
            commit: CommitId(1),
            fact: Fact { value: 1.into(), kind: Kind::Derived, status: Status::Supported, rests_on },
        }
    }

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
