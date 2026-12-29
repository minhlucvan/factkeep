//! Where the work of a task belongs: which pages apply to it, and where its agent may write meanwhile.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;

use common::{World, agent, ana, at, block_on, done, key, made, new, nothing, who};
use factkeep_contract::{
    Act, Applied, At, Committed, Dependency, Expected, Fact, Input, Key, Kind, Page, Status, Store, Version,
    Write,
};
use factkeep_team::shapes::{
    Assign, BoardAsk, ClaimAsk, Claimed, GiveUp, Held, NewTask, Push, Role, Stage, Who,
};
use factkeep_team::{Error, Team};
use serde_json::json;

over_both! {
    a_rule_whose_yes_was_taken_back
    work_is_divided
    a_scope_is_not_for_tasks
    the_board_shows_one_scope
    the_board_names_the_scopes
    rules_come_from_above
    a_page_has_a_newer_proposal
    a_page_changes_after_the_work
    a_push_reaches_outside
    an_agent_leaves_out_its_claim
    an_instance_holds_two_tasks
    another_instance_is_free
    work_is_handed_to_another_scope
    another_program_sees_the_claim
    all_instances_without_a_name_count
    a_task_without_a_scope
    a_person_writes_anywhere
    a_claim_that_ended
    a_new_claim_takes_the_new_page
    only_a_page_is_a_page
    a_claim_is_given_back_meanwhile
    a_person_refuses_a_page
    an_agent_asks_without_its_claim
    an_agent_hands_work_to_itself
    an_agent_hands_work_on_through_a_child
}

fn scoped(name: &str, scope: &str) -> NewTask {
    NewTask { scope: Some(key(scope)), ..new(name) }
}

fn page(world: &World<impl Store>, who: &Who, scope: &str, saw: Option<u64>, text: &str) {
    let push = Push { artifacts: vec![made(scope, saw, text)], ..nothing(None) };
    world.push(who, &push).unwrap();
}

fn applied(name: &str, version: u64, approved: bool) -> Applied {
    Applied { key: key(name), version: Version(version), approved }
}

/// Makes a task with this scope and claims it.
fn hold<S: Store>(world: &World<S>, who: &Who, name: &str, scope: &str) -> Held {
    let task = world.assign(vec![scoped(name, scope)]).remove(0);
    world.claim_named(who, &task).unwrap().held
}

fn put<S: Store>(held: Option<&Held>, world: &World<S>, who: &Who, keys: &[&str]) -> Result<(), Error> {
    let artifacts = keys.iter().map(|name| made(name, None, "words")).collect();
    world.push(who, &Push { artifacts, ..nothing(held) }).map(|_| ())
}

/// Writes facts as a server does for a program that knows no tasks.
fn plain<S: Store>(team: &Team<S>, who: &Who, keys: &[&str]) -> Result<Committed, Error> {
    let fact = Fact::new(1, Kind::Observed, Status::Proposed);
    let writes = keys.iter().map(|name| Write::new(key(name), fact.clone())).collect();
    let expected = keys.iter().map(|name| Expected { key: key(name), version: None }).collect();
    block_on(team.write(who, writes, expected))
}

/// The refusal names the key, the scope and the way out.
fn is_outside<T: std::fmt::Debug>(refused: Result<T, Error>, name: &str, scope: &str, place: &str) {
    let report = refused.unwrap_err().report();
    assert_eq!(report.code, "outside_scope", "{report:?}");
    for part in [format!("`{name}`"), format!("`{scope}`"), format!("\"scope\": \"{place}\"")] {
        assert!(report.message.contains(&part), "{part} is not in {}", report.message);
    }
}

/// Scenario: agent-tasks: Work is divided
fn work_is_divided<S: Store>(world: World<S>) {
    let me = agent("writer");
    let held = hold(&world, &me, "all", "prices");
    let tasks = vec![new("same"), scoped("energy", "prices/energy"), scoped("other", "reports")];
    let made = world.try_assign(&me, tasks, Some(&held)).unwrap();
    let scopes: Vec<_> = made.iter().map(|task| world.task(task).scope.unwrap().to_string()).collect();
    assert_eq!(scopes, ["prices", "prices/energy", "reports"]);
    assert!(made.iter().all(|task| world.task(task).applies.is_empty()), "nobody has claimed them");

    // The same through a push.
    let claimed = world.claim_named(&me, &made[1]).unwrap();
    let pushed = world.push(&me, &Push { next: vec![new("deeper")], ..done(&claimed.held) }).unwrap();
    assert_eq!(world.task(&pushed.tasks[0]).scope, Some(key("prices/energy")));
}

