//! What a person sees before a yes, and how they take a yes or a no back.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;

use common::{World, after, agent, ana, at, block_on, done, key, made, new, nothing, who};
use factkeep_contract::{
    Act, Artifact, At, CommitId, Dependency, FactId, Key, Review, State, Status, Store, Version,
};
use factkeep_team::shapes::{
    Alike, Decided, Did, JournalAsk, Judge, Judged, NewTask, Push, PutAside, Role, SeenBy, TakeBack,
    TookBack, Waiting, WaitingAsk, Who,
};
use factkeep_team::{Error, Team, is_approved};
use serde_json::json;

over_both! {
    a_changed_page_waits
    a_new_page_waits
    something_closed_rests_on_it
    what_waits_for_it_and_where_it_is_from
    a_draft_for_a_closed_place
    small_changes_come_together
    who_may_not_approve_does_not_ask
    a_yes_is_taken_back
    a_no_is_taken_back
    a_no_whose_task_goes_on_stays
    a_yes_that_was_used_stays
    only_ones_own_and_only_the_newest
    a_placed_draft_is_taken_back
    a_placed_draft_that_changed_stays
    yes_again
    the_view_of_an_earlier_day
    two_proposed_pages_that_nobody_approved
    a_new_team_says_the_same
    a_no_to_a_change_outside_a_task
    the_agent_hands_in_something_better
    a_no_that_opened_a_task_again
    an_agent_wrote_down_a_tip
}

fn page<S: Store>(world: &World<S>, who: &Who, name: &str, saw: Option<u64>, text: &str) {
    world.push(who, &Push { artifacts: vec![made(name, saw, text)], ..nothing(None) }).unwrap();
}

fn waiting<S: Store>(world: &World<S>, who: &Who, name: &str) -> Result<Waiting, Error> {
    block_on(world.team.waiting(who, &WaitingAsk { key: key(name) }))
}

