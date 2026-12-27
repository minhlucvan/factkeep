use factkeep_contract::{Bundle, CommitId, Key, Playbook, Record, Tip};

use crate::HOW_WE_WORK;

/// Whether agents work by what stands at this key: the handbook, a page that says how work is done, a playbook, a tip, a
/// plugin, and an agent with all that is in its folder.
///
/// In such a place only a yes counts that was given after the page came there. Else whoever moves an approved page would
/// also decide what agents do.
pub fn has_power(key: &Key) -> bool {
    let name = key.as_str();
    let is_in =
        |folder: &str| name.strip_prefix(folder).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    is_in("handbook")
        || is_in("agents")
        || name.rsplit('/').next() == Some(HOW_WE_WORK)
        || [Playbook::FOLDER, Tip::FOLDER, Bundle::FOLDER]
            .iter()
            .any(|folder| name.split('/').rev().skip(1).any(|part| part == *folder))
}

/// The commit that brought a fact to the place with power where it stands now. A yes from then or before does not count
/// there. `newest` is its newest version.
pub(crate) fn came_to_power(newest: &Record) -> Option<CommitId> {
    let last = newest.addresses.last()?;
    has_power(&last.to).then_some(last.commit)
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
        ] {
            assert!(has_power(&key(name)), "{name}");
        }
        for name in [
            "handbooks/a",
            "notes/handbook",
            "how-we-work/old",
            "how-we-work-2",
            "tips",
            "playbooks",
            "sales/tipsy/a",
            "agents-old/writer",
            "people/ana",
        ] {
            assert!(!has_power(&key(name)), "{name}");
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