/// Scenario: agent-tasks: A scope is not for tasks
fn a_scope_is_not_for_tasks<S: Store>(world: World<S>) {
    let before = world.last();
    for scope in ["sys/reviews", "sys", "sys/tasks/a", &"a".repeat(495)] {
        let tasks = vec![new("good"), scoped("bad", scope)];
        let refused = world.try_assign(&ana(), tasks, None).unwrap_err();
        assert!(matches!(&refused, Error::Invalid(why) if why.contains("`bad`")), "{refused:?}");
    }
    assert_eq!(world.last(), before);
}

/// Scenario: agent-tasks: The board shows one scope
fn the_board_shows_one_scope<S: Store>(world: World<S>) {
    let tasks = [("a", "prices"), ("b", "prices/energy"), ("c", "prices-old"), ("d", "reports")];
    world.assign(tasks.iter().map(|(name, scope)| scoped(name, scope)).chain([new("e")]).collect());
    let ask: BoardAsk = serde_json::from_value(json!({"scope": "prices/"})).unwrap();
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    for team in [&world.team, &fresh] {
        let board = block_on(team.board(&ana(), &ask)).unwrap();
        let shown: Vec<_> =
            board.lines.iter().map(|line| line.line.scope.as_ref().unwrap().as_str()).collect();
        assert_eq!((board.total, shown), (2, vec!["prices", "prices/energy"]));
        assert_eq!(board.counts[&Stage::Ready], 5, "the counts are those of the whole board");
        let first = BoardAsk { limit: Some(1), ..ask.clone() };
        let first = block_on(team.board(&ana(), &first)).unwrap();
        let second = BoardAsk { after: first.next, ..ask.clone() };
        assert_eq!(block_on(team.board(&ana(), &second)).unwrap().lines, board.lines[1..]);
        assert!(board.scopes.is_empty(), "nobody asked for the names");
    }
}

/// Which scopes there are to choose from, each with what is not over in it and below it.
fn the_board_names_the_scopes<S: Store>(world: World<S>) {
    let tasks = [("a", "prices"), ("b", "prices/energy/gas"), ("c", "prices-old"), ("d", "reports")];
    let made =
        world.assign(tasks.iter().map(|(name, scope)| scoped(name, scope)).chain([new("e")]).collect());
    world.finish(&agent("writer"), &made[3]);
    let ask = BoardAsk { names: true, limit: Some(1), ..BoardAsk::default() };
    let wanted = [("prices", 2), ("prices-old", 1), ("prices/energy/gas", 1), ("reports", 0)];
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    for team in [&world.team, &fresh] {
        let board = block_on(team.board(&ana(), &ask)).unwrap();
        assert_eq!(board.scopes, wanted.map(|(scope, count)| (scope.to_owned(), count)).into());
    }
}

/// Scenario: agent-tasks: Rules come from above
fn rules_come_from_above<S: Store>(world: World<S>) {
    let me = agent("writer");
    for name in ["how-we-work", "prices/how-we-work"] {
        page(&world, &ana(), name, None, "Approved");
        world.judge(name, 1, Act::Approve);
    }
    page(&world, &me, "prices/energy/how-we-work", None, "Proposed");
    // Beside the way down, and below its end.
    for name in ["reports/how-we-work", "prices/energy/gas/how-we-work"] {
        page(&world, &ana(), name, None, "Elsewhere");
    }
    let task = world.assign(vec![scoped("energy", "prices/energy")]).remove(0);
    let claimed = world.claim_named(&me, &task).unwrap();
    let pages = vec![
        applied("how-we-work", 1, true),
        applied("prices/how-we-work", 1, true),
        applied("prices/energy/how-we-work", 1, false),
    ];
    assert_eq!(claimed.task.applies, pages);
    assert_eq!(world.task(&task).applies, pages);
    assert!(claimed.task.inputs.is_empty());
    // The same claim gives the same pages again.
    assert_eq!(world.claim_named(&me, &task).unwrap(), claimed);
}

