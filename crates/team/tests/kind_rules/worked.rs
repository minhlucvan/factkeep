//! Rules that wait for a value that is worked out, also from other pages.

use std::sync::{Arc, Mutex};

use factkeep_contract::{Artifact, FactId, Store, Task};
use factkeep_team::Team;
use factkeep_team::shapes::{KindsActed, Made, Push, Who};
use serde_json::{Value, json};

use super::{A_DAY, KIND, VIEWS, acts, acts_as, yes};
use crate::common::{World, agent, ana, block_on, key, made, nothing};

crate::over_both! {
    a_sum_falls_below_a_limit
    pages_that_the_approver_may_not_read
    a_task_for_somebody_who_reads_less
    a_right_comes_and_goes
    one_change_moves_many_sums
    the_work_on_the_task_of_a_rule
    it_fell_while_nothing_ran
    a_worked_out_day_comes
    another_page_changes_what_counts
    a_value_that_changes_at_all
}

const LOT: &str = "types/lot";

/// What a kind has beside it.
fn beside<S: Store>(world: &World<S>, kind: &str, views: &Value) {
    let at = format!("{kind}/collection.views");
    let saw = world.get(&at).map(|record| record.version);
    let artifact = json!({"_artifact": {"title": "Views", "body": {"json": views}}});
    let mut artifacts = vec![Made { key: key(&at), saw, artifact }];
    if saw.is_none() && kind.starts_with("types/") {
        artifacts.push(made(kind, None, "A kind.\n"));
    }
    world.push(&ana(), &Push { artifacts, ..nothing(None) }).unwrap();
}

fn below() -> Value {
    json!({"id": "low", "words": "When Good falls below 100 g, sow again", "on": true, "rule": {
        "when": {"becomes": {"property": "g", "test": "under", "value": "100"}},
        "then": {"task": {"words": "Sow again"}}}})
}

/// Varieties with the sum of their lots, and this rule of Ana.
fn with_rule<S: Store>(world: &World<S>, rule: &Value) {
    beside(world, KIND, &json!({"format": 3, "properties": []}));
    let has = json!([
        {"id": "w", "name": "Weight", "field": "weight", "type": "number"},
        {"id": "v", "name": "Variety", "field": "variety", "type": "page", "to": {"key": KIND}},
    ]);
    beside(world, LOT, &json!({"format": 3, "properties": has}));
    beside(world, "lots", &json!({"format": 2, "gives": {"type": {"key": LOT}}}));
    let has = json!([
        {"id": "g", "name": "Good", "field": "good", "type": "number",
            "from": {"kind": {"key": LOT}, "through": "v", "how": "sum", "field": "w"}},
        {"id": "l", "name": "Last checked", "field": "last", "type": "date"},
        {"id": "n", "name": "Next check", "field": "next", "type": "date", "formula": "{l} + 90"},
        {"id": "c", "name": "Contact", "field": "contact", "type": "who"},
    ]);
    beside(world, KIND, &json!({"format": 4, "properties": has, "kind": {"does": [rule]}}));
    let id = rule["id"].as_str().unwrap();
    yes(world, id, world.get(VIEWS).unwrap().version).unwrap();
}

fn write<S: Store>(world: &World<S>, who: &Who, pages: &[(&str, String)]) {
    let one = |(at, text): &(&str, String)| {
        made(at, world.get(at).map(|record| record.version.0), &format!("---\n{text}\n---\n\nIt grows.\n"))
    };
    let artifacts = pages.iter().map(one).collect();
    world.push(who, &Push { artifacts, ..nothing(None) }).unwrap();
}

fn lot<S: Store>(world: &World<S>, name: &str, of: &str, weight: u32) {
    write(world, &ana(), &[(&format!("lots/{name}"), weighs(of, weight))]);
}

