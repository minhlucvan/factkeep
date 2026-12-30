//! Who may run the scripts of one version, and who may give that trust.
//!
//! It knows no store and no HTTP: the decisions come in, and one yes or no goes out.

use std::collections::BTreeMap;

use factkeep_contract::{TrustFor, Version};

/// One decision about the scripts of one version, as it was stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    /// Who gave or took back this trust.
    pub by: String,
    /// The exact version it is about.
    pub version: Version,
    /// For whom it is.
    pub audience: TrustFor,
    /// Whether it gives trust, or takes it back.
    pub trusted: bool,
    /// Whether the author was a person, and no agent or mandate.
    pub person: bool,
    /// Whether the person could approve where the page stands.
    pub may_approve: bool,
}

/// What the decisions say about one version, for one viewer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Standing {
    /// Whether the viewer gave trust for this version, for themselves or for everybody.
    pub mine: bool,
    /// Whether the viewer gave trust for this version for everybody.
    pub mine_for_everybody: bool,
    /// Who gave trust for this version for everybody, if anybody did.
    pub everybody_by: Option<String>,
}

/// Who asks to run the scripts of one version.
pub struct Run<'a> {
    /// The person who looks.
    pub viewer: &'a str,
    /// The exact version they ask to run.
    pub version: Version,
    /// Whether they may read the page at all.
    pub may_read: bool,
    /// Whether this is a view of a past day.
    pub as_of: bool,
    /// Whether whoever runs the server switched scripts off, for all or for this space.
    pub scripts_off: bool,
    /// The decisions, oldest first.
    pub decisions: &'a [Decision],
}

/// What the decisions say about one version, for one viewer.
pub fn standing(decisions: &[Decision], viewer: &str, version: Version) -> Standing {
    let mut held: BTreeMap<(&str, TrustFor), bool> = BTreeMap::new();
    for decision in decisions {
        if decision.version != version || !decision.person {
            continue;
        }
        if decision.audience == TrustFor::Everybody && !decision.may_approve {
            continue;
        }
        held.insert((decision.by.as_str(), decision.audience), decision.trusted);
    }
    let mine_me = held.get(&(viewer, TrustFor::Me)).copied().unwrap_or(false);
    let mine_for_everybody = held.get(&(viewer, TrustFor::Everybody)).copied().unwrap_or(false);
    let active = |by: &str| held.get(&(by, TrustFor::Everybody)).copied().unwrap_or(false);
    let everybody_by = decisions.iter().rev().find_map(|decision| {
        let valid = decision.version == version
            && decision.person
            && decision.audience == TrustFor::Everybody
            && decision.may_approve
            && decision.trusted
            && active(&decision.by);
        valid.then(|| decision.by.clone())
    });
    Standing { mine: mine_me || mine_for_everybody, mine_for_everybody, everybody_by }
}

/// Whether this actor may give trust for a version, for this audience.
pub fn may_give(person: bool, may_approve: bool, audience: TrustFor) -> bool {
    person && (audience == TrustFor::Me || may_approve)
}

