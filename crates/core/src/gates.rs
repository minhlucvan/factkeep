//! Which version of a rule counts, and what a page still needs before a yes.

use std::collections::BTreeMap;

use factkeep_contract::{Act, Artifact, CommitId, Key, Property, Record, Review, Rules, Status, Version};

use crate::fields::{Field, Said, said_of};
use crate::{about, shape_problem};

/// Why this cannot be the rule at `place`, or nothing.
#[must_use]
pub fn rule_problem(place: Option<&Key>, rules: &Rules) -> Option<String> {
    rules.problem(place).or_else(|| shape_problem(rules.facts.as_ref()?))
}

/// The version of a rule that counts, and the commit of its yes, given every version and every decision, oldest first:
/// the newest that a person approved. `trusted` is that of [`standing`](crate::standing).
///
/// **It does not ask whether the rule or a place above it moved since,** as every page in a place with power does. Else a
/// wall would fall when its place moves, until somebody says yes again. A person who agreed that the rule goes to the
/// trash took it away.
#[must_use]
pub fn rule_that_counts(
    versions: &[Record],
    decisions: &[Record],
    trusted: impl Fn(&Record) -> bool,
) -> Option<(Version, CommitId)> {
    let (record, since) = approved(versions, decisions, trusted)?;
    (!Artifact::is_trashed(&record.fact)).then_some((record.version, since))
}

/// The newest version with a yes that still counts, wherever the fact stood then, and the commit of the yes.
fn approved<'a>(
    versions: &'a [Record],
    decisions: &[Record],
    trusted: impl Fn(&Record) -> bool,
) -> Option<(&'a Record, CommitId)> {
    let newest = versions.last()?;
    let mut said: BTreeMap<Version, (Act, CommitId)> = BTreeMap::new();
    for decision in decisions.iter().filter(|decision| trusted(decision)) {
        let act = Review::read(&decision.fact).and_then(Result::ok).map(|review| review.act);
        if let (Some(act), Some(version)) = (act.filter(|act| *act != Act::Comment), about(decision, newest))
        {
            said.insert(version, (act, decision.commit));
        }
    }
    said.into_iter().rev().filter(|(_, (act, _))| *act == Act::Approve).find_map(|(version, (_, since))| {
        let record = versions.iter().find(|record| record.version == version)?;
        // Somebody found out later that it was wrong, as for every other fact.
        let is_wrong = |later: &Record| {
            later.commit > since
                && matches!(later.fact.status, Status::Wrong | Status::Superseded)
                && later.fact.value == record.fact.value
        };
        (!versions.iter().any(is_wrong)).then_some((record, since))
    })
}

/// The version of the description by which a rule reads its properties: the one that stood there when a person approved
/// the rule, or a later one that a person approved too. So no agent gets a page past the rule by describing its fields
/// anew. `since` is the commit of the yes for the rule, and the rest is about the description.
#[must_use]
pub fn description_for(
    since: CommitId,
    versions: &[Record],
    decisions: &[Record],
    trusted: impl Fn(&Record) -> bool,
) -> Option<Version> {
    let then = versions.iter().rfind(|record| record.commit <= since).map(|record| record.version);
    let approved = approved(versions, decisions, trusted).map(|(record, _)| record.version);
    then.max(approved)
}

/// A property that a page needs before a yes, and does not have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unmet {
    /// The page has no word of it.
    Missing(String),
    /// Nothing stands behind its word, and the rule wants more.
    Empty(String),
    /// No property has this id, or more than one, or a person removed it. Then the rule must change.
    Unknown(String),
}

