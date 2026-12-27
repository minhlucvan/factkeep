//! Which fact is meant: its id, the addresses it had, and what a link to a key and a version names.

use std::borrow::Cow;
use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use crate::{Author, CommitId, Dependency, Key, Record, Timestamp, Version};

/// What an item is, wherever it stands, such as `F1042-K9F2A7QX3M`. The key is only its address.
///
/// A store works it out from the first commit of the item, so nothing is stored for it. It is no secret and no right.
/// The form with a place, such as `F1042-3-K9F2`, is the one before the tree and goes away with the last store that
/// gives it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct FactId(String);

/// Digits and capitals without I, L, O and U, which people mistake for others.
const SIGNS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// Why a text is not an id.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not the id of a fact: use one that a store gave, such as `F1042-K9F2A7QX3M`")]
pub struct InvalidId(String);

impl FactId {
    /// The rule of [`FactId::parse`], as a pattern for programs in other languages.
    pub const PATTERN: &str =
        "^F[1-9][0-9]{0,18}-([0-9A-HJKMNP-TV-Z]{10}|[1-9][0-9]{0,18}-[0-9A-HJKMNP-TV-Z]{4})$";
    /// Where a fact is read by its id. Nothing is stored here, and no list shows it.
    pub const SCOPE: &str = "sys/ids";

    /// The id of a new item: its first commit, when that was recorded, and its first address.
    ///
    /// Nothing else of the commit goes into it, so an id is right or it leads nowhere, also in a vault where a setting
    /// makes one more note a fact. A store refuses a commit in which two addresses give the same one.
    pub fn begun(commit: CommitId, recorded_at: Timestamp, address: &Key) -> Self {
        // FNV-1a over the time and the address. The last steps spread it over all bits, as in SplitMix64.
        let bytes = recorded_at.as_millis().to_le_bytes().into_iter().chain(address.as_str().bytes());
        let mut mixed = bytes.fold(0xCBF2_9CE4_8422_2325_u64, |sum, byte| {
            (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
        });
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^= mixed >> 31;
        let mark = (0..10).map(|sign| char::from(SIGNS[(mixed >> (5 * sign)) as usize & 31]));
        Self(format!("F{}-{}", commit.0, mark.collect::<String>()))
    }

    /// The id of a new fact before the tree: its first commit, its place among the new facts of that commit in the order of their
    /// keys, from 1, and when that commit was recorded.
    pub fn of(commit: CommitId, place: usize, recorded_at: Timestamp) -> Self {
        // Any two moments that are near each other differ in the upper bits of this product.
        let mixed = recorded_at.as_millis().cast_unsigned().wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 44;
        let mark = (0..4).rev().map(|sign| char::from(SIGNS[(mixed >> (5 * sign)) as usize & 31]));
        Self(format!("F{}-{place}-{}", commit.0, mark.collect::<String>()))
    }

    /// Checks `text` and returns it as an id.
    pub fn parse(text: &str) -> Result<Self, InvalidId> {
        let number = |part: &str| {
            (1..=19).contains(&part.len())
                && !part.starts_with('0')
                && part.bytes().all(|sign| sign.is_ascii_digit())
        };
        let mark = |part: &str, long| part.len() == long && part.bytes().all(|sign| SIGNS.contains(&sign));
        let parts: Vec<&str> = text.strip_prefix('F').unwrap_or_default().splitn(4, '-').collect();
        let good = match parts[..] {
            [commit, own] => number(commit) && mark(own, 10),
            [commit, place, own] => number(commit) && number(place) && mark(own, 4),
            _ => false,
        };
        if good { Ok(Self(text.into())) } else { Err(InvalidId(text.chars().take(100).collect())) }
    }

    /// The commit in which it began. Only a claim, until a store has looked there.
    pub fn commit(&self) -> CommitId {
        self.first().0
    }

    /// The commit and the place that [`FactId::of`] was given. The place is 0 for an id without one.
    pub(crate) fn first(&self) -> (CommitId, usize) {
        let mut parts = self.0.trim_start_matches('F').split('-');
        let mut number = || parts.next().and_then(|part| part.parse::<u64>().ok()).unwrap_or(0);
        let commit = CommitId(number());
        // Its own ten signs can be digits only, and are no place.
        let place = if self.0.matches('-').count() == 2 { number() } else { 0 };
        (commit, usize::try_from(place).unwrap_or(0))
    }

    /// The key at which a store gives this fact.
    pub fn address(&self) -> Key {
        Key::known(format!("{}/{}", Self::SCOPE, self.0.to_lowercase()))
    }

    /// The id that a key below [`FactId::SCOPE`] names.
    pub fn at(key: &Key) -> Option<Self> {
        let name = key.as_str().strip_prefix(Self::SCOPE)?.strip_prefix('/')?;
        Self::parse(&name.to_uppercase()).ok()
    }

    /// The id as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// An address that a fact left.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Address {
    /// Where it stood.
    pub key: Key,
    /// The last version that it had there.
    pub version: Version,
    /// Where it went from there. That of the last one is where it stands now.
    pub to: Key,
    /// The commit that moved it away.
    pub commit: CommitId,
    /// When the store recorded the move.
    pub moved_at: Timestamp,
    /// Who moved it, as far as they said.
    #[serde(default, skip_serializing_if = "Author::is_empty")]
    pub by: Author,
}

/// Another fact, which stood at an address of this one before.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Before {
    /// The address.
    pub key: Key,
    /// The last version that the other fact had there. This one begins above it.
    pub version: Version,
    /// The other fact.
    pub id: FactId,
}

