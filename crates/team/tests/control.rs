//! How a person stops a mandate, takes back what it accepted, tries one on the past, and what they see of it.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, at, block_on, key, nothing};
use factkeep_contract::{
    Act, At, Dependency, Expected, Fact, Kind, Mandate, Record, Ruling, Status, StoppedBy, Store, Timestamp,
    Version, Write,
};
use factkeep_team::shapes::{
    AcceptedAsk, LeftAsk, LeftFact, PauseMandate, Push, ResumeMandate, SeenBy, Today, TryMandate,
    UndoMandate, Undone, Wants, Who,
};
use serde_json::{Value, json};

over_both! {
    a_source_was_wrong_for_a_day
    one_version_is_taken_back
    a_new_version_makes_stale_before_any_yes
    what_comes_back_counts_as_it_did
    what_moved_comes_back_as_it_was
    what_moved_to_power_comes_back_without_a_ruling
    all_mandates_stop
    a_person_goes_on
    the_list_counts
    a_normal_day
    one_of_the_sample_is_wrong
    a_try_on_the_past
    more_was_accepted_since_they_looked
    one_changed_since_they_looked
    since_another_day
    what_one_mandate_left
}

const DAY: i64 = 24 * 60;

fn terms(more: &Value) -> Value {
    let mut terms =
        json!({"covers": {"scope": "shop/market", "from": ["agents"]}, "until": "2026-06-30", "sample": 0});
    for (name, value) in more.as_object().unwrap() {
        terms[name] = value.clone();
    }
    common::mandate(&terms)
}

fn proposed(value: impl Into<Value>) -> Fact {
    Fact::new(value, Kind::Asserted, Status::Proposed)
}

fn put<S: Store>(world: &World<S>, who: &Who, name: &str, fact: Fact) -> Version {
    let saw = world.get(name).map(|record| record.version);
    let expected = vec![Expected { key: key(name), version: saw }];
    block_on(world.team.write(who, vec![Write::new(key(name), fact)], expected)).unwrap().versions[0]
}

fn write<S: Store>(world: &World<S>, who: &Who, name: &str, value: impl Into<Value>) -> Version {
    put(world, who, name, proposed(value))
}

fn give<S: Store>(world: &World<S>, name: &str, more: &Value) {
    let place = format!("mandates/{name}");
    let version = write(world, &agent("writer"), &place, terms(more));
    world.judge(&place, version.0, Act::Approve);
}

fn ruling<S: Store>(world: &World<S>, name: &str) -> Option<Ruling> {
    let newest = world.get(name).unwrap();
    let record = world.get(Ruling::key(&key(name)).as_str())?;
    (record.fact.rests_on[0].version == newest.version).then(|| Ruling::read(&record.fact).unwrap())
}

fn is_accepted<S: Store>(world: &World<S>, name: &str) -> bool {
    ruling(world, name).is_some_and(|ruling| ruling.accepted)
}

fn versions<S: Store>(world: &World<S>, name: &str) -> Vec<Record> {
    block_on(world.store.history(&[key(name)], At::Latest)).unwrap().remove(0)
}

fn undo<S: Store>(world: &World<S>, since: Timestamp, yes: bool) -> Undone {
    let ask = UndoMandate {
        mandate: key("mandates/tea"),
        since: Some(since),
        only: None,
        why: "the list was from last year".into(),
        yes,
        saw: None,
    };
    block_on(world.team.undo(&ana(), &ask)).unwrap()
}

fn today<S: Store>(world: &World<S>) -> Today {
    block_on(world.team.today(&ana(), &SeenBy::default())).unwrap()
}

