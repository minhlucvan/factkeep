//! Which pages say how work is done in a scope, and what lies outside of it.

use factkeep_contract::{Applied, Artifact, Key, Record};

use crate::artifact::kept;
use crate::{Approval, Standing, approval, standing};

/// The last part of the key of a page that says how work is done in a scope. Alone, it is the page of the workspace.
pub const HOW_WE_WORK: &str = "how-we-work";

/// The keys of the pages that apply to a scope: that of the workspace, that of each scope above, and its own.
pub fn pages(scope: &Key) -> Vec<Key> {
    let scope = scope.as_str();
    let ends = scope.match_indices('/').map(|(end, _)| end).chain([scope.len()]);
    let below = ends.map(|end| format!("{}/{HOW_WE_WORK}", &scope[..end]));
    let names = std::iter::once(HOW_WE_WORK.to_owned()).chain(below);
    names.filter_map(|name| Key::parse(&name).ok()).collect()
}

/// Which version of a page applies, given every version and every decision, oldest first: the newest that is approved,
/// or else the newest. What is no artifact is no page, and neither is what a person refused. `trusted` is that of [`approval`].
pub fn applied(
    versions: &[Record],
    decisions: &[Record],
    trusted: impl Fn(&Record) -> bool,
) -> Option<Applied> {
    let refused =
        |record: &Record| standing(record, versions, decisions, &trusted).standing == Standing::Refused;
    let is_page = |record: &Record| Artifact::read(&record.fact).is_some() && !refused(record);
    let versions = kept(versions, is_page);
    let newest = versions.last()?;
    let (version, approved) = match approval(&versions, decisions, &trusted) {
        Approval::Version(version) => (version, true),
        Approval::Never | Approval::TakenBack => (newest.version, false),
    };
    Some(Applied { key: newest.now().clone(), version, approved })
}

/// The first of these keys that is in none of the scopes.
pub fn outside<'a>(keys: &'a [Key], scopes: &[Key]) -> Option<&'a Key> {
    keys.iter().find(|key| !scopes.iter().any(|scope| key.is_within(scope)))
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{Act, Fact, Kind, Status, Version};
    use serde_json::json;

    use super::*;
    use crate::testing::{decision, key, moved, record};

    #[test]
    fn pages_come_from_the_workspace_down() {
        let names = |scope: &str| -> Vec<String> { pages(&key(scope)).iter().map(Key::to_string).collect() };
        assert_eq!(names("prices"), ["how-we-work", "prices/how-we-work"]);
        assert_eq!(
            names("prices/energy/gas"),
            [
                "how-we-work",
                "prices/how-we-work",
                "prices/energy/how-we-work",
                "prices/energy/gas/how-we-work"
            ]
        );
    }

    /// Scenario: agent-tasks: A page has a newer proposal
    #[test]
    fn the_newest_approved_version_applies() {
        let page = |version| {
            let mut page = record("how-we-work", version, &[]);
            let value = json!({"_artifact": {"title": "How", "body": {"markdown": version.to_string()}}});
            page.fact = Fact::new(value, Kind::Asserted, Status::Proposed);
            page
        };
        let which = |versions: &[Record], decisions: &[Record]| {
            applied(versions, decisions, |_| true).map(|page| (page.version.0, page.approved))
        };
        let all = [page(1), page(2), page(3)];
        let approve = |version, number| decision("how-we-work", number, Act::Approve, version);
        let refuse = |version, number| decision("how-we-work", number, Act::Refuse, version);
        assert_eq!(which(&[], &[]), None);
        assert_eq!(which(&all, &[]), Some((3, false)));
        assert_eq!(which(&all, &[approve(1, 1)]), Some((1, true)));
        assert_eq!(which(&all, &[approve(2, 1), approve(1, 2)]), Some((2, true)));
        assert_eq!(which(&all, &[approve(2, 1), approve(1, 2), refuse(2, 3)]), Some((1, true)));
        assert_eq!(applied(&all, &[approve(1, 1)], |_| false).map(|page| page.approved), Some(false));
        // What a person refused is never given, and what stands beside it is.
        assert_eq!(which(&all, &[refuse(3, 1)]), Some((2, false)));
        assert_eq!(which(&all, &[refuse(3, 1), refuse(2, 2)]), Some((1, false)));
        assert_eq!(which(&all[..1], &[refuse(1, 1)]), None);
        assert_eq!(which(&all[..1], &[approve(1, 1), refuse(1, 2)]), None);
        assert_eq!(which(&all[..1], &[refuse(1, 1), approve(1, 2)]), Some((1, true)));
        assert_eq!(applied(&all[..1], &[refuse(1, 1)], |_| false).map(|page| page.approved), Some(false));
        // A plain fact in the same place is no page.
        let plain = record("how-we-work", 4, &[]);
        assert_eq!(which(std::slice::from_ref(&plain), &[]), None);
        assert_eq!(which(&[page(1), page(2), plain], &[]), Some((2, false)));
        assert_eq!(applied(&all, &[], |_| true).unwrap().version, Version(3));
    }

    /// Scenario: artifact-reviews: A rule moves to a wider scope
    #[test]
    fn a_rule_that_moved_waits_for_a_yes_in_its_new_place() {
        let page = |version, name: &str| {
            let mut page = record(name, version, &[]);
            let value = json!({"_artifact": {"title": "How", "body": {"markdown": version.to_string()}}});
            page.fact = Fact::new(value, Kind::Asserted, Status::Proposed);
            page
        };
        let last = moved(1, page(2, "how-we-work"), &[("sales/how-we-work", 2, 5)]);
        let all = [page(1, "sales/how-we-work"), crate::testing::written_at("sales/how-we-work", last)];
        let yes = |about, commit| {
            let mut yes = decision("sales/how-we-work", commit, Act::Approve, about);
            yes.commit = factkeep_contract::CommitId(commit);
            yes
        };
        let which = |decisions: &[Record]| {
            applied(&all, decisions, |_| true)
                .map(|page| (page.key.to_string(), page.version.0, page.approved))
        };
        let there = |version, approved| Some(("how-we-work".to_owned(), version, approved));
        assert_eq!(which(&[yes(1, 3), yes(2, 4)]), there(2, false));
        assert_eq!(which(&[yes(2, 4), yes(1, 6)]), there(1, true));
        // What a person refused stays refused, and the move is still known without that version.
        let mut no = decision("sales/how-we-work", 4, Act::Refuse, 2);
        no.commit = factkeep_contract::CommitId(4);
        assert_eq!(which(&[yes(1, 3), no]), there(1, false));
    }

    #[test]
    fn a_scope_is_a_key_and_all_below_it() {
        let keys = |names: &[&str]| names.iter().map(|name| key(name)).collect::<Vec<_>>();
        let out = |names: &[&str], scopes: &[&str]| outside(&keys(names), &keys(scopes)).map(Key::to_string);
        assert_eq!(out(&["prices", "prices/a"], &["prices"]), None);
        assert_eq!(out(&["prices/a", "prices-old", "b"], &["prices"]), Some("prices-old".into()));
        assert_eq!(out(&["prices/a", "reports"], &["prices", "reports"]), None);
        assert_eq!(out(&["prices"], &["prices/energy"]), Some("prices".into()));
    }
}
