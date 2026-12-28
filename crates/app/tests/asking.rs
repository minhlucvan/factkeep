//! What the answers promise, over a store in memory.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{Restless, World, block_on, found, get, key, noon, scope, words};
use factkeep_app::{Decision, Error, Facts, Place, Reason, Search, View};
use factkeep_contract::{
    Act, Checked, Dependency, Fact, Kind, Review, Ruling, Says, Status, Stopped, StoppedBy, Version,
};
use serde_json::json;

fn observed(value: i64) -> serde_json::Value {
    json!({"value": value, "kind": "observed", "status": "supported", "evidence": [{"source": "ledger"}]})
}

/// Scenario: trash: A page is in the trash
#[test]
fn a_page_in_the_trash_is_in_no_list() {
    let world = World::new();
    let page = |trashed: bool| json!({"_artifact": {"title": "Tea", "body": {"markdown": "Green"}, "trashed": trashed}});
    let new = |value| json!({"value": value, "kind": "observed", "status": "proposed", "due": "2026-01-01T00:00:00Z"});
    world.on("03-01").add("notes/tea", new(page(false)));
    world.add("notes/plan", new(page(false)));
    world.add("notes/collection.views", new(page(false)));
    let facts = &world.facts;
    assert_eq!(
        found(facts, &scope("notes")),
        ["notes/plan", "notes/tea"],
        "the views of a collection are no page"
    );
    world.on("04-01").set("notes/tea", 1, json!({"value": page(true)}));

    assert_eq!(found(facts, &Search::default()), ["notes/plan"]);
    assert!(found(facts, &words("tea green notes/tea")).is_empty());
    for all in [facts.review(None), facts.review(Some(&key("notes")))] {
        let keys: Vec<_> = block_on(all).unwrap().into_iter().map(|one| one.key.to_string()).collect();
        assert_eq!(keys, ["notes/plan"]);
    }
    assert_eq!(block_on(facts.due(None, 0)).unwrap().len(), 1);
    let read = block_on(facts.read_places(&[Place::Folder(key("notes"))])).unwrap();
    let keys: Vec<_> = read.facts.iter().map(|seen| seen.record.key.as_str()).collect();
    assert_eq!(keys, ["notes/plan"]);

    // Who names it still reads it with every version, and a past view shows it as it was.
    assert_eq!(get(facts, "notes/tea").unwrap().record.fact.value, page(true));
    assert_eq!(block_on(facts.history(&key("notes/tea"))).unwrap().len(), 2);
    assert_eq!(found(&world.as_of("03-15"), &scope("notes")), ["notes/plan", "notes/tea"]);
    world.set("notes/tea", 2, json!({"value": page(false)}));
    assert_eq!(found(facts, &scope("notes")), ["notes/plan", "notes/tea"]);
    // A mark on something that is no page hides nothing.
    world.add("odd", new(json!({"_artifact": {"title": "x", "trashed": true}})));
    assert!(found(facts, &words("odd")).len() == 1);
}

/// Scenario: asking: A question is asked as of a date
#[test]
fn every_answer_keeps_to_the_date() {
    let world = World::new();
    world.on("03-01").add("spend", observed(1));
    world.on("05-01").set("spend", 1, json!({"value": 2}));
    world.add(
        "pace",
        json!({"value": 9, "kind": "derived", "rests_on": [{"key": "spend"}], "due": "2026-04-01T00:00:00Z"}),
    );
    let april = world.as_of("04-01");

    assert_eq!(get(&april, "spend").unwrap().record.fact.value, 1);
    assert_eq!(get(&april, "pace"), None);
    assert_eq!(found(&april, &Search::default()), ["spend"]);
    let explained = block_on(april.explain(&key("spend"))).unwrap();
    assert_eq!(explained.fact.record.version, Version(1));
    assert!(explained.used_by.is_empty());
    assert_eq!(block_on(april.history(&key("spend"))).unwrap().len(), 1);
    assert!(block_on(april.review(None)).unwrap().is_empty());
    for hidden in
        [block_on(april.explain(&key("pace"))).map(|_| ()), block_on(april.history(&key("pace"))).map(|_| ())]
    {
        assert_eq!(hidden, Err(Error::NotFound(key("pace"))));
    }
}

