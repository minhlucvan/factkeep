//! Small records for tests.

use factkeep_contract::{
    Act, Address, Author, Before, CommitId, Dependency, Fact, FactId, Key, Kind, Record, Review, Status,
    Timestamp, Version,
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
    fact.rests_on =
        rests_on.iter().map(|&(name, version)| Dependency::new(key(name), Version(version))).collect();
    Record {
        trashed: false,
        since: Vec::new(),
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
    if act == Act::TakeBack {
        decision.fact = Review::taken_back("Mai", &decision.fact.rests_on[0], None);
        return decision;
    }
    decision.fact.kind = Kind::Asserted;
    decision.fact.status = if act == Act::Refuse { Status::Disputed } else { Status::Supported };
    decision.fact.value = Review::new(act, "Mai").to_value();
    decision
}

/// The id of the fact with this number. Two facts of a test may have the same key, one after the other.
pub fn id(number: u64) -> FactId {
    FactId::begun(CommitId(number), time(0), &key("x"))
}

/// The newest version of the fact `number`, which left these addresses: each with the last version there and the moment
/// of the move, which is also the number of its commit. It stands at the key of `record` now.
pub fn moved(number: u64, record: Record, left: &[(&str, u64, i64)]) -> Record {
    let next = |place: usize| left.get(place + 1).map_or(record.key.clone(), |next| key(next.0));
    let address = |(place, &(from, version, when)): (usize, &(&str, u64, i64))| Address {
        key: key(from),
        to: next(place),
        version: Version(version),
        commit: CommitId(when.unsigned_abs()),
        moved_at: time(when),
        by: Author::default(),
    };
    let addresses = left.iter().enumerate().map(address).collect();
    Record { id: Some(id(number)), addresses, ..record }
}

/// The same fact as a history gives it: the newest version has the key where it was written.
pub fn written_at(name: &str, record: Record) -> Record {
    Record { key: key(name), ..record }
}

/// A fact that began at `name` after the fact `other` had left it at `version`.
pub fn after(record: Record, number: u64, name: &str, version: u64, other: u64) -> Record {
    let before = vec![Before { key: key(name), version: Version(version), id: id(other) }];
    Record { id: Some(id(number)), before, ..record }
}