/// Varieties and their lots, in one commit. A variety without a lot has 0 g, as its page shows, and that is below any limit.
fn starts<S: Store>(world: &World<S>, all: &[(&str, &str, u32)]) {
    let mut pages: std::collections::BTreeMap<String, String> =
        all.iter().map(|(_, of, _)| (format!("varieties/{of}"), "type: variety".into())).collect();
    pages.extend(all.iter().map(|(name, of, weight)| (format!("lots/{name}"), weighs(of, *weight))));
    let pages: Vec<_> = pages.iter().map(|(at, text)| (at.as_str(), text.clone())).collect();
    write(world, &ana(), &pages);
}

fn weighs(of: &str, weight: u32) -> String {
    format!("variety: \"[[varieties/{of}]]\"\nweight: {weight}")
}

fn variety<S: Store>(world: &World<S>, name: &str) {
    write(world, &ana(), &[(&format!("varieties/{name}"), "type: variety".into())]);
}

fn tasks<S: Store>(world: &World<S>, acted: &KindsActed) -> Vec<Task> {
    acted.made.iter().map(|task| world.task(task)).collect()
}

/// The same facts after a restart.
fn again<S: Store>(world: &World<S>) -> Team<S> {
    Team::new(Arc::clone(&world.store), Arc::clone(&world.clock))
}

/// Scenario: computed-values: Below a limit
fn a_sum_falls_below_a_limit<S: Store>(world: World<S>) {
    with_rule(&world, &below());
    starts(&world, &[("one", "krim", 60), ("two", "krim", 60)]);
    assert_eq!(
        acts(&world),
        KindsActed::default(),
        "one commit is one change, and 60 alone never stood there"
    );
    lot(&world, "one", "krim", 55);
    assert_eq!(acts(&world), KindsActed::default(), "115 is enough");
    lot(&world, "two", "krim", 35);
    let acted = acts(&world);
    let [task] = &tasks(&world, &acted)[..] else { panic!("{acted:?}") };
    assert_eq!((&*task.title, &*task.asked_by), ("Sow again", "people/ana"));
    assert_eq!(task.page, Some(key("varieties/krim")));
    let inputs: Vec<_> = task.inputs.iter().map(|input| (input.key.as_str(), input.version)).collect();
    let two = world.get("lots/two").unwrap().version;
    assert_eq!((inputs[0].0, inputs[1]), ("varieties/krim", ("lots/two", Some(two))));
    assert!(task.goal.contains("version 2 of `lots/two`"), "{}", task.goal);
    assert!(!task.goal.contains("90") && !task.goal.contains("grows"), "{}", task.goal);
    // It fell already.
    lot(&world, "two", "krim", 30);
    assert_eq!(acts(&world), KindsActed::default());
    assert_eq!(acts_as(&again(&world)), KindsActed::default());
    // It goes up and down between two looks: each time counts, as with a written value.
    for weight in [80, 30, 80, 30] {
        lot(&world, "two", "krim", weight);
    }
    assert_eq!(acts(&world).made.len(), 2);
}

/// Scenario: computed-values: Pages that the approver may not read
fn pages_that_the_approver_may_not_read<S: Store>(world: World<S>) {
    with_rule(&world, &below());
    starts(&world, &[("open", "krim", 120)]);
    lot(&world, "closed", "krim", 500);
    let id = world.get("lots/closed").unwrap().id.unwrap();
    let team = again(&world)
        .with_walls(move |who: &Who, page: &FactId| who.name.as_str() != "people/ana" || *page != id);
    assert_eq!(acts_as(&team), KindsActed::default());
    // For Tom it falls from 620 to 121. Ana sees 120 all the time.
    lot(&world, "closed", "krim", 1);
    assert_eq!(acts_as(&team), KindsActed::default());
    lot(&world, "closed", "krim", 500);
    lot(&world, "open", "krim", 90);
    let made = acts_as(&team).made;
    assert_eq!(made.len(), 1, "for Ana it is 90 now, whatever else there is");
    let says = serde_json::to_string(&world.task(&made[0])).unwrap();
    assert!(says.contains("lots/open") && !says.contains("closed"), "{says}");
    // Without the kind of the lots they are nothing to Ana, and no sum falls because of that.
    let kinds = [LOT, "types/lot/collection.views"].map(|at| world.get(at).unwrap().id.unwrap());
    for kind in kinds {
        lot(&world, "open", "krim", 120);
        let team = again(&world).with_walls(move |_: &Who, page: &FactId| *page != kind);
        lot(&world, "open", "krim", 90);
        assert_eq!(acts_as(&team), KindsActed::default());
    }
}