/// Scenario: agent-tasks: A page has a newer proposal
fn a_page_has_a_newer_proposal<S: Store>(world: World<S>) {
    let me = agent("writer");
    page(&world, &ana(), "prices/how-we-work", None, "One");
    world.judge("prices/how-we-work", 1, Act::Approve);
    page(&world, &me, "prices/how-we-work", Some(1), "Two");
    let task = world.assign(vec![scoped("a", "prices")]).remove(0);
    let claimed = world.claim_named(&me, &task).unwrap();
    assert_eq!(claimed.task.applies, [applied("prices/how-we-work", 1, true)]);
}

/// Scenario: agent-tasks: A page changes after the work
fn a_page_changes_after_the_work<S: Store>(world: World<S>) {
    let me = agent("writer");
    page(&world, &ana(), "prices/how-we-work", None, "One");
    world.judge("prices/how-we-work", 1, Act::Approve);
    let held = hold(&world, &me, "a", "prices");
    let artifacts = vec![made("prices/may", None, "Done")];
    world.push(&me, &Push { artifacts, ..done(&held) }).unwrap();
    world.judge("prices/may", 1, Act::Approve);
    page(&world, &ana(), "prices/how-we-work", Some(1), "Two");
    world.judge("prices/how-we-work", 2, Act::Approve);

    let result = world.get("prices/may").unwrap();
    assert!(result.fact.rests_on.is_empty(), "{:?}", result.fact.rests_on);
    let all = Page::first(1_000);
    let keys = block_on(world.store.scan(None, all, At::Latest)).unwrap();
    let records = block_on(world.store.get_many(&keys, At::Latest)).unwrap();
    let stale = factkeep_core::stale(&records.into_iter().flatten().collect::<Vec<_>>());
    assert!(!stale.contains(&key("prices/may")), "{stale:?}");
    assert_eq!(world.task(&held.task).applies, [applied("prices/how-we-work", 1, true)]);
}

/// Scenario: agent-tasks: A push reaches outside
fn a_push_reaches_outside<S: Store>(world: World<S>) {
    let me = agent("writer");
    let held = hold(&world, &me, "a", "prices");
    let before = world.last();
    let both = put(Some(&held), &world, &me, &["prices/energy", "reports/may"]);
    is_outside(both, "reports/may", "prices", "reports");
    let fact = json!({"key": "reports/may", "set": {"value": 5, "kind": "observed"}});
    let as_a_fact = Push { facts: vec![fact], ..done(&held) };
    is_outside(world.push(&me, &as_a_fact), "reports/may", "prices", "reports");
    for beside in ["prices-old", "how-we-work"] {
        is_outside(put(Some(&held), &world, &me, &[beside]), beside, "prices", beside);
    }
    assert_eq!(world.last(), before);
    // The scope itself belongs to it, and so does its page.
    put(Some(&held), &world, &me, &["prices", "prices/how-we-work"]).unwrap();
}

/// Scenario: agent-tasks: An agent leaves out its claim
fn an_agent_leaves_out_its_claim<S: Store>(world: World<S>) {
    let me = agent("writer");
    hold(&world, &me, "a", "prices");
    let before = world.last();
    is_outside(put(None, &world, &me, &["prices/x", "reports/may"]), "reports/may", "prices", "reports");
    let refused = plain(&world.team, &me, &["prices/x", "reports/may"]);
    is_outside(refused, "reports/may", "prices", "reports");
    assert_eq!(world.last(), before);
    put(None, &world, &me, &["prices/x"]).unwrap();
    plain(&world.team, &me, &["prices/y"]).unwrap();
}

/// Scenario: agent-tasks: An instance holds two tasks
fn an_instance_holds_two_tasks<S: Store>(world: World<S>) {
    let me = agent("writer");
    let prices = hold(&world, &me, "a", "prices");
    hold(&world, &me, "b", "reports");
    plain(&world.team, &me, &["prices/a", "reports/a"]).unwrap();
    put(None, &world, &me, &["prices/b", "reports/b"]).unwrap();
    let refused = plain(&world.team, &me, &["plans/a"]).unwrap_err().to_string();
    assert!(refused.contains("`prices`") && refused.contains("`reports`"), "{refused}");
    // Whoever names one of them has said which it is.
    is_outside(put(Some(&prices), &world, &me, &["reports/c"]), "reports/c", "prices", "reports");
}

