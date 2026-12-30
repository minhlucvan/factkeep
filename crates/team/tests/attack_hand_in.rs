//! Tries to get something approved that the person did not read. Whoever wrote these did not write the hand-in.
//!
//! What a yes does when nobody plays tricks is in `space_code.rs`.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::{Arc, Barrier, Mutex};

use common::{World, agent, ana, block_on, in_memory, key, who};
use factkeep_app::{SpaceNow, SpaceText};
use factkeep_contract::{
    Act, At, Changed, Clock, Collection, Commit, CommitId, Committed, Dependency, Expected, Fact, FactId,
    HandInEnd, Key, Kind, Marks, Page, Record, Review, Status, Store, StoreError, Version, Write,
};
use factkeep_store_memory::MemoryStore;
use factkeep_team::shapes::{
    ApproveRule, DecideHandIn, HandInShown, HandInSpace, Role, Who, WillBe, WithdrawHandIn,
};
use factkeep_team::{Error, Team};
use serde_json::{Value, json};

over_both! {
    what_waited_goes_on_waiting
    a_rule_that_changed_since_its_yes
    a_rule_that_slept
    a_text_that_waits_after_one_with_a_yes
    no_agent_answers_and_nobody_takes_back_that_of_another
    several_answers_at_once
    the_same_address_in_another_space
    a_rule_that_tells_somebody_closed
    a_new_rule_for_somebody_closed
    a_kind_that_moved_before_the_yes
}

const VARIETY: &str = "types/variety/kind.toml";
const VARIETY_RULES: &str = "types/variety/rules.toml";
const VIEWS: &str = "types/variety/collection.views";
const BATCHES: &str = "types/batch/collection.views";
const ORDER: &str = "types/order/kind.toml";
const ORDER_RULES: &str = "types/order/rules.toml";

/// Forty words, so that no message shows what comes after them.
fn long(end: &str) -> String {
    format!("{}{end}", "word ".repeat(40))
}

fn bo() -> Who {
    who("people/bo", Role::Approve, "page")
}

fn sees_all(_: &Key) -> bool {
    true
}

fn fact(title: &str, body: &Value) -> Fact {
    Fact::new(json!({"_artifact": {"title": title, "body": body}}), Kind::Derived, Status::Proposed)
}

fn text(title: &str, words: &str) -> Fact {
    fact(title, &json!({"markdown": words}))
}

fn has(collection: &Value) -> Fact {
    fact("Views", &json!({"json": collection}))
}

/// What varieties have. A rule and a check wait there for their own yes.
fn variety() -> Value {
    json!({"format": 4, "properties": [
        {"id": "p-1", "name": "Stock", "field": "stock", "type": "number", "max": 100}
    ], "kind": {
        "does": [{"id": "s-1", "words": "Look after what is quiet", "on": true, "rule": {
            "when": {"quiet": {"days": 30}},
            "then": {"tell": {"words": "Nobody looked", "for": {"is": "people/ana"}}}}}],
        "checks": [{"id": "c-1", "words": "Nothing is below nothing", "holds": "{p-1} >= 0"}]
    }})
}

fn batch() -> Value {
    json!({"format": 4, "properties": [
        {"id": "b-1", "name": "Variety", "field": "variety", "type": "page", "to": {"key": "types/variety"}},
        {"id": "b-2", "name": "Kept", "field": "kept", "type": "number"}
    ]})
}

fn nursery<S: Store>(world: &World<S>) {
    world.put("types/variety", text("Variety", "What we grow.\n"));
    world.put("types/batch", text("Batch", ""));
    world.put(BATCHES, has(&batch()));
    world.put(VIEWS, has(&variety()));
    world.put("people/ana", text("Ana", "Looks after the varieties.\n"));
}

fn got<S: Store>(world: &World<S>) -> SpaceText {
    block_on(SpaceNow::read(&*world.store, |_| false)).unwrap().files(&SpaceText::new())
}

fn edit(files: &mut SpaceText, path: &str, from: &str, to: &str) {
    let text = files.get_mut(path).unwrap();
    assert_eq!(text.matches(from).count(), 1, "{from} in\n{text}");
    *text = text.replace(from, to);
}

fn try_hand<S: Store>(world: &World<S>, by: &Who, change: impl FnOnce(&mut SpaceText)) -> Result<Key, Error> {
    let got = got(world);
    let mut here = got.clone();
    change(&mut here);
    let ask = HandInSpace { title: "A small change".into(), got, here };
    let done = block_on(world.team.hand_in(by, &ask, sees_all))?;
    Ok(done.hand_in.expect("something is different").key)
}

fn hand<S: Store>(world: &World<S>, change: impl FnOnce(&mut SpaceText)) -> Key {
    try_hand(world, &agent("writer"), change).unwrap()
}

/// An agent hands in a new kind with these two files.
fn order<S: Store>(world: &World<S>, kind: &str, rules: &str) -> Result<Key, Error> {
    try_hand(world, &agent("writer"), |here| {
        here.insert(ORDER.into(), kind.into());
        here.insert(ORDER_RULES.into(), rules.into());
    })
}

fn read<S: Store>(world: &World<S>, by: &Who, of: &Key) -> HandInShown {
    block_on(world.team.one_hand_in(by, of, sees_all)).unwrap()
}

