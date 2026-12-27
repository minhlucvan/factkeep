//! What mandates there are, and what they said.

use std::sync::Arc;

use factkeep_contract::{Dependency, Key, Record, Ruling, State, Timestamp, Version};

use super::{Entry, Index, Ruled, Seen};
use crate::mandates::Given;
use crate::shapes::AcceptedFact;

impl Index {
    pub(super) fn take_ruling(&mut self, of: Key, record: &Record) {
        let about = self.names.about(&of, &record.fact.rests_on).map(|about| about.version);
        match Ruling::read(&record.fact) {
            Some(ruling) => self
                .ruled
                .insert(of, Ruled { version: record.version, about, at: record.recorded_at, ruling }),
            None => self.ruled.remove(&of),
        };
    }

    /// Whether a mandate accepted this version. A person can have refused it since.
    pub(super) fn is_accepted(&self, key: &Key, version: Version) -> bool {
        self.ruling(key, version).is_some_and(|ruling| ruling.accepted)
    }

    /// What a mandate said about this version, if nothing newer came after that.
    pub fn ruling(&self, key: &Key, version: Version) -> Option<&Ruling> {
        self.ruled.get(key).filter(|ruled| ruled.about == Some(version)).map(|ruled| &ruled.ruling)
    }

    /// The newest versions of a mandate and of the decision about it.
    pub fn mandate_seen(&self, key: &Key) -> Seen {
        self.seen(key)
    }

    /// The mandates that anybody suggested.
    pub fn mandates_suggested(&self) -> impl Iterator<Item = &Key> {
        self.suggested.iter()
    }

    /// The mandates about which something changed since they were read.
    pub fn mandates_to_read(&self) -> Vec<(Key, Seen)> {
        let all = self.mandates_suggested().map(|key| (key.clone(), self.seen(key)));
        all.filter(|(key, seen)| self.mandates.get(key).is_none_or(|(then, _)| then != seen)).collect()
    }

    pub fn learn_mandate(&mut self, key: Key, seen: Seen, given: Option<Arc<Given>>) {
        self.mandates.insert(key, (seen, given));
    }

    /// Those that a person gave, by name.
    pub fn mandates_given(&self) -> Vec<Arc<Given>> {
        self.mandates.values().filter_map(|(_, given)| given.clone()).collect()
    }

    /// What must be read to learn whether people corrected this version. `None` if that is known.
    pub fn correction_to_read(&self, one: &Dependency) -> Option<Seen> {
        let seen = self.seen(&one.key);
        let is_untouched = seen == (Some(one.version), None);
        // What was corrected once stays so.
        let is_known = self.corrected.get(one).is_some_and(|(then, is_one)| *is_one || *then == seen);
        (!is_untouched && !is_known).then_some(seen)
    }

    pub fn learn_correction(&mut self, one: Dependency, seen: Seen, is_one: bool) {
        self.corrected.insert(one, (seen, is_one));
    }

    pub fn is_corrected(&self, one: &Dependency) -> bool {
        self.corrected.get(one).is_some_and(|(_, is_one)| *is_one)
    }

    /// Every address at which something stands.
    pub fn keys(&self) -> impl Iterator<Item = &Key> {
        self.versions.keys()
    }

    /// What a person calls it.
    fn title(&self, key: &Key) -> String {
        let name = || key.as_str().rsplit('/').next().unwrap_or_default().to_owned();
        self.pages.get(key).map_or_else(name, |page| page.title.clone())
    }

    /// The facts about which this mandate can have said something, in order. Only the newest answers are known here.
    pub fn ever_ruled(&self, mandate: &Key) -> Vec<Key> {
        let can_be =
            |ruled: &Ruled| ruled.version.0 > 1 || self.names.link(&ruled.ruling.mandate).key == *mandate;
        let mut keys: Vec<Key> =
            self.ruled.iter().filter(|(_, ruled)| can_be(ruled)).map(|(key, _)| key.clone()).collect();
        keys.sort();
        keys
    }

    /// The accepted versions that stand there, each with its answer. One that a person refused since is none.
    fn accepted_now(&self) -> impl Iterator<Item = (&Key, Version, &Ruled)> {
        self.ruled.iter().filter_map(|(key, ruled)| {
            let version = ruled.about.filter(|about| self.newest(key) == Some(*about))?;
            let decision = self.decided.get(key).filter(|decision| decision.about == Some(version));
            let is_refused = decision.is_some_and(|decision| !decision.approves);
            (ruled.ruling.accepted && !is_refused).then_some((key, version, ruled))
        })
    }

    pub fn accepted_under(&self, mandate: &Key, since: Option<Timestamp>) -> Vec<AcceptedFact> {
        let is_one = |ruled: &Ruled| {
            ruled.ruling.mandate.key == *mandate && since.is_none_or(|since| ruled.at >= since)
        };
        let found = self.accepted_now().filter(|(.., ruled)| is_one(ruled));
        found
            .map(|(key, version, ruled)| AcceptedFact {
                what: Dependency { key: key.clone(), version },
                title: self.title(key),
                at: ruled.at,
                checks: ruled.ruling.checks.clone(),
            })
            .collect()
    }

    /// Whether a task or a step of a run gives this and wants the yes of a person for it, who has not said it yet.
    pub fn asks_a_person_about(&self, key: &Key) -> bool {
        let asks = |entry: &Entry| entry.needs_yes || entry.step.as_ref().is_some_and(|step| step.needs_yes);
        self.tasks.values().filter(|entry| asks(entry)).any(|entry| match entry.state {
            State::Dropped(_) => false,
            State::Done => self.waits_for_yes(entry).iter().any(|gave| gave.key == *key),
            _ => entry.promised().any(|promised| promised == key),
        })
    }
}