/// Scenario: computed-values: Pages that the approver may not read
fn a_task_for_somebody_who_reads_less<S: Store>(world: World<S>) {
    let mut rule = below();
    rule["rule"]["then"]["task"]["for"] = json!({"is": "people/tom"});
    with_rule(&world, &rule);
    starts(&world, &[("one", "krim", 120)]);
    let id = world.get("lots/one").unwrap().id.unwrap();
    let team = again(&world)
        .with_walls(move |who: &Who, page: &FactId| who.name.as_str() != "people/tom" || *page != id);
    lot(&world, "one", "krim", 90);
    let made = acts_as(&team).made;
    let task = world.task(&made[0]);
    assert_eq!((task.agent, task.inputs.len()), (Some(key("people/tom")), 1));
    assert!(!task.goal.contains("lots/"), "{}", task.goal);
}

/// Scenario: computed-values: The right of the approver changes
fn a_right_comes_and_goes<S: Store>(world: World<S>) {
    with_rule(&world, &below());
    starts(&world, &[("one", "krim", 120)]);
    lot(&world, "minus", "krim", 0);
    write(&world, &ana(), &[("lots/minus", "variety: \"[[varieties/krim]]\"\nweight: -30".into())]);
    let id = world.get("lots/minus").unwrap().id.unwrap();
    let closed = Arc::new(Mutex::new(true));
    let is_closed = Arc::clone(&closed);
    let team =
        again(&world).with_walls(move |_: &Who, page: &FactId| *page != id || !*is_closed.lock().unwrap());
    for shut in [true, false, true, false] {
        *closed.lock().unwrap() = shut;
        assert_eq!(acts_as(&team), KindsActed::default(), "no page changed");
        starts(&world, &[("other", "ito", 300)]);
    }
}

/// Scenario: computed-values: One change moves many sums
fn one_change_moves_many_sums<S: Store>(world: World<S>) {
    with_rule(&world, &below());
    let all: Vec<String> = (0..150).map(|at| format!("varieties/v{at}")).collect();
    let pages: Vec<_> = all.iter().map(|at| (at.as_str(), "type: variety".to_owned())).collect();
    let all: Vec<String> = all.iter().map(|at| format!("\"[[{at}]]\"")).collect();
    let text = |weight: u32| format!("variety: [{}]\nweight: {weight}", all.join(", "));
    write(&world, &ana(), &[&pages[..], &[("lots/all", text(120))]].concat());
    assert_eq!(acts(&world), KindsActed::default());
    write(&world, &ana(), &[("lots/all", text(90))]);
    let acted = acts(&world);
    assert_eq!((acted.made.len(), acted.stopped.len()), (100, 1));
    for _ in 0..3 {
        assert_eq!(acts(&world), KindsActed::default());
    }
    assert_eq!(acts_as(&again(&world)), KindsActed::default());
}

/// Scenario: computed-values: The work on the task of a rule
fn the_work_on_the_task_of_a_rule<S: Store>(world: World<S>) {
    with_rule(&world, &below());
    starts(&world, &[("one", "krim", 120)]);
    lot(&world, "one", "krim", 90);
    let task = acts(&world).made.remove(0);
    let worker = agent("worker");
    let mut held = world.claim_named(&worker, &task).unwrap().held;
    for weight in [120, 90, 120, 90] {
        let saw = world.get("lots/one").map(|record| record.version.0);
        let text = format!("---\n{}\n---\n", weighs("krim", weight));
        let push = Push { artifacts: vec![made("lots/one", saw, &text)], ..nothing(Some(&held)) };
        held = world.push(&worker, &push).unwrap().held.unwrap_or(held);
        if weight == 120 {
            assert_eq!(acts(&world), KindsActed::default());
        }
    }
    assert_eq!(acts(&world), KindsActed::default());
    lot(&world, "one", "krim", 120);
    lot(&world, "one", "krim", 90);
    assert_eq!(acts(&world).made.len(), 1);
    // The same if it only moves a page. A person who moves one is heard.
    lot(&world, "one", "krim", 120);
    let (writes, expected) = world.plan("lots/one", "notes/one");
    block_on(world.team.write(&worker, writes, expected)).unwrap();
    assert_eq!(acts(&world), KindsActed::default());
    world.move_page("notes/one", "lots/one");
    world.move_page("lots/one", "notes/one");
    assert_eq!(acts(&world).made.len(), 1);
}