fn decide<S: Store>(world: &World<S>, who: &Who, of: &Dependency, act: Act) -> Result<Decided, Error> {
    let judge = Judge {
        key: of.key.clone(),
        saw: of.version,
        act,
        text: if act == Act::Refuse { "June is missing".into() } else { String::new() },
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    block_on(world.team.review(who, &judge))
}

fn back<S: Store>(world: &World<S>, who: &Who, of: &Key, decision: u64) -> Result<TookBack, Error> {
    let ask = TakeBack { id: None, key: Some(of.clone()), decision: Version(decision) };
    block_on(world.team.take_back(who, &ask))
}

/// What Today says that waits.
fn waits<S: Store>(world: &World<S>) -> Vec<Dependency> {
    let today = block_on(world.team.today(&ana(), &SeenBy::default())).unwrap();
    today.yes.into_iter().map(|one| one.what).collect()
}

fn counts<S: Store>(world: &World<S>, name: &str, version: u64) -> bool {
    let both = [key(name), Review::decision_key(&key(name))];
    let [versions, decisions] = block_on(world.store.history(&both, At::Latest)).unwrap().try_into().unwrap();
    is_approved(Version(version), &versions, &decisions)
}

fn refuses<T: std::fmt::Debug>(result: Result<T, Error>, says: &str) {
    let refused = result.unwrap_err().to_string();
    assert!(refused.contains(says), "{refused}");
}

/// An approved page that an agent changed, and one that rests on it.
fn changed<S: Store>(world: &World<S>) {
    page(world, &ana(), "shop/launch", None, "---\nShops: 42\n---\n\nWe open in May.\n");
    world.judge("shop/launch", 1, Act::Approve);
    let rests = made("shop/plan", None, "The plan");
    let push = Push { artifacts: vec![rests], ..nothing(None) };
    world.push(&agent("writer"), &push).unwrap();
    let mut plan = world.get("shop/plan").unwrap().fact;
    plan.rests_on = vec![at("shop/launch", 1)];
    world.put("shop/plan", plan);
    let task = world.assign(vec![new("count")]).remove(0);
    let held = world.claim_named(&agent("stock"), &task).unwrap().held;
    let text = "---\nShops: 40\n---\n\nWe open in June.\n";
    let push = Push {
        artifacts: vec![made("shop/launch", Some(1), text)],
        note: "Two shops closed".into(),
        ..done(&held)
    };
    world.push(&agent("stock"), &push).unwrap();
}

/// Scenario: decide-today: A changed page waits
fn a_changed_page_waits<S: Store>(world: World<S>) {
    changed(&world);
    let found = waiting(&world, &ana(), "shop/launch").unwrap();
    assert_eq!((found.one.what, found.before), (at("shop/launch", 2), Some(Version(1))));
    let changes: Vec<_> = found
        .changes
        .iter()
        .map(|one| (one.property.as_deref(), one.before.as_deref(), one.after.as_deref()))
        .collect();
    assert_eq!(
        changes,
        [(Some("Shops"), Some("42"), Some("40")), (None, Some("We open in May."), Some("We open in June."))]
    );
    assert_eq!((found.more, found.reason.as_str()), (0, "Two shops closed"));
    assert_eq!((found.reaches, found.reaches_total), (vec![at("shop/plan", 2)], 1));
    // What rests on it names it by its old address, and still does after it moved.
    world.move_page("shop/launch", "shop/old/launch");
    let moved = waiting(&world, &ana(), "shop/old/launch").unwrap();
    assert_eq!(moved.reaches, [at("shop/plan", 2)]);
    refuses(waiting(&world, &ana(), "shop/plan"), "waits for a yes");
    assert!(matches!(waiting(&world, &ana(), "shop/none"), Err(Error::NotFound(_))));
}

/// Two tasks, of which the first gave a draft. Gives both and the draft.
fn given<S: Store>(world: &World<S>) -> (Vec<Key>, Dependency) {
    let tasks = world.assign(vec![NewTask { needs_yes: true, ..new("write") }, after("send", &["write"])]);
    let held = world.claim_named(&agent("writer"), &tasks[0]).unwrap().held;
    let push = Push { artifacts: vec![made("reports/may", None, "May was good")], ..done(&held) };
    let draft = world.push(&agent("writer"), &push).unwrap().written.remove(0);
    (tasks, draft)
}

/// Scenario: decide-today: A new page waits
fn a_new_page_waits<S: Store>(world: World<S>) {
    let (_, draft) = given(&world);
    let found = waiting(&world, &ana(), draft.key.as_str()).unwrap();
    assert_eq!((found.before, found.changes, found.one.place), (None, vec![], Some(key("reports/may"))));
}

/// Scenario: decide-today: Something closed rests on it
fn something_closed_rests_on_it<S: Store>(world: World<S>) {
    changed(&world);
    let id = world.get("shop/plan").unwrap().id.unwrap();
    let may = move |_: &Who, page: &FactId| *page != id;
    let team = Team::new(Arc::clone(&world.store), world.clock.clone()).with_walls(may);
    let world = World { team, ..world };
    let found = waiting(&world, &ana(), "shop/launch").unwrap();
    assert_eq!((found.reaches, found.reaches_total), (vec![], 0));
    assert!(matches!(waiting(&world, &ana(), "shop/plan"), Err(Error::NotFound(_))));
}

/// Scenario: decide-today: What waits for it, and where it is from
fn what_waits_for_it_and_where_it_is_from<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    let found = waiting(&world, &ana(), draft.key.as_str()).unwrap();
    let held: Vec<_> = found.holds_up.iter().map(|one| one.task.clone()).collect();
    assert_eq!(held, tasks[1..]);
    changed(&world);
    page(&world, &ana(), "shop/lease", None, "Until May");
    let mut launch = world.get("shop/launch").unwrap().fact;
    launch.rests_on = vec![at("shop/lease", 1)];
    launch.status = Status::Proposed;
    let from = |world: &World<S>| waiting(world, &ana(), "shop/launch").map(|one| one.from);
    world.put("shop/launch", launch);
    assert_eq!(from(&world).unwrap(), [at("shop/lease", 1)]);
    let id = world.get("shop/lease").unwrap().id.unwrap();
    let may = move |_: &Who, page: &FactId| *page != id;
    let team = Team::new(Arc::clone(&world.store), world.clock.clone()).with_walls(may);
    assert_eq!(from(&World { team, ..world }).unwrap(), []);
}

/// Scenario: decide-today: A draft for a closed place
fn a_draft_for_a_closed_place<S: Store>(world: World<S>) {
    let (_, draft) = given(&world);
    page(&world, &ana(), "reports", None, "All reports");
    let id = world.get("reports").unwrap().id.unwrap();
    let may = move |_: &Who, page: &FactId| *page != id;
    let team = Team::new(Arc::clone(&world.store), world.clock.clone()).with_walls(may);
    let world = World { team, ..world };
    let says = |name: &str| waiting(&world, &ana(), name).unwrap_err().to_string().replace(name, "it");
    assert_eq!(says(draft.key.as_str()), says("shop/none"));
}

