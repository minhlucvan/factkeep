//! Pages that move while tasks, runs, questions and decisions name them.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, after, agent, ana, at, block_on, done, key, made, new, nothing, who};
use factkeep_contract::{
    Act, Author, Dependency, Expected, Fact, Folder, Input, Key, Kind, Lock, Recipe, Record, Review, State,
    Status, Store, StoreError, Version, Write, views_of,
};
use factkeep_team::shapes::{
    AskPage, BoardAsk, Decided, GiveUp, JournalAsk, Judge, Keep, NewTask, Push, Reply, Role, SeenBy, Stage,
    TipsAsk, UnderAsk, Who,
};
use factkeep_team::{Error, Team};
use serde_json::json;

over_both! {
    the_same_yes_counts_again_after_two_moves
    a_page_moves_with_all_that_belongs_to_it
    what_belongs_to_a_page_is_not_left_behind
    a_folder_without_a_page_moves_with_its_views
    a_decision_does_not_move_alone
    an_agent_moves_only_its_own_proposals
    nobody_without_a_yes_takes_a_rule_away
    a_move_needs_the_right_at_both_addresses
    what_belongs_to_the_team_does_not_move
    a_task_holds_its_page
    a_task_works_on_the_page_where_it_stands
    a_claim_locks_the_page_where_it_stands
    a_result_comes_back_after_the_move
    a_result_waits_for_its_yes_after_the_move
    a_no_after_the_move_opens_the_task
    a_moved_no_opens_nothing_again
    an_open_comment_says_what_is_wrong_after_a_move
    a_new_page_gets_no_yes_of_the_old_one
    a_task_means_the_page_of_its_time
    a_write_to_an_old_address_names_the_new_one
    a_page_that_left_the_scope_is_outside
    a_draft_does_not_replace_a_page_that_moved
    a_question_stays_under_its_page
    a_tip_keeps_what_it_did
    the_journal_names_the_page_of_now
    a_new_task_names_a_page_by_an_old_address
    a_second_page_leaves_the_address_too
    a_yes_from_before_waits_again_among_the_rules
    an_agent_with_a_high_role_is_still_an_agent
    a_draft_that_stands_is_named_where_it_went
    a_result_for_an_address_that_was_given_away_is_refused
    no_way_in_takes_a_login_in_a_recipe
}

fn page(text: &str) -> Fact {
    let value = json!({"_artifact": {"title": "A page", "body": {"markdown": text}}});
    Fact::new(value, Kind::Asserted, Status::Proposed)
}

fn person() -> Who {
    who("people/ben", Role::Work, "page")
}

fn try_move<S: Store>(world: &World<S>, who: &Who, from: &str, to: &str) -> Result<(), Error> {
    let (writes, expected) = world.plan(from, to);
    block_on(world.team.write(who, writes, expected)).map(|_| ())
}

fn go<S: Store>(world: &World<S>, from: &str, to: &str) {
    try_move(world, &ana(), from, to).unwrap();
    assert_eq!(world.get(from).unwrap().key, key(to));
    knows_the_same(world);
}

/// A new page where another one stood.
fn anew<S: Store>(world: &World<S>, name: &str, text: &str) -> Version {
    let expected = vec![Expected { key: key(name), version: None }];
    let write = Write::new(key(name), page(text)).anew();
    let version = block_on(world.team.write(&ana(), vec![write], expected)).unwrap().versions[0];
    knows_the_same(world);
    version
}

fn write<S: Store>(world: &World<S>, who: &Who, name: &str, text: &str) -> Version {
    let saw = world.get(name).filter(|record| record.key == key(name)).map(|record| record.version);
    let expected = vec![Expected { key: key(name), version: saw }];
    block_on(world.team.write(who, vec![Write::new(key(name), page(text))], expected)).unwrap().versions[0]
}

/// A team that followed every step says the same as one that begins now.
fn knows_the_same<S: Store>(world: &World<S>) {
    let fresh = Team::new(std::sync::Arc::clone(&world.store), std::sync::Arc::clone(&world.clock));
    let told = |team: &Team<S>| {
        let board = block_on(team.board(&ana(), &BoardAsk { names: true, ..BoardAsk::default() })).unwrap();
        let day = block_on(team.whole_day(&ana(), &SeenBy::default())).unwrap();
        let tips = block_on(team.tips(&ana(), &TipsAsk::default())).unwrap();
        let waits = block_on(team.waits_for_people()).unwrap();
        let journal = block_on(team.journal(&ana(), &JournalAsk::default())).unwrap();
        [
            serde_json::to_value(board).unwrap(),
            serde_json::to_value(day).unwrap(),
            serde_json::to_value(tips).unwrap(),
            serde_json::to_value(waits).unwrap(),
            serde_json::to_value(journal).unwrap(),
        ]
    };
    assert_eq!(told(&world.team), told(&fresh));
}

