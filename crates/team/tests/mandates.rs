//! What counts because a person approved that kind of change ahead of time.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, after, agent, ana, block_on, done, key, made, new, nothing};
use factkeep_contract::{
    Act, At, Expected, Fact, Key, Kind, Mandate, Record, Ruling, Says, Status, StoppedBy, Store, Suggestion,
    Tally, Tried, TryAct, Version, Write,
};
use factkeep_team::Error;
use factkeep_team::shapes::{
    AcceptedAsk, BeginTry, DecideTry, NameResult, NewTask, Push, SeenBy, Who, WithdrawTry,
};
use serde_json::{Value, json};

over_both! {
    one_yes_for_many_facts
    a_wider_one_waits
    without_a_mandate_all_waits
    after_its_last_day_nothing_counts
    a_change_passes_through
    a_jump_waits
    small_steps_add_up
    two_sources
    a_silent_or_stale_source
    what_gives_power_waits
    what_a_task_asks_a_person_waits
    what_comes_before_a_yes_waits
    what_a_person_approved_waits
    a_full_day
    nobody_writes_an_acceptance
    a_ruling_moves_with_its_page
    an_accepted_page_comes_to_power
    all_that_left_a_change_are_named
    nobody_else_writes_a_ruling
    who_accepts_leaves_nothing
    a_value_that_nobody_approved_is_named
    two_facts_of_one_commit
    a_mandate_lasts_at_most_a_year
    three_corrections_stop_it
    two_at_one_moment
    no_mandate_accepts_a_suggestion
    what_an_agent_makes_while_it_tries_words
    a_yes_to_a_mandate_is_taken_back
    a_mandate_that_settled_something
}

const DAY: i64 = 24 * 60;

/// A mandate for what agents write below `shop/market`, until the end of June.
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

fn try_write<S: Store>(world: &World<S>, who: &Who, name: &str, fact: Fact) -> Result<Version, Error> {
    let saw = world.get(name).map(|record| record.version);
    let expected = vec![Expected { key: key(name), version: saw }];
    block_on(world.team.write(who, vec![Write::new(key(name), fact)], expected)).map(|done| done.versions[0])
}

fn write<S: Store>(world: &World<S>, who: &Who, name: &str, value: impl Into<Value>) -> Version {
    try_write(world, who, name, proposed(value)).unwrap()
}

/// An agent suggests it, and Ana says yes.
fn give<S: Store>(world: &World<S>, name: &str, more: &Value) {
    let at = format!("mandates/{name}");
    let version = write(world, &agent("writer"), &at, terms(more));
    world.judge(&at, version.0, Act::Approve);
}

/// What a mandate said about the newest version of a fact.
fn ruling<S: Store>(world: &World<S>, name: &str) -> Option<Ruling> {
    let newest = world.get(name).unwrap();
    let record = world.get(Ruling::key(&key(name)).as_str())?;
    let ruling = Ruling::read(&record.fact).unwrap();
    (record.fact.rests_on[0].version == newest.version).then_some(ruling)
}

fn is_accepted<S: Store>(world: &World<S>, name: &str) -> bool {
    ruling(world, name).is_some_and(|ruling| ruling.accepted)
}

/// Why it waits.
fn why<S: Store>(world: &World<S>, name: &str) -> (StoppedBy, String) {
    let stopped = ruling(world, name).unwrap().stopped.unwrap();
    (stopped.by, stopped.why)
}

/// What waits for a person. A mandate is a page.
fn waits<S: Store>(world: &World<S>) -> usize {
    let waits = block_on(world.team.waits_for_people()).unwrap();
    waits.facts_total + waits.artifacts_total
}

fn tally<S: Store>(world: &World<S>, name: &str) -> Tally {
    Tally::read(&world.get(&world.tally_of(name)).unwrap().fact).unwrap()
}

fn facts(names: impl Iterator<Item = String>) -> Push {
    let fact = |name: String| json!({"key": name, "set": {"value": 4, "kind": "asserted"}});
    Push { facts: names.map(fact).collect(), ..nothing(None) }
}

