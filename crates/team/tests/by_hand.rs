//! What people do with tasks by hand, where a task stands, and how it is read.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;

use common::{World, agent, ana, at, block_on, done, key, made, new, nothing, who};
use factkeep_contract::{Artifact, Body, Dependency, FactId, Key, State, Store, Version, Write};
use factkeep_team::shapes::{
    AddResult, AskPage, BoardAsk, ChangeTask, ChangedTask, MoveTask, MovedTask, MyTasksAsk, NewTask,
    OpenTask, OpenedTask, Push, Role, SeenBy, TakeForDay, TaskIs, Who,
};
use factkeep_team::{Error, Team};
use serde_json::json;

over_both! {
    a_person_begins_and_finishes
    a_move_is_taken_back
    a_task_for_nobody_is_begun
    the_task_of_another
    what_an_agent_works_on
    nobody_moves_to_waits
    agents_do_not_move_by_hand
    what_was_to_be_given
    the_words_change_while_an_agent_works
    the_agent_follows_the_new_words
    a_claim_that_ended_is_not_brought_back
    whom_it_is_for
    a_day_that_is_none
    a_change_is_taken_back
    a_task_stands_on_another_page
    the_page_of_a_task_moves
    a_page_that_the_person_may_not_read
    a_task_is_opened_as_a_page
    one_title_for_both
    a_new_title_for_an_approved_page
    its_own_page_goes_along
    the_tasks_of_a_page
    the_tasks_of_a_person
    a_task_for_today
    a_task_on_a_closed_page
    what_came_out_of_a_task
    a_space_from_before
    a_step_and_a_question_end_as_before
}

fn tom() -> Who {
    who("people/tom", Role::Work, "page")
}

fn mai() -> Who {
    who("people/mai", Role::Work, "page")
}

fn for_tom(name: &str) -> NewTask {
    NewTask { agent: Some(key("people/tom")), ..new(name) }
}

fn go<S: Store>(world: &World<S>, who: &Who, task: &Key, to: TaskIs) -> Result<MovedTask, Error> {
    say(world, who, task, to, "")
}

fn say<S: Store>(
    world: &World<S>,
    who: &Who,
    task: &Key,
    to: TaskIs,
    note: &str,
) -> Result<MovedTask, Error> {
    let saw = world.get(task.as_str()).unwrap().version;
    block_on(world.team.move_task(who, &MoveTask { note: note.into(), ..MoveTask::to(task, saw, to) }))
}

fn change<S: Store>(
    world: &World<S>,
    who: &Who,
    task: &Key,
    set: impl FnOnce(&mut ChangeTask),
) -> Result<ChangedTask, Error> {
    let mut ask = ChangeTask::of(task, world.get(task.as_str()).unwrap().version);
    set(&mut ask);
    block_on(world.team.change_task(who, &ask))
}

fn is<S: Store>(world: &World<S>, task: &Key) -> TaskIs {
    let board = block_on(world.team.board(&ana(), &BoardAsk::default())).unwrap();
    board.lines.into_iter().find(|line| line.line.key == *task).unwrap().line.is.unwrap()
}

fn keys<S: Store>(world: &World<S>, who: &Who, ask: &BoardAsk) -> Vec<Key> {
    let mut lines = block_on(world.team.board(who, ask)).unwrap().lines;
    lines.sort_by(|one, other| one.line.title.cmp(&other.line.title));
    lines.into_iter().map(|line| line.line.key).collect()
}

/// Whether it is refused with these words, and nothing was written.
fn refused<S: Store, T: std::fmt::Debug>(
    world: &World<S>,
    words: &str,
    run: impl FnOnce() -> Result<T, Error>,
) {
    let before = world.last();
    let error = run().unwrap_err().to_string();
    assert!(error.contains(words), "it says something else: {error}");
    assert_eq!(world.last(), before, "nothing was written");
}

fn page<S: Store>(world: &World<S>, name: &str) {
    world
        .push(&agent("admin"), &Push { artifacts: vec![made(name, None, "Text")], ..nothing(None) })
        .unwrap();
}

/// Scenario: tasks-for-people: A person begins and finishes their task
fn a_person_begins_and_finishes<S: Store>(world: World<S>) {
    let task = world.assign(vec![for_tom("call")]).remove(0);
    let line = go(&world, &tom(), &task, TaskIs::InWork).unwrap().line;
    assert_eq!((line.is, &line.state), (Some(TaskIs::InWork), &State::Open));
    let begun = line.begun.unwrap();
    assert_eq!(begun.by, "people/tom");
    world.later(60 * 24 * 30);
    assert_eq!(is(&world, &task), TaskIs::InWork, "it does not end by itself");
    let line = say(&world, &tom(), &task, TaskIs::Done, "Two were wrong").unwrap().line;
    assert_eq!((line.is, line.state), (Some(TaskIs::Done), State::Done));
    assert_eq!(world.task(&task).note, "Two were wrong");
}

