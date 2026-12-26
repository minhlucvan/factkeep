use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::artifact::{InvalidShape, unwrap, wrap};
use crate::reserved::PLAYBOOK;
use crate::{Fact, Key};

/// What an agent learned: when it applies, what to do, and what would end it. It is the value of a fact, under the
/// single name `_playbook`, at `prices/playbooks/round-down`, or `playbooks/round-down` for the whole workspace.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Playbook {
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

impl Playbook {
    /// The folder of a scope that holds its playbooks.
    pub const FOLDER: &str = "playbooks";
    /// The longest title, in characters.
    pub const LONGEST_TITLE: usize = 200;
    /// The longest of the other parts, in characters. Several playbooks come with each task, and all are read.
    pub const LONGEST_PART: usize = 2_000;

    /// Reads the playbook in a fact. `None` means that the fact is not a playbook.
    pub fn read(fact: &Fact) -> Option<Result<Self, InvalidShape>> {
        Self::read_value(&fact.value)
    }

    pub(crate) fn read_value(value: &Value) -> Option<Result<Self, InvalidShape>> {
        Some(unwrap::<Self>(value, PLAYBOOK)?.and_then(|playbook| match playbook.problem() {
            Some(problem) => Err(InvalidShape { mark: PLAYBOOK, problem }),
            None => Ok(playbook),
        }))
    }

    /// The value to store.
    pub fn to_value(&self) -> Value {
        wrap(self, PLAYBOOK)
    }

    /// Where the playbooks of a scope are, or those of the whole workspace.
    pub fn place(scope: Option<&Key>) -> Key {
        Key::known(scope.map_or_else(|| Self::FOLDER.into(), |scope| format!("{scope}/{}", Self::FOLDER)))
    }

    /// Whether a playbook can be at this key.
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

    /// Scenario: playbooks: A part has no words
    #[test]
    fn a_part_without_words_is_named() {
        for part in ["title", "when", "do", "why", "ends_if"] {
            for empty in [json!(""), json!(" \n"), json!("x".repeat(2_001)), Value::Null] {
                let mut playbook = whole();
                playbook[part] = empty.clone();
                if empty.is_null() {
                    playbook.as_object_mut().unwrap().remove(part);
                }
                let refused = check("prices/playbooks/a", json!({"_playbook": playbook})).unwrap_err();
                let refused = refused.to_string();
                assert!(refused.contains(&format!("`{part}`")), "{part}, {empty}: {refused}");
            }
        }
        let mut playbook = whole();
        playbook["not_when"] = json!(" ");
        let refused = check("playbooks/a", json!({"_playbook": playbook})).unwrap_err().to_string();
        assert!(refused.contains("`not_when`"), "{refused}");
    }

    #[test]
    fn a_playbook_is_in_a_folder_of_its_own() {
        let value = json!({"_playbook": whole()});
        for good in ["playbooks/a", "prices/playbooks/a", "prices/energy/playbooks/a"] {
            check(good, value.clone()).unwrap();
        }
        for bad in ["a", "playbooks", "prices/playbooks", "prices/a", "prices/playbooks/a/b", "myplaybooks/a"]
        {
            let refused = check(bad, value.clone()).unwrap_err().to_string();
            assert!(refused.contains("/playbooks/"), "{refused}");
        }
        // Whatever else lies there is no playbook, and no harm.
        check("prices/playbooks/a", json!(1)).unwrap();
    }

    #[test]
    fn it_is_read_back() {
        let fact = Fact::new(json!({"_playbook": whole()}), Kind::Derived, Status::Proposed);
        let playbook = Playbook::read(&fact).unwrap().unwrap();
        assert_eq!((playbook.what.as_str(), playbook.to_value()), ("Drop it", fact.value));
        assert!(Playbook::read(&Fact::new(1, Kind::Derived, Status::Proposed)).is_none());
    }
}