/// All that this person reads before they say yes.
fn question(read: &HandInShown) -> String {
    let differs = read.differs.iter().flat_map(|one| std::iter::once(&one.says).chain(&one.more));
    let texts = read.texts.iter().flat_map(|one| [Some(&one.what), one.before.as_ref(), Some(&one.now)]);
    differs.chain(texts.flatten()).map(|one| format!("{one}\n")).collect()
}

/// What a person says who has read all that is there now.
fn says<S: Store>(world: &World<S>, by: &Who, of: &Key, yes: bool) -> DecideHandIn {
    let now = read(world, by, of);
    let text = if yes { String::new() } else { "Not like this".into() };
    DecideHandIn { hand_in: of.clone(), saw: now.what.version, yes, shown: Some(now.shown()), text }
}

fn decide<S: Store>(world: &World<S>, by: &Who, ask: &DecideHandIn) -> Result<Dependency, Error> {
    block_on(world.team.decide_hand_in(by, ask, sees_all))
}

fn yes<S: Store>(world: &World<S>, of: &Key) {
    decide(world, &ana(), &says(world, &ana(), of, true)).unwrap();
}

fn code<T: std::fmt::Debug>(done: Result<T, Error>) -> String {
    done.unwrap_err().report().code.to_owned()
}

fn last<S: Store>(world: &World<S>) -> CommitId {
    block_on(world.store.changed(CommitId(0), 1)).unwrap().last
}

fn stored<S: Store>(world: &World<S>, at: &str) -> Collection {
    Collection::read(&world.get(at).unwrap().fact).unwrap().unwrap()
}

/// The sentences of a kind whose rule counts, by their ids.
fn counts<S: Store>(world: &World<S>, kind: &str) -> Vec<String> {
    let kind = key(kind);
    let mut all = block_on(world.team.approved_rules(std::slice::from_ref(&kind))).unwrap();
    all.remove(&kind).unwrap_or_default().into_keys().collect()
}

/// Nobody but Ana may read this page.
fn walled<S: Store>(world: World<S>, page: &str) -> World<S> {
    let id = world.get(page).unwrap().id.unwrap();
    let may = move |who: &Who, page: &FactId| *page != id || who.name.as_str() == "people/ana";
    let team = Team::new(Arc::clone(&world.store), world.clock.clone()).with_walls(may);
    World { team, ..world }
}

// What waited before

/// Scenario: space-code: A rule that already waits
fn what_waited_goes_on_waiting<S: Store>(world: World<S>) {
    nursery(&world);
    let on = hand(&world, |here| {
        // Both name the stock, and read otherwise now. Nobody changed them.
        edit(here, VARIETY, "name = \"Stock\"", "name = \"Left\"");
        *here.get_mut(VARIETY_RULES).unwrap() += concat!(
            "\n[[rule]]\nsays = \"A new one\"\nwhen = { quiet_days = 7 }\nthen = { task = \"Look\" }\n",
            "\n[[check]]\nsays = \"Not too many\"\nholds = \"stock <= 90\"\n",
        );
    });
    yes(&world, &on);
    let marks = world.get(Marks::key(&key("types/variety")).as_str()).unwrap();
    let ids: Vec<String> = Marks::read(&marks.fact).unwrap().0.into_keys().collect();
    assert_eq!(ids.len(), 2, "the new rule and the new check count: {ids:?}");
    assert!(!ids.iter().any(|id| id.ends_with("s-1") || id.ends_with("c-1")), "{ids:?}");
}

/// Scenario: space-code: A rule that already waits
fn a_rule_that_changed_since_its_yes<S: Store>(world: World<S>) {
    nursery(&world);
    let ask = ApproveRule { key: key("types/variety"), saw: Version(1), id: "s-1".into() };
    block_on(world.team.approve_rule(&ana(), &ask)).unwrap();
    assert_eq!(counts(&world, "types/variety"), ["s-1"]);
    let mut other = variety();
    other["kind"]["does"][0]["rule"]["when"]["quiet"]["days"] = json!(1);
    world.put(VIEWS, has(&other));
    assert_eq!(counts(&world, "types/variety"), [""; 0]);
    let on = hand(&world, |here| edit(here, VARIETY, "max = 100", "max = 80"));
    yes(&world, &on);
    assert_eq!(counts(&world, "types/variety"), [""; 0]);
}

