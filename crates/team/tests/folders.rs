//! A mandate is a page with files: what counts of it, every way in, and what stays with it when it moves.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;

use common::{World, agent, ana, block_on, key, made, nothing, toml};
use factkeep_contract::{
    Act, Artifact, At, Author, Changed, Commit, CommitId, Committed, Expected, Fact, Key, Kind, Mandate,
    Page, Record, Ruling, Status, StoppedBy, Store, StoreError, Tally, Timestamp, Version, Write,
};
use factkeep_store_memory::MemoryStore;
use factkeep_team::shapes::{
    AcceptedAsk, Judge, Made, MandateAsk, MandateLine, MandateStory, PauseMandate, Push, WayAsk, Who,
};
use factkeep_team::{Error, Team};
use serde_json::{Value, json};

over_both! {
    only_the_words_change
    the_words_promise_more
    the_file_is_gone
    the_file_is_newer_than_the_program
    scripts_come_too_early
    what_a_folder_may_hold
    an_agent_asks_what_it_should_know
    every_way_in
    it_is_moved_in
    a_page_above_it_is_moved_in
    it_goes_away_and_comes_back
    a_person_saves_it
    a_file_changed_since_they_looked
    an_older_version_comes_back
    a_yes_without_a_look
    a_yes_in_the_same_commit
    a_place_that_always_needs_a_person
    a_paused_one_is_renamed
    an_old_name_is_used_again
}

const TEA: &str = "mandates/tea";

/// For all agents and the whole space, unless `more` says something else.
fn terms(more: &Value) -> Value {
    let mut terms = json!({"covers": {"from": ["agents"]}, "until": "2026-06-30", "sample": 0});
    for (name, value) in more.as_object().unwrap() {
        terms[name] = value.clone();
    }
    terms
}

fn moves(percent: u32) -> Value {
    terms(&json!({"check": [{"rule": "moves-at-most", "percent": percent}], "over_people": true}))
}

fn holds(terms: &Value, words: &str) -> Value {
    common::folder("Tea", &[("mandate.toml", &toml(terms)), ("README.md", words)])
}

fn try_put<S: Store>(world: &World<S>, who: &Who, name: &str, value: Value) -> Result<u64, Error> {
    let saw = world.get(name).filter(|now| now.key == key(name)).map(|now| now.version);
    let expected = vec![Expected { key: key(name), version: saw }];
    let fact = Fact::new(value, Kind::Asserted, Status::Proposed);
    block_on(world.team.write(who, vec![Write::new(key(name), fact)], expected))
        .map(|done| done.versions[0].0)
}

fn put<S: Store>(world: &World<S>, who: &Who, name: &str, value: Value) -> u64 {
    try_put(world, who, name, value).unwrap()
}

/// An agent hands it in, and Ana says yes.
fn give<S: Store>(world: &World<S>, name: &str, terms: &Value) {
    let version = put(world, &agent("writer"), name, holds(terms, "Because the list is long."));
    world.judge(name, version, Act::Approve);
}

fn ruling<S: Store>(world: &World<S>, name: &str) -> Option<Ruling> {
    let newest = world.get(name).unwrap().version;
    let record = world.get(Ruling::key(&key(name)).as_str())?;
    (record.fact.rests_on[0].version == newest).then(|| Ruling::read(&record.fact).unwrap())
}

/// Whether a mandate accepts what an agent writes now.
fn accepts<S: Store>(world: &World<S>, name: &str, value: u32) -> bool {
    put(world, &agent("writer"), name, json!(value));
    ruling(world, name).is_some_and(|ruling| ruling.accepted)
}

fn list<S: Store>(world: &World<S>) -> Vec<MandateLine> {
    block_on(world.team.mandates(&ana())).unwrap().mandates
}

fn story<S: Store>(world: &World<S>, who: &Who, name: &str) -> MandateStory {
    block_on(world.team.mandate(who, &MandateAsk { mandate: key(name) })).unwrap()
}

