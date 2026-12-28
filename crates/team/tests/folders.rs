//! A mandate is a page with files: what counts of it, every way in, and what stays with it when it moves.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use common::{World, agent, ana, block_on, key, made, nothing, toml};
use factkeep_contract::{
    Act, Artifact, At, Author, Changed, Commit, CommitId, Committed, Expected, Fact, Key, Kind, Mandate,
    Page, Record, Ruling, Status, StoppedBy, Store, StoreError, Tally, Timestamp, Version, Word, Write,
};
use factkeep_store_memory::MemoryStore;
use factkeep_team::files::Hash;
use factkeep_team::shapes::{
    AcceptedAsk, Judge, Made, MandateAsk, MandateLine, MandateStory, PauseMandate, Push, ResumeMandate,
    TryMandate, UndoMandate, WayAsk, Who,
};
use factkeep_team::{Error, Team, mandate_from};
use serde_json::{Value, json};

over_both! {
    a_no_and_then_a_yes
    it_moves_away_and_back
    it_moves_and_gets_its_yes_there
    it_is_wrong_and_then_right_again
    its_last_day_moves_on
    it_was_paused_and_goes_on
    it_stops_with_the_right_of_who_gave_it
    the_right_comes_back_and_the_mandate_waits
    another_person_says_yes_to_it
    who_gave_the_inner_one_may_no_longer_approve
    nobody_can_tell_who_may_approve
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
    a_page_above_it_goes_away_and_comes_back
    an_agent_moves_a_page_above_it
    a_person_saves_it
    a_file_changed_since_they_looked
    an_older_version_comes_back
    a_yes_without_a_look
    a_yes_in_the_same_commit
    a_place_that_always_needs_a_person
    a_paused_one_is_renamed
    an_old_name_is_used_again
    tea_is_stricter
    the_inner_one_allows_more
    the_outer_one_covers_less
    the_outer_one_is_paused
    the_inner_one_is_paused
    the_inner_one_waits_for_its_yes
    the_yes_to_the_inner_one_is_taken_back
    the_last_day_of_the_inner_one_is_over
    the_file_of_the_inner_one_is_damaged
    the_day_is_full_outside
    an_inner_one_is_taken_away
    two_inner_ones_after_the_outer_one
    what_both_accepted_goes_back_from_each
    at_most_four_deep
    one_is_tried_where_it_would_stand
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

/// Scenario: mandates: There is no server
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

/// The trash takes one page and nothing below it. So a mandate below stays where it is, with its yes, whoever does it.
fn a_page_above_it_goes_away_and_comes_back<S: Store>(world: World<S>) {
    let above = ["notes", "notes/mandates"];
    for page in above {
        let page_there = json!({"_artifact": {"title": "Above", "body": {"markdown": "All about tea."}}});
        put(&world, &agent("writer"), page, page_there);
    }
    let tea = "notes/mandates/tea";
    give(&world, tea, &terms(&json!({})));
    let before = world.get(tea).unwrap().version;
    for (round, who) in [agent("writer"), ana()].into_iter().enumerate() {
        for (at, page) in above.into_iter().enumerate() {
            for (step, is_away) in [("x", true), ("y", false)] {
                trash(&world, &who, page, is_away).unwrap();
                let price = format!("notes/{step}{round}{at}");
                assert!(accepts(&world, &price, 4), "the mandate below did not go along with {page}");
            }
        }
    }
    assert_eq!(world.get(tea).unwrap().version, before, "nothing was written there");
}

/// A move takes along what the caller names, and each of them is asked about.
fn an_agent_moves_a_page_above_it<S: Store>(world: World<S>) {
    let page = json!({"_artifact": {"title": "Notes", "body": {"markdown": "All about tea."}}});
    put(&world, &agent("writer"), "notes", page);
    let tea = "notes/mandates/tea";
    give(&world, tea, &terms(&json!({})));
    let (mut writes, mut expected) = world.plan("notes", "shop");
    let (more, seen) = world.plan(tea, "shop/mandates/tea");
    writes.extend(more);
    expected.extend(seen);
    let refused = block_on(world.team.write(&agent("writer"), writes, expected)).unwrap_err().to_string();
    assert!(refused.contains(tea) && refused.contains("person"), "{refused}");
    assert!(accepts(&world, "notes/a", 4), "all stays as it was");
    // Without the mandate the page may go, and the mandate stays at its address and with its yes.
    go(&world, &agent("writer"), "notes", "shop").unwrap();
    assert!(accepts(&world, "notes/b", 4));
    assert!(!accepts(&world, "shop/a", 4));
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
        around: Vec::new(),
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

const PRICES: &str = "mandates/prices";
const INNER: &str = "mandates/prices/tea";

/// For what is below this place.
fn below(scope: &str, more: &Value) -> Value {
    let mut terms = terms(more);
    terms["covers"]["scope"] = json!(scope);
    terms
}

fn at_most(scope: &str, percent: u32) -> Value {
    let check = json!({"check": [{"rule": "moves-at-most", "percent": percent}], "over_people": true});
    below(scope, &check)
}

/// Why it waits: which mandate says so, what kind of reason, and the words.
fn waits<S: Store>(world: &World<S>, name: &str, value: u32) -> (String, StoppedBy, String) {
    assert!(!accepts(world, name, value));
    let ruling = ruling(world, name).unwrap();
    let stopped = ruling.stopped.unwrap();
    (ruling.mandate.key.to_string(), stopped.by, stopped.why)
}

/// What the words of a page say, without what a place is called.
fn plain(words: &[Word]) -> String {
    let one = |word: &Word| match word {
        Word::Text(text) | Word::Day(text) => text.clone(),
        Word::Place(key) => key.to_string(),
    };
    words.iter().map(one).collect()
}

/// Scenario: mandates: Tea is stricter
fn tea_is_stricter<S: Store>(world: World<S>) {
    give(&world, PRICES, &at_most("shop", 20));
    give(&world, INNER, &at_most("shop/tea", 5));
    for name in ["shop/coffee/a", "shop/tea/a"] {
        put(&world, &ana(), name, json!(100));
        world.judge(name, 1, Act::Approve);
    }
    assert!(accepts(&world, "shop/coffee/a", 110));
    let (by, kind, why) = waits(&world, "shop/tea/a", 110);
    assert_eq!((by.as_str(), kind), (INNER, StoppedBy::Check));
    assert!(why.contains("5 percent"), "{why}");
    assert!(accepts(&world, "shop/tea/a", 104));

    let said = ruling(&world, "shop/tea/a").unwrap();
    assert_eq!((said.mandate, said.around), (common::at(INNER, 1), vec![common::at(PRICES, 1)]));
    assert_eq!(said.checks.len(), 2, "each says what it looked at");
    let lines = list(&world);
    let accepted: Vec<_> =
        lines.iter().map(|line| (line.mandate.as_str(), line.accepted, line.today)).collect();
    assert_eq!(accepted, [(PRICES, 2, 2), (INNER, 1, 1)], "each counts what it let through");
    assert_eq!((&*lines[0].around, &*lines[1].around), (&[][..], &[key(PRICES)][..]));
}

/// Scenario: mandates: The inner one allows more
fn the_inner_one_allows_more<S: Store>(world: World<S>) {
    give(&world, PRICES, &at_most("shop", 20));
    give(&world, INNER, &at_most("shop/tea", 50));
    put(&world, &ana(), "shop/tea/a", json!(100));
    world.judge("shop/tea/a", 1, Act::Approve);
    let (by, kind, why) = waits(&world, "shop/tea/a", 130);
    assert_eq!((by.as_str(), kind), (PRICES, StoppedBy::Check));
    assert!(why.contains("20 percent"), "{why}");
}

/// Scenario: mandates: The outer one covers less
fn the_outer_one_covers_less<S: Store>(world: World<S>) {
    give(&world, PRICES, &below("shop/market", &json!({})));
    give(&world, INNER, &below("shop/stock", &json!({})));
    let (by, kind, why) = waits(&world, "shop/stock/tea", 4);
    assert_eq!((by.as_str(), kind), (INNER, StoppedBy::Nested));
    assert!(why.contains("prices") && why.contains("does not cover"), "{why}");
    let held = plain(&story(&world, &ana(), INNER).line.held);
    assert!(held.contains(PRICES) && held.contains("does not cover"), "{held}");
    assert!(list(&world)[0].held.is_empty(), "nothing is wrong with the outer one");
    assert!(accepts(&world, "shop/market/tea", 4));
}

/// Scenario: mandates: The outer one is paused
fn the_outer_one_is_paused<S: Store>(world: World<S>) {
    give(&world, PRICES, &below("shop", &json!({})));
    give(&world, INNER, &below("shop/tea", &json!({})));
    let pause = PauseMandate { mandate: Some(key(PRICES)), why: String::new() };
    let told = block_on(world.team.pause_mandates(&ana(), &pause)).unwrap().mandates;
    assert!(told[1].paused.is_none() && plain(&told[1].held).contains("paused"), "{told:?}");
    for name in ["shop/tea/a", "shop/cups"] {
        let (by, kind, _) = waits(&world, name, 4);
        assert_eq!((by.as_str(), kind), (PRICES, StoppedBy::Pause));
    }
    block_on(world.team.resume_mandate(&ana(), &ResumeMandate { mandate: key(PRICES) })).unwrap();
    assert!(accepts(&world, "shop/tea/a", 5));
}

/// Scenario: mandates: The inner one is paused
fn the_inner_one_is_paused<S: Store>(world: World<S>) {
    give(&world, PRICES, &below("shop", &json!({})));
    give(&world, INNER, &below("shop/tea", &json!({})));
    let pause = PauseMandate { mandate: Some(key(INNER)), why: String::new() };
    block_on(world.team.pause_mandates(&ana(), &pause)).unwrap();
    let (by, kind, _) = waits(&world, "shop/tea/a", 4);
    assert_eq!((by.as_str(), kind), (INNER, StoppedBy::Pause));
    assert!(accepts(&world, "shop/cups", 4), "it is about tea only");
}

/// Scenario: mandates: The inner one waits for its yes
fn the_inner_one_waits_for_its_yes<S: Store>(world: World<S>) {
    give(&world, PRICES, &below("shop", &json!({})));
    let inner = below("shop/tea", &json!({"per_day": 1}));
    put(&world, &agent("writer"), INNER, holds(&inner, "Few."));
    assert!(accepts(&world, "shop/tea/a", 4) && accepts(&world, "shop/tea/b", 4));
    assert_eq!(ruling(&world, "shop/tea/b").unwrap().mandate, common::at(PRICES, 1));
    let line = story(&world, &ana(), INNER).line;
    assert_eq!((line.approved, line.around), (None, vec![key(PRICES)]), "a yes to it is no yes to more");
}

/// Scenario: mandates: The yes to the inner one is taken back
fn the_yes_to_the_inner_one_is_taken_back<S: Store>(world: World<S>) {
    give(&world, PRICES, &below("shop", &json!({})));
    give(&world, INNER, &below("shop/tea", &json!({"per_day": 1})));
    assert!(accepts(&world, "shop/tea/a", 4) && !accepts(&world, "shop/tea/b", 4));
    let without = plain(&story(&world, &ana(), INNER).line.without);
    assert!(without.contains(PRICES) && without.contains("decides alone"), "{without}");
    world.judge(INNER, 1, Act::Refuse);
    assert!(accepts(&world, "shop/tea/c", 4));
    assert_eq!(ruling(&world, "shop/tea/c").unwrap().mandate, common::at(PRICES, 1));
    let without = plain(&story(&world, &ana(), PRICES).line.without);
    assert_eq!(without, "", "nothing takes its place");
}

/// Scenario: mandates: The last day of the inner one is over
fn the_last_day_of_the_inner_one_is_over<S: Store>(world: World<S>) {
    give(&world, PRICES, &below("shop", &json!({})));
    give(&world, INNER, &below("shop/tea", &json!({"until": "2026-03-01"})));
    assert!(accepts(&world, "shop/tea/a", 4));
    world.later(24 * 60);
    let (by, kind, why) = waits(&world, "shop/tea/b", 4);
    assert_eq!((by.as_str(), kind), (INNER, StoppedBy::End));
    assert!(why.contains("prices/tea"), "{why}");
}

/// Scenario: mandates: The file of the inner one is damaged
fn the_file_of_the_inner_one_is_damaged<S: Store>(mut world: World<S>) {
    let inner = toml(&below("shop/tea", &json!({"per_day": 7})));
    give(&world, PRICES, &below("shop", &json!({})));
    give(&world, INNER, &below("shop/tea", &json!({"per_day": 7})));
    let team = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    world.team = team.with_reader(move |sha256| {
        let is_it = sha256 == Hash::of(inner.as_bytes()).to_string();
        if is_it { Ok(b"until = ".to_vec()) } else { common::kept(sha256) }
    });
    // Nobody can tell what it is about, so it holds all that the outer one covers.
    for name in ["shop/tea/a", "shop/cups"] {
        let (by, kind, why) = waits(&world, name, 4);
        assert_eq!((by.as_str(), kind), (PRICES, StoppedBy::Nested));
        assert!(why.contains("prices/tea") && why.contains("cannot be read"), "{why}");
    }
    assert!(story(&world, &ana(), INNER).line.problem.is_some());
    let held = plain(&story(&world, &ana(), PRICES).line.held);
    assert!(held.contains(INNER) && held.contains("cannot be read"), "{held}");
}

/// Scenario: mandates: The day is full outside
fn the_day_is_full_outside<S: Store>(world: World<S>) {
    give(&world, PRICES, &below("shop", &json!({"per_day": 10})));
    give(&world, INNER, &below("shop/tea", &json!({"per_day": 10})));
    give(&world, "mandates/prices/cups", &below("shop/cups", &json!({"per_day": 10})));
    let mut accepted = 0;
    for name in ["shop/tea", "shop/cups"] {
        accepted += (0..8).filter(|one| accepts(&world, &format!("{name}/{one}"), 4)).count();
    }
    assert_eq!(accepted, 10);
    let counts: Vec<_> = list(&world).iter().map(|line| line.today).collect();
    assert_eq!(counts, [10, 2, 8]);
}

/// What the outer one held together are trees of their own once it is gone, and its page says so before.
fn two_inner_ones_after_the_outer_one<S: Store>(world: World<S>) {
    let (open, strict, deeper) = ("mandates/prices/open", "mandates/prices/strict", "mandates/prices/open/a");
    give(&world, PRICES, &below("shop", &json!({})));
    give(&world, open, &below("shop/tea", &json!({})));
    give(&world, strict, &below("shop/tea", &json!({"per_day": 1})));
    give(&world, deeper, &below("shop/tea/a", &json!({})));
    assert!(accepts(&world, "shop/tea/b", 4) && !accepts(&world, "shop/tea/c", 4), "both must say yes");
    let without = plain(&story(&world, &ana(), PRICES).line.without);
    assert!(without.contains(open) && without.contains(strict), "{without}");
    assert!(!without.contains(deeper), "the one around it still holds it: {without}");
    assert!(without.contains("the yes of one is then enough") && !without.contains("alone"), "{without}");
    trash(&world, &ana(), PRICES, true).unwrap();
    assert!(accepts(&world, "shop/tea/d", 4), "one yes is enough");
}

/// Scenario: mandates: An inner one is taken away
fn an_inner_one_is_taken_away<S: Store>(world: World<S>) {
    give(&world, PRICES, &below("shop", &json!({})));
    give(&world, INNER, &below("shop/tea", &json!({"per_day": 1})));
    assert!(accepts(&world, "shop/tea/a", 4) && !accepts(&world, "shop/tea/b", 4));
    let without = plain(&story(&world, &ana(), INNER).line.without);
    assert!(without.contains(PRICES) && without.contains("decides alone"), "{without}");
    let without = plain(&story(&world, &ana(), PRICES).line.without);
    assert!(without.contains(INNER) && without.contains("decides alone"), "{without}");
    for to in ["mandates/tea", "notes/tea", "shop/mandates/tea"] {
        assert!(go(&world, &agent("writer"), INNER, to).is_err(), "{to}");
        assert!(go(&world, &agent("writer"), PRICES, to).is_err(), "{to}");
    }
    assert!(trash(&world, &agent("writer"), INNER, true).is_err());
    assert!(!accepts(&world, "shop/tea/c", 4), "it still holds");
    trash(&world, &ana(), INNER, true).unwrap();
    assert!(accepts(&world, "shop/tea/d", 4));
}

/// What two accepted together is taken back from whichever a person looks at.
fn what_both_accepted_goes_back_from_each<S: Store>(world: World<S>) {
    give(&world, PRICES, &below("shop", &json!({})));
    give(&world, INNER, &below("shop/tea", &json!({})));
    assert!(accepts(&world, "shop/tea/a", 4) && accepts(&world, "shop/tea/b", 4));
    let accepted = |name: &str| {
        let ask = AcceptedAsk { mandate: key(name), since: None };
        block_on(world.team.accepted(&ana(), &ask)).unwrap().total
    };
    assert_eq!((accepted(PRICES), accepted(INNER)), (2, 2));
    for (mandate, fact) in [(PRICES, "shop/tea/a"), (INNER, "shop/tea/b")] {
        let undo = UndoMandate {
            mandate: key(mandate),
            since: None,
            only: Some(common::at(fact, 1)),
            why: String::new(),
            yes: true,
            saw: None,
        };
        assert!(block_on(world.team.undo(&ana(), &undo)).unwrap().done, "{mandate}");
    }
    assert_eq!((accepted(PRICES), accepted(INNER)), (0, 0));
    assert_eq!(list(&world).iter().map(|line| line.corrected).collect::<Vec<_>>(), [2, 2]);
}

fn at_most_four_deep<S: Store>(world: World<S>) {
    let whole = terms(&json!({}));
    for name in ["mandates/a", "mandates/a/b", "mandates/a/b/c", "mandates/a/b/c/d"] {
        give(&world, name, &whole);
    }
    assert!(accepts(&world, "shop/tea", 4));
    assert_eq!(ruling(&world, "shop/tea").unwrap().around.len(), 3);
    let fifth = try_put(&world, &agent("writer"), "mandates/a/b/c/d/e", holds(&whole, ""));
    let refused = fifth.unwrap_err().to_string();
    assert!(refused.contains("5 deep") && refused.contains("further out"), "{refused}");
}

/// Whoever tries an inner one hears what would happen there, and not what it would do alone.
fn one_is_tried_where_it_would_stand<S: Store>(world: World<S>) {
    give(&world, PRICES, &below("shop", &json!({"check": [{"rule": "new-only"}]})));
    put(&world, &agent("writer"), "shop/tea/a", json!(1));
    put(&world, &agent("writer"), "shop/tea/a", json!(2));
    let says = toml(&below("shop/tea", &json!({})));
    let tried = |at: &str| {
        let at = key(at);
        let ask = TryMandate { says: mandate_from(&at, &says).unwrap(), at: Some(at), days: 30 };
        block_on(world.team.try_mandate(&ana(), &ask)).unwrap()
    };
    let (alone, inside) = (tried("mandates/tea"), tried(INNER));
    assert_eq!((alone.changes, alone.accepted, &*alone.around), (2, 2, &[][..]));
    assert_eq!((inside.changes, inside.accepted, &*inside.around), (2, 1, &[key(PRICES)][..]));
    assert!(inside.stopped[0].why.contains("prices"), "{inside:?}");
}

/// The version that stands at this address gets a yes, as the page asks for it.
fn yes<S: Store>(world: &World<S>, name: &str) {
    world.judge(name, world.get(name).unwrap().version.0, Act::Approve);
}

/// Each way in which a mandate stops has a way to start it again. First: a person takes back their yes, twice.
fn a_no_and_then_a_yes<S: Store>(world: World<S>) {
    give(&world, TEA, &terms(&json!({})));
    for round in 0..2 {
        world.judge(TEA, 1, Act::Refuse);
        assert!(!accepts(&world, &format!("shop/no{round}"), 4));
        yes(&world, TEA);
        assert!(accepts(&world, &format!("shop/yes{round}"), 4), "round {round}");
    }
}

/// Back at its first address, the new yes has the same words as the first one.
fn it_moves_away_and_back<S: Store>(world: World<S>) {
    give(&world, TEA, &terms(&json!({})));
    for (round, away) in ["notes/tea", "mandates/leaves"].into_iter().enumerate() {
        go(&world, &ana(), TEA, away).unwrap();
        go(&world, &ana(), away, TEA).unwrap();
        // Each decision has its moment.
        world.later(1);
        assert!(!accepts(&world, &format!("shop/no{round}"), 4), "it waits for a new yes");
        yes(&world, TEA);
        assert!(accepts(&world, &format!("shop/yes{round}"), 4), "after {away}");
    }
}

fn it_moves_and_gets_its_yes_there<S: Store>(world: World<S>) {
    give(&world, TEA, &terms(&json!({})));
    go(&world, &ana(), TEA, "mandates/leaves").unwrap();
    assert!(!accepts(&world, "shop/a", 4));
    yes(&world, "mandates/leaves");
    assert!(accepts(&world, "shop/b", 4));
}

fn it_is_wrong_and_then_right_again<S: Store>(world: World<S>) {
    give(&world, TEA, &terms(&json!({})));
    let value = world.get(TEA).unwrap().fact.value;
    for (status, name) in [(Status::Wrong, "a"), (Status::Superseded, "b")] {
        block_on(world.team.write(
            &ana(),
            vec![Write::new(key(TEA), Fact::new(value.clone(), Kind::Asserted, status))],
            vec![Expected { key: key(TEA), version: world.get(TEA).map(|now| now.version) }],
        ))
        .unwrap();
        assert!(!accepts(&world, &format!("shop/no-{name}"), 4), "{status:?}");
        put(&world, &ana(), TEA, value.clone());
        yes(&world, TEA);
        assert!(accepts(&world, &format!("shop/yes-{name}"), 4), "{status:?}");
    }
}

fn its_last_day_moves_on<S: Store>(world: World<S>) {
    give(&world, TEA, &terms(&json!({"until": "2026-03-01"})));
    world.later(2 * 24 * 60);
    assert!(!accepts(&world, "shop/a", 4));
    put(&world, &ana(), TEA, holds(&terms(&json!({"until": "2026-06-01"})), ""));
    assert!(!accepts(&world, "shop/b", 4), "the new day needs a yes");
    yes(&world, TEA);
    assert!(accepts(&world, "shop/c", 4));
}

fn it_was_paused_and_goes_on<S: Store>(world: World<S>) {
    give(&world, TEA, &terms(&json!({})));
    for round in 0..2 {
        let pause = PauseMandate { mandate: Some(key(TEA)), why: "I look first".into() };
        block_on(world.team.pause_mandates(&ana(), &pause)).unwrap();
        assert!(!accepts(&world, &format!("shop/no{round}"), 4));
        block_on(world.team.resume_mandate(&ana(), &ResumeMandate { mandate: key(TEA) })).unwrap();
        assert!(accepts(&world, &format!("shop/yes{round}"), 4), "round {round}");
    }
}

/// Since when each person may approve, as the keys of a server say it. Whoever is not in it may not.
type Rights = Arc<Mutex<BTreeMap<String, Timestamp>>>;

/// The same world on a server, where Ana and Ben may approve.
fn on_a_server<S: Store>(world: &mut World<S>) -> Rights {
    let rights: Rights = Arc::default();
    for name in ["people/ana", "people/ben"] {
        rights.lock().unwrap().insert(name.into(), (world.clock)());
    }
    world.later(1);
    let asked = Arc::clone(&rights);
    let team = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock)).with_reader(common::kept);
    world.team = team.with_approvers(move |person, since| {
        Ok(asked.lock().unwrap().get(person.as_str()).is_some_and(|from| *from <= since))
    });
    rights
}