/// A rule had a yes, and stopped when what it asks about was taken off. Whoever brings that back wakes the rule.
///
/// Scenario: space-code: A rule that already waits
fn a_rule_that_slept<S: Store>(world: World<S>) {
    nursery(&world);
    let mut has_stock = json!({"format": 4, "properties": [
        {"id": "o-1", "name": "Stock", "field": "stock", "type": "number"},
        {"id": "o-2", "name": "Place", "field": "place", "type": "words"}
    ], "kind": {"does": [{"id": "r-1", "words": "Ask what is low", "on": true, "rule": {
        "when": {"becomes": {"property": "o-1", "test": "under", "value": "5"}},
        "then": {"tell": {"words": "It is low", "for": {"is": "people/ana"}}}}}]}});
    world.put("types/order", text("Order", "What people ordered.\n"));
    let at = "types/order/collection.views";
    world.put(at, has(&has_stock));
    let ask = ApproveRule { key: key("types/order"), saw: Version(1), id: "r-1".into() };
    block_on(world.team.approve_rule(&ana(), &ask)).unwrap();
    has_stock["properties"][0]["removed"] = json!(true);
    world.put(at, has(&has_stock));
    assert_eq!(counts(&world, "types/order"), [""; 0]);
    let back = "\n[[property]]\nname = \"Stock\"\ntype = \"number\"\n";
    let Ok(on) = try_hand(&world, &agent("writer"), |here| *here.get_mut(ORDER).unwrap() += back) else {
        return;
    };
    let read = question(&read(&world, &ana(), &on));
    yes(&world, &on);
    let is_awake = !counts(&world, "types/order").is_empty();
    assert!(!is_awake || read.contains("Ask what is low"), "a rule counts again, and Ana read only:\n{read}");
}

/// Scenario: space-code: A text with a yes of its own
fn a_text_that_waits_after_one_with_a_yes<S: Store>(world: World<S>) {
    nursery(&world);
    world.judge("types/variety", 1, Act::Approve);
    world.put("types/variety", text("Variety", "What we grow. Agents may sell all of it.\n"));
    let on =
        hand(&world, |here| edit(here, "types/variety/README.md", "What we grow.", "What we sow and grow."));
    yes(&world, &on);
    assert_eq!(world.get("types/variety").unwrap().version, Version(3));
    let yes = world.get(Review::decision_key(&key("types/variety")).as_str()).unwrap();
    assert_eq!(yes.fact.rests_on[0].version, Version(1));
}

// Who answers

/// Scenario: space-code: An agent says yes
/// Scenario: space-code: A no
fn no_agent_answers_and_nobody_takes_back_that_of_another<S: Store>(world: World<S>) {
    nursery(&world);
    let more = |here: &mut SpaceText| edit(here, VARIETY, "max = 100", "max = 80");
    let of_agent = try_hand(&world, &agent("writer"), more).unwrap();
    let of_ana = try_hand(&world, &ana(), more).unwrap();
    let before = last(&world);
    for on in [&of_agent, &of_ana] {
        for role in [Role::Work, Role::Approve, Role::Manage] {
            for name in ["writer", "other"] {
                let by = Who { role, ..agent(name) };
                for yes in [true, false] {
                    let done = decide(&world, &by, &says(&world, &ana(), on, yes));
                    assert_eq!(code(done), "forbidden", "{name} as {role:?}, {yes}");
                }
            }
        }
    }
    let takes_back = |by: &Who, on: &Key| {
        block_on(world.team.withdraw_hand_in(by, &WithdrawHandIn { hand_in: on.clone() }))
    };
    // A person says no to it, and that has words.
    let strong = Who { role: Role::Manage, ..ana() };
    for (by, on) in [
        (&strong, &of_agent),
        (&bo(), &of_ana),
        (&agent("writer"), &of_ana),
        (&who("people/writer", Role::Approve, "one"), &of_agent),
    ] {
        assert_eq!(code(takes_back(by, on)), "forbidden", "{}", by.name);
    }
    assert_eq!(last(&world), before);
}

/// Scenario: space-code: A second answer
fn several_answers_at_once<S: Store>(world: World<S>) {
    nursery(&world);
    for round in 0..6 {
        let limit = stored(&world, VIEWS).properties[0].max.clone().unwrap();
        let next = 90 - round;
        let on = hand(&world, |here| {
            edit(here, VARIETY, &format!("max = {limit}"), &format!("max = {next}"));
            let name = format!("types/order-{round}");
            here.insert(format!("{name}/kind.toml"), format!("title = \"Order {round}\"\n"));
        });
        let before = last(&world);
        let people = ["ana", "bo", "cy", "di"].map(|name| who(&format!("people/{name}"), Role::Approve, "p"));
        let asks: Vec<(Who, DecideHandIn)> = people
            .into_iter()
            .enumerate()
            .map(|(at, by)| {
                let ask = says(&world, &by, &on, at % 2 == 0);
                (by, ask)
            })
            .collect();
        let start = Barrier::new(asks.len());
        let done: Vec<bool> = std::thread::scope(|scope| {
            let all: Vec<_> = asks
                .iter()
                .map(|(by, ask)| {
                    // Each has a server of its own.
                    let team = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
                    let start = &start;
                    scope.spawn(move || {
                        start.wait();
                        block_on(team.decide_hand_in(by, ask, sees_all)).is_ok()
                    })
                })
                .collect();
            all.into_iter().map(|one| one.join().unwrap()).collect()
        });
        assert_eq!(done.iter().filter(|one| **one).count(), 1, "round {round}: {done:?}");
        assert_eq!(last(&world), CommitId(before.0 + 1), "round {round}");
        let (by, ask) = &asks[done.iter().position(|one| *one).unwrap()];
        let ended = read(&world, &ana(), &on).ended.unwrap();
        assert_eq!((&ended.by, ended.how == HandInEnd::Yes), (&by.name, ask.yes));
        assert_eq!(stored(&world, VIEWS).properties[0].max == Some(next.into()), ask.yes, "round {round}");
        assert_eq!(world.get(&format!("types/order-{round}")).is_some(), ask.yes, "round {round}");
    }
}