/// Scenario: mandates: A source was wrong for a day
/// Scenario: mandates: The history stays
fn a_source_was_wrong_for_a_day<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    let name = |number: usize| format!("shop/market/{number}");
    // Half of them have a value from before.
    for number in 0..20 {
        write(&world, &agent("writer"), &name(number), 4);
    }
    world.later(DAY);
    let since = (world.clock)();
    for number in 0..40 {
        write(&world, &agent("writer"), &name(number), 9);
    }
    let report = |rests: usize| {
        let mut fact = proposed("all teas");
        fact.rests_on = vec![at(&name(rests), if rests < 20 { 2 } else { 1 })];
        fact
    };
    put(&world, &agent("writer"), "reports/old", report(0));
    put(&world, &agent("writer"), "reports/new", report(30));
    write(&world, &ana(), &name(7), 5);

    let before = world.last();
    let shown = undo(&world, since, false);
    assert_eq!((shown.done, shown.back.len(), shown.kept.len()), (false, 39, 1));
    let rests: Vec<&str> = shown.rests.iter().map(|one| one.key.as_str()).collect();
    assert_eq!(rests, ["reports/new", "reports/old"]);
    assert_eq!(world.last(), before, "it was only shown");

    let done = undo(&world, since, true);
    assert_eq!((done.done, done.back.len(), done.rests.len()), (true, 39, 2));
    assert_eq!((&done.kept[0].now, done.kept[0].accepted), (&at(&name(7), 3), Version(2)));
    assert!(done.kept[0].why.contains("people/ana wrote version 3"), "{}", done.kept[0].why);
    assert_eq!(world.get(&name(7)).unwrap().fact.value, 5);
    let mut commits = std::collections::BTreeSet::new();
    for number in (0..40).filter(|number| *number != 7) {
        let all = versions(&world, &name(number));
        let last = all.last().unwrap();
        commits.insert(last.commit);
        assert_eq!(last.by.person.as_deref(), Some("people/ana"));
        assert!(last.fact.text.contains("people/ana") && last.fact.text.contains("from last year"));
        // What was accepted is still there.
        assert_eq!(all[all.len() - 2].fact.value, 9);
        if number < 20 {
            assert_eq!((last.version, &last.fact.value), (Version(3), &json!(4)));
            let ruling = ruling(&world, &name(number)).unwrap();
            assert_eq!((ruling.accepted, ruling.again), (true, Some(Version(1))));
        } else {
            assert_eq!((last.version, last.fact.status), (Version(2), Status::Wrong));
        }
    }
    assert_eq!(commits.len(), 1, "all of it, or nothing");
    let stale =
        block_on(factkeep_app::Facts::new(world.store.clone(), world.clock.clone()).review(None)).unwrap();
    let is_stale = |name: &str| {
        let reasons = stale.iter().find(|one| one.key == key(name)).map(|one| format!("{:?}", one.reasons));
        reasons.is_some_and(|reasons| reasons.contains("Stale"))
    };
    assert!(is_stale("reports/old") && is_stale("reports/new"));
    // A second time there is nothing left, and nothing is written.
    let again = undo(&world, since, true);
    assert_eq!((again.done, again.back.len()), (false, 0));
}

/// Scenario: staleness: The new version waits for a yes
fn a_new_version_makes_stale_before_any_yes<S: Store>(world: World<S>) {
    for decided in [Act::Approve, Act::Refuse] {
        let name = |last: &str| format!("shop/{decided:?}/{last}").to_lowercase();
        let on = |source: &str| {
            let mut fact = proposed("rests on it");
            fact.rests_on = vec![at(&name(source), 1)];
            fact
        };
        write(&world, &agent("writer"), &name("germination"), 88);
        world.judge(&name("germination"), 1, Act::Approve);
        put(&world, &agent("writer"), &name("plan"), on("germination"));
        put(&world, &agent("writer"), &name("order"), on("plan"));
        let stale = || {
            let facts = factkeep_app::Facts::new(world.store.clone(), world.clock.clone());
            let scope = key(&format!("shop/{decided:?}").to_lowercase());
            let all = block_on(facts.review(Some(&scope))).unwrap();
            let stale = all.into_iter().filter(|one| format!("{:?}", one.reasons).contains("Stale"));
            stale.map(|one| one.key.to_string()).collect::<Vec<_>>()
        };
        assert!(stale().is_empty());

        write(&world, &agent("writer"), &name("germination"), 61);
        let both = [name("order"), name("plan")];
        assert_eq!(stale(), both, "nobody said yes yet");
        world.judge(&name("germination"), 2, decided);
        assert_eq!(stale(), both, "a decision changes nothing of it");
    }
}

