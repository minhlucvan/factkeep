//! From what is stored to the files of a kind.

use std::collections::BTreeMap;

use factkeep_contract::{Collection, Key, Test};

use super::KindFiles;

/// The files of the kind at `key`.
#[must_use]
pub fn write_kind(
    _key: &Key,
    _kinds: &BTreeMap<Key, Collection>,
    _before: Option<&KindFiles>,
) -> Option<KindFiles> {
    None
}

/// The word for it in a file.
pub(super) fn test_word(test: Test) -> &'static str {
    match test {
        Test::Is => "is",
        Test::IsNot => "is_not",
        Test::Has => "has",
        Test::Filled => "filled",
        Test::Empty => "empty",
        Test::Missing => "missing",
        Test::Unfit => "unfit",
        Test::Over => "over",
        Test::Under => "under",
    }
}