fn ben() -> Who {
    Who { name: key("people/ben"), ..ana() }
}

fn says_yes<S: Store>(world: &World<S>, who: &Who, name: &str) {
    world.later(1);
    let saw = world.get(name).unwrap().version.0;
    block_on(world.team.review(who, &judge(name, saw))).unwrap();
    world.later(1);
}

fn why<S: Store>(world: &World<S>, name: &str) -> (String, StoppedBy, String) {
    let ruling = ruling(world, name).unwrap();
    let stopped = ruling.stopped.unwrap();
    (ruling.mandate.key.to_string(), stopped.by, stopped.why)
}

/// Scenario: mandates: Who gave it may no longer approve
/// Scenario: mandates: A person looks why it stopped
fn it_stops_with_the_right_of_who_gave_it<S: Store>(mut world: World<S>) {
    let rights = on_a_server(&mut world);
    give(&world, TEA, &terms(&json!({})));
    assert!(accepts(&world, "shop/before", 4));
    assert_eq!(list(&world)[0].without_giver, None);
    // No restart and no news: only the keys say it.
    rights.lock().unwrap().remove("people/ana");
    assert!(!accepts(&world, "shop/after", 4));
    let (by, kind, why) = why(&world, "shop/after");
    assert_eq!((by.as_str(), kind), (TEA, StoppedBy::Giver));
    assert!(why.ends_with("Ana, who gave this mandate, may no longer approve here"), "{why}");
    let before = ruling(&world, "shop/before").unwrap();
    assert_eq!((before.accepted, before.given_by.as_str()), (true, "people/ana"));
    let line = list(&world).remove(0);
    assert_eq!((line.approved, line.waits), (Some(Version(1)), Some(Version(1))));
    assert_eq!(line.given_by.as_deref(), Some("people/ana"));
    let told = "Ana, who gave this mandate, may no longer approve here";
    assert_eq!(line.without_giver.as_deref(), Some(told));
    // Whoever decides today sees that it waits.
    let today = block_on(world.team.today(&ben(), &Default::default())).unwrap();
    let one = today.mandates.iter().find(|one| one.mandate == key(TEA)).unwrap();
    assert_eq!((one.without_giver.as_deref(), one.waits), (Some(told), 1));
}

