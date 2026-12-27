//! What a move by a command promises, over a store in memory: what goes along, what stays right, and what is refused.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, block_on, found, get, given, key, noon, scope, stale};
use factkeep_app::{Change, Error, Place, Reason, Source, Written};
use factkeep_contract::{
    Act, Artifact, At, Body, Dependency, Fact, Folder, FromFile, Kind, Lock, Page, Part, Review, Status,
    Store, StoreError, Timestamp, Version, views_of,
};
use serde_json::{Value, json};

fn stated(value: i64) -> Value {
    json!({"value": value, "kind": "asserted", "status": "supported"})
}

fn built_on(names: &[&str]) -> Value {
    json!({"value": 1, "kind": "derived", "status": "supported", "rests_on": names})
}

fn review(act: Act, of: &str, version: u64) -> Fact {
    let value = Review { act, at: None, by: "people/ana".into(), seal: None }.to_value();
    let status = if act == Act::Approve { Status::Supported } else { Status::Proposed };
    let rests_on = vec![Dependency { key: key(of), version: Version(version) }];
    Fact { rests_on, ..Fact::new(value, Kind::Asserted, status) }
}

/// A person approves this version of a page that nobody decided about before.
fn approve(world: &World, of: &str, version: u64) {
    let place = Review::decision_key(&key(of));
    world.put_by("people/ana", vec![(place.as_str(), None, review(Act::Approve, of, version))]);
}

fn is_approved(world: &World, name: &str) -> bool {
    world.seen(name).decision.is_some_and(|decision| decision.act == Act::Approve)
}

fn apply(world: &World, batch: &Value) -> Result<Written, Error> {
    block_on(world.facts.apply(&Change::batch(&batch.to_string(), 0)?, false))
}

/// The links as they are stored, and the version of the fact.
fn links(world: &World, name: &str) -> (u64, Vec<(String, u64)>) {
    let record = world.seen(name).record;
    let links = record.fact.rests_on.into_iter();
    (record.version.0, links.map(|link| (link.key.to_string(), link.version.0)).collect())
}

/// An hour after the clock of the test. One that ends much later counts as made by a wrong clock.
fn soon() -> Timestamp {
    Timestamp::from_millis(noon("01-01").as_millis() + 3_600_000).unwrap()
}

fn below(world: &World, name: &str) -> Vec<String> {
    let page = Page { after: None, limit: 1_000 };
    let keys = block_on(world.store().scan(Some(&key(name)), page, At::Latest)).unwrap();
    keys.into_iter().map(String::from).collect()
}

/// Scenario: changing-facts: A fact with facts above it is moved
#[test]
fn a_move_writes_no_other_fact() {
    let world = World::new();
    world.add("spend", stated(1));
    world.add("pace", built_on(&["spend"]));
    world.add("alert", built_on(&["pace"]));
    approve(&world, "alert", 1);
    let moved = world.go("spend", "costs/spend");

    let written = &moved.written.facts;
    assert_eq!((written.len(), &written[0].key, written[0].version), (1, &key("costs/spend"), Version(1)));
    assert!(!written[0].changed && moved.still_stale.is_empty() && moved.needs_yes.is_empty());
    assert_eq!((moved.went[0].from.as_str(), moved.went[0].to.as_str()), ("spend", "costs/spend"));
    assert_eq!(links(&world, "pace"), (1, vec![("spend".into(), 1)]));
    assert_eq!(links(&world, "alert"), (1, vec![("pace".into(), 1)]));
    assert!(block_on(world.facts.review(None)).unwrap().is_empty());
    assert!(is_approved(&world, "alert"));
    assert_eq!(found(&world.facts, &factkeep_app::Search::default()), ["alert", "costs/spend", "pace"]);
}

