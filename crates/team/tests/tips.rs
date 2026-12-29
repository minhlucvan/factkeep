//! What agents learn: who gets a tip, what it did, and what ends it.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;

use common::{World, agent, ana, at, block_on, done, key, made, new, nothing, who};
use factkeep_contract::{Act, Key, Kind, State, Status, Store, Version};
use factkeep_team::shapes::{
    Claimed, Count, Doubt, GiveUp, Given, Held, Made, NewTask, Push, Reach, Role, TipLine, TipsAsk, Who,
};
use factkeep_team::{Error, Team};
use serde_json::json;

over_both! {
    an_agent_writes_down_what_it_learned
    a_part_has_no_words
    an_agent_comes_back
    another_agent_works_in_the_same_scope
    a_better_version_waits
    a_refused_version_does_not_end_an_approved_one
    many_tips_fit
    a_tip_belongs_elsewhere
    a_task_demands_a_tip
    an_agent_names_what_it_never_had
    a_result_is_approved
    nobody_decided_yet
    a_person_changes_their_mind
    five_in_a_row
    a_tip_was_wrong
    a_shadow_goes_to_nobody_by_the_next_task
    a_plain_fact_hides_no_tip
    one_that_cannot_help_stops_nobody
    the_list_says_who_used_it
    a_person_writes_for_one_agent
    no_agent_writes_for_another
}

fn learned(name: &str, saw: Option<u64>, when: &str) -> Made {
    let tip = json!({"title": name, "when": when, "do": "Look twice", "why": "It was wrong once",
        "ends_if": "It is right ten times"});
    Made { key: key(name), saw: saw.map(Version), artifact: json!({"_tip": tip}) }
}

/// Writes tips without a task.
fn learn<S: Store>(world: &World<S>, who: &Who, all: Vec<Made>) {
    world.push(who, &Push { artifacts: all, ..nothing(None) }).unwrap();
}

/// A claim of a new task in `prices`.
fn claim<S: Store>(world: &World<S>, who: &Who, name: &str) -> Claimed {
    let task = NewTask { scope: Some(key("prices")), ..new(name) };
    let task = world.assign(vec![task]).remove(0);
    world.claim_named(who, &task).unwrap()
}

/// Which tips came, at which version, and whether they are approved.
fn came(claimed: &Claimed) -> Vec<(&str, u64, bool)> {
    let kept = &claimed.task.tips.given;
    let same = |(given, kept): (&Given, &factkeep_contract::Applied)| {
        (&given.key, given.version, given.approved) == (&kept.key, kept.version, kept.approved)
    };
    assert!(kept.len() == claimed.tips.len() && claimed.tips.iter().zip(kept).all(same));
    claimed.tips.iter().map(|one| (one.key.as_str(), one.version.0, one.approved)).collect()
}

/// Finishes a new task in `prices` that used this tip and made `prices/NAME`.
fn use_it<S: Store>(world: &World<S>, who: &Who, name: &str, tip: (&str, u64)) -> Key {
    let claimed = claim(world, who, name);
    let result = format!("prices/{name}");
    let push = Push {
        used: vec![at(tip.0, tip.1)],
        artifacts: vec![made(&result, None, "words")],
        ..done(&claimed.held)
    };
    world.push(who, &push).unwrap();
    key(&result)
}

fn list<S: Store>(team: &Team<S>, who: &Who) -> Vec<TipLine> {
    block_on(team.tips(who, &TipsAsk::default())).unwrap().tips
}

fn count<S: Store>(world: &World<S>, helped: usize, judged: usize) {
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    for team in [&world.team, &fresh] {
        assert_eq!(list(team, &ana())[0].count, Count { helped, judged });
    }
}

const HERE: &str = "prices/tips/a";