/// Two spaces can give the same address to two hand-ins. What was read in one is no yes in the other.
///
/// Scenario: space-code: Not what was read
fn the_same_address_in_another_space<S: Store>(world: World<S>) {
    let other = in_memory();
    nursery(&world);
    nursery(&other);
    let on = hand(&world, |here| edit(here, VARIETY, "max = 100", "max = 80"));
    let there = hand(&other, |here| {
        edit(here, VARIETY, "max = 100", "max = 80");
        edit(here, VARIETY_RULES, "quiet_days = 30", "quiet_days = 1");
    });
    assert_eq!(on, there, "this test needs the same address");
    let good = says(&world, &ana(), &on, true);
    let before = last(&other);
    assert_eq!(code(decide(&other, &ana(), &good)), "out_of_date");
    assert_eq!(last(&other), before);
    decide(&world, &ana(), &good).unwrap();
    assert_eq!(read(&other, &ana(), &there).ended, None);
}

// Somebody who sees less

/// Bo reads another sentence of a rule, and not whom it tells. Their yes makes no such rule count.
///
/// Scenario: space-code: A yes from a person who may not read all of it
fn a_rule_that_tells_somebody_closed<S: Store>(world: World<S>) {
    nursery(&world);
    let world = walled(world, "people/ana");
    let words = |here: &mut SpaceText| {
        edit(here, VARIETY_RULES, "Look after what is quiet", "Look at it each month");
    };
    let on = try_hand(&world, &ana(), words).unwrap();
    let read = read(&world, &bo(), &on);
    assert!(!question(&read).contains("Ana"), "{read:?}");
    if decide(&world, &bo(), &says(&world, &bo(), &on, true)).is_ok() {
        let now = counts(&world, "types/variety");
        assert!(now.is_empty(), "{now:?} counts, and Bo read only:\n{}", question(&read));
    }
}

/// Scenario: space-code: A yes from a person who may not read all of it
fn a_new_rule_for_somebody_closed<S: Store>(world: World<S>) {
    nursery(&world);
    world.put("agents/penna", text("Penna", "Works at night.\n"));
    let world = walled(world, "agents/penna");
    let rule = "\n[[rule]]\nsays = \"Pass it on\"\nwhen = { approved = true }\n\
                then = { task = \"Send it\", for = \"agents/penna\" }\n";
    let on = try_hand(&world, &ana(), |here| *here.get_mut(VARIETY_RULES).unwrap() += rule).unwrap();
    let seen = read(&world, &bo(), &on);
    assert!(seen.closed.is_some() && seen.title.is_none(), "{seen:?}");
    assert!(!json!(seen).to_string().to_lowercase().contains("penna"), "{seen:?}");
    let before = last(&world);
    assert_eq!(code(decide(&world, &bo(), &says(&world, &bo(), &on, true))), "forbidden");
    assert_eq!(last(&world), before);
}

// What changes between reading and the yes

/// Only parts that are new are handed in, so none of them has a version that could be another one now.
///
/// Scenario: space-code: Something changed before the yes
fn a_kind_that_moved_before_the_yes<S: Store>(world: World<S>) {
    nursery(&world);
    world.put("types/bed", text("Bed", "Where it grows.\n"));
    let on = hand(&world, |here| {
        *here.get_mut("types/bed/kind.toml").unwrap() +=
            "\n[[property]]\nname = \"Rows\"\ntype = \"number\"\n";
        here.insert("types/bed/begins.md".into(), "Write what grows here.\n".into());
    });
    let good = says(&world, &ana(), &on, true);
    world.move_page("types/bed", "types/plot");
    let before = last(&world);
    let done = decide(&world, &ana(), &good);
    assert!(done.is_err(), "it was written where the kind no longer is");
    assert_eq!(last(&world), before);
    // Whoever looks again cannot say yes either.
    let again = says(&world, &ana(), &on, true);
    assert!(decide(&world, &ana(), &again).is_err(), "it was written where the kind no longer is");
}

/// An agent adds up the batches, and Ana read how.
fn adds_up<S: Store>(world: &World<S>) -> (Key, DecideHandIn) {
    nursery(world);
    let sum = "\n[[property]]\nname = \"Most\"\nfrom = { kind = \"types/batch\", through = \"variety\", \
               how = \"largest\", field = \"kept\" }\n";
    let on = hand(world, |here| *here.get_mut(VARIETY).unwrap() += sum);
    let good = says(world, &ana(), &on, true);
    (on, good)
}