/// Scenario: asking: A question is asked of what was public
#[test]
fn public_facts_wait_for_sources_outside_the_scope() {
    let world = World::new();
    let mut spend = observed(1);
    spend["public_at"] = json!("2026-05-01T00:00:00Z");
    world.on("03-01").add("outside/spend", spend);
    world.add("team/pace", json!({"value": 9, "kind": "derived", "rests_on": [{"key": "outside/spend"}]}));

    assert!(found(&world.public_by("04-01"), &scope("team")).is_empty());
    assert_eq!(get(&world.public_by("04-01"), "team/pace"), None);
    assert_eq!(found(&world.public_by("06-01"), &scope("team")), ["team/pace"]);
}

/// Scenario: asking: Someone tries to leave a past view
#[test]
fn a_past_view_cannot_become_another() {
    let world = World::new();
    for past in [world.as_of("04-01"), world.public_by("04-01")] {
        for view in [View::Latest, View::AsOf(noon("12-01")), View::PublicBy(noon("12-01"))] {
            assert_eq!(past.at(view).err(), Some(Error::FixedView));
        }
    }
}

/// Scenario: asking: Facts change while they are read
#[test]
fn an_answer_never_mixes_two_moments() {
    for limit in 1..6 {
        let facts = block_on(Restless::facts(limit).find(&Search::default(), 10)).unwrap().facts;
        let values: Vec<_> = facts.iter().map(|seen| seen.record.fact.value.clone()).collect();
        assert_eq!(values.len(), 2, "after {limit} changes `b` exists");
        assert_eq!(values[0], values[1]);
    }
}

/// Scenario: asking: The store never stays still
#[test]
fn a_question_gives_up_rather_than_mix() {
    assert_eq!(block_on(Restless::facts(u64::MAX).find(&Search::default(), 10)), Err(Error::Busy));
    assert_eq!(block_on(Restless::facts(u64::MAX).explain(&key("a"))), Err(Error::Busy));
}

/// Scenario: asking: A stale fact is read
#[test]
fn a_fact_comes_with_its_reasons() {
    let world = World::new();
    world.add("outside/spend", observed(1));
    let pace =
        json!({"value": 9, "kind": "derived", "status": "supported", "rests_on": [{"key": "outside/spend"}]});
    world.add("team/pace", pace);
    assert!(world.seen("team/pace").reasons.is_empty());
    world.set("outside/spend", 1, json!({"value": 2}));

    let moved = [Reason::Stale { sources: vec![key("outside/spend")] }];
    assert_eq!(world.seen("team/pace").reasons, moved);
    let search = block_on(world.facts.find(&scope("team"), 10)).unwrap();
    assert_eq!(search.facts.len(), 1);
    assert_eq!(search.facts[0].reasons, moved);
    let review = block_on(world.facts.review(Some(&key("team")))).unwrap();
    assert_eq!((review.len(), review[0].reasons.as_slice()), (1, moved.as_slice()));
}

#[test]
fn a_past_view_judges_dates_on_its_own_date() {
    let world = World::new();
    let mut fact = observed(1);
    fact["due"] = json!("2026-06-01T00:00:00Z");
    world.on("03-01").add("spend", fact);
    world.on("12-01");
    assert!(get(&world.as_of("05-01"), "spend").unwrap().reasons.is_empty());
    assert_eq!(world.seen("spend").reasons.len(), 1);
}

/// Scenario: asking: Words are typed without accents
#[test]
fn case_and_accents_do_not_matter() {
    let world = World::new();
    world.add("office", json!({"value": 1, "kind": "asserted", "text": "In Đà Nẵng"}));
    world.add("lunch", json!({"value": {"place": "Café\nLune"}, "kind": "asserted"}));
    world.add("split", json!({"value": "Cafe\u{301} Sol", "kind": "asserted"}));
    assert_eq!(found(&world.facts, &words("da nang")), ["office"]);
    assert_eq!(found(&world.facts, &words("CAFÉ")), ["lunch", "split"]);
    assert_eq!(found(&world.facts, &words("đà")), ["office"]);
}