/// Scenario: tips: An agent writes down what it learned
fn an_agent_writes_down_what_it_learned<S: Store>(world: World<S>) {
    let me = agent("writer");
    world.push(&ana(), &Push { artifacts: vec![made("prices/list", None, "x")], ..nothing(None) }).unwrap();
    let input = factkeep_contract::Input { key: key("prices/list"), version: None, newest: false };
    let task = NewTask { scope: Some(key("prices")), inputs: vec![input], ..new("t") };
    let held = world.claim_named(&me, &world.assign(vec![task])[0]).unwrap().held;
    let push = Push { artifacts: vec![learned(HERE, None, "Always")], ..nothing(Some(&held)) };
    let pushed = world.push(&me, &push).unwrap();
    assert_eq!(pushed.written, [at(HERE, 1)]);
    let fact = world.get(HERE).unwrap().fact;
    assert_eq!((fact.status, fact.kind), (Status::Proposed, Kind::Derived));
    assert_eq!(fact.evidence[0].source, held.task.to_string());
    assert!(fact.rests_on.is_empty(), "a new input does not make it stale");
    let task = world.task(&held.task);
    assert_eq!((task.tips.learned, task.outputs), (vec![at(HERE, 1)], vec![]));
    // It is something to show for the work, also without a note.
    let push = Push { note: String::new(), ..done(&pushed.held.unwrap()) };
    world.push(&me, &push).unwrap();
}

/// Scenario: tips: A part has no words
fn a_part_has_no_words<S: Store>(world: World<S>) {
    let before = world.last();
    let mut empty = learned(HERE, None, "Always");
    empty.artifact["_tip"]["ends_if"] = json!("");
    let mut elsewhere = learned("prices/a", None, "Always");
    elsewhere.artifact["_tip"]["title"] = json!("Good");
    for (bad, part) in [(empty, "`ends_if`"), (elsewhere, "/tips/")] {
        let good = made("prices/may", None, "words");
        let push = Push { artifacts: vec![good, bad.clone()], ..nothing(None) };
        let refused = world.push(&agent("writer"), &push).unwrap_err();
        assert!(refused.to_string().contains(part), "{refused}");
        let fact = factkeep_contract::Fact::new(bad.artifact, Kind::Derived, Status::Proposed);
        let write = factkeep_contract::Write::new(bad.key.clone(), fact);
        let expected = factkeep_contract::Expected { key: bad.key, version: None };
        let refused = block_on(world.team.write(&agent("writer"), vec![write], vec![expected])).unwrap_err();
        assert!(refused.to_string().contains(part), "{refused}");
    }
    assert_eq!(world.last(), before);
}

/// Scenario: tips: An agent comes back
fn an_agent_comes_back<S: Store>(world: World<S>) {
    let claimed = claim(&world, &agent("writer"), "first");
    let push = Push { artifacts: vec![learned(HERE, None, "Always")], ..done(&claimed.held) };
    world.push(&agent("writer"), &push).unwrap();
    let back = who("agents/writer", Role::Work, "two");
    let claimed = claim(&world, &back, "second");
    assert_eq!(came(&claimed), [(HERE, 1, false)]);
    assert_eq!(claimed.tips[0].tip.when, "Always");
    // Whoever claims what it holds already, such as after a crash, gets the same again.
    assert_eq!(world.claim_named(&back, &claimed.held.task).unwrap(), claimed);
    let renewed = block_on(world.team.renew(&back, &claimed.held, None)).unwrap();
    assert_eq!(renewed.task.tips, claimed.task.tips);
}

/// Scenario: tips: Another agent works in the same scope
fn another_agent_works_in_the_same_scope<S: Store>(world: World<S>) {
    learn(&world, &agent("writer"), vec![learned(HERE, None, "Always")]);
    assert_eq!(came(&claim(&world, &agent("reader"), "a")), []);
    assert_eq!(came(&claim(&world, &ana(), "b")), []);
    // Anyone who may read can look it up.
    let line = list(&world.team, &who("people/tom", Role::Read, "one")).remove(0);
    assert_eq!((line.reach, line.by.as_deref()), (Reach::Shadow, Some("agents/writer")));
    world.judge(HERE, 1, Act::Approve);
    assert_eq!(came(&claim(&world, &agent("reader"), "c")), [(HERE, 1, true)]);
    assert_eq!(list(&world.team, &ana())[0].reach, Reach::Proven);
}