/// Scenario: decide-today: Small changes come together
fn small_changes_come_together<S: Store>(world: World<S>) {
    let stock = |world: &World<S>, name: &str, by: &str, rest: &str| {
        page(world, &ana(), name, None, "---\nStock: 42\nSort: green\n---\n\nTea.\n");
        world.judge(name, 1, Act::Approve);
        page(world, &agent(by), name, Some(1), &format!("---\n{rest}\n"));
    };
    for name in ["teas/sencha", "teas/assam", "teas/oolong"] {
        stock(&world, name, "stock", "Stock: 40\nSort: green\n---\n\nTea.");
    }
    stock(&world, "teas/words", "stock", "Stock: 40\nSort: green\n---\n\nOther tea.");
    stock(&world, "teas/sort", "stock", "Stock: 42\nSort: black\n---\n\nTea.");
    stock(&world, "teas/other", "writer", "Stock: 40\nSort: green\n---\n\nTea.");
    changed(&world);
    let alike = |world: &World<S>, seen: &SeenBy| block_on(world.team.alike(&ana(), seen)).unwrap().groups;
    let of = |groups: &[Alike]| -> Vec<String> {
        let all = groups.iter().flat_map(|group| &group.of);
        let mut all: Vec<_> = all.map(|one| one.one.what.key.to_string()).collect();
        all.sort();
        all
    };
    let groups = alike(&world, &SeenBy::default());
    assert_eq!(
        (groups.len(), groups[0].by.as_str(), &groups[0].properties[..]),
        (1, "agents/stock", &["Stock".to_owned()][..])
    );
    assert_eq!(of(&groups), ["teas/assam", "teas/oolong", "teas/sencha"]);
    // One of them is put aside, and one is closed: a single change is no group, and nothing tells of the others.
    let mut seen = SeenBy::default();
    let ask = PutAside {
        key: key("teas/assam"),
        version: Version(2),
        until: Some("2026-04-01".into()),
        offset: None,
    };
    let (name, was) = block_on(world.team.put_aside(&ana(), &seen, &ask)).unwrap();
    seen.aside.insert(name, was.now);
    assert_eq!(of(&alike(&world, &seen)), ["teas/oolong", "teas/sencha"]);
    let id = world.get("teas/oolong").unwrap().id.unwrap();
    let may = move |_: &Who, page: &FactId| *page != id;
    let team = Team::new(Arc::clone(&world.store), world.clock.clone()).with_walls(may);
    let world = World { team, ..world };
    assert!(alike(&world, &seen).is_empty());
    let bo = who("people/bo", Role::Work, "page");
    assert!(matches!(block_on(world.team.alike(&bo, &seen)), Err(Error::Forbidden { .. })));
}

/// Scenario: decide-today: Someone who may not approve
fn who_may_not_approve_does_not_ask<S: Store>(world: World<S>) {
    changed(&world);
    for who in [who("people/bo", Role::Work, "page"), Who { role: Role::Manage, ..agent("stock") }] {
        assert!(matches!(waiting(&world, &who, "shop/launch"), Err(Error::Forbidden { .. })));
        assert!(matches!(back(&world, &who, &key("shop/launch"), 1), Err(Error::Forbidden { .. })));
    }
}

/// Scenario: decide-today: A yes is taken back
fn a_yes_is_taken_back<S: Store>(world: World<S>) {
    changed(&world);
    let decided = decide(&world, &ana(), &at("shop/launch", 2), Act::Approve).unwrap();
    assert_eq!(waits(&world), []);
    let took = back(&world, &ana(), &key("shop/launch"), decided.at.version.0).unwrap();
    assert_eq!((took.page.key, took.page.version), (key("shop/launch"), Version(2)));
    assert_eq!((took.trashed, took.closed_tasks), (None, vec![]));
    assert_eq!(waits(&world), [at("shop/launch", 2)]);
    assert_eq!((counts(&world, "shop/launch", 1), counts(&world, "shop/launch", 2)), (true, false));
    assert_eq!(waiting(&world, &ana(), "shop/launch").unwrap().before, Some(Version(1)));
    // What was said stays.
    let decisions = block_on(world.store.history(&[decided.at.key], At::Latest)).unwrap().remove(0);
    let acts: Vec<Act> = decisions.iter().map(|one| Review::read(&one.fact).unwrap().unwrap().act).collect();
    assert_eq!(acts, [Act::Approve, Act::Approve, Act::TakeBack]);
    let entries = block_on(world.team.journal(&ana(), &JournalAsk::default())).unwrap().entries;
    assert_eq!((entries[0].act, entries[0].judged), (Did::Did, Some(Judged::Waiting)), "{entries:?}");
    refuses(back(&world, &ana(), &key("shop/launch"), 2), "taken back already");
    // And a new yes counts again.
    decide(&world, &ana(), &at("shop/launch", 2), Act::Approve).unwrap();
    assert!(counts(&world, "shop/launch", 2) && waits(&world).is_empty());
}