/// Scenario: asking: One word is missing
#[test]
fn every_word_must_be_there() {
    let world = World::new();
    let evidence = json!([{"source": "report.pdf", "quote": "we sold twelve"}]);
    world.add("team/sales", json!({"value": 12, "kind": "extracted", "text": "boats", "evidence": evidence}));
    for all in ["sales boats", "twelve 12", "report.pdf", ""] {
        assert_eq!(found(&world.facts, &words(all)), ["team/sales"], "{all:?}");
    }
    assert!(found(&world.facts, &words("sales cars")).is_empty());
}

/// Scenario: asking: A search is narrowed
#[test]
fn filters_must_all_fit() {
    let world = World::new();
    world.add("a/spend", observed(1));
    let pace =
        json!({"value": 2, "kind": "derived", "status": "supported", "rests_on": [{"key": "a/spend"}]});
    world.add("a/pace", pace);
    world.add("ab/note", json!({"value": 3, "kind": "asserted"}));
    world.set("a/spend", 1, json!({"value": 5}));

    let status = |status| Search { status: Some(status), ..Search::default() };
    assert_eq!(found(&world.facts, &scope("a")), ["a/pace", "a/spend"]);
    assert_eq!(found(&world.facts, &status(Status::Proposed)), ["ab/note"]);
    assert_eq!(found(&world.facts, &status(Status::Stale)), ["a/pace"]);
    let kind = Search { kind: Some(Kind::Derived), ..Search::default() };
    assert_eq!(found(&world.facts, &kind), ["a/pace"]);
    assert!(found(&world.facts, &Search { scope: Some(key("ab")), ..kind }).is_empty());
}

/// Scenario: asking: There are more facts than asked for
#[test]
fn a_long_answer_is_read_in_parts() {
    let world = World::new();
    let names: Vec<_> = (0..1_234).map(|n| format!("item/{n:04}")).collect();
    let batch: Vec<_> =
        names.iter().map(|name| json!({"key": name, "set": {"value": 1, "kind": "asserted"}})).collect();
    let batch = factkeep_app::Change::batch(&json!(batch).to_string(), 0).unwrap();
    block_on(world.facts.apply(&batch, false)).unwrap();

    let mut search = words("item");
    let mut read = Vec::new();
    loop {
        let part = block_on(world.facts.find(&search, 500)).unwrap();
        assert_eq!(part.total, names.len() - read.len());
        read.extend(part.facts.into_iter().map(|seen| seen.record.key.to_string()));
        match part.next {
            Some(next) => search.after = Some(next),
            None => break,
        }
    }
    assert_eq!(read, names);
    assert!(matches!(block_on(world.facts.find(&search, 0)), Err(Error::Invalid(_))));
}

/// Scenario: asking: A fact is explained
#[test]
fn an_explanation_names_the_versions_used() {
    let world = World::new();
    world.add("spend", observed(100));
    world.add("pace", json!({"value": 50, "kind": "derived", "rests_on": [{"key": "spend"}]}));
    world.add("alert", json!({"value": true, "kind": "derived", "rests_on": [{"key": "pace"}]}));
    world.set("spend", 1, json!({"value": 120}));

    let explained = block_on(world.facts.explain(&key("pace"))).unwrap();
    assert_eq!(explained.rests_on.len(), 1);
    let spend = &explained.rests_on[0];
    assert_eq!((spend.depth, spend.used, spend.current), (1, Version(1), Some(Version(2))));
    let used = spend.fact.as_ref().unwrap();
    assert_eq!((&used.value, used.evidence[0].source.as_str()), (&json!(100), "ledger"));
    assert_eq!(explained.used_by.len(), 1);
    assert_eq!((&explained.used_by[0].key, explained.used_by[0].used), (&key("alert"), Version(1)));

    let deeper = block_on(world.facts.explain(&key("alert"))).unwrap().rests_on;
    let lines: Vec<_> = deeper.iter().map(|source| (source.depth, source.key.as_str())).collect();
    assert_eq!(lines, [(1, "pace"), (2, "spend")]);
    assert_eq!(deeper[0].reasons[0], Reason::Stale { sources: vec![key("spend")] });
}