/// Scenario: agent-tasks: Another instance is free
fn another_instance_is_free<S: Store>(world: World<S>) {
    hold(&world, &agent("writer"), "a", "prices");
    let two = who("agents/writer", Role::Work, "two");
    plain(&world.team, &two, &["reports/a"]).unwrap();
    put(None, &world, &two, &["reports/b"]).unwrap();
    for name in ["reports/a", "reports/b"] {
        assert_eq!(world.get(name).unwrap().fact.status, Status::Proposed);
    }
}

/// Scenario: agent-tasks: Work is handed to another scope
fn work_is_handed_to_another_scope<S: Store>(world: World<S>) {
    let me = agent("writer");
    let held = hold(&world, &me, "a", "prices");
    let push = Push {
        artifacts: vec![made("prices/may", None, "Done")],
        next: vec![scoped("tell", "reports")],
        ..done(&held)
    };
    let pushed = world.push(&me, &push).unwrap();
    assert_eq!(pushed.written, [at("prices/may", 1)]);
    assert_eq!(world.task(&pushed.tasks[0]).scope, Some(key("reports")));
    let commit = |name: &str| world.get(name).unwrap().commit;
    assert_eq!(commit("prices/may"), commit(pushed.tasks[0].as_str()));
}

/// Two programs over one store: what one claims, the other must know before it writes.
/// Scenario: agent-tasks: An agent leaves out its claim
fn another_program_sees_the_claim<S: Store>(world: World<S>) {
    let me = agent("writer");
    let there = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    plain(&there, &me, &["reports/before"]).unwrap();
    let held = hold(&world, &me, "a", "prices");
    is_outside(plain(&there, &me, &["reports/a"]), "reports/a", "prices", "reports");
    let push = Push { artifacts: vec![made("reports/a", None, "words")], ..nothing(None) };
    is_outside(block_on(there.push(&me, &push)), "reports/a", "prices", "reports");
    world.push(&me, &done(&held)).unwrap();
    plain(&there, &me, &["reports/a"]).unwrap();
}

/// Scenario: agent-tasks: An agent leaves out its claim
fn all_instances_without_a_name_count<S: Store>(world: World<S>) {
    let nameless = |run: &str| Who { chosen: false, ..who("agents/writer", Role::Work, run) };
    let held = hold(&world, &nameless("claims"), "a", "prices");
    is_outside(plain(&world.team, &nameless("writes"), &["reports/a"]), "reports/a", "prices", "reports");
    is_outside(put(None, &world, &nameless("puts"), &["reports/a"]), "reports/a", "prices", "reports");
    plain(&world.team, &Who { chosen: false, ..agent("reader") }, &["reports/a"]).unwrap();
    world.push(&nameless("claims"), &done(&held)).unwrap();
    plain(&world.team, &nameless("writes"), &["reports/b"]).unwrap();
}

fn a_task_without_a_scope<S: Store>(world: World<S>) {
    let me = agent("writer");
    page(&world, &ana(), "how-we-work", None, "For all");
    let task = world.assign(vec![new("free")]).remove(0);
    let claimed = world.claim_named(&me, &task).unwrap();
    assert!(claimed.task.scope.is_none() && claimed.task.applies.is_empty());
    let stored = world.get(task.as_str()).unwrap().fact.value["_task"].clone();
    assert!(stored.get("scope").is_none() && stored.get("applies").is_none(), "{stored}");
    put(Some(&claimed.held), &world, &me, &["reports/a"]).unwrap();
    // It also frees whoever holds one with a scope beside it.
    hold(&world, &me, "a", "prices");
    plain(&world.team, &me, &["reports/b"]).unwrap();
}

fn a_person_writes_anywhere<S: Store>(world: World<S>) {
    let held = hold(&world, &ana(), "a", "prices");
    put(Some(&held), &world, &ana(), &["reports/a"]).unwrap();
    plain(&world.team, &ana(), &["reports/b"]).unwrap();
}