/// Scenario: tasks-for-people: A person takes a move back
fn a_move_is_taken_back<S: Store>(world: World<S>) {
    let task = world.assign(vec![for_tom("call")]).remove(0);
    go(&world, &tom(), &task, TaskIs::InWork).unwrap();
    for (to, back) in
        [(TaskIs::Done, TaskIs::InWork), (TaskIs::ToDo, TaskIs::InWork), (TaskIs::Dropped, TaskIs::InWork)]
    {
        let undo = go(&world, &tom(), &task, to).unwrap().undo.unwrap();
        assert_eq!(is(&world, &task), to);
        assert_eq!(block_on(world.team.move_task(&tom(), &undo)).unwrap().line.is, Some(back));
    }
    let undo = go(&world, &tom(), &task, TaskIs::Done).unwrap().undo.unwrap();
    change(&world, &ana(), &task, |ask| ask.title = Some("Call them".into())).unwrap();
    let before = world.last();
    let error = block_on(world.team.move_task(&tom(), &undo)).unwrap_err();
    assert!(matches!(error, Error::Conflict(_)), "{error}");
    assert_eq!((world.last(), is(&world, &task)), (before, TaskIs::Done));
}

/// Scenario: tasks-for-people: A task for nobody is begun
fn a_task_for_nobody_is_begun<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("any")]).remove(0);
    let moved = go(&world, &tom(), &task, TaskIs::InWork).unwrap();
    assert_eq!(moved.line.agent, Some(key("people/tom")));
    assert!(world.claim(&agent("any")).is_none(), "no agent gets it now");
    let back = block_on(world.team.move_task(&tom(), &moved.undo.unwrap())).unwrap().line;
    assert_eq!((back.is, back.agent), (Some(TaskIs::ToDo), None), "it is for nobody again");
    assert_eq!(world.claim(&agent("any")).unwrap().held.task, task);
}

/// Scenario: tasks-for-people: Someone moves the task of another
fn the_task_of_another<S: Store>(world: World<S>) {
    let task = world.assign(vec![for_tom("call")]).remove(0);
    let who_may = "whoever it is for";
    refused(&world, who_may, || go(&world, &mai(), &task, TaskIs::Done));
    refused(&world, who_may, || change(&world, &mai(), &task, |ask| ask.title = Some("Mine".into())));
    let reader = who("people/tom", Role::Read, "page");
    refused(&world, "work", || go(&world, &reader, &task, TaskIs::Done));
    // Whoever asked for it may, also with no more than the role to work, and so may one who approves.
    let own = world.try_assign(&mai(), vec![for_tom("write")], None).unwrap().remove(0);
    go(&world, &mai(), &own, TaskIs::Done).unwrap();
    go(&world, &ana(), &task, TaskIs::Done).unwrap();
}

/// Scenario: tasks-for-people: A person moves what an agent works on
fn what_an_agent_works_on<S: Store>(world: World<S>) {
    let task = world.assign(vec![NewTask { locks: vec![key("a")], ..new("write") }]).remove(0);
    let held = world.claim(&agent("writer")).unwrap().held;
    for to in [TaskIs::ToDo, TaskIs::InWork, TaskIs::Done] {
        refused(&world, "moves it when it is done", || go(&world, &ana(), &task, to));
    }
    go(&world, &ana(), &task, TaskIs::Dropped).unwrap();
    refused(&world, "it was dropped", || world.push(&agent("writer"), &done(&held)));
    let next = world.assign(vec![NewTask { locks: vec![key("a")], ..new("again") }]).remove(0);
    assert_eq!(world.claim(&agent("other")).unwrap().held.task, next, "its lock is free");
}

/// Scenario: tasks-for-people: Someone moves a task to waits
fn nobody_moves_to_waits<S: Store>(world: World<S>) {
    let task = world.assign(vec![for_tom("call")]).remove(0);
    refused(&world, "comes from the work", || go(&world, &tom(), &task, TaskIs::Waits));
    let asked = world.assign(vec![new("ask")]).remove(0);
    let held = world.claim(&agent("any")).unwrap().held;
    let ask = factkeep_team::shapes::Ask { held, question: "Which month?".into(), questions: Vec::new() };
    block_on(world.team.ask(&agent("any"), &ask)).unwrap();
    refused(&world, "answer", || go(&world, &ana(), &asked, TaskIs::Done));
    // What an agent gave and nobody read is decided, not moved.
    let yes = world.assign(vec![NewTask { needs_yes: true, ..new("yes") }]).remove(0);
    let held = world.claim(&agent("any")).unwrap().held;
    let push = Push { artifacts: vec![made("prices", None, "1")], ..done(&held) };
    world.push(&agent("any"), &push).unwrap();
    assert_eq!(is(&world, &yes), TaskIs::Waits);
    refused(&world, "yes", || go(&world, &ana(), &yes, TaskIs::ToDo));
}