/// Scenario: tips: A better version waits
fn a_better_version_waits<S: Store>(world: World<S>) {
    let me = agent("writer");
    learn(&world, &me, vec![learned(HERE, None, "Always")]);
    world.judge(HERE, 1, Act::Approve);
    learn(&world, &me, vec![learned(HERE, Some(1), "In May")]);
    let mine = claim(&world, &me, "a");
    assert_eq!((came(&mine), mine.tips[0].tip.when.as_str()), (vec![(HERE, 2, false)], "In May"));
    assert_eq!(came(&claim(&world, &agent("reader"), "b")), [(HERE, 1, true)]);
    let line = list(&world.team, &ana()).remove(0);
    assert_eq!((line.version, line.waits, line.reach), (Version(1), Some(Version(2)), Reach::Proven));
}

/// What a person approved goes to every agent, until they take exactly that back.
fn a_refused_version_does_not_end_an_approved_one<S: Store>(world: World<S>) {
    let me = agent("writer");
    learn(&world, &me, vec![learned(HERE, None, "Always")]);
    learn(&world, &me, vec![learned(HERE, Some(1), "In May")]);
    // Its writer has replaced version 1, so that does not come back.
    world.judge(HERE, 2, Act::Refuse);
    assert_eq!(came(&claim(&world, &me, "a")), []);
    let line = list(&world.team, &ana()).remove(0);
    assert_eq!((line.reach, line.version), (Reach::Retired, Version(2)));
    assert!(line.why.unwrap().contains("refused version 2"));
    world.judge(HERE, 1, Act::Approve);
    for (name, who) in [("b", &me), ("c", &agent("reader"))] {
        assert_eq!(came(&claim(&world, who, name)), [(HERE, 1, true)]);
    }
    // A better one is a new start for its writer.
    learn(&world, &me, vec![learned(HERE, Some(2), "In June")]);
    assert_eq!(came(&claim(&world, &me, "d")), [(HERE, 3, false)]);
    world.judge(HERE, 1, Act::Refuse);
    assert_eq!(came(&claim(&world, &agent("reader"), "e")), []);
}

/// Scenario: tips: Many tips fit
fn many_tips_fit<S: Store>(world: World<S>) {
    let me = agent("writer");
    let place = |name: &str| format!("prices/tips/{name}");
    let all = ["a", "b", "c", "d", "e", "f"].map(|name| {
        let when = if name == "e" { "Someone wants thursday" } else { "Never" };
        learned(&place(name), None, when)
    });
    learn(&world, &me, all.into_iter().chain([learned("tips/g", None, "Never")]).collect());
    world.judge("prices/tips/f", 1, Act::Approve);
    world.judge("tips/g", 1, Act::Approve);
    use_it(&world, &me, "good", ("prices/tips/c", 1));
    world.judge("prices/good", 1, Act::Approve);
    use_it(&world, &me, "bad", ("prices/tips/a", 1));
    world.judge("prices/bad", 1, Act::Refuse);
    let task = NewTask { goal: "Do it by THURSDAY.".into(), scope: Some(key("prices")), ..new("t") };
    let task = world.assign(vec![task]).remove(0);
    let claimed = world.claim_named(&me, &task).unwrap();
    // The approved ones, then the one with a word of the task, then the one that helped, then by key.
    let names: Vec<_> =
        came(&claimed).iter().map(|one| one.0.rsplit('/').next().unwrap().to_owned()).collect();
    assert_eq!((names.join(""), claimed.task.tips.more), ("fgecb".into(), 2));
    assert_eq!(claimed.tips[3].count, Count { helped: 1, judged: 1 });
    assert_eq!(claimed.tips[4].count, Count::default());
}

