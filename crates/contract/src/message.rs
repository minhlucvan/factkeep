use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::artifact::{unwrap, wrap};
use crate::reserved::MESSAGE;
use crate::{Fact, Key, Kind, Status, Timestamp};

/// Something said to an agent that a harness runs, and what became of it. It is the value of a fact below
/// `sys/messages/` and the key of the agent, under the single name `_message`.
///
/// A later version says what became of it. The words never change.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Message {
    /// What.
    pub says: Saying,
    /// Who. On a server this comes from the key, never from the request.
    pub by: String,
    /// When.
    pub at: Timestamp,
    /// How far it is.
    pub state: Heard,
}

/// What a person says to an agent.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Saying {
    /// Words, which it answers.
    Words {
        /// The words.
        text: String,
        /// Whether it stops what it does and hears this at once. If not, it hears them after its turn.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        now: bool,
    },
    /// It ends its work and all that it started, until someone writes to it or says that it goes on.
    Stop {
        /// Why. A runner that stops an agent by itself says it here.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        why: String,
    },
    /// It may take work again.
    GoOn {},
    /// As `stop`, and it starts no more until someone at its computer turns it on.
    Off {},
    /// It was turned on, at its computer.
    On {},
}

/// How far a message is.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Heard {
    /// No runner has it yet.
    Waits {},
    /// The runner is about to give it to the agent, or has done so.
    Given {
        /// When.
        at: Timestamp,
    },
    /// The agent answered, or the runner did what was said.
    Done {
        /// When.
        at: Timestamp,
        /// The answer to words.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        text: String,
    },
    /// It came to nothing, or nobody knows. It is not given again by itself.
    Lost {
        /// When that was seen.
        at: Timestamp,
        /// Why.
        why: String,
    },
}

/// Why an agent takes no work.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Halt {
    /// Whether it was turned off, so that only someone at its computer turns it on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
    /// Who said so.
    pub by: String,
    /// When.
    pub at: Timestamp,
    /// Why, if that was said.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
    /// Whether its runner has done it. If not, the agent may still work.
    pub arrived: bool,
}

impl Message {
    /// Every message is below this key.
    pub const SCOPE: &str = "sys/messages";

    /// The place of the messages to an agent. `None` if this is not the key of an agent.
    pub fn place(agent: &Key) -> Option<Key> {
        agent.as_str().starts_with("agents/").then(|| Key::known(format!("{}/{agent}", Self::SCOPE)))
    }

    /// The agent that a message at this key is for.
    pub fn to(key: &Key) -> Option<Key> {
        let (agent, _) = key.as_str().strip_prefix(Self::SCOPE)?.strip_prefix('/')?.rsplit_once('/')?;
        Key::parse(agent).ok().filter(|agent| agent.as_str().starts_with("agents/"))
    }

    /// Reads the message that a fact holds, if it holds one.
    pub fn read(fact: &Fact) -> Option<Self> {
        unwrap(&fact.value, MESSAGE)?.ok()
    }

    /// The fact to store.
    pub fn fact(&self) -> Fact {
        Fact::new(wrap(self, MESSAGE), Kind::Asserted, Status::Supported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{belongs_to_tasks, is_kept, mark};

    fn key(text: &str) -> Key {
        Key::parse(text).unwrap()
    }

    #[test]
    fn a_message_is_read_as_it_was_written() {
        let at = Timestamp::from_millis(0).unwrap();
        for says in [
            Saying::Words { text: "Which files?".into(), now: true },
            Saying::Stop { why: String::new() },
            Saying::GoOn {},
            Saying::Off {},
            Saying::On {},
        ] {
            for state in [
                Heard::Waits {},
                Heard::Given { at },
                Heard::Done { at, text: "Two.".into() },
                Heard::Lost { at, why: "It was killed".into() },
            ] {
                let message = Message { says: says.clone(), by: "people/ana".into(), at, state };
                assert_eq!(Message::read(&message.fact()), Some(message.clone()));
                assert_eq!(mark(&message.fact().value), Some("_message"));
            }
        }
    }

    #[test]
    fn a_message_lies_below_its_agent_and_only_a_team_writes_it() {
        let place = Message::place(&key("agents/shop/builder")).unwrap();
        let one = key(&format!("{place}/1"));
        assert_eq!(Message::to(&one), Some(key("agents/shop/builder")));
        assert!(is_kept(&one) && belongs_to_tasks(&one));
        assert_eq!(Message::place(&key("people/ana")), None);
        assert_eq!(Message::to(&key("sys/messages/people/ana/1")), None);
    }
}