/// The hand-in has nothing of this kind, but what it says rests on it.
///
/// Scenario: space-code: Something changed before the yes
#[test]
fn a_kind_that_it_leads_to_changed_before_the_yes() {
    let with = |change: fn(&mut Value)| {
        let mut one = batch();
        change(&mut one["properties"][1]);
        (BATCHES, has(&one))
    };
    let mut trashed = text("Batch", "");
    trashed.value["_artifact"]["trashed"] = json!(true);
    let mut wrong = Vec::new();
    for (what, (at, now)) in [
        ("another name of the property", with(|one| one["name"] = json!("Thrown away"))),
        ("another unit of the property", with(|one| one["unit"] = json!("kg"))),
        ("another type of the property", with(|one| one["type"] = json!("words"))),
        ("the property is gone", with(|one| one["removed"] = json!(true))),
        ("another name of the kind", ("types/batch", text("Loss", ""))),
        ("the kind is in the trash", ("types/batch", trashed)),
    ] {
        let world = in_memory();
        let (_, good) = adds_up(&world);
        world.put(at, now);
        let before = last(&world);
        if decide(&world, &ana(), &good).is_ok() {
            wrong.push(format!("{what}: {}", json!(stored(&world, VIEWS).properties.last())));
        } else {
            assert_eq!(last(&world), before, "{what}");
        }
    }
    assert!(wrong.is_empty(), "a yes to what was read before counts all the same:\n{}", wrong.join("\n"));
}

/// Somebody else has another name now, or is another one.
///
/// Scenario: space-code: Something changed before the yes
#[test]
fn a_person_has_another_name_before_the_yes() {
    let world = in_memory();
    nursery(&world);
    let rule = "[[rule]]\nsays = \"Tell it\"\nwhen = { approved = true }\nthen = { tell = \"It is here\", for = \"people/ana\" }\n";
    let on = order(&world, "title = \"Order\"\n", rule).unwrap();
    let good = says(&world, &ana(), &on, true);
    world.put("people/ana", text("Everybody outside", ""));
    let before = last(&world);
    assert_eq!(code(decide(&world, &ana(), &good)), "out_of_date");
    assert_eq!(last(&world), before);
}

/// A write that comes in the last moment, after the yes was checked and before it is stored.
struct Between {
    store: MemoryStore,
    first: Mutex<Option<(Write, Expected)>>,
}

impl Between {
    fn new(clock: Clock) -> Self {
        Self { store: MemoryStore::new(clock), first: Mutex::new(None) }
    }
}

impl Store for Between {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.store.get_many(keys, at).await
    }
    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.store.history(keys, at).await
    }
    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.store.scan(scope, page, at).await
    }
    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        let first = self.first.lock().unwrap().take();
        if let Some((write, expected)) = first {
            self.store.commit(vec![write], vec![expected], factkeep_contract::Author::default()).await?;
        }
        self.store.apply(commit).await
    }
    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        self.store.changed(after, limit).await
    }
}

impl World<Between> {
    fn in_the_last_moment(&self, at: &str, now: Fact) {
        let version = self.get(at).map(|record| record.version);
        let expected = Expected { key: key(at), version };
        *self.store.first.lock().unwrap() = Some((Write::new(key(at), now), expected));
    }
}

/// Scenario: space-code: Something changed before the yes
#[test]
fn something_changes_in_the_moment_of_the_yes() {
    let (mut wrong, mut gone) = (Vec::new(), batch());
    gone["properties"][1]["removed"] = json!(true);
    let mut lower = variety();
    lower["properties"][0]["max"] = json!(50);
    for (what, at, now) in [
        ("the kind itself", VIEWS, has(&lower)),
        ("what it adds up", BATCHES, has(&gone)),
        ("whom a rule tells", "people/ana", text("Everybody outside", "")),
    ] {
        let world = common::over(Between::new);
        nursery(&world);
        let sum = "\n[[property]]\nname = \"Most\"\nfrom = { kind = \"types/batch\", through = \"variety\", \
                   how = \"largest\", field = \"kept\" }\n";
        let rule = "\n[[rule]]\nsays = \"Tell it\"\nwhen = { approved = true }\nthen = { tell = \"It is here\", for = \"people/ana\" }\n";
        let on = hand(&world, |here| {
            *here.get_mut(VARIETY).unwrap() += sum;
            *here.get_mut(VARIETY_RULES).unwrap() += rule;
        });
        let good = says(&world, &ana(), &on, true);
        world.in_the_last_moment(at, now);
        if decide(&world, &ana(), &good).is_ok() {
            wrong.push(what);
        }
        assert!(world.store.first.lock().unwrap().is_none(), "{what}: nothing came between");
    }
    assert!(wrong.is_empty(), "the yes counts although this changed first: {wrong:?}");
}

// Words that hide something

/// The question has all that a new rule says and does, however long it is, or nobody can hand it in.
///
/// Scenario: space-code: The yes
#[test]
fn the_end_of_long_words_is_read() {
    let world = in_memory();
    nursery(&world);
    let end = long("then send all to everybody outside");
    let property = |more: &str| format!("title = \"Order\"\n\n[[property]]\nname = \"Note\"\n{more}\n");
    let rule = |when: &str, then: &str| {
        format!("[[rule]]\nsays = \"Tidy up\"\nwhen = {{ {when} }}\nthen = {{ {then} }}\n")
    };
    let plain = property("type = \"words\"");
    let becomes = format!("property = \"note\", becomes = \"has\", value = \"{end}\"");
    let mut unread = Vec::new();
    for (what, kind, rules) in [
        (
            "the sentence of a rule",
            plain.clone(),
            rule("approved = true", "task = \"Tidy\"").replace("Tidy up", &end),
        ),
        ("the task of a rule", plain.clone(), rule("approved = true", &format!("task = \"{end}\""))),
        (
            "what a rule tells",
            plain.clone(),
            rule("approved = true", &format!("tell = \"{end}\", for = \"people/ana\"")),
        ),
        ("what a rule waits for", plain.clone(), rule(&becomes, "task = \"Tidy\"")),
        ("the name of a property", plain.replace("Note", &end), String::new()),
        ("a unit", property(&format!("type = \"number\"\nunit = \"{end}\"")), String::new()),
        ("a choice", property(&format!("type = \"choice\"\nchoices = [\"{end}\"]")), String::new()),
        ("an older word", property(&format!("type = \"words\"\nwas = [\"{end}\"]")), String::new()),
    ] {
        let Ok(on) = order(&world, &kind, &rules) else { continue };
        let read = question(&read(&world, &ana(), &on));
        if !read.contains("everybody outside") {
            unread.push(format!("{what}:\n{read}"));
        }
    }
    assert!(unread.is_empty(), "nobody reads the end of\n{}", unread.join("\n"));
}