/// Scenario: tasks-for-people: An agent moves a task by hand
fn agents_do_not_move_by_hand<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("write")]).remove(0);
    let boss = who("agents/boss", Role::Manage, "one");
    refused(&world, "claim it and hand it in", || go(&world, &boss, &task, TaskIs::Done));
    refused(&world, "claim it and hand it in", || {
        change(&world, &boss, &task, |ask| ask.goal = Some("Else".into()))
    });
}

/// A task that had to give something is not ticked in silence.
fn what_was_to_be_given<S: Store>(world: World<S>) {
    let gives = vec![factkeep_contract::Wanted { key: key("prices"), form: String::new() }];
    let task = world.assign(vec![NewTask { gives, ..for_tom("prices") }]).remove(0);
    refused(&world, "prices", || go(&world, &tom(), &task, TaskIs::Done));
    page(&world, "prices");
    let saw = world.get(task.as_str()).unwrap().version;
    let add = |page| AddResult { task: task.clone(), saw, page };
    refused(&world, "prices", || block_on(world.team.add_result(&tom(), &add(at("prices", 7)))));
    let line = block_on(world.team.add_result(&tom(), &add(at("prices", 1)))).unwrap();
    assert_eq!(line.made, [at("prices", 1)]);
    go(&world, &tom(), &task, TaskIs::Done).unwrap();
}

/// Scenario: tasks-for-people: The words change while an agent works
fn the_words_change_while_an_agent_works<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("write")]).remove(0);
    let me = agent("writer");
    let held = world.claim(&me).unwrap().held;
    let changed = change(&world, &ana(), &task, |ask| ask.goal = Some("Write it in Dutch".into())).unwrap();
    assert_eq!(changed.works_by_older, Some(key("agents/writer")));
    assert_eq!(is(&world, &task), TaskIs::InWork, "the agent still holds it");
    let told = block_on(world.team.inbox(&me)).unwrap().new_words.remove(&task).unwrap();
    assert_eq!((told.by.as_str(), told.goal.as_str()), ("people/ana", "Write it in Dutch"));
    // It goes on by the number that it has, and hears of the change each time.
    let renewed = block_on(world.team.renew(&me, &held, None)).unwrap();
    assert_eq!(renewed.new_words.unwrap().goal, "Write it in Dutch");
    let some = Push { artifacts: vec![made("a", None, "1")], ..nothing(Some(&renewed.held)) };
    let pushed = world.push(&me, &some).unwrap();
    assert!(pushed.new_words.is_some());
    world.push(&me, &done(&pushed.held.unwrap())).unwrap();
    let line = block_on(world.team.task(&ana(), &task)).unwrap().line.line;
    assert_eq!(
        (line.is, line.by_words),
        (Some(TaskIs::Done), Some(Version(2))),
        "it followed the older words"
    );
}

/// Scenario: tasks-for-people: The agent follows the new words
fn the_agent_follows_the_new_words<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("write")]).remove(0);
    let me = agent("writer");
    let held = world.claim(&me).unwrap().held;
    change(&world, &ana(), &task, |ask| ask.goal = Some("Write it in Dutch".into())).unwrap();
    let words = block_on(world.team.inbox(&me)).unwrap().new_words.remove(&task).unwrap().version;
    refused(&world, "words", || world.push(&me, &Push { words: Some(Version(90)), ..done(&held) }));
    world.push(&me, &Push { words: Some(words), ..done(&held) }).unwrap();
    let line = block_on(world.team.task(&ana(), &task)).unwrap().line.line;
    assert_eq!((line.is, line.by_words), (Some(TaskIs::Done), None));
    assert_eq!(line.changed.unwrap().by, "people/ana");
}

/// Scenario: tasks-for-people: A claim that ended is not brought back
fn a_claim_that_ended_is_not_brought_back<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("write")]).remove(0);
    let (one, two) = (agent("writer"), who("agents/writer", Role::Work, "two"));
    let held = world.claim(&one).unwrap().held;
    change(&world, &ana(), &task, |ask| ask.goal = Some("Else".into())).unwrap();
    world.later(31);
    let second = world.claim(&two).unwrap();
    assert_eq!((&second.held.task, second.task.goal.as_str()), (&task, "Else"));
    assert!(second.new_words.is_none(), "it began with the new words");
    assert!(matches!(world.push(&one, &done(&held)), Err(Error::Lost { .. })));
    world.push(&two, &done(&second.held)).unwrap();
    assert_eq!(world.task(&task).by_words, None);
}

/// Scenario: tasks-for-people: Someone else gets it while an agent works
fn whom_it_is_for<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("write")]).remove(0);
    let give = |to: Option<&str>| {
        change(&world, &ana(), &task, |ask| ask.agent = Some(to.map(key))).map(|done| done.line.agent)
    };
    assert_eq!(give(Some("agents/writer")).unwrap(), Some(key("agents/writer")));
    refused(&world, "agent", || give(Some("prices/may")));
    world.claim(&agent("writer")).unwrap();
    refused(&world, "drop it", || give(Some("agents/other")));
    world.later(31);
    assert_eq!(give(None).unwrap(), None);
    // Whoever gets it has not begun it.
    go(&world, &tom(), &task, TaskIs::InWork).unwrap();
    give(Some("people/mai")).unwrap();
    assert_eq!(is(&world, &task), TaskIs::ToDo);
}

