//! Many changes of how a space is built, handed in as one.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::artifact::{unwrap, wrap};
use crate::reserved::HAND_IN;
use crate::{Fact, InvalidShape, Key, Kind, KindCheck, Property, Sentence, Status, Timestamp, Version};

/// What somebody hands in to be read, and approved or refused, as one change. It is the value of a fact under the single
/// name `_hand_in`, below `sys/hand-ins/`.
///
/// Nothing of it stands in the space before the yes. The yes is for one version of this fact, and writes all of its parts
/// in one commit.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandIn {
    /// What it is for, in one line, such as "Orders, with a screen and a rule".
    pub title: String,
    /// What it writes, each address once.
    pub parts: Vec<HandedPart>,
    /// How it ended. Without it, it waits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<HandInEnded>,
}

/// How a hand-in ended. This is written in the same commit as all that a yes writes, so it can never be approved twice.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandInEnded {
    /// What happened.
    pub how: HandInEnd,
    /// Who did it.
    pub by: Key,
    /// When.
    pub at: Timestamp,
    /// What they said. A no has some words.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
}

/// The ways in which a hand-in ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandInEnd {
    /// A person said yes, and all of it counts.
    Yes,
    /// A person said no, or wants something else.
    No,
    /// Whoever handed it in took it back.
    Withdrawn,
    /// A person took back what they had approved, as one new version.
    Back,
}

/// One thing that a hand-in writes.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandedPart {
    /// Where.
    pub key: Key,
    /// The version that it was made from. Nothing if there was none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saw: Option<Version>,
    /// What stands there after the yes. All else that is stored there stays as it is.
    pub now: HandedNow,
}

/// What a hand-in says of one address, and nothing that it does not say.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum HandedNow {
    /// The page of a kind, or the text that its new pages begin with.
    Page {
        /// What people call it.
        title: String,
        /// Its text. Without it, what stands there stays.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// What a kind has and does.
    Kind(HandedKind),
    /// A folder of files, such as a view or a mandate, byte for byte.
    Files {
        /// What people call it.
        title: String,
        /// Each file of the folder, by its name within it, such as `view.toml`.
        files: std::collections::BTreeMap<String, String>,
    },
}

/// What a kind has and does, as whoever handed it in sees it.
///
/// What is closed to them is not in it. In its place stands only a mark, and the yes puts back what is stored there. So
/// nobody has to keep closed content away from a reader in a second place.
#[derive(Clone, Debug, Default, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandedKind {
    /// What each page has.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub properties: Vec<Property>,
    /// What it does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub does: Vec<Sentence>,
    /// What must hold on each page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<KindCheck>,
    /// Who works with it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub works: Vec<Key>,
    /// For each mark in `works`, in order: which one of the stored ones it is, from 0.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closed_works: Vec<usize>,
}

impl HandIn {
    /// All of them are below this key.
    pub const SCOPE: &str = "sys/hand-ins";
    /// The most letters of a title.
    pub const MOST_TITLE: usize = 200;
    /// The most parts of one.
    pub const MOST_PARTS: usize = 500;

    /// Why this cannot be kept, or nothing. Whoever writes refuses it.
    #[must_use]
    pub fn problem(&self) -> Option<String> {
        let is_line = !self.title.trim().is_empty()
            && self.title.chars().count() <= Self::MOST_TITLE
            && !self.title.chars().any(char::is_control);
        if !is_line {
            return Some(format!("say in one line of at most {} letters what it is for", Self::MOST_TITLE));
        }
        if self.parts.is_empty() {
            return Some("nothing is different, so there is nothing to hand in".into());
        }
        if self.parts.len() > Self::MOST_PARTS {
            let most = Self::MOST_PARTS;
            return Some(format!("a hand-in has at most {most} parts, and this has {}", self.parts.len()));
        }
        let twice = self
            .parts
            .iter()
            .enumerate()
            .find(|(at, one)| self.parts[..*at].iter().any(|other| other.key == one.key));
        twice.map(|(_, one)| format!("`{}` is in it twice: write each address once", one.key))
    }

    /// The one that a fact holds, if its value has the mark.
    #[must_use]
    pub fn read(fact: &Fact) -> Option<Result<Self, InvalidShape>> {
        unwrap(&fact.value, HAND_IN)
    }

    /// The fact to store. It waits for a person.
    #[must_use]
    pub fn fact(&self) -> Fact {
        Fact::new(wrap(self, HAND_IN), Kind::Derived, Status::Proposed)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn one(title: &str, keys: &[&str]) -> HandIn {
        let part = |key: &&str| HandedPart {
            key: Key::parse(key).unwrap(),
            saw: None,
            now: HandedNow::Page { title: "Order".into(), text: None },
        };
        HandIn { title: title.into(), parts: keys.iter().map(part).collect(), ended: None }
    }

    /// Scenario: space-code: The yes
    #[test]
    fn what_is_stored_is_read_as_it_was() {
        let all = one("Orders", &["types/order", "types/order/begins"]);
        assert_eq!(all.problem(), None);
        assert_eq!(HandIn::read(&all.fact()).unwrap().unwrap(), all);
        assert_eq!(all.fact().status, Status::Proposed);
        assert!(HandIn::read(&Fact::new(json!({"a": 1}), Kind::Derived, Status::Proposed)).is_none());
        let wrong = Fact::new(json!({HAND_IN: {"title": "x"}}), Kind::Derived, Status::Proposed);
        assert!(HandIn::read(&wrong).unwrap().is_err());
    }

    #[test]
    fn what_cannot_be_kept() {
        for (title, keys, why) in [
            ("", &["types/a"][..], "in one line"),
            ("Two\nlines", &["types/a"], "in one line"),
            ("Nothing", &[], "nothing is different"),
            ("Twice", &["types/a", "types/a"], "twice"),
        ] {
            assert!(one(title, keys).problem().unwrap().contains(why), "{title}");
        }
    }
}