/// Scenario: asking: An explanation meets a loop
#[test]
fn an_explanation_of_a_loop_ends() {
    let world = World::new();
    let on = |name: &str| json!({"value": 1, "kind": "derived", "rests_on": [{"key": name, "version": 1}]});
    let batch = json!([{"key": "a", "set": on("b")}, {"key": "b", "set": on("a")}]).to_string();
    block_on(world.facts.apply(&factkeep_app::Change::batch(&batch, 0).unwrap(), false)).unwrap();

    let sources = block_on(world.facts.explain(&key("a"))).unwrap().rests_on;
    let lines: Vec<_> = sources.iter().map(|s| (s.depth, s.key.as_str(), s.repeated)).collect();
    assert_eq!(lines, [(1, "b", false), (2, "a", true)]);
}

/// Scenario: asking: Some versions were public
#[test]
fn a_public_history_leaves_out_later_versions() {
    let world = World::new();
    let public = |value: i64, day: &str| json!({"value": value, "kind": "extracted", "public_at": noon(day)});
    world.on("12-01").add("spend", public(1, "01-05"));
    world.set("spend", 1, public(2, "03-05"));
    world.set("spend", 2, public(3, "05-05"));
    let shown = block_on(world.public_by("04-01").history(&key("spend"))).unwrap();
    assert_eq!(shown.iter().map(|record| record.version.0).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(block_on(world.facts.history(&key("spend"))).unwrap().len(), 3);
    let shown = get(&world.public_by("04-01"), "spend").unwrap().record;
    assert_eq!((shown.version, shown.fact.value), (Version(2), json!(2)));
}

/// Scenario: asking: A fact is due soon
#[test]
fn due_facts_are_listed_ahead_of_time() {
    let world = World::new();
    let mut fact = observed(1);
    fact["due"] = json!(noon("03-11"));
    world.on("03-01").add("spend", fact);
    world.add("open", json!({"value": 1, "kind": "asserted"}));
    assert!(block_on(world.facts.due(None, 0)).unwrap().is_empty());
    let soon = block_on(world.facts.due(None, 14)).unwrap();
    assert_eq!(soon.len(), 1);
    assert_eq!(soon[0].reasons, [Reason::Due { date: noon("03-11") }]);
    assert!(block_on(world.facts.due(None, u32::MAX)).is_err(), "a date past the year 9999 is refused");
}

#[test]
fn the_json_of_an_answer_is_flat_and_plain() {
    let world = World::new();
    world.add("spend", observed(1));
    world.set("spend", 1, json!({"status": "stale"}));
    let json = serde_json::to_value(world.seen("spend")).unwrap();
    assert_eq!(json["key"], "spend");
    assert_eq!(json["version"], 2);
    assert_eq!(json["fact"]["value"], 1);
    assert_eq!(json["reasons"], json!([{"reason": "stale", "sources": []}]));
}

/// A server may answer on any of its threads.
#[test]
fn questions_and_changes_can_move_between_threads() {
    fn movable<T: Send>(_: T) {}
    let world = World::new();
    let (name, search) = (key("a"), Search::default());
    movable(world.facts.find(&search, 1));
    movable(world.facts.explain(&name));
    movable(world.facts.apply(&[], false));
    movable(world.facts.rename(&name, &name, false, false));
}

/// Scenario: asking: The store also holds tasks
#[test]
fn what_factkeep_keeps_for_itself_stays_out_of_the_way() {
    let world = World::new();
    let due = json!({"value": 1, "kind": "asserted", "due": "2026-01-02T00:00:00Z"});
    let mut task = factkeep_contract::Fact::new(
        1,
        factkeep_contract::Kind::Asserted,
        factkeep_contract::Status::Supported,
    );
    task.due = Some("2026-01-02T00:00:00Z".parse().unwrap());
    world.put("sys/tasks/a", task);
    let mut above = due;
    above["rests_on"] = json!([{"key": "sys/tasks/a"}]);
    world.add("spend", above);
    world.on("02-01");
    let names = |findings: Vec<factkeep_app::Finding>| -> Vec<String> {
        findings.into_iter().map(|finding| finding.key.to_string()).collect()
    };
    let facts = &world.facts;
    let asked = |place: Option<&str>| {
        let place = place.map(key);
        let search = Search { scope: place.clone(), ..Search::default() };
        let places: Vec<_> = place.clone().map(factkeep_app::Place::Folder).into_iter().collect();
        let read = block_on(facts.read_places(&places)).unwrap().facts;
        [
            found(facts, &search),
            names(block_on(facts.review(place.as_ref())).unwrap()),
            names(block_on(facts.due(place.as_ref(), 0)).unwrap()),
            read.into_iter().map(|seen| seen.record.key.to_string()).collect(),
        ]
    };
    for answer in asked(None) {
        assert_eq!(answer, ["spend"]);
    }
    for scope in ["sys", "sys/tasks"] {
        for answer in asked(Some(scope)) {
            assert_eq!(answer, ["sys/tasks/a"]);
        }
    }
    assert!(get(facts, "sys/tasks/a").is_some(), "a key that is named is always given");
}

/// Scenario: review: A proposal was approved
#[test]
fn every_answer_knows_an_approval_from_its_date_on() {
    let world = World::new();
    world.on("03-01").add("team/may", json!({"value": 1, "kind": "asserted", "status": "proposed"}));
    let mut approval = Fact::new(
        Review { act: Act::Approve, at: None, by: "people/ana".into(), seal: None }.to_value(),
        Kind::Asserted,
        Status::Supported,
    );
    approval.rests_on = vec![Dependency::new(key("team/may"), Version(1))];
    let decision = Review::decision_key(&key("team/may"));
    world.on("05-01").put(decision.as_str(), approval);

    let waits = |facts: &Facts<_>| {
        let one = get(facts, "team/may").unwrap().reasons;
        let scoped = block_on(facts.review(Some(&key("team")))).unwrap();
        let all = block_on(facts.review(None)).unwrap();
        assert_eq!(scoped, all);
        assert_eq!(!one.is_empty(), all.iter().any(|finding| finding.key == key("team/may")));
        one == [Reason::Proposed]
    };
    assert!(!waits(&world.facts));
    assert!(waits(&world.as_of("04-01")), "it was approved later");
    assert!(!waits(&world.as_of("06-01")));
    assert!(waits(&world.public_by("04-01")), "it was approved later");
    assert!(!waits(&world.public_by("06-01")));
    // The decision is only looked at. It is no part of the answer.
    assert_eq!(found(&world.facts, &Search::default()), ["team/may"]);
    assert_eq!(found(&world.facts, &scope("team")), ["team/may"]);

    world.set("team/may", 1, json!({"value": 2}));
    assert!(waits(&world.facts), "nobody has approved version 2");
}

/// What the mandate `tea` said about version 1 of `team/may`.
fn ruling(accepted: bool) -> Fact {
    let link = |name: &str| Dependency::new(key(name), Version(1));
    let said = Checked {
        check: "moves-at-most".into(),
        says: if accepted { Says::Yes } else { Says::No },
        why: "it moves from 4 to 9".into(),
        with: None,
    };
    let why = said.why.clone();
    Ruling {
        mandate: link("mandates/tea"),
        given_by: "people/ana".into(),
        accepted,
        stopped: (!accepted).then_some(Stopped { by: StoppedBy::Check, why }),
        checks: vec![said],
        sample: false,
        again: None,
        around: Vec::new(),
        also: Vec::new(),
    }
    .fact(link("team/may"))
}

/// Scenario: mandates: An earlier view
#[test]
fn an_acceptance_is_seen_from_its_date_on() {
    let world = World::new();
    let place = Ruling::key(&key("team/may"));
    world.on("04-01").add("team/may", json!({"value": 1, "kind": "asserted", "status": "proposed"}));
    let terms = json!({"_artifact": {"title": "Tea", "body": {"folder": {"mandate.toml": {"sha256": "0".repeat(64), "size": 9}}}}});
    world.add("mandates/tea", json!({"value": terms, "kind": "asserted", "status": "proposed"}));
    world.on("05-01").put(place.as_str(), ruling(true));
    for facts in [world.as_of("04-15"), world.public_by("04-15")] {
        let one = get(&facts, "team/may").unwrap();
        assert_eq!((one.accepted, &*one.reasons), (None, &[Reason::Proposed][..]));
    }
    for facts in [world.as_of("05-15"), world.public_by("05-15"), world.facts.at(View::Latest).unwrap()] {
        let one = get(&facts, "team/may").unwrap();
        let under = one.accepted.clone().unwrap();
        assert_eq!((under.mandate.as_str(), &*under.given_by), ("mandates/tea", "people/ana"));
        assert_eq!(
            (&one.decision, &one.held, &*one.reasons),
            (&None, &None, &[][..]),
            "no person approved it"
        );
        assert_eq!(one.record.fact.status, Status::Proposed);
        // The mandate is a page, and stands in the same list.
        let search = Search { scope: Some(key("team")), ..Search::default() };
        assert_eq!(block_on(facts.find(&search, 10)).unwrap().facts, [one]);
        assert!(block_on(facts.review(Some(&key("team")))).unwrap().is_empty());
    }
    world.set("team/may", 1, json!({"value": 2}));
    assert_eq!(world.seen("team/may").accepted, None, "version 2 is another one");
}

/// Scenario: mandates: An accepted page moves to where agents work by it
#[test]
fn an_acceptance_ends_on_the_day_of_the_move() {
    let world = World::new();
    world.on("04-01").add("team/may", json!({"value": 1, "kind": "asserted", "status": "proposed"}));
    let terms = json!({"_artifact": {"title": "Tea", "body": {"folder": {"mandate.toml": {"sha256": "0".repeat(64), "size": 9}}}}});
    world.add("mandates/tea", json!({"value": terms, "kind": "asserted", "status": "proposed"}));
    world.put(Ruling::key(&key("team/may")).as_str(), ruling(true));
    let moved = world.on("05-01").go("team/may", "handbook/may");
    assert_eq!(moved.needs_yes, [key("handbook/may")]);
    for facts in [world.as_of("04-15"), world.public_by("04-15")] {
        let one = get(&facts, "team/may").unwrap();
        assert!(one.accepted.is_some() && one.reasons.is_empty(), "{:?}", one.reasons);
        assert!(block_on(facts.review(None)).unwrap().iter().all(|found| found.key != key("team/may")));
    }
    for facts in [world.as_of("05-15"), world.public_by("05-15"), world.facts.at(View::Latest).unwrap()] {
        let one = get(&facts, "handbook/may").unwrap();
        assert_eq!((one.accepted, one.held, &*one.reasons), (None, None, &[Reason::Proposed][..]));
    }
    assert!(world.on("06-01").go("handbook/may", "team/may").needs_yes.is_empty());
    assert!(world.seen("team/may").accepted.is_some(), "it came out again");
    let then = get(&world.as_of("05-15"), "handbook/may").unwrap();
    assert_eq!(then.accepted, None, "what came later does not change that day");
}

#[test]
fn what_a_mandate_held_says_why() {
    let world = World::new();
    world.add("team/may", json!({"value": 1, "kind": "asserted", "status": "proposed"}));
    world.put(Ruling::key(&key("team/may")).as_str(), ruling(false));
    let one = world.seen("team/may");
    assert_eq!((one.accepted, &*one.reasons), (None, &[Reason::Proposed][..]));
    assert_eq!(one.held.unwrap().why.as_deref(), Some("it moves from 4 to 9"));
}

/// Scenario: review: Someone reads what was approved
/// Scenario: review: Someone reads what was refused
#[test]
fn a_decision_is_shown_with_its_version_from_its_date_on() {
    let world = World::new();
    let review = |act, version, text: &str, status| {
        let mut fact = Fact::new(
            Review { act, at: None, by: "people/ana".into(), seal: None }.to_value(),
            Kind::Asserted,
            status,
        );
        fact.rests_on = vec![Dependency::new(key("team/may"), Version(version))];
        fact.text = text.into();
        fact
    };
    let may = key("team/may");
    let (decision, comment) = (Review::decision_key(&may), Review::comment_key(&may, 2));
    world.on("02-01").add("team/may", json!({"value": 1, "kind": "asserted", "status": "proposed"}));
    let first = review(Act::Comment, 1, "Nice.", Status::Proposed);
    world.on("02-02").put(Review::comment_key(&may, 1).as_str(), first);
    let refusal = review(Act::Refuse, 1, "Refused.", Status::Disputed);
    let why = review(Act::Comment, 1, "Without tax.", Status::Proposed);
    world
        .on("03-01")
        .put_by("people/ana", vec![(decision.as_str(), None, refusal), (comment.as_str(), None, why)]);
    let approval = review(Act::Approve, 1, "", Status::Supported);
    world.on("05-01").put_by("people/ana", vec![(decision.as_str(), Some(1), approval)]);

    let ana = || Some("people/ana".to_owned());
    let refused = Decision { act: Act::Refuse, by: ana(), why: Some("Without tax.".into()) };
    let approved = Decision { act: Act::Approve, by: ana(), why: None };
    let refusal = [Reason::Refused { by: ana(), why: Some("Without tax.".into()) }];
    for (facts, decision, reasons) in [
        (world.as_of("02-15"), None, &[Reason::Proposed][..]),
        (world.public_by("02-15"), None, &[Reason::Proposed]),
        (world.as_of("04-01"), Some(&refused), &refusal),
        (world.public_by("04-01"), Some(&refused), &refusal),
        (world.as_of("06-01"), Some(&approved), &[]),
        (world.public_by("06-01"), Some(&approved), &[]),
    ] {
        let one = get(&facts, "team/may").unwrap();
        let listed = block_on(facts.find(&Search::default(), 10)).unwrap().facts.remove(0);
        let explained = block_on(facts.explain(&may)).unwrap().fact;
        assert_eq!((one.decision.as_ref(), &*one.reasons), (decision, reasons));
        assert_eq!((&listed, &explained), (&one, &one));
        let found = block_on(facts.review(Some(&key("team")))).unwrap();
        assert_eq!(found.first().map_or(&[][..], |finding| &finding.reasons), reasons);
    }
    // Refused, and refused again with better words. The decision itself is the same, so the store keeps one.
    let twice = World::new();
    twice.add("team/may", json!({"value": 1, "kind": "asserted", "status": "proposed"}));
    let refuse = |decided, number, person: &str, text: &str| {
        let comment = Review::comment_key(&may, number);
        let refusal = review(Act::Refuse, 1, "Refused.", Status::Disputed);
        let why = review(Act::Comment, 1, text, Status::Proposed);
        twice.put_by(person, vec![(decision.as_str(), decided, refusal), (comment.as_str(), None, why)]);
    };
    refuse(None, 1, "people/ana", "First.");
    refuse(Some(1), 2, "people/ana", "Second.");
    let other = review(Act::Comment, 1, "I like it.", Status::Proposed);
    twice.put_by("people/bo", vec![(Review::comment_key(&may, 3).as_str(), None, other)]);
    let settled = review(Act::Comment, 1, "Settled.", Status::Superseded);
    twice.put_by("people/ana", vec![(Review::comment_key(&may, 4).as_str(), None, settled)]);
    let why = twice.seen("team/may").decision.and_then(|decision| decision.why);
    assert_eq!(why.as_deref(), Some("Second."));

    // The status is what its writer says. A decision is seen beside any.
    let supported = world.on("05-02").set("team/may", 1, json!({"status": "supported"})).facts[0].version;
    assert_eq!((world.seen("team/may").decision, supported), (None, Version(2)));
    let refusal = review(Act::Refuse, 2, "Refused.", Status::Disputed);
    world.put_by("people/ana", vec![(decision.as_str(), Some(2), refusal)]);
    assert_eq!(world.seen("team/may").reasons, [Reason::Refused { by: ana(), why: None }]);
    let approval = review(Act::Approve, 2, "", Status::Supported);
    world.put_by("people/ana", vec![(decision.as_str(), Some(3), approval)]);
    assert_eq!(world.seen("team/may").decision.as_ref(), Some(&approved));

    // Nobody needs to look at what is already marked as wrong.
    world.set("team/may", 2, json!({"status": "wrong"}));
    world.put_by(
        "people/ana",
        vec![(decision.as_str(), Some(4), review(Act::Refuse, 3, "Refused.", Status::Disputed))],
    );
    assert!(world.seen("team/may").decision.is_some() && world.seen("team/may").reasons.is_empty());

    world.set("team/may", 3, json!({"value": 2, "status": "proposed"}));
    let newest = world.seen("team/may");
    assert_eq!((newest.decision, &*newest.reasons), (None, &[Reason::Proposed][..]));
}

/// Scenario: review: Someone reads what was approved
/// Scenario: review: Someone reads what was refused
#[test]
fn a_later_decision_about_an_older_version_hides_nothing() {
    let may = key("team/may");
    let (decision_key, comment) = (Review::decision_key(&may), Review::comment_key(&may, 1));
    let said = |act, version, text: &str, status| {
        let value = Review { act, at: None, by: "people/ana".into(), seal: None }.to_value();
        let mut fact = Fact::new(value, Kind::Asserted, status);
        fact.rests_on = vec![Dependency::new(may.clone(), Version(version))];
        fact.text = text.into();
        fact
    };
    let refusal = |version| said(Act::Refuse, version, "Refused.", Status::Disputed);
    let approval = |version| said(Act::Approve, version, "", Status::Supported);
    let ana = || Some("people/ana".to_owned());
    let why = || Some("Without tax.".to_owned());

    for (newest, older, act, words, reasons) in [
        (refusal(2), approval(1), Act::Refuse, why(), vec![Reason::Refused { by: ana(), why: why() }]),
        (approval(2), refusal(1), Act::Approve, None, vec![]),
    ] {
        let world = World::new();
        world.on("02-01").add("team/may", json!({"value": 1, "kind": "asserted", "status": "proposed"}));
        world.on("02-02").put_by("people/ana", vec![(decision_key.as_str(), None, refusal(1))]);
        world.on("03-01").set("team/may", 1, json!({"value": 2}));
        let mut both = vec![(decision_key.as_str(), Some(1), newest)];
        if act == Act::Refuse {
            both.push((comment.as_str(), None, said(Act::Comment, 2, "Without tax.", Status::Proposed)));
        }
        world.on("04-01").put_by("people/ana", both);
        world.on("05-01").put_by("people/bo", vec![(decision_key.as_str(), Some(2), older)]);

        let decided = Some(Decision { act, by: ana(), why: words });
        let waits = vec![Reason::Proposed];
        for (facts, decision, reasons) in [
            (world.facts.at(View::Latest).unwrap(), &decided, &reasons),
            (world.as_of("06-01"), &decided, &reasons),
            (world.public_by("06-01"), &decided, &reasons),
            (world.as_of("04-15"), &decided, &reasons),
            (world.public_by("04-15"), &decided, &reasons),
            (world.as_of("03-15"), &None, &waits),
            (world.public_by("03-15"), &None, &waits),
        ] {
            let one = get(&facts, "team/may").unwrap();
            assert_eq!((&one.decision, &one.reasons), (decision, reasons));
            let listed = block_on(facts.find(&Search::default(), 10)).unwrap().facts.remove(0);
            let explained = block_on(facts.explain(&may)).unwrap().fact;
            // Asked for together with its decision, that decision is still the newest record.
            let pair = block_on(facts.get(&[may.clone(), decision_key.clone()])).unwrap();
            let [Some(beside), Some(record)] = pair.as_slice() else { panic!("both are there") };
            assert_eq!((&listed, &explained), (&one, &one));
            let act = |decision: &Option<Decision>| decision.as_ref().map(|decision| decision.act);
            assert_eq!(act(&beside.decision), act(decision));
            let history = block_on(facts.history(&decision_key)).unwrap();
            assert_eq!(history.last(), Some(&record.record));
            let found = block_on(facts.review(Some(&key("team")))).unwrap();
            assert_eq!(found.first().map_or(&[][..], |finding| &finding.reasons), reasons);
        }
        // The decision on version 1 is no decision on version 3.
        world.set("team/may", 2, json!({"value": 3}));
        assert_eq!((world.seen("team/may").decision, world.seen("team/may").reasons), (None, waits));
    }
}