/// Scenario: tips: A tip belongs elsewhere
fn a_tip_belongs_elsewhere<S: Store>(world: World<S>) {
    let me = agent("writer");
    let places = ["reports", "prices-old", "prices/energy"];
    learn(&world, &me, places.map(|place| learned(&format!("{place}/tips/a"), None, "x")).into());
    assert_eq!(came(&claim(&world, &me, "a")), []);
    learn(&world, &who("agents/writer", Role::Work, "two"), vec![learned("tips/all", None, "x")]);
    assert_eq!(came(&claim(&world, &me, "b")), [("tips/all", 1, false)]);
    // Those of the workspace come with a task without a scope too.
    let task = world.assign(vec![new("c")]).remove(0);
    assert_eq!(came(&world.claim_named(&me, &task).unwrap()), [("tips/all", 1, false)]);
    let ask = TipsAsk { scope: Some(key("prices")) };
    let here = block_on(world.team.tips(&me, &ask)).unwrap().tips;
    assert_eq!(here.iter().map(|one| one.key.as_str()).collect::<Vec<_>>(), ["prices/energy/tips/a"]);
}

/// Scenario: tips: A task demands a tip
fn a_task_demands_a_tip<S: Store>(world: World<S>) {
    let me = agent("writer");
    let hold = |name: &str| -> Held {
        let task = NewTask { needs_tip: true, needs_yes: false, ..new(name) };
        world.claim_named(&me, &world.assign(vec![task])[0]).unwrap().held
    };
    let held = hold("a");
    let before = world.last();
    let push = Push { artifacts: vec![made("prices/may", None, "words")], ..done(&held) };
    let refused = world.push(&me, &push).unwrap_err();
    let Error::Invalid(why) = &refused else { panic!("{refused:?}") };
    assert!(why.contains("name one") && why.contains("write one"), "{why}");
    assert_eq!(world.last(), before);
    // To write one in an earlier push of the task is enough.
    let first = Push { artifacts: vec![learned("tips/a", None, "x")], ..nothing(Some(&held)) };
    let held = world.push(&me, &first).unwrap().held.unwrap();
    world.push(&me, &done(&held)).unwrap();
    let held = hold("b");
    let used = vec![at("tips/a", 1)];
    world.push(&me, &Push { used, ..done(&held) }).unwrap();
    assert_eq!(world.state(&held.task), State::Done);
}

/// Scenario: tips: An agent names what it never had
fn an_agent_names_what_it_never_had<S: Store>(world: World<S>) {
    let me = agent("writer");
    learn(&world, &me, vec![learned(HERE, None, "x")]);
    let held = claim(&world, &me, "t").held;
    world.push(&me, &Push { artifacts: vec![made("prices/list", None, "x")], ..nothing(None) }).unwrap();
    let before = world.last();
    for bad in [at("prices/tips/b", 1), at(HERE, 2), at(HERE, 0), at("prices/list", 1)] {
        let used = vec![at(HERE, 1), bad.clone()];
        let push = Push { used, artifacts: vec![made("prices/may", None, "x")], ..done(&held) };
        let refused = world.push(&me, &push).unwrap_err();
        let named = format!("`{}@{}`", bad.key, bad.version.0);
        assert!(matches!(&refused, Error::Invalid(why) if why.contains(&named)), "{refused:?}");
    }
    let refused = world.push(&me, &Push { used: vec![at(HERE, 1)], ..nothing(None) }).unwrap_err();
    assert!(matches!(&refused, Error::Invalid(why) if why.contains("claim")), "{refused:?}");
    assert_eq!(world.last(), before);
    // Naming it is enough for a push, and naming it twice is once.
    let push = Push { used: vec![at(HERE, 1), at(HERE, 1)], ..nothing(Some(&held)) };
    let held = world.push(&me, &push).unwrap().held.unwrap();
    world.push(&me, &Push { used: vec![at(HERE, 1)], ..done(&held) }).unwrap();
    assert_eq!(world.task(&held.task).tips.used, [at(HERE, 1)]);
}