/// Scenario: identity: Someone opens an old address
#[test]
fn every_question_leads_on() {
    let world = World::new();
    world.add("spend", stated(1));
    world.add("pace", built_on(&["spend"]));
    world.go("spend", "costs/spend");
    world.go("costs/spend", "archive/spend");
    for name in ["spend", "costs/spend", "archive/spend"] {
        assert_eq!(world.seen(name).record.key, key("archive/spend"), "{name}");
        let read = block_on(world.facts.read_places(&[Place::One(key(name))])).unwrap();
        assert_eq!((read.facts.len(), read.missing.len()), (1, 0), "{name}");
        assert_eq!(block_on(world.facts.history(&key(name))).unwrap().len(), 1, "{name}");
        let explained = block_on(world.facts.explain(&key(name))).unwrap();
        assert_eq!(explained.used_by.len(), 1, "{name}");
        assert_eq!((&explained.used_by[0].key, explained.used_by[0].used), (&key("pace"), Version(1)));
    }
    let source = block_on(world.facts.explain(&key("pace"))).unwrap().rests_on.remove(0);
    assert_eq!(
        (source.key, source.used, source.current),
        (key("archive/spend"), Version(1), Some(Version(1)))
    );
    assert_eq!(source.fact.unwrap().value, 1);
    // Two names of one page give it once, and neither is missing.
    let both = [Place::One(key("spend")), Place::One(key("archive/spend"))];
    let read = block_on(world.facts.read_places(&both)).unwrap();
    assert_eq!((read.facts.len(), read.missing.len()), (1, 0));
    assert_eq!(get(&world.facts, "none"), None);
}

/// Scenario: identity: An agent saves to an old address
#[test]
fn a_write_to_an_old_address_names_the_new_one() {
    let world = World::new();
    world.add("spend", stated(1));
    world.go("spend", "costs/spend");
    let moved = || Err(Error::Store(StoreError::Moved { from: key("spend"), to: key("costs/spend") }));
    for dry_run in [true, false] {
        let set = world.facts.set(key("spend"), Version(1), given(json!({"value": 2})), dry_run);
        assert_eq!(block_on(set), moved());
        assert_eq!(block_on(world.facts.add(key("spend"), given(stated(3)), dry_run)), moved());
        let spend = key("spend");
        let link = world.facts.link(&spend, "none".parse().unwrap(), dry_run);
        assert_eq!(block_on(link), moved());
        let again = block_on(world.facts.rename(&key("spend"), &key("other"), false, dry_run));
        assert_eq!(again.map(|_| ()), moved().map(|_: Written| ()));
    }
    assert_eq!(world.seen("costs/spend").record.version, Version(1));
}

/// Scenario: identity: A page with comments moves
/// Scenario: artifact-reviews: An approved page moves
#[test]
fn what_belongs_to_a_page_goes_with_it() {
    let world = World::new();
    world.add("plan", stated(1));
    world.add("plan/c1", stated(5));
    approve(&world, "plan/c1", 1);
    let comment = |number| Review::comment_key(&key("plan"), number);
    let settled = Fact { status: Status::Superseded, ..review(Act::Comment, "plan", 1) };
    world.put_by(
        "people/ana",
        vec![
            (comment(1).as_str(), None, review(Act::Comment, "plan", 1)),
            (comment(2).as_str(), None, settled),
            (Review::decision_key(&key("plan")).as_str(), None, review(Act::Refuse, "plan", 1)),
        ],
    );
    let decision = Review::decision_key(&key("plan"));
    world.put_by("people/ana", vec![(decision.as_str(), Some(1), review(Act::Approve, "plan", 1))]);
    let views = views_of(Some(&key("plan")));
    world.put(views.as_str(), Fact::new(json!(1), Kind::Asserted, Status::Supported));

    let moved = world.go("plan", "archive/plan");
    assert_eq!((moved.along, moved.written.facts.len()), (4, 1));
    let place = "sys/reviews/archive/plan";
    assert_eq!(
        below(&world, place),
        [format!("{place}/c1"), format!("{place}/c2"), format!("{place}/decision")]
    );
    assert!(is_approved(&world, "archive/plan"));
    let said = world.seen(&format!("{place}/c1")).record;
    assert_eq!((said.version, said.fact), (Version(1), review(Act::Comment, "plan", 1)));
    assert_eq!(block_on(world.facts.history(&key(&format!("{place}/decision")))).unwrap().len(), 2);
    assert_eq!(below(&world, "archive"), ["archive/plan", "archive/plan/collection.views"]);
    // The page below has the name of a comment. It stays, and so does its yes.
    assert_eq!(below(&world, "plan"), ["plan/c1"]);
    assert_eq!(below(&world, "sys/reviews/plan"), ["sys/reviews/plan/c1/decision"]);
    assert!(is_approved(&world, "plan/c1"));
}