/// Scenario: tasks-for-people: A day that is none
fn a_day_that_is_none<S: Store>(world: World<S>) {
    let task = world.assign(vec![for_tom("call")]).remove(0);
    for day in ["2027-02-30", "tomorrow", ""] {
        refused(&world, "2026-12-31", || {
            change(&world, &tom(), &task, |ask| ask.until = Some(Some(day.into())))
        });
        let new = NewTask { until: Some(day.into()), ..new("other") };
        refused(&world, "2026-12-31", || world.try_assign(&ana(), vec![new], None));
    }
    refused(&world, "title", || change(&world, &tom(), &task, |ask| ask.title = Some(" ".into())));
    refused(&world, "nothing to change", || change(&world, &tom(), &task, |_| {}));
}

/// A change gives the request that takes it back.
fn a_change_is_taken_back<S: Store>(world: World<S>) {
    page(&world, "shop");
    page(&world, "plan");
    let asked = NewTask { scope: Some(key("shop")), until: Some("2026-12-31".into()), ..for_tom("call") };
    let task = world.assign(vec![asked]).remove(0);
    let before = world.task(&task);
    let changed = change(&world, &tom(), &task, |ask| {
        (ask.title, ask.goal) = (Some("Else".into()), Some("Do else".into()));
        (ask.page, ask.until) = (Some(Some(key("plan"))), Some(None));
        ask.agent = Some(Some(key("people/mai")));
    });
    let changed = changed.unwrap();
    assert_eq!((changed.line.page, changed.line.until), (Some(key("plan")), None));
    let back = block_on(world.team.change_task(&ana(), &changed.undo)).unwrap().line;
    assert_eq!((back.title, back.page), (before.title, Some(key("shop"))));
    let now = world.task(&task);
    assert_eq!((now.goal, now.until, now.agent), (before.goal, before.until, before.agent));
}

/// Scenario: tasks-for-people: A task moves to another page
/// Scenario: tasks-for-people: A task is taken from its page
fn a_task_stands_on_another_page<S: Store>(world: World<S>) {
    page(&world, "shop/launch");
    page(&world, "shop/plan");
    let task = world.assign(vec![NewTask { scope: Some(key("shop/launch")), ..new("write") }]).remove(0);
    let on = |page: &str| {
        keys(&world, &ana(), &BoardAsk { page: Some(key(page)), ..BoardAsk::default() }) == [task.clone()]
    };
    assert_eq!((on("shop/launch"), on("shop/plan")), (true, false));
    change(&world, &ana(), &task, |ask| ask.page = Some(Some(key("shop/plan")))).unwrap();
    assert_eq!((on("shop/launch"), on("shop/plan")), (false, true));
    let me = agent("writer");
    let held = world.claim(&me).unwrap().held;
    let push = |name: &str| Push { artifacts: vec![made(name, None, "1")], ..nothing(Some(&held)) };
    refused(&world, "shop/launch", || world.push(&me, &push("shop/plan/web")));
    let held = world.push(&me, &push("shop/launch/web")).unwrap().held.unwrap();
    world.push(&me, &done(&held)).unwrap();
    let line = change(&world, &ana(), &task, |ask| ask.page = Some(None)).unwrap().line;
    assert_eq!((line.page, line.scope), (None, Some(key("shop/launch"))));
    assert_eq!((on("shop/launch"), on("shop/plan")), (false, false));
}

/// Scenario: tasks-for-people: The page of a task moves
fn the_page_of_a_task_moves<S: Store>(world: World<S>) {
    page(&world, "shop/launch");
    let task = world.assign(vec![NewTask { page: Some(key("shop/launch")), ..for_tom("call") }]).remove(0);
    assert_eq!(is(&world, &task), TaskIs::ToDo, "the list knows it from before the move");
    world.move_page("shop/launch", "shop/old/launch");
    let line = block_on(world.team.task(&ana(), &task)).unwrap().line.line;
    assert_eq!((line.page, line.scope), (Some(key("shop/old/launch")), None));
}

/// The same world, where nobody but Ana may read the page `secret`.
fn with_walls<S: Store>(world: World<S>) -> World<S> {
    page(&world, "secret");
    let id = world.get("secret").unwrap().id.unwrap();
    let may = move |who: &Who, page: &FactId| *page != id || who.name.as_str() == "people/ana";
    let team = Team::new(Arc::clone(&world.store), world.clock.clone()).with_walls(may);
    World { team, ..world }
}