/// Scenario: computed-values: It fell while nothing ran
fn it_fell_while_nothing_ran<S: Store>(world: World<S>) {
    with_rule(&world, &below());
    starts(&world, &[("one", "krim", 120), ("two", "ito", 120)]);
    assert_eq!(acts(&world), KindsActed::default());
    lot(&world, "one", "krim", 90);
    lot(&world, "two", "ito", 110);
    let pages: Vec<_> = tasks(&world, &acts_as(&again(&world))).into_iter().map(|task| task.page).collect();
    assert_eq!(pages, [Some(key("varieties/krim"))]);
    assert_eq!(acts_as(&again(&world)), KindsActed::default());
    // More than one look works out one by one. It finds some of the falls, tells of none twice, and comes to an end.
    for _ in 0..70 {
        lot(&world, "two", "ito", 90);
        lot(&world, "two", "ito", 110);
    }
    let team = again(&world);
    let mut all = 0;
    for _ in 0..20 {
        let acted = acts_as(&team);
        assert!(acted.stopped.is_empty());
        all += acted.made.len();
    }
    assert!((1..=70).contains(&all), "{all}");
    assert_eq!(acts_as(&again(&world)), KindsActed::default());
}

/// Scenario: computed-values: A worked-out day comes
fn a_worked_out_day_comes<S: Store>(world: World<S>) {
    let tell = json!({"id": "check", "words": "Tell the contact a week before the next check", "on": true, "rule": {
        "when": {"before": {"property": "n", "days": 7}},
        "then": {"tell": {"words": "A check is near", "for": {"property": "c"}}}}});
    with_rule(&world, &tell);
    let checked = |name: &str, last: &str| {
        let text = format!("type: variety\nlast: {last}\ncontact: people/tom");
        write(&world, &ana(), &[(&format!("varieties/{name}"), text)]);
    };
    // The next check is on the 10th, and a week before is the 3rd.
    checked("krim", "2025-12-10");
    assert_eq!(acts(&world), KindsActed::default());
    world.later(3 * A_DAY);
    let acted = acts(&world);
    let whom: Vec<_> = tasks(&world, &acted).into_iter().map(|task| (task.agent, task.page)).collect();
    assert_eq!(whom, [(Some(key("people/tom")), Some(key("varieties/krim")))]);
    assert_eq!(acts(&world), KindsActed::default());
    // One that is near already, and one that is long over.
    checked("ito", "2025-12-08");
    checked("old", "2025-10-08");
    assert_eq!(acts(&world).made.len(), 1);
    world.later(A_DAY);
    assert_eq!(acts(&world), KindsActed::default());
}

