use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::artifact::{InvalidShape, unwrap, wrap};
use crate::reserved::{EDGE, EDGE_KEY};
use crate::{CommitId, Fact, Key, Timestamp, Value};

/// What an edge is a copy of, and how far it goes, under the single name `_edge`.
///
/// It is written in the same commit as the facts it speaks of, so it never says more or less than the edge holds. It
/// has no place for a key of the server.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    /// The address of the server that holds the ledger.
    pub ledger: String,
    /// The workspace there.
    pub workspace: String,
    /// The fact with this key, and every fact below it, with the reviews of them.
    pub scope: Key,
    /// The last commit of the ledger that is here.
    pub commit: CommitId,
    /// When the ledger recorded that commit. An edge that keeps whole seconds has a later date for it.
    pub recorded_at: Timestamp,
}

impl Edge {
    /// Reads the progress in a fact. `None` means that the fact is something else.
    pub fn read(fact: &Fact) -> Option<Result<Self, InvalidShape>> {
        unwrap(&fact.value, EDGE)
    }

    /// The value to store.
    pub fn to_value(&self) -> Value {
        wrap(self, EDGE)
    }

    /// The one place for it in a store.
    pub fn key() -> Key {
        Key::known(EDGE_KEY.into())
    }
}
