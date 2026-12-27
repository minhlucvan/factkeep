//! What the changes promise, over a store in memory.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{Restless, World, block_on, get, given, key, noon, stale};
use factkeep_app::{Change, Error, Written};
use factkeep_contract::{Dependency, MAX_NESTING, Status, StoreError, Version};
use serde_json::{Value, json};

fn stated(value: i64) -> Value {
    json!({"value": value, "kind": "asserted", "status": "supported"})
}

fn built_on(names: &[&str]) -> Value {
    let sources: Vec<_> = names.iter().map(|name| json!({"key": name})).collect();
    json!({"value": 1, "kind": "derived", "status": "supported", "rests_on": sources})
}

fn sources(world: &World, name: &str) -> Vec<(String, u64)> {
    let links = world.seen(name).record.fact.rests_on;
    links.into_iter().map(|Dependency { key, version, .. }| (key.to_string(), version.0)).collect()
}

fn apply(world: &World, batch: &Value) -> Result<Written, Error> {
    block_on(world.facts.apply(&Change::batch(&batch.to_string(), 0)?, false))
}

/// Scenario: changing-facts: An agent adds a fact
#[test]
fn a_new_fact_is_proposed_and_says_its_kind() {
    let world = World::new();
    let written = world.add("spend", json!({"value": null, "kind": "observed"}));
    assert_eq!((written.facts[0].version, written.facts[0].changed), (Version(1), true));
    assert_eq!(world.seen("spend").record.fact.status, Status::Proposed);
    assert_eq!(world.seen("spend").record.fact.value, Value::Null);
    for (fields, missing) in [(json!({"value": 1}), "kind"), (json!({"kind": "derived"}), "value")] {
        let refused = block_on(world.facts.add(key("other"), given(fields), false)).unwrap_err();
        assert!(refused.to_string().contains(missing), "{refused}");
    }
    assert_eq!(world.everything().len(), 1);
}

/// Scenario: changing-facts: The key already has a fact
#[test]
fn adding_twice_is_refused() {
    let world = World::new();
    world.add("spend", stated(1));
    let refused = block_on(world.facts.add(key("spend"), given(stated(2)), false)).unwrap_err();
    let report = refused.report();
    assert_eq!((report.code, report.current.unwrap().fact.value), ("exists", json!(1)));
    assert_eq!(world.seen("spend").record.version, Version(1));
}

/// Scenario: changing-facts: One field is set
#[test]
fn other_fields_stay() {
    let world = World::new();
    let whole = json!({
        "value": 1, "kind": "extracted", "status": "supported", "text": "words", "due": noon("05-01"),
        "evidence": [{"source": "report.pdf"}],
        "valid": {"from": noon("01-01"), "until": noon("02-01")}, "public_at": noon("03-01"),
    });
    world.add("spend", whole);
    let mut expected = world.seen("spend").record.fact;

    world.set("spend", 1, json!({"value": 2}));
    expected.value = json!(2);
    // The one date that belongs to the value and not to the fact.
    expected.public_at = None;
    assert_eq!(world.seen("spend").record.fact, expected);

    world.set("spend", 2, json!({"due": null, "valid": {"until": noon("03-01")}}));
    expected.due = None;
    expected.valid.as_mut().unwrap().until = Some(noon("03-01"));
    assert_eq!(world.seen("spend").record.fact, expected);

    world.set("spend", 3, json!({"valid": null, "text": "", "evidence": []}));
    let bare = world.seen("spend").record.fact;
    assert_eq!((bare.valid, bare.text.as_str(), bare.evidence.len()), (None, "", 0));

    let again = world.set("spend", 4, json!({"value": 2}));
    assert_eq!((again.facts[0].version, again.facts[0].changed), (Version(4), false));
    let backwards = given(json!({"valid": {"from": noon("03-01"), "until": noon("02-01")}}));
    assert!(block_on(world.facts.set(key("spend"), Version(4), backwards, false)).is_err());
}

