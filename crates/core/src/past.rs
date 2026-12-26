use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Key, Kind, Record, Timestamp, Version};

use crate::spread::spread;

/// Returns what anyone could have known by `date`: the newest version of each fact that may appear, in key order.
///
/// Pass every version of the facts and of everything they rest on. A version whose sources are not all there is
/// left out: a missing fact weakens a test, and an early one ruins it.
pub fn public_by(history: &[Record], date: Timestamp) -> Vec<Record> {
    let mut shown: BTreeMap<&Key, &Record> = BTreeMap::new();
    for record in versions_public_by(history, date) {
        let newest = shown.entry(&record.key).or_insert(record);
        if record.version > newest.version {
            *newest = record;
        }
    }
    shown.into_values().cloned().collect()
}

/// Every version that may appear by `date`, in the order given. The rule is that of [`public_by`].
pub fn versions_public_by(history: &[Record], date: Timestamp) -> Vec<&Record> {
    fn node(record: &Record) -> (&Key, Version) {
        (&record.key, record.version)
    }
    let known: BTreeSet<_> = history.iter().map(node).collect();
    let too_early = history.iter().filter(|record| {
        appears_at(record) > date
            || record.fact.rests_on.iter().any(|source| !known.contains(&(&source.key, source.version)))
    });
    let links = history.iter().flat_map(|record| {
        record.fact.rests_on.iter().map(move |source| ((&source.key, source.version), node(record)))
    });
    let hidden = spread(links, too_early.map(node).collect());
    history.iter().filter(|record| !hidden.contains(&node(record))).collect()
}

