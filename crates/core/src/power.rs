use factkeep_contract::{Bundle, CommitId, Key, Playbook, Record, Tip, is_rules, is_views};

use crate::HOW_WE_WORK;

/// The place of the types. Only at the top of a space, and only what is below it: agents work by the words of a type.
const TYPES: &str = "types";

/// Where in an address the highest place begins that agents work by, counted in parts from the top: the handbook, the policies, a page
/// that says how work is done, a playbook, a tip, a plugin, a type, and an agent with all that is in its folder.
fn place_of_power(key: &Key) -> Option<usize> {
    let mut parts = key.as_str().split('/').enumerate().peekable();
    while let Some((place, name)) = parts.next() {
        let holds = parts.peek().is_some();
        let gives = match name {
            "handbook" | "policies" | "agents" => place == 0,
            TYPES => place == 0 && holds,
            Playbook::FOLDER | Tip::FOLDER | Bundle::FOLDER => holds,
            HOW_WE_WORK => !holds,
            _ => false,
        };
        if gives {
            return Some(place);
        }
    }
    None
}

/// The nearest place above this page by which no agent works. `None` means the whole space.
pub fn above_power(key: &Key) -> Option<Key> {
    let parts: Vec<&str> = key.as_str().split('/').collect();
    let above = place_of_power(key).unwrap_or(parts.len() - 1);
    Key::parse(&parts.get(..above)?.join("/")).ok()
}

/// Whether a move or the trash needs the right to approve for what stands at this key, because agents work by it.
///
/// The rules of a place have power everywhere. Else an agent could move a page with its rules away, and begin a new one
/// without them.
pub fn has_power(key: &Key) -> bool {
    place_of_power(key).is_some() || is_rules(key)
}

/// Whether what stands at this key counts only with a yes that was given there. The views of a place count in their newest
/// version. They hold no words that agents work by. Which rules of a place count is not asked here.
pub fn needs_yes(key: &Key) -> bool {
    place_of_power(key).is_some() && !is_views(key)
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
    let Some(place) = place_of_power(key).filter(|_| !is_views(key)) else { return true };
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
