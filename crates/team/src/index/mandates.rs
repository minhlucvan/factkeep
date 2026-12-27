//! What mandates there are, and what they said.

use std::sync::Arc;

use factkeep_contract::{Dependency, Key, Record, Ruling, Version};

use super::{Index, Ruled, Seen};
use crate::mandates::Given;

impl Index {
    pub(super) fn take_ruling(&mut self, of: Key, record: &Record) {
        let about = self.names.about(&of, &record.fact.rests_on).map(|about| about.version);
        match Ruling::read(&record.fact) {
            Some(ruling) => self.ruled.insert(of, Ruled { version: record.version, about, ruling }),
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
}