/// Scenario: computed-values: Another page changes what a sum counts
fn another_page_changes_what_counts<S: Store>(world: World<S>) {
    with_rule(&world, &below());
    for name in ["krim", "ito", "roma"] {
        starts(&world, &[(&format!("{name}-a"), name, 60), (&format!("{name}-b"), name, 60)]);
    }
    lot(&world, "spare", "zhu", 150);
    assert_eq!(acts(&world), KindsActed::default());
    let whose = || -> Vec<_> {
        tasks(&world, &acts(&world)).into_iter().map(|task| task.page.unwrap().to_string()).collect()
    };
    let mut fact = world.get("lots/krim-a").unwrap().fact;
    let mut page = Artifact::read(&fact).unwrap().unwrap();
    page.trashed = true;
    fact.value = page.to_value();
    world.put("lots/krim-a", fact);
    assert_eq!(whose(), ["varieties/krim"]);
    lot(&world, "ito-a", "zhu", 60);
    assert_eq!(whose(), ["varieties/ito"]);
    world.move_page("lots/roma-a", "notes/roma-a");
    assert_eq!(whose(), ["varieties/roma"]);
    // A page that moves is the same page, and so is the one that a link still names by its old address.
    world.move_page("varieties/roma", "varieties/lazio");
    world.move_page("notes/roma-a", "lots/roma-a");
    assert_eq!(whose(), [""; 0]);
    world.move_page("lots/roma-a", "notes/roma-a");
    assert_eq!(whose(), ["varieties/lazio"]);
    // Zhu is no page yet, and then it has 210 at once.
    variety(&world, "zhu");
    assert_eq!(whose(), [""; 0]);
    variety(&world, "empty");
    assert_eq!(whose(), ["varieties/empty"], "its page shows 0 g");
}

/// Scenario: computed-values: Below a limit
fn a_value_that_changes_at_all<S: Store>(world: World<S>) {
    let mut rule = below();
    rule["rule"]["when"] = json!({"changes": {"property": "g"}});
    with_rule(&world, &rule);
    starts(&world, &[("one", "krim", 120)]);
    assert_eq!(acts(&world).made.len(), 1, "it has a value now");
    // Nobody may write a number there. A program of before could, and it does not count.
    let mut fact = world.get("varieties/krim").unwrap().fact;
    let text = json!("---\ntype: variety\ngood: 7\n---\n\nIt grows.\n");
    fact.value["_artifact"]["body"]["markdown"] = text;
    world.put("varieties/krim", fact);
    assert_eq!(acts(&world), KindsActed::default());
    lot(&world, "one", "krim", 90);
    assert_eq!(acts(&world).made.len(), 1);
}

/// What a look costs, and what a commit costs without one. Run it with
/// `cargo test --release -p factkeep-team --test kind_rules what_a_look_costs -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn what_a_look_costs() {
    let folder = tempfile::tempdir().unwrap();
    let world = crate::common::in_a_file(&folder);
    let middle = |what: &str, all: &mut dyn FnMut()| {
        let mut took: Vec<_> = (0..9)
            .map(|_| {
                let start = std::time::Instant::now();
                all();
                start.elapsed()
            })
            .collect();
        took.sort();
        println!("{what}: {:?}", took[4]);
    };
    let fill = |world: &World<_>| {
        let pages: Vec<String> = (0..100).map(|at| format!("varieties/v{at}")).collect();
        let pages: Vec<_> = pages.iter().map(|at| (at.as_str(), "type: variety".to_owned())).collect();
        write(world, &ana(), &pages);
        let lots: Vec<_> = (0..10_000)
            .map(|at| (format!("lots/l{at}"), weighs(&format!("v{}", at % 100), 10 + at % 7)))
            .collect();
        for part in lots.chunks(250) {
            let part: Vec<_> = part.iter().map(|(at, text)| (at.as_str(), text.clone())).collect();
            write(world, &ana(), &part);
        }
    };
    fill(&world);
    // The rule counts from here on.
    with_rule(&world, &below());
    let mut weight = 100;
    let mut change = |to: Option<u32>| {
        weight = to.unwrap_or(weight + 1);
        lot(&world, "l5", "v5", weight);
    };
    middle("a commit", &mut || change(None));
    let first = std::time::Instant::now();
    acts(&world);
    println!("the first look after a start: {:?}", first.elapsed());
    middle("a commit and a look, nothing falls", &mut || {
        change(None);
        assert_eq!(acts(&world), KindsActed::default());
    });
    middle("a look after a page that counts nowhere", &mut || {
        write(&world, &ana(), &[("notes/x", "it: grows".into())]);
        assert_eq!(acts(&world), KindsActed::default());
    });
    middle("a look and nothing new", &mut || assert_eq!(acts(&world), KindsActed::default()));
    for _ in 0..40 {
        change(None);
    }
    let many = std::time::Instant::now();
    acts(&world);
    println!("a look after 40 commits: {:?}", many.elapsed());
}