fn one_version_is_taken_back<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({"check": [{"rule": "moves-at-most", "percent": 50}]}));
    write(&world, &agent("writer"), "shop/market/salt", 1);
    world.judge("shop/market/salt", 1, Act::Approve);
    give(&world, "all", &json!({"over_people": true, "covers": {"scope": "shop/staff", "from": ["agents"]}}));
    write(&world, &agent("writer"), "shop/staff/a", 4);
    write(&world, &agent("writer"), "shop/staff/b", 4);
    let ask = |mandate: &str, only: Dependency, yes| UndoMandate {
        mandate: key(mandate),
        since: None,
        only: Some(only),
        why: String::new(),
        yes,
        saw: None,
    };
    let one = ask("mandates/all", at("shop/staff/a", 1), true);
    let done = block_on(world.team.undo(&ana(), &one)).unwrap();
    assert_eq!((done.done, done.back[0].now), (true, Some(Version(2))));
    assert_eq!(world.get("shop/staff/a").unwrap().fact.status, Status::Wrong);
    assert!(is_accepted(&world, "shop/staff/b"));
    // One that it did not accept, and one asked for by an agent.
    let other = ask("mandates/all", at("shop/market/salt", 1), true);
    assert!(block_on(world.team.undo(&ana(), &other)).unwrap_err().to_string().contains("did not accept"));
    assert!(block_on(world.team.undo(&agent("writer"), &one)).is_err());
}

fn what_comes_back_counts_as_it_did<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({"over_people": true}));
    write(&world, &agent("writer"), "shop/market/tea", 4);
    world.judge("shop/market/tea", 1, Act::Approve);
    world.later(DAY);
    let since = (world.clock)();
    write(&world, &agent("writer"), "shop/market/tea", 5);
    write(&world, &agent("writer"), "shop/market/tea", 6);
    let done = undo(&world, since, true);
    assert_eq!((done.back[0].from.version, done.back[0].again), (Version(3), Some(Version(1))));
    let decision = world.get("sys/reviews/shop/market/tea/decision").unwrap();
    assert_eq!(decision.fact.rests_on, [at("shop/market/tea", 4)], "the person who does it says yes to it");
    assert_eq!(block_on(world.team.waits_for_people()).unwrap().facts_total, 0);
}

/// Before this, an undo after any move took the older version for one that nobody had accepted, and wrote `wrong`.
fn what_moved_comes_back_as_it_was<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({"over_people": true}));
    for name in ["tea", "salt"] {
        write(&world, &agent("writer"), &format!("shop/market/{name}"), 4);
    }
    world.judge("shop/market/salt", 1, Act::Approve);
    world.later(DAY);
    let since = (world.clock)();
    for name in ["tea", "salt"] {
        write(&world, &agent("writer"), &format!("shop/market/{name}"), 5);
        world.move_page(&format!("shop/market/{name}"), &format!("shop/market/old/{name}"));
        world.move_page(&format!("shop/market/old/{name}"), &format!("shop/market/older/{name}"));
    }
    let done = undo(&world, since, true);
    assert!(done.back.iter().all(|one| one.again == Some(Version(1))), "{:?}", done.back);
    for name in ["shop/market/older/tea", "shop/market/older/salt"] {
        let newest = world.get(name).unwrap();
        assert_eq!((newest.version, &newest.fact.value), (Version(3), &json!(4)), "{name}");
    }
    assert!(is_accepted(&world, "shop/market/older/tea"));
    assert_eq!(block_on(world.team.waits_for_people()).unwrap().facts_total, 0);
}