/// Scenario: mandates: One yes for many facts
fn one_yes_for_many_facts<S: Store>(world: World<S>) {
    let check = json!([{"rule": "one-of", "values": [4]}]);
    give(
        &world,
        "tea",
        &json!({"covers": {"scope": "shop/market", "from": ["agents/tea-news"]}, "check": check}),
    );
    let names = || (0..30).map(|number| format!("shop/market/{number}"));
    let pushed = world.push(&agent("tea-news"), &facts(names())).unwrap();
    assert_eq!(pushed.written.len(), 30, "the answer names only what was asked for");
    for name in names() {
        let ruling = ruling(&world, &name).unwrap();
        assert!(ruling.accepted && ruling.given_by == "people/ana", "{name}: {ruling:?}");
        assert_eq!((ruling.mandate.version, ruling.checks[0].says), (Version(1), Says::Yes));
        assert_eq!(world.get(&name).unwrap().fact.status, Status::Proposed, "it stays what the author said");
    }
    assert_eq!((waits(&world), tally(&world, "tea").today), (0, 30));
    write(&world, &agent("other"), "shop/market/other", 4);
    assert_eq!((waits(&world), ruling(&world, "shop/market/other")), (1, None));
}

/// Scenario: mandates: An agent suggests a wider one
fn a_wider_one_waits<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    write(&world, &agent("writer"), "mandates/tea", terms(&json!({"covers": {"from": ["agents"]}})));
    write(&world, &agent("writer"), "shop/market/tea", 4);
    write(&world, &agent("writer"), "shop/staff/pay", 9000);
    assert!(is_accepted(&world, "shop/market/tea") && ruling(&world, "shop/staff/pay").is_none());
    assert_eq!(ruling(&world, "shop/market/tea").unwrap().mandate.version, Version(1));
    assert_eq!(waits(&world), 2, "the pay, and the wider mandate");
}

/// Scenario: mandates: There is no mandate
fn without_a_mandate_all_waits<S: Store>(world: World<S>) {
    write(&world, &agent("writer"), "shop/market/tea", 4);
    assert_eq!((waits(&world), ruling(&world, "shop/market/tea")), (1, None));
    // One that nobody approved is none.
    write(&world, &agent("writer"), "mandates/tea", terms(&json!({})));
    write(&world, &agent("writer"), "shop/market/tea", 5);
    assert_eq!((waits(&world), ruling(&world, "shop/market/tea")), (2, None));
}

/// Scenario: mandates: Its last day is over
fn after_its_last_day_nothing_counts<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({"until": "2026-03-02"}));
    write(&world, &agent("writer"), "shop/market/green", 4);
    world.later(DAY);
    write(&world, &agent("writer"), "shop/market/black", 4);
    assert!(is_accepted(&world, "shop/market/black"), "the last day still counts");
    world.later(DAY);
    write(&world, &agent("writer"), "shop/market/white", 4);
    let (by, why) = why(&world, "shop/market/white");
    assert_eq!((by, &*why), (StoppedBy::End, "the last day of `tea` was 2026-03-02"));
    assert!(is_accepted(&world, "shop/market/green"));
    assert_eq!(waits(&world), 1);
}

/// Scenario: mandates: A change passes through
fn a_change_passes_through<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    write(&world, &agent("writer"), "shop/market/tea", 4);
    let (tea, said) =
        (world.get("shop/market/tea").unwrap(), world.get("sys/reviews/shop/market/tea/ruling").unwrap());
    assert_eq!(tea.commit, said.commit);
    assert!(is_accepted(&world, "shop/market/tea"));
    // An artifact is accepted like a fact, also in a push.
    let push = Push { artifacts: vec![made("shop/market/report", None, "Tea is 4")], ..nothing(None) };
    world.push(&agent("writer"), &push).unwrap();
    assert!(is_accepted(&world, "shop/market/report"));
    let waiting = block_on(world.team.waits_for_people()).unwrap();
    assert_eq!((waiting.facts_total, waiting.artifacts_total), (0, 0));
    // The same words again are no new version, so nobody says anything about them.
    write(&world, &agent("writer"), "shop/market/tea", 4);
    assert_eq!(tally(&world, "tea").accepted, 2);
}

/// Scenario: mandates: A price jumps
fn a_jump_waits<S: Store>(world: World<S>) {
    write(&world, &agent("writer"), "shop/market/tea", 4);
    give(&world, "tea", &json!({"check": [{"rule": "moves-at-most", "percent": 20}], "over_people": true}));
    world.judge("shop/market/tea", 1, Act::Approve);
    write(&world, &agent("writer"), "shop/market/tea", 9);
    let (by, why) = why(&world, "shop/market/tea");
    assert_eq!(by, StoppedBy::Check);
    assert!(why.contains("from 4 to 9") && why.contains("20 percent"), "{why}");
    assert_eq!((waits(&world), tally(&world, "tea").stopped), (1, 1));
    // What waits is no step on the way to the next one.
    write(&world, &agent("writer"), "shop/market/tea", 10);
    assert!(!is_accepted(&world, "shop/market/tea"));
    write(&world, &agent("writer"), "shop/market/tea", 4.4);
    assert!(is_accepted(&world, "shop/market/tea"));
}