fn a_claim_that_ended<S: Store>(world: World<S>) {
    let me = agent("writer");
    let held = hold(&world, &me, "a", "prices");
    world.later(29);
    is_outside(plain(&world.team, &me, &["reports/a"]), "reports/a", "prices", "reports");
    world.later(1);
    plain(&world.team, &me, &["reports/a"]).unwrap();
    // Work that comes late is still the work of its task.
    is_outside(put(Some(&held), &world, &me, &["reports/b"]), "reports/b", "prices", "reports");
    let held = world.claim_named(&me, &held.task).unwrap().held;
    let give_up = GiveUp { held, note: "Not me".into(), drop: false };
    block_on(world.team.give_up(&me, &give_up)).unwrap();
    plain(&world.team, &me, &["reports/c"]).unwrap();
}

/// Scenario: agent-tasks: A page has a newer proposal
fn a_new_claim_takes_the_new_page<S: Store>(world: World<S>) {
    let me = agent("writer");
    page(&world, &ana(), "prices/how-we-work", None, "One");
    let held = hold(&world, &me, "a", "prices");
    assert_eq!(world.task(&held.task).applies, [applied("prices/how-we-work", 1, false)]);
    page(&world, &ana(), "prices/how-we-work", Some(1), "Two");
    world.judge("prices/how-we-work", 2, Act::Approve);
    let held = block_on(world.team.renew(&me, &held, None)).unwrap().held;
    assert_eq!(world.task(&held.task).applies, [applied("prices/how-we-work", 1, false)]);
    let give_up = GiveUp { held: held.clone(), note: "Again".into(), drop: false };
    block_on(world.team.give_up(&me, &give_up)).unwrap();
    let Claimed { task, .. } = world.claim_named(&me, &held.task).unwrap();
    assert_eq!(task.applies, [applied("prices/how-we-work", 2, true)]);
}

/// A plain fact in the place of a page is no page, also if a person approved it. An agent cannot approve one.
fn only_a_page_is_a_page<S: Store>(world: World<S>) {
    let me = agent("writer");
    plain(&world.team, &me, &["prices/how-we-work"]).unwrap();
    world.judge("prices/how-we-work", 1, Act::Approve);
    let held = hold(&world, &me, "a", "prices");
    assert!(world.task(&held.task).applies.is_empty());
    page(&world, &me, "prices/how-we-work", Some(1), "Now a page");
    let review = json!({"_review": {"act": "approve", "by": "people/ana"}});
    let mut forged = Fact::new(review, Kind::Asserted, Status::Supported);
    forged.rests_on = vec![Dependency::new(key("prices/how-we-work"), Version(2))];
    let by = factkeep_contract::Author { agent: Some("agents/writer".into()), ..Default::default() };
    world.put_as(by, "sys/reviews/prices/how-we-work/decision", forged);
    let held = hold(&world, &me, "b", "prices");
    assert_eq!(world.task(&held.task).applies, [applied("prices/how-we-work", 2, false)]);
}

/// What frees a write must still be held when it lands.
fn a_claim_is_given_back_meanwhile<S: Store>(world: World<S>) {
    let me = agent("writer");
    hold(&world, &me, "a", "prices");
    let reports = hold(&world, &me, "b", "reports");
    let there = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    plain(&there, &me, &["reports/a"]).unwrap();
    world.push(&me, &done(&reports)).unwrap();
    is_outside(plain(&there, &me, &["reports/b"]), "reports/b", "prices", "reports");
}

fn commit_by_hand(folder: &std::path::Path, file: &str, text: &str) {
    std::fs::write(folder.join(file), text).unwrap();
    for args in [&["add", "-A"][..], &["commit", "-qm", "By hand"]] {
        let done = std::process::Command::new("git").arg("-C").arg(folder).args(args).output().unwrap();
        assert!(done.status.success(), "{done:?}");
    }
}