/// Scenario: tips: A result is approved
fn a_result_is_approved<S: Store>(world: World<S>) {
    let me = agent("writer");
    learn(&world, &me, vec![learned(HERE, None, "x")]);
    use_it(&world, &me, "may", (HERE, 1));
    use_it(&world, &me, "june", (HERE, 1));
    count(&world, 0, 0);
    world.judge("prices/may", 1, Act::Approve);
    count(&world, 1, 1);
    world.judge("prices/june", 1, Act::Refuse);
    count(&world, 1, 2);
    assert_eq!(claim(&world, &me, "t").tips[0].count, Count { helped: 1, judged: 2 });
    // A newer version of the result is other work.
    let again = Push { artifacts: vec![made("prices/june", Some(1), "better")], ..nothing(None) };
    world.push(&me, &again).unwrap();
    world.judge("prices/june", 2, Act::Approve);
    count(&world, 1, 2);
    // A person approves the tip itself. That is no result of the task that wrote it.
    let claimed = claim(&world, &me, "both");
    let used = vec![at(HERE, 1)];
    let artifacts = vec![learned("prices/tips/b", None, "x")];
    world.push(&me, &Push { used, artifacts, ..done(&claimed.held) }).unwrap();
    world.judge("prices/tips/b", 1, Act::Approve);
    count(&world, 1, 2);
}

/// Scenario: tips: Nobody decided yet
fn nobody_decided_yet<S: Store>(world: World<S>) {
    let me = agent("writer");
    learn(&world, &me, vec![learned(HERE, None, "x")]);
    let claimed = claim(&world, &me, "t");
    let artifacts = vec![made("prices/may", None, "x")];
    let note = "The tip helped".into();
    world.push(&me, &Push { used: vec![at(HERE, 1)], artifacts, note, ..done(&claimed.held) }).unwrap();
    count(&world, 0, 0);
    // An agent that writes a decision past the team is no person, and a comment is no decision.
    let mut decision = factkeep_contract::Fact::new(
        json!({"_review": {"act": "approve", "by": "ana"}}),
        Kind::Asserted,
        Status::Supported,
    );
    decision.rests_on = vec![at("prices/may", 1)];
    let by = factkeep_contract::Author { agent: Some("agents/writer".into()), ..Default::default() };
    world.put_as(by, "sys/reviews/prices/may/decision", decision);
    world.judge("prices/may", 1, Act::Comment);
    count(&world, 0, 0);
}

/// Scenario: tips: A person changes their mind
fn a_person_changes_their_mind<S: Store>(world: World<S>) {
    let me = agent("writer");
    learn(&world, &me, vec![learned(HERE, None, "x")]);
    use_it(&world, &me, "may", (HERE, 1));
    use_it(&world, &me, "june", (HERE, 1));
    world.judge("prices/may", 1, Act::Approve);
    world.judge("prices/june", 1, Act::Approve);
    count(&world, 2, 2);
    world.judge("prices/may", 1, Act::Refuse);
    count(&world, 1, 2);
    // Or a person marks the same words as wrong. Then nobody approves them, and nobody refused them.
    let mut wrong = world.get("prices/june").unwrap().fact;
    wrong.status = Status::Wrong;
    let by = factkeep_contract::Author { person: Some("people/ana".into()), ..Default::default() };
    world.put_as(by, "prices/june", wrong);
    count(&world, 0, 1);
}

