use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Dependency, Key};

/// How a kind of work is done, as `playbook.toml` in a folder says. The folder lies at `sales/playbooks/win-a-customer`,
/// or at `playbooks/win-a-customer` for the whole workspace.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Playbook {
    /// What a person calls it.
    pub title: String,
    /// When to use it.
    pub when: String,
    /// The person who looks after it. Without one it is refused, in words that ask for a person.
    #[serde(default)]
    pub owner: Option<Key>,
    /// What nobody may do in any step.
    #[serde(default)]
    pub never: Vec<String>,
    /// The kinds of artifacts it works on, and what each is. A run says which artifact each one is.
    #[serde(default)]
    pub works_on: BTreeMap<String, String>,
    /// What is done, in the order in which people read it.
    #[serde(default)]
    pub steps: Vec<PlaybookStep>,
    /// The playbook that this one was copied from.
    #[serde(default)]
    pub based_on: Option<Dependency>,
}

/// One step of a playbook.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaybookStep {
    /// Its name in this playbook, of `a-z`, `0-9` and `-`.
    pub name: String,
    /// What a person calls it.
    pub title: String,
    /// What done looks like. An empty one is refused with the name of the step.
    #[serde(default)]
    pub done_when: String,
    /// The agent it is for. Without one, any agent may take it.
    #[serde(default, rename = "for")]
    pub agent: Option<Key>,
    /// The steps that come first.
    #[serde(default)]
    pub after: Vec<String>,
    /// The kinds of artifacts that it reads.
    #[serde(default)]
    pub reads: Vec<String>,
    /// The kinds of artifacts that it changes.
    #[serde(default)]
    pub gives: Vec<String>,
    /// Whether a person must approve what it gave before the next step starts.
    #[serde(default)]
    pub needs_yes: bool,
    /// The steps whose agents must not do this one.
    #[serde(default)]
    pub not_by: Vec<String>,
    /// A file of the folder that says more.
    #[serde(default)]
    pub details: Option<String>,
}

impl Playbook {
    /// The file that says what a playbook is.
    pub const FILE: &str = "playbook.toml";
    /// The folder of a scope that holds its playbooks.
    pub const FOLDER: &str = "playbooks";

    /// Whether a playbook can be at this key.
    pub fn is_place(key: &Key) -> bool {
        key.as_str().rsplit('/').nth(1) == Some(Self::FOLDER)
    }

    /// The scope that it applies in, or `None` for the whole workspace.
    pub fn scope(key: &Key) -> Option<Key> {
        let (place, _) = key.as_str().rsplit_once('/')?;
        place.strip_suffix(Self::FOLDER)?.strip_suffix('/').map(|scope| Key::known(scope.into()))
    }

    /// Where a playbook with this name is looked for, the nearest first: in the scope, in each one above, and in the
    /// workspace. The name is the last part of its key.
    pub fn places(scope: &Key, name: &Key) -> Vec<Key> {
        let above = std::iter::successors(Some(scope.as_str()), |scope| {
            scope.rsplit_once('/').map(|(above, _)| above)
        });
        let places = above.map(|scope| format!("{scope}/{}/{name}", Self::FOLDER));
        places.chain([format!("{}/{name}", Self::FOLDER)]).map(Key::known).collect()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn key(text: &str) -> Key {
        Key::parse(text).unwrap()
    }

    #[test]
    fn a_playbook_lies_in_its_scope() {
        for (at, scope) in [
            ("playbooks/win", None),
            ("sales/playbooks/win", Some("sales")),
            ("sales/tea/playbooks/win", Some("sales/tea")),
        ] {
            assert!(Playbook::is_place(&key(at)), "{at}");
            assert_eq!(Playbook::scope(&key(at)), scope.map(key), "{at}");
        }
        for other in ["playbooks", "win", "sales/playbooks/win/more", "sales/myplaybooks/win"] {
            assert!(!Playbook::is_place(&key(other)), "{other}");
        }
    }

    #[test]
    fn the_nearest_place_comes_first() {
        let places = Playbook::places(&key("sales/blue-cafe"), &key("win"));
        let names: Vec<&str> = places.iter().map(Key::as_str).collect();
        assert_eq!(names, ["sales/blue-cafe/playbooks/win", "sales/playbooks/win", "playbooks/win"]);
    }

    #[test]
    fn a_word_that_is_not_known_is_refused() {
        let step = json!({"name": "a", "title": "A", "done_when": "It is there"});
        let whole = json!({"title": "T", "when": "W", "owner": "people/ana", "steps": [step]});
        let read = |value: &serde_json::Value| serde_json::from_value::<Playbook>(value.clone());
        assert_eq!(read(&whole).unwrap().steps[0].name, "a");
        let mut more = whole.clone();
        more["outcome"] = json!("money");
        assert!(read(&more).unwrap_err().to_string().contains("`outcome`"));
        let mut more = whole;
        more["steps"][0]["need_yes"] = json!(true);
        assert!(read(&more).unwrap_err().to_string().contains("`need_yes`"));
    }
}