/// Scenario: changing-facts: The value changes and the quote does not
/// Scenario: changing-facts: The value and its evidence change together
#[test]
fn a_quote_does_not_outlive_its_value() {
    let evidence = |quote: &str| json!([{"source": "https://example.com", "quote": quote}]);
    let world = World::new();
    world.add("price", json!({"value": 20, "kind": "extracted", "evidence": evidence("$20 a month")}));
    let set = |saw, fields| block_on(world.facts.set(key("price"), Version(saw), given(fields), false));

    let refused = set(1, json!({"value": 25})).unwrap_err().to_string();
    assert!(
        refused.contains("`price`") && refused.contains("quote") && refused.contains("source"),
        "{refused}"
    );
    assert_eq!(world.seen("price").record.version, Version(1));

    set(1, json!({"value": 20, "status": "supported"})).unwrap();
    set(2, json!({"value": 25, "evidence": evidence("$25 a month")})).unwrap();
    set(3, json!({"value": 30, "evidence": []})).unwrap();
    set(4, json!({"value": 35})).unwrap();
}

/// Scenario: changing-facts: The author saw an old version
#[test]
fn a_late_author_gets_the_current_record() {
    let world = World::new();
    world.add("spend", stated(1));
    world.set("spend", 1, json!({"value": 2}));
    let late = block_on(world.facts.set(key("spend"), Version(1), given(json!({"value": 3})), false));
    let report = late.unwrap_err().report();
    assert_eq!(report.code, "conflict");
    let current = report.current.unwrap();
    assert_eq!((current.version, current.fact.value), (Version(2), json!(2)));
    assert_eq!(world.seen("spend").record.version, Version(2));
    let missing = block_on(world.facts.set(key("none"), Version(1), given(json!({"value": 3})), false));
    assert_eq!(missing, Err(Error::NotFound(key("none"))));
}

/// Scenario: changing-facts: A source is named without a version
#[test]
fn a_source_is_taken_at_its_version_now() {
    let world = World::new();
    world.add("spend", stated(1));
    world.set("spend", 1, json!({"value": 2}));
    world.add("pace", built_on(&["spend"]));
    assert_eq!(sources(&world, "pace"), [("spend".into(), 2)]);
    let old = json!({"value": 1, "kind": "derived", "rests_on": [{"key": "spend", "version": 1}]});
    world.add("old", old);
    assert_eq!(sources(&world, "old"), [("spend".into(), 1)]);
}

/// Scenario: changing-facts: A source does not exist
#[test]
fn sources_must_exist() {
    let world = World::new();
    world.add("spend", stated(1));
    world.set("spend", 1, json!({"value": 2}));
    for source in [
        json!({"key": "none"}),
        json!({"key": "spend", "version": 9}),
        json!({"key": "spend", "version": 0}),
        json!({"key": "pace"}),
        json!({"key": "pace", "version": 1}),
    ] {
        let fields = given(json!({"value": 1, "kind": "derived", "rests_on": [source]}));
        assert!(block_on(world.facts.add(key("pace"), fields, false)).is_err(), "{source}");
    }
    assert_eq!(world.everything().len(), 1);
}

/// Scenario: changing-facts: A source moves while a fact is written
#[test]
fn a_fact_is_never_born_stale() {
    // The other agent changes `a` right after it is read.
    let facts = Restless::facts(1);
    let fields = given(json!({"value": 1, "kind": "derived", "rests_on": [{"key": "a"}]}));
    let report = block_on(facts.add(key("pace"), fields.clone(), false)).unwrap_err().report();
    assert_eq!((report.code, report.current.unwrap().version), ("conflict", Version(2)));
    assert_eq!(get(&facts, "pace"), None);
    block_on(facts.add(key("pace"), fields, false)).unwrap();
    assert!(get(&facts, "pace").unwrap().record.fact.rests_on[0].version == Version(2));
}

