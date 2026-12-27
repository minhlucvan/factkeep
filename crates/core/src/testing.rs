//! Small records for tests.

use factkeep_contract::{
    Act, Author, CommitId, Dependency, Fact, Key, Kind, Record, Review, Status, Timestamp, Version,
};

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
        id: None,
        made: None,
        addresses: Vec::new(),
        before: Vec::new(),
        key: key(name),
        version: Version(version),
        commit: CommitId(1),
        recorded_at: time(0),
        by: Author::default(),
        fact,
    }
}

/// A version of the decision about `of`, resting on one version of it.
pub fn decision(of: &str, version: u64, act: Act, about: u64) -> Record {
    let mut decision = record("x", version, &[(of, about)]);
    decision.key = Review::decision_key(&key(of));
    decision.fact.kind = Kind::Asserted;
    decision.fact.status = if act == Act::Refuse { Status::Disputed } else { Status::Supported };
    decision.fact.value = Review { act, at: None, by: "Mai".into(), seal: None }.to_value();
    decision
}