/// Scenario: decide-today: A no is taken back
fn a_no_is_taken_back<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    let before = world.task(&tasks[0]);
    let decided = decide(&world, &ana(), &draft, Act::Refuse).unwrap();
    assert_eq!((world.state(&tasks[0]), waits(&world)), (State::Open, vec![]));
    let took = back(&world, &ana(), &draft.key, decided.at.version.0).unwrap();
    assert_eq!(took.closed_tasks, tasks[..1]);
    assert_eq!((world.task(&tasks[0]), waits(&world)), (before, vec![draft]));
}

/// Scenario: decide-today: Something has followed
fn a_no_whose_task_goes_on_stays<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    let decided = decide(&world, &ana(), &draft, Act::Refuse).unwrap();
    world.claim_named(&agent("writer"), &tasks[0]).unwrap();
    let last = world.last();
    refuses(back(&world, &ana(), &draft.key, decided.at.version.0), "agents/writer has claimed");
    assert_eq!(world.last(), last);
}

/// Scenario: decide-today: Something has followed
fn a_yes_that_was_used_stays<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    let decided = decide(&world, &ana(), &draft, Act::Approve).unwrap();
    world.claim_named(&agent("sender"), &tasks[1]).unwrap();
    refuses(back(&world, &ana(), &draft.key, decided.at.version.0), "goes on with it");
    // Also a page that was written with it.
    page(&world, &ana(), "shop/price", None, "4");
    world.judge("shop/price", 1, Act::Approve);
    page(&world, &agent("writer"), "shop/offer", None, "Tea for 4");
    let mut offer = world.get("shop/offer").unwrap().fact;
    offer.rests_on = vec![at("shop/price", 1)];
    world.put("shop/offer", offer);
    refuses(back(&world, &ana(), &key("shop/price"), 1), "`shop/offer` rests on it");
}

/// Scenario: decide-today: Someone else takes it back
fn only_ones_own_and_only_the_newest<S: Store>(world: World<S>) {
    changed(&world);
    let ben = who("people/ben", Role::Manage, "ben");
    refuses(back(&world, &ben, &key("shop/launch"), 1), "only they take it back");
    decide(&world, &ben, &at("shop/launch", 2), Act::Approve).unwrap();
    refuses(back(&world, &ana(), &key("shop/launch"), 1), "once more since");
    refuses(back(&world, &ana(), &key("shop/launch"), 2), "only they take it back");
    refuses(back(&world, &ana(), &key("shop/launch"), 7), "no decision 7");
}

/// Scenario: decide-today: A placed draft is taken back
/// Scenario: decide-today: A page that came with its yes
fn a_placed_draft_is_taken_back<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    let before = world.task(&tasks[0]);
    let decided = decide(&world, &ana(), &draft, Act::Approve).unwrap();
    refuses(back(&world, &ana(), &key("reports/may"), 1), draft.key.as_str());
    let took = back(&world, &ana(), &draft.key, decided.at.version.0).unwrap();
    let trashed = took.trashed.unwrap();
    assert_eq!((trashed.key, trashed.version), (key("reports/may"), Version(2)));
    assert!(Artifact::is_trashed(&world.get("reports/may").unwrap().fact));
    assert_eq!((world.task(&tasks[0]), waits(&world)), (before, vec![draft.clone()]));
    let entries = block_on(world.team.journal(&ana(), &JournalAsk::default())).unwrap().entries;
    assert_eq!(entries[0].judged, Some(Judged::Waiting), "{entries:?}");
    assert_ne!((entries[1].judged, entries[1].trashed), (Some(Judged::Waiting), true), "it is one act");
    assert!(world.claim(&agent("sender")).is_none(), "the next one waits for a yes again");
}

