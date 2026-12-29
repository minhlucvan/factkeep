use std::collections::BTreeMap;

use crate::artifact::{unwrap, wrap};
use crate::reserved::MEMBER;
use crate::{Fact, Key, Kind, Status, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What the file `agent.toml` in the folder of an agent says beside its handbook. An agent without that file writes, and
/// needs a window.
///
/// Only the version of the folder that a person approved counts.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Seat {
    /// What it may do here. The server holds it to this.
    pub place: Sees,
    /// Whether it works in a window of its own. If not, it is answered beside another agent.
    pub window: bool,
    /// The bundle whose harness runs it, such as `plugins/dsh`. Then `window` does not count. This starts nothing by
    /// itself: the computer of a runner must allow the bundle and the agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runs: Option<Key>,
    /// What it may do with each tool on its own computer, by any name, such as `email`. It is told so, and nobody can
    /// enforce it from here.
    pub tools: BTreeMap<String, Leave>,
}

/// What an agent may do in its workspace.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sees {
    /// It reads, and answers questions. Nothing else.
    Sees,
    /// It also does tasks, and writes pages.
    #[default]
    Writes,
}

/// What an agent is told about a tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Leave {
    /// It does not use it.
    No,
    /// It asks a person first.
    Asks,
    /// It uses it by itself.
    Alone,
}

/// What a person decided about an agent in the team. It is the value of the fact `sys/` and the key of the agent, such as
/// `sys/agents/writer`, under the name `_member`. An agent without one is in the team.
///
/// How many results were read is not here. That is worked out from the decisions about its results.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
    /// How it stands.
    pub stands: Stands,
    /// The person who decided. On a server this comes from the key, never from the request.
    pub by: String,
    /// When. A trial counts the results since then.
    pub at: Timestamp,
}

/// How an agent stands in the team.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stands {
    /// Its results need no yes of their own.
    Team,
    /// Each of its results waits for a yes, until a person has read so many and decides.
    Trial {
        /// How many to read.
        results: u32,
    },
    /// It gets no work and writes nothing.
    Out,
}

impl Default for Seat {
    fn default() -> Self {
        Self { place: Sees::default(), window: true, runs: None, tools: BTreeMap::new() }
    }
}

impl Seat {
    /// The file in the folder of an agent.
    pub const FILE: &str = "agent.toml";
}

impl Member {
    /// Everything about members is below this key.
    pub const SCOPE: &str = "sys/agents";
    /// How many results a trial has, unless someone says otherwise.
    pub const RESULTS: u32 = 5;

    /// Where the decision about an agent is. `None` if this is not the key of an agent.
    pub fn key(agent: &Key) -> Option<Key> {
        agent.as_str().starts_with("agents/").then(|| Key::known(format!("sys/{agent}")))
    }

    /// Reads the decision that a fact holds, if it holds one.
    pub fn read(fact: &Fact) -> Option<Self> {
        unwrap(&fact.value, MEMBER)?.ok()
    }

    /// The fact to store.
    pub fn fact(&self) -> Fact {
        Fact::new(wrap(self, MEMBER), Kind::Asserted, Status::Supported)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::{belongs_to_tasks, is_kept, mark};

    fn key(text: &str) -> Key {
        Key::parse(text).unwrap()
    }

    #[test]
    fn a_decision_about_an_agent_is_read_as_it_was_written() {
        for stands in [Stands::Team, Stands::Trial { results: Member::RESULTS }, Stands::Out] {
            let member = Member { stands, by: "people/ana".into(), at: Timestamp::from_millis(0).unwrap() };
            assert_eq!(Member::read(&member.fact()), Some(member.clone()));
            assert_eq!(mark(&member.fact().value), Some("_member"));
        }
        let trial: Value =
            json!({"stands": {"trial": {"results": 5}}, "by": "people/ana", "at": "2026-03-01T00:00:00Z"});
        assert!(serde_json::from_value::<Member>(trial).is_ok());
    }

    #[test]
    fn only_a_team_writes_who_is_in_it() {
        let at = Member::key(&key("agents/writer")).unwrap();
        assert_eq!(at, key("sys/agents/writer"));
        assert!(is_kept(&at) && belongs_to_tasks(&at));
        for other in ["people/ana", "agents", "notes/agents/writer"] {
            assert_eq!(Member::key(&key(other)), None, "{other}");
        }
    }

    #[test]
    fn an_agent_that_says_nothing_works_as_before() {
        let read = |value: Value| serde_json::from_value::<Seat>(value);
        assert_eq!(
            read(json!({})).unwrap(),
            Seat { place: Sees::Writes, window: true, runs: None, tools: BTreeMap::new() }
        );
        let seat = read(json!({"place": "sees", "window": false, "tools": {"email": "asks"}})).unwrap();
        assert_eq!((seat.place, seat.window, seat.tools["email"]), (Sees::Sees, false, Leave::Asks));
        // Which bundle runs it, if a person does not open a window for it.
        let seat = read(json!({"runs": "plugins/dsh"})).unwrap();
        assert_eq!(serde_json::to_value(&seat).unwrap()["runs"], "plugins/dsh");
        let old = serde_json::to_value(Seat::default()).unwrap();
        assert!(old.get("runs").is_none(), "an agent from before says nothing of it: {old}");
        assert!(read(json!({"runs": "../dsh"})).is_err());
        for wrong in [json!({"place": "approves"}), json!({"tools": {"email": "maybe"}}), json!({"right": 1})]
        {
            assert!(read(wrong.clone()).is_err(), "{wrong}");
        }
    }
}