/// The words of a refusal are a comment about the address of that day.
#[test]
fn the_reason_of_a_refusal_goes_along() {
    let world = World::new();
    world.add("plan", stated(1));
    let why = Fact { text: "Too dear.".into(), ..review(Act::Comment, "plan", 1) };
    let (comment, decision) = (Review::comment_key(&key("plan"), 1), Review::decision_key(&key("plan")));
    let refusal = review(Act::Refuse, "plan", 1);
    world.put_by("people/ana", vec![(comment.as_str(), None, why), (decision.as_str(), None, refusal)]);
    let said = world.seen("plan").decision.unwrap();
    assert!(said.why.is_some(), "{said:?}");
    world.go("plan", "archive/plan");
    assert_eq!(world.seen("archive/plan").decision, Some(said));
}

/// Scenario: identity: A place moves with all that is in it
#[test]
fn a_whole_place_moves_in_one_commit() {
    let world = World::new();
    for name in ["costs", "costs/spend", "costs/deep/er", "costs-2025"] {
        world.add(name, stated(1));
        approve(&world, name, 1);
    }
    let mv = |to: &str, dry_run| block_on(world.facts.rename(&key("costs"), &key(to), true, dry_run));
    let inside = mv("costs/old", false).unwrap_err();
    assert!(inside.to_string().contains("into itself"), "{inside}");
    let tried = mv("archive/costs", true).unwrap();
    assert_eq!((tried.written.commit, tried.written.facts.len(), tried.along), (None, 3, 3));
    let moved = mv("archive/costs", false).unwrap();
    assert_eq!((&moved.written.facts, &moved.went, moved.along), (&tried.written.facts, &tried.went, 3));
    assert_eq!(below(&world, "costs"), Vec::<String>::new());
    for name in ["archive/costs", "archive/costs/spend", "archive/costs/deep/er", "costs-2025"] {
        assert!(is_approved(&world, name), "{name}");
    }
    let news = block_on(world.store().changed(moved.written.commit.unwrap(), 100)).unwrap();
    assert!(news.records.is_empty(), "one commit holds all of it");
    // A place where nothing stands itself moves too.
    world.add("notes/a", stated(1));
    block_on(world.facts.rename(&key("notes"), &key("old/notes"), true, false)).unwrap();
    assert_eq!(below(&world, "old"), ["old/notes/a"]);
    let none = block_on(world.facts.rename(&key("none"), &key("new"), true, false));
    assert_eq!(none, Err(Error::NotFound(key("none"))));
}

/// Scenario: identity: A new page takes the address
/// Scenario: identity: The old page moved again
/// Scenario: artifact-reviews: A new page has the address
#[test]
fn an_address_is_given_away_only_by_word() {
    let world = World::new();
    world.add("plan", stated(1));
    world.set("plan", 1, json!({"value": 2}));
    world.add("report", built_on(&["plan"]));
    approve(&world, "plan", 2);
    world.go("plan", "archive/plan");
    let write = |anew: bool| {
        apply(&world, &json!([{"key": "plan", "anew": anew, "set": stated(2)}])).map(|written| written.facts)
    };
    let moved = StoreError::Moved { from: key("plan"), to: key("archive/plan") };
    assert_eq!(write(false), Err(Error::Store(moved)));
    assert_eq!(write(true).unwrap()[0].version, Version(3));
    assert_eq!(write(true).unwrap_err().report().code, "exists");
    assert!(!is_approved(&world, "plan") && is_approved(&world, "archive/plan"));
    let source = |world: &World| block_on(world.facts.explain(&key("report"))).unwrap().rests_on.remove(0);
    assert_eq!((source(&world).key, source(&world).current), (key("archive/plan"), Some(Version(2))));
    world.go("archive/plan", "old/plan");
    assert_eq!(source(&world).key, key("old/plan"));
    assert!(stale(&block_on(world.facts.review(None)).unwrap()).is_empty());
    // Also for who reads this one fact, and not all of them.
    world.set("old/plan", 2, json!({"value": 5}));
    let one = get(&world.facts, "report").unwrap();
    assert_eq!(one.reasons, [Reason::Stale { sources: vec![key("old/plan")] }]);
    block_on(world.facts.link(&key("report"), "old/plan".parse().unwrap(), false)).unwrap();
    let used_by = |name: &str| {
        let used_by = block_on(world.facts.explain(&key(name))).unwrap().used_by;
        used_by.iter().filter(|one| one.key == key("report")).count()
    };
    assert_eq!((used_by("plan"), used_by("old/plan")), (0, 1));

    // Whoever names an old version means the page that had it, and the link is stored at its address of now.
    apply(&world, &json!([{"key": "first", "set": built_on(&["plan@1"])}])).unwrap();
    apply(&world, &json!([{"key": "second", "set": built_on(&["plan"])}])).unwrap();
    assert_eq!(links(&world, "first").1, [("old/plan".into(), 1)]);
    assert_eq!(links(&world, "second").1, [("plan".into(), 3)]);
    assert_eq!(stale(&block_on(world.facts.review(None)).unwrap()), ["first"]);
}