fn try_judge<S: Store>(world: &World<S>, name: &str, saw: u64, act: Act) -> Result<Decided, Error> {
    let judge = Judge {
        key: key(name),
        saw: Version(saw),
        act,
        text: if act == Act::Approve { String::new() } else { "June is missing".into() },
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    block_on(world.team.review(&ana(), &judge))
}

fn acts<S: Store>(world: &World<S>, name: &str) -> Option<Act> {
    let record: Record = world.get(name).unwrap();
    block_on(world.team.decisions(&ana(), &[record])).unwrap().remove(0).map(|decision| decision.act)
}

fn stage<S: Store>(world: &World<S>, task: &Key) -> Stage {
    let board = block_on(world.team.board(&ana(), &BoardAsk::default())).unwrap();
    board.lines.into_iter().find(|line| line.line.key == *task).unwrap().stage
}

fn is_moved<T: std::fmt::Debug>(answer: Result<T, Error>, to: &str) {
    let error = answer.unwrap_err();
    let named = matches!(&error, Error::Store(StoreError::Moved { to: now, .. }) if *now == key(to));
    assert!(named && error.to_string().contains(to), "{error:?}");
}

/// Scenario: identity: A page with comments moves
fn a_page_moves_with_all_that_belongs_to_it<S: Store>(world: World<S>) {
    write(&world, &agent("writer"), "report", "one");
    world.judge("report", 1, Act::Comment);
    world.judge("report", 1, Act::Approve);
    go(&world, "report", "archive/report");
    assert_eq!(acts(&world, "archive/report"), Some(Act::Approve));
    assert_eq!(world.beside("archive/report").len(), 2);
    assert_eq!(world.beside("report").len(), 0);
    let record = world.get("archive/report").unwrap();
    assert_eq!((record.version, record.by.agent.as_deref()), (Version(1), Some("agents/writer")));
    // The next version waits again, and a yes at the new address counts.
    write(&world, &agent("writer"), "archive/report", "two");
    assert_eq!(acts(&world, "archive/report"), None);
    is_moved(try_judge(&world, "report", 2, Act::Approve), "archive/report");
    try_judge(&world, "archive/report", 2, Act::Approve).unwrap();
    assert_eq!(acts(&world, "archive/report"), Some(Act::Approve));
    knows_the_same(&world);
}

fn what_belongs_to_a_page_is_not_left_behind<S: Store>(world: World<S>) {
    let me = agent("writer");
    write(&world, &me, "report", "one");
    write(&world, &me, "report/below", "one");
    world.judge("report", 1, Act::Refuse);
    world.judge("report/below", 1, Act::Comment);
    let views = Fact::new(
        json!({"_artifact": {"title": "Views", "body": {"json": {"views": []}}}}),
        Kind::Asserted,
        Status::Supported,
    );
    let views = Write::new(views_of(Some(&key("report"))), views);
    let expected = vec![Expected { key: views.key.clone(), version: None }];
    block_on(world.team.write(&ana(), vec![views], expected)).unwrap();
    let before = world.last();
    // Without its refusal it would look as if nobody had said no.
    let (writes, expected) = world.plan("report", "other");
    assert_eq!(writes.len(), 4, "the page, a decision, a comment and the views");
    for left in 1..writes.len() {
        let mut some = writes.clone();
        let gone = some.remove(left);
        for who in [&me, &ana()] {
            let error = block_on(world.team.write(who, some.clone(), expected.clone())).unwrap_err();
            let from = gone.from.as_ref().unwrap().as_str();
            assert!(error.to_string().contains(from), "{from}: {error}");
        }
    }
    // The views go only with their page.
    let views = views_of(Some(&key("report")));
    let to = views_of(Some(&key("other")));
    let alone = Write::new(to.clone(), world.get(views.as_str()).unwrap().fact).moved_from(views.clone());
    let seen = vec![Expected { key: views, version: Some(Version(1)) }, Expected { key: to, version: None }];
    let error = block_on(world.team.write(&ana(), vec![alone], seen)).unwrap_err();
    assert!(error.to_string().contains("belongs to a page"), "{error}");
    // Someone comments after the move was worked out.
    world.judge("report", 1, Act::Comment);
    assert!(block_on(world.team.write(&ana(), writes, expected)).is_err());
    assert_eq!(world.last().0, before.0 + 1);
    go(&world, "report", "other");
    assert_eq!((world.beside("other").len(), world.beside("report/below").len()), (3, 1));
}

/// A folder can have views and no page of its own. They belong to the place.
fn a_folder_without_a_page_moves_with_its_views<S: Store>(world: World<S>) {
    let me = agent("writer");
    let views = |place: &str| views_of(Some(&key(place)));
    write(&world, &me, "teas/green", "one");
    write(&world, &me, views("teas").as_str(), "how");
    let moves = |pairs: &[(&Key, &Key)]| {
        let (mut writes, mut expected) = (Vec::new(), Vec::new());
        for (from, to) in pairs {
            let now = world.get(from.as_str()).unwrap();
            expected.push(Expected { key: (*from).clone(), version: Some(now.version) });
            expected.push(Expected { key: (*to).clone(), version: None });
            writes.push(Write::new((*to).clone(), now.fact).moved_from((*from).clone()));
        }
        (writes, expected)
    };
    let before = world.last();
    // Not into a page, and not to a place where the one who asks may not write.
    let (writes, expected) = moves(&[(&views("teas"), &key("drinks/views"))]);
    assert!(block_on(world.team.write(&me, writes, expected)).is_err());
    world.assign(vec![NewTask { scope: Some(key("teas")), ..new("sort") }]);
    let other = agent("other");
    world.claim(&other).unwrap();
    let (writes, expected) = moves(&[(&views("teas"), &views("drinks"))]);
    let refused = block_on(world.team.write(&other, writes, expected));
    assert!(matches!(refused, Err(Error::Facts(factkeep_app::Error::OutsideScope { .. }))), "{refused:?}");
    assert!(world.last() > before);

    let (writes, expected) =
        moves(&[(&key("teas/green"), &key("drinks/green")), (&views("teas"), &views("drinks"))]);
    block_on(world.team.write(&ana(), writes, expected)).unwrap();
    assert_eq!(world.get(views("teas").as_str()).unwrap().key, views("drinks"));
    knows_the_same(&world);
}

fn a_decision_does_not_move_alone<S: Store>(world: World<S>) {
    let me = agent("writer");
    for name in ["good", "bad"] {
        write(&world, &me, name, name);
    }
    world.judge("good", 1, Act::Approve);
    let before = world.last();
    let decision = |name: &str| Review::decision_key(&key(name));
    let said = world.get(decision("good").as_str()).unwrap();
    let alone = Write::new(decision("bad"), said.fact.clone()).moved_from(decision("good"));
    let expected = |from: &Key, to: &Key| {
        vec![
            Expected { key: from.clone(), version: Some(Version(1)) },
            Expected { key: to.clone(), version: None },
        ]
    };
    for who in [&me, &ana()] {
        let answer = block_on(world.team.write(
            who,
            vec![alone.clone()],
            expected(&decision("good"), &decision("bad")),
        ));
        assert!(matches!(answer, Err(Error::Invalid(_))), "{answer:?}");
    }
    // Nor to another place than its page, nor with other words.
    let (mut writes, mut all) = world.plan("good", "better");
    writes[1].key = decision("bad");
    all[3].key = decision("bad");
    assert!(matches!(block_on(world.team.write(&ana(), writes, all)), Err(Error::Invalid(_))));
    let (mut writes, all) = world.plan("good", "better");
    writes[1].fact.text = "I looked twice".into();
    assert!(matches!(block_on(world.team.write(&ana(), writes, all)), Err(Error::Invalid(_))));
    assert_eq!(world.last(), before);
}

/// Scenario: identity: An agent takes a rule away
fn an_agent_moves_only_its_own_proposals<S: Store>(world: World<S>) {
    let me = agent("writer");
    for name in ["handbook/prices", "agents/seller", "shop/how-we-work", "yes", "once", "free"] {
        write(&world, &ana(), name, "one");
    }
    world.judge("yes", 1, Act::Approve);
    world.judge("once", 1, Act::Approve);
    write(&world, &me, "once", "two");
    world.judge("once", 2, Act::Refuse);
    world.judge("free", 1, Act::Comment);
    let before = world.last();
    for (from, to) in [
        ("handbook/prices", "prices"),
        ("agents/seller", "seller"),
        ("shop/how-we-work", "shop/notes"),
        ("yes", "no"),
        ("once", "never"),
        ("free", "agents/seller/notes"),
        ("free", "handbook/free"),
        ("free", "free/how-we-work"),
        ("free", "shop/tips/free"),
    ] {
        let error = try_move(&world, &me, from, to).unwrap_err();
        let words = error.to_string();
        assert!(words.contains("person") && words.contains(from), "{from} to {to}: {words}");
        assert!(matches!(error, Error::Store(StoreError::NotAllowed(_))), "{from} to {to}: {error:?}");
    }
    assert_eq!(world.last(), before);
    // It says something new, so it is a proposal like every other.
    let (mut writes, expected) = world.plan("free", "shop/free");
    writes[0].fact = Fact { status: Status::Supported, ..page("mine") };
    assert!(matches!(block_on(world.team.write(&me, writes, expected)), Err(Error::Forbidden { .. })));
    try_move(&world, &me, "free", "shop/free").unwrap();
    assert_eq!(world.beside("shop/free").len(), 1);
    knows_the_same(&world);
}

fn nobody_without_a_yes_takes_a_rule_away<S: Store>(world: World<S>) {
    for name in ["handbook/prices", "yes", "free"] {
        write(&world, &ana(), name, "one");
    }
    world.judge("yes", 1, Act::Approve);
    for (from, to) in [("handbook/prices", "prices"), ("yes", "no"), ("free", "handbook/free")] {
        let refused = try_move(&world, &person(), from, to);
        assert!(matches!(refused, Err(Error::Forbidden { .. })), "{from}: {refused:?}");
    }
    let refused = try_move(&world, &who("people/eve", Role::Read, "page"), "free", "other");
    assert!(matches!(refused, Err(Error::Forbidden { .. })), "{refused:?}");
    try_move(&world, &person(), "free", "other").unwrap();
    for (from, to) in [("handbook/prices", "prices"), ("yes", "handbook/yes")] {
        go(&world, from, to);
    }
    // A yes from before does not count among the rules.
    assert_eq!(acts(&world, "handbook/yes"), None);
    try_judge(&world, "handbook/yes", 1, Act::Approve).unwrap();
    assert_eq!(acts(&world, "handbook/yes"), Some(Act::Approve));
}

fn a_move_needs_the_right_at_both_addresses<S: Store>(world: World<S>) {
    let me = agent("writer");
    for name in ["desk/one", "far/two"] {
        write(&world, &agent("other"), name, "one");
    }
    world.assign(vec![NewTask { scope: Some(key("desk")), ..new("sort") }]);
    world.claim(&me).unwrap();
    let before = world.last();
    for (from, to) in [("desk/one", "far/one"), ("far/two", "desk/two")] {
        let refused = try_move(&world, &me, from, to);
        let is_outside = matches!(refused, Err(Error::Facts(factkeep_app::Error::OutsideScope { .. })));
        assert!(is_outside, "{from}: {refused:?}");
    }
    assert_eq!(world.last(), before);
    try_move(&world, &me, "desk/one", "desk/done/one").unwrap();
    assert_eq!(world.get("desk/one").unwrap().key, key("desk/done/one"));
}

fn what_belongs_to_the_team_does_not_move<S: Store>(world: World<S>) {
    let task = world.assign(vec![NewTask { locks: vec![key("plan")], ..new("plan") }]).remove(0);
    world.claim(&agent("writer")).unwrap();
    write(&world, &ana(), "free", "one");
    let rule = json!({"_folder": {"name": "Shop", "parts": {}, "kept_by": "agents/writer"}});
    let rule = Fact::new(rule, Kind::Asserted, Status::Proposed);
    let folder = format!("{}/shop", Folder::SCOPE);
    let has_rule = block_on(world.store.commit(
        vec![Write::new(key(&folder), rule)],
        vec![Expected { key: key(&folder), version: None }],
        Author::default(),
    ));
    let views = json!({"_artifact": {"title": "Views", "body": {"json": {"format": 2}}}});
    for name in ["sys/today/people/ana", "sys/today/people/ana/collection.views"] {
        let fact = Fact::new(views.clone(), Kind::Derived, Status::Proposed);
        let expected = vec![Expected { key: key(name), version: None }];
        block_on(world.store.commit(vec![Write::new(key(name), fact)], expected, Author::default())).unwrap();
    }
    let before = world.last();
    let lock = Lock::key(&key("plan"));
    let mut all = vec![
        (task.to_string(), "sys/tasks/other".to_owned()),
        (task.to_string(), "mine".into()),
        (lock.to_string(), "sys/locks/free".into()),
        ("free".into(), "sys/tasks/mine".into()),
        ("free".into(), "sys/free".into()),
        ("free".into(), "sys/drafts/a/b/1".into()),
        ("sys/today/people/ana".into(), "sys/today/people/ben".into()),
        ("sys/today/people/ana".into(), "mine".into()),
        ("sys/today/people/ana/collection.views".into(), "sys/today/people/ben/collection.views".into()),
        ("sys/today/people/ana/collection.views".into(), "free/collection.views".into()),
        ("free".into(), "sys/today/people/ben".into()),
    ];
    all.extend(has_rule.is_ok().then(|| (folder.clone(), format!("{}/other", Folder::SCOPE))));
    for (from, to) in all {
        let now = world.get(&from).unwrap();
        let write = Write::new(key(&to), now.fact).moved_from(key(&from));
        let expected = vec![
            Expected { key: key(&from), version: Some(now.version) },
            Expected { key: key(&to), version: None },
        ];
        for who in [&agent("writer"), &ana()] {
            let refused = block_on(world.team.write(who, vec![write.clone()], expected.clone()));
            assert!(refused.is_err(), "{from} to {to}");
        }
    }
    assert_eq!(world.last(), before);
}

/// Scenario: identity: A task holds the page
fn a_task_holds_its_page<S: Store>(world: World<S>) {
    let me = agent("writer");
    for name in ["plan", "free"] {
        write(&world, &me, name, "one");
    }
    let task =
        world.assign(vec![NewTask { locks: vec![key("plan"), key("place")], ..new("plan") }]).remove(0);
    let held = world.claim(&me).unwrap().held;
    let before = world.last();
    for who in [&agent("other"), &ana()] {
        for (from, to) in [("plan", "archive/plan"), ("free", "place")] {
            let refused = try_move(&world, who, from, to).unwrap_err();
            assert!(matches!(&refused, Error::Locked { task: by, .. } if *by == task), "{refused:?}");
            assert!(refused.to_string().contains(task.as_str()));
        }
    }
    // The app on the computer of a person goes another way in.
    let (writes, expected) = world.plan("plan", "archive/plan");
    let by = Author { person: Some("ana".into()), ..Author::default() };
    let refused = block_on(world.team.write_sealed(&ana(), writes, expected, by));
    assert!(matches!(refused, Err(Error::Locked { .. })), "{refused:?}");
    assert_eq!(world.last(), before);
    world.push(&me, &done(&held)).unwrap();
    go(&world, "plan", "archive/plan");
}

fn a_task_works_on_the_page_where_it_stands<S: Store>(world: World<S>) {
    let me = agent("writer");
    write(&world, &me, "source", "one");
    write(&world, &me, "source", "two");
    let input = |version| Input { key: key("source"), version, newest: false };
    let tasks = world.assign(vec![
        NewTask { inputs: vec![input(Some(Version(1)))], ..new("first") },
        NewTask { inputs: vec![input(None)], ..new("second") },
    ]);
    go(&world, "source", "archive/source");
    anew(&world, "source", "something else");
    for (task, version) in tasks.iter().zip([1, 2]) {
        let claimed = world.claim_named(&me, task).unwrap();
        let input = &claimed.task.inputs[0];
        assert_eq!((&input.key, input.version), (&key("archive/source"), Some(Version(version))));
        let name = format!("result-{version}");
        let push = Push { artifacts: vec![made(&name, None, "done")], ..done(&claimed.held) };
        world.push(&me, &push).unwrap();
        assert_eq!(world.get(&name).unwrap().fact.rests_on, [at("archive/source", version)]);
    }
}

fn a_claim_locks_the_page_where_it_stands<S: Store>(world: World<S>) {
    let me = agent("writer");
    write(&world, &me, "plan", "one");
    let task = world.assign(vec![NewTask { locks: vec![key("plan")], ..new("plan") }]).remove(0);
    go(&world, "plan", "archive/plan");
    let held = world.claim_named(&me, &task).unwrap().held;
    let refused = world.push(
        &agent("other"),
        &Push { artifacts: vec![made("archive/plan", Some(1), "mine")], ..nothing(None) },
    );
    assert!(matches!(refused, Err(Error::Locked { .. })), "{refused:?}");
    // Nobody needs the address that it left.
    anew(&world, "plan", "new");
    let push = Push { artifacts: vec![made("archive/plan", Some(1), "two")], ..done(&held) };
    assert_eq!(world.push(&me, &push).unwrap().written, [at("archive/plan", 2)]);
    knows_the_same(&world);
}

/// Scenario: identity: A result comes back after the move
fn a_result_comes_back_after_the_move<S: Store>(world: World<S>) {
    let me = agent("writer");
    write(&world, &me, "plan", "one");
    let gives = serde_json::from_value(json!([{"key": "plan"}])).unwrap();
    let tasks =
        world.assign(vec![NewTask { gives, needs_yes: true, ..new("plan") }, after("next", &["plan"])]);
    let held = world.claim_named(&me, &tasks[0]).unwrap().held;
    go(&world, "plan", "archive/plan");
    // The agent read it before that, and knows no other name.
    let push = Push { artifacts: vec![made("plan", Some(1), "two")], ..done(&held) };
    let pushed = world.push(&me, &push).unwrap();
    assert_eq!(pushed.written, [at("archive/plan", 2)]);
    assert!(pushed.drafts.is_empty());
    assert_eq!(world.task(&tasks[0]).outputs, [at("archive/plan", 2)]);
    assert_eq!(stage(&world, &tasks[1]), Stage::Blocked);
    knows_the_same(&world);
    try_judge(&world, "archive/plan", 2, Act::Approve).unwrap();
    assert_eq!(stage(&world, &tasks[1]), Stage::Ready);
    let claimed = world.claim_named(&me, &tasks[1]).unwrap();
    assert_eq!(
        (&claimed.task.inputs[0].key, claimed.task.inputs[0].version),
        (&key("archive/plan"), Some(Version(2)))
    );
}

fn a_result_waits_for_its_yes_after_the_move<S: Store>(world: World<S>) {
    let me = agent("writer");
    write(&world, &me, "plan", "one");
    let tasks = world.assign(vec![NewTask { needs_yes: true, ..new("plan") }, after("next", &["plan"])]);
    let held = world.claim_named(&me, &tasks[0]).unwrap().held;
    world.push(&me, &Push { artifacts: vec![made("plan", Some(1), "two")], ..done(&held) }).unwrap();
    go(&world, "plan", "archive/plan");
    anew(&world, "plan", "something else");
    let day = block_on(world.team.whole_day(&ana(), &SeenBy::default())).unwrap();
    let asked: Vec<_> = day.yes.iter().map(|one| (&one.what, one.task.as_ref())).collect();
    assert_eq!(asked, [(&at("archive/plan", 2), Some(&tasks[0]))]);
    // A yes to the page that stands there now is no yes to the result.
    world.judge("plan", 3, Act::Approve);
    assert_eq!(stage(&world, &tasks[1]), Stage::Blocked);
    let refused = world.claim_named(&me, &tasks[1]).unwrap_err();
    assert!(refused.to_string().contains("archive/plan@2"), "{refused}");
    try_judge(&world, "archive/plan", 2, Act::Approve).unwrap();
    knows_the_same(&world);
    let claimed = world.claim_named(&me, &tasks[1]).unwrap();
    assert_eq!(claimed.task.inputs[0].key, key("archive/plan"));
    // Once more, after all is decided.
    go(&world, "archive/plan", "later/plan");
    assert_eq!(world.task(&tasks[1]).inputs[0].key, key("archive/plan"), "the record stays");
}

fn a_no_after_the_move_opens_the_task<S: Store>(world: World<S>) {
    let me = agent("writer");
    write(&world, &me, "plan", "one");
    let task = world.assign(vec![NewTask { needs_yes: true, ..new("plan") }]).remove(0);
    let held = world.claim_named(&me, &task).unwrap().held;
    world.push(&me, &Push { artifacts: vec![made("plan", Some(1), "two")], ..done(&held) }).unwrap();
    go(&world, "plan", "archive/plan");
    let decided = try_judge(&world, "archive/plan", 2, Act::Refuse).unwrap();
    assert_eq!(decided.opened_tasks, std::slice::from_ref(&task));
    let claimed = world.claim_named(&me, &task).unwrap();
    assert_eq!(claimed.task.inputs[0].key, key("archive/plan"));
    assert_eq!(claimed.task.earlier, [at("archive/plan", 2)]);
    let give_up = GiveUp { held: claimed.held, note: "Later".into(), drop: false };
    block_on(world.team.give_up(&me, &give_up)).unwrap();
    go(&world, "archive/plan", "old/plan");
    assert_eq!(world.claim_named(&me, &task).unwrap().task.earlier, [at("old/plan", 2)]);
}

fn a_moved_no_opens_nothing_again<S: Store>(world: World<S>) {
    let me = agent("writer");
    write(&world, &me, "plan", "one");
    let task = world.assign(vec![NewTask { needs_yes: true, ..new("plan") }]).remove(0);
    let held = world.claim_named(&me, &task).unwrap().held;
    world.push(&me, &Push { artifacts: vec![made("plan", Some(1), "two")], ..done(&held) }).unwrap();
    world.judge("plan", 2, Act::Refuse);
    let held = world.claim_named(&me, &task).unwrap().held;
    world.push(&me, &Push { artifacts: vec![made("plan", Some(2), "three")], ..done(&held) }).unwrap();
    let before = world.get(task.as_str()).unwrap().version;
    go(&world, "plan", "archive/plan");
    assert_eq!((world.get(task.as_str()).unwrap().version, world.state(&task)), (before, State::Done));
}

fn a_new_page_gets_no_yes_of_the_old_one<S: Store>(world: World<S>) {
    write(&world, &agent("writer"), "plan", "one");
    world.judge("plan", 1, Act::Comment);
    world.judge("plan", 1, Act::Approve);
    go(&world, "plan", "archive/plan");
    assert_eq!(anew(&world, "plan", "new"), Version(2));
    assert_eq!((acts(&world, "plan"), acts(&world, "archive/plan")), (None, Some(Act::Approve)));
    let old = Record { key: key("plan"), ..world.get("archive/plan").unwrap() };
    let said = block_on(world.team.decisions(&ana(), &[old])).unwrap();
    assert_eq!(said[0].as_ref().map(|said| said.act), Some(Act::Approve));
    world.judge("plan", 2, Act::Comment);
    world.judge("plan", 2, Act::Refuse);
    assert_eq!((world.beside("plan").len(), world.beside("archive/plan").len()), (3, 2));
    assert_eq!((acts(&world, "plan"), acts(&world, "archive/plan")), (Some(Act::Refuse), Some(Act::Approve)));
    knows_the_same(&world);
}

/// What was asked for before the move is about the page that stood there then.
fn a_task_means_the_page_of_its_time<S: Store>(world: World<S>) {
    let me = agent("writer");
    write(&world, &me, "plan", "one");
    let gives: Vec<_> = serde_json::from_value(json!([{"key": "plan"}])).unwrap();
    let lock = || NewTask { gives: gives.clone(), locks: vec![key("plan")], ..new("plan") };
    let old = world.assign(vec![lock()]).remove(0);
    world.later(1);
    go(&world, "plan", "archive/plan");
    world.later(1);
    anew(&world, "plan", "new");
    let young = world.assign(vec![lock()]).remove(0);
    // Two pages left the address since the first task, which still means the first of them.
    world.later(1);
    go(&world, "plan", "archive/young");
    for (task, name, version) in [(&old, "archive/plan", 1), (&young, "archive/young", 2)] {
        let claimed = world.claim_named(&me, task).unwrap();
        assert_eq!(claimed.task.locks, [key(name)]);
        let push = Push { artifacts: vec![made(name, Some(version), "more")], ..done(&claimed.held) };
        assert_eq!(world.push(&me, &push).unwrap().written, [at(name, version + 1)]);
    }
}

/// Scenario: identity: An agent saves to an old address
fn a_write_to_an_old_address_names_the_new_one<S: Store>(world: World<S>) {
    let me = agent("writer");
    write(&world, &me, "plan", "one");
    go(&world, "plan", "handbook/plan");
    let before = world.last();
    for saw in [None, Some(1)] {
        let push = Push { artifacts: vec![made("plan", saw, "two")], ..nothing(None) };
        is_moved(world.push(&me, &push), "handbook/plan");
        let expected = vec![Expected { key: key("plan"), version: saw.map(Version) }];
        let plain = block_on(world.team.write(&me, vec![Write::new(key("plan"), page("two"))], expected));
        is_moved(plain, "handbook/plan");
    }
    let fact = json!({"key": "plan", "saw": 1, "value": 2}).as_object().unwrap().clone();
    let push = Push { facts: vec![fact.into()], ..nothing(None) };
    is_moved(world.push(&me, &push), "handbook/plan");
    assert_eq!(world.last(), before);
}

fn a_page_that_left_the_scope_is_outside<S: Store>(world: World<S>) {
    let me = agent("writer");
    write(&world, &me, "desk/plan", "one");
    let gives = serde_json::from_value(json!([{"key": "desk/plan"}])).unwrap();
    let task = world.assign(vec![NewTask { scope: Some(key("desk")), gives, ..new("plan") }]).remove(0);
    let held = world.claim_named(&me, &task).unwrap().held;
    go(&world, "desk/plan", "far/plan");
    for name in ["desk/plan", "far/plan"] {
        let push = Push { artifacts: vec![made(name, Some(1), "two")], ..nothing(Some(&held)) };
        let refused = world.push(&me, &push);
        let is_outside = matches!(refused, Err(Error::Facts(factkeep_app::Error::OutsideScope { .. })));
        assert!(is_outside, "{name}: {refused:?}");
    }
}

fn a_draft_does_not_replace_a_page_that_moved<S: Store>(world: World<S>) {
    let me = agent("writer");
    let task = world.assign(vec![NewTask { needs_yes: true, ..new("plan") }]).remove(0);
    let held = world.claim_named(&me, &task).unwrap().held;
    let push = Push { artifacts: vec![made("plan", None, "mine")], ..done(&held) };
    let draft = world.push(&me, &push).unwrap().written.remove(0);
    write(&world, &ana(), "plan", "of someone else");
    go(&world, "plan", "handbook/plan");
    let before = world.last();
    let refused = try_judge(&world, draft.key.as_str(), 1, Act::Approve);
    assert!(
        matches!(&refused, Err(Error::PlaceTaken(place)) if *place == key("handbook/plan")),
        "{refused:?}"
    );
    assert_eq!(world.last(), before);
}

fn a_question_stays_under_its_page<S: Store>(world: World<S>) {
    let me = agent("writer");
    write(&world, &me, "plan", "one");
    let ask = AskPage { page: at("plan", 1), agent: me.name.clone(), question: "Why?".into() };
    let question = block_on(world.team.ask_page(&ana(), &ask)).unwrap().question;
    go(&world, "plan", "archive/plan");
    let under = |name: &str| block_on(world.team.under(&ana(), &UnderAsk { page: key(name) })).unwrap();
    assert_eq!((under("archive/plan").total, under("plan").total), (1, 1));
    let held = world.claim_named(&me, &question).unwrap().held;
    let rests_on = vec![at("plan", 1)];
    block_on(world.team.reply(&me, &Reply { held, text: "Because".into(), rests_on })).unwrap();
    anew(&world, "plan", "new");
    assert_eq!((under("archive/plan").total, under("plan").total), (1, 0));
    let saw = world.get(question.as_str()).unwrap().version;
    let keep = Keep { question: question.clone(), saw, page: Version(1), text: "one, because".into() };
    assert_eq!(block_on(world.team.keep(&ana(), &keep)).unwrap(), at("archive/plan", 2));
    go(&world, "archive/plan", "later/plan");
    let day = block_on(world.team.whole_day(&ana(), &SeenBy::default())).unwrap();
    assert!(serde_json::to_string(&day.news).unwrap().contains("later/plan"));
    assert_eq!(under("later/plan").total, 1);
}

fn a_tip_keeps_what_it_did<S: Store>(world: World<S>) {
    let me = agent("writer");
    let tip = json!({"_tip": {"title": "Count twice", "when": "you count", "do": "Count again", "why": "It was wrong", "ends_if": "someone else counts"}});
    let one = factkeep_team::shapes::Made { key: key("shop/tips/count"), saw: None, artifact: tip };
    let push = Push { artifacts: vec![one], ..nothing(None) };
    let tip = world.push(&me, &push).unwrap().written.remove(0);
    world.judge("shop/tips/count", 1, Act::Approve);
    let task = world.assign(vec![NewTask { scope: Some(key("shop")), ..new("count") }]).remove(0);
    let claimed = world.claim_named(&me, &task).unwrap();
    assert_eq!(claimed.tips.len(), 1);
    let push = Push {
        used: vec![tip.clone()],
        artifacts: vec![made("shop/count", None, "7")],
        ..done(&claimed.held)
    };
    world.push(&me, &push).unwrap();
    world.judge("shop/count", 1, Act::Approve);
    let count = || {
        let list = block_on(world.team.tips(&ana(), &TipsAsk::default())).unwrap().tips;
        list.into_iter().map(|line| (line.key, line.count.judged, line.used_by.len())).collect::<Vec<_>>()
    };
    assert_eq!(count(), [(key("shop/tips/count"), 1, 1)]);
    go(&world, "shop/count", "shop/old/count");
    go(&world, "shop/tips/count", "shop/tips/count-twice");
    assert_eq!(count(), [(key("shop/tips/count-twice"), 1, 1)]);
    // Who still names it by its old address means the same tip.
    let task = world.assign(vec![NewTask { scope: Some(key("shop")), ..new("again") }]).remove(0);
    let held = world.claim_named(&me, &task).unwrap().held;
    world.push(&me, &Push { used: vec![tip], ..done(&held) }).unwrap();
    assert_eq!(world.task(&task).tips.used, [at("shop/tips/count-twice", 1)]);
    world.judge("shop/tips/count-twice", 1, Act::Refuse);
    let doubts = block_on(world.team.doubted(&ana())).unwrap();
    assert_eq!(doubts.iter().map(|doubt| &doubt.result).collect::<Vec<_>>(), [&at("shop/old/count", 1)]);
    knows_the_same(&world);
}

fn the_journal_names_the_page_of_now<S: Store>(world: World<S>) {
    write(&world, &agent("writer"), "plan", "the first");
    world.judge("plan", 1, Act::Approve);
    let told = || {
        let journal = block_on(world.team.journal(&ana(), &JournalAsk::default())).unwrap();
        journal.entries.into_iter().flat_map(|entry| entry.pages).collect::<Vec<Dependency>>()
    };
    assert_eq!(told(), [at("plan", 1), at("plan", 1)]);
    go(&world, "plan", "archive/plan");
    anew(&world, "plan", "the second");
    assert_eq!(told(), [at("plan", 2), at("archive/plan", 1), at("archive/plan", 1)]);
}

fn a_new_task_names_a_page_by_an_old_address<S: Store>(world: World<S>) {
    let me = agent("writer");
    write(&world, &me, "plan", "one");
    go(&world, "plan", "archive/plan");
    world.later(1);
    let gives = serde_json::from_value(json!([{"key": "plan"}])).unwrap();
    let input = Input { key: key("plan"), version: Some(Version(1)), newest: false };
    let new = NewTask { gives, locks: vec![key("plan")], inputs: vec![input], ..new("plan") };
    let task = world.assign(vec![new]).remove(0);
    let claimed = world.claim_named(&me, &task).unwrap();
    assert_eq!(
        (&claimed.task.locks[0], &claimed.task.gives[0].key),
        (&key("archive/plan"), &key("archive/plan"))
    );
    assert_eq!(claimed.task.inputs[0].key, key("archive/plan"));
    let push = Push { artifacts: vec![made("plan", Some(1), "two")], ..done(&claimed.held) };
    assert_eq!(world.push(&me, &push).unwrap().written, [at("archive/plan", 2)]);
}

/// What the first page took along is no concern of the second one.
fn a_second_page_leaves_the_address_too<S: Store>(world: World<S>) {
    let views = json!({"_artifact": {"title": "Views", "body": {"json": {"views": []}}}});
    write(&world, &agent("writer"), "teas", "one");
    world.judge("teas", 1, Act::Comment);
    world.judge("teas", 1, Act::Approve);
    let place = views_of(Some(&key("teas")));
    world.put(place.as_str(), Fact::new(views, Kind::Asserted, Status::Proposed));
    go(&world, "teas", "archive/teas");
    anew(&world, "teas", "two");
    go(&world, "teas", "later/teas");
    assert_eq!((world.beside("archive/teas").len(), world.beside("later/teas").len()), (2, 0));
    assert_eq!((acts(&world, "archive/teas"), acts(&world, "later/teas")), (Some(Act::Approve), None));
}

/// Scenario: artifact-reviews: An approved page moves into the handbook
fn a_yes_from_before_waits_again_among_the_rules<S: Store>(world: World<S>) {
    write(&world, &agent("writer"), "plan", "one");
    world.judge("plan", 1, Act::Approve);
    let waits = || block_on(world.team.inbox(&ana())).unwrap().person.unwrap().artifacts;
    assert_eq!(waits(), []);
    go(&world, "plan", "handbook/plan");
    assert_eq!(waits(), [at("handbook/plan", 1)]);
    world.judge("handbook/plan", 1, Act::Approve);
    assert_eq!(waits(), []);
    knows_the_same(&world);
}

/// The page is back at its first address, so the new yes has the same words as the first one.
fn the_same_yes_counts_again_after_two_moves<S: Store>(world: World<S>) {
    write(&world, &agent("writer"), "handbook/plan", "one");
    world.judge("handbook/plan", 1, Act::Approve);
    // As long as it counts, the same yes is no news.
    let before = world.last();
    world.judge("handbook/plan", 1, Act::Approve);
    assert_eq!(world.last(), before);
    go(&world, "handbook/plan", "plan");
    go(&world, "plan", "handbook/plan");
    let waits = || block_on(world.team.inbox(&ana())).unwrap().person.unwrap().artifacts;
    assert_eq!(waits(), [at("handbook/plan", 1)]);
    world.judge("handbook/plan", 1, Act::Approve);
    assert_eq!(waits(), []);
    knows_the_same(&world);
}

/// Whoever said before what is wrong refuses without saying it again.
fn an_open_comment_says_what_is_wrong_after_a_move<S: Store>(world: World<S>) {
    write(&world, &agent("writer"), "plan", "one");
    world.judge("plan", 1, Act::Comment);
    go(&world, "plan", "old/plan");
    // Another page stands there now, and someone says something about that one too.
    let new = anew(&world, "plan", "two");
    world.judge("plan", new.0, Act::Comment);
    let no = Judge {
        key: key("old/plan"),
        saw: Version(1),
        act: Act::Refuse,
        text: String::new(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    block_on(world.team.review(&ana(), &no)).unwrap();
    assert!(world.get("sys/reviews/old/plan/decision").is_some());
    knows_the_same(&world);
}

fn an_agent_with_a_high_role_is_still_an_agent<S: Store>(world: World<S>) {
    for name in ["handbook/prices", "good"] {
        write(&world, &ana(), name, "one");
    }
    world.judge("good", 1, Act::Approve);
    let before = world.last();
    for (from, to) in [("handbook/prices", "prices"), ("good", "bad")] {
        let refused = try_move(&world, &who("agents/chief", Role::Approve, "one"), from, to).unwrap_err();
        assert!(refused.to_string().contains("person"), "{refused}");
    }
    assert_eq!(world.last(), before);
}

fn a_draft_that_stands_is_named_where_it_went<S: Store>(world: World<S>) {
    let me = agent("writer");
    let task = world.assign(vec![NewTask { needs_yes: true, ..new("plan") }]).remove(0);
    let held = world.claim_named(&me, &task).unwrap().held;
    let push = Push { artifacts: vec![made("plan", None, "mine")], ..done(&held) };
    let draft = world.push(&me, &push).unwrap().written.remove(0);
    try_judge(&world, draft.key.as_str(), 1, Act::Approve).unwrap();
    go(&world, "plan", "archive/plan");
    let refused = try_judge(&world, draft.key.as_str(), 1, Act::Refuse).unwrap_err();
    assert!(refused.to_string().contains("stands at `archive/plan`"), "{refused}");
}

fn a_result_for_an_address_that_was_given_away_is_refused<S: Store>(world: World<S>) {
    let me = agent("writer");
    write(&world, &me, "plan", "one");
    let gives = serde_json::from_value(json!([{"key": "plan"}])).unwrap();
    let task = world.assign(vec![NewTask { gives, ..new("plan") }]).remove(0);
    let held = world.claim_named(&me, &task).unwrap().held;
    go(&world, "plan", "archive/plan");
    anew(&world, "plan", "something else");
    let before = world.last();
    // Also with the number of the page that stands there now, which someone can have read by mistake.
    for saw in [Some(1), Some(2)] {
        let push = Push { artifacts: vec![made("plan", saw, "two")], ..done(&held) };
        let refused = world.push(&me, &push).unwrap_err().to_string();
        assert!(refused.contains("another one stands there now"), "{refused}");
    }
    assert_eq!(world.last(), before);
    let push = Push { artifacts: vec![made("archive/plan", Some(1), "two")], ..done(&held) };
    assert_eq!(world.push(&me, &push).unwrap().written, [at("archive/plan", 2)]);
}

/// Scenario: recipes: A query holds a password
fn no_way_in_takes_a_login_in_a_recipe<S: Store>(world: World<S>) {
    let before = world.last();
    let words = "password: Tr0ub4dor-7311".to_owned();
    let write = Write::new(key("plan"), page("one")).made(Recipe::Formula { words });
    let expected = vec![Expected { key: key("plan"), version: None }];
    let by = Author { person: Some("ana".into()), ..Author::default() };
    let plain = block_on(world.team.write(&ana(), vec![write.clone()], expected.clone()));
    let sealed = block_on(world.team.write_sealed(&ana(), vec![write], expected, by));
    for refused in [plain, sealed] {
        let said = refused.unwrap_err().to_string();
        assert!(said.contains("`words`") && !said.contains("7311"), "{said}");
    }
    assert_eq!(world.last(), before);
}