/// The first moment a record may appear, before looking at its sources.
fn appears_at(record: &Record) -> Timestamp {
    let public = record.fact.public_at.unwrap_or(record.recorded_at);
    match record.fact.kind {
        Kind::Observed | Kind::Extracted => public,
        Kind::Derived | Kind::Asserted => public.max(record.recorded_at),
    }
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Period;

    use super::*;
    use crate::testing::{record, time};

    fn quoted(name: &str, version: u64, recorded: i64, public: Option<i64>) -> Record {
        let mut quoted = record(name, version, &[]);
        quoted.fact.kind = Kind::Extracted;
        quoted.recorded_at = time(recorded);
        quoted.fact.public_at = public.map(time);
        quoted
    }

    fn derived(name: &str, recorded: i64, rests_on: &[(&str, u64)]) -> Record {
        let mut derived = record(name, 1, rests_on);
        derived.recorded_at = time(recorded);
        derived
    }

    fn view(history: &[Record], date: i64) -> Vec<(String, u64)> {
        public_by(history, time(date)).iter().map(|r| (r.key.to_string(), r.version.0)).collect()
    }

    fn one(name: &str, version: u64) -> Vec<(String, u64)> {
        vec![(name.to_owned(), version)]
    }

    /// Scenario: past-views: A fact was public before we recorded it
    #[test]
    fn public_facts_appear_although_recorded_later() {
        assert_eq!(view(&[quoted("a", 1, 12, Some(4))], 6), one("a", 1));
    }

    /// Scenario: past-views: A fact was recorded before it was public
    #[test]
    fn private_facts_wait_until_they_are_public() {
        let history = [quoted("a", 1, 3, Some(4))];
        assert!(view(&history, 3).is_empty());
        assert_eq!(view(&history, 4), one("a", 1));
    }

    /// Scenario: past-views: The public date is unknown
    #[test]
    fn an_unknown_public_date_is_the_recorded_date() {
        let history = [quoted("a", 1, 12, None)];
        assert!(view(&history, 11).is_empty());
        assert_eq!(view(&history, 12), one("a", 1));
    }

    fn valid_for(from: i64, until: i64) -> [Record; 1] {
        let mut total = quoted("total", 1, 40, Some(26));
        total.fact.valid = Some(Period { from: Some(time(from)), until: Some(time(until)) });
        [total]
    }

    /// Scenario: past-views: A fact is about an earlier year
    #[test]
    fn being_about_the_past_does_not_show_a_fact_early() {
        assert!(view(&valid_for(1, 12), 25).is_empty());
        assert_eq!(view(&valid_for(1, 12), 26), one("total", 1));
    }

    /// Scenario: past-views: A fact is about the future
    #[test]
    fn being_about_the_future_does_not_hide_a_fact() {
        assert_eq!(view(&valid_for(90, 99), 30), one("total", 1));
    }

    /// Scenario: past-views: An analysis is given an early public date
    #[test]
    fn our_own_thinking_counts_from_its_recorded_date() {
        for kind in [Kind::Derived, Kind::Asserted] {
            let mut analysis = quoted("a", 1, 12, Some(4));
            analysis.fact.kind = kind;
            assert!(view(&[analysis.clone()], 11).is_empty(), "{kind:?} appeared early");
            assert_eq!(view(&[analysis], 12), one("a", 1));
        }
    }

    /// Scenario: past-views: A source becomes public after the conclusion was recorded
    #[test]
    fn conclusions_wait_for_their_sources() {
        let history = [
            derived("alert", 3, &[("pace", 1)]),
            derived("pace", 3, &[("spend", 1)]),
            quoted("spend", 1, 3, Some(5)),
        ];
        assert!(view(&history, 4).is_empty());
        assert_eq!(view(&history, 5).len(), 3);
    }

    /// Scenario: past-views: A source version cannot be found
    #[test]
    fn a_fact_with_an_unknown_source_is_left_out() {
        let history = [derived("pace", 3, &[("spend", 1)]), quoted("spend", 2, 3, None)];
        assert_eq!(view(&history, 99), one("spend", 2));
    }

    /// Scenario: past-views: Facts in a view rest on each other
    #[test]
    fn a_loop_appears_whole_or_not_at_all() {
        let history = [derived("a", 3, &[("b", 1)]), derived("b", 5, &[("a", 1)])];
        assert!(view(&history, 4).is_empty());
        assert_eq!(view(&history, 5).len(), 2);
    }

    /// Scenario: past-views: A publisher corrects a number
    #[test]
    fn a_published_correction_starts_on_its_own_date() {
        let history = [quoted("a", 1, 20, Some(1)), quoted("a", 2, 21, Some(3))];
        assert_eq!(view(&history, 2), one("a", 1));
        assert_eq!(view(&history, 4), one("a", 2));
    }

    /// Scenario: past-views: We misread a source
    #[test]
    fn a_fixed_copy_replaces_the_wrong_one_from_the_start() {
        assert_eq!(view(&[quoted("a", 2, 21, Some(1)), quoted("a", 1, 20, Some(1))], 2), one("a", 2));
    }

    /// Follows every link again for every fact. Slow and plain, to check the quick way.
    fn may_appear(all: &BTreeMap<(String, u64), &Record>, start: &Record, date: i64) -> bool {
        let mut seen = vec![(start.key.to_string(), start.version.0)];
        let mut next = 0;
        while next < seen.len() {
            let Some(record) = all.get(&seen[next]) else { return false };
            let public = record.fact.public_at.unwrap_or(record.recorded_at);
            let ours = matches!(record.fact.kind, Kind::Derived | Kind::Asserted);
            if public > time(date) || (ours && record.recorded_at > time(date)) {
                return false;
            }
            for source in &record.fact.rests_on {
                let node = (source.key.to_string(), source.version.0);
                if !seen.contains(&node) {
                    seen.push(node);
                }
            }
            next += 1;
        }
        true
    }

    #[test]
    fn agrees_with_the_plain_way_on_random_histories() {
        let mut state = 20_261_225_u64;
        let mut pick = |below: u64| {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % below
        };
        let mut shown = 0;
        for _ in 0..5_000 {
            let mut history = Vec::new();
            for name in ["a", "b", "c", "d"] {
                for version in 1..=pick(4) {
                    let sources: Vec<_> =
                        (0..pick(3)).map(|_| (["a", "b", "c", "d"][pick(4) as usize], 1 + pick(3))).collect();
                    let mut made = record(name, version, &sources);
                    made.fact.kind =
                        [Kind::Observed, Kind::Extracted, Kind::Derived, Kind::Asserted][pick(4) as usize];
                    made.recorded_at = time(pick(10) as i64);
                    made.fact.public_at = (pick(2) == 0).then(|| time(pick(10) as i64));
                    history.push(made);
                }
            }
            let date = pick(10) as i64;
            let all = history.iter().map(|r| ((r.key.to_string(), r.version.0), r)).collect();
            let mut expected: BTreeMap<String, Version> = BTreeMap::new();
            for record in history.iter().filter(|record| may_appear(&all, record, date)) {
                let newest = expected.entry(record.key.to_string()).or_insert(record.version);
                *newest = record.version.max(*newest);
            }
            shown += expected.len();
            let expected: Vec<_> = expected.into_iter().map(|(name, version)| (name, version.0)).collect();
            assert_eq!(view(&history, date), expected);
        }
        assert!(shown > 5_000, "only {shown} facts were shown, so this compared too little");
    }
}