/// Scenario: identity: A version that nobody wrote there
#[test]
fn a_version_that_nobody_wrote_there_is_refused() {
    let world = World::new();
    world.add("plan", stated(1));
    world.go("plan", "archive/plan");
    world.set("archive/plan", 1, json!({"value": 2}));
    let refused = apply(&world, &json!([{"key": "report", "set": built_on(&["plan@2"])}])).unwrap_err();
    assert!(refused.to_string().contains("`plan` has no version 2"), "{refused}");
    // In one batch, a new page can take the address and be used at once.
    let batch = json!([
        {"key": "above", "set": built_on(&["plan"])},
        {"key": "plan", "anew": true, "set": stated(9)},
        {"key": "before", "set": built_on(&["plan@1"])},
    ]);
    apply(&world, &batch).unwrap();
    assert_eq!(links(&world, "above").1, [("plan".into(), 2)]);
    assert_eq!(links(&world, "before").1, [("archive/plan".into(), 1)]);
}

/// Scenario: identity: Something stands there
/// Scenario: identity: Another page wants the address
/// Scenario: identity: A page goes back
#[test]
fn a_taken_address_is_refused_before_and_after() {
    let world = World::new();
    world.add("spend", stated(1));
    world.add("costs", stated(2));
    world.go("costs", "archive/costs");
    let before = world.everything();
    let mut said = Vec::new();
    for dry_run in [true, false] {
        let to =
            |to: &str| block_on(world.facts.rename(&key("spend"), &key(to), false, dry_run)).unwrap_err();
        assert_eq!((to("archive/costs").report().code, to("spend").report().code), ("exists", "exists"));
        said.push(to("costs").to_string());
    }
    assert!(said[0].contains("anew") && said[0] == said[1], "{said:?}");
    assert_eq!(world.everything(), before);
    world.go("archive/costs", "costs");
    assert_eq!(world.seen("archive/costs").record.key, key("costs"));
    world.go("costs", "archive/costs");
}

/// Scenario: artifact-reviews: An approved page moves into the handbook
/// Scenario: artifact-reviews: A page leaves such a place
#[test]
fn a_yes_does_not_come_along_into_a_place_with_power() {
    let world = World::new();
    world.add("prices", stated(1));
    world.add("draft", stated(1));
    approve(&world, "prices", 1);
    let tried = block_on(world.facts.rename(&key("prices"), &key("handbook/prices"), false, true)).unwrap();
    assert_eq!(tried.needs_yes, [key("handbook/prices")]);
    assert_eq!(world.go("prices", "handbook/prices").needs_yes, tried.needs_yes);
    assert!(!is_approved(&world, "handbook/prices"));
    // It never had one, so nothing is lost.
    assert!(world.go("draft", "handbook/draft").needs_yes.is_empty());
    let place = Review::decision_key(&key("handbook/prices"));
    world.put_by(
        "people/ana",
        vec![(place.as_str(), Some(1), {
            Fact { text: "Again.".into(), ..review(Act::Approve, "handbook/prices", 1) }
        })],
    );
    assert!(is_approved(&world, "handbook/prices"));
    assert!(world.go("handbook/prices", "prices").needs_yes.is_empty());
    assert!(is_approved(&world, "prices"));
}

