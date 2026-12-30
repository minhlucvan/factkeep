//! What people and agents say to each other. Nothing here starts an agent: its runner or its window asks for this.

use factkeep_contract::{Dependency, Expected, Heard, Key, Message, Saying, Stands, Store, Version, Write};

use crate::asking::is_agent;
use crate::claiming::needed;
use crate::shapes::{Became, HearMessage, MessageLine, Messages, MessagesAsk, Role, Who, WriteMessage};
use crate::team::{ROUNDS, Team};
use crate::{Error, Moved};

/// So many messages with words can wait for one agent. Each can cost money.
const MOST_WAITING: usize = 20;
/// So many are listed.
const SHOWN: usize = 100;

fn invalid<T>(why: String) -> Result<T, Error> {
    Err(Error::Invalid(why))
}

impl<S: Store> Team<S> {
    /// Refuses a name that is no agent here, or one to which nobody reads messages. One of another workspace is the same as
    /// none. It gives whether the agent works in a window, where nobody can stop it from here.
    async fn is_in_a_window(&self, agent: &Key) -> Result<bool, Error> {
        self.refresh().await?;
        if Message::place(agent).is_none() {
            return invalid(format!("`{agent}` is no agent: name one such as `agents/writer`"));
        }
        if !self.index().agents().contains(agent) {
            return Err(Error::NotFound(agent.clone()));
        }
        let handbook = self.handbook(agent).await?;
        if handbook.harness().is_none() && !handbook.has_a_window() {
            return invalid(format!(
                "nobody reads messages to `{agent}`: it needs `window = true` or `runs = \"plugins/dsh\"` in its \
                 `agent.toml`, and a person who approves that. Give it a task, or ask it under a page"
            ));
        }
        Ok(handbook.has_a_window())
    }

    /// Whether this caller may read the talk with an agent: everyone who reads the space, and of the agents only this one.
    pub async fn may_read_messages(&self, who: &Who, agent: &Key) -> Result<(), Error> {
        self.may(who, Role::Read, "reading messages")?;
        if is_agent(who) {
            self.place(who).await?;
            if who.name != *agent {
                return invalid(format!(
                    "an agent reads only the messages to itself, and you are `{}`",
                    who.name
                ));
            }
        }
        self.refresh().await?;
        if self.index().agents().contains(agent) { Ok(()) } else { Err(Error::NotFound(agent.clone())) }
    }

