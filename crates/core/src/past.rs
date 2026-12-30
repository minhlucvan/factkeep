use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Address, Dependency, FactId, Key, Kind, Ran, Recipe, Record, Script, Timestamp, Version,
};

use crate::sources::Sources;
use crate::spread::spread;

/// Returns what anyone could have known by `date`: the newest version of each fact that may appear, in key order.
///
/// Pass every version of the facts and of everything they rest on. A version whose sources are not all there is
/// left out: a missing fact weakens a test, and an early one ruins it.
pub fn public_by(history: &[Record], date: Timestamp) -> Vec<Record> {
    let mut shown: BTreeMap<Key, Record> = BTreeMap::new();
    for record in versions_public_by(history, date) {
        let is_newer = shown.get(&record.key).is_none_or(|known| record.version > known.version);
        if is_newer {
            shown.insert(record.key.clone(), record);
        }
    }
    shown.into_values().collect()
}

/// Every version that may appear by `date`, in the order given. The rule is that of [`public_by`].
///
/// All versions of a fact have the key where it stood at that date, or its first key if it was recorded later. Nothing
/// names a key that it got afterwards, because that would tell what became of it. If two facts would have the same
/// key, the one that was there first has it, and the other is left out with all that rests on it.
///
/// A recipe that names something which is not shown says only of which kind it is.
pub fn versions_public_by(history: &[Record], date: Timestamp) -> Vec<Record> {
    versions_public_among(history, date, &BTreeSet::new())
}

/// The same for whoever may not read the facts in `closed`: none of them is given, and none takes an address from another
/// fact. What rests on one of them waits for its date all the same.
pub fn versions_public_among(history: &[Record], date: Timestamp, closed: &BTreeSet<FactId>) -> Vec<Record> {
    let is_closed = |record: &Record| record.id.as_ref().is_some_and(|id| closed.contains(id));
    let facts = Facts::new(history);
    let link_to = |link: &Dependency| facts.version(link);
    let is_early = |(place, record): &(usize, &Record)| {
        facts.all[facts.of[*place]].versions[&record.version] != *place
            || appears_at(record) > date
            || record.fact.rests_on.iter().any(|link| link_to(link).is_none())
    };
    let mut start: BTreeSet<usize> =
        history.iter().enumerate().filter(is_early).map(|(place, _)| place).collect();
    let hidden = loop {
        let links = history.iter().enumerate().flat_map(|(place, record)| {
            record.fact.rests_on.iter().filter_map(link_to).map(move |source| (source, place))
        });
        let hidden = spread(links, start.clone());
        let before = start.len();
        start.extend(facts.in_the_way(&hidden, date, is_closed));
        if start.len() == before {
            break hidden;
        }
    };

    let shown: BTreeSet<&FactId> = facts
        .all
        .iter()
        .filter(|fact| fact.last(&hidden).is_some())
        .filter_map(|fact| fact.newest.id.as_ref())
        .collect();
    // The key by which a link names its source at that date. Someone can have written the link later, with the key of that day.
    let known_as = |link: &Dependency| {
        let source = facts.all[facts.sources.meant(link)?].newest;
        let is_known = left_by(source, date).iter().any(|left| left.key == link.key);
        (!is_known && FactId::at(&link.key).is_none()).then(|| key_at(source, date).clone())
    };
    let is_shown = |link: &Dependency| link_to(link).is_some_and(|place| !hidden.contains(&place));
    let is_there = |key: &Key| {
        history.iter().enumerate().any(|(place, record)| record.key == *key && !hidden.contains(&place))
    };
    // Whether the recipe of a version names only what the view shows. What has no date of its own counts from the day when
    // the version was recorded.
    let names_only_shown = |record: &Record, recipe: &Recipe| {
        let is_recorded = record.recorded_at <= date;
        match recipe {
            Recipe::Formula { .. } | Recipe::Hidden { .. } => true,
            Recipe::Query { ran: Ran::Commit(commit), .. } => is_recorded && *commit <= record.commit,
            Recipe::Query { ran: Ran::Time(ran), .. } => *ran <= date,
            Recipe::Script { script: Script::File { .. } } => is_recorded,
            Recipe::Script { script: Script::Fact(link) } => is_shown(link),
            Recipe::Step { playbook, run, .. } => is_shown(playbook) && is_there(run),
        }
    };
    let as_then = |place: usize| {
        let fact = &facts.all[facts.of[place]];
        let mut record = Record { addresses: Vec::new(), before: Vec::new(), ..history[place].clone() };
        record.key = key_at(fact.newest, date).clone();
        if fact.last(&hidden) == Some(place) {
            record.addresses = left_by(fact.newest, date).to_vec();
            record.before =
                fact.newest.before.iter().filter(|one| shown.contains(&one.id)).cloned().collect();
        }
        for link in &mut record.fact.rests_on {
            if let Some(key) = known_as(link) {
                link.key = key;
            }
        }
        record.made = record.made.map(|recipe| {
            if !names_only_shown(&history[place], &recipe) {
                return Recipe::Hidden { was: recipe.how() };
            }
            match recipe.names().and_then(known_as) {
                Some(key) => recipe.with_key(key),
                None => recipe,
            }
        });
        record
    };
    let is_given = |place: &usize| !hidden.contains(place) && !is_closed(&history[*place]);
    (0..history.len()).filter(is_given).map(as_then).collect()
}