/// Scenario: agent-tasks: A page cannot be read
#[test]
fn a_page_that_nobody_can_read() {
    let folder = tempfile::tempdir().unwrap();
    let world = common::in_a_vault(&folder);
    let me = agent("writer");
    page(&world, &ana(), "prices/how-we-work", None, "Never sell below cost");
    world.judge("prices/how-we-work", 1, Act::Approve);
    let whole = std::fs::read_to_string(folder.path().join("prices/how-we-work.md")).unwrap();
    let bad = world.assign(vec![scoped("bad", "prices/energy")]).remove(0);
    world.later(1);
    let good = world.assign(vec![new("good")]).remove(0);
    let broken = "---\nvalue: 5\nkind: nonsense\nstatus: supported\n---\n";
    commit_by_hand(folder.path(), "prices/how-we-work.md", broken);

    let refused = world.claim_named(&me, &bad).unwrap_err();
    assert!(matches!(refused, Error::NotReady { .. }), "{refused:?}");
    assert!(refused.to_string().contains("prices/how-we-work"), "{refused}");
    let fresh = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    for team in [&world.team, &fresh] {
        let line = block_on(team.task(&me, &bad)).unwrap().line;
        assert_eq!(line.stage, Stage::Waiting, "a person sees that it needs them");
        assert!(format!("{:?}", line.line.state).contains("prices/how-we-work"), "{line:?}");
    }
    let claimed = block_on(fresh.claim(&me, &ClaimAsk::default())).unwrap().unwrap();
    assert_eq!(claimed.held.task, good);
    assert!(world.claim(&me).is_none());

    commit_by_hand(folder.path(), "prices/how-we-work.md", &whole);
    assert_eq!(world.claim(&me).unwrap().task.applies.len(), 1);
}

/// A task keeps the versions of its inputs and of its pages apart, also if one artifact is both.
#[test]
fn a_page_can_be_an_input_too() {
    let world = common::in_memory();
    let me = agent("writer");
    page(&world, &ana(), "prices/how-we-work", None, "One");
    world.judge("prices/how-we-work", 1, Act::Approve);
    page(&world, &ana(), "prices/how-we-work", Some(1), "Two");
    let input = Input { key: key("prices/how-we-work"), version: None, newest: false };
    let task: Key = world.assign(vec![NewTask { inputs: vec![input], ..scoped("edit", "prices") }]).remove(0);
    let claimed = world.claim_named(&me, &task).unwrap();
    assert_eq!(claimed.task.inputs[0].version, Some(Version(2)));
    assert_eq!(claimed.task.applies, [applied("prices/how-we-work", 1, true)]);
    let push = Push { artifacts: vec![made("prices/how-we-work", Some(2), "Three")], ..done(&claimed.held) };
    world.push(&me, &push).unwrap();
    let get = block_on(world.store.get_many(&[key("prices/how-we-work")], At::Latest)).unwrap().remove(0);
    assert_eq!(get.unwrap().fact.status, Status::Proposed);
}

/// Scenario: agent-tasks: A person refuses a page
fn a_person_refuses_a_page<S: Store>(world: World<S>) {
    let me = agent("writer");
    page(&world, &me, "prices/how-we-work", None, "Round down");
    page(&world, &me, "prices/how-we-work", Some(1), "Make them up");
    let task = world.assign(vec![scoped("a", "prices")]).remove(0);
    let mut given = Vec::new();
    for refused in [2, 1] {
        world.judge("prices/how-we-work", refused, Act::Refuse);
        let claimed = world.claim_named(&me, &task).unwrap();
        given.push(claimed.task.applies);
        world.later(31);
    }
    assert_eq!(given, [vec![applied("prices/how-we-work", 1, false)], Vec::new()]);
}

