//! The one tree in which every page, file and shortcut stands.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Author, CommitId, FactId, Key, Timestamp};

/// Where an item stands, as one entry says it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, JsonSchema, Serialize, Deserialize)]
pub struct Spot {
    /// The item above it. Without one it stands at the top of the space.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<FactId>,
    /// Its own name, which is one part of an address.
    pub name: Key,
    /// Whether it is in the trash by itself. All below it is there with it, and does not say so.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trashed: bool,
}

/// One change of the place of one item. A store only adds them. The newest one up to a commit says where the item stood
/// then.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Entry {
    /// The item.
    pub item: FactId,
    /// The item that this one points to, if it is a shortcut. It is the same in each entry of an item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcut: Option<FactId>,
    /// Where it stood before. Without it the item is new.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was: Option<Spot>,
    /// Where it stands from this commit on.
    pub now: Spot,
    /// The commit.
    pub commit: CommitId,
    /// When the store recorded it.
    pub recorded_at: Timestamp,
    /// Who did it, as far as they said.
    #[serde(default, skip_serializing_if = "Author::is_empty")]
    pub by: Author,
}

/// What an author asks to change in the tree. An address of something that exists is the one before the commit.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Change {
    /// An item goes to another address, with all below it.
    Move {
        /// Where it stands.
        from: Key,
        /// Where it goes.
        to: Key,
    },
    /// A page in which nobody has written yet.
    Make {
        /// Its address.
        at: Key,
        /// It is meant that another item stood there before. Without this word that is refused.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        anew: bool,
    },
    /// A shortcut.
    Shortcut {
        /// Its own address.
        at: Key,
        /// The item it points to.
        to: Key,
    },
    /// An item goes into the trash, with all below it.
    Trash {
        /// Where it stands.
        at: Key,
    },
    /// An item comes back out of the trash.
    BringBack {
        /// The item, because two in the trash can have the same address.
        item: FactId,
        /// Another address, if it cannot go back to its own.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<Key>,
    },
}

/// What stands at `key` has not moved since a commit, nor has anything above it. Else the whole commit is refused.
///
/// It is what [`Expected`](crate::Expected) is for a version. Who checked a right, or read a page before they said yes,
/// names the commit at which they did.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Still {
    /// The address.
    pub key: Key,
    /// The commit that its author saw.
    pub since: CommitId,
}

/// Names an item, and no version of it. A type and a relation use it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pointer {
    /// The address as it was written. The item may have moved since.
    pub key: Key,
    /// The item. If it is there, it counts and not the address. The program that saves the pointer fills it in, except in
    /// a note of a vault, where only the address stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
}