/// Which fact a link means. See [`Record::meant_by`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Meant {
    /// The fact of this record.
    This,
    /// The fact that stood there before. Read it at [`FactId::address`].
    Other(FactId),
    /// None: nobody wrote this version there.
    Missing,
}

impl Record {
    /// Where the fact stands now, as far as this record knows. The key of the newest version in a history is where it was
    /// written, and the fact may have moved since.
    pub fn now(&self) -> &Key {
        self.addresses.last().map_or(&self.key, |left| &left.to)
    }

    /// Which fact `link` means, if a store gave this record for its key.
    ///
    /// A key and a version name one fact for ever, also when the key has another one now. Never compare the keys of links
    /// yourself: a fact that moved has another key than the links to it.
    pub fn meant_by(&self, link: &Dependency) -> Meant {
        if link.version == Version(0) {
            return Meant::Missing;
        }
        if let Some(id) = FactId::at(&link.key) {
            let this = self.id.as_ref() == Some(&id) && link.version <= self.version;
            return if this { Meant::This } else { Meant::Missing };
        }
        let left = self.addresses.iter().rfind(|address| address.key == link.key);
        let last =
            if *self.now() == link.key { Some(self.version) } else { left.map(|address| address.version) };
        let Some(last) = last else { return Meant::Missing };
        // The oldest comes first, so the first one that reaches this version had it.
        match self.before.iter().find(|before| before.key == link.key && link.version <= before.version) {
            Some(before) => Meant::Other(before.id.clone()),
            None if link.version <= last => Meant::This,
            None => Meant::Missing,
        }
    }
}

/// By hand, because serde reads it from a text and would say no more than that.
impl JsonSchema for FactId {
    fn schema_name() -> Cow<'static, str> {
        "FactId".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string", "pattern": Self::PATTERN,
            "description": "What an item is, wherever it stands, such as `F1042-K9F2A7QX3M`. Read nothing out of it.",
        })
    }
}

impl fmt::Display for FactId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for FactId {
    type Error = InvalidId;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::parse(&text)
    }
}

