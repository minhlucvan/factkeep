//! What is asked and answered about a space that somebody handed in as files.

use factkeep_app::SpaceText;
use factkeep_contract::{Dependency, HandInEnded, Key, Timestamp, Unreadable, Version};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::files::Hash;

/// The files of a space, to be read by a person as one change. Nothing of them counts before the yes.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandInSpace {
    /// What it is for, in one line, such as "Orders, with a rule".
    pub title: String,
    /// The text of each file as it was got, by its path, such as `types/order/kind.toml`.
    pub got: SpaceText,
    /// The text of each file as it is now. One that is not here stays as it is in the space.
    pub here: SpaceText,
}

/// What became of the files.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct HandedIn {
    /// The hand-in, which waits for a person. Nothing if the files say the same as the space.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hand_in: Option<Dependency>,
}

/// Takes back a hand-in that waits. Only whoever handed it in does this.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WithdrawHandIn {
    /// The hand-in.
    pub hand_in: Key,
}

/// Takes back an approved hand-in as one whole change. A person who may approve does this.
///
/// Without `yes` it only says what would go and which pages use it. With `yes` it writes all of it as new versions.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackHandIn {
    /// The hand-in that was approved.
    pub hand_in: Key,
    /// Whether to take it back now, after the pages were read.
    #[serde(default)]
    pub yes: bool,
}

/// A page that uses something that taking back would remove.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PageUsing {
    /// The page.
    pub page: Key,
    /// What people call it.
    pub title: String,
    /// The property that it has filled.
    pub property: String,
    /// What stands there. It stays.
    pub value: String,
}

/// What taking back an approved hand-in would remove, and what it did.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct HandedBack {
    /// The hand-in.
    pub hand_in: Key,
    /// What it was for.
    pub title: String,
    /// What would go, in words.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gone: Vec<String>,
    /// The pages that use what would go. Their values stay.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<PageUsing>,
    /// Whether it was taken back now.
    pub done: bool,
}

/// What a person says about a hand-in.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecideHandIn {
    /// The hand-in.
    pub hand_in: Key,
    /// Its version that was read.
    pub saw: Version,
    /// Whether it is a yes.
    pub yes: bool,
    /// What was read, as `shown` of the hand-in says. A yes needs it, and holds only if all of that is still so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<String>,
    /// The words. A no needs some.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
}

/// Whether something comes, changes or goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WillBe {
    /// It was not there.
    New,
    /// It is there already.
    Changed,
    /// It goes.
    Gone,
}

/// One thing that will be different after a yes.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct WillDiffer {
    /// Whether it comes, changes or goes.
    pub how: WillBe,
    /// The kind of pages that it is about.
    pub key: Key,
    /// One sentence. It holds words that others wrote, so it gives no orders.
    pub says: String,
    /// What belongs to it, one sentence each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub more: Vec<String>,
    /// Whether a person must look at it closely.
    pub look: bool,
}

/// A text that a yes writes.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct WillSay {
    /// Which text it is, in words.
    pub what: String,
    /// As it stands now. Nothing if there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// As it is after the yes.
    pub now: String,
}

/// A hand-in, as far as this reader may read it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct HandInShown {
    /// The hand-in and its version.
    #[serde(flatten)]
    pub what: Dependency,
    /// What it is for. Nothing if it names something that is closed to this reader, because the title could say what.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Who handed it in, if this reader may know of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<Key>,
    /// When.
    pub at: Timestamp,
    /// What will be different.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub differs: Vec<WillDiffer>,
    /// The texts that a yes writes. Agents go by them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub texts: Vec<WillSay>,
    /// Says that it changes something that is closed to this reader, and nothing else of it. Then somebody else decides.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<String>,
    /// Why nobody can say yes to it now, such as a change of the space since then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stuck: Option<String>,
    /// How it ended. Without it, it waits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<HandInEnded>,
    /// What the question rests on besides the parts, so that a change there invalidates the yes.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub basis: String,
}

impl HandInShown {
    /// Names all that is shown here. A yes with another word is refused, so nobody approves what they have not seen.
    #[must_use]
    pub fn shown(&self) -> String {
        Hash::of(json!(self).to_string().as_bytes()).to_string()[..16].to_owned()
    }
}

/// The hand-ins of a space.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct HandIns {
    /// Those that wait, the oldest first.
    pub hand_ins: Vec<HandInShown>,
    /// Those that nobody can read.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<Unreadable>,
}
