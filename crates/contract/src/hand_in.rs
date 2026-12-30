//! Many changes of how a space is built, handed in as one.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::artifact::{unwrap, wrap};
use crate::reserved::HAND_IN;
use crate::{Fact, InvalidShape, Key, Kind, Status, Version};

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
    /// The page that stands there after the yes, as the value of its fact.
    pub now: Value,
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
        let part = |key: &&str| HandedPart { key: Key::parse(key).unwrap(), saw: None, now: json!(1) };
        HandIn { title: title.into(), parts: keys.iter().map(part).collect() }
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