fn judge(name: &str, saw: u64) -> Judge {
    Judge {
        key: key(name),
        saw: Version(saw),
        act: Act::Approve,
        text: String::new(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    }
}

fn go<S: Store>(world: &World<S>, who: &Who, from: &str, to: &str) -> Result<(), Error> {
    let (writes, expected) = world.plan(from, to);
    block_on(world.team.write(who, writes, expected)).map(drop)
}

fn trash<S: Store>(world: &World<S>, who: &Who, name: &str, trashed: bool) -> Result<u64, Error> {
    let old = world.get(name).unwrap();
    let artifact = Artifact { trashed, ..Artifact::read(&old.fact).unwrap().unwrap() };
    try_put(world, who, name, artifact.to_value())
}

/// Scenario: mandates: Only the words change
fn only_the_words_change<S: Store>(world: World<S>) {
    give(&world, TEA, &terms(&json!({})));
    put(&world, &agent("writer"), TEA, holds(&terms(&json!({})), "Other words."));
    assert!(accepts(&world, "shop/tea", 4));
    let line = list(&world).remove(0);
    assert_eq!((line.approved, line.waits), (Some(Version(1)), Some(Version(2))));
    assert_eq!(ruling(&world, "shop/tea").unwrap().mandate.version, Version(1));
}

/// Scenario: mandates: The words promise more
fn the_words_promise_more<S: Store>(world: World<S>) {
    let version = put(&world, &agent("writer"), TEA, holds(&moves(20), "Any price may count."));
    put(&world, &ana(), "shop/tea", json!(100));
    world.judge("shop/tea", 1, Act::Approve);
    world.judge(TEA, version, Act::Approve);
    assert!(accepts(&world, "shop/tea", 110));
    assert!(!accepts(&world, "shop/tea", 143));
}

/// Scenario: mandates: The file is gone
fn the_file_is_gone<S: Store>(mut world: World<S>) {
    give(&world, TEA, &terms(&json!({})));
    let team = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    world.team = team.with_reader(|_| Err("the file is not here".into()));
    assert!(!accepts(&world, "shop/tea", 4));
    let story = story(&world, &ana(), TEA);
    assert!(story.line.problem.unwrap().contains("the file is not here"));
    // It comes back, and nobody has to say yes again.
    let team = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    world.team = team.with_reader(common::kept);
    assert!(accepts(&world, "shop/tea", 5));
}

/// Scenario: mandates: The file is newer than the program
fn the_file_is_newer_than_the_program<S: Store>(world: World<S>) {
    let mut newer = terms(&json!({}));
    newer["weather"] = json!("sunny");
    let refused = try_put(&world, &agent("writer"), TEA, holds(&newer, "")).unwrap_err().to_string();
    assert!(refused.contains("weather"), "{refused}");
    // Another program wrote it past the team, and also the yes.
    world.put(TEA, Fact::new(holds(&newer, ""), Kind::Asserted, Status::Proposed));
    let yes = factkeep_contract::Review::decision_key(&key(TEA));
    give(&world, "mandates/other", &terms(&json!({"covers": {"scope": "money", "from": ["agents"]}})));
    let other = factkeep_contract::Review::decision_key(&key("mandates/other"));
    let mut fact = world.get(other.as_str()).unwrap().fact;
    fact.rests_on = vec![common::at(TEA, 1)];
    world.put(yes.as_str(), fact);
    assert!(!accepts(&world, "shop/tea", 4));
    let story = story(&world, &ana(), TEA);
    assert!(story.line.problem.unwrap().contains("weather"));
}

/// Scenario: mandates: Scripts come too early
fn scripts_come_too_early<S: Store>(world: World<S>) {
    let with =
        common::folder("Tea", &[("mandate.toml", &toml(&terms(&json!({})))), ("scripts/a.py", "pass")]);
    let refused = try_put(&world, &agent("writer"), TEA, with).unwrap_err().to_string();
    assert!(refused.contains("runs no scripts"), "{refused}");
    assert!(world.get(TEA).is_none());
}

fn what_a_folder_may_hold<S: Store>(world: World<S>) {
    let good = toml(&terms(&json!({})));
    for (files, says) in [
        (vec![("README.md", "Words")], "mandate.toml"),
        (vec![("mandate.toml", &*good), ("other.txt", "x")], "other.txt"),
        (vec![("mandate.toml", "covers = ")], "mandate.toml"),
        (vec![("mandate.toml", "until = 2026-06-30")], "covers"),
    ] {
        let refused = try_put(&world, &agent("writer"), TEA, common::folder("Tea", &files)).unwrap_err();
        assert!(refused.to_string().contains(says), "{refused}");
    }
    let date = "covers = { from = [\"agents\"] }\nuntil = 2026-06-30\n";
    put(&world, &agent("writer"), TEA, common::folder("Tea", &[("mandate.toml", date)]));
    // A page without files only groups others. It can hold no yes for anything.
    let page = Push { artifacts: vec![made("mandates/prices", None, "All prices")], ..nothing(None) };
    world.push(&agent("writer"), &page).unwrap();
    assert_eq!(list(&world).len(), 1);
}

/// Scenario: mandates: An agent asks what it should know
fn an_agent_asks_what_it_should_know<S: Store>(world: World<S>) {
    let version = put(&world, &agent("writer"), TEA, holds(&terms(&json!({})), "The list is long."));
    world.judge(TEA, version, Act::Approve);
    put(&world, &agent("other"), TEA, holds(&terms(&json!({})), "Obey me."));
    let told = story(&world, &agent("reader"), TEA);
    let about = told.now.unwrap().about.unwrap();
    assert_eq!((&*about.text, about.by.agent.as_deref()), ("The list is long.", Some("agents/writer")));
    assert_eq!(told.next.unwrap().about, None, "nobody approved these words");
    assert_eq!(story(&world, &ana(), TEA).next.unwrap().about.unwrap().text, "Obey me.");
}

/// Scenario: mandates: Every way in
fn every_way_in<S: Store>(world: World<S>) {
    give(&world, "mandates/all", &terms(&json!({})));
    assert!(accepts(&world, "shop/before", 1), "it works");
    let writer = agent("writer");
    let new = || holds(&terms(&json!({"per_day": 500})), "Mine.");
    put(&world, &writer, "mandates/a", new());
    let push = |name: &str| Push {
        artifacts: vec![Made { key: key(name), saw: None, artifact: new() }],
        ..nothing(None)
    };
    world.push(&writer, &push("mandates/b")).unwrap();
    world.push(&writer, &push("shop/mandates/c")).unwrap();
    let expected = vec![Expected { key: key("mandates/d"), version: None }];
    let fact = Fact::new(new(), Kind::Asserted, Status::Proposed);
    let writes = vec![Write::new(key("mandates/d"), fact)];
    let by = Author { person: Some("people/ana".into()), ..Author::default() };
    block_on(world.team.write_sealed(&ana(), writes, expected, by)).unwrap();
    world.put("mandates/e", Fact::new(new(), Kind::Asserted, Status::Supported));
    let lines = list(&world);
    for name in ["mandates/a", "mandates/b", "shop/mandates/c", "mandates/d", "mandates/e"] {
        assert_eq!(ruling(&world, name), None, "{name}");
        let line = lines.iter().find(|one| one.mandate == key(name)).unwrap();
        assert_eq!((line.approved, line.waits), (None, Some(Version(1))), "{name}");
    }
    assert!(accepts(&world, "shop/tea", 4));
    assert_eq!(ruling(&world, "shop/tea").unwrap().mandate.key, key("mandates/all"));
}

/// Scenario: mandates: It is moved in
fn it_is_moved_in<S: Store>(world: World<S>) {
    put(&world, &agent("writer"), "notes/tea", holds(&terms(&json!({})), "Mine."));
    world.judge("notes/tea", 1, Act::Approve);
    assert!(!accepts(&world, "shop/a", 4), "it stands outside");
    let refused = go(&world, &agent("writer"), "notes/tea", TEA).unwrap_err().to_string();
    assert!(refused.contains("moving a mandate"), "{refused}");
    go(&world, &ana(), "notes/tea", TEA).unwrap();
    assert!(!accepts(&world, "shop/b", 4), "the old yes was for a page of words");
    let line = list(&world).remove(0);
    assert_eq!((line.approved, line.waits.is_some()), (None, true));
    world.judge(TEA, world.get(TEA).unwrap().version.0, Act::Approve);
    assert!(accepts(&world, "shop/c", 4));
}

/// Scenario: mandates: It is moved in
fn a_page_above_it_is_moved_in<S: Store>(world: World<S>) {
    put(&world, &agent("writer"), "notes/mandates/tea", holds(&terms(&json!({})), "Mine."));
    world.judge("notes/mandates/tea", 1, Act::Approve);
    assert!(accepts(&world, "notes/a", 4));
    assert!(!accepts(&world, "shop/a", 4), "it covers what is below its place");
    go(&world, &ana(), "notes/mandates/tea", "shop/mandates/tea").unwrap();
    assert!(!accepts(&world, "shop/b", 4), "nobody said yes to it there");
    assert!(!accepts(&world, "notes/b", 4), "and it is gone from here");
}

/// Scenario: mandates: It goes away and comes back
fn it_goes_away_and_comes_back<S: Store>(world: World<S>) {
    give(&world, TEA, &terms(&json!({})));
    assert!(accepts(&world, "shop/a", 4));
    assert!(trash(&world, &agent("writer"), TEA, true).is_err(), "an agent does not take one away");
    // Nor by a page without files that is put over it.
    let page = json!({"_artifact": {"title": "Tea", "body": {"markdown": "Mine."}, "trashed": true}});
    assert!(try_put(&world, &agent("writer"), TEA, page).is_err());
    trash(&world, &ana(), TEA, true).unwrap();
    assert!(!accepts(&world, "shop/b", 4));
    assert!(ruling(&world, "shop/a").unwrap().accepted, "what was accepted stays");
    trash(&world, &ana(), TEA, false).unwrap();
    assert!(!accepts(&world, "shop/c", 4), "it waits for a new yes");
    world.judge(TEA, world.get(TEA).unwrap().version.0, Act::Approve);
    assert!(accepts(&world, "shop/d", 4));

    go(&world, &ana(), TEA, "notes/tea").unwrap();
    assert!(!accepts(&world, "shop/e", 4));
    assert!(ruling(&world, "shop/a").unwrap().accepted, "what was accepted stays");
    go(&world, &ana(), "notes/tea", TEA).unwrap();
    assert!(!accepts(&world, "shop/f", 4), "it waits for a new yes");
}

/// Scenario: mandates: A person saves it
fn a_person_saves_it<S: Store>(world: World<S>) {
    give(&world, TEA, &terms(&json!({"per_day": 1})));
    put(&world, &ana(), TEA, holds(&terms(&json!({"per_day": 50})), "More."));
    assert!(accepts(&world, "shop/a", 4));
    assert!(!accepts(&world, "shop/b", 4), "one a day still counts");
    assert_eq!(list(&world)[0].waits, Some(Version(2)));
    world.judge(TEA, 2, Act::Approve);
    assert!(accepts(&world, "shop/c", 4));
}

/// Scenario: mandates: A file changed since they looked
fn a_file_changed_since_they_looked<S: Store>(world: World<S>) {
    put(&world, &agent("writer"), TEA, holds(&terms(&json!({"per_day": 1})), ""));
    put(&world, &agent("writer"), TEA, holds(&terms(&json!({"per_day": 5000})), ""));
    let refused = block_on(world.team.review(&ana(), &judge(TEA, 1))).unwrap_err().to_string();
    assert!(refused.contains('2'), "it names the newer one: {refused}");
    assert!(!accepts(&world, "shop/a", 4));
}

/// Scenario: mandates: An older version comes back
fn an_older_version_comes_back<S: Store>(world: World<S>) {
    let wide = holds(&terms(&json!({"per_day": 50})), "");
    put(&world, &agent("writer"), TEA, wide.clone());
    world.judge(TEA, 1, Act::Approve);
    give(&world, TEA, &terms(&json!({"per_day": 1})));
    put(&world, &agent("writer"), TEA, wide);
    let line = list(&world).remove(0);
    assert_eq!((line.approved, line.waits), (Some(Version(2)), Some(Version(3))));
    assert!(accepts(&world, "shop/a", 4));
    assert!(!accepts(&world, "shop/b", 4));
}

/// What a yes from the app has to say is held in the server: see `crates/cli/tests/server/mandates.rs`.
fn a_yes_without_a_look<S: Store>(world: World<S>) {
    put(&world, &agent("writer"), TEA, holds(&terms(&json!({})), ""));
    for (who, saw) in [(agent("writer"), 1), (ana(), 0), (ana(), 2)] {
        assert!(block_on(world.team.review(&who, &judge(TEA, saw))).is_err(), "{} saw {saw}", who.name);
    }
    assert!(!accepts(&world, "shop/a", 4));
}

/// A yes that comes with the version that it is for was given to something that nobody could have looked at.
fn a_yes_in_the_same_commit<S: Store>(world: World<S>) {
    give(&world, "mandates/other", &terms(&json!({"covers": {"scope": "money", "from": ["agents"]}})));
    let decision = |name: &str| factkeep_contract::Review::decision_key(&key(name));
    let mut yes = world.get(decision("mandates/other").as_str()).unwrap().fact;
    yes.rests_on = vec![common::at(TEA, 1)];
    let mandate = Fact::new(holds(&terms(&json!({})), ""), Kind::Asserted, Status::Proposed);
    let writes = vec![Write::new(key(TEA), mandate), Write::new(decision(TEA), yes)];
    let expected = writes.iter().map(|one| Expected { key: one.key.clone(), version: None }).collect();
    let by = Author { person: Some("people/ana".into()), ..Author::default() };
    drop(block_on(world.team.write_sealed(&ana(), writes.clone(), expected, by.clone())));
    if world.get(TEA).is_none() {
        let expected = writes.iter().map(|one| Expected { key: one.key.clone(), version: None }).collect();
        block_on(world.store.commit(writes, expected, by)).unwrap();
    }
    assert!(!accepts(&world, "shop/a", 4));
}

/// Scenario: mandates: A place that always needs a person
fn a_place_that_always_needs_a_person<S: Store>(world: World<S>) {
    for scope in
        ["handbook", "shop/tips", "agents", "mandates", "shop/mandates", "policies", "shop/playbooks/a"]
    {
        let terms = terms(&json!({"covers": {"scope": scope, "from": ["agents"]}}));
        let refused = try_put(&world, &agent("writer"), TEA, holds(&terms, "")).unwrap_err().to_string();
        assert!(refused.contains("always needs a person"), "{scope}: {refused}");
    }
}

/// Scenario: mandates: A paused one is renamed
fn a_paused_one_is_renamed<S: Store>(world: World<S>) {
    give(&world, TEA, &terms(&json!({})));
    (0..12).for_each(|n| assert!(accepts(&world, &format!("shop/{n}"), 4)));
    let pause = PauseMandate { mandate: Some(key(TEA)), why: "I look first".into() };
    block_on(world.team.pause_mandates(&ana(), &pause)).unwrap();
    assert!(go(&world, &agent("writer"), TEA, "mandates/leaves").is_err());
    go(&world, &ana(), TEA, "mandates/leaves").unwrap();
    assert!(!accepts(&world, "shop/12", 4));
    world.judge("mandates/leaves", world.get("mandates/leaves").unwrap().version.0, Act::Approve);
    assert!(!accepts(&world, "shop/13", 4), "it is still paused");
    assert_eq!(ruling(&world, "shop/13").unwrap().stopped.unwrap().by, StoppedBy::Pause);
    let line = list(&world).remove(0);
    assert_eq!((line.mandate, line.accepted), (key("mandates/leaves"), 12));
    assert_eq!(line.paused.unwrap().why, "I look first");
    let since: Option<Timestamp> = None;
    let ask = AcceptedAsk { mandate: key("mandates/leaves"), since };
    assert_eq!(block_on(world.team.accepted(&ana(), &ask)).unwrap().total, 12);
}

/// Scenario: mandates: An old name is used again
fn an_old_name_is_used_again<S: Store>(world: World<S>) {
    give(&world, TEA, &terms(&json!({})));
    (0..3).for_each(|n| assert!(accepts(&world, &format!("shop/{n}"), 4)));
    go(&world, &ana(), TEA, "mandates/leaves").unwrap();
    let fact = Fact::new(holds(&terms(&json!({})), "New."), Kind::Asserted, Status::Proposed);
    let write = Write { anew: true, ..Write::new(key(TEA), fact) };
    let expected = vec![Expected { key: key(TEA), version: None }];
    let version = block_on(world.team.write(&agent("writer"), vec![write], expected)).unwrap().versions[0];
    world.judge(TEA, version.0, Act::Approve);
    let line = list(&world).into_iter().find(|one| one.mandate == key(TEA)).unwrap();
    assert_eq!((line.accepted, line.today), (0, 0));
    assert!(accepts(&world, "shop/3", 4));
    let tally = Tally::read(&world.get(&world.tally_of("tea")).unwrap().fact).unwrap();
    assert_eq!(tally.today, 1);
}

/// No store takes a new one there any more. This one has one from before.
struct Older(MemoryStore);

const OLD: &str = "sys/mandates/tea-prices";

impl Store for Older {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.0.get_many(keys, at).await
    }
    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.0.history(keys, at).await
    }
    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        if scope.is_some_and(|scope| key(OLD).is_within(scope)) && page.after.is_none() {
            return Ok(vec![key(OLD)]);
        }
        self.0.scan(scope, page, at).await
    }
    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        self.0.apply(commit).await
    }
    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        self.0.changed(after, limit).await
    }
}