/// Scenario: mandates: They get the right back
fn the_right_comes_back_and_the_mandate_waits<S: Store>(mut world: World<S>) {
    let rights = on_a_server(&mut world);
    give(&world, TEA, &terms(&json!({})));
    for round in 0..2 {
        assert!(accepts(&world, &format!("shop/yes{round}"), 4), "round {round}");
        // Nobody wrote anything while she had no right.
        world.later(1);
        rights.lock().unwrap().insert("people/ana".into(), (world.clock)());
        world.later(1);
        assert!(!accepts(&world, &format!("shop/no{round}"), 4), "round {round}");
        let why = list(&world).remove(0).without_giver.unwrap();
        assert_eq!(why, "Ana, who gave this mandate, could not approve here for a time since");
        says_yes(&world, &ana(), TEA);
    }
    assert!(accepts(&world, "shop/last", 4));
    assert_eq!(list(&world)[0].waits, None);
}

/// Scenario: mandates: Another person says yes to it
fn another_person_says_yes_to_it<S: Store>(mut world: World<S>) {
    let rights = on_a_server(&mut world);
    give(&world, TEA, &terms(&json!({})));
    rights.lock().unwrap().remove("people/ana");
    assert!(!accepts(&world, "shop/tea", 4));
    says_yes(&world, &ben(), TEA);
    assert!(accepts(&world, "shop/tea", 5));
    let line = list(&world).remove(0);
    assert_eq!((line.given_by.as_deref(), line.without_giver), (Some("people/ben"), None));
}