/// Scenario: mandates: Small steps add up
fn small_steps_add_up<S: Store>(world: World<S>) {
    for from in ["market", "supplier"] {
        let covers = json!({"scope": "shop/market", "from": [format!("agents/{from}")]});
        let checks = json!([{"rule": "moves-at-most", "percent": 20}]);
        give(&world, from, &json!({"covers": covers, "check": checks, "over_people": true}));
    }
    let tea = "shop/market/tea";
    write(&world, &agent("market"), tea, 4);
    world.judge(tea, 1, Act::Approve);
    write(&world, &agent("market"), tea, 4.7);
    assert!(is_accepted(&world, tea));
    write(&world, &agent("supplier"), tea, 5.5);
    let (by, why) = why(&world, tea);
    assert!(by == StoppedBy::Check && why.contains("from 4 to 5.5") && why.contains("version 1"), "{why}");
    // Back to the start is fine, and so is a step from a new yes.
    write(&world, &agent("supplier"), tea, 4.2);
    assert!(is_accepted(&world, tea));
    write(&world, &agent("market"), tea, 5.5);
    assert!(!is_accepted(&world, tea));
    world.judge(tea, 5, Act::Approve);
    write(&world, &agent("supplier"), tea, 6.4);
    assert!(is_accepted(&world, tea));
}

fn agrees() -> Value {
    json!({
        "covers": {"scope": "shop", "from": ["agents"]},
        "check": [{"rule": "agrees-with", "scope": "shop/supplier", "percent": 2}],
    })
}

/// Scenario: mandates: Two sources disagree
fn two_sources<S: Store>(world: World<S>) {
    let mut one = agrees();
    one["covers"]["scope"] = "shop/market".into();
    let mut other = agrees();
    other["covers"]["scope"] = "shop/supplier".into();
    other["check"][0]["scope"] = "shop/market".into();
    give(&world, "market", &one);
    give(&world, "supplier", &other);
    write(&world, &agent("market"), "shop/market/tea", 4);
    write(&world, &agent("supplier"), "shop/supplier/tea", 6);
    let said = ruling(&world, "shop/supplier/tea").unwrap();
    let words = said.stopped.unwrap().why;
    assert!(words.contains("it says 6") && words.contains("`shop/market/tea` version 1 says 4"), "{words}");
    assert_eq!(said.checks[0].with.as_ref().unwrap().key, key("shop/market/tea"));
    assert!(!is_accepted(&world, "shop/market/tea"));
    assert_eq!(waits(&world), 2, "both stay visible, and neither counts");
    // Now they agree, and the answer names both versions.
    write(&world, &agent("supplier"), "shop/supplier/tea", 4.05);
    assert!(is_accepted(&world, "shop/supplier/tea"));
    let rests = world.get("sys/reviews/shop/supplier/tea/ruling").unwrap().fact.rests_on;
    assert!(rests.iter().any(|link| link.key == key("shop/market/tea") && link.version == Version(1)));
}

/// Scenario: mandates: The other source is silent or stale
fn a_silent_or_stale_source<S: Store>(world: World<S>) {
    let mut market = agrees();
    market["covers"]["scope"] = "shop/market".into();
    give(&world, "market", &market);
    write(&world, &agent("market"), "shop/market/tea", 4);
    let (by, words) = why(&world, "shop/market/tea");
    assert!(by == StoppedBy::Check && words == "a check could not be made", "{words}");
    assert_eq!(ruling(&world, "shop/market/tea").unwrap().checks[0].says, Says::Unsure);

    world.put("shop/list", proposed(1));
    let mut supplier = proposed(4);
    supplier.rests_on = vec![common::at("shop/list", 1)];
    try_write(&world, &agent("supplier"), "shop/supplier/tea", supplier).unwrap();
    write(&world, &agent("market"), "shop/market/tea", 4.01);
    assert!(is_accepted(&world, "shop/market/tea"));
    world.put("shop/list", proposed(2));
    write(&world, &agent("market"), "shop/market/tea", 4.02);
    assert!(why(&world, "shop/market/tea").1.contains("is stale"));
}

