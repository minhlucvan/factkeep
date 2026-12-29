use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Act, Key, Kind, Record, Review, Ruling, Status, Timestamp};

use crate::artifact::{about, counts};
use crate::mandates::accepts_at;
use crate::sources::Sources;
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
    let sources = Sources::new(latest.iter().collect());
    let stale = stale(latest);
    let examine = |record: &Record| {
        let fact = &record.fact;
        let mut moved = BTreeSet::new();
        let mut weak = BTreeSet::new();
        for source in &fact.rests_on {
            let now = sources.nearest(source).map(|place| &latest[place]);
            // Where it stands now, because that is where someone has to look.
            let key = now.map_or(&source.key, |now| &now.key);
            if stale.contains(key) || now.is_none_or(|now| now.version != source.version) {
                moved.insert(key.clone());
            }
            if now.is_some_and(|now| retired(now.fact.status) || now.fact.status == Status::Disputed) {
                weak.insert(key.clone());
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
            Status::Proposed if !is_accepted(record, &current) => reasons.push(Reason::Proposed),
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

/// Whether the latest decision about a record approves this version, or a mandate accepted it and the decision does not
/// refuse it. It does not ask who wrote either: this only shortens a list of things to look at. An approval that a later
/// decision about another version follows is not among the latest records, so whoever has the history must look there
/// too, with [`crate::standing`].
fn is_accepted(record: &Record, current: &BTreeMap<&Key, &Record>) -> bool {
    let is_about = |one: &&&Record| about(one, record) == Some(record.version);
    let decision = current.get(&Review::decision_key(&record.key)).filter(is_about);
    let said = decision.and_then(|one| Some((Review::read(&one.fact)?.ok()?, one.commit)));
    match said {
        Some((Review { act: Act::Approve, .. }, commit)) if counts(record, commit) => true,
        Some((Review { act: Act::TakeBack, left, .. }, _)) if left == Some(record.version) => true,
        Some((Review { act: Act::Refuse, .. }, _)) => false,
        _ => {
            let ruling = current.get(&Ruling::key(&record.key)).filter(is_about);
            ruling
                .and_then(|one| Ruling::read(&one.fact))
                .is_some_and(|ruling| accepts_at(&ruling, record.now()))
        }
    }
}

/// Nobody relies on a retired fact, so it needs no attention itself.
fn retired(status: Status) -> bool {
    matches!(status, Status::Wrong | Status::Superseded)
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{Dependency, Evidence, Version};

    use super::*;
    use crate::testing::{after, decision, key, moved, record, time};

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

    /// Scenario: review: A mandate accepted the version
    #[test]
    fn what_a_mandate_accepted_is_not_waiting() {
        let link = |name: &str, version| Dependency::new(key(name), Version(version));
        let ruling = Ruling {
            mandate: link("sys/mandates/tea", 1),
            given_by: "people/ana".into(),
            accepted: true,
            stopped: None,
            checks: Vec::new(),
            sample: false,
            again: None,
            around: Vec::new(),
            also: Vec::new(),
        };
        let about = |version| Record {
            key: Ruling::key(&key("tea")),
            fact: ruling.fact(link("tea", version)),
            ..record("x", 1, &[])
        };
        let tea = |version| {
            let mut tea = record("tea", version, &[]);
            tea.fact.status = Status::Proposed;
            tea
        };
        let waits = |latest: &[Record]| {
            let found = review(latest, time(1));
            found.iter().any(|one| one.key == key("tea") && one.reasons.contains(&Reason::Proposed))
        };
        assert!(!waits(&[tea(1), about(1)]));
        assert!(waits(&[tea(2), about(1)]));
        assert!(waits(&[tea(1), about(1), decision("tea", 1, Act::Refuse, 1)]), "a person said no");
        let mut stopped = about(1);
        stopped.fact = Ruling { accepted: false, ..ruling.clone() }.fact(link("tea", 1));
        assert!(waits(&[tea(1), stopped]));
        let stands = |to: &str| {
            let mut page = moved(1, sourced(to, 1), &[("tea", 1, 5)]);
            page.fact.status = Status::Proposed;
            let ruling = Record { key: Ruling::key(&key(to)), ..about(1) };
            reasons(&[page, ruling], to).is_empty()
        };
        assert!(stands("archive/tea"));
        assert!(!stands("handbook/tea"), "agents work by what stands there");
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

    /// Scenario: staleness: A source has another address
    #[test]
    fn a_moved_source_is_named_where_it_stands() {
        let mut spend = moved(1, sourced("costs/spend", 3), &[("spend", 2, 5)]);
        spend.fact.status = Status::Wrong;
        let new = after(sourced("spend", 4), 2, "spend", 2, 1);
        let latest = [spend, new, record("pace", 1, &[("spend", 2)])];
        let named = vec![key("costs/spend")];
        assert_eq!(reasons(&latest, "pace"), [Reason::Stale(named.clone()), Reason::WeakSource(named)]);
    }

    /// Scenario: staleness: A new fact has the address of the source
    #[test]
    fn a_wrong_new_fact_is_not_the_source() {
        let mut new = after(sourced("spend", 3), 2, "spend", 2, 1);
        new.fact.status = Status::Wrong;
        // Nobody read the fact that left, so all that is known is that the source is not here.
        let latest = [new, record("pace", 1, &[("spend", 2)])];
        assert_eq!(reasons(&latest, "pace"), [Reason::Stale(vec![key("spend")])]);
    }

    /// Scenario: artifact-reviews: An approved page moves
    #[test]
    fn an_approved_proposal_that_moved_is_not_waiting() {
        let waits = |to: &str, said_at: u64| {
            let mut page = moved(1, sourced(to, 1), &[("report", 1, 5)]);
            page.fact.status = Status::Proposed;
            let mut yes = decision("report", 1, Act::Approve, 1);
            (yes.key, yes.commit) = (Review::decision_key(&key(to)), factkeep_contract::CommitId(said_at));
            reasons(&[page, yes], to) == [Reason::Proposed]
        };
        assert!(!waits("archive/report", 2));
        assert!(waits("handbook/report", 2), "the yes is from before it came there");
        assert!(!waits("handbook/report", 6));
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