/// Scenario: tips: Five in a row
fn five_in_a_row<S: Store>(world: World<S>) {
    let me = agent("writer");
    learn(&world, &me, vec![learned(HERE, None, "x")]);
    for number in 0..6 {
        use_it(&world, &me, &format!("r{number}"), (HERE, 1));
    }
    world.judge("prices/r5", 1, Act::Refuse);
    world.judge("prices/r0", 1, Act::Approve);
    for number in 1..5 {
        world.judge(&format!("prices/r{number}"), 1, Act::Refuse);
    }
    assert_eq!(came(&claim(&world, &me, "four")).len(), 1, "one of the last five helped");
    use_it(&world, &me, "last", (HERE, 1));
    world.judge("prices/last", 1, Act::Refuse);
    assert_eq!(came(&claim(&world, &me, "five")), []);
    let line = list(&world.team, &ana()).remove(0);
    assert_eq!((line.reach, line.count), (Reach::Retired, Count { helped: 1, judged: 7 }));
    assert!(line.why.unwrap().contains("last 5"), "it says why");
    // Other words for the same thing are no new start. A person can bring it back.
    learn(&world, &me, vec![learned(HERE, Some(1), "y")]);
    assert_eq!(came(&claim(&world, &me, "words")), []);
    world.judge(HERE, 2, Act::Approve);
    assert_eq!(came(&claim(&world, &agent("reader"), "back")), [(HERE, 2, true)]);
    // Also one that was approved before it stopped helping.
    for number in 0..5 {
        use_it(&world, &me, &format!("s{number}"), (HERE, 2));
        world.judge(&format!("prices/s{number}"), 1, Act::Refuse);
    }
    assert_eq!(came(&claim(&world, &agent("reader"), "again")), []);
    world.judge(HERE, 2, Act::Approve);
    assert_eq!(came(&claim(&world, &agent("reader"), "twice")), [(HERE, 2, true)]);
}

/// Each task counts once for everyone who worked on it.
fn the_list_says_who_used_it<S: Store>(world: World<S>) {
    let (writer, reader) = (agent("writer"), agent("reader"));
    learn(&world, &writer, vec![learned(HERE, None, "x"), learned("prices/tips/b", None, "x")]);
    use_it(&world, &writer, "one", (HERE, 1));
    use_it(&world, &reader, "two", (HERE, 1));
    // Two copies of one agent and then another agent work on the same task, one after the other.
    let first = claim(&world, &writer, "three").held;
    let give_up = |held: &Held| GiveUp { held: held.clone(), note: "No time".into(), drop: false };
    block_on(world.team.give_up(&writer, &give_up(&first))).unwrap();
    let copy = who("agents/writer", Role::Work, "another-run");
    let second = world.claim_named(&copy, &first.task).unwrap().held;
    block_on(world.team.give_up(&copy, &give_up(&second))).unwrap();
    let last = world.claim_named(&reader, &first.task).unwrap().held;
    world.push(&reader, &Push { used: vec![at(HERE, 1)], ..done(&last) }).unwrap();
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    for team in [&world.team, &fresh] {
        let lines = list(team, &reader);
        let expected = [("agents/reader".to_owned(), 2), ("agents/writer".to_owned(), 2)];
        assert_eq!((&lines[0].used_by, &lines[1].used_by), (&expected.into(), &[].into()));
    }
}

/// Scenario: tips: A tip was wrong
fn a_tip_was_wrong<S: Store>(world: World<S>) {
    let me = agent("writer");
    learn(&world, &me, vec![learned(HERE, None, "x")]);
    for name in ["r1", "r2", "r3"] {
        use_it(&world, &me, name, (HERE, 1));
    }
    learn(&world, &me, vec![learned(HERE, Some(1), "y")]);
    use_it(&world, &me, "other", (HERE, 2));
    world.judge("prices/r1", 1, Act::Approve);
    let before = world.get("prices/r2");
    world.judge(HERE, 1, Act::Refuse);
    let doubted = |team: &Team<S>| {
        let person = block_on(team.inbox(&ana())).unwrap().person.unwrap();
        assert_eq!(person.doubted.len(), person.doubted_total);
        person.doubted
    };
    let doubt = |name: &str| Doubt { result: at(name, 1), because: at(HERE, 1) };
    let all = [doubt("prices/r1"), doubt("prices/r2"), doubt("prices/r3")];
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    assert_eq!((doubted(&world.team), doubted(&fresh)), (all.to_vec(), all.to_vec()));
    assert_eq!(block_on(world.team.doubted(&me)).unwrap(), all, "whoever reads may know it");
    assert_eq!((world.get("prices/r2"), world.get("prices/r1").unwrap().version), (before, Version(1)));
    // It is off the list when a person has decided about it again.
    world.judge("prices/r1", 1, Act::Approve);
    world.judge("prices/r2", 1, Act::Refuse);
    assert_eq!(doubted(&world.team), [doubt("prices/r3")]);
    world.judge(HERE, 1, Act::Approve);
    assert_eq!(doubted(&world.team), []);
    assert!(block_on(world.team.inbox(&me)).unwrap().person.is_none());
}