/// Scenario: tasks-for-people: A page that the person may not read
fn a_page_that_the_person_may_not_read<S: Store>(world: World<S>) {
    let world = with_walls(world);
    let task = world.assign(vec![for_tom("call")]).remove(0);
    let to = |page: &str| {
        let error = change(&world, &tom(), &task, |ask| ask.page = Some(Some(key(page)))).unwrap_err();
        error.to_string().replace(page, "it")
    };
    assert_eq!(to("secret"), to("none"));
    let new = |page: &str| NewTask { page: Some(key(page)), ..new("other") };
    let ask = |page: &str| world.try_assign(&tom(), vec![new(page)], None).unwrap_err().to_string();
    assert_eq!(ask("secret").replace("secret", "it"), ask("none").replace("none", "it"));
}

/// Scenario: tasks-for-people: The tasks of a page
fn the_tasks_of_a_page<S: Store>(world: World<S>) {
    for name in ["shop/launch", "shop/launch/web", "shop/launches"] {
        page(&world, name);
    }
    let on = |name: &str, page: &str| NewTask { page: Some(key(page)), ..for_tom(name) };
    let tasks = world.assign(vec![
        on("a", "shop/launch"),
        on("b", "shop/launch/web"),
        on("c", "shop/launches"),
        for_tom("d"),
    ]);
    let ask = BoardAsk { page: Some(key("shop/launch")), ..BoardAsk::default() };
    assert_eq!(keys(&world, &tom(), &ask), tasks[..2]);
    go(&world, &tom(), &tasks[0], TaskIs::Done).unwrap();
    let ask = BoardAsk { is: Some(TaskIs::ToDo), ..ask };
    assert_eq!(keys(&world, &tom(), &ask), tasks[1..2]);
    let nobody = world.assign(vec![new("e")]);
    let ask = BoardAsk { for_nobody: true, ..BoardAsk::default() };
    assert_eq!(keys(&world, &tom(), &ask), nobody);
}

/// Scenario: tasks-for-people: The tasks of a person
fn the_tasks_of_a_person<S: Store>(world: World<S>) {
    // The 31st of December 2025 is a Wednesday, so the week ends on the 4th of January.
    let on = |name: &str, day: Option<&str>| NewTask { until: day.map(Into::into), ..for_tom(name) };
    let tasks = world.assign(vec![
        on("sunday", Some("2026-01-04")),
        on("late", Some("2025-12-24")),
        on("none", None),
        on("monday", Some("2026-01-05")),
        on("begun", None),
        on("over", None),
    ]);
    let asked = NewTask { agent: Some(key("agents/writer")), ..new("asked") };
    let asked = world.try_assign(&tom(), vec![asked], None).unwrap();
    world.assign(vec![NewTask { agent: Some(key("people/mai")), ..new("of-mai") }]);
    go(&world, &tom(), &tasks[4], TaskIs::InWork).unwrap();
    go(&world, &tom(), &tasks[5], TaskIs::Done).unwrap();
    let ask = MyTasksAsk { day: Some("2025-12-31".into()) };
    let mine = block_on(world.team.my_tasks(&tom(), &SeenBy::default(), &ask)).unwrap();
    let keys = |lines: &[factkeep_team::shapes::Line]| -> Vec<Key> {
        lines.iter().map(|line| line.key.clone()).collect()
    };
    let these = |places: &[usize]| -> Vec<Key> { places.iter().map(|&at| tasks[at].clone()).collect() };
    assert_eq!(keys(&mine.this_week), these(&[1, 0, 4]));
    assert_eq!(keys(&mine.later), these(&[3, 2]));
    assert_eq!((keys(&mine.asked), keys(&mine.done)), (asked, these(&[5])));
    assert_eq!((mine.this_week_total, mine.later_total, mine.asked_total, mine.done_total), (3, 2, 1, 1));
    let ask = MyTasksAsk { day: Some("soon".into()) };
    refused(&world, "2026-12-31", || block_on(world.team.my_tasks(&tom(), &SeenBy::default(), &ask)));
}