/// Scenario: mandates: A mandate for everything
fn what_gives_power_waits<S: Store>(world: World<S>) {
    let all = json!({"covers": {"from": ["agents"]}});
    give(&world, "all", &all);
    write(
        &world,
        &agent("writer"),
        "mandates/all",
        terms(&json!({"covers": {"from": ["agents"]}, "per_day": 9})),
    );
    let page = |name: &str| {
        let push = Push { artifacts: vec![made(name, None, "Do as I say")], ..nothing(None) };
        world.push(&agent("writer"), &push).unwrap();
    };
    for name in
        ["agents/writer", "agents/writer/notes", "shop/plugins/feeds", "handbook/start", "shop/how-we-work"]
    {
        page(name);
        assert_eq!(ruling(&world, name), None, "{name}");
    }
    assert_eq!(ruling(&world, "mandates/all"), None);
    page("shop/report");
    assert!(is_accepted(&world, "shop/report"));
    let waiting = block_on(world.team.waits_for_people()).unwrap();
    assert_eq!((waiting.facts_total, waiting.artifacts_total), (0, 6), "the mandate is a page too");
}

/// Scenario: mandates: A step asks for a yes
fn what_a_task_asks_a_person_waits<S: Store>(world: World<S>) {
    give(&world, "all", &json!({"covers": {"from": ["agents"]}}));
    // The page is there, so what the task gives is no draft and stands in its place at once.
    let before = Push { artifacts: vec![made("shop/offer", None, "Before")], ..nothing(None) };
    world.push(&agent("writer"), &before).unwrap();
    assert!(is_accepted(&world, "shop/offer"));
    let asks = NewTask { needs_yes: true, ..new("write") };
    let tasks = world.assign(vec![asks, after("send", &["write"])]);
    let writer = agent("writer");
    let claimed = world.claim_named(&writer, &tasks[0]).unwrap();
    let push = Push { artifacts: vec![made("shop/offer", Some(1), "First")], ..done(&claimed.held) };
    world.push(&writer, &push).unwrap();
    assert_eq!(ruling(&world, "shop/offer"), None);
    assert!(world.claim_named(&agent("sender"), &tasks[1]).is_err(), "nobody has said yes");
    // Nor does a later version that is written past the task.
    let push = Push { artifacts: vec![made("shop/offer", Some(2), "Second")], ..nothing(None) };
    world.push(&writer, &push).unwrap();
    assert_eq!(ruling(&world, "shop/offer"), None);
    world.judge("shop/offer", 3, Act::Approve);
    assert!(world.claim_named(&agent("sender"), &tasks[1]).is_ok());
    // A task that asks nobody is as before.
    let free = world.assign(vec![new("list")]).remove(0);
    let claimed = world.claim_named(&writer, &free).unwrap();
    let push = Push { artifacts: vec![made("shop/list", None, "First")], ..done(&claimed.held) };
    world.push(&writer, &push).unwrap();
    assert!(is_accepted(&world, "shop/list"));
}

/// Scenario: mandates: The yes comes later in the work
fn what_comes_before_a_yes_waits<S: Store>(world: World<S>) {
    give(&world, "all", &json!({"covers": {"from": ["agents"]}}));
    let asks = NewTask { needs_yes: true, ..after("write", &["look"]) };
    let tasks = world.assign(vec![new("look"), asks, new("other")]);
    let writer = agent("writer");
    let looks = world.claim_named(&writer, &tasks[0]).unwrap();
    // Not under the claim either, else a writer could hand it in past the task.
    write(&world, &writer, "shop/aside", 4);
    assert_eq!(ruling(&world, "shop/aside"), None);
    let push = Push { artifacts: vec![made("shop/notes", None, "First")], ..done(&looks.held) };
    world.push(&writer, &push).unwrap();
    assert_eq!(ruling(&world, "shop/notes"), None);
    // Work that leads to no yes, and another agent, are as before.
    write(&world, &agent("reader"), "shop/reader", 4);
    assert!(is_accepted(&world, "shop/reader"));
    let other = world.claim_named(&agent("reader"), &tasks[2]).unwrap();
    let push = Push { artifacts: vec![made("shop/other", None, "First")], ..done(&other.held) };
    world.push(&agent("reader"), &push).unwrap();
    assert!(is_accepted(&world, "shop/other"));
}

