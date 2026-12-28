use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::artifact::{InvalidShape, unwrap, wrap};
use crate::reserved::{EDGE, EDGE_KEY};
use crate::{CommitId, Fact, FactId, Key, Review, Timestamp, Tip, Value};

/// The place for pages that left the scope of a copy.
const MOVED_OUT: &str = "moved-out";
/// The same, for a copy of the scope that has this very name.
const MOVED_OUT_TOO: &str = "moved-out-too";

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
    /// How many steps of that commit are still to come. A page that comes into the scope brings its old versions one by
    /// one, and until then it is not whole.
    #[serde(default, skip_serializing_if = "is_none")]
    pub left: u64,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde asks with a reference")]
fn is_none(left: &u64) -> bool {
    *left == 0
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

    /// Where a copy puts a page that left its scope. It keeps what it has of the page, because no version is ever deleted, and
    /// does not say where the page is at the ledger. `id` is the one that it has there.
    pub fn moved_out(scope: &Key, key: &Key, fact: &Fact, id: &FactId) -> Key {
        let place = Self::place_outside(scope);
        let id = id.address();
        let name = id.as_str().rsplit('/').next().unwrap_or_default();
        // A store takes a review and a tip only in a place for them.
        Key::known(if key.is_within(&Review::place()) {
            format!("{}/{name}", Review::scope(&place))
        } else if Tip::read(fact).is_some() {
            format!("{place}/{}/{name}", Tip::FOLDER)
        } else {
            format!("{place}/{name}")
        })
    }

    /// The id at the ledger of a page that left this scope, if this key says so.
    pub fn id_outside(scope: &Key, key: &Key) -> Option<FactId> {
        let place = Self::place_outside(scope);
        if !key.is_within(&place) && !key.is_within(&Review::scope(&place)) {
            return None;
        }
        let name = key.as_str().rsplit('/').next()?;
        FactId::at(&Key::known(format!("{}/{name}", FactId::SCOPE)))
    }

    /// Whether a key can be of a page that left some scope. Only a copy has such pages.
    pub fn may_be_outside(key: &Key) -> bool {
        key.as_str().split('/').next().is_some_and(|first| first == MOVED_OUT || first == MOVED_OUT_TOO)
    }

    fn place_outside(scope: &Key) -> Key {
        let is_taken = scope.as_str().split('/').next() == Some(MOVED_OUT);
        Key::known(if is_taken { MOVED_OUT_TOO } else { MOVED_OUT }.into())
    }
}