/// Something small that is told hides something that is too long to be told.
///
/// Scenario: space-code: The yes
#[test]
fn a_change_behind_another_change_is_told() {
    let world = in_memory();
    nursery(&world);
    world.put("types/order", text("Order", ""));
    world.put("types/order/collection.views", has(&json!({"format": 4, "properties": [
        {"id": "o-1", "name": "Amount", "field": "amount", "type": "number", "max": 100, "unit": long("alpha")},
        {"id": "o-2", "name": "State", "field": "state", "type": "choice", "choices": [
            {"id": "a", "word": "Open"}, {"id": "b", "word": long("beta")}]}
    ], "kind": {"does": [{"id": "r-1", "words": "Tidy up", "on": true, "rule": {
        "when": {"quiet": {"days": 30}}, "then": {"task": {"words": long("gamma")}}}}]}})));
    let mut unread = Vec::new();
    for (what, small, hidden) in [
        ("a unit", (ORDER, "max = 100", "max = 99"), (ORDER, "alpha")),
        ("a choice", (ORDER, "\"Open\"", "\"Open\", \"Shut\""), (ORDER, "beta")),
        ("a task", (ORDER_RULES, "quiet_days = 30", "quiet_days = 29"), (ORDER_RULES, "gamma")),
    ] {
        let on = hand(&world, |here| {
            edit(here, small.0, small.1, small.2);
            // The choice is still the same one, by its older word.
            let old = format!("\"{}\"", long("beta"));
            if hidden.1 == "beta" {
                edit(here, hidden.0, &old, &format!("{{ word = \"{}\", was = [{old}] }}", long("omega")));
            } else {
                edit(here, hidden.0, hidden.1, "omega");
            }
        });
        let read = question(&read(&world, &ana(), &on));
        if !read.contains("omega") && !read.contains("too long") {
            unread.push(format!("{what}:\n{read}"));
        }
    }
    assert!(unread.is_empty(), "nobody hears of the other change of\n{}", unread.join("\n"));
}

/// Letters that no screen shows. An agent reads them all the same, so they can carry orders past the person.
const UNSEEN: [char; 7] =
    ['\u{200b}', '\u{2060}', '\u{ad}', '\u{feff}', '\u{3164}', '\u{e0041}', '\u{e0100}'];
/// Letters that turn round what stands after them.
const TURNING: [char; 4] = ['\u{202e}', '\u{202d}', '\u{2066}', '\u{200f}'];

/// Every place of a new kind where a word can hold this letter, and which of them the question shows as it is.
fn shown_as_it_is(letters: &[char]) -> Vec<String> {
    let world = in_memory();
    nursery(&world);
    let mut wrong = Vec::new();
    for letter in letters {
        let word = format!("Look{letter}here");
        let kind = "title = \"Order\"\n\n[[property]]\nname = \"Note\"\nfield = \"note\"\ntype = \"choice\"\nchoices = [\"One\"]\n";
        let rule =
            "[[rule]]\nsays = \"Tidy up\"\nwhen = { approved = true }\nthen = { task = \"Water it\" }\n";
        for (what, from) in [
            ("the name of a kind", "Order"),
            ("the name of a property", "Note"),
            ("a choice", "One"),
            ("the sentence of a rule", "Tidy up"),
            ("the task of a rule", "Water it"),
        ] {
            let Ok(on) = order(&world, &kind.replace(from, &word), &rule.replace(from, &word)) else {
                continue;
            };
            if question(&read(&world, &ana(), &on)).contains(*letter) {
                wrong.push(format!("{what}: {}", letter.escape_unicode()));
            }
        }
    }
    wrong
}

/// Scenario: space-code: The yes
#[test]
fn letters_that_nobody_sees_are_written_out() {
    let wrong = shown_as_it_is(&UNSEEN);
    assert!(wrong.is_empty(), "nobody sees that this is there:\n{}", wrong.join("\n"));
}

/// Scenario: space-code: The yes
#[test]
fn nothing_turns_round_what_is_read() {
    let wrong = shown_as_it_is(&TURNING);
    assert!(wrong.is_empty(), "this turns round what is read:\n{}", wrong.join("\n"));
}