/// Scenario: identity: An agent takes a rule away
#[test]
fn an_agent_moves_nothing_that_a_person_approved() {
    let world = World::new();
    for name in ["prices", "handbook/rule", "free", "changed", "doubted", "place/a", "place/b"] {
        world.add(name, stated(1));
    }
    approve(&world, "prices", 1);
    approve(&world, "place/b", 1);
    approve(&world, "changed", 1);
    world.set("changed", 1, json!({"value": 2}));
    // Someone refused a newer version, and the approved one is still what agents get.
    approve(&world, "doubted", 1);
    world.set("doubted", 1, json!({"value": 2}));
    let decision = Review::decision_key(&key("doubted"));
    world.put_by("people/ana", vec![(decision.as_str(), Some(1), review(Act::Refuse, "doubted", 2))]);
    let before = world.everything();
    let agent = world.agent("agents/writer");
    for (from, to, whole) in [
        ("prices", "archive/prices", false),
        // The version that agents get is still the approved one.
        ("changed", "archive/changed", false),
        ("doubted", "archive/doubted", false),
        ("handbook/rule", "archive/rule", false),
        ("free", "handbook/free", false),
        ("free", "agents/reviewer", false),
        ("place", "archive/place", true),
    ] {
        for dry_run in [true, false] {
            let refused = block_on(agent.rename(&key(from), &key(to), whole, dry_run)).unwrap_err();
            assert_eq!(refused.report().code, "forbidden", "{from}: {refused}");
            assert!(refused.to_string().contains("ask a person"), "{refused}");
        }
    }
    assert_eq!(world.everything(), before);
    block_on(agent.rename(&key("free"), &key("archive/free"), false, false)).unwrap();
}

/// Scenario: identity: A task holds the page
#[test]
fn a_locked_page_stays() {
    let world = World::new();
    world.add("plan", stated(1));
    world.add("plan/part", stated(1));
    let hold = Lock { task: Some(key("sys/tasks/one")), until: soon() }.fact();
    world.put(Lock::key(&key("plan/part")).as_str(), hold);
    let mv = |from: &str, to: &str, whole| block_on(world.facts.rename(&key(from), &key(to), whole, false));
    for refused in [mv("plan", "old/plan", true), mv("plan/part", "part", false)] {
        let refused = refused.unwrap_err().to_string();
        assert!(refused.contains("plan/part") && refused.contains("sys/tasks/one"), "{refused}");
    }
    mv("plan", "old/plan", false).unwrap();
    // Nor does one come to an address that a task keeps for its result.
    let hold = Lock { task: Some(key("sys/tasks/one")), until: soon() }.fact();
    world.put(Lock::key(&key("result")).as_str(), hold);
    assert_eq!(mv("old/plan", "result", false).unwrap_err().report().code, "locked");
}

/// Scenario: past-views: A fact moved after the date
/// Scenario: past-views: A conclusion rests on a fact that moved
#[test]
fn a_view_of_the_past_is_as_it_was() {
    let world = World::new();
    world.on("02-01").add("team/spend", stated(1));
    world.on("02-01").add("team/pace", built_on(&["team/spend"]));
    // Nothing rests on this one, so only a list can find it.
    world.on("02-01").add("team/alone", stated(1));
    approve(&world, "team/spend", 1);
    let past = [world.as_of("03-01"), world.public_by("03-01")];
    let look = || {
        let one = |facts: &factkeep_app::Facts<_>| {
            let all = found(facts, &scope("team"));
            let spend = get(facts, "team/spend");
            let sources = block_on(facts.explain(&key("team/pace"))).unwrap().rests_on;
            let history = block_on(facts.history(&key("team/spend"))).unwrap();
            (all, spend, sources, history)
        };
        (one(&past[0]), one(&past[1]))
    };
    let was = look();
    assert_eq!(was.0.0, ["team/alone", "team/pace", "team/spend"]);
    assert_eq!(was.0.1.as_ref().unwrap().decision.as_ref().unwrap().act, Act::Approve);
    world.on("04-01").go("team/spend", "archive/failed/spend");
    world.go("team/alone", "archive/failed/alone");
    assert_eq!(look(), was);
    apply(&world, &json!([{"key": "team/spend", "anew": true, "set": stated(7)}])).unwrap();
    assert_eq!(look(), was);
    for facts in &past {
        assert_eq!(get(facts, "archive/failed/spend"), None);
        assert_eq!(found(facts, &scope("archive")), Vec::<String>::new());
    }
    for facts in [world.as_of("04-02"), world.public_by("04-02")] {
        assert_eq!(found(&facts, &scope("archive")), ["archive/failed/alone", "archive/failed/spend"]);
        assert_eq!(get(&facts, "team/spend").unwrap().record.fact.value, 7);
    }
}