/// Scenario: decide-today: Something has followed
fn a_placed_draft_that_changed_stays<S: Store>(world: World<S>) {
    let (_, draft) = given(&world);
    let decided = decide(&world, &ana(), &draft, Act::Approve).unwrap();
    page(&world, &agent("writer"), "reports/may", Some(1), "May was very good");
    refuses(back(&world, &ana(), &draft.key, decided.at.version.0), "changed or moved `reports/may`");
}

/// Scenario: decide-today: Yes again
fn yes_again<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    let first = decide(&world, &ana(), &draft, Act::Approve).unwrap();
    back(&world, &ana(), &draft.key, first.at.version.0).unwrap();
    let again = decide(&world, &ana(), &draft, Act::Approve).unwrap();
    assert_eq!(again.stands, Some(at("reports/may", 3)));
    assert!(!Artifact::is_trashed(&world.get("reports/may").unwrap().fact));
    assert!(counts(&world, "reports/may", 3) && waits(&world).is_empty());
    assert_eq!(world.task(&tasks[0]).outputs, [at("reports/may", 3)]);
    assert_eq!(world.claim(&agent("sender")).unwrap().held.task, tasks[1]);
}

/// Scenario: decide-today: The view of an earlier day
fn the_view_of_an_earlier_day<S: Store>(world: World<S>) {
    changed(&world);
    let decided = decide(&world, &ana(), &at("shop/launch", 2), Act::Approve).unwrap();
    let that_day: CommitId = world.last();
    world.later(24 * 60);
    back(&world, &ana(), &key("shop/launch"), decided.at.version.0).unwrap();
    let both = [key("shop/launch"), decided.at.key];
    let read = |at| -> [Vec<_>; 2] { block_on(world.store.history(&both, at)).unwrap().try_into().unwrap() };
    let [versions, decisions] = read(At::Commit(that_day));
    assert!(is_approved(Version(2), &versions, &decisions));
    let [versions, decisions] = read(At::Latest);
    assert!(!is_approved(Version(2), &versions, &decisions));
}

/// Scenario: decide-today: Two proposed pages that nobody approved
fn two_proposed_pages_that_nobody_approved<S: Store>(world: World<S>) {
    for name in ["notes/one", "notes/two"] {
        page(&world, &agent("writer"), name, None, "Tea");
    }
    let count = || block_on(world.team.inbox(&ana())).unwrap().person.unwrap();
    assert_eq!((count().needs_yes_total, waits(&world).len()), (0, 0));
    assert_eq!(count().artifacts_total, 2, "they are still there as proposals");
    changed(&world);
    assert_eq!((count().needs_yes_total, waits(&world).len()), (1, 1));
}

/// A team that begins now reads the same from the store as one that followed each step.
fn a_new_team_says_the_same<S: Store>(world: World<S>) {
    changed(&world);
    let decided = decide(&world, &ana(), &at("shop/launch", 2), Act::Approve).unwrap();
    back(&world, &ana(), &key("shop/launch"), decided.at.version.0).unwrap();
    let (_, draft) = given(&world);
    let decided = decide(&world, &ana(), &draft, Act::Approve).unwrap();
    back(&world, &ana(), &draft.key, decided.at.version.0).unwrap();
    let day = |team: &Team<S>| block_on(team.whole_day(&ana(), &SeenBy::default())).unwrap();
    let fresh = Team::new(Arc::clone(&world.store), world.clock.clone());
    assert_eq!(day(&world.team), day(&fresh));
}

/// What the inbox tells an agent of the no of a person.
fn told<S: Store>(world: &World<S>, name: &str) -> Vec<(String, u64, String, String)> {
    let inbox = block_on(world.team.inbox(&agent(name))).unwrap();
    let one =
        |no: factkeep_team::shapes::SaidNo| (no.what.key.to_string(), no.what.version.0, no.by, no.words);
    inbox.refused.into_iter().map(one).collect()
}

fn no_to_the_launch() -> Vec<(String, u64, String, String)> {
    vec![("shop/launch".into(), 2, "people/ana".into(), "June is missing".into())]
}