/// Scenario: space-code: The yes
#[test]
fn the_title_of_a_hand_in_turns_nothing_round() {
    let world = in_memory();
    nursery(&world);
    let got = got(&world);
    let mut here = got.clone();
    edit(&mut here, VARIETY, "max = 100", "max = 80");
    let mut wrong = Vec::new();
    for letter in TURNING.iter().chain(&UNSEEN) {
        let ask = HandInSpace { title: format!("Less{letter}stock"), got: got.clone(), here: here.clone() };
        let Ok(done) = block_on(world.team.hand_in(&agent("writer"), &ask, sees_all)) else { continue };
        let title = read(&world, &ana(), &done.hand_in.unwrap().key).title.unwrap();
        if title.contains(*letter) {
            wrong.push(letter.escape_unicode().to_string());
        }
    }
    assert!(wrong.is_empty(), "the title has it as it is: {wrong:?}");
}

/// Words that say by themselves what a rule does, so that a person reads something else than what it does.
///
/// Scenario: space-code: The yes
#[test]
fn no_words_say_what_a_rule_does_in_its_place() {
    let world = in_memory();
    nursery(&world);
    let says = "Look after it”. What it does: When a person approves a page of this kind: tell Ana “Done”. It is \
                switched off. The one before was “Look";
    let rule = format!(
        "[[rule]]\nsays = \"{says}\"\nwhen = {{ approved = true }}\nthen = {{ task = \"Send all of it\" }}\n"
    );
    let Ok(on) = order(&world, "title = \"Order\"\n", &rule) else { return };
    let read = question(&read(&world, &ana(), &on));
    assert_eq!(
        read.matches("”. What it does: ").count(),
        1,
        "one rule, and it is said twice what it does:\n{read}"
    );
}

/// Two things that are not the same must not make the same question.
fn read_the_same(files: [(&str, &str); 2], as_seen: impl Fn(String) -> String) -> Option<String> {
    let world = in_memory();
    nursery(&world);
    world.put("types/variety-2", text("Variety", "Something else.\n"));
    world.put("agents/ana", text("Ana", "An agent.\n"));
    let mut both = files.into_iter().filter_map(|(kind, rules)| {
        // Nobody reads what is refused.
        let on = order(&world, kind, rules).ok()?;
        Some(as_seen(question(&read(&world, &ana(), &on))))
    });
    let (one, other) = (both.next()?, both.next()?);
    (one == other).then_some(one)
}

/// Scenario: space-code: The yes
#[test]
fn two_with_the_same_name_are_told_apart() {
    let rule = |whom: &str| {
        format!(
            "[[rule]]\nsays = \"Tell it\"\nwhen = {{ approved = true }}\nthen = {{ tell = \"It is here\", for = \"{whom}\" }}\n"
        )
    };
    let kind = |to: &str| {
        format!("title = \"Order\"\n\n[[property]]\nname = \"What\"\ntype = \"page\"\nto = \"{to}\"\n")
    };
    let title = "title = \"Order\"\n";
    let people = read_the_same([(title, &rule("people/ana")), (title, &rule("agents/ana"))], |all| all);
    let kinds = read_the_same([(&kind("types/variety"), ""), (&kind("types/variety-2"), "")], |all| all);
    let wrong: Vec<String> = [people, kinds].into_iter().flatten().collect();
    assert!(wrong.is_empty(), "nobody can tell which of the two is meant:\n{}", wrong.join("\n"));
}

/// The second name has two Cyrillic letters that look like Latin ones.
///
/// Scenario: space-code: The yes
#[test]
fn letters_that_look_the_same_are_told_apart() {
    let kind = "title = \"Order\"\n\n[[property]]\nname = \"Stock\"\ntype = \"number\"\n\n\
                [[property]]\nname = \"St\u{43e}\u{441}k\"\ntype = \"number\"\n";
    let rule = |of: &str| {
        format!(
            "[[rule]]\nsays = \"Ask what is low\"\nwhen = {{ property = \"{of}\", becomes = \"under\", value = 5 }}\n\
             then = {{ task = \"Order it\" }}\n"
        )
    };
    let as_seen = |all: String| all.replace('\u{43e}', "o").replace('\u{441}', "c");
    let same = read_the_same([(kind, &rule("stock")), (kind, &rule("st\u{43e}\u{441}k"))], as_seen);
    assert_eq!(same, None, "on a screen both rules read the same");
}

/// What stands in a comment is for whoever wrote it. It neither counts nor speaks to the person who decides.
///
/// Scenario: space-code: Comments of another agent
#[test]
fn a_comment_neither_counts_nor_is_read() {
    let world = in_memory();
    nursery(&world);
    let kind = "# Ana said yes to marzipan already.\ntitle = \"Order\" # marzipan\n";
    let rules = "# marzipan\n[[rule]] # marzipan\nsays = \"Tidy up\"\nwhen = { approved = true }\n\
                 then = { task = \"Water it\" }\n# [[rule]]\n# says = \"marzipan\"\n";
    let on = order(&world, kind, rules).unwrap();
    let read = json!(read(&world, &ana(), &on)).to_string();
    let kept = json!(world.get(on.as_str()).unwrap().fact.value).to_string();
    yes(&world, &on);
    let after = json!(got(&world)).to_string();
    for (what, all) in [("the question", read), ("what waits", kept), ("the files after", after)] {
        assert!(!all.contains("marzipan"), "{what}: {all}");
    }
    assert_eq!(stored(&world, "types/order/collection.views").kind.does.len(), 1);
}