/// Scenario: changing-facts: A source is linked to a fact
#[test]
fn linking_adds_or_brings_up_to_date() {
    let world = World::new();
    world.add("spend", stated(1));
    world.add("days", stated(1));
    world.add("pace", built_on(&["spend"]));
    world.set("spend", 1, json!({"value": 2}));
    let link = |source: &str| block_on(world.facts.link(&key("pace"), source.parse().unwrap(), false));
    link("days").unwrap();
    assert_eq!(sources(&world, "pace"), [("spend".into(), 1), ("days".into(), 1)]);
    link("spend").unwrap();
    assert_eq!(sources(&world, "pace"), [("spend".into(), 2), ("days".into(), 1)]);
    assert!(link("pace").is_err());
    assert_eq!(link("none"), Err(Error::NotFound(key("none"))));
}

/// Scenario: changing-facts: A batch builds on itself
#[test]
fn facts_in_a_batch_may_rest_on_each_other() {
    let world = World::new();
    let batch = json!([{"key": "pace", "set": built_on(&["spend"])}, {"key": "spend", "set": stated(1)}]);
    apply(&world, &batch).unwrap();
    assert_eq!(sources(&world, "pace"), [("spend".into(), 1)]);
    assert_eq!(world.seen("pace").record.commit, world.seen("spend").record.commit);

    // `spend` repeats itself and keeps version 1, so what rests on it must say 1 and not 2.
    let batch = json!([
        {"key": "spend", "saw": 1, "set": {"value": 1}},
        {"key": "days", "set": built_on(&["spend"])},
    ]);
    apply(&world, &batch).unwrap();
    assert_eq!(sources(&world, "days"), [("spend".into(), 1)]);
}

/// Scenario: changing-facts: One change in a batch cannot be made
#[test]
fn a_batch_is_whole_or_nothing() {
    let world = World::new();
    world.add("spend", stated(1));
    world.set("spend", 1, json!({"value": 2}));
    let before = world.everything();
    let batch = json!([{"key": "new", "set": stated(1)}, {"key": "spend", "saw": 1, "set": {"value": 3}}]);
    assert_eq!(apply(&world, &batch).unwrap_err().report().code, "conflict");
    let twice = json!([{"key": "new", "set": stated(1)}, {"key": "new", "set": stated(2)}]);
    assert_eq!(apply(&world, &twice).unwrap_err().report().code, "invalid");
    for wrong in [json!([]), json!([{"key": "new", "set": {"valeu": 1}}]), json!({"key": "new"})] {
        assert_eq!(apply(&world, &wrong).unwrap_err().report().code, "invalid");
    }
    assert_eq!(world.everything(), before);
}

/// Scenario: changing-facts: A batch runs in a circle
#[test]
fn a_circle_without_versions_is_refused() {
    let world = World::new();
    let batch = json!([{"key": "a", "set": built_on(&["b"])}, {"key": "b", "set": built_on(&["a"])}]);
    assert_eq!(apply(&world, &batch).unwrap_err().report().code, "invalid");
    assert!(world.everything().is_empty());

    // With versions it is clear what each rests on, unless one names a version that never comes.
    let on = |name: &str, version: u64| json!({"value": 1, "kind": "derived", "rests_on": [{"key": name, "version": version}]});
    let batch = json!([{"key": "a", "set": on("b", 1)}, {"key": "b", "set": on("a", 1)}]);
    apply(&world, &batch).unwrap();
    let batch = json!([{"key": "c", "set": on("d", 2)}, {"key": "d", "set": stated(1)}]);
    assert!(apply(&world, &batch).is_err());
    let batch = json!([{"key": "c", "set": on("a", 2)}, {"key": "a", "saw": 1, "set": {"value": 1}}]);
    assert!(apply(&world, &batch).is_err(), "`a` repeats itself, so it gets no version 2");
}

/// Scenario: changing-facts: A stale fact rests on the moved one
#[test]
fn a_move_does_not_hide_staleness() {
    let world = World::new();
    world.add("spend", stated(1));
    world.add("pace", built_on(&["spend"]));
    world.set("spend", 1, json!({"value": 2}));
    let moved = block_on(world.facts.rename(&key("spend"), &key("costs"), false, false)).unwrap();
    assert_eq!(moved.still_stale, [key("pace")]);
    assert_eq!(stale(&block_on(world.facts.review(None)).unwrap()), ["pace"]);
}