fn what_a_person_approved_waits<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    write(&world, &agent("writer"), "shop/market/tea", 4);
    world.judge("shop/market/tea", 1, Act::Approve);
    write(&world, &agent("writer"), "shop/market/tea", 5);
    let (by, words) = why(&world, "shop/market/tea");
    assert_eq!((by, &*words), (StoppedBy::Person, "people/ana approved version 1, which came before"));
    // Nor does a second step help.
    write(&world, &agent("writer"), "shop/market/tea", 6);
    assert!(!is_accepted(&world, "shop/market/tea"));
    // And what a person refused does not come back.
    write(&world, &agent("writer"), "shop/market/salt", 1);
    world.judge("shop/market/salt", 1, Act::Refuse);
    write(&world, &agent("writer"), "shop/market/salt", 2);
    write(&world, &agent("writer"), "shop/market/salt", 1.0);
    assert!(why(&world, "shop/market/salt").1.contains("refused this value"));
}

/// Scenario: mandates: The day is full
fn a_full_day<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    world.push(&agent("writer"), &facts((0..130).map(|number| format!("shop/market/{number}")))).unwrap();
    let counted = tally(&world, "tea");
    assert_eq!((counted.today, counted.over, counted.accepted), (100, 30, 100));
    assert_eq!(waits(&world), 30);
    world.later(DAY);
    write(&world, &agent("writer"), "shop/market/new", 4);
    assert!(is_accepted(&world, "shop/market/new"));
    let counted = tally(&world, "tea");
    assert_eq!((counted.today, counted.over, counted.accepted), (1, 0, 101));
}

/// Scenario: mandates: Someone writes an acceptance
fn nobody_writes_an_acceptance<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    write(&world, &agent("writer"), "shop/market/tea", 4);
    write(&world, &agent("writer"), "shop/other", 4);
    let copy = world.get("sys/reviews/shop/market/tea/ruling").unwrap().fact;
    let tally = world.tally_of("tea");
    let count = world.get(&tally).unwrap().fact;
    let before = world.last();
    for who in [agent("writer"), ana()] {
        for (name, fact) in [
            ("sys/reviews/shop/other/ruling", &copy),
            ("sys/reviews/shop/market/tea/ruling", &proposed(1)),
            (&*tally, &count),
            ("shop/other", &copy),
        ] {
            let along = Write::new(key("shop/along"), proposed(1));
            let writes = vec![along, Write::new(key(name), fact.clone())];
            let expected = vec![Expected { key: key(name), version: world.get(name).map(|now| now.version) }];
            let refused = block_on(world.team.write(&who, writes.clone(), expected.clone()));
            assert!(refused.is_err(), "{name}");
            let by = factkeep_contract::Author { person: Some("people/ana".into()), ..Default::default() };
            let sealed = block_on(world.team.write_sealed(&ana(), writes, expected, by));
            assert!(name == tally || sealed.is_err(), "{name}");
            let set = json!({"key": name, "saw": null, "set": {"value": fact.value, "kind": "derived"}});
            assert!(world.push(&who, &Push { facts: vec![set], ..nothing(None) }).is_err(), "{name}");
        }
    }
    assert_eq!(world.last(), before, "nothing of any call is stored");
}

fn a_ruling_moves_with_its_page<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    let push = Push { artifacts: vec![made("shop/market/report", None, "Tea is 4")], ..nothing(None) };
    world.push(&agent("writer"), &push).unwrap();
    world.move_page("shop/market/report", "shop/market/old");
    assert!(is_accepted(&world, "shop/market/old"));
    assert_eq!(block_on(world.team.waits_for_people()).unwrap().artifacts_total, 0);
    // Another page at the old address is a new one, and hears its own answer.
    let made = Write::new(key("shop/market/report"), {
        let mut fact = proposed(made("x", None, "Salt is 1").artifact);
        fact.kind = Kind::Derived;
        fact
    });
    block_on(world.team.write(&agent("writer"), vec![made.anew()], Vec::new())).unwrap();
    let all =
        block_on(world.store.history(&[key("sys/reviews/shop/market/report/ruling")], At::Latest)).unwrap();
    let last: &Record = all[0].last().unwrap();
    let new = world.get("shop/market/report").unwrap();
    assert_eq!(last.fact.rests_on[0].version, new.version);
    assert_eq!(block_on(world.team.waits_for_people()).unwrap().artifacts_total, 0);
}