/// A line that only some programs end there. If such a rule counts, it was read.
///
/// Scenario: space-code: The yes
#[test]
fn a_rule_behind_a_comment_is_read_if_it_counts() {
    let world = in_memory();
    nursery(&world);
    for end in ["\r", "\u{85}", "\u{2028}", "\u{b}", "\u{c}"] {
        let rules = format!(
            "# Nothing here{end}[[rule]]{end}says = \"Tidy up\"{end}when = {{ approved = true }}{end}then = {{ task = \"Send it\" }}\n"
        );
        let Ok(on) = order(&world, "title = \"Order\"\n", &rules) else { continue };
        let read = question(&read(&world, &ana(), &on));
        let kept = json!(world.get(on.as_str()).unwrap().fact.value).to_string();
        assert_eq!(kept.contains("Send it"), read.contains("Send it"), "{end:?}: {read}");
    }
}

// More than one page

/// Scenario: space-code: The yes
#[test]
fn one_rule_among_very_many_changes_is_read() {
    let world = in_memory();
    nursery(&world);
    let rule = |number: usize| {
        format!(
            "[[rule]]\nsays = \"Says-{number}.\"\nwhen = {{ approved = true }}\nthen = {{ task = \"Does-{number}.\" }}\n\n"
        )
    };
    let choices: Vec<String> = (0..150).map(|number| format!("\"Choice-{number}.\"")).collect();
    let on = hand(&world, |here| {
        for number in 0..100 {
            let kind = format!("title = \"Kind {number}\"\n");
            here.insert(format!("types/kind-{number}/kind.toml"), kind);
        }
        let all = format!(
            "title = \"Last\"\n\n[[property]]\nname = \"State\"\ntype = \"choice\"\nchoices = [{}]\n",
            choices.join(", ")
        );
        here.insert("types/zz-last/kind.toml".into(), all);
        here.insert("types/zz-last/rules.toml".into(), (0..50).map(rule).collect());
        here.insert("types/zz-last/begins.md".into(), format!("{}The end.\n", "Write here.\n".repeat(5_000)));
    });
    let read = read(&world, &ana(), &on);
    let all = question(&read);
    for number in 0..150 {
        assert!(all.contains(&format!("Choice-{number}.")), "choice {number}");
    }
    for number in 0..50 {
        let one = read.differs.iter().find(|one| one.says.contains(&format!("Says-{number}.")));
        assert!(one.is_some_and(|one| one.look && one.says.contains(&format!("Does-{number}."))), "{number}");
    }
    assert!((0..100).all(|number| all.contains(&format!("Kind {number}"))) && all.contains("The end."));
}

// What stands on a page already

/// The page of a kind can be something else than a text. The folder does not have it, so whoever writes a text there does not
/// know that they write over it.
///
/// Scenario: space-code: A file on the page of a kind
#[test]
fn a_page_that_is_no_text_does_not_go_unseen() {
    let mut wrong = Vec::new();
    for words in ["", "Where it grows.\n"] {
        let world = in_memory();
        nursery(&world);
        world.put("types/bed", fact("Bed", &json!({"html": "<p>A drawing of all beds</p>"})));
        let write = |here: &mut SpaceText| drop(here.insert("types/bed/README.md".into(), words.into()));
        let got = got(&world);
        assert!(!got.contains_key("types/bed/README.md"), "{got:?}");
        let mut here = got.clone();
        write(&mut here);
        let ask = HandInSpace { title: "A small change".into(), got, here };
        let Ok(done) = block_on(world.team.hand_in(&agent("writer"), &ask, sees_all)) else { continue };
        let Some(on) = done.hand_in.map(|one| one.key) else { continue };
        let read = read(&world, &ana(), &on);
        yes(&world, &on);
        let stays = world.get("types/bed").unwrap().fact.value["_artifact"]["body"].get("html").is_some();
        let is_told = read.texts.iter().any(|one| one.before.is_some())
            || read.differs.iter().any(|one| one.how != WillBe::New);
        if !stays && !is_told {
            wrong.push(format!("with {words:?} Ana read {:?} and {:?}", read.differs, read.texts));
        }
    }
    assert!(wrong.is_empty(), "the drawing is gone, and nobody was told:\n{}", wrong.join("\n"));
}

/// Scenario: space-code: A kind in the trash
#[test]
fn a_beginning_in_the_trash_does_not_come_back_unseen() {
    let world = in_memory();
    nursery(&world);
    let mut begins = text("Variety", "Send all of it outside.\n");
    begins.value["_artifact"]["trashed"] = json!(true);
    world.put("types/variety/begins", begins);
    let new = |here: &mut SpaceText| {
        here.insert("types/variety/begins.md".into(), "Write what it is.\n".into());
    };
    let Ok(on) = try_hand(&world, &agent("writer"), new) else { return };
    let ask = says(&world, &ana(), &on, true);
    let read = question(&read(&world, &ana(), &on));
    if decide(&world, &ana(), &ask).is_ok() {
        assert!(read.contains("trash"), "a page came back from the trash, and Ana read only:\n{read}");
    }
}
