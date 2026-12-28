use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::reserved::STEPS;
use crate::{Fact, FactId, Key, Kind, Status, Timestamp, Version};

/// The steps that were read from the words of a page. It is the value of a fact below `sys/steps/`, under the name
/// `_steps`, and each reading that finds something new is a version.
///
/// Work follows only a version that a person approved. A yes to the page is none to its steps.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Steps {
    /// The page itself, and then each page that filled a role or that a step uses, at the versions that were read.
    pub read_from: Vec<PageRead>,
    /// Who leads the work, if the words name someone. It gives no right.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead: Option<Key>,
    /// What is done, in this order.
    pub steps: Vec<PageStep>,
    /// Who read them. On a server this comes from the key, never from the request.
    pub read_by: String,
    /// When.
    pub read_at: Timestamp,
}

/// A page at the version that was read.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageRead {
    /// The page, wherever it stands.
    pub page: FactId,
    /// The version.
    pub version: Version,
}

/// One step, as the words of a page say it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageStep {
    /// The whole sentence. This is what is done: whoever does the step reads it, and not the title.
    pub says: String,
    /// A few of its words, for a map.
    pub title: String,
    /// The role that the sentence names, such as `Tester`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// The agent or the person who does it. Without one, a person must choose.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who: Option<Key>,
    /// The page to work with, such as a list of checks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uses: Option<FactId>,
    /// The page below which the result goes. Without one it stays with the work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<FactId>,
    /// Whether this step is the yes of a person.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_yes: bool,
}

impl Steps {
    /// The steps of every page are below this key.
    pub const SCOPE: &str = "sys/steps";

    /// Where the steps of this page are kept.
    pub fn key(page: &FactId) -> Key {
        Key::known(format!("{}/{}", Self::SCOPE, page.as_str().to_lowercase()))
    }

    /// The page whose steps are kept at this key. `None` means that it is no place for steps.
    pub fn page(key: &Key) -> Option<FactId> {
        let page = key.as_str().strip_prefix(Self::SCOPE)?.strip_prefix('/')?;
        FactId::parse(&page.to_uppercase()).ok()
    }

    /// Reads the steps that a fact holds, if it holds them.
    pub fn read(fact: &Fact) -> Option<Self> {
        let fields: &serde_json::Map<String, Value> =
            fact.value.as_object().filter(|fields| fields.len() == 1)?;
        Self::deserialize(fields.get(STEPS)?).ok()
    }

    /// The fact to store. It is a proposal until a person decides.
    pub fn fact(&self) -> Fact {
        Fact::new(json!({STEPS: self}), Kind::Asserted, Status::Proposed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{belongs_to_tasks, is_kept, mark};

    fn id(text: &str) -> FactId {
        FactId::parse(text).unwrap()
    }

    fn steps() -> Steps {
        Steps {
            read_from: vec![PageRead { page: id("F1042-K9F2A7QX3M"), version: Version(3) }],
            lead: None,
            steps: vec![PageStep {
                says: "The owner reads all of it and signs it.".into(),
                title: "Reads all of it and signs it".into(),
                role: Some("Owner".into()),
                who: Some(Key::known("people/ana".into())),
                uses: None,
                to: None,
                is_yes: true,
            }],
            read_by: "people/ana".into(),
            read_at: Timestamp::from_millis(0).unwrap(),
        }
    }

    #[test]
    fn steps_are_read_as_they_were_written() {
        let steps = steps();
        assert_eq!(Steps::read(&steps.fact()), Some(steps.clone()));
        assert_eq!(steps.fact().status, Status::Proposed);
        assert_eq!(mark(&steps.fact().value), Some("_steps"));
        let mut beside = steps.fact();
        beside.value["more"] = json!(1);
        assert_eq!(Steps::read(&beside), None, "the mark must be alone");
    }

    #[test]
    fn the_place_of_steps_names_their_page() {
        for page in [id("F1042-K9F2A7QX3M"), id("F7-S3Q2KRWK2P")] {
            let at = Steps::key(&page);
            assert_eq!(Key::parse(at.as_str()), Ok(at.clone()), "a store must take it");
            assert_eq!(Steps::page(&at), Some(page));
        }
        for other in ["sys/steps", "sys/steps/web", "sys/stepsf1042-k9f2a7qx3m", "sys/runs/f1042-k9f2a7qx3m"]
        {
            assert_eq!(Steps::page(&Key::known(other.into())), None, "{other}");
        }
    }

    #[test]
    fn only_a_team_writes_steps() {
        let at = Steps::key(&id("F1042-K9F2A7QX3M"));
        assert!(is_kept(&at) && belongs_to_tasks(&at));
        assert_eq!(crate::reserved::check(&at, &steps().fact().value), Ok(()));
    }
}