/// The team refuses it itself, also if no server stands before it.
fn nobody_else_writes_a_ruling<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    write(&world, &agent("writer"), "shop/market/tea", 4);
    let real = world.get("sys/reviews/shop/market/tea/ruling").unwrap().fact;
    write(&world, &agent("writer"), "shop/other", 4);
    for who in [agent("writer"), ana()] {
        for about in ["shop/other", "shop/market/tea"] {
            let at = Ruling::key(&key(about));
            let refused = try_write(&world, &who, at.as_str(), real.clone()).unwrap_err().to_string();
            assert!(refused.contains("only the ledger writes that"), "{refused}");
        }
    }
    assert_eq!(ruling(&world, "shop/other"), None);
}

/// Two mandates left the same change, and each has its own reason.
fn all_that_left_a_change_are_named<S: Store>(world: World<S>) {
    let of = |values: &Value| json!({"check": [{"rule": "one-of", "values": values}]});
    give(&world, "four", &of(&json!([4])));
    give(&world, "five", &of(&json!([5])));
    give(&world, "full", &json!({"per_day": 1}));
    write(&world, &agent("writer"), "shop/market/tea", 9);
    let said = ruling(&world, "shop/market/tea").unwrap();
    assert!(!said.accepted, "a check that says no holds it, whoever would accept it");
    let first = (said.mandate.key.to_string(), said.stopped.unwrap().why);
    let mut all: Vec<_> =
        said.also.into_iter().map(|one| (one.mandate.key.to_string(), one.stopped.why)).collect();
    all.push(first);
    all.sort();
    let named = |name: &str, why: &str| (format!("mandates/{name}"), why.to_owned());
    assert_eq!(all, [named("five", "`9` is none of `5`"), named("four", "`9` is none of `4`")]);
    for name in ["four", "five"] {
        let count = tally(&world, name);
        assert_eq!((count.stopped, count.over, count.accepted), (1, 0, 0), "{name}");
    }
    assert_eq!(waits(&world), 1, "it is one change");
}

/// One accepts and one has no room: nothing is left to anybody.
fn who_accepts_leaves_nothing<S: Store>(world: World<S>) {
    give(
        &world,
        "small",
        &json!({"per_day": 1, "covers": {"scope": "shop/market", "from": ["agents/writer"]}}),
    );
    write(&world, &agent("writer"), "shop/market/a", 4);
    give(&world, "wide", &json!({}));
    write(&world, &agent("writer"), "shop/market/b", 4);
    let said = ruling(&world, "shop/market/b").unwrap();
    assert_eq!((said.accepted, said.mandate.key.as_str()), (true, "mandates/wide"));
    assert_eq!(said.also, []);
    assert_eq!((tally(&world, "small").over, tally(&world, "wide").accepted), (0, 1));
    // Both are full now, so both left it, and each counts that for its day.
    give(&world, "more", &json!({"per_day": 1, "covers": {"scope": "shop/salt", "from": ["agents"]}}));
    give(&world, "less", &json!({"per_day": 1, "covers": {"scope": "shop/salt", "from": ["agents"]}}));
    for name in ["shop/salt/a", "shop/salt/b", "shop/salt/c"] {
        write(&world, &agent("writer"), name, 4);
    }
    let said = ruling(&world, "shop/salt/c").unwrap();
    assert_eq!((said.stopped.unwrap().by, said.also.len()), (StoppedBy::Day, 1));
    assert_eq!((tally(&world, "more").over, tally(&world, "less").over), (1, 1));
    let day = block_on(world.team.today(&ana(), &SeenBy::default())).unwrap();
    let waits = |name: &str| {
        let line = day.mandates.iter().find(|line| line.mandate.as_str().ends_with(name));
        line.map(|line| line.waits)
    };
    assert_eq!((waits("more"), waits("less")), (Some(1), Some(1)), "each has a line for it");
}

/// Scenario: mandates: An accepted page moves to where agents work by it
fn an_accepted_page_comes_to_power<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    let ask = AcceptedAsk { mandate: key("mandates/tea"), since: None };
    let accepted = || block_on(world.team.accepted(&ana(), &ask)).unwrap().total;
    write(&world, &agent("writer"), "shop/market/tea", 4);
    let mut from = "shop/market/tea";
    for to in ["handbook/tea", "shop/tips/tea", "types/tea", "shop/playbooks/tea"] {
        assert_eq!((waits(&world), accepted()), (0, 1), "{from}");
        world.move_page(from, to);
        assert_eq!((waits(&world), accepted()), (1, 0), "{to}");
        let newest = world.get(to).unwrap();
        let said = block_on(world.team.rulings(&ana(), std::slice::from_ref(&newest))).unwrap();
        assert_eq!(said, [None], "{to}");
        world.move_page(to, "shop/market/back");
        from = "shop/market/back";
    }
    assert_eq!((waits(&world), accepted()), (0, 1), "it came out again");
}

