use factkeep_contract::{Bundle, CommitId, Key, Mandate, Playbook, Record, Tip, is_rules, is_views};

use crate::HOW_WE_WORK;
use crate::fixed::{About, listed};

/// The place of the types. Only at the top of a space, and only what is below it: agents work by the words of a type.
const TYPES: &str = "types";

listed! {
    /// A place that agents work by. Only who may approve moves something into it or out of it.
    Power {
        /// What holds for everybody.
        Handbook,
        /// What the company wants, in its own words.
        Policies,
        /// A page that says how work is done in a place.
        HowWeWork,
        /// Work that comes again.
        Playbooks,
        /// What agents learned.
        Tips,
        /// What the words of a type mean.
        Types,
        /// What must be there before a yes in a place.
        Rules,
        /// An agent, with all that is in its folder.
        Agents,
        /// What the team added.
        Plugins,
        /// What may count without a person.
        Mandates,
    }
}

impl Power {
    /// What only a person does here, in words that go on a sentence.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::Handbook => "moving something into or out of the handbook",
            Self::Policies => "moving something into or out of the policies",
            Self::HowWeWork => "moving a page that says how work is done",
            Self::Playbooks => "moving a playbook",
            Self::Tips => "moving a tip",
            Self::Types => "moving a type",
            Self::Rules => "moving the rules of a place",
            Self::Agents => "moving an agent or something that belongs to it",
            Self::Plugins => "moving a plugin",
            Self::Mandates => "moving a mandate",
        }
    }

    /// Which kind of rule it is.
    #[must_use]
    pub fn about(self) -> About {
        match self {
            Self::Agents => About::Agents,
            Self::Plugins | Self::Mandates => About::Rights,
            Self::Handbook
            | Self::Policies
            | Self::HowWeWork
            | Self::Playbooks
            | Self::Tips
            | Self::Types
            | Self::Rules => About::Rules,
        }
    }
}

/// The highest place that agents work by in an address, and where it begins, counted in parts from the top. The rules of
/// a place are not among them: see [`power_of`].
fn place_of_power(key: &Key) -> Option<(usize, Power)> {
    let mut parts = key.as_str().split('/').enumerate().peekable();
    while let Some((place, name)) = parts.next() {
        let holds = parts.peek().is_some();
        let (power, gives) = match name {
            "handbook" => (Power::Handbook, place == 0),
            "policies" => (Power::Policies, place == 0),
            "agents" => (Power::Agents, place == 0),
            TYPES => (Power::Types, place == 0 && holds),
            Playbook::FOLDER => (Power::Playbooks, holds),
            Tip::FOLDER => (Power::Tips, holds),
            Bundle::FOLDER => (Power::Plugins, holds),
            Mandate::FOLDER => (Power::Mandates, holds),
            HOW_WE_WORK => (Power::HowWeWork, !holds),
            _ => continue,
        };
        if gives {
            return Some((place, power));
        }
    }
    None
}

/// The nearest place above this page by which no agent works. `None` means the whole space.
pub fn above_power(key: &Key) -> Option<Key> {
    let parts: Vec<&str> = key.as_str().split('/').collect();
    let above = place_of_power(key).map_or(parts.len() - 1, |(at, _)| at);
    Key::parse(&parts.get(..above)?.join("/")).ok()
}

/// The highest place with power in an address.
#[must_use]
pub fn power_of(key: &Key) -> Option<Power> {
    let place = place_of_power(key).map(|(_, power)| power);
    place.or_else(|| is_rules(key).then_some(Power::Rules))
}

/// Whether a move or the trash needs the right to approve for what stands at this key, because agents work by it.
///
/// The rules of a place have power everywhere. Else an agent could move a page with its rules away, and begin a new one
/// without them.
pub fn has_power(key: &Key) -> bool {
    power_of(key).is_some()
}

/// Whether what stands at this key counts only with a yes that was given there. The views of a place count in their newest
/// version. They hold no words that agents work by. Which rules of a place count is not asked here.
pub fn needs_yes(key: &Key) -> bool {
    place_of_power(key).is_some() && !is_views(key)
}

/// Whether a proposal here waits for a person on its own, though no task asks for it: all agents work by the handbook, by
/// the policies and by each page that says how work is done. What agents learned, and the types, only stand there.
pub fn is_asked_for(key: &Key) -> bool {
    matches!(power_of(key), Some(Power::Handbook | Power::Policies | Power::HowWeWork))
        || key.as_str().rsplit('/').next() == Some(HOW_WE_WORK)
}