/// Whatever rests on whatever, a move makes nothing stale and hides nothing stale.
#[test]
fn a_move_changes_no_verdict_on_random_facts() {
    let mut state = 20_261_225_u64;
    let mut pick = |below: usize| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) as usize % below
    };
    let names = ["a", "b", "c", "d", "e", "f"];
    let mut were_stale = 0;
    for _ in 0..500 {
        let world = World::new();
        for name in names {
            world.add(name, stated(1));
        }
        for round in 2..14 {
            let name = names[pick(6)];
            let others: Vec<_> = names.iter().filter(|other| **other != name && pick(3) == 0).collect();
            let sources: Vec<_> = others.iter().map(|other| json!({"key": other})).collect();
            let saw = world.seen(name).record.version.0;
            world.set(name, saw, json!({"value": round, "rests_on": sources}));
        }
        let from = names[pick(6)];
        let verdict = |world: &World| stale(&block_on(world.facts.review(None)).unwrap());
        let mut before = verdict(&world);
        for name in before.iter_mut().filter(|name| *name == from) {
            *name = "z".into();
        }
        before.sort();
        were_stale += before.len();
        block_on(world.facts.rename(&key(from), &key("z"), false, false)).unwrap();
        assert_eq!(verdict(&world), before, "moving {from}");
    }
    assert!((500..2_900).contains(&were_stale), "{were_stale} stale facts say too little");
}

/// Scenario: changing-facts: The new key is taken
#[test]
fn a_move_never_replaces() {
    let world = World::new();
    world.add("spend", stated(1));
    world.add("costs", stated(2));
    let before = world.everything();
    let to = |to: &str| block_on(world.facts.rename(&key("spend"), &key(to), false, false)).unwrap_err();
    assert_eq!(to("costs").report().code, "exists");
    assert_eq!(to("spend").report().code, "exists");
    assert_eq!(world.everything(), before);
    let missing = block_on(world.facts.rename(&key("none"), &key("new"), false, false));
    assert_eq!(missing, Err(Error::NotFound(key("none"))));
}

/// Scenario: changing-facts: A change is only tried
#[test]
fn a_dry_run_checks_and_writes_nothing() {
    let world = World::new();
    world.add("spend", stated(1));
    world.set("spend", 1, json!({"value": 2}));
    let before = world.everything();
    let tried = block_on(world.facts.add(key("pace"), given(built_on(&["spend"])), true)).unwrap();
    assert_eq!((tried.commit, tried.facts[0].version), (None, Version(1)));
    let late = block_on(world.facts.set(key("spend"), Version(1), given(json!({"value": 3})), true));
    assert_eq!(late.unwrap_err().report().code, "conflict");
    let deep = (0..MAX_NESTING).fold(json!([]), |inner, _| json!([inner]));
    for dry_run in [true, false] {
        let fields = given(json!({"value": deep, "kind": "observed"}));
        let refused = block_on(world.facts.add(key("deep"), fields, dry_run));
        assert_eq!(refused.unwrap_err().report().code, "invalid", "dry run: {dry_run}");
    }
    let moved = block_on(world.facts.rename(&key("spend"), &key("costs"), false, true)).unwrap();
    assert_eq!((moved.written.commit, moved.written.facts.len()), (None, 1));
    assert_eq!(world.everything(), before);
}

