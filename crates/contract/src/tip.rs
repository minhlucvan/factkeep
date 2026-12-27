use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::artifact::{InvalidShape, unwrap, wrap};
use crate::reserved::TIP;
use crate::{Fact, Key};

/// What an agent learned: when it applies, what to do, and what would end it. It is the value of a fact, under the
/// single name `_tip`, at `prices/tips/round-down`, or `tips/round-down` for the whole workspace.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tip {
    /// What a person calls it.
    pub title: String,
    /// When it applies.
    pub when: String,
    /// What to do.
    #[serde(rename = "do")]
    pub what: String,
    /// Why it works.
    pub why: String,
    /// When not to use it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_when: Option<String>,
    /// What would show that it is wrong.
    pub ends_if: String,
}

impl Tip {
    /// The folder of a scope that holds its tips.
    pub const FOLDER: &str = "tips";
    /// The longest title, in characters.
    pub const LONGEST_TITLE: usize = 200;
    /// The longest of the other parts, in characters. Several tips come with each task, and all are read.
    pub const LONGEST_PART: usize = 2_000;

    /// Reads the tip in a fact. `None` means that the fact is not a tip.
    pub fn read(fact: &Fact) -> Option<Result<Self, InvalidShape>> {
        Self::read_value(&fact.value)
    }

    pub(crate) fn read_value(value: &Value) -> Option<Result<Self, InvalidShape>> {
        Some(unwrap::<Self>(value, TIP)?.and_then(|tip| match tip.problem() {
            Some(problem) => Err(InvalidShape { mark: TIP, problem }),
            None => Ok(tip),
        }))
    }

    /// The value to store.
    pub fn to_value(&self) -> Value {
        wrap(self, TIP)
    }

    /// Where the tips of a scope are, or those of the whole workspace.
    pub fn place(scope: Option<&Key>) -> Key {
        Key::known(scope.map_or_else(|| Self::FOLDER.into(), |scope| format!("{scope}/{}", Self::FOLDER)))
    }

    /// Whether a tip can be at this key.
    pub fn is_place(key: &Key) -> bool {
        key.as_str().rsplit('/').nth(1) == Some(Self::FOLDER)
    }

    fn problem(&self) -> Option<String> {
        let not_when = self.not_when.as_deref().map(|text| ("not_when", text));
        let parts = [
            ("title", self.title.as_str()),
            ("when", &self.when),
            ("do", &self.what),
            ("why", &self.why),
            ("ends_if", &self.ends_if),
        ];
        parts.into_iter().chain(not_when).find_map(|(name, text)| {
            let most = if name == "title" { Self::LONGEST_TITLE } else { Self::LONGEST_PART };
            if text.trim().is_empty() {
                Some(format!("`{name}` is empty: say it in words"))
            } else if text.chars().count() > most {
                Some(format!("`{name}` has more than {most} characters: say it shorter"))
            } else {
                None
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{Kind, Status, StoreError, Write};

    fn whole() -> Value {
        json!({"title": "Round down", "when": "A price has a fraction", "do": "Drop it", "why": "The shop does",
            "ends_if": "The shop rounds up"})
    }

    fn check(key: &str, value: Value) -> Result<(), StoreError> {
        let fact = Fact::new(value, Kind::Derived, Status::Proposed);
        Write { key: Key::parse(key).unwrap(), fact }.check()
    }

    /// Scenario: tips: A part has no words
    #[test]
    fn a_part_without_words_is_named() {
        for part in ["title", "when", "do", "why", "ends_if"] {
            for empty in [json!(""), json!(" \n"), json!("x".repeat(2_001)), Value::Null] {
                let mut tip = whole();
                tip[part] = empty.clone();
                if empty.is_null() {
                    tip.as_object_mut().unwrap().remove(part);
                }
                let refused = check("prices/tips/a", json!({"_tip": tip})).unwrap_err();
                let refused = refused.to_string();
                assert!(refused.contains(&format!("`{part}`")), "{part}, {empty}: {refused}");
            }
        }
        let mut tip = whole();
        tip["not_when"] = json!(" ");
        let refused = check("tips/a", json!({"_tip": tip})).unwrap_err().to_string();
        assert!(refused.contains("`not_when`"), "{refused}");
    }

    #[test]
    fn a_tip_is_in_a_folder_of_its_own() {
        let value = json!({"_tip": whole()});
        for good in ["tips/a", "prices/tips/a", "prices/energy/tips/a"] {
            check(good, value.clone()).unwrap();
        }
        for bad in ["a", "tips", "prices/tips", "prices/a", "prices/tips/a/b", "mytips/a"] {
            let refused = check(bad, value.clone()).unwrap_err().to_string();
            assert!(refused.contains("/tips/"), "{refused}");
        }
        // Whatever else lies there is no tip, and no harm.
        check("prices/tips/a", json!(1)).unwrap();
    }

    #[test]
    fn it_is_read_back() {
        let fact = Fact::new(json!({"_tip": whole()}), Kind::Derived, Status::Proposed);
        let tip = Tip::read(&fact).unwrap().unwrap();
        assert_eq!((tip.what.as_str(), tip.to_value()), ("Drop it", fact.value));
        assert!(Tip::read(&Fact::new(1, Kind::Derived, Status::Proposed)).is_none());
    }

    /// Scenario: tips: Someone writes the old name
    #[test]
    fn the_old_name_is_refused_and_says_the_new_one() {
        check("prices/tips/a", json!({"_tip": whole()})).unwrap();
        for key in ["prices/playbooks/a", "prices/tips/a", "prices/a"] {
            for old in [json!({"_playbook": whole()}), json!({"_playbook": 1})] {
                let refused = check(key, old).unwrap_err().to_string();
                assert!(refused.contains("is a tip now") && refused.contains("`_tip`"), "{refused}");
            }
        }
        // What has more names is data of its own, as always. And reading never looks at names.
        check("prices/a", json!({"_playbook": 1, "more": 2})).unwrap();
        let old = Fact::new(json!({"_playbook": whole()}), Kind::Derived, Status::Proposed);
        assert_eq!(crate::mark(&old.value), None, "an old fact is read as any other data");
    }
}
