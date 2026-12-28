use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::reserved::RUN;
use crate::{Dependency, Fact, FactId, Key, Kind, Status, Timestamp, Version};

/// One use of a playbook in one scope. It is the value of a fact below `sys/runs/`, under the name `_run`.
///
/// It does not say how far it is. That is worked out from its tasks and from what people decided.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    /// The playbook, or the steps of a page, at the version that a person had approved when it started.
    pub playbook: Dependency,
    /// Where its work belongs: this key and everything below it.
    pub scope: Key,
    /// Which artifact each kind of the playbook is.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub works_on: BTreeMap<String, Key>,
    /// Who started it. On a server this comes from the key, never from the request.
    pub started_by: String,
    /// When it started.
    pub started_at: Timestamp,
    /// Why, if whoever started it said so.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
    /// The task of each step, by the name of the step.
    pub tasks: BTreeMap<String, Key>,
    /// The steps that a person skipped, and why.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub skipped: BTreeMap<String, Said>,
    /// Who stopped it, and why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped: Option<Said>,
    /// Its own page, if it follows the steps of a page. It is a link, because a page gets its id only with the commit that
    /// also writes this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<Dependency>,
    /// The page below which its own page was made. The next run of the same work goes there too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<Dependency>,
    /// Each time that it was sent back to an earlier step, the oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sent_back: Vec<SentBack>,
}

/// A run that was sent back, because something in it was not right.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentBack {
    /// The step that it was at.
    pub from: String,
    /// The step that is done again, with all after it.
    pub to: String,
    /// Who, when and why.
    pub said: Said,
    /// The new pages that its agent wrote in this step and sent along. They are no results, so no yes is about them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gave: Vec<Dependency>,
}

/// What a person said about a run.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Said {
    /// Who.
    pub by: String,
    /// When.
    pub at: Timestamp,
    /// The reason.
    pub why: String,
}

/// The step of a run that a task is, or that it is a part of.
///
/// What the playbook says of the step is copied from the version that the run names, which never changes.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepOf {
    /// The run.
    pub run: Key,
    /// The name of the step.
    pub name: String,
    /// Whether the work of the step asked for this task. Then the step can end without it, and it promises nothing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub part: bool,
    /// The artifacts that it reads.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reads: Vec<Key>,
    /// The artifacts that it must change, or say why not.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gives: Vec<Key>,
    /// Whether a person must approve what it gave before the next step starts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub needs_yes: bool,
    /// The steps whose agents must not do it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_by: Vec<String>,
    /// The artifacts that it left as they are, and why.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stays: Vec<Stays>,
    /// What it ended with before a no opened it again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub earlier: Vec<Dependency>,
    /// Whether it is the yes of a person to what the steps before it made. Only a person ends it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_yes: bool,
    /// The page below which a new page of this step goes, if the approved words name one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<FactId>,
}

/// An artifact in which a step had nothing to change.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stays {
    /// The artifact.
    pub key: Key,
    /// The version that was the newest then.
    pub version: Version,
    /// Why it holds.
    pub why: String,
}

impl Run {
    /// Every run is below this key.
    pub const SCOPE: &str = "sys/runs";

    /// Reads the run that a fact holds, if it holds one.
    pub fn read(fact: &Fact) -> Option<Self> {
        let fields: &serde_json::Map<String, Value> =
            fact.value.as_object().filter(|fields| fields.len() == 1)?;
        Self::deserialize(fields.get(RUN)?).ok()
    }

    /// The fact to store.
    pub fn fact(&self) -> Fact {
        Fact::new(json!({RUN: self}), Kind::Asserted, Status::Supported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{belongs_to_tasks, is_kept, mark};

    fn key(text: &str) -> Key {
        Key::parse(text).unwrap()
    }

    fn run() -> Run {
        Run {
            playbook: Dependency::new(key("sales/playbooks/win"), Version(1)),
            scope: key("sales/blue-cafe"),
            works_on: BTreeMap::from([("offer".into(), key("sales/blue-cafe/offer"))]),
            started_by: "people/ana".into(),
            started_at: Timestamp::from_millis(0).unwrap(),
            why: String::new(),
            tasks: BTreeMap::from([("offer".into(), key("sys/tasks/2026-03-01-1f0c/offer"))]),
            skipped: BTreeMap::new(),
            stopped: None,
            page: None,
            list: None,
            sent_back: Vec::new(),
        }
    }

    #[test]
    fn a_run_is_read_as_it_was_written() {
        let run = run();
        assert_eq!(Run::read(&run.fact()), Some(run.clone()));
        assert_eq!(mark(&run.fact().value), Some("_run"));
        let mut beside = run.fact();
        beside.value["more"] = json!(1);
        assert_eq!(Run::read(&beside), None, "the mark must be alone");
    }

    #[test]
    fn nobody_can_write_how_far_a_run_is() {
        let mut fact = run().fact();
        fact.value["_run"]["state"] = json!("done");
        assert_eq!(Run::read(&fact), None);
        let at = key("sys/runs/2026-03-01-1f0c");
        assert!(is_kept(&at) && belongs_to_tasks(&at), "only a team writes it");
    }
}