/// Scenario: mandates: Something is taken back that moved there
fn what_moved_to_power_comes_back_without_a_ruling<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    write(&world, &agent("writer"), "shop/market/tea", 4);
    world.later(DAY);
    let since = (world.clock)();
    write(&world, &agent("writer"), "shop/market/tea", 5);
    world.move_page("shop/market/tea", "handbook/tea");
    let done = undo(&world, since, true);
    assert_eq!((done.back[0].from.version, done.back[0].again), (Version(2), Some(Version(1))));
    let newest = world.get("handbook/tea").unwrap();
    assert_eq!((newest.version, &newest.fact.value), (Version(3), &json!(4)));
    assert_eq!(ruling(&world, "handbook/tea"), None, "no mandate speaks for the new version");
    assert_eq!(block_on(world.team.waits_for_people()).unwrap().facts_total, 1);
}

/// Scenario: mandates: Stop everything
fn all_mandates_stop<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    give(&world, "salt", &json!({"covers": {"scope": "shop/salt", "from": ["agents"]}}));
    write(&world, &agent("writer"), "shop/market/a", 4);
    let all = PauseMandate { mandate: None, why: "I look at it first".into() };
    assert!(block_on(world.team.pause_mandates(&agent("writer"), &all)).is_err());
    std::thread::scope(|scope| {
        let writers: Vec<_> = (0..3)
            .map(|writer| {
                let world = &world;
                scope.spawn(move || {
                    for number in 0..10 {
                        let name = format!("shop/market/{writer}-{number}");
                        write(world, &agent(&format!("w{writer}")), &name, 4);
                    }
                })
            })
            .collect();
        let list = block_on(world.team.pause_mandates(&ana(), &all)).unwrap();
        assert!(list.mandates.iter().all(|one| one.paused.is_some()));
        writers.into_iter().for_each(|writer| writer.join().unwrap());
    });
    let tally = world.tally_of("tea");
    let paused_at = world.get(&tally).map(|_| ()).and_then(|()| {
        let all = versions(&world, &tally);
        all.into_iter()
            .find(|one| factkeep_contract::Tally::read(&one.fact).unwrap().paused.is_some())
            .map(|one| one.commit)
    });
    for writer in 0..3 {
        for number in 0..10 {
            let name = format!("shop/market/{writer}-{number}");
            let is_later = world.get(&name).unwrap().commit > paused_at.unwrap();
            assert!(!(is_later && is_accepted(&world, &name)), "{name} was accepted after the stop");
        }
    }
    write(&world, &agent("writer"), "shop/salt/a", 4);
    let stopped = ruling(&world, "shop/salt/a").unwrap().stopped.unwrap();
    assert_eq!((stopped.by, &*stopped.why), (StoppedBy::Pause, "`salt` is paused: I look at it first"));
    assert!(is_accepted(&world, "shop/market/a"), "what was accepted before stays");
}

fn a_person_goes_on<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({"corrections": {"allowed": 0, "of_last": 10}}));
    write(&world, &agent("writer"), "shop/market/a", 4);
    write(&world, &ana(), "shop/market/a", 5);
    let resume = ResumeMandate { mandate: key("mandates/tea") };
    assert!(block_on(world.team.resume_mandate(&agent("writer"), &resume)).is_err());
    let list = block_on(world.team.resume_mandate(&ana(), &resume)).unwrap();
    assert_eq!(list.mandates[0].paused, None);
    write(&world, &agent("writer"), "shop/market/b", 4);
    assert!(is_accepted(&world, "shop/market/b"), "the same correction does not stop it twice");
    let nothing = ResumeMandate { mandate: key("mandates/none") };
    let refused = block_on(world.team.resume_mandate(&ana(), &nothing)).unwrap_err().to_string();
    assert!(refused.contains("no person approved a mandate"), "{refused}");
}