    /// Writes something to an agent. Needs `work`, and a person.
    pub async fn write_message(&self, who: &Who, ask: &WriteMessage) -> Result<Dependency, Error> {
        let WriteMessage { agent, says } = ask;
        self.may_work(who, "writing to an agent").await?;
        let is_itself = who.name == *agent && matches!(says, Saying::Stop { .. } | Saying::On {});
        if is_agent(who) && !is_itself {
            return invalid(
                "an agent writes no messages to an agent: ask for a task, which has an owner and a result"
                    .into(),
            );
        }
        let says = match says {
            Saying::Words { text, now } => Saying::Words { text: needed(text, "the message")?, now: *now },
            Saying::Stop { why } => {
                let why = why.trim();
                Saying::Stop { why: if why.is_empty() { String::new() } else { needed(why, "the reason")? } }
            }
            Saying::Off {} => {
                self.may(who, Role::Approve, "turning an agent off")?;
                Saying::Off {}
            }
            Saying::On {} if !is_itself => {
                return invalid(format!(
                    "only someone at the computer of `{agent}` turns it on: there, run `factkeep runner on {agent}`"
                ));
            }
            other => other.clone(),
        };
        let is_window = self.is_in_a_window(agent).await?;
        if is_window && !matches!(says, Saying::Words { now: false, .. }) {
            return invalid(format!(
                "`{agent}` works in a window on the computer of a person, and nobody can stop or interrupt it from \
                 here: write to it without that, or end what runs in that window"
            ));
        }
        if self.index().member(agent).is_some_and(|(_, member)| member.stands == Stands::Out) {
            return invalid(format!("a person took `{agent}` out of the team, so nothing is said to it"));
        }
        let place = Message::place(agent).ok_or_else(|| Error::NotFound(agent.clone()))?;
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let now = self.now();
            let (last, waiting, halted) = {
                let index = self.index();
                let newest = index.messages(agent).next_back().map(|(key, _)| key.clone());
                let waits = |message: &Message| {
                    matches!((&message.says, &message.state), (Saying::Words { .. }, Heard::Waits {}))
                };
                let waiting = index.messages(agent).filter(|(_, message)| waits(message)).count();
                // An order from the time when a runner had it holds no window.
                (newest, waiting, index.halted(agent).filter(|_| !is_window))
            };
            match (&says, &halted) {
                // Pressed twice, or by two people.
                (Saying::Stop { .. }, Some(_)) => return self.newest_halt(agent).await,
                (Saying::Off {}, Some(halt)) if halt.off => return self.newest_halt(agent).await,
                (Saying::GoOn {}, None) => {
                    return invalid(format!("`{agent}` is not stopped, so there is nothing to go on with"));
                }
                (Saying::GoOn {} | Saying::Words { .. }, Some(halt)) if halt.off => {
                    return invalid(format!(
                        "`{agent}` was turned off by {}. Only someone at its computer turns it on, with `factkeep \
                         runner on {agent}`",
                        halt.by
                    ));
                }
                (Saying::On {}, None) => return invalid(format!("`{agent}` is on already")),
                _ => {}
            }
            if matches!(says, Saying::Words { .. }) && waiting >= MOST_WAITING {
                return invalid(format!(
                    "{waiting} messages wait for `{agent}` already: wait for its answers"
                ));
            }
            // The keys give the order, so each is later than the last one, whatever the clock says.
            let before = last.and_then(|key| key.as_str().rsplit('/').next()?.parse::<i64>().ok());
            let number = now.as_millis().max(before.map_or(0, |before| before.saturating_add(1)));
            let key = Key::parse(&format!("{place}/{number:015}"))
                .map_err(|error| Error::Invalid(error.to_string()))?;
            let message =
                Message { says: says.clone(), by: who.name.to_string(), at: now, state: Heard::Waits {} };
            let write = Write::new(key.clone(), message.fact());
            let expected = Expected { key: key.clone(), version: None };
            if let Some(done) = self.commit(who, vec![write], vec![expected]).await? {
                return Ok(Dependency::new(key, done.versions[0]));
            }
        }
        Err(Error::Busy)
    }

    /// The message that stopped the agent or turned it off.
    async fn newest_halt(&self, agent: &Key) -> Result<Dependency, Error> {
        let key = {
            let index = self.index();
            let halts = |message: &Message| matches!(message.says, Saying::Stop { .. } | Saying::Off {});
            index.messages(agent).rfind(|(_, message)| halts(message)).map(|(key, _)| key.clone())
        };
        let key = key.ok_or_else(|| Error::NotFound(agent.clone()))?;
        let found = self.newest([key.clone()].into()).await?.remove(&key);
        found.map(|record| Dependency::new(key.clone(), record.version)).ok_or(Error::NotFound(key))
    }

    /// Says what became of a message. Only the agent that it is for. Of two windows, the first one has it.
    pub async fn hear_message(&self, who: &Who, ask: &HearMessage) -> Result<Dependency, Error> {
        let HearMessage { message: key, saw, became, text } = ask;
        self.may_answer(who, "hearing a message").await?;
        if Message::to(key).as_ref() != Some(&who.name) {
            return Err(Error::NotFound(key.clone()));
        }
        self.refresh().await?;
        let record = self.newest([key.clone()].into()).await?.remove(key);
        let record = record.ok_or_else(|| Error::NotFound(key.clone()))?;
        let mut message = Message::read(&record.fact).ok_or_else(|| Error::NotFound(key.clone()))?;
        let moved =
            |now: Option<Version>| Error::Conflict(vec![Moved { key: key.clone(), saw: Some(*saw), now }]);
        if record.version != *saw {
            return Err(moved(Some(record.version)));
        }
        let at = self.now();
        message.state = match (&message.state, became) {
            (Heard::Waits {}, Became::Given) => Heard::Given { at },
            (Heard::Waits {} | Heard::Given { .. }, Became::Done) => {
                let text = crate::claiming::the_end(text.trim().to_owned());
                Heard::Done { at, text }
            }
            (Heard::Waits {} | Heard::Given { .. }, Became::Lost) => {
                Heard::Lost { at, why: needed(text, "the reason")? }
            }
            _ => return invalid(format!("`{key}` was given or is over already, and that stays so")),
        };
        let write = Write::new(key.clone(), message.fact());
        let expected = Expected { key: key.clone(), version: Some(*saw) };
        let done = self.commit(who, vec![write], vec![expected]).await?.ok_or_else(|| moved(None))?;
        Ok(Dependency::new(key.clone(), done.versions[0]))
    }

    /// The talk with one agent.
    pub async fn messages(&self, who: &Who, ask: &MessagesAsk) -> Result<Messages, Error> {
        let MessagesAsk { agent, open } = ask;
        self.may_read_messages(who, agent).await?;
        let (mut keys, halted): (Vec<Key>, _) = {
            let index = self.index();
            let is_open = |message: &Message| matches!(message.state, Heard::Waits {} | Heard::Given { .. });
            let wanted = index.messages(agent).filter(|(_, message)| !open || is_open(message));
            (wanted.map(|(key, _)| key.clone()).collect(), index.halted(agent))
        };
        let more = !open && keys.len() > SHOWN;
        if more {
            keys.drain(..keys.len() - SHOWN);
        }
        let found = self.newest(keys.into_iter().collect()).await?;
        let line = |(key, record): (Key, factkeep_contract::Record)| {
            Some(MessageLine { key, version: record.version, message: Message::read(&record.fact)? })
        };
        let messages = found.into_iter().filter_map(line).collect();
        Ok(Messages { agent: agent.clone(), halted, messages, more, heard_at: None, quiet: false })
    }
}