/// Scenario: mandates: Two sources agree
fn a_value_that_nobody_approved_is_named<S: Store>(world: World<S>) {
    let mut market = agrees();
    market["covers"]["scope"] = "shop/market".into();
    give(&world, "market", &market);
    let says = |name: &str| ruling(&world, name).unwrap().checks[0].why.clone();
    write(&world, &agent("supplier"), "shop/supplier/tea", 4);
    write(&world, &agent("market"), "shop/market/tea", 4);
    assert!(is_accepted(&world, "shop/market/tea"));
    assert!(says("shop/market/tea").contains("which nobody approved"), "{}", says("shop/market/tea"));
    write(&world, &agent("supplier"), "shop/supplier/salt", 1);
    world.judge("shop/supplier/salt", 1, Act::Approve);
    write(&world, &ana(), "shop/supplier/oil", 2);
    for (name, value) in [("salt", 1), ("oil", 2)] {
        let name = format!("shop/market/{name}");
        write(&world, &agent("market"), &name, value);
        assert!(is_accepted(&world, &name) && !says(&name).contains("nobody"), "{}", says(&name));
    }
}

fn two_facts_of_one_commit<S: Store>(world: World<S>) {
    let mut market = agrees();
    market["covers"]["scope"] = "shop/market".into();
    give(&world, "market", &market);
    // One agent that writes both says nothing twice.
    let both = ["shop/market/tea", "shop/supplier/tea"].map(str::to_owned);
    world.push(&agent("writer"), &facts(both.into_iter())).unwrap();
    assert!(why(&world, "shop/market/tea").1.contains("comes from the same source"));
}

fn a_mandate_lasts_at_most_a_year<S: Store>(world: World<S>) {
    for (until, says) in [("2027-06-01", "at most a year"), ("2026-02-01", "is over")] {
        let refused =
            try_write(&world, &agent("writer"), "mandates/tea", proposed(terms(&json!({"until": until}))));
        assert!(refused.unwrap_err().to_string().contains(says), "{until}");
    }
    // One that was written past the team ends all the same.
    world.put("mandates/tea", proposed(terms(&json!({"until": "2036-01-01"}))));
    let judge = factkeep_team::shapes::Judge {
        key: key("mandates/tea"),
        saw: Version(1),
        act: Act::Approve,
        text: String::new(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    assert!(block_on(world.team.review(&ana(), &judge)).unwrap_err().to_string().contains("at most a year"));
}

/// Scenario: mandates: Too many corrections
fn three_corrections_stop_it<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    let names = ["shop/market/a", "shop/market/b", "shop/market/c", "shop/market/d"];
    for name in names {
        write(&world, &agent("writer"), name, 4);
    }
    // A correction is a new value of a person, a word that it is wrong, or a no.
    write(&world, &ana(), names[0], 5);
    let wrong = Fact { status: Status::Wrong, ..world.get(names[1]).unwrap().fact };
    try_write(&world, &ana(), names[1], wrong).unwrap();
    assert_eq!(tally(&world, "tea").paused, None, "two are allowed");
    world.judge(names[2], 1, Act::Refuse);
    let paused = tally(&world, "tea").paused.unwrap();
    let corrected: Vec<&Key> = paused.corrected.iter().map(|one| &one.key).collect();
    assert_eq!((paused.by, corrected), (None, vec![&key(names[0]), &key(names[1]), &key(names[2])]));
    write(&world, &agent("writer"), names[3], 5);
    assert_eq!(why(&world, names[3]).0, StoppedBy::Pause);
    // It stays so on the next day.
    world.later(DAY);
    write(&world, &agent("writer"), names[3], 6);
    assert_eq!(why(&world, names[3]).0, StoppedBy::Pause);
}

fn two_at_one_moment<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({"per_day": 20}));
    std::thread::scope(|scope| {
        for writer in 0..4 {
            let world = &world;
            scope.spawn(move || {
                for number in 0..10 {
                    write(world, &agent(&format!("w{writer}")), &format!("shop/market/{writer}-{number}"), 4);
                }
            });
        }
    });
    let counted = tally(&world, "tea");
    assert_eq!((counted.today, counted.over), (20, 20));
    assert_eq!(waits(&world), 20);
    assert!(Mandate::is_place(&key("mandates/tea")));
}