/// What this page needs before a yes, by the description that [`description_for`] gives. Empty if nothing is missing.
#[must_use]
pub fn unmet(rules: &Rules, properties: &[Property], fields: &[Field]) -> Vec<Unmet> {
    let ask = |needed: &factkeep_contract::Needed| {
        let mut with_id = properties.iter().filter(|one| one.id == needed.property);
        let (Some(property), None) = (with_id.next().filter(|one| !one.removed), with_id.next()) else {
            return Some(Unmet::Unknown(needed.property.clone()));
        };
        let name = || property.called().to_owned();
        match said_of(property, fields) {
            Said::Held(_) | Said::Both(_) => None,
            Said::Empty => (!needed.may_be_empty).then(|| Unmet::Empty(name())),
            Said::Missing => Some(Unmet::Missing(name())),
        }
    };
    rules.before_yes.iter().filter_map(ask).collect()
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{Body, Needed};
    use serde_json::json;

    use super::*;
    use crate::fields::fields;
    use crate::testing::{decision, key, moved, record};
    use crate::{Approval, approval, by_a_person};

    fn at(commit: u64, record: Record) -> Record {
        Record { commit: CommitId(commit), ..record }
    }

    /// Versions 1, 2, … of a rule, each with its commit.
    fn rule(commits: &[u64]) -> Vec<Record> {
        let version = |(at_, commit): (usize, &u64)| {
            let mut one = record("prices/collection.rules", at_ as u64 + 1, &[]);
            one.fact.value = json!(at_);
            at(*commit, one)
        };
        commits.iter().enumerate().map(version).collect()
    }

    fn said(act: Act, about: u64, commit: u64) -> Record {
        at(commit, decision("prices/collection.rules", 1, act, about))
    }

    const ALL: fn(&Record) -> bool = |_| true;

    /// Scenario: schemas: The place moves
    #[test]
    fn a_wall_goes_along_with_its_place_and_keeps_its_yes() {
        let mut versions = rule(&[1]);
        let yes = [said(Act::Approve, 1, 2)];
        for (to, left) in [
            ("handbook/prices/collection.rules", vec![("prices/collection.rules", 1, 5)]),
            (
                "prices/collection.rules",
                vec![("prices/collection.rules", 1, 5), ("handbook/prices/collection.rules", 1, 6)],
            ),
        ] {
            versions[0] = at(1, moved(1, record(to, 1, &[]), &left));
            assert_eq!(rule_that_counts(&versions, &yes, ALL), Some((Version(1), CommitId(2))), "{to}");
        }
        versions[0] = at(1, moved(1, record("handbook/a", 1, &[]), &[("prices/collection.rules", 1, 5)]));
        assert_eq!(approval(&versions, &yes, ALL), Approval::Never, "a page there would need a new yes");
    }

    /// Scenario: schemas: An agent opens the wall
    #[test]
    fn the_newest_version_with_a_yes_counts() {
        let versions = rule(&[1, 3, 5]);
        assert_eq!(rule_that_counts(&versions, &[], ALL), None);
        let yes = said(Act::Approve, 1, 2);
        let counts =
            |decisions: &[Record]| rule_that_counts(&versions, decisions, ALL).map(|(version, _)| version.0);
        assert_eq!(counts(std::slice::from_ref(&yes)), Some(1), "two later versions wait");
        assert_eq!(counts(&[yes.clone(), said(Act::Refuse, 3, 6)]), Some(1));
        assert_eq!(counts(&[yes.clone(), said(Act::Comment, 1, 6)]), Some(1));
        assert_eq!(counts(&[yes.clone(), said(Act::Approve, 3, 6)]), Some(3));
        assert_eq!(counts(&[yes.clone(), said(Act::Approve, 3, 6), said(Act::Refuse, 3, 7)]), Some(1));
        assert_eq!(counts(&[yes.clone(), said(Act::Refuse, 1, 7)]), None);
        assert_eq!(
            rule_that_counts(&versions, std::slice::from_ref(&yes), by_a_person),
            None,
            "nobody proved who that was"
        );

        let mut trashed = rule(&[1, 3]);
        trashed[1].fact.value = Artifact {
            title: "The rule".into(),
            body: Body::Json(json!({"format": 1})),
            cites: Vec::new(),
            from_file: None,
            trashed: true,
        }
        .to_value();
        assert_eq!(
            rule_that_counts(&trashed, std::slice::from_ref(&yes), ALL),
            Some((Version(1), CommitId(2))),
            "only an agent threw it away"
        );
        assert_eq!(
            rule_that_counts(&trashed, &[yes.clone(), said(Act::Approve, 2, 4)], ALL),
            None,
            "a person agreed"
        );

        let mut wrong = rule(&[1, 3]);
        wrong[1].fact = wrong[0].fact.clone();
        wrong[1].fact.status = Status::Wrong;
        assert_eq!(rule_that_counts(&wrong, &[yes], ALL), None);
    }

    /// Scenario: schemas: An agent goes around the gate by the description
    /// Scenario: schemas: A person changes the word
    #[test]
    fn a_rule_reads_by_what_a_person_saw() {
        let versions = rule(&[1, 4, 8, 9]);
        let read = |since: u64, decisions: &[Record]| {
            description_for(CommitId(since), &versions, decisions, ALL).map(|version| version.0)
        };
        assert_eq!(read(5, &[]), Some(2), "the one that stood there at the yes for the rule");
        assert_eq!(read(4, &[]), Some(2), "both came in one commit");
        assert_eq!(read(5, &[said(Act::Approve, 1, 2)]), Some(2));
        assert_eq!(read(5, &[said(Act::Approve, 3, 10)]), Some(3), "a person agreed to the new word");
        assert_eq!(read(0, &[]), None, "nothing was described then");
        assert_eq!(read(0, &[said(Act::Approve, 3, 10)]), Some(3));
    }

    /// Scenario: schemas: A property is missing
    #[test]
    fn a_page_says_what_it_needs() {
        let needed = |id: &str, may_be_empty| Needed { property: id.into(), may_be_empty };
        let properties: Vec<Property> = serde_json::from_value(json!([
            {"id": "p-1", "name": "Grower", "field": "grower", "was": ["farm"]},
            {"id": "p-2", "field": "price"},
            {"id": "p-3", "field": "old", "removed": true},
            {"id": "p-4", "field": "a"}, {"id": "p-4", "field": "b"},
        ]))
        .unwrap();
        let ask = |all: Vec<Needed>, front: &str| {
            let rules = Rules { before_yes: all, ..Rules::default() };
            unmet(&rules, &properties, &fields(&format!("---\n{front}\n---\n")))
        };
        let both = || vec![needed("p-1", false), needed("p-2", true)];
        assert_eq!(ask(both(), "x: 1"), [Unmet::Missing("Grower".into()), Unmet::Missing("price".into())]);
        assert_eq!(ask(both(), "grower:\nprice:"), [Unmet::Empty("Grower".into())]);
        assert_eq!(ask(both(), "farm: Ito\nprice: 1.50"), [], "an older word counts");
        assert_eq!(ask(both(), "farm: Ito\ngrower: Sato\nprice:"), [], "something stands there");
        for gone in ["p-3", "p-4", "p-9"] {
            assert_eq!(ask(vec![needed(gone, true)], "old: 1\na: 1\nb: 1"), [Unmet::Unknown(gone.into())]);
        }
    }

    #[test]
    fn a_rule_that_cannot_be_used_says_why() {
        let with = |facts| Rules { facts: Some(facts), ..Rules::default() };
        assert_eq!(rule_problem(Some(&key("prices")), &with(json!({"type": "object"}))), None);
        assert!(
            rule_problem(Some(&key("prices")), &with(json!({"pattern": "x"}))).unwrap().contains("`pattern`")
        );
        assert!(rule_problem(Some(&key("types/product")), &with(json!(true))).unwrap().contains("`facts`"));
    }
}