/// A link is stored with the address of now, and an old spelling of the same link stays.
#[test]
fn one_source_under_two_names_is_one_source() {
    let world = World::new();
    world.add("spend", stated(1));
    world.add("pace", built_on(&["spend"]));
    world.go("spend", "costs/spend");
    // The same source under its new name says nothing new.
    let source: Source = "costs/spend".parse().unwrap();
    let again = block_on(world.facts.link(&key("pace"), source.clone(), false)).unwrap();
    assert!(!again.facts[0].changed, "{again:?}");
    assert_eq!(links(&world, "pace"), (1, vec![("spend".into(), 1)]));
    world.set("costs/spend", 1, json!({"value": 2}));
    assert_eq!(stale(&block_on(world.facts.review(None)).unwrap()), ["pace"]);
    block_on(world.facts.link(&key("pace"), source, false)).unwrap();
    assert_eq!(links(&world, "pace"), (2, vec![("costs/spend".into(), 2)]));
    // The name of before works too, and is stored as the address of now.
    apply(&world, &json!([{"key": "alert", "set": built_on(&["spend"])}])).unwrap();
    assert_eq!(links(&world, "alert").1, [("costs/spend".into(), 2)]);
    let twice = json!([{"key": "twice", "set": built_on(&["spend", "costs/spend"])}]);
    assert!(apply(&world, &twice).unwrap_err().to_string().contains("twice"));
    let itself = json!([{"key": "costs/spend", "saw": 2, "set": {"rests_on": ["spend"]}}]);
    assert!(apply(&world, &itself).unwrap_err().to_string().contains("itself"));
}

/// Scenario: changing-facts: A fact was moved by an earlier program
#[test]
fn what_an_earlier_program_moved_stays_two_facts() {
    let world = World::new();
    let old =
        json!({"value": 1, "kind": "asserted", "status": "superseded", "text": "Moved to `costs/spend`."});
    world.add("spend", old);
    world.add("costs/spend", stated(1));
    for name in ["spend", "costs/spend"] {
        assert_eq!(world.seen(name).record.key, key(name));
    }
}

/// Whoever reads by a name of before, or names the page by its id, gets what a reader of the new key gets.
#[test]
fn an_id_reads_the_page() {
    let world = World::new();
    world.add("spend", stated(1));
    let id = world.seen("spend").record.id.unwrap().address();
    world.go("spend", "costs/spend");
    assert_eq!(
        block_on(world.facts.get(std::slice::from_ref(&id))).unwrap()[0],
        Some(world.seen("costs/spend"))
    );
    apply(&world, &json!([{"key": "pace", "set": built_on(&[id.as_str()])}])).unwrap();
    assert_eq!(links(&world, "pace").1, [("costs/spend".into(), 1)]);
    let written = block_on(world.facts.set(id.clone(), Version(1), given(json!({"value": 2})), false));
    assert!(written.is_err(), "a write names an address, not an id: {written:?}");
}

/// One page of the model below: where it stands, its newest version, and what it rests on, by page and version.
struct Known {
    key: String,
    version: u64,
    source: Option<(usize, u64)>,
}

