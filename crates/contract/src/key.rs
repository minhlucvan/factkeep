use std::borrow::Cow;
use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

/// The name of a fact: segments joined by `/`, such as `team/research/spend.pace`.
///
/// [`Key::parse`] is the only way to make one, so every store sees the same format.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Key(String);

/// Why a string is not a key.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{0}` is not a key: use segments of a-z, 0-9, `.`, `_` or `-`, joined by `/`, that start with a letter or digit"
)]
pub struct InvalidKey(String);

impl Key {
    /// The same rule as in [`Key::parse`], as a pattern for programs in other languages.
    pub const PATTERN: &str = "^[a-z0-9][a-z0-9._-]*(/[a-z0-9][a-z0-9._-]*)*$";

    /// The same with a slash at the end, if someone writes one, for what names a whole place.
    pub const PLACE_PATTERN: &str = "^[a-z0-9][a-z0-9._-]*(/[a-z0-9][a-z0-9._-]*)*/?$";

    /// Checks `text` and returns it as a key.
    pub fn parse(text: &str) -> Result<Self, InvalidKey> {
        let segment_ok = |segment: &str| {
            segment.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
                && segment.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "._-".contains(c))
        };
        if text.split('/').all(segment_ok) {
            Ok(Self(text.to_owned()))
        } else {
            // It can be any text, also one of many megabytes.
            let start: String = text.chars().take(100).collect();
            Err(InvalidKey(if start.len() < text.len() { format!("{start}…") } else { start }))
        }
    }

    /// A key built from parts that are known to be good.
    pub(crate) fn known(text: String) -> Self {
        debug_assert!(Self::parse(&text).is_ok());
        Self(text)
    }

    /// The key as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether this key is `scope` or sits below it. `team/a` does not contain `team/ab`.
    pub fn is_within(&self, scope: &Key) -> bool {
        self.0.strip_prefix(&scope.0).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }
}

/// By hand, because serde reads it from a text and would say no more than that.
impl JsonSchema for Key {
    fn schema_name() -> Cow<'static, str> {
        "Key".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string", "pattern": Self::PATTERN,
            "description": "The name of a fact: segments joined by `/`, such as `team/research/spend.pace`.",
        })
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for Key {
    type Error = InvalidKey;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::parse(&text)
    }
}

impl From<Key> for String {
    fn from(key: Key) -> Self {
        key.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_does_not_come_back_whole() {
        assert!(Key::parse(&"Ä".repeat(100_000)).unwrap_err().to_string().len() < 1_000);
    }

    /// Scenario: store: A malformed key is refused
    #[test]
    fn refuses_malformed_keys() {
        for bad in ["", "/a", "a/", "a//b", "A", "aB", "a b", "../a", "a/../b", "a\u{301}"] {
            assert!(Key::parse(bad).is_err(), "{bad:?} was accepted");
            let json = serde_json::to_string(bad).unwrap();
            assert!(serde_json::from_str::<Key>(&json).is_err(), "{bad:?} was read from JSON");
        }
        assert!(Key::parse("team/research/spend.pace_2-b").is_ok());
    }
}
