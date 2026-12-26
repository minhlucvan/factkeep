use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Act, Key, Kind, Record, Review, Status, Timestamp};

use crate::stale;

/// Why a fact needs attention.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// These sources moved, are missing or are stale themselves. Empty if someone marked the fact stale.
    Stale(Vec<Key>),
    /// These sources are marked wrong, superseded or disputed.
    WeakSource(Vec<Key>),
    /// It is marked supported, but has neither evidence nor sources.
    Unsupported,
    /// The date to look again has come.
    Due(Timestamp),
    /// Someone must accept or refuse it.
    Proposed,
    /// Another fact contradicts it.
    Disputed,
}

/// One fact that needs attention, with every reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The fact.
    pub key: Key,
    /// Why, in the order of [`Reason`].
    pub reasons: Vec<Reason>,
}

/// Lists the facts that need attention at `now`, in key order, given the latest record of each fact.
pub fn review(latest: &[Record], now: Timestamp) -> Vec<Finding> {
    let current: BTreeMap<&Key, &Record> = latest.iter().map(|record| (&record.key, record)).collect();
    let stale = stale(latest);
    let examine = |record: &Record| {
        let fact = &record.fact;
        let mut moved = BTreeSet::new();
        let mut weak = BTreeSet::new();
        for source in &fact.rests_on {
            let now = current.get(&source.key);
            if stale.contains(&source.key) || now.is_none_or(|now| now.version != source.version) {
                moved.insert(source.key.clone());
            }
            if now.is_some_and(|now| retired(now.fact.status) || now.fact.status == Status::Disputed) {
                weak.insert(source.key.clone());
            }
        }
        let mut reasons = Vec::new();
        if !moved.is_empty() || fact.status == Status::Stale {
            reasons.push(Reason::Stale(moved.into_iter().collect()));
        }
        if !weak.is_empty() {
            reasons.push(Reason::WeakSource(weak.into_iter().collect()));
        }
        let bare = fact.evidence.is_empty() && fact.rests_on.is_empty();
        if fact.status == Status::Supported && fact.kind != Kind::Asserted && bare {
            reasons.push(Reason::Unsupported);
        }
        reasons.extend(fact.due.filter(|due| *due <= now).map(Reason::Due));
        match fact.status {
            Status::Proposed if !approved(record, &current) => reasons.push(Reason::Proposed),
            Status::Disputed => reasons.push(Reason::Disputed),
            _ => {}
        }
        reasons
    };
    current
        .values()
        .filter(|record| !retired(record.fact.status))
        .map(|record| Finding { key: record.key.clone(), reasons: examine(record) })
        .filter(|finding| !finding.reasons.is_empty())
        .collect()
}

/// Whether the latest decision about a record approves this version. It does not ask who wrote the decision: this
/// only shortens a list of things to look at. An approval that a later decision about another version follows is not
/// among the latest records, so whoever has the history must look there too, with [`crate::standing`].
fn approved(record: &Record, current: &BTreeMap<&Key, &Record>) -> bool {
    current.get(&Review::decision_key(&record.key)).is_some_and(|decision| {
        let review = Review::read(&decision.fact).and_then(Result::ok);
        review.is_some_and(|review| review.act == Act::Approve)
            && Review::version_of(decision, &record.key) == Some(record.version)
    })
}

/// Nobody relies on a retired fact, so it needs no attention itself.
fn retired(status: Status) -> bool {
    matches!(status, Status::Wrong | Status::Superseded)
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Evidence;

    use super::*;
    use crate::testing::{decision, key, record, time};

    fn sourced(name: &str, version: u64) -> Record {
        let mut sourced = record(name, version, &[]);
        sourced.fact.evidence = vec![Evidence { source: "report.pdf".into(), quote: None }];
        sourced
    }

    fn reasons(latest: &[Record], name: &str) -> Vec<Reason> {
        let found = review(latest, time(12)).into_iter().find(|finding| finding.key == key(name));
        found.map(|finding| finding.reasons).unwrap_or_default()
    }

    /// Scenario: review: A fact needs nothing
    #[test]
    fn a_sound_fact_is_not_listed() {
        assert!(review(&[sourced("a", 1), record("b", 1, &[("a", 1)])], time(12)).is_empty());
    }

    /// Scenario: review: A retired fact has problems
    #[test]
    fn retired_facts_are_left_out() {
        for status in [Status::Wrong, Status::Superseded] {
            let mut retired = record("a", 1, &[("gone", 1)]);
            retired.fact.status = status;
            retired.fact.due = Some(time(1));
            assert!(review(&[retired], time(12)).is_empty());
        }
    }

    /// Scenario: review: One source of two moved
    #[test]
    fn names_only_the_sources_that_moved() {
        let latest = [
            sourced("spend", 2),
            sourced("days", 1),
            record("pace", 1, &[("spend", 1), ("days", 1)]),
            record("alert", 1, &[("pace", 1), ("gone", 1)]),
        ];
        assert_eq!(reasons(&latest, "pace"), [Reason::Stale(vec![key("spend")])]);
        assert_eq!(reasons(&latest, "alert"), [Reason::Stale(vec![key("gone"), key("pace")])]);
    }

    /// Scenario: review: A supported fact has nothing behind it
    #[test]
    fn a_supported_fact_needs_something_behind_it() {
        let mut stated = record("stated", 1, &[]);
        stated.fact.kind = Kind::Asserted;
        let latest = [record("bare", 1, &[]), stated];
        assert_eq!(reasons(&latest, "bare"), [Reason::Unsupported]);
        assert!(reasons(&latest, "stated").is_empty());
    }

    /// Scenario: review: A source was already wrong
    #[test]
    fn weak_sources_are_named() {
        for status in [Status::Wrong, Status::Superseded, Status::Disputed] {
            let mut source = sourced("spend", 1);
            source.fact.status = status;
            let latest = [source, record("pace", 1, &[("spend", 1)])];
            assert_eq!(reasons(&latest, "pace"), [Reason::WeakSource(vec![key("spend")])]);
        }
    }

    /// Scenario: review: The date to look again has come
    #[test]
    fn a_fact_is_due_from_its_date() {
        for (due, expected) in [(13, vec![]), (12, vec![Reason::Due(time(12))])] {
            let mut fact = sourced("a", 1);
            fact.fact.due = Some(time(due));
            assert_eq!(reasons(&[fact], "a"), expected);
        }
    }

    /// Scenario: review: A proposal was approved
    #[test]
    fn an_approved_proposal_is_not_waiting() {
        let proposal = |version| {
            let mut proposal = sourced("report", version);
            proposal.fact.status = Status::Proposed;
            proposal
        };
        let approval = decision("report", 1, Act::Approve, 1);
        assert!(reasons(&[proposal(1), approval.clone()], "report").is_empty());
        assert_eq!(reasons(&[proposal(2), approval], "report"), [Reason::Proposed]);
        let refusal = decision("report", 1, Act::Refuse, 1);
        assert_eq!(reasons(&[proposal(1), refusal], "report"), [Reason::Proposed]);
    }

    /// Scenario: review: A person must decide
    #[test]
    fn open_decisions_are_listed() {
        for (status, reason) in [
            (Status::Proposed, Reason::Proposed),
            (Status::Disputed, Reason::Disputed),
            (Status::Stale, Reason::Stale(Vec::new())),
        ] {
            let mut open = sourced("a", 1);
            open.fact.status = status;
            assert_eq!(reasons(&[open], "a"), [reason]);
        }
    }
}