/// Scenario: mandates: Who gave the inner one may no longer approve
fn who_gave_the_inner_one_may_no_longer_approve<S: Store>(mut world: World<S>) {
    let rights = on_a_server(&mut world);
    give(&world, PRICES, &terms(&json!({})));
    put(&world, &agent("writer"), INNER, holds(&terms(&json!({})), "Tea."));
    says_yes(&world, &ben(), INNER);
    assert!(accepts(&world, "shop/one", 4));
    let held = rights.lock().unwrap().remove("people/ben").unwrap();
    assert!(!accepts(&world, "shop/two", 4));
    let (by, kind, _) = why(&world, "shop/two");
    assert_eq!((by.as_str(), kind), (INNER, StoppedBy::Giver));
    rights.lock().unwrap().insert("people/ben".into(), held);
    rights.lock().unwrap().remove("people/ana");
    assert!(!accepts(&world, "shop/three", 4));
    let (by, kind, _) = why(&world, "shop/three");
    assert_eq!((by.as_str(), kind), (PRICES, StoppedBy::Giver));
    let inner = list(&world).into_iter().find(|line| line.mandate == key(INNER)).unwrap();
    assert!(!inner.held.is_empty(), "its page says that the one around it holds it");
}

/// Scenario: mandates: Nobody can tell who may approve
fn nobody_can_tell_who_may_approve<S: Store>(mut world: World<S>) {
    give(&world, TEA, &terms(&json!({})));
    assert!(accepts(&world, "shop/before", 4));
    let team = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock)).with_reader(common::kept);
    world.team = team.with_approvers(|_, _| Err("the keys cannot be read now".into()));
    assert!(!accepts(&world, "shop/after", 4));
    let (_, kind, why) = why(&world, "shop/after");
    assert_eq!(kind, StoppedBy::Giver);
    assert!(why.contains("the keys cannot be read now"), "{why}");
    // A yes would change nothing.
    assert_eq!(list(&world)[0].waits, None);
}