/// Whether the scripts of the asked version run for this viewer.
pub fn may_run(ask: &Run<'_>) -> bool {
    if !ask.may_read || ask.scripts_off {
        return false;
    }
    let standing = standing(ask.decisions, ask.viewer, ask.version);
    if ask.as_of { standing.mine } else { standing.mine || standing.everybody_by.is_some() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decision(
        by: &str,
        version: u64,
        audience: TrustFor,
        trusted: bool,
        person: bool,
        may_approve: bool,
    ) -> Decision {
        Decision { by: by.to_owned(), version: Version(version), audience, trusted, person, may_approve }
    }

    fn ask<'a>(viewer: &'a str, version: u64, decisions: &'a [Decision]) -> Run<'a> {
        Run { viewer, version: Version(version), may_read: true, as_of: false, scripts_off: false, decisions }
    }

    /// Scenario: trusted-html: Nobody said anything
    #[test]
    fn nobody_said_anything_means_no_scripts() {
        assert!(!may_run(&ask("people/ben", 1, &[])));
    }

    /// Scenario: trusted-html: For me
    #[test]
    fn for_me_runs_only_for_that_person() {
        let decisions = [decision("people/ben", 1, TrustFor::Me, true, true, false)];
        assert!(may_run(&ask("people/ben", 1, &decisions)));
        assert!(!may_run(&ask("people/ana", 1, &decisions)));
    }

    /// Scenario: trusted-html: For everybody
    #[test]
    fn for_everybody_runs_for_all_who_may_read() {
        let decisions = [decision("people/ana", 1, TrustFor::Everybody, true, true, true)];
        assert!(may_run(&ask("people/ben", 1, &decisions)));
        assert!(may_run(&ask("people/ana", 1, &decisions)));
        let standing = standing(&decisions, "people/ben", Version(1));
        assert_eq!(standing.everybody_by.as_deref(), Some("people/ana"));
        // Only somebody who may approve can trust for everybody.
        let not_allowed = [decision("people/ben", 1, TrustFor::Everybody, true, true, false)];
        assert!(!may_run(&ask("people/ana", 1, &not_allowed)));
    }

    /// Scenario: trusted-html: A new version
    #[test]
    fn a_new_version_is_not_trusted_by_an_old_one() {
        let decisions = [decision("people/ana", 1, TrustFor::Everybody, true, true, true)];
        assert!(!may_run(&ask("people/ben", 2, &decisions)));
        assert!(may_run(&ask("people/ben", 1, &decisions)));
    }

    /// Scenario: trusted-html: An agent trusts it
    #[test]
    fn an_agent_or_mandate_never_gives_or_causes_trust() {
        for person in [false] {
            for audience in [TrustFor::Me, TrustFor::Everybody] {
                let decisions = [decision("agents/writer", 1, audience, true, person, true)];
                assert!(!may_run(&ask("people/ben", 1, &decisions)));
                assert!(!may_give(person, true, audience));
            }
        }
        assert!(!may_give(false, false, TrustFor::Everybody));
        assert!(may_give(true, false, TrustFor::Me));
        assert!(!may_give(true, false, TrustFor::Everybody));
        assert!(may_give(true, true, TrustFor::Everybody));
    }

    /// Scenario: trusted-html: Taken back
    #[test]
    fn a_later_decision_takes_trust_back() {
        let decisions = [
            decision("people/ana", 1, TrustFor::Everybody, true, true, true),
            decision("people/ana", 1, TrustFor::Everybody, false, true, true),
        ];
        assert!(!may_run(&ask("people/ben", 1, &decisions)));
        // Taking back one person's trust leaves another person's trust there.
        let both = [
            decision("people/ana", 1, TrustFor::Everybody, true, true, true),
            decision("people/ben", 1, TrustFor::Me, true, true, false),
            decision("people/ana", 1, TrustFor::Everybody, false, true, true),
        ];
        assert!(may_run(&ask("people/ben", 1, &both)));
        let personal = [
            decision("people/ben", 1, TrustFor::Me, true, true, false),
            decision("people/ben", 1, TrustFor::Me, false, true, false),
        ];
        assert!(!may_run(&ask("people/ben", 1, &personal)));
    }

    #[test]
    fn no_read_or_a_switch_off_stops_every_trust() {
        let decisions = [decision("people/ana", 1, TrustFor::Everybody, true, true, true)];
        let mut run = ask("people/ben", 1, &decisions);
        run.may_read = false;
        assert!(!may_run(&run));
        let mut run = ask("people/ben", 1, &decisions);
        run.scripts_off = true;
        assert!(!may_run(&run));
    }

    /// In "as of", scripts stay off unless the viewer trusted that version.
    #[test]
    fn in_as_of_scripts_run_only_by_the_viewer() {
        let everyone = [decision("people/ana", 1, TrustFor::Everybody, true, true, true)];
        let mut run = ask("people/ben", 1, &everyone);
        run.as_of = true;
        assert!(!may_run(&run));
        let mut own = ask("people/ana", 1, &everyone);
        own.as_of = true;
        assert!(may_run(&own), "Ana trusted this version herself");
        let personal = [decision("people/ben", 1, TrustFor::Me, true, true, false)];
        let mut run = ask("people/ben", 1, &personal);
        run.as_of = true;
        assert!(may_run(&run));
    }
}