fn the_list_counts<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({"check": [{"rule": "one-of", "values": [4]}]}));
    for (name, value) in [("a", 4), ("b", 4), ("c", 9)] {
        write(&world, &agent("writer"), &format!("shop/market/{name}"), value);
    }
    write(&world, &ana(), "shop/market/a", 5);
    write(&world, &agent("writer"), "mandates/tea", terms(&json!({"per_day": 5})));
    write(&world, &agent("writer"), "mandates/new", terms(&json!({})));
    let list = block_on(world.team.mandates(&agent("writer"))).unwrap().mandates;
    let [new, tea] = list.as_slice() else { panic!("{list:?}") };
    assert_eq!((new.approved, new.waits, new.accepted), (None, Some(Version(1)), 0));
    assert_eq!((tea.approved, tea.waits), (Some(Version(1)), Some(Version(2))));
    assert_eq!(tea.given_by.as_deref(), Some("people/ana"));
    assert_eq!((tea.today, tea.accepted, tea.stopped), (2, 2, 1));
    assert_eq!((tea.corrected, tea.of_last, tea.over), (1, 2, false));
    let ask = AcceptedAsk { mandate: key("mandates/tea"), since: None };
    let accepted = block_on(world.team.accepted(&agent("writer"), &ask)).unwrap();
    assert_eq!((accepted.total, &accepted.accepted[0].what), (1, &at("shop/market/b", 1)));
}

/// Scenario: mandates: A normal day
fn a_normal_day<S: Store>(world: World<S>) {
    let check = json!([{"rule": "one-of", "values": [4]}]);
    give(&world, "tea", &json!({"per_day": 200, "check": check, "sample": 100, "until": "2026-03-10"}));
    let fact = |name: String, value: i64| json!({"key": name, "set": {"value": value, "kind": "asserted"}});
    let facts = (0..200).map(|number| fact(format!("shop/market/{number}"), 4));
    let bad = (0..3).map(|number| fact(format!("shop/market/bad-{number}"), 9));
    let push = Push { facts: facts.chain(bad).collect(), ..nothing(None) };
    world.push(&agent("writer"), &push).unwrap();
    write(&world, &agent("writer"), "shop/market/one-more", 4);

    let day = today(&world);
    assert_eq!((day.stopped_total, day.yes_total, day.news_total), (3, 0, 0));
    for one in &day.stopped {
        assert_eq!(one.kind, Wants::Stopped);
        assert_eq!(one.why.as_deref(), Some("`9` is none of `4`"));
    }
    let [line] = day.mandates.as_slice() else { panic!("{:?}", day.mandates) };
    assert_eq!((line.mandate.as_str(), line.accepted, line.waits), ("mandates/tea", 200, 1));
    assert_eq!(line.until.as_deref(), Some("2026-03-10"), "its last day is near");
    assert_eq!((day.sample_total, day.sample.len(), line.sample, line.looked), (200, 50, 200, 0));
    // Who may not say yes is not asked for one.
    let reader = common::who("people/bo", factkeep_team::shapes::Role::Read, "one");
    let theirs = block_on(world.team.today(&reader, &SeenBy::default())).unwrap();
    assert_eq!((theirs.stopped_total, theirs.sample_total, theirs.mandates.len()), (0, 0, 1));
    // A mandate itself needs a yes.
    write(&world, &agent("writer"), "mandates/salt", terms(&json!({})));
    let day = today(&world);
    assert_eq!((day.yes_total, day.yes[0].kind), (1, Wants::Mandate));
}