/// Scenario: agent-tasks: An agent asks without its claim
fn an_agent_asks_without_its_claim<S: Store>(world: World<S>) {
    let nameless = Who { chosen: false, ..agent("writer") };
    // As over MCP: the claim has a name of its own, and the program none.
    let claimed_as = who("agents/writer", Role::Work, "0a1b2c3d");
    let held = hold(&world, &claimed_as, "a", "prices");
    let there = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    let before = world.last();
    for team in [&world.team, &there] {
        for tasks in [vec![new("b")], vec![scoped("c", "reports"), new("b")]] {
            let ask = Assign { tasks: tasks.clone(), from: None };
            let refused = block_on(team.assign(&nameless, &ask)).unwrap_err();
            let push = Push { next: tasks, note: "x".into(), ..nothing(None) };
            let pushed = block_on(team.push(&nameless, &push)).unwrap_err();
            for refused in [refused, pushed] {
                let Error::Invalid(why) = &refused else { panic!("{refused:?}") };
                assert!(why.contains("`b`") && why.contains("claim") && why.contains("\"scope\""), "{why}");
            }
        }
    }
    assert_eq!(world.last(), before);
    // Each of the two that it may name is enough, and others need none.
    world.try_assign(&nameless, vec![scoped("c", "reports")], None).unwrap();
    world.try_assign(&claimed_as, vec![new("d")], Some(&held)).unwrap();
    world.try_assign(&Who { chosen: false, ..agent("reader") }, vec![new("e")], None).unwrap();
    world.try_assign(&ana(), vec![new("f")], None).unwrap();
}

/// Neither the inbox nor a claim gives this task. The refusal names what to finish first.
fn is_kept_from<S: Store>(world: &World<S>, who: &Who, task: &Key, first: &Key) {
    let inbox = block_on(world.team.inbox(who)).unwrap();
    assert_eq!((inbox.ready.len(), inbox.ready_total), (0, 0));
    assert!(world.claim(who).is_none());
    let refused = world.claim_named(who, task).unwrap_err();
    assert!(matches!(refused, Error::NotReady { .. }), "{refused:?}");
    assert!(refused.to_string().contains(first.as_str()), "{refused}");
}

/// Scenario: agent-tasks: An agent hands work to itself
/// Scenario: agent-tasks: The work was handed over
fn an_agent_hands_work_to_itself<S: Store>(world: World<S>) {
    let me = agent("writer");
    let nameless = Who { chosen: false, ..agent("writer") };
    let held = hold(&world, &me, "a", "prices/energy");
    let asked = vec![scoped("wide", "prices"), scoped("near", "prices/energy/gas")];
    let made = world.try_assign(&me, asked, Some(&held)).unwrap();
    let held = Held { claim: world.get(held.task.as_str()).unwrap().version, ..held };
    world.claim_named(&me, &made[1]).unwrap();
    for who in [&me, &nameless] {
        is_kept_from(&world, who, &made[0], &held.task);
    }
    // Handed over: to another agent, to another instance, and to the same one later.
    for who in [agent("reader"), who("agents/writer", Role::Work, "two")] {
        let held = world.claim_named(&who, &made[0]).unwrap().held;
        block_on(world.team.give_up(&who, &GiveUp { held, note: "No".into(), drop: false })).unwrap();
    }
    world.push(&me, &done(&held)).unwrap();
    world.claim_named(&me, &made[0]).unwrap();
}

/// A task between the two changes nothing, and neither does its end.
fn an_agent_hands_work_on_through_a_child<S: Store>(world: World<S>) {
    let me = agent("writer");
    let held = hold(&world, &me, "a", "prices");
    let child = world.try_assign(&me, vec![new("b")], Some(&held)).unwrap().remove(0);
    let below = world.claim_named(&me, &child).unwrap().held;
    let next = vec![scoped("c", "reports")];
    let away = world.push(&me, &Push { next, ..done(&below) }).unwrap().tasks.remove(0);
    is_kept_from(&world, &me, &away, &held.task);
}

/// Scenario: decide-today: Everything that rests on a yes stops
fn a_rule_whose_yes_was_taken_back<S: Store>(world: World<S>) {
    let me = agent("writer");
    for name in ["how-we-work", "agents/writer"] {
        page(&world, &ana(), name, None, "One");
        world.judge(name, 1, Act::Approve);
    }
    let working = || block_on(world.team.inbox(&me)).unwrap().agent;
    assert_eq!(working(), Some(at("agents/writer", 1)));
    for name in ["how-we-work", "agents/writer"] {
        world.take_back(name, 1).unwrap();
    }
    assert_eq!(working(), None);
    let task = world.assign(vec![new("a")]).remove(0);
    let claimed = world.claim_named(&me, &task).unwrap();
    assert!(claimed.task.applies.iter().all(|one| !one.approved), "{:?}", claimed.task.applies);
}
