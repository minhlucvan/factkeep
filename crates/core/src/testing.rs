//! Small records for tests.

use factkeep_contract::{Author, CommitId, Dependency, Fact, Key, Kind, Record, Status, Timestamp, Version};

pub fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

/// Tests count time in small whole numbers.
pub fn time(moment: i64) -> Timestamp {
    Timestamp::from_millis(moment).unwrap()
}

/// A supported, derived record, recorded at 0.
pub fn record(name: &str, version: u64, rests_on: &[(&str, u64)]) -> Record {
    let mut fact = Fact::new(1, Kind::Derived, Status::Supported);
    fact.rests_on = rests_on
        .iter()
        .map(|&(name, version)| Dependency { key: key(name), version: Version(version) })
        .collect();
    Record {
        key: key(name),
        version: Version(version),
        commit: CommitId(1),
        recorded_at: time(0),
        by: Author::default(),
        fact,
    }
}