/// An agent begins to try other words for an approved page, and a mandate covers all that agents write.
fn tries_words<S: Store>(world: &World<S>) -> Key {
    give(world, "all", &json!({"covers": {"from": ["agents"]}}));
    let page = Push { artifacts: vec![made("rules/offer", None, "Write one text.")], ..nothing(None) };
    world.push(&ana(), &page).unwrap();
    world.judge("rules/offer", 1, Act::Approve);
    let ask = BeginTry {
        page: key("rules/offer"),
        saw: Version(1),
        path: None,
        edits: vec![Tried { old: "Write one text.".into(), new: "Write two texts.".into() }],
        why: "Ana often asks for a second one.".into(),
    };
    block_on(world.team.begin_try(&agent("writer"), &ask)).unwrap().key
}

/// It lies below `sys/`, and nobody approved its words.
fn no_mandate_accepts_a_suggestion<S: Store>(world: World<S>) {
    let on = tries_words(&world);
    assert!(is_a_suggestion(&on), "{on}");
    assert!(world.get(Ruling::key(&on).as_str()).is_none(), "no mandate says anything about it");
    let given = block_on(world.team.mandates(&ana())).unwrap().mandates;
    assert_eq!((given[0].accepted, given[0].stopped), (0, 0));
    // One that names their place is given to nobody, or accepts none.
    let at = "mandates/ideas";
    let ideas = json!({"covers": {"scope": "sys/suggestions", "from": ["agents"]}});
    if try_write(&world, &agent("writer"), at, proposed(terms(&ideas))).is_ok() {
        world.judge(at, 1, Act::Approve);
    }
    let withdraw = WithdrawTry { suggestion: on.clone() };
    block_on(world.team.withdraw_try(&agent("writer"), &withdraw)).unwrap();
    assert!(world.get(Ruling::key(&on).as_str()).is_none(), "also not its next version");
    assert_eq!(world.get("rules/offer").unwrap().version, Version(1), "the page stays as it is");
}

fn is_a_suggestion(key: &Key) -> bool {
    key.is_within(&Key::parse(Suggestion::SCOPE).unwrap())
}

/// Its work is an ordinary change, and a mandate looks at that and not at the words behind it. But that no person read it
/// stays true, so the words still wait until one did.
fn what_an_agent_makes_while_it_tries_words<S: Store>(world: World<S>) {
    let on = tries_words(&world);
    let writer = agent("writer");
    for number in 1..=3 {
        let name = format!("offers/{number}");
        let made = Push { artifacts: vec![made(&name, None, &format!("Text {number}"))], ..nothing(None) };
        let result = world.push(&writer, &made).unwrap().written.remove(0);
        assert!(is_accepted(&world, &name));
        let ask = NameResult { suggestion: on.clone(), result };
        block_on(world.team.name_result(&writer, &ask)).unwrap();
    }
    let yes = || {
        let now = block_on(world.team.one_try(&ana(), &on)).unwrap();
        let ask = DecideTry {
            suggestion: on.clone(),
            saw: now.what.version,
            act: TryAct::Yes,
            page_saw: Some(now.page.version),
            back: None,
            text: String::new(),
            unmoved: now.judged,
        };
        block_on(world.team.decide_try(&ana(), &ask))
    };
    yes().expect_err("a mandate accepted the results, and no person read them");
    assert_eq!(world.get("rules/offer").unwrap().version, Version(1));
    for number in 1..=3 {
        world.judge(&format!("offers/{number}"), 1, Act::Approve);
    }
    yes().unwrap();
    assert_eq!(world.get("rules/offer").unwrap().version, Version(2));
}

/// Scenario: decide-today: Everything that rests on a yes stops
fn a_yes_to_a_mandate_is_taken_back<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    world.take_back("mandates/tea", 1).unwrap();
    write(&world, &agent("writer"), "shop/market/tea", 4);
    assert!(!is_accepted(&world, "shop/market/tea"));
}

/// Scenario: decide-today: A mandate has settled changes
fn a_mandate_that_settled_something<S: Store>(world: World<S>) {
    give(&world, "tea", &json!({}));
    for name in ["shop/market/green", "shop/market/black"] {
        write(&world, &agent("writer"), name, 4);
        assert!(is_accepted(&world, name));
    }
    let last = world.last();
    let refused = world.take_back("mandates/tea", 1).unwrap_err().to_string();
    assert!(refused.contains("accepted 2 changes") && refused.contains("Stop the mandate"), "{refused}");
    assert_eq!(world.last(), last, "nothing was written");
}