/// Scenario: decide-today: A no to a change outside a task
fn a_no_to_a_change_outside_a_task<S: Store>(world: World<S>) {
    page(&world, &agent("writer"), "shop/launch", None, "In May");
    decide(&world, &ana(), &at("shop/launch", 1), Act::Approve).unwrap();
    page(&world, &agent("writer"), "shop/launch", Some(1), "In July");
    assert_eq!(told(&world, "writer"), [], "nobody said anything yet");
    decide(&world, &ana(), &at("shop/launch", 2), Act::Refuse).unwrap();
    assert_eq!(told(&world, "writer"), no_to_the_launch());
    assert_eq!(told(&world, "reader"), [], "it is not for another agent");
    let inbox = block_on(world.team.inbox(&agent("writer"))).unwrap();
    assert_eq!((inbox.ready_total, inbox.holds.len()), (0, 0), "it is no task");
    let fresh = Team::new(Arc::clone(&world.store), world.clock.clone());
    assert_eq!(block_on(fresh.inbox(&agent("writer"))).unwrap().refused, inbox.refused);
}

/// Scenario: decide-today: The agent hands in something better
fn the_agent_hands_in_something_better<S: Store>(world: World<S>) {
    let refused = || {
        let of = at("shop/launch", 2);
        decide(&world, &ana(), &of, Act::Refuse).unwrap().at.version.0
    };
    page(&world, &agent("writer"), "shop/launch", None, "In May");
    page(&world, &agent("writer"), "shop/launch", Some(1), "In July");
    let no = refused();
    back(&world, &ana(), &key("shop/launch"), no).unwrap();
    assert_eq!(told(&world, "writer"), [], "the no was taken back");
    refused();
    assert_eq!(told(&world, "writer"), no_to_the_launch());
    world.later(7 * 24 * 60 - 1);
    assert_eq!(told(&world, "writer"), no_to_the_launch());
    world.later(2);
    assert_eq!(told(&world, "writer"), [], "a week is over");
    page(&world, &agent("writer"), "shop/launch", Some(2), "In June");
    decide(&world, &ana(), &at("shop/launch", 3), Act::Refuse).unwrap();
    assert_eq!(told(&world, "writer").len(), 1);
    page(&world, &agent("writer"), "shop/launch", Some(3), "In June, on the 3rd");
    assert_eq!(told(&world, "writer"), [], "there is something newer");
    // Another run of the same agent, that did nothing before, hears of the newest and how many there are.
    for at in 0..22 {
        page(&world, &agent("writer"), &format!("shop/n{at}"), None, "Tea");
        decide(&world, &ana(), &common::at(&format!("shop/n{at}"), 1), Act::Refuse).unwrap();
    }
    let other = who("agents/writer", Role::Work, "another run");
    let inbox = block_on(world.team.inbox(&other)).unwrap();
    assert_eq!((inbox.refused.len(), inbox.refused_total), (20, 22));
    assert_eq!(inbox.refused[0].what, common::at("shop/n21", 1));
}

/// Scenario: decide-today: A no that opened a task again
fn a_no_that_opened_a_task_again<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    let decided = decide(&world, &ana(), &draft, Act::Refuse).unwrap();
    assert_eq!(decided.opened_tasks, tasks[..1]);
    let inbox = block_on(world.team.inbox(&agent("writer"))).unwrap();
    assert_eq!((inbox.ready_total, inbox.refused), (1, Vec::new()));
}

/// Scenario: decide-today: An agent wrote down a tip
fn an_agent_wrote_down_a_tip<S: Store>(world: World<S>) {
    // More older proposals than are listed, so the list alone does not tell of the tip.
    for at in 0..25 {
        let price =
            factkeep_contract::Fact::new(json!(at), factkeep_contract::Kind::Asserted, Status::Proposed);
        world.put(&format!("prices/{at}"), price);
    }
    let tips = || block_on(world.team.inbox(&ana())).unwrap().person.unwrap().tips_total;
    assert_eq!(tips(), 0);
    let tip = json!({"title": "Ask", "when": "A price", "do": "Look twice", "why": "It was wrong once",
        "ends_if": "It is right ten times"});
    let tip =
        factkeep_team::shapes::Made { key: key("shop/tips/ask"), saw: None, artifact: json!({"_tip": tip}) };
    world.push(&agent("writer"), &Push { artifacts: vec![tip], ..nothing(None) }).unwrap();
    assert_eq!((tips(), waits(&world).len()), (1, 0));
    let person = block_on(world.team.inbox(&ana())).unwrap().person.unwrap();
    assert_eq!((person.facts.len(), person.facts_total), (20, 26));
    assert!(person.facts.iter().all(|one| one.key != key("shop/tips/ask")));
    decide(&world, &ana(), &at("shop/tips/ask", 1), Act::Approve).unwrap();
    assert_eq!(tips(), 0);
}