/// Moves, corrections, links and new pages at old addresses, in any order. A model that knows each page by a number, and
/// never by its name, says what is right.
#[test]
fn any_order_of_moves_keeps_every_link() {
    for seed in 1..=40_u64 {
        let world = World::new();
        let mut random = seed;
        let mut pick = |below: usize| {
            random = random.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(random >> 33).unwrap() % below
        };
        let names = ["a", "b", "c", "a/b", "d/e", "f"];
        let mut pages: Vec<Known> = Vec::new();
        let mut last: std::collections::BTreeMap<String, (usize, u64)> = std::collections::BTreeMap::new();
        for step in 0..30 {
            let name = names[pick(names.len())];
            let stands = pages.iter().position(|page| page.key == name);
            match (pick(4), stands) {
                (_, None) if pages.is_empty() || pick(3) == 0 => {
                    let version = last.get(name).map_or(0, |(_, version)| *version) + 1;
                    let batch = json!([{"key": name, "anew": last.contains_key(name), "set": stated(step)}]);
                    apply(&world, &batch).unwrap();
                    pages.push(Known { key: name.into(), version, source: None });
                }
                (0, Some(place)) => {
                    let page = &mut pages[place];
                    world.set(name, page.version, json!({"value": step + 100}));
                    page.version += 1;
                }
                // It rests on another page, by whatever name that one has had.
                (1, Some(place)) => {
                    let of = pick(pages.len());
                    let had =
                        |(name, (page, _)): (&String, &(usize, u64))| (*page == of).then(|| name.clone());
                    let mut had: Vec<String> = last.iter().filter_map(had).collect();
                    had.retain(|name| pages.iter().all(|page| page.key != *name));
                    had.push(pages[of].key.clone());
                    let asked = had[pick(had.len())].clone();
                    let on = Some((of, pages[of].version));
                    if of != place && pages[of].source.is_none_or(|(below, _)| below != place) {
                        let batch = json!([{"key": name, "saw": pages[place].version,
                                            "set": {"rests_on": [asked]}}]);
                        if let Ok(written) = apply(&world, &batch) {
                            assert_eq!(written.facts[0].changed, pages[place].source != on, "seed {seed}");
                            pages[place].version += u64::from(pages[place].source != on);
                            pages[place].source = on;
                        }
                    }
                }
                (_, Some(place)) => {
                    let to = names[pick(names.len())];
                    let is_taken = pages.iter().any(|page| page.key == to);
                    let is_given = last.get(to).is_some_and(|(page, _)| *page != place);
                    let moved = block_on(world.facts.rename(&key(name), &key(to), false, false));
                    assert_eq!(
                        moved.is_ok(),
                        !is_taken && !is_given,
                        "seed {seed}: {name} to {to}: {moved:?}"
                    );
                    if moved.is_ok() {
                        last.insert(name.into(), (place, pages[place].version));
                        pages[place].key = to.into();
                        last.remove(to);
                    }
                }
                (_, None) => {}
            }
            // A page is behind if its source has a newer version, or is behind itself.
            let mut is_behind = vec![false; pages.len()];
            for _ in &pages {
                for (place, page) in pages.iter().enumerate() {
                    is_behind[place] |=
                        page.source.is_some_and(|(of, at)| pages[of].version > at || is_behind[of]);
                }
            }
            let behind = pages.iter().zip(&is_behind).filter(|(_, is_behind)| **is_behind);
            let mut behind: Vec<String> = behind.map(|(page, _)| page.key.clone()).collect();
            behind.sort();
            assert_eq!(
                stale(&block_on(world.facts.review(None)).unwrap()),
                behind,
                "seed {seed}, step {step}"
            );
            for page in &pages {
                let seen = block_on(world.facts.explain(&key(&page.key))).unwrap();
                assert_eq!(seen.fact.record.version, Version(page.version), "seed {seed}, step {step}");
                let source = seen.rests_on.first().map(|one| (one.key.to_string(), one.used.0, one.current));
                let known =
                    page.source.map(|(of, at)| (pages[of].key.clone(), at, Some(Version(pages[of].version))));
                assert_eq!(source, known, "seed {seed}, step {step}, {}", page.key);
            }
            for (left, (page, _)) in &last {
                if pages.iter().all(|one| one.key != *left) {
                    assert_eq!(
                        world.seen(left).record.key,
                        key(&pages[*page].key),
                        "seed {seed}, step {step}"
                    );
                }
            }
        }
    }
}