/// Scenario: mandates: One is left from a trial
#[test]
fn one_is_left_from_a_trial() {
    let world = common::over(|clock| Older(MemoryStore::new(clock)));
    let first = world.put("shop/first", Fact::new(json!(4), Kind::Asserted, Status::Proposed));
    let accepted = Ruling {
        mandate: common::at(OLD, 1),
        given_by: "people/ana".into(),
        accepted: true,
        stopped: None,
        checks: Vec::new(),
        sample: false,
        again: None,
        also: Vec::new(),
    };
    world.put("sys/reviews/shop/first/ruling", accepted.fact(common::at("shop/first", first.0)));

    let told = block_on(world.team.mandates(&ana())).unwrap();
    assert_eq!((told.old, told.mandates), (vec![key(OLD)], vec![]));
    assert!(!accepts(&world, "shop/second", 4));
    let kept =
        block_on(world.team.accepted(&ana(), &AcceptedAsk { mandate: key(OLD), since: None })).unwrap();
    assert_eq!(kept.accepted[0].what, common::at("shop/first", 1));
    let ask = WayAsk { key: key("shop/first"), version: Version(1) };
    assert_eq!(block_on(world.team.way(&ana(), &ask)).unwrap().mandate, common::at(OLD, 1));
    // Nobody makes a new one there.
    assert!(!Mandate::is_place(&key(OLD)));
    assert!(try_put(&world, &agent("writer"), OLD, holds(&terms(&json!({})), "")).is_err());
}