/// Scenario: changing-facts: A reserved name is only tried
#[test]
fn a_dry_run_refuses_reserved_names() {
    let world = World::new();
    world.add("spend", stated(1));
    let before = world.everything();
    let later = json!({"value": {"_later": 1}, "kind": "observed"});
    for dry_run in [true, false] {
        let refused = [
            block_on(world.facts.add(key("new"), given(later.clone()), dry_run)).unwrap_err(),
            block_on(world.facts.set(key("spend"), Version(1), given(later.clone()), dry_run)).unwrap_err(),
            block_on(world.facts.add(key("sys/later/a"), given(stated(1)), dry_run)).unwrap_err(),
            block_on(world.facts.rename(&key("spend"), &key("sys/later/a"), false, dry_run)).unwrap_err(),
        ];
        for refused in refused {
            assert_eq!(refused.report().code, "invalid", "dry run: {dry_run}");
            assert!(refused.to_string().contains("reserved for Factkeep"), "{refused}");
        }
    }
    assert_eq!(world.everything(), before);
}

/// Scenario: changing-facts: A fact would cross the border of sys
#[test]
fn nothing_moves_into_or_out_of_sys() {
    let world = World::new();
    world.add("spend", stated(1));
    world.add("sys/reviews/a", stated(1));
    let before = world.everything();
    for (from, to) in [("spend", "sys/reviews/b"), ("spend", "sys"), ("sys/reviews/a", "team/a")] {
        for dry_run in [true, false] {
            let refused = block_on(world.facts.rename(&key(from), &key(to), false, dry_run)).unwrap_err();
            assert_eq!(
                refused,
                Error::Store(StoreError::ReservedMove { from: key(from), to: key(to) }),
                "dry run: {dry_run}"
            );
            assert!(refused.to_string().contains("`sys` is reserved"), "{refused}");
        }
    }
    assert_eq!(world.everything(), before);
    block_on(world.facts.rename(&key("spend"), &key("system/spend"), false, false)).unwrap();
    block_on(world.facts.rename(&key("sys/reviews/a"), &key("sys/reviews/b"), false, false)).unwrap();
}

/// Scenario: changing-facts: Someone writes in a past view
#[test]
fn past_views_refuse_every_change() {
    let world = World::new();
    world.add("spend", stated(1));
    world.add("days", stated(1));
    let before = world.everything();
    let batch = Change::batch(&json!([{"key": "new", "set": stated(1)}]).to_string(), 0).unwrap();
    for past in [world.as_of("06-01"), world.public_by("06-01")] {
        for dry_run in [false, true] {
            let refused = [
                block_on(past.add(key("new"), given(stated(1)), dry_run)),
                block_on(past.set(key("spend"), Version(1), given(json!({"value": 2})), dry_run)),
                block_on(past.link(&key("spend"), "days".parse().unwrap(), dry_run)),
                block_on(past.apply(&batch, dry_run)),
                block_on(past.rename(&key("spend"), &key("costs"), false, dry_run))
                    .map(|moved| moved.written),
            ];
            assert!(refused.iter().all(|result| *result == Err(Error::PastView)), "{refused:?}");
        }
    }
    assert_eq!(world.everything(), before);
}

/// The MCP server passes these words on, so they may not speak of a form that only the command line takes.
#[test]
fn a_mistake_in_a_batch_names_its_change() {
    let said = |batch: &str| Change::batch(batch, 0).unwrap_err().to_string();
    let good = json!({"key": "a", "set": stated(1)});
    for (bad, named) in [
        (json!({"key": "b", "set": {"value": 1, "kind": "guess"}}), "`b`: unknown variant `guess`"),
        (json!({"key": "b", "set": {"value": 1, "due": "soon"}}), "`b`: `soon` is not a date"),
        (json!({"key": "B!", "set": {"value": 1}}), "change 2: "),
        (json!({"set": {"value": 1}}), "change 2: missing field `key`"),
    ] {
        let message = said(&json!([good, bad]).to_string());
        assert!(message.contains(named), "{message}");
        assert!(!message.contains(" column ") && !message.contains("looks like"), "{message}");
    }
    // Here there is no change to name, so the place and an example help.
    for text in ["[{", "{}", r#"[{"key": "a", "key": "b", "set": {}}]"#] {
        let message = said(text);
        assert!(message.contains(" column ") && message.contains("looks like"), "{message}");
    }
}

