//! What was said to agents with a harness, as the index knows it.

use factkeep_contract::{Halt, Heard, Key, Message, Record, Saying};
use factkeep_core::halted;

use super::Index;

impl Index {
    /// Takes in a message without its words, which can be long and are read when someone asks for them.
    pub(super) fn take_message(&mut self, record: &Record) {
        let Some(mut message) = Message::to(&record.key).and_then(|_| Message::read(&record.fact)) else {
            return;
        };
        if let Saying::Words { text, .. } = &mut message.says {
            text.clear();
        }
        if let Heard::Done { text, .. } = &mut message.state {
            text.clear();
        }
        self.messages.insert(record.key.clone(), message);
    }

    /// What was said to this agent, the oldest first. Each key begins with the time.
    pub fn messages(&self, agent: &Key) -> impl DoubleEndedIterator<Item = (&Key, &Message)> {
        let of = agent.clone();
        // The keys of one agent stand together, and those of an agent with a longer name can stand among them.
        let start = Message::place(agent).into_iter();
        let all = start.flat_map(|place| {
            let within = place.clone();
            self.messages.range(place..).take_while(move |(key, _)| key.as_str().starts_with(within.as_str()))
        });
        let all: Vec<_> = all.filter(|(key, _)| Message::to(key).as_ref() == Some(&of)).collect();
        all.into_iter()
    }

    pub fn halted(&self, agent: &Key) -> Option<Halt> {
        halted(self.messages(agent).map(|(_, message)| message))
    }
}