/// The results of a task go to the next one. A tip that no person has seen must not.
fn a_shadow_goes_to_nobody_by_the_next_task<S: Store>(world: World<S>) {
    let tasks = world.assign(vec![new("one"), common::after("two", &["one"])]);
    let held = world.claim_named(&agent("writer"), &tasks[0]).unwrap().held;
    let artifacts = vec![made("may", None, "x"), learned("tips/a", None, "x")];
    world.push(&agent("writer"), &Push { artifacts, ..done(&held) }).unwrap();
    let next = world.claim_named(&agent("reader"), &tasks[1]).unwrap();
    assert_eq!((next.task.inputs.len(), came(&next)), (1, vec![]));
}

/// Another agent writes something else at the same key. That is only its proposal.
fn a_plain_fact_hides_no_tip<S: Store>(world: World<S>) {
    learn(&world, &agent("writer"), vec![learned(HERE, None, "x")]);
    world.judge(HERE, 1, Act::Approve);
    let push = Push { artifacts: vec![made(HERE, Some(1), "no tip")], ..nothing(None) };
    world.push(&agent("other"), &push).unwrap();
    assert_eq!(came(&claim(&world, &agent("reader"), "a")), [(HERE, 1, true)]);
    // Neither can it give anyone else its own words.
    learn(&world, &agent("other"), vec![learned(HERE, Some(2), "mine")]);
    assert_eq!(came(&claim(&world, &agent("writer"), "b")), [(HERE, 1, true)]);
    assert_eq!(came(&claim(&world, &agent("other"), "c")), [(HERE, 3, false)]);
}

/// The place of a tip can hold anything, and the list holds only tips.
fn one_that_cannot_help_stops_nobody<S: Store>(world: World<S>) {
    world.put(HERE, factkeep_contract::Fact::new(5, Kind::Observed, Status::Supported));
    assert_eq!(came(&claim(&world, &agent("writer"), "a")), []);
    assert!(list(&world.team, &ana()).is_empty());
}

const FOR_WRITER: &str = "agents/writer/tips/a";

/// Scenario: bundle-pages: Knowledge from a person
fn a_person_writes_for_one_agent<S: Store>(world: World<S>) {
    learn(&world, &ana(), vec![learned(FOR_WRITER, None, "Always")]);
    assert_eq!(came(&claim(&world, &agent("writer"), "a")), [(FOR_WRITER, 1, false)]);
    let elsewhere = world.assign(vec![NewTask { scope: Some(key("stock")), ..new("b") }]).remove(0);
    let elsewhere = world.claim_named(&agent("writer"), &elsewhere).unwrap();
    assert_eq!(came(&elsewhere), [(FOR_WRITER, 1, false)], "it comes in any scope");
    assert_eq!(came(&claim(&world, &agent("reader"), "c")), []);
    assert_eq!(came(&claim(&world, &agent("writers"), "d")), [], "a longer name is another agent");
    world.judge(FOR_WRITER, 1, Act::Refuse);
    assert_eq!(came(&claim(&world, &agent("writer"), "e")), [], "a no ends it");
}

/// Scenario: bundle-pages: Knowledge from another agent
fn no_agent_writes_for_another<S: Store>(world: World<S>) {
    let before = world.last();
    let push = Push { artifacts: vec![learned(FOR_WRITER, None, "Always")], ..nothing(None) };
    let refused = world.push(&agent("reader"), &push).unwrap_err().to_string();
    assert!(refused.contains("agents/writer") && refused.contains("person"), "{refused}");
    assert_eq!(world.last(), before);
    learn(&world, &agent("writer"), vec![learned(FOR_WRITER, None, "Always")]);
    assert_eq!(came(&claim(&world, &agent("writer"), "a")), [(FOR_WRITER, 1, false)], "its own it may");
}