/// Scenario: mandates: A look afterwards
fn one_of_the_sample_is_wrong<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({"sample": 5, "per_day": 1000}));
    let fact =
        |number| json!({"key": format!("shop/market/{number}"), "set": {"value": 4, "kind": "asserted"}});
    world.push(&agent("writer"), &Push { facts: (0..1000).map(fact).collect(), ..nothing(None) }).unwrap();
    let day = today(&world);
    // About 50 of 1000. A chance of less than one in a billion leaves this.
    assert!((8..=130).contains(&day.sample_total), "{} of 1000", day.sample_total);
    assert_eq!(day.yes_total + day.stopped_total, 0, "nothing waits for the look");
    let first = &day.sample[0].what;
    world.judge(first.key.as_str(), first.version.0, Act::Refuse);
    let list = block_on(world.team.mandates(&ana())).unwrap().mandates;
    assert_eq!(list[0].accepted, 1000);
    let counted = list[0].corrected;
    // Only the last 50 count, so one from before is no correction any more.
    let is_late = world.get(&world.tally_of("tea")).map(|tally| {
        let last = factkeep_contract::Tally::read(&tally.fact).unwrap().last;
        last.contains(first)
    });
    assert_eq!(counted, usize::from(is_late.unwrap()));
    let after = today(&world);
    assert_eq!((after.sample_total, after.mandates[0].looked), (day.sample_total - 1, 1));
}

/// Scenario: mandates: Someone tries before the yes
fn a_try_on_the_past<S: Store>(world: World<S>) {
    for number in 0..50 {
        // Four values are too high, and a person refuses four, of which one is not too high.
        let value = if number < 5 { 9 } else { 4 };
        let name = format!("shop/market/{number}");
        write(&world, &agent("writer"), &name, value);
        let is_refused = (1..5).contains(&number);
        let act = if is_refused && number != 1 || number == 20 { Act::Refuse } else { Act::Approve };
        world.judge(&name, 1, act);
    }
    let says = json!({
        "covers": {"scope": "shop/market", "from": ["agents"]},
        "until": "2026-06-30",
        "check": [{"rule": "one-of", "values": [4]}],
    });
    let says: Mandate = serde_json::from_value(says).unwrap();
    let before = world.last();
    let ask = |days| TryMandate { says: says.clone(), at: None, days };
    let tried = block_on(world.team.try_mandate(&agent("writer"), &ask(30))).unwrap();
    assert_eq!((tried.accepted, tried.changes, tried.decided), (45, 50, 50));
    assert_eq!((tried.mistakes_total, &tried.mistakes[0].what), (1, &at("shop/market/20", 1)));
    assert!(tried.mistakes[0].refused);
    assert_eq!((tried.stopped.len(), &*tried.stopped[0].why), (5, "`9` is none of `4`"));
    assert_eq!(world.last(), before, "it writes nothing");
    world.later(40 * DAY);
    let tried = block_on(world.team.try_mandate(&agent("writer"), &ask(30))).unwrap();
    assert_eq!(tried.changes, 0, "that is too long ago");
}

/// Takes back all since then, as whoever saw this answer.
fn undo_as_seen<S: Store>(world: &World<S>, since: Timestamp, seen: &Undone) -> Undone {
    let ask = UndoMandate {
        mandate: key("mandates/tea"),
        since: Some(since),
        only: None,
        why: String::new(),
        yes: true,
        saw: Some(seen.upto),
    };
    block_on(world.team.undo(&ana(), &ask)).unwrap()
}

fn names(all: &[Dependency]) -> Vec<&str> {
    all.iter().map(|one| one.key.as_str()).collect()
}

/// Scenario: trust-page: More was accepted in between
fn more_was_accepted_since_they_looked<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    let since = (world.clock)();
    for number in 0..12 {
        write(&world, &agent("writer"), &format!("shop/market/a{number}"), 9);
    }
    let seen = undo(&world, since, false);
    assert_eq!((seen.back.len(), seen.later.len()), (12, 0));
    for number in 0..3 {
        write(&world, &agent("writer"), &format!("shop/market/b{number}"), 9);
    }
    let done = undo_as_seen(&world, since, &seen);
    assert_eq!((done.done, done.back.len(), done.upto), (true, 12, seen.upto));
    assert_eq!(names(&done.later), ["shop/market/b0", "shop/market/b1", "shop/market/b2"]);
    assert!(is_accepted(&world, "shop/market/b0"), "it stays");
    assert_eq!(world.get("shop/market/a0").unwrap().fact.status, Status::Wrong);
}

