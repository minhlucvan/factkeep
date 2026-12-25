//! What a store is asked over HTTP, as JSON. A server and a client both use these, so they cannot drift apart.
//!
//! Each question is a `POST` to its path. Status 200 has the plain result. If the store refused, status 409 has a
//! [`Refusal`] with the error of the store in it. Every other refusal has one without.

use serde::{Deserialize, Serialize};

use crate::{At, Author, CommitId, Expected, Key, StoreError, Write};

/// Where [`Store::get_many`](crate::Store::get_many) is asked, with [`Keys`]. The answer is a list with a record or
/// `null` for each key.
pub const GET_MANY: &str = "/v1/store/get_many";
/// Where [`Store::history`](crate::Store::history) is asked, with [`Keys`]. The answer is a list of lists of records.
pub const HISTORY: &str = "/v1/store/history";
/// Where [`Store::scan`](crate::Store::scan) is asked, with [`Scan`]. The answer is a list of keys.
pub const SCAN: &str = "/v1/store/scan";
/// Where [`Store::commit`](crate::Store::commit) is asked, with [`Commit`]. The answer is a
/// [`Committed`](crate::Committed).
pub const COMMIT: &str = "/v1/store/commit";
/// Where [`Store::changed`](crate::Store::changed) is asked, with [`Since`]. The answer is a
/// [`Changed`](crate::Changed).
pub const CHANGED: &str = "/v1/store/changed";

/// The header with the running copy of an agent.
pub const INSTANCE: &str = "Factkeep-Instance";
/// The header with the model, as far as the writer says.
pub const MODEL: &str = "Factkeep-Model";

/// Asks about these keys.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Keys {
    /// The keys, in the order of the answer.
    pub keys: Vec<Key>,
    /// Which past to read.
    #[serde(default)]
    pub at: At,
}

/// Asks for a part of the list of keys.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scan {
    /// Only this key and everything below it.
    #[serde(default)]
    pub scope: Option<Key>,
    /// Only keys after this one.
    #[serde(default)]
    pub after: Option<Key>,
    /// At most this many. A server may give fewer, but never none while there are more.
    pub limit: usize,
    /// Which past to read.
    #[serde(default)]
    pub at: At,
}

/// Asks what changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Since {
    /// Only what came after this commit.
    pub after: CommitId,
    /// About how many.
    pub limit: usize,
}

/// Asks to write.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Commit {
    /// What to write.
    pub writes: Vec<Write>,
    /// What the author saw.
    pub expected: Vec<Expected>,
    /// Who writes, as far as they say. The server puts the name of the key in its place.
    #[serde(default)]
    pub by: Author,
}

/// Why nothing was done.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refusal {
    /// A word that does not change between releases.
    pub code: String,
    /// What is wrong and what to do next.
    pub message: String,
    /// The error of the store, if it was the store that refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store: Option<StoreError>,
}

#[cfg(test)]
mod tests {
    use serde::de::DeserializeOwned;
    use serde_json::json;

    use super::*;
    use crate::{Unreadable, Version};

    fn travels<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(shape: &T) {
        let text = serde_json::to_string(shape).unwrap();
        assert_eq!(serde_json::from_str::<T>(&text).unwrap(), *shape, "{text}");
    }

    #[test]
    fn every_refusal_of_a_store_travels() {
        let key = || Key::parse("team/spend").unwrap();
        for error in [
            StoreError::Conflict { key: key(), expected: None, actual: Some(Version(2)) },
            StoreError::MissingExpectation(key()),
            StoreError::DuplicateWrite(key()),
            StoreError::TooDeep(key()),
            StoreError::Unreadable(vec![Unreadable { key: key(), problem: "line 4".into() }]),
            StoreError::WrongName("session".into()),
            StoreError::UnknownCommit(CommitId(9)),
            StoreError::Backend("the disk is full".into()),
        ] {
            travels(&Refusal { code: "x".into(), message: error.to_string(), store: Some(error) });
        }
    }

    #[test]
    fn a_question_says_which_past() {
        for at in [At::Latest, At::Commit(CommitId(3)), At::Time("2026-12-25T09:30:00Z".parse().unwrap())] {
            travels(&Keys { keys: vec![Key::parse("a").unwrap()], at });
        }
        let short: Keys = serde_json::from_value(json!({"keys": []})).unwrap();
        assert_eq!(short.at, At::Latest);
        // A misspelled past must never be read as the latest one.
        assert!(serde_json::from_value::<Keys>(json!({"keys": [], "as_of": 3})).is_err());
        assert!(serde_json::from_value::<Keys>(json!({"keys": ["../a"]})).is_err());
    }
}
