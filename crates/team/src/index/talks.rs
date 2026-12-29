//! What was said about pages, as far as Today asks: who names whom, and which threads are open.

use std::collections::BTreeSet;

use factkeep_contract::{Act, Key, Record, Review, Status};
use factkeep_core::day_of;

use super::{Index, is_below};

/// A comment without its words.
pub(super) struct Talk {
    /// Who wrote its newest version.
    by: String,
    /// The thread that it goes on with.
    to: Option<Key>,
    mentions: Vec<Key>,
    open: bool,
    /// The agent that said it, if one did. Whoever resolves the thread writes a version of it too.
    agent: Option<String>,
    /// The day on which it was said, as far as this program saw it. After a restart, that of the newest version.
    day: String,
}

/// Where someone was named.
pub(crate) struct Named {
    /// The comment or the question that began the thread.
    pub thread: Key,
    /// The page.
    pub page: Key,
    /// The comment with the name.
    pub said: Key,
}

/// The key of a thread, given the page as it stands now. What was written before the page moved names the old address.
pub(crate) fn thread_on(page: &Key, thread: &Key) -> Key {
    Review::comments_on(thread)
        .map_or_else(|| thread.clone(), |(_, number)| Review::comment_key(page, number))
}

impl Index {
    pub(super) fn take_talk(&mut self, record: &Record) {
        let before = self.talks.remove(&record.key);
        let Some(Ok(said)) = Review::read(&record.fact) else { return };
        if said.act != Act::Comment {
            return;
        }
        let by = record.by.person.as_ref().or(record.by.agent.as_ref());
        let talk = Talk {
            by: by.cloned().unwrap_or_default(),
            to: said.to,
            mentions: said.mentions,
            open: record.fact.status == Status::Proposed,
            agent: Some(said.by).filter(|by| by.starts_with("agents/")),
            day: before.map_or_else(|| day_of(record.recorded_at), |before| before.day),
        };
        self.talks.insert(record.key.clone(), talk);
    }

    /// The open threads in which someone named this person after they last said something there. Each is there once, with
    /// the last time that they were named.
    pub fn names_in_talks(&self, person: &Key) -> Vec<Named> {
        let mut found: Vec<Named> = Vec::new();
        for (said, talk) in self.talks.iter().filter(|(_, talk)| talk.mentions.contains(person)) {
            let Some((page, number)) = Review::comments_on(said) else { continue };
            if self.is_trashed(&page) {
                continue;
            }
            let thread = talk.to.as_ref().map_or_else(|| said.clone(), |to| thread_on(&page, to));
            let is_open = match self.talks.get(&thread) {
                Some(first) => first.open,
                None => self.entry(&thread).is_some_and(|question| question.under.is_some()),
            };
            // A later comment has a later number.
            let is_later = |key: &Key, talk: &Talk| {
                let same = talk.to.as_ref().is_some_and(|to| thread_on(&page, to) == thread);
                let after = Review::comments_on(key).is_some_and(|(of, other)| of == page && other > number);
                same && after && (talk.by == person.as_str() || talk.mentions.contains(person))
            };
            let scope = Review::scope(&page);
            let on_page =
                self.talks.range(scope.clone()..).take_while(|(key, _)| is_below(key, scope.as_str()));
            if is_open && !on_page.into_iter().any(|(key, talk)| is_later(key, talk)) {
                found.push(Named { thread, page, said: said.clone() });
            }
        }
        found
    }

    /// The threads in which this agent named people on this day.
    pub fn threads_naming_people(&self, agent: &Key, day: &str) -> BTreeSet<Key> {
        let is_theirs = |talk: &Talk| {
            talk.day == day && !talk.mentions.is_empty() && talk.agent.as_deref() == Some(agent.as_str())
        };
        let threads = self.talks.iter().filter(|(_, talk)| is_theirs(talk)).filter_map(|(said, talk)| {
            let (page, _) = Review::comments_on(said)?;
            Some(talk.to.as_ref().map_or_else(|| said.clone(), |to| thread_on(&page, to)))
        });
        threads.collect()
    }

    /// The questions to agents about this page, also those that were closed.
    pub fn questions_on(&self, page: &Key) -> Vec<Key> {
        let about = |question: &super::Entry| {
            let now = question.under.as_ref().map(|page| &page.key).or(question.was_under.as_ref());
            question.is_under && now == Some(page)
        };
        self.tasks.iter().filter(|(_, entry)| about(entry)).map(|(key, _)| key.clone()).collect()
    }
}