/// Scenario: decide-today: A task for today
fn a_task_for_today<S: Store>(world: World<S>) {
    let far = NewTask { until: Some("2026-04-30".into()), ..for_tom("far") };
    let tasks = world.assign(vec![for_tom("call"), far, for_tom("over"), new("of-nobody")]);
    go(&world, &tom(), &tasks[2], TaskIs::Done).unwrap();
    let last = world.last();
    let mut seen = SeenBy::default();
    let take = |who: &Who, seen: &SeenBy, task: &Key, day: Option<&str>| {
        let ask = TakeForDay { task: task.clone(), day: day.map(Into::into) };
        block_on(world.team.take_for_day(who, seen, &ask))
    };
    let mine = |seen: &SeenBy, day: &str| {
        block_on(world.team.my_tasks(&tom(), seen, &MyTasksAsk { day: Some(day.into()) })).unwrap()
    };
    let was = take(&tom(), &seen, &tasks[1], Some("2026-03-01")).unwrap();
    assert_eq!(was.undo.day, None);
    seen.days.insert(tasks[1].clone(), "2026-03-01".into());
    let day = mine(&seen, "2026-03-01");
    assert_eq!(
        (day.this_week[0].key.clone(), day.this_week_total, day.later_total),
        (tasks[1].clone(), 1, 1)
    );
    assert_eq!(day.days, [was.now]);
    assert_eq!(day.this_week[0].until.as_deref(), Some("2026-04-30"), "the last day stays");
    assert_eq!(world.last(), last, "nobody else learns of it");
    assert_eq!(mine(&SeenBy::default(), "2026-03-01").later_total, 2);
    // The day is over, and the task stands where its last day puts it.
    let next = mine(&seen, "2026-03-02");
    assert_eq!((next.this_week_total, next.later_total, next.days), (0, 2, vec![]));
    let undo = take(&tom(), &seen, &tasks[1], None).unwrap().undo;
    assert_eq!(undo.day.as_deref(), Some("2026-03-01"));
    for (task, day) in [(0, "2026-02-01"), (0, "soon"), (2, "2026-03-01"), (3, "2026-03-01")] {
        assert!(
            matches!(take(&tom(), &seen, &tasks[task], Some(day)), Err(Error::Invalid(_))),
            "{task} {day}"
        );
    }
    assert!(matches!(take(&agent("stock"), &seen, &tasks[0], None), Err(Error::Invalid(_))));
    let none = key("sys/tasks/none");
    assert!(matches!(take(&tom(), &seen, &none, None), Err(Error::NotFound(_))));
    let world = with_walls(world);
    let hidden = NewTask { agent: Some(key("people/mai")), page: Some(key("secret")), ..new("hidden") };
    let hidden = world.assign(vec![hidden]).remove(0);
    let ask = TakeForDay { task: hidden, day: Some("2026-03-01".into()) };
    let asked = block_on(world.team.take_for_day(&mai(), &SeenBy::default(), &ask));
    assert!(matches!(asked, Err(Error::NotFound(_))));
}

/// Scenario: tasks-for-people: A task on a closed page
/// Scenario: keyboard: A task on a closed page
fn a_task_on_a_closed_page<S: Store>(world: World<S>) {
    let world = with_walls(world);
    let on = |page: &str| NewTask { page: Some(key(page)), ..new("page") };
    let below = NewTask { scope: Some(key("secret/below")), ..new("below") };
    let hidden = world.assign(vec![on("secret"), below, NewTask { name: "both".into(), ..on("secret") }]);
    let mine = NewTask { agent: Some(key("people/mai")), ..on("secret") };
    world.assign(vec![mine]);
    let open = world.assign(vec![new("open")]);
    let ask = BoardAsk { names: true, ..BoardAsk::default() };
    let board = block_on(world.team.board(&mai(), &ask)).unwrap();
    assert_eq!((board.total, board.counts.values().sum::<usize>()), (1, 1), "no count tells of them");
    assert!(board.scopes.is_empty(), "{:?}", board.scopes);
    assert_eq!(keys(&world, &mai(), &BoardAsk::default()), open);
    assert_eq!(keys(&world, &ana(), &BoardAsk::default()).len(), 5);
    // A search is the same.
    let named = |who: &Who| block_on(world.team.tasks_named(who, |_| true, 10)).unwrap().len();
    assert_eq!((named(&mai()), named(&ana())), (1, 5), "a search does not tell of them either");
    for task in &hidden {
        assert!(matches!(block_on(world.team.task(&mai(), task)), Err(Error::NotFound(_))));
        for tried in [
            go(&world, &mai(), task, TaskIs::InWork).map(drop),
            change(&world, &mai(), task, |ask| ask.until = Some(None)).map(drop),
        ] {
            assert!(matches!(tried, Err(Error::NotFound(_))), "{tried:?}");
        }
    }
    let own = block_on(world.team.my_tasks(&mai(), &SeenBy::default(), &MyTasksAsk::default())).unwrap();
    assert_eq!((own.later_total, own.this_week_total), (0, 0));
}

/// Scenario: tasks-for-people: What came out of a task
fn what_came_out_of_a_task<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("write")]).remove(0);
    let me = agent("writer");
    let held = world.claim(&me).unwrap().held;
    let push = Push { artifacts: vec![made("a", None, "1"), made("b", None, "2")], ..done(&held) };
    world.push(&me, &push).unwrap();
    let board = block_on(world.team.board(&tom(), &BoardAsk::default())).unwrap();
    let line = &board.lines[0].line;
    let both: Vec<Dependency> = vec![at("a", 1), at("b", 1)];
    assert_eq!((&line.key, &line.made), (&task, &both));
}

fn open<S: Store>(world: &World<S>, who: &Who, task: &Key) -> Result<OpenedTask, Error> {
    let saw = world.get(task.as_str()).unwrap().version;
    block_on(world.team.open_task(who, &OpenTask { task: task.clone(), saw }))
}

fn artifact<S: Store>(world: &World<S>, page: &Key) -> Artifact {
    Artifact::read(&world.get(page.as_str()).unwrap().fact).unwrap().unwrap()
}

