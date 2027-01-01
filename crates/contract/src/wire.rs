//! A store over a wire: what is asked and answered, for the side that has the store and the side that does not.
//!
//! A refusal is [`Refusal`]. If a store refused, it holds the [`StoreError`] itself, so the far side can give its
//! caller the very same one.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use crate::store::Commit;
use crate::{At, CommitId, Dependency, Key, Page, Record, StoreError};

/// The number of the way in which programs and servers speak. It goes up when something goes away or means something else,
/// when a request needs more, when a closed list of words gets a new one, and when something that a program gives back
/// whole gets a new field, such as a fact: an old program would lose it. Anything else that is only added leaves it.
pub const PROTOCOL: u32 = 1;

/// The header that has this number, both ways.
pub const PROTOCOL_HEADER: &str = "x-factkeep-protocol";

/// How many keys one question may name or list. Whoever needs more asks again, in pages.
pub const MOST_KEYS: usize = 1_000;

/// Asks for [`Store::get_many`](crate::Store::get_many) or [`Store::history`](crate::Store::history).
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Get {
    /// The facts, at most [`MOST_KEYS`].
    pub keys: Vec<Key>,
    /// Which past to read.
    #[serde(default)]
    pub at: At,
}

/// Asks for [`Store::scan`](crate::Store::scan).
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scan {
    /// Only this key and everything below it.
    #[serde(default)]
    pub scope: Option<Key>,
    /// Which part, with a limit of at most [`MOST_KEYS`].
    pub page: Page,
    /// Which past to read.
    #[serde(default)]
    pub at: At,
}

/// Asks for [`Store::changed`](crate::Store::changed), which is also the answer's shape.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Since {
    /// Only what changed after this commit.
    pub after: CommitId,
    /// About how many, at most [`MOST_KEYS`].
    pub limit: usize,
}

/// Answers a [`Get`] of the newest versions.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct Records {
    /// In the order asked, with `null` for each that does not exist.
    pub records: Vec<Option<Record>>,
}

/// Answers a [`Get`] of every version.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct Histories {
    /// In the order asked, each with its oldest version first.
    pub histories: Vec<Vec<Record>>,
}

/// Answers a [`Scan`].
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Keys {
    /// In order.
    pub keys: Vec<Key>,
}

/// Why a request was refused.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct Refusal {
    /// A word that does not change between releases.
    pub code: String,
    /// What is wrong and what to do next.
    pub message: String,
    /// The fact as it is now, if the change must be redone from it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<Record>,
    /// What the store said, if it was the store that refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store: Option<StoreError>,
    /// The mandate that has the name already, and its version, if that is why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taken: Option<Dependency>,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

    use serde_json::json;

    use super::*;
    use crate::tree::Refused;
    use crate::{Unreadable, Version};

    /// Scenario: store: A refusal crosses the wire
    #[test]
    fn every_refusal_comes_back_the_same() {
        let key = Key::parse("team/spend").unwrap();
        let all = [
            StoreError::Conflict { key: key.clone(), expected: None, actual: Some(Version(3)) },
            StoreError::MissingExpectation(key.clone()),
            StoreError::DuplicateWrite(key.clone()),
            StoreError::TooDeep(key.clone()),
            StoreError::ReservedValue { key: key.clone(), name: "_new".into() },
            StoreError::WrongTip { key: key.clone(), problem: "`why` is empty".into() },
            StoreError::WrongFolder { key: key.clone(), problem: "it names no part".into() },
            StoreError::WrongMandate { key: key.clone(), problem: "it has no last day".into() },
            StoreError::WrongCanvasProposal { key: key.clone(), problem: "it has no operations".into() },
            StoreError::ReservedKey(key.clone()),
            StoreError::ReservedMove { from: key.clone(), to: key.clone() },
            StoreError::Moved { from: key.clone(), to: key.clone() },
            StoreError::WrongMove { key: key.clone(), problem: "a page stands there".into() },
            StoreError::WrongRecipe { key: key.clone(), problem: "`words` is empty".into() },
            StoreError::Tree(Refused::MovedSince { key: key.clone(), since: CommitId(3) }),
            StoreError::Unreadable(vec![Unreadable::new(key, "line 3".into())]),
            StoreError::WrongName("agent".into()),
            StoreError::LongKey { start: "team/".into(), length: 501 },
            StoreError::LongPart { start: "team".into(), length: 241 },
            StoreError::NotAllowed("no".into()),
            StoreError::Replaced("another window took your place".into()),
            StoreError::Invalid("the words are not right".into()),
            StoreError::UnknownCommit(CommitId(9)),
            StoreError::NotRecorded("full".into()),
            StoreError::Backend("full".into()),
        ];
        for error in all {
            // A new refusal must be added above, or this does not build.
            match &error {
                StoreError::Conflict { .. }
                | StoreError::MissingExpectation(_)
                | StoreError::DuplicateWrite(_)
                | StoreError::TooDeep(_)
                | StoreError::ReservedValue { .. }
                | StoreError::WrongTip { .. }
                | StoreError::WrongFolder { .. }
                | StoreError::WrongMandate { .. }
                | StoreError::WrongCanvasProposal { .. }
                | StoreError::ReservedKey(_)
                | StoreError::ReservedMove { .. }
                | StoreError::Moved { .. }
                | StoreError::WrongMove { .. }
                | StoreError::WrongRecipe { .. }
                | StoreError::Tree(_)
                | StoreError::Unreadable(_)
                | StoreError::WrongName(_)
                | StoreError::LongKey { .. }
                | StoreError::LongPart { .. }
                | StoreError::NotAllowed(_)
                | StoreError::Replaced(_)
                | StoreError::Invalid(_)
                | StoreError::UnknownCommit(_)
                | StoreError::NotRecorded(_)
                | StoreError::Backend(_) => {}
            }
            let refusal = Refusal {
                code: "x".into(),
                message: "y".into(),
                current: None,
                store: Some(error.clone()),
                taken: None,
            };
            let sent = serde_json::to_string(&refusal).unwrap();
            assert_eq!(serde_json::from_str::<Refusal>(&sent).unwrap().store, Some(error), "{sent}");
        }
    }

    #[test]
    fn questions_are_short_to_write() {
        let get: Get = serde_json::from_value(json!({"keys": ["a"]})).unwrap();
        assert_eq!(get.at, At::Latest);
        let get: Get = serde_json::from_value(json!({"keys": [], "at": {"commit": 7}})).unwrap();
        assert_eq!(get.at, At::Commit(CommitId(7)));
        assert!(serde_json::from_value::<Get>(json!({"keys": [], "workspace": "other"})).is_err());
    }
}