/// Scenario: recipes: The script became public later
#[test]
fn a_past_view_names_no_script_that_it_does_not_show() {
    let world = World::new();
    world.on("06-01").add(
        "tools/sum",
        json!({"value": 1, "kind": "extracted", "status": "supported", "public_at": "2026-05-02"}),
    );
    let set = json!({"value": 5, "kind": "extracted", "status": "supported", "public_at": "2026-03-02"});
    let made = json!({"how": "script", "script": {"fact": {"key": "tools/sum", "version": 1}}});
    apply(&world, &json!([{"key": "total", "set": set, "made": made}])).unwrap();
    let told = |facts, name| {
        let record = get(&facts, name).unwrap().record;
        serde_json::to_value(record.made).unwrap()
    };
    assert_eq!(told(world.public_by("04-01"), "total"), json!({"how": "hidden", "was": "script"}));
    // Whoever asks for the value alone gets the same answer as for all.
    assert_eq!(told(world.public_by("05-10"), "total"), made);
    assert_eq!(told(world.as_of("06-01"), "total"), made);
    assert_eq!(get(&world.public_by("04-01"), "tools/sum"), None);

    // A run is a fact of the team, and has no public date.
    let run = "sys/runs/count";
    world.on("06-05").put(run, Fact::new(1, Kind::Asserted, Status::Supported));
    let playbook = json!({"key": "tools/sum", "version": 1});
    let made = json!({"how": "step", "playbook": playbook, "step": "count", "run": run});
    apply(&world, &json!([{"key": "result", "set": set, "made": made}])).unwrap();
    assert_eq!(told(world.public_by("06-04"), "result"), json!({"how": "hidden", "was": "step"}));
    assert_eq!(told(world.public_by("06-05"), "result"), made);
}

/// Scenario: folder-sync: The page would leave its part
#[test]
fn a_page_that_is_a_file_stays_in_its_part() {
    let world = World::new();
    let rule = "sys/folders/shop";
    let part = |path: &str, to: &str| Part { path: path.into(), to: key(to), files: 1 };
    let parts = vec![part("Notes", "wiki/notes"), part("Tips", "wiki/tips")];
    let folder = Folder { parts, out: Vec::new(), held: None, kept_by: key("agents/admin") };
    let folder = Fact::new(folder.to_value(), Kind::Derived, Status::Proposed);
    let file = |path: &str| {
        let from = FromFile { folder: key(rule), path: path.into(), sha256: "0f".repeat(32) };
        let body = Body::Markdown("Words".into());
        let page = Artifact {
            title: "A page".into(),
            body,
            cites: Vec::new(),
            from_file: Some(from),
            trashed: false,
        };
        Fact::new(page.to_value(), Kind::Asserted, Status::Proposed)
    };
    let pages = vec![
        (rule, None, folder),
        ("wiki/notes/plan", None, file("Notes/The Plan.md")),
        ("wiki/notes/claude", None, file("Notes/CLAUDE.md")),
        ("wiki/notes/deep/a", None, file("Notes/Deep/a.md")),
    ];
    world.put_by("agents/admin", pages);
    // Nobody said yes to the rule, so no file follows, and nobody is in the way.
    assert!(world.go("wiki/notes/plan", "elsewhere/plan").files.is_empty());
    approve(&world, rule, 1);
    // It can come back from there, and nowhere else.
    for (from, to, says) in [
        ("elsewhere/plan", "other/plan", "at or below `wiki/notes`"),
        ("elsewhere/plan", "wiki/tips/plan", "at or below `wiki/notes`"),
        ("elsewhere/plan", "wiki/notes", "at or below `wiki/notes`"),
        ("wiki/notes/claude", "wiki/notes/deep/claude", "an order"),
        ("wiki/notes/deep/a", "wiki/a", "at or below `wiki/notes`"),
    ] {
        for dry_run in [true, false] {
            let refused = block_on(world.facts.rename(&key(from), &key(to), false, dry_run)).unwrap_err();
            assert!(refused.to_string().contains(says), "{from} {to}: {refused}");
        }
    }
    // It is said before that a file goes along, and which.
    let look =
        block_on(world.facts.rename(&key("elsewhere/plan"), &key("wiki/notes/deep/plan"), false, true));
    assert_eq!(look.unwrap().files, ["Notes/The Plan.md"]);
    assert_eq!(world.go("elsewhere/plan", "wiki/notes/deep/plan").files, ["Notes/The Plan.md"]);
    let moved =
        block_on(world.facts.rename(&key("wiki/notes/deep"), &key("wiki/notes/old"), true, false)).unwrap();
    assert_eq!(moved.files, ["Notes/Deep/a.md", "Notes/The Plan.md"]);
}