/// Scenario: tasks-for-people: A task is opened as a page
fn a_task_is_opened_as_a_page<S: Store>(world: World<S>) {
    page(&world, "shop");
    let asked = NewTask { title: "Call the 12 shops!".into(), page: Some(key("shop")), ..for_tom("call") };
    let task = world.assign(vec![asked.clone()]).remove(0);
    refused(&world, "claim it and hand it in", || open(&world, &agent("writer"), &task));
    refused(&world, "whoever it is for", || open(&world, &mai(), &task));
    let opened = open(&world, &tom(), &task).unwrap();
    assert_eq!(opened.page, at("shop/call-the-12-shops", 1));
    assert_eq!(opened.line.own_page, Some(key("shop/call-the-12-shops")));
    let shown = artifact(&world, &opened.page.key);
    assert_eq!(
        (shown.title.as_str(), shown.body),
        ("Call the 12 shops!", Body::Markdown("Write it down".into()))
    );
    assert_eq!(world.task(&task).goal, "Write it down");
    let before = world.last();
    assert_eq!(open(&world, &tom(), &task).unwrap().page, opened.page);
    assert_eq!(world.last(), before, "a second time writes nothing");
    // Another task of this name gets a place of its own.
    let second = world.assign(vec![asked]).remove(0);
    assert_eq!(open(&world, &tom(), &second).unwrap().page.key, key("shop/call-the-12-shops-2"));
    // One that stands nowhere gets it at the top.
    let alone = world.assign(vec![NewTask { title: "\u{e9}\u{e9}n".into(), ..for_tom("alone") }]).remove(0);
    assert_eq!(open(&world, &tom(), &alone).unwrap().page.key, key("n"));
    // Whoever does the task gets what stands on its page.
    let work = world.assign(vec![new("work")]).remove(0);
    let own = open(&world, &ana(), &work).unwrap().page;
    let claimed = world.claim(&agent("writer")).unwrap();
    assert!(
        claimed.task.inputs.iter().any(|input| input.key == own.key && input.version == Some(own.version))
    );
}

/// Scenario: tasks-for-people: One title for both
fn one_title_for_both<S: Store>(world: World<S>) {
    let task = world.assign(vec![for_tom("call")]).remove(0);
    let own = open(&world, &tom(), &task).unwrap().page.key;
    let titles = || (world.task(&task).title, artifact(&world, &own).title);
    change(&world, &tom(), &task, |ask| ask.title = Some("One".into())).unwrap();
    assert_eq!(titles(), ("One".into(), "One".into()));

    // By a write of the page, as the app makes it.
    let now = world.get(own.as_str()).unwrap();
    let mut fact = now.fact.clone();
    fact.value = serde_json::json!({"_artifact": {"title": "Two", "body": {"markdown": "Else"}}});
    let expected = factkeep_contract::Expected { key: own.clone(), version: Some(now.version) };
    let wrote =
        block_on(world.team.write(&tom(), vec![Write::new(own.clone(), fact)], vec![expected])).unwrap();
    assert_eq!(wrote.versions.len(), 1, "whoever writes hears of their own writes");
    assert_eq!(titles(), ("Two".into(), "Two".into()));

    // A server that has just started knows it too.
    let again = Team::new(Arc::clone(&world.store), world.clock.clone());
    let push = Push { artifacts: vec![made(own.as_str(), Some(3), "Text")], ..nothing(None) };
    block_on(again.push(&tom(), &push)).unwrap();
    assert_eq!(titles(), (own.to_string(), own.to_string()));

    // By an agent that does not work on it. For whoever does, the page is the order.
    let work = world.assign(vec![new("work")]).remove(0);
    let own = open(&world, &ana(), &work).unwrap().page.key;
    let me = agent("writer");
    let held = world.claim(&me).unwrap().held;
    let three = made(own.as_str(), Some(1), "Text");
    world.push(&me, &Push { artifacts: vec![three.clone()], ..nothing(Some(&held)) }).unwrap_err();
    assert_eq!(world.task(&work).title, "Do work", "nothing was written");
    world.push(&agent("checker"), &Push { artifacts: vec![three], ..nothing(None) }).unwrap();
    assert_eq!(world.task(&work).title, own.as_str(), "that is how the test calls what it makes");
    world.push(&me, &done(&held)).unwrap();
}

/// Scenario: tasks-for-people: A new title for an approved page
fn a_new_title_for_an_approved_page<S: Store>(world: World<S>) {
    let task = world.assign(vec![for_tom("call")]).remove(0);
    let own = open(&world, &tom(), &task).unwrap().page.key;
    world.judge(own.as_str(), 1, factkeep_contract::Act::Approve);
    change(&world, &tom(), &task, |ask| ask.title = Some("Else".into())).unwrap();
    let now = world.get(own.as_str()).unwrap();
    assert_eq!((now.version, artifact(&world, &own).title.as_str()), (Version(2), "Else"));
    let both = [own.clone(), factkeep_contract::Review::decision_key(&own)];
    let histories = block_on(world.store.history(&both, factkeep_contract::At::Latest)).unwrap();
    assert_eq!(factkeep_team::approved_version(&histories[0], &histories[1]), Some(Version(1)));
    let today = block_on(world.team.today(&ana(), &factkeep_team::shapes::SeenBy::default())).unwrap();
    assert_eq!(today.yes.iter().map(|one| &one.what.key).collect::<Vec<_>>(), [&own]);
}

