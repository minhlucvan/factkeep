//! From the files of kinds to what is stored.

use std::collections::BTreeMap;

use factkeep_contract::{Collection, FieldKind, Key, Means, Test};

use super::{FileProblem, KindFiles};

/// Every type of a value, in the order of the contract.
pub(super) const KINDS: [FieldKind; 11] = [
    FieldKind::Words,
    FieldKind::Number,
    FieldKind::Date,
    FieldKind::Check,
    FieldKind::Choice,
    FieldKind::Many,
    FieldKind::Page,
    FieldKind::Status,
    FieldKind::DateTime,
    FieldKind::Who,
    FieldKind::File,
];
/// Every meaning for programs, in the order of the contract.
pub(super) const MEANS: [Means; 6] =
    [Means::When, Means::Until, Means::Who, Means::Status, Means::Amount, Means::PartOf];
/// All that a condition can ask, in the order of the contract.
pub(super) const TESTS: [Test; 9] = [
    Test::Is,
    Test::IsNot,
    Test::Has,
    Test::Filled,
    Test::Empty,
    Test::Missing,
    Test::Unfit,
    Test::Over,
    Test::Under,
];

/// What these files say.
pub fn read_kinds(
    _files: &BTreeMap<Key, KindFiles>,
    _stands: &BTreeMap<Key, Collection>,
    _new_id: impl FnMut() -> String,
) -> Result<BTreeMap<Key, Collection>, FileProblem> {
    Ok(BTreeMap::new())
}