/// The moves of a fact until `date`.
pub(crate) fn left_by(newest: &Record, date: Timestamp) -> &[Address] {
    let count = newest.addresses.iter().take_while(|left| left.moved_at <= date).count();
    &newest.addresses[..count]
}

/// Where a fact stood at `date`, or first if it was recorded later.
fn key_at(newest: &Record, date: Timestamp) -> &Key {
    let last = left_by(newest, date).last().map(|left| &left.to);
    last.or(newest.addresses.first().map(|left| &left.key)).unwrap_or(&newest.key)
}

/// One fact of a history, wherever its versions were written.
struct One<'a> {
    newest: &'a Record,
    /// Where each version is in the history.
    versions: BTreeMap<Version, usize>,
}

impl One<'_> {
    fn last(&self, hidden: &BTreeSet<usize>) -> Option<usize> {
        self.versions.values().rev().find(|place| !hidden.contains(place)).copied()
    }
}

/// The facts of a history.
struct Facts<'a> {
    all: Vec<One<'a>>,
    /// Which fact each record belongs to.
    of: Vec<usize>,
    sources: Sources<'a>,
}

impl<'a> Facts<'a> {
    fn new(history: &'a [Record]) -> Self {
        let mut all: Vec<One> = Vec::new();
        // A note that nobody ever committed has no id, and has never moved either.
        let mut known: BTreeMap<(Option<&FactId>, Option<&Key>), usize> = BTreeMap::new();
        let mut of = Vec::new();
        for (place, record) in history.iter().enumerate() {
            let name = (record.id.as_ref(), record.id.is_none().then_some(&record.key));
            let fact = *known.entry(name).or_insert_with(|| {
                all.push(One { newest: record, versions: BTreeMap::new() });
                all.len() - 1
            });
            of.push(fact);
            let one = &mut all[fact];
            one.versions.entry(record.version).or_insert(place);
            if record.version > one.newest.version {
                one.newest = record;
            }
        }
        let sources = Sources::new(all.iter().map(|one| one.newest).collect());
        Self { all, of, sources }
    }

    /// Where the version is that a link names.
    fn version(&self, link: &Dependency) -> Option<usize> {
        self.all[self.sources.meant(link)?].versions.get(&link.version).copied()
    }

    /// The versions of each fact whose key at that date belongs to another one that is shown.
    fn in_the_way(
        &self,
        hidden: &BTreeSet<usize>,
        date: Timestamp,
        is_closed: impl Fn(&Record) -> bool,
    ) -> Vec<usize> {
        let mut there: BTreeMap<&Key, &One> = BTreeMap::new();
        let mut out = Vec::new();
        for one in self.all.iter().filter(|one| one.last(hidden).is_some() && !is_closed(one.newest)) {
            let key = key_at(one.newest, date);
            let first = |one: &One| one.versions.keys().next().copied();
            let loser = match there.get(key) {
                Some(other) if first(other) <= first(one) => Some(one),
                other => {
                    let other = other.copied();
                    there.insert(key, one);
                    other
                }
            };
            out.extend(loser.into_iter().flat_map(|loser| loser.versions.values().copied()));
        }
        out
    }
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
    use factkeep_contract::{CommitId, How, Period};