/// Scenario: changing-facts: A new value has no public date yet
#[test]
fn a_new_value_does_not_take_the_old_public_date() {
    let world = World::new();
    let observed = |value: i64| json!({"value": value, "kind": "observed", "public_at": noon("03-01")});
    let shown = |day: &str| get(&world.public_by(day), "price").map(|seen| seen.record.fact.value);
    world.on("03-02").add("price", observed(100));
    world.on("05-10").set("price", 1, json!({"value": 200}));
    assert_eq!(world.seen("price").record.fact.public_at, None);
    assert_eq!((shown("04-01"), shown("05-11")), (Some(json!(100)), Some(json!(200))));
    // A copy that was wrong is mended by saying the date again.
    world.on("05-12").set("price", 2, observed(110));
    assert_eq!(shown("04-01"), Some(json!(110)));
}

/// Scenario: changing-facts: The value stays and something else changes
#[test]
fn the_same_value_keeps_its_public_date() {
    let world = World::new();
    world.add("price", json!({"value": 100, "kind": "observed", "public_at": noon("03-01")}));
    world.set("price", 1, json!({"value": 100, "text": "a month", "due": noon("06-01")}));
    assert_eq!(world.seen("price").record.fact.public_at, Some(noon("03-01")));
}

fn written(set: &Value) -> Result<factkeep_app::Fields, String> {
    Change::batch(&json!([{"key": "rent", "set": set}]).to_string(), 420)
        .map(|mut batch| batch.remove(0).set)
        .map_err(|error| error.to_string())
}

/// Scenario: changing-facts: A batch uses the names of the options
#[test]
fn a_batch_takes_the_names_of_the_options() {
    let same = [
        (json!({"source": "a.md"}), json!({"evidence": [{"source": "a.md"}]})),
        (json!({"source": ["a.md", "b.md"]}), json!({"evidence": [{"source": "a.md"}, {"source": "b.md"}]})),
        (json!({"source": ["a.md"], "quote": "9"}), json!({"evidence": [{"source": "a.md", "quote": "9"}]})),
        (json!({"source": []}), json!({"evidence": []})),
        (json!({"public": "2026-03-01"}), json!({"public_at": "2026-03-01"})),
        (json!({"public": null}), json!({"public_at": null})),
        (json!({"valid_from": "2026-03-01"}), json!({"valid": {"from": "2026-03-01"}})),
        (json!({"valid_until": "2026-03-01"}), json!({"valid": {"until": "2026-03-01"}})),
        (json!({"rests_on": "a/b"}), json!({"rests_on": [{"key": "a/b"}]})),
        (
            json!({"rests_on": ["a/b@3", "c"]}),
            json!({"rests_on": [{"key": "a/b", "version": 3}, {"key": "c"}]}),
        ),
    ];
    for (option, field) in same {
        let read = written(&option).unwrap();
        assert_eq!(Ok(&read), written(&field).as_ref(), "{option}");
        assert_ne!(read, factkeep_app::Fields::default(), "{option}");
    }
}

/// Scenario: changing-facts: A batch says one thing twice
#[test]
fn a_batch_says_each_thing_once() {
    for (set, names) in [
        (json!({"source": "a", "evidence": [{"source": "b"}]}), ["`source`", "`evidence`"]),
        (json!({"source": [], "evidence": []}), ["`source`", "`evidence`"]),
        (json!({"valid_from": "2026-03-01", "valid": null}), ["`valid_from`", "`valid`"]),
        (json!({"valid_until": "2026-03-01", "valid": {"from": "2026-01-01"}}), ["`valid_until`", "`valid`"]),
        (json!({"public": "2026-03-01", "public_at": "2026-04-01"}), ["`public`", "`public_at`"]),
        (json!({"public": null, "public_at": "2026-04-01"}), ["`public`", "`public_at`"]),
    ] {
        let message = written(&set).unwrap_err();
        assert!(names.iter().all(|name| message.contains(name)), "{set}: {message}");
        assert!(!message.contains("unknown field"), "{message}");
        assert!(message.starts_with("`rent`: "), "{message}");
    }
    for unknown in ["sources", "quotes", "public_by", "author"] {
        let message = written(&json!({"value": 1, unknown: "x"})).unwrap_err();
        assert!(message.contains(&format!("unknown field `{unknown}`")), "{message}");
    }
    let message = written(&json!({"rests_on": ["a@x"]})).unwrap_err();
    assert!(message.contains("`a@x` has no usable version"), "{message}");
}