impl From<FactId> for String {
    fn from(id: FactId) -> Self {
        id.0
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

    use super::*;
    use crate::{Fact, Kind, Status};

    fn key(text: &str) -> Key {
        Key::parse(text).unwrap()
    }

    fn time(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    fn id(place: usize) -> FactId {
        FactId::of(CommitId(1042), place, time("2026-12-27T09:30:00Z"))
    }

    #[test]
    fn an_id_is_never_a_key_and_comes_back_from_its_address() {
        let id = id(3);
        assert!(id.as_str().starts_with("F1042-3-"), "{id}");
        assert_eq!(FactId::parse(id.as_str()), Ok(id.clone()));
        assert!(Key::parse(id.as_str()).is_err());
        assert_eq!(id.address().as_str(), format!("sys/ids/{}", id.as_str().to_lowercase()));
        assert_eq!(FactId::at(&id.address()), Some(id));
        for other in ["sys/ids", "sys/ids/f1-1-aaaa/b", "sys/ids/plan", "sys/tasks/f1-1-aaaa", "f1-1-aaaa"] {
            assert_eq!(FactId::at(&key(other)), None, "{other}");
        }
    }

    /// After a server went back to a backup, a number comes again at another time.
    #[test]
    fn the_same_number_at_another_time_is_another_id() {
        let mut seen = std::collections::BTreeSet::new();
        for minute in 0..60 {
            let at = time(&format!("2026-12-27T09:{minute:02}:00Z"));
            assert!(seen.insert(FactId::of(CommitId(7), 1, at)), "minute {minute}");
        }
        let at = time("2026-12-27T09:00:00Z");
        assert_eq!(FactId::of(CommitId(7), 1, at), FactId::of(CommitId(7), 1, at));
    }

    /// Scenario: identity: The first commit gets one more fact
    #[test]
    fn one_more_fact_in_the_commit_changes_no_other_id() {
        let at = time("2026-12-27T09:30:00Z");
        let ids = |names: &[&str]| -> std::collections::BTreeMap<String, FactId> {
            names.iter().map(|name| ((*name).into(), FactId::begun(CommitId(7), at, &key(name)))).collect()
        };
        let (few, more) = (ids(&["b", "c", "d/e"]), ids(&["a", "b", "b/a", "c", "d/e"]));
        assert_eq!(more.values().collect::<std::collections::BTreeSet<_>>().len(), 5);
        for (name, id) in &few {
            assert_eq!(more[name], *id, "{name}");
            assert_eq!(FactId::parse(id.as_str()), Ok(id.clone()));
            assert_eq!(FactId::at(&id.address()), Some(id.clone()));
        }
        let later = FactId::begun(CommitId(7), time("2026-12-27T09:30:00.001Z"), &key("b"));
        assert_ne!(later, few["b"], "the same number at another time");
        // A stored link names an id, so the way to work one out can never change.
        assert_eq!(few["b"].as_str(), "F7-S3Q2KRWK2P");
    }

    #[test]
    fn a_text_that_no_store_gives_is_no_id() {
        let long = format!("F1-1-{}", "A".repeat(5_000));
        for text in [
            "",
            "F",
            "f1-1-AAAA",
            "F0-1-AAAA",
            "F01-1-AAAA",
            "F1-0-AAAA",
            "F1-1-AAA",
            "F1-1-AAAAA",
            "F1-1-AAIA",
            "F1-1-aaaa",
            "F1-1-AAAA\n",
            "F1-AAAAAAAAA",
            "F1-AAAAAAAAAAA",
            "F1-AAAAAAAAIA",
            "F01-AAAAAAAAAA",
            "F1-AAAAAAAAAA-1",
            "F1--AAAA",
            "F1-1-1-AAAA",
            "F20000000000000000000-1-AAAA",
            &long,
        ] {
            let refused = FactId::parse(text).unwrap_err().to_string();
            assert!(refused.len() < 300, "{refused}");
        }
    }

    fn record(at: &str, version: u64, addresses: &[(&str, u64)], before: &[(&str, u64, usize)]) -> Record {
        Record {
            id: Some(id(1)),
            key: key(at),
            version: Version(version),
            commit: CommitId(9),
            recorded_at: time("2026-12-27T09:30:00Z"),
            by: Author::default(),
            made: None,
            trashed: false,
            since: Vec::new(),
            addresses: addresses
                .iter()
                .enumerate()
                .map(|(number, (from, last))| Address {
                    key: key(from),
                    to: key(addresses.get(number + 1).map_or(at, |next| next.0)),
                    version: Version(*last),
                    commit: CommitId(8),
                    moved_at: time("2026-12-27T09:00:00Z"),
                    by: Author::default(),
                })
                .collect(),
            before: before
                .iter()
                .map(|(at, last, other)| Before { key: key(at), version: Version(*last), id: id(*other) })
                .collect(),
            fact: Fact::new(1, Kind::Observed, Status::Supported),
        }
    }

    fn meant(record: &Record, at: &str, version: u64) -> Meant {
        record.meant_by(&Dependency::new(key(at), Version(version)))
    }

    #[test]
    fn a_link_to_an_old_address_means_the_page_up_to_its_last_version_there() {
        let moved = record("archive/plan", 8, &[("plan", 5)], &[]);
        assert_eq!(meant(&moved, "plan", 5), Meant::This);
        assert_eq!(meant(&moved, "plan", 6), Meant::Missing);
        assert_eq!(meant(&moved, "archive/plan", 3), Meant::This);
        assert_eq!(meant(&moved, "archive/plan", 8), Meant::This);
        assert_eq!(meant(&moved, "archive/plan", 9), Meant::Missing);
        assert_eq!(meant(&moved, "other", 1), Meant::Missing);
        assert_eq!(meant(&moved, id(1).address().as_str(), 8), Meant::This);
        assert_eq!(meant(&moved, id(2).address().as_str(), 8), Meant::Missing);
    }

    #[test]
    fn a_link_means_the_page_of_its_time_when_the_address_was_given_away() {
        // One stood at `plan` up to 5, a second up to 7, and this is the third.
        let third = record("plan", 9, &[], &[("plan", 5, 2), ("plan", 7, 3)]);
        for (version, means) in [
            (3, Meant::Other(id(2))),
            (5, Meant::Other(id(2))),
            (6, Meant::Other(id(3))),
            (7, Meant::Other(id(3))),
            (8, Meant::This),
            (10, Meant::Missing),
        ] {
            assert_eq!(meant(&third, "plan", version), means, "{version}");
        }
        // It moved on, and still nobody mistakes one for the other.
        let gone = record("old/plan", 12, &[("plan", 9)], &[("plan", 5, 2), ("plan", 7, 3)]);
        assert_eq!(meant(&gone, "plan", 4), Meant::Other(id(2)));
        assert_eq!(meant(&gone, "plan", 9), Meant::This);
        assert_eq!(meant(&gone, "plan", 10), Meant::Missing);
        assert_eq!(meant(&gone, "old/plan", 4), Meant::This);
    }

    #[test]
    fn a_page_that_came_back_is_the_same_page() {
        let back = record("plan", 6, &[("plan", 3), ("archive/plan", 4)], &[]);
        assert_eq!(meant(&back, "plan", 6), Meant::This);
        assert_eq!(meant(&back, "archive/plan", 4), Meant::This);
        assert_eq!(meant(&back, "archive/plan", 5), Meant::Missing);
    }
}