/// Scenario: trust-page: Another day
fn since_another_day<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    let first = (world.clock)();
    for number in 0..10 {
        write(&world, &agent("writer"), &format!("shop/market/a{number}"), 9);
    }
    world.later(7 * DAY);
    let today = (world.clock)();
    for number in 0..2 {
        write(&world, &agent("writer"), &format!("shop/market/b{number}"), 9);
    }
    assert_eq!(undo(&world, first, false).back.len(), 12);
    let seen = undo(&world, today, false);
    assert_eq!(seen.back.len(), 2);
    assert_eq!(undo_as_seen(&world, today, &seen).back.len(), 2);
    assert!(is_accepted(&world, "shop/market/a0"), "what is older stays");
    assert_eq!(world.get("shop/market/b0").unwrap().fact.status, Status::Wrong);
}

/// Scenario: trust-page: Something changed in between
fn one_changed_since_they_looked<S: Store>(world: World<S>) {
    let changes: [fn(&World<S>, &str); 3] = [
        |world, name| {
            write(world, &ana(), name, 5);
        },
        |world, name| world.judge(name, 1, Act::Refuse),
        // Also the mandate itself: they saw another value going back.
        |world, name| {
            write(world, &agent("writer"), name, 8);
        },
    ];
    // Else it would pause after the corrections of the first round.
    give(&world, "tea", &json!({"corrections": {"allowed": 40, "of_last": 50}}));
    for (round, change) in changes.into_iter().enumerate() {
        world.later(1);
        let since = (world.clock)();
        let name = |number: usize| format!("shop/market/{round}-{number}");
        for number in 0..3 {
            write(&world, &agent("writer"), &name(number), 9);
        }
        let seen = undo(&world, since, false);
        assert_eq!(seen.back.len(), 3);
        change(&world, &name(1));
        let last = world.last();
        let again = undo_as_seen(&world, since, &seen);
        assert!(!again.done && again.upto > seen.upto, "{again:?}");
        assert_eq!((again.back.len() + again.kept.len(), world.last()), (3, last), "nothing is written");
        assert!(undo_as_seen(&world, since, &again).done, "what they see now can be taken back");
    }
}

/// Scenario: trust-page: What waits because of one mandate
/// Scenario: trust-page: Two mandates left the same change
fn what_one_mandate_left<S: Store>(world: World<S>) {
    let one_of = |values: Value| json!({"check": [{"rule": "one-of", "values": values}]});
    give(&world, "tea", &one_of(json!([4])));
    let mut closer = one_of(json!([5]));
    closer["covers"] = json!({"scope": "shop/market/near", "from": ["agents"]});
    give(&world, "near", &closer);
    write(&world, &agent("writer"), "shop/market/far", 9);
    write(&world, &agent("writer"), "shop/market/near/both", 9);
    // The closer one lets it through. Both have to, so it waits because of the other one alone.
    write(&world, &agent("writer"), "shop/market/near/one", 5);
    let left = |name: &str| {
        let ask = LeftAsk { mandate: key(&format!("mandates/{name}")) };
        let said = block_on(world.team.left(&ana(), &ask)).unwrap();
        assert_eq!(said.total, said.left.len());
        let one = |one: &LeftFact| (one.what.key.to_string(), one.stopped.why.clone());
        said.left.iter().map(one).collect::<std::collections::BTreeMap<_, _>>()
    };
    let (tea, near) = (left("tea"), left("near"));
    assert_eq!(
        tea.keys().collect::<Vec<_>>(),
        ["shop/market/far", "shop/market/near/both", "shop/market/near/one"]
    );
    assert_eq!(near.keys().collect::<Vec<_>>(), ["shop/market/near/both"]);
    let both = "shop/market/near/both";
    assert!(tea[both].contains("none of `4`") && near[both].contains("none of `5`"), "{tea:?} {near:?}");
    world.judge(both, 1, Act::Approve);
    assert!(left("near").is_empty() && left("tea").len() == 2, "a person decided");
}