    use super::*;
    use crate::testing::{after, key, moved, record, time, written_at};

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

    /// Two facts had one address, and the reader may not read the first.
    #[test]
    fn a_closed_fact_takes_no_address_and_its_date_still_counts() {
        let mut hush = quoted("shop/a", 1, 1, None);
        hush.id = Some(crate::testing::id(1));
        let mut open = quoted("shop/a", 1, 20, Some(4));
        open.id = Some(crate::testing::id(2));
        let history = [hush.clone(), open.clone()];
        let ids = |all: Vec<Record>| all.into_iter().map(|one| one.id).collect::<Vec<_>>();
        assert_eq!(ids(versions_public_by(&history, time(6))), [hush.id.clone()]);
        let closed = BTreeSet::from([hush.id.unwrap()]);
        assert_eq!(ids(versions_public_among(&history, time(6), &closed)), [open.id]);
        // What rests on a closed one waits for it as before.
        let mut spend = quoted("spend", 1, 3, Some(5));
        spend.id = Some(crate::testing::id(3));
        let history = [derived("pace", 3, &[("spend", 1)]), spend.clone()];
        let closed = BTreeSet::from([spend.id.unwrap()]);
        assert_eq!(versions_public_among(&history, time(4), &closed).len(), 0);
        assert_eq!(versions_public_among(&history, time(5), &closed).len(), 1);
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

    fn made(record: Record, made: Recipe) -> Record {
        Record { made: Some(made), ..record }
    }

    fn by_script(name: &str, version: u64) -> Recipe {
        Recipe::Script { script: Script::Fact(Dependency::new(key(name), Version(version))) }
    }

    /// The recipe of `total` in a view.
    fn told(history: &[Record], date: i64) -> Recipe {
        let shown = public_by(history, time(date));
        let total = shown.into_iter().find(|record| record.key.as_str() == "total");
        total.and_then(|total| total.made).unwrap()
    }

    /// Scenario: recipes: The script became public later
    #[test]
    fn a_recipe_does_not_name_what_the_view_does_not_show() {
        let total = |recipe| made(quoted("total", 1, 40, Some(3)), recipe);
        let hidden = |was| Recipe::Hidden { was };
        let script = quoted("tools/sum", 1, 2, Some(5));
        let history = [total(by_script("tools/sum", 1)), script];
        assert_eq!(told(&history, 4), hidden(How::Script));
        assert_eq!(told(&history, 5), by_script("tools/sum", 1));
        // Nobody can tell when a script became public that is not there.
        assert_eq!(told(&history[..1], 99), hidden(How::Script));

        // A file, a run and a commit of ours have no public date, so they count from the day when this was written.
        let file = Recipe::Script { script: Script::File { path: "a.py".into(), sha256: "a".repeat(64) } };
        let step = |run: &str| {
            let playbook = Dependency::new(key("book"), Version(1));
            Recipe::Step { playbook, step: "count".into(), run: key(run) }
        };
        let book = quoted("book", 1, 2, None);
        for (recipe, was) in [(file, How::Script), (step("sys/runs/a"), How::Step)] {
            let history = [total(recipe.clone()), book.clone(), quoted("sys/runs/a", 1, 40, None)];
            assert_eq!((told(&history, 39), told(&history, 40)), (hidden(was), recipe));
        }
        assert_eq!(told(&[total(step("sys/runs/b")), book], 99), hidden(How::Step));
        let late =
            [total(step("sys/runs/a")), quoted("book", 1, 2, Some(50)), quoted("sys/runs/a", 1, 40, None)];
        assert_eq!((told(&late, 49), told(&late, 50)), (hidden(How::Step), step("sys/runs/a")));
        let query = |ran| Recipe::Query { words: "q".into(), ran };
        for (ran, before, from) in [(Ran::Time(time(7)), 6, 7), (Ran::Commit(CommitId(1)), 39, 40)] {
            let history = [total(query(ran.clone()))];
            assert_eq!((told(&history, before), told(&history, from)), (hidden(How::Query), query(ran)));
        }
        // Nobody can have seen a commit that came after their own.
        assert_eq!(told(&[total(query(Ran::Commit(CommitId(9_999))))], 99), hidden(How::Query));
        let formula = Recipe::Formula { words: "a / b".into() };
        assert_eq!(told(&[total(formula.clone())], 3), formula);
    }

    /// Scenario: past-views: A fact moved after the date
    #[test]
    fn a_recipe_does_not_tell_of_a_later_move() {
        let script = moved(1, quoted("secret-plan/sum", 1, 2, None), &[("tools/sum", 1, 50)]);
        let total = made(quoted("total", 1, 60, Some(3)), by_script("secret-plan/sum", 1));
        let history = [written_at("tools/sum", script), total];
        assert_eq!(told(&history, 49), by_script("tools/sum", 1));
        assert_eq!(told(&history, 50), by_script("secret-plan/sum", 1));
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

    /// Scenario: past-views: A fact moved after the date
    #[test]
    fn a_view_says_nothing_of_a_later_move() {
        let tea = moved(1, quoted("failed/tea", 2, 20, Some(3)), &[("ideas/tea", 1, 5), ("bets/tea", 2, 70)]);
        let first = moved(1, quoted("ideas/tea", 1, 3, None), &[]);
        let mut later = quoted("later", 1, 80, Some(4));
        later.fact.rests_on = record("x", 1, &[("failed/tea", 2)]).fact.rests_on;
        let history = [first, written_at("bets/tea", tea), later];
        for (date, name, version) in
            [(4, "ideas/tea", 2), (6, "bets/tea", 2), (69, "bets/tea", 2), (70, "failed/tea", 2)]
        {
            let shown = public_by(&history, time(date));
            let names: Vec<_> = shown.iter().map(|record| (record.key.as_str(), record.version.0)).collect();
            assert_eq!(names, [(name, version), ("later", 1)].map(|one| one), "{date}");
            assert_eq!(serde_json::to_string(&shown).unwrap().contains("failed"), date == 70, "{shown:?}");
            assert_eq!(serde_json::to_string(&shown).unwrap().contains("bets"), date > 5, "{shown:?}");
            // The link still leads to its source, and nothing is stale by it.
            assert!(crate::stale(&shown).is_empty(), "{shown:?}");
        }
    }

    /// Scenario: past-views: A fact was recorded and moved after it was public
    #[test]
    fn a_fact_recorded_later_has_its_first_key() {
        let price = moved(1, quoted("prices/gas", 1, 50, Some(4)), &[("price", 1, 60)]);
        let history = [written_at("price", price)];
        assert_eq!(view(&history, 6), one("price", 1));
        assert_eq!(view(&history, 60), one("prices/gas", 1));
    }

    /// Scenario: past-views: A conclusion rests on a fact that moved
    #[test]
    fn a_conclusion_keeps_the_source_that_it_used() {
        let old = moved(1, record("archive/pace", 2, &[]), &[("pace", 2, 10)]);
        let old = Record { recorded_at: time(3), ..written_at("pace", old) };
        let new = |public| after(quoted("pace", 3, 20, public), 2, "pace", 2, 1);
        for public in [None, Some(1)] {
            let history = [old.clone(), new(public), derived("alert", 5, &[("pace", 2)])];
            let names = |date| view(&history, date).into_iter().map(|(name, _)| name).collect::<Vec<_>>();
            assert!(!names(4).contains(&"alert".to_owned()));
            assert_eq!(view(&history, 9), [("alert".to_owned(), 1), ("pace".to_owned(), 2)]);
            let expected: &[&str] = if public.is_some() {
                &["alert", "archive/pace", "pace"]
            } else {
                &["alert", "archive/pace"]
            };
            assert_eq!(names(12), expected);
            assert_eq!(names(20), ["alert", "archive/pace", "pace"]);
        }
        // Without the fact that left, nobody can know what the conclusion rests on.
        assert_eq!(view(&[new(None), derived("alert", 5, &[("pace", 2)])], 30), one("pace", 3));
    }

    /// Scenario: past-views: Two facts would have one key
    #[test]
    fn the_fact_that_was_there_first_keeps_its_key() {
        let old = moved(1, quoted("archive/plan", 1, 3, None), &[("plan", 1, 10)]);
        let new = after(quoted("plan", 2, 20, Some(4)), 2, "plan", 1, 1);
        let mut above = quoted("above", 1, 21, Some(4));
        above.fact.rests_on = record("x", 1, &[("plan", 2)]).fact.rests_on;
        for history in [
            [written_at("plan", old.clone()), new.clone(), above.clone()],
            [above.clone(), new.clone(), written_at("plan", old)],
        ] {
            assert_eq!(view(&history, 5), one("plan", 1));
            assert_eq!(view(&history, 10).len(), 3);
        }
        // The older one was not public yet, so nobody is in the way, and nothing tells of it.
        let hidden = moved(1, quoted("archive/plan", 1, 3, Some(90)), &[("plan", 1, 10)]);
        let shown = public_by(&[written_at("plan", hidden), new, above], time(5));
        assert_eq!(shown.len(), 2);
        assert!(shown.iter().all(|record| record.before.is_empty()), "{shown:?}");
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

    /// Facts that moved, with links by the names of any day, show the same versions as facts that never did.
    #[test]
    fn moves_change_only_the_keys_on_random_histories() {
        let mut state = 20_261_227_u64;
        let mut pick = |below: u64| {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % below
        };
        let mut moves = 0;
        for _ in 0..3_000 {
            let (mut still, mut gone) = (Vec::new(), Vec::new());
            // How many versions each fact has, and after which version and when it moved: at most twice.
            let facts: Vec<(u64, Vec<(u64, i64)>)> = (0..4)
                .map(|_| {
                    let versions = pick(4);
                    let first = (1 + pick(3), 1 + pick(5) as i64);
                    let second = (first.0 + pick(2), first.1 + 1 + pick(4) as i64);
                    let left = [first, second].into_iter().take(pick(3) as usize);
                    (versions, left.filter(|(last, _)| *last <= versions).collect())
                })
                .collect();
            let name = |fact: usize, stretch: usize| format!("f{fact}/{stretch}");
            for (fact, (versions, left)) in facts.iter().enumerate() {
                for version in 1..=*versions {
                    let (mut plain, mut links) = (Vec::new(), Vec::new());
                    for _ in 0..pick(3) {
                        let (to, about) = (pick(4) as usize, 1 + pick(3));
                        // Every address that this version had is a name for it.
                        let first = facts[to].1.iter().take_while(|(last, _)| *last < about).count();
                        let stretch = first + pick((facts[to].1.len() - first) as u64 + 1) as usize;
                        plain.push((name(to, 0), about));
                        links.push((name(to, stretch), about));
                    }
                    let kind =
                        [Kind::Observed, Kind::Extracted, Kind::Derived, Kind::Asserted][pick(4) as usize];
                    let (recorded, public) = (pick(10) as i64, (pick(2) == 0).then(|| time(pick(10) as i64)));
                    let made = |at: &str, links: &[(String, u64)]| {
                        let links: Vec<_> =
                            links.iter().map(|(name, version)| (name.as_str(), *version)).collect();
                        let mut made = record(at, version, &links);
                        (made.fact.kind, made.fact.public_at, made.recorded_at) =
                            (kind, public, time(recorded));
                        made.id = Some(crate::testing::id(fact as u64));
                        made
                    };
                    still.push(made(&name(fact, 0), &plain));
                    let written = name(fact, left.iter().take_while(|(last, _)| *last < version).count());
                    let mut one = made(&written, &links);
                    if version == *versions {
                        let names: Vec<String> = (0..left.len()).map(|stretch| name(fact, stretch)).collect();
                        let left: Vec<_> = names
                            .iter()
                            .zip(left)
                            .map(|(name, (last, when))| (name.as_str(), *last, *when))
                            .collect();
                        one = moved(fact as u64, made(&name(fact, left.len()), &links), &left);
                        one = written_at(&written, one);
                        moves += left.len();
                    }
                    gone.push(one);
                }
            }
            for date in 0..10 {
                let expected: Vec<_> = view(&still, date)
                    .into_iter()
                    .map(|(at, version)| {
                        let fact: usize = at[1..2].parse().unwrap();
                        let count = facts[fact].1.iter().filter(|(_, when)| *when <= date).count();
                        (name(fact, count), version)
                    })
                    .collect();
                assert_eq!(view(&gone, date), expected, "{gone:#?}");
            }
        }
        assert!(moves > 1_000, "only {moves} moves, so this compared too little");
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