/// Whether a yes from the commit `yes` counts for the item at `key`.
///
/// In a place that agents work by, it must be younger than each entry from the item up to the highest such place. So a yes
/// does not count for anything that a person did not see there, and if `sales` moves, `sales/tips` keeps its yeses.
/// `since` has the commit of the newest entry for each part of the key, as [`Then::since`] gives it. `began` is the first
/// commit of the item: who says yes in it knows the place.
///
/// [`Then::since`]: factkeep_contract::tree::Then::since
pub fn yes_counts(key: &Key, since: &[CommitId], began: CommitId, yes: CommitId) -> bool {
    let Some((place, _)) = place_of_power(key).filter(|_| !is_views(key)) else { return true };
    since.iter().skip(place).all(|entry| *entry < yes || (yes == began && *entry == yes))
}

/// The commit that brought a fact to the place with power where it stands now. A yes from then or before does not count
/// there. `newest` is its newest version.
pub fn came_to_power(newest: &Record) -> Option<CommitId> {
    let last = newest.addresses.last()?;
    needs_yes(&last.to).then_some(last.commit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{key, moved, record};

    #[test]
    fn each_place_says_which_power_it_has() {
        for (name, power) in [
            ("handbook/prices", Power::Handbook),
            ("policies/travel", Power::Policies),
            ("sales/how-we-work", Power::HowWeWork),
            ("sales/playbooks/launch", Power::Playbooks),
            ("tips/round-down", Power::Tips),
            ("types/price", Power::Types),
            ("agents/scout/skills/look", Power::Agents),
            ("plugins/stock", Power::Plugins),
            ("money/mandates/prices/tea", Power::Mandates),
            // The highest counts: whoever moves it moves all that is in it.
            ("agents/scout/tips/a", Power::Agents),
            ("handbook/how-we-work", Power::Handbook),
        ] {
            assert_eq!(power_of(&key(name)), Some(power), "{name}");
        }
        assert_eq!(power_of(&key("sales/policies/travel")), None);
        assert_eq!(power_of(&key("sales/prices")), None);
    }

    #[test]
    fn the_places_that_agents_work_by() {
        for name in [
            "handbook",
            "handbook/prices",
            "policies",
            "policies/travel",
            "handbook/a/b",
            "how-we-work",
            "sales/how-we-work",
            "playbooks/launch",
            "sales/playbooks/launch",
            "tips/round-down",
            "sales/eu/tips/round-down",
            "plugins/stock",
            "sales/plugins/stock",
            "mandates/prices",
            "sales/mandates/prices/tea",
            "agents/writer",
            "agents/writer/notes",
            "types/product",
            "sales/collection.rules",
        ] {
            assert!(has_power(&key(name)), "{name}");
        }
        for name in [
            "handbooks/a",
            "sales/policies/travel",
            "notes/handbook",
            "how-we-work/old",
            "how-we-work-2",
            "tips",
            "playbooks",
            "mandates",
            "sales/tipsy/a",
            "agents-old/writer",
            "people/ana",
            "types",
            "sales/types/product",
            "sales/collection.views",
        ] {
            assert!(!has_power(&key(name)), "{name}");
        }
    }

    #[test]
    fn work_belongs_above_what_has_power() {
        let above = |name: &str| above_power(&key(name)).map(|key| key.to_string());
        for (page, place) in [
            ("release", None),
            ("team/release", Some("team")),
            ("handbook/release", None),
            ("handbook/a/release", None),
            ("team/web/playbooks/release/notes", Some("team/web")),
            ("notes/handbook/release", Some("notes/handbook")),
        ] {
            assert_eq!(above(page).as_deref(), place, "{page}");
        }
    }

    #[test]
    fn only_a_move_into_power_asks_again() {
        let came = |to: &str, left| came_to_power(&moved(1, record(to, 1, &[]), left));
        assert_eq!(came("handbook/a", &[("notes/a", 1, 7)]), Some(CommitId(7)));
        assert_eq!(came("handbook/a", &[("notes/a", 1, 7), ("handbook/b", 1, 9)]), Some(CommitId(9)));
        assert_eq!(came("notes/a", &[("handbook/a", 1, 7)]), None);
        assert_eq!(came_to_power(&record("handbook/a", 1, &[])), None);
    }
}