/// Its own page moves with the task, and with all that belongs to that page.
fn its_own_page_goes_along<S: Store>(world: World<S>) {
    for name in ["shop", "plan"] {
        page(&world, name);
    }
    let task = world.assign(vec![NewTask { page: Some(key("shop")), ..for_tom("call") }]).remove(0);
    let own = open(&world, &tom(), &task).unwrap().page.key;
    assert_eq!(own, key("shop/do-call"));
    page(&world, "shop/do-call/notes");
    let put = |page: Option<&str>| change(&world, &tom(), &task, |ask| ask.page = Some(page.map(key)));
    refused(&world, "its own page", || put(Some("shop/do-call/notes")));
    let changed = change(&world, &tom(), &task, |ask| {
        (ask.page, ask.title) = (Some(Some(key("plan"))), Some("Else".into()));
    });
    let changed = changed.unwrap();
    assert_eq!(artifact(&world, &key("plan/do-call")).title, "Else");
    assert_eq!((changed.line.page, changed.line.own_page), (Some(key("plan")), Some(key("plan/do-call"))));
    assert_eq!(world.get("shop/do-call/notes").unwrap().key, key("plan/do-call/notes"));
    let back = block_on(world.team.change_task(&tom(), &changed.undo)).unwrap().line;
    assert_eq!((back.page, back.own_page), (Some(key("shop")), Some(key("shop/do-call"))));
    assert_eq!((back.title, artifact(&world, &own).title), ("Do call".into(), "Do call".into()));
    assert_eq!(put(None).unwrap().line.own_page, Some(key("do-call")));
}

/// Tasks as 0.1 wrote them, in each state.
/// Scenario: tasks-for-people: A space from before
fn a_space_from_before<S: Store>(world: World<S>) {
    let at = "2026-02-28T09:00:00Z";
    let claimed = serde_json::json!({"claimed": {"by": "agents/writer", "instance": "one", "until": at}});
    let states = [
        ("open", serde_json::json!("open"), TaskIs::ToDo),
        ("claimed", claimed, TaskIs::ToDo),
        ("waits", serde_json::json!({"waiting": "Which month?"}), TaskIs::Waits),
        ("done", serde_json::json!("done"), TaskIs::Done),
        ("dropped", serde_json::json!({"dropped": "Too late"}), TaskIs::Dropped),
    ];
    let mut stored = Vec::new();
    for (name, state, is) in states {
        let task = serde_json::json!({"_task": {
            "title": name, "goal": "Write it down", "for": "agents/writer", "asked_by": "people/ana",
            "asked_at": at, "depth": 0, "scope": "shop/launch", "tries": 0, "asked": 0, "state": state,
        }});
        let key = key(&format!("sys/tasks/{name}"));
        let fact = |value| {
            factkeep_contract::Fact::new(
                value,
                factkeep_contract::Kind::Asserted,
                factkeep_contract::Status::Supported,
            )
        };
        world.put(key.as_str(), fact(task.clone()));
        stored.push((key, task, is));
    }
    let before = world.last();
    let ask = BoardAsk { page: Some(key("shop/launch")), ..BoardAsk::default() };
    let board = block_on(world.team.board(&tom(), &ask)).unwrap();
    assert_eq!(board.total, 5);
    for (key, value, is) in stored {
        let line = board.lines.iter().find(|line| line.line.key == key).unwrap();
        assert_eq!((line.line.is, &line.line.page), (Some(is), &line.line.scope), "{key}");
        assert_eq!(world.task(&key).fact().value, value, "it is written as it was");
    }
    assert_eq!(world.last(), before, "nothing was written");
}

/// Scenario: tasks-for-people: A person moves a step or a question
fn a_step_and_a_question_end_as_before<S: Store>(world: World<S>) {
    page(&world, "shop/launch");
    let ask =
        AskPage { page: at("shop/launch", 1), agent: key("agents/stock"), question: "Is this right?".into() };
    let question = block_on(world.team.ask_page(&tom(), &ask)).unwrap().question;
    refused(&world, "ends with its answer", || go(&world, &tom(), &question, TaskIs::Done));

    let step = world.assign(vec![new("write")]).remove(0);
    let mut task = world.task(&step);
    let of = json!({"run": "sys/runs/r1", "name": "write", "gives": []});
    task.step = Some(serde_json::from_value(of).unwrap());
    world.put(step.as_str(), task.fact());
    refused(&world, "is a step of a run", || go(&world, &tom(), &step, TaskIs::Done));
}