/// Scenario: changing-facts: A quote has no clear source
#[test]
fn a_quote_needs_one_source() {
    for set in [
        json!({"quote": "9"}),
        json!({"quote": "9", "source": ["a", "b"]}),
        json!({"quote": "9", "source": []}),
        json!({"quote": "9", "evidence": [{"source": "a"}]}),
    ] {
        let message = written(&set).unwrap_err();
        assert!(message.contains("`quote`") && message.contains("`evidence`"), "{set}: {message}");
        assert!(!message.contains("unknown field"), "{message}");
    }
}

/// Scenario: changing-facts: Someone changes a task as a fact
#[test]
fn tasks_are_left_to_the_team() {
    let world = World::new();
    for name in ["sys/tasks/a", "sys/locks/reports/a"] {
        let fact = factkeep_contract::Fact::new(1, factkeep_contract::Kind::Asserted, Status::Supported);
        world.put(name, fact);
        for dry_run in [true, false] {
            let set = given(json!({"value": 2}));
            let refused =
                block_on(world.facts.set(key(name), Version(1), set, dry_run)).unwrap_err().to_string();
            assert!(refused.contains(name) && refused.contains("claim"), "{refused}");
            let new = key(&format!("{name}/new"));
            let set = given(json!({"value": 2, "kind": "observed"}));
            assert!(block_on(world.facts.add(new, set, dry_run)).is_err());
            assert!(block_on(world.facts.rename(&key(name), &key("sys/reviews/a"), false, dry_run)).is_err());
        }
        assert_eq!(world.seen(name).record.version, Version(1));
    }
}

/// Scenario: today-page: Somebody else tries
#[test]
fn nobody_writes_todays_as_a_fact() {
    let world = World::new();
    for name in ["sys/today/people/ana", "sys/today/people/ana/plan"] {
        for dry_run in [true, false] {
            let new = given(json!({"value": 2, "kind": "observed"}));
            let refused = block_on(world.facts.add(key(name), new, dry_run)).unwrap_err().to_string();
            assert!(refused.contains(name) && refused.contains("belongs to"), "{refused}");
        }
        assert!(get(&world.facts, name).is_none(), "{name}");
    }
}

/// Scenario: recipes: A query holds a password
#[test]
fn a_login_in_a_recipe_is_refused_without_repeating_it() {
    let world = World::new();
    let set = json!({"value": 5, "kind": "observed"});
    let made = |words: &str| json!({"how": "query", "words": words, "ran": {"commit": 1}});
    for wrong in
        [made("psql postgres://ana:Tr0ub4dor-7311@db.shop.test/sales"), json!({"how": "Tr0ub4dor-7311"})]
    {
        let batch = json!([{"key": "total", "set": set, "made": wrong}]).to_string();
        for dry_run in [true, false] {
            let refused = Change::batch(&batch, 0);
            let refused = refused.and_then(|changes| block_on(world.facts.apply(&changes, dry_run)));
            let said = refused.unwrap_err().to_string();
            assert!(said.contains("`total`") && said.contains("recipe") && !said.contains("7311"), "{said}");
        }
    }
    let told = block_on(
        world.facts.apply(
            &Change::batch(&json!([{"key": "total", "set": set, "made": made("select 1")}]).to_string(), 0)
                .unwrap(),
            false,
        ),
    );
    told.unwrap();
    assert_eq!(serde_json::to_value(world.seen("total").record.made).unwrap(), made("select 1"));
}
