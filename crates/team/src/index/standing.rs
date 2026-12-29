//! How many things stand at once, as far as the newest decisions tell.

use std::collections::BTreeSet;

use factkeep_contract::{Key, Version};
use factkeep_core::came_to_power;

use super::Index;
use crate::shapes::{Gave, StandsAs, Stood};

impl Index {
    /// All that waits for a person: what something waits for, what an approved version stands before, and what a mandate
    /// left to them.
    pub fn waiting(&self) -> BTreeSet<Key> {
        let left = self.held_changes().map(|(key, ..)| key.clone());
        self.needs_a_person().into_keys().chain(left).collect()
    }

    /// How this stands, if that follows from the newest decision and the newest word of a mandate. `None` if older ones
    /// must be read too.
    pub fn stands(&self, key: &Key, version: Version, waits: bool) -> Option<Stood> {
        let (stands, by) = match (self.decided.get(key), self.ruled.get(key)) {
            (None, None) if waits => (StandsAs::Waits, None),
            (None, None) => (StandsAs::Nobody, None),
            (Some(decision), _) if decision.approves && decision.about == Some(version) => {
                // Agents work by what stands here, and the yes can be from before it came.
                let came = self.names.page(key).and_then(came_to_power);
                if came.is_some_and(|came| decision.commit <= came) {
                    return None;
                }
                (StandsAs::Approved, decision.by.clone())
            }
            (None, Some(ruled)) if self.is_accepted(key, version) => {
                (StandsAs::Approved, Some(self.names.link(&ruled.ruling.mandate).key.to_string()))
            }
            _ => return None,
        };
        Some(Stood { version, stands, by, counts: None, task: None })
    }

    /// The title of a task, and who worked on it last.
    pub fn gave(&self, task: &Key) -> Option<Gave> {
        let entry = self.entry(task)?;
        Some(Gave { title: entry.title.clone(), by: entry.held_by.last().map(|last| last.by.clone()) })
    }
}
