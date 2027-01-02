//! The page from a canvas: its pin, stale and update, approval, and tasks on the page and canvas.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, block_on, key, new, nothing, who};
use factkeep_contract::{
    Act, Artifact, At, Body, Canvas, CanvasAt, CanvasElement, CanvasKind, Dependency, Key, State, Store,
    Task, Version,
};
use factkeep_team::Error;
use factkeep_team::shapes::{
    ApproveCanvasPage, BoardAsk, CanvasPageView, CreateCanvasTasks, Judge, NewCanvasPage, NewPage,
    ReadCanvas, Role, TaskIs, UpdateCanvasPage,
};
use serde_json::json;

const CANVAS: &str = "canvases/launch";
const PAGE: &str = "plans/launch";

fn sticky(id: &str, text: &str) -> CanvasElement {
    CanvasElement {
        id: id.into(),
        frame: None,
        at: CanvasAt { x: 0.0, y: 0.0, width: 220.0, height: 120.0 },
        kind: CanvasKind::Sticky { text: text.into() },
    }
}

fn frame(id: &str, title: &str) -> CanvasElement {
    CanvasElement {
        id: id.into(),
        frame: None,
        at: CanvasAt { x: 0.0, y: 0.0, width: 400.0, height: 300.0 },
        kind: CanvasKind::Frame { title: title.into() },
    }
}

fn push_elements<S: Store>(world: &World<S>, saw: Option<u64>, elements: Vec<CanvasElement>) {
    let canvas = serde_json::to_value(Canvas { format: 1, elements, properties: String::new() }).unwrap();
    let artifact = json!({"_artifact": {"title": "Launch sketch", "body": {"canvas": canvas}}});
    let made = factkeep_team::shapes::Made { key: key(CANVAS), saw: saw.map(Version), artifact };
    world.push(&ana(), &factkeep_team::shapes::Push { artifacts: vec![made], ..nothing(None) }).unwrap();
}

fn new_page(view: CanvasPageView, elements: Vec<String>) -> NewCanvasPage {
    NewCanvasPage {
        canvas: Dependency::new(key(CANVAS), Version(1)),
        elements,
        page: NewPage { key: key(PAGE), title: Some("Launch plan".into()), view, text: None },
    }
}

fn page<S: Store>(world: &World<S>, key_at: &str) -> factkeep_contract::Record {
    world.get(key_at).unwrap()
}

fn shown<S: Store>(world: &World<S>, key_at: &str) -> Option<factkeep_team::shapes::CanvasPageShown> {
    block_on(world.team.canvas_page_shown(&ana(), &key(key_at), None)).unwrap()
}

fn task_input_version<S: Store>(world: &World<S>, task: &Key, at: &str) -> Option<u64> {
    let record = world.get(task.as_str()).unwrap();
    let task = Task::read(&record.fact).unwrap();
    task.inputs.iter().find(|one| one.key == key(at)).and_then(|one| one.version).map(|one| one.0)
}

fn approved_task<S: Store>(_world: &World<S>, page_key: &str, name: &str, owner: &str) -> NewTask {
    let mut task = new(name);
    task.title = format!("Do {name}");
    task.goal = format!("Finish {name} from the page.");
    task.agent = Some(key(owner));
    let _ = page_key;
    task
}

use factkeep_team::shapes::NewTask;

/// Scenario: canvas-handoff: New page from the canvas
/// Scenario: canvas-handoff: The page pins the canvas
/// Scenario: canvas-handoff: The canvas and the page link
/// Scenario: canvas-handoff: The page says where it came from
/// Scenario: canvas-handoff: The plan page shows the plan
#[test]
fn a_page_from_a_canvas_is_ordinary_and_pinned() {
    let world = common::in_memory();
    let mut inside = sticky("s1", "Who is it for?");
    inside.frame = Some("f1".into());
    let mut question = sticky("s2", "Price is unclear?");
    question.frame = Some("f1".into());
    push_elements(&world, None, vec![frame("f1", "Launch"), inside, question, sticky("s3", "Elsewhere")]);

    // Choosing elements inside a frame brings the frame along, and leaves what is outside it out.
    let made = block_on(
        world.team.new_canvas_page(&ana(), &new_page(CanvasPageView::Plan, vec!["s1".into(), "s2".into()])),
    )
    .unwrap();
    assert_eq!(made.page.key, key(PAGE));
    assert_eq!(made.page.version, Version(1));
    assert_eq!(made.canvas, Dependency::new(key(CANVAS), Version(1)));
    assert_eq!(made.elements, ["f1", "s1", "s2"]);
    assert_eq!(made.view, CanvasPageView::Plan);
    assert!(!made.stale, "a page made from the newest version is not stale");
    assert_eq!(made.canvas_newest, Some(Version(1)));
    assert_eq!(made.approved, None);
    assert!(made.tasks.is_empty());

    // It is an ordinary Markdown page that rests on the canvas version and claims no citation.
    let record = page(&world, PAGE);
    let artifact = Artifact::read(&record.fact).unwrap().unwrap();
    let Body::Markdown(text) = &artifact.body else { panic!("the plan page is no Markdown page") };
    assert_eq!(artifact.cites, Vec::new(), "the page claims no per-passage citation");
    assert_eq!(record.fact.rests_on, [Dependency::new(key(CANVAS), Version(1))]);
    for heading in [
        "## Goal",
        "## What we know",
        "## Approach",
        "## Open questions",
        "## Sources",
        "## Tasks",
        "## Human check",
    ] {
        assert!(text.contains(heading), "the plan page shows {heading}: {text}");
    }
    assert!(text.contains("Who is it for?"));
    assert!(text.contains("Price is unclear?"));
    assert!(!text.contains("Elsewhere"), "an element that was not chosen is not used: {text}");
    assert!(text.contains("From the canvas [Launch sketch](/w/canvases/launch?v=1) at version 1."), "{text}");
    assert!(text.contains("Elements used: f1, s1, s2."), "{text}");
    assert!(text.contains("Page view: plan."), "{text}");
    assert!(text.contains("[Tasks](# \"part: tasks; whole\")"), "{text}");

    // The canvas links to the page, and the links resolve.
    let canvas = block_on(
        world
            .team
            .read_canvas(&ana(), &ReadCanvas { key: key(CANVAS), version: None, after: None, limit: None }),
    )
    .unwrap();
    assert_eq!(canvas.pages.len(), 1, "the canvas links to the page");
    let link = &canvas.pages[0];
    assert_eq!((&link.key, &link.version, &link.title), (&key(PAGE), &Version(1), &"Launch plan".to_owned()));
    assert_eq!(link.canvas_version, Version(1));
    assert_eq!(link.elements, ["f1", "s1", "s2"]);
    assert_eq!(link.view, CanvasPageView::Plan);
    assert!(!link.stale);
    // Both links open a version that is stored.
    assert!(
        block_on(world.store.history(std::slice::from_ref(&key(PAGE)), At::Latest))
            .unwrap()
            .remove(0)
            .iter()
            .any(|one| one.version == Version(1))
    );
    assert!(
        block_on(world.store.history(std::slice::from_ref(&key(CANVAS)), At::Latest))
            .unwrap()
            .remove(0)
            .iter()
            .any(|one| one.version == Version(1))
    );
}

/// Scenario: canvas-handoff: No page is made
/// Scenario: canvas-handoff: Another output
/// Scenario: canvas-handoff: Another page is not a plan
#[test]
fn other_outputs_are_ordinary_pages_and_nothing_makes_a_page_by_itself() {
    let world = common::in_memory();
    push_elements(&world, None, vec![sticky("s1", "The launch")]);
    // A save, a comment and a proposal make no page.
    push_elements(&world, Some(1), vec![sticky("s1", "The launch"), sticky("s2", "A new idea")]);
    let canvas = block_on(
        world
            .team
            .read_canvas(&ana(), &ReadCanvas { key: key(CANVAS), version: None, after: None, limit: None }),
    )
    .unwrap();
    assert!(canvas.pages.is_empty(), "sketching alone makes no page");
    assert!(world.get(PAGE).is_none(), "no plan page was made");

    // A summary, decision, brief and free page are ordinary Markdown pages, and none of them is a plan.
    for (name, view, heading) in [
        ("summaries/launch", CanvasPageView::Summary, "## Summary"),
        ("decisions/launch", CanvasPageView::Decision, "## What we decided"),
        ("briefs/launch", CanvasPageView::Brief, "## Brief"),
        ("notes/launch", CanvasPageView::Free, "The launch"),
    ] {
        let ask = NewCanvasPage {
            canvas: Dependency::new(key(CANVAS), Version(2)),
            elements: Vec::new(),
            page: NewPage { key: key(name), title: Some(name.into()), view, text: None },
        };
        let made = block_on(world.team.new_canvas_page(&ana(), &ask)).unwrap();
        assert_eq!(made.view, view);
        assert_eq!(made.page.key, key(name));
        assert_eq!(made.elements, ["s1", "s2"], "without a selection the whole canvas is used");
        let record = page(&world, name);
        let artifact = Artifact::read(&record.fact).unwrap().unwrap();
        let Body::Markdown(text) = &artifact.body else { panic!("{name} is no ordinary Markdown page") };
        assert!(text.contains(heading), "{name}: {text}");
        assert!(text.contains("Elements used: s1, s2."), "{name}: {text}");
        assert!(!text.contains("## Goal"), "{name} does not become a plan by default: {text}");
        assert!(!text.contains("## Human check"), "{name} is not a plan: {text}");
        assert_eq!(record.fact.rests_on, [Dependency::new(key(CANVAS), Version(2))]);
    }
    let canvas = block_on(
        world
            .team
            .read_canvas(&ana(), &ReadCanvas { key: key(CANVAS), version: None, after: None, limit: None }),
    )
    .unwrap();
    assert_eq!(canvas.pages.len(), 4, "the canvas links to each ordinary page");
    assert!(canvas.pages.iter().all(|link| link.view != CanvasPageView::Plan), "none of them is a plan");
}

/// Scenario: canvas-handoff: The canvas changes
/// Scenario: canvas-handoff: The page is updated
#[test]
fn the_page_is_stale_until_it_is_updated_to_a_newer_canvas_version() {
    let world = common::in_memory();
    push_elements(&world, None, vec![sticky("s1", "Who is it for?"), sticky("s2", "Price?")]);
    block_on(world.team.new_canvas_page(&ana(), &new_page(CanvasPageView::Plan, Vec::new()))).unwrap();

    // The canvas moves to version 2.
    push_elements(
        &world,
        Some(1),
        vec![sticky("s1", "Who is it for?"), sticky("s2", "Price?"), sticky("s3", "A new note")],
    );
    let stale = shown(&world, PAGE).unwrap();
    assert!(stale.stale, "a newer canvas version marks the page stale");
    assert_eq!(stale.canvas.version, Version(1));
    assert_eq!(stale.canvas_newest, Some(Version(2)));
    assert_eq!(stale.elements, ["s1", "s2"], "its sources still name the elements and version that it used");
    let old = page(&world, PAGE);
    let Body::Markdown(old_text) = Artifact::read(&old.fact).unwrap().unwrap().body else { panic!() };
    assert!(old_text.contains("at version 1"), "{old_text}");
    assert!(!old_text.contains("s3"), "{old_text}");
    let canvas = block_on(
        world
            .team
            .read_canvas(&ana(), &ReadCanvas { key: key(CANVAS), version: None, after: None, limit: None }),
    )
    .unwrap();
    assert!(canvas.pages[0].stale, "the canvas says that the page is stale too");

    // A person updates the page to version 8... here, to canvas version 2.
    let updated = block_on(world.team.update_canvas_page(
        &ana(),
        &UpdateCanvasPage {
            page: Dependency::new(key(PAGE), Version(1)),
            canvas: Dependency::new(key(CANVAS), Version(2)),
            elements: vec!["s1".into(), "s2".into(), "s3".into()],
            title: None,
            text: None,
        },
    ))
    .unwrap();
    assert_eq!(updated.page.version, Version(2), "updating makes a new page version");
    assert_eq!(updated.canvas, Dependency::new(key(CANVAS), Version(2)));
    assert!(!updated.stale, "the page is no longer stale from that change");
    assert_eq!(updated.canvas_newest, Some(Version(2)));
    assert_eq!(updated.elements, ["s1", "s2", "s3"]);
    assert_eq!(updated.approved, None, "the old approval does not cover the new version");
    let history =
        block_on(world.store.history(std::slice::from_ref(&key(PAGE)), At::Latest)).unwrap().remove(0);
    assert_eq!(history.len(), 2, "the old page version stays");
    assert_eq!(history[0].version, Version(1));
    let Body::Markdown(v1) = Artifact::read(&history[0].fact).unwrap().unwrap().body else { panic!() };
    assert!(v1.contains("at version 1"), "the old page still names version 1: {v1}");
    assert_eq!(history[1].fact.rests_on, [Dependency::new(key(CANVAS), Version(2))]);
    let Body::Markdown(v2) = Artifact::read(&history[1].fact).unwrap().unwrap().body else { panic!() };
    assert!(v2.contains("at version 2"), "{v2}");
    assert!(v2.contains("s1, s2, s3"), "{v2}");
}

/// Scenario: canvas-handoff: A person approves the page
/// Scenario: canvas-handoff: An agent tries to approve
/// Scenario: canvas-handoff: Tasks wait for approval
/// Scenario: canvas-handoff: Tasks are ordinary and pinned
/// Scenario: canvas-handoff: A reader creates tasks
#[test]
fn a_person_approves_and_then_creates_ordinary_pinned_tasks() {
    let world = common::in_memory();
    push_elements(&world, None, vec![sticky("s1", "Who is it for?")]);
    block_on(world.team.new_canvas_page(&ana(), &new_page(CanvasPageView::Plan, Vec::new()))).unwrap();
    let page_at = Dependency::new(key(PAGE), Version(1));

    // An agent cannot approve the page, though its key says approve.
    let agent_approver = who("agents/writer", Role::Approve, "one");
    let refused = block_on(world.team.approve_canvas_page(
        &agent_approver,
        &ApproveCanvasPage { page: page_at.clone(), text: String::new(), moved: Vec::new() },
    ))
    .unwrap_err();
    assert!(matches!(refused, Error::OnlyPeople { .. }), "{refused:?}");
    let judge = Judge {
        key: key(PAGE),
        saw: Version(1),
        act: Act::Approve,
        text: String::new(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    let refused = block_on(world.team.review(&agent_approver, &judge)).unwrap_err();
    assert!(
        matches!(refused, Error::OnlyPeople { .. } | Error::Forbidden { .. }),
        "the ordinary approval also refuses an agent: {refused:?}"
    );
    assert_eq!(shown(&world, PAGE).unwrap().approved, None, "the page still waits for a person");

    // Tasks cannot be created before approval.
    let task = approved_task(&world, PAGE, "draft", "agents/writer");
    let refused = block_on(world.team.create_canvas_tasks(
        &ana(),
        &CreateCanvasTasks { page: page_at.clone(), tasks: vec![task.clone()] },
    ))
    .unwrap_err();
    assert!(matches!(refused, Error::Invalid(_)), "{refused:?}");
    assert!(refused.to_string().contains("not approved"), "{refused}");
    assert_eq!(block_on(world.team.board(&ana(), &BoardAsk::default())).unwrap().total, 0);

    // A person who may approve approves version 1, and the approval names the person.
    let approved = block_on(world.team.approve_canvas_page(
        &ana(),
        &ApproveCanvasPage { page: page_at.clone(), text: String::new(), moved: Vec::new() },
    ))
    .unwrap();
    let yes = approved.approved.clone().expect("the page is approved");
    assert_eq!(yes.version, Version(1));
    assert_eq!(yes.by, "people/ana");
    assert!(yes.at.is_some(), "the approval says when");
    assert_eq!(approved.page.version, Version(1));

    // Three ordinary tasks with owners and inputs that pin the page and the canvas.
    let tasks = vec![
        approved_task(&world, PAGE, "draft", "agents/writer"),
        approved_task(&world, PAGE, "review", "agents/researcher"),
        approved_task(&world, PAGE, "publish", "people/bo"),
    ];
    let made =
        block_on(world.team.create_canvas_tasks(&ana(), &CreateCanvasTasks { page: page_at.clone(), tasks }))
            .unwrap();
    assert_eq!(made.tasks.len(), 3, "three tasks show on the page");
    assert_eq!(made.page.version, Version(1));
    let board =
        block_on(world.team.board(&ana(), &BoardAsk { page: Some(key(PAGE)), ..BoardAsk::default() }))
            .unwrap();
    assert_eq!(board.lines.len(), 3, "they show in the ordinary task board on the page");
    for line in &made.tasks {
        assert_eq!(line.line.page.as_ref(), Some(&key(PAGE)), "each task stands on the page");
        let record = world.get(line.line.key.as_str()).unwrap();
        let task = Task::read(&record.fact).unwrap();
        assert_eq!(task.page, Some(key(PAGE)));
        assert_eq!(task_input_version(&world, &line.line.key, PAGE), Some(1));
        assert_eq!(task_input_version(&world, &line.line.key, CANVAS), Some(1));
        assert!(task.agent.is_some(), "each task has an owner");
        assert_eq!(task.scope, Some(key(PAGE)));
        assert!(line.line.is.is_some(), "the task card reads the task's state");
    }
    // No second tracker: these are the tasks of the board of the space.
    let all = block_on(world.team.board(&ana(), &BoardAsk::default())).unwrap();
    assert_eq!(all.total, 3);

    // A reader cannot create tasks, and an agent cannot either.
    let before = block_on(world.team.board(&ana(), &BoardAsk::default())).unwrap().total;
    let reader = who("people/guest", Role::Read, "page");
    let refused = block_on(world.team.create_canvas_tasks(
        &reader,
        &CreateCanvasTasks {
            page: page_at.clone(),
            tasks: vec![approved_task(&world, PAGE, "nope", "agents/writer")],
        },
    ))
    .unwrap_err();
    assert!(matches!(refused, Error::Forbidden { .. }), "{refused:?}");
    let refused = block_on(world.team.create_canvas_tasks(
        &agent("writer"),
        &CreateCanvasTasks {
            page: page_at,
            tasks: vec![approved_task(&world, PAGE, "nope2", "agents/writer")],
        },
    ))
    .unwrap_err();
    assert!(matches!(refused, Error::OnlyPeople { .. }), "{refused:?}");
    assert_eq!(
        block_on(world.team.board(&ana(), &BoardAsk::default())).unwrap().total,
        before,
        "no task was added"
    );
}

/// Scenario: canvas-handoff: A task moves
/// Scenario: canvas-handoff: A task is done
/// Scenario: canvas-handoff: A task waits for a person
/// Scenario: canvas-handoff: The page is stale and tasks exist
#[test]
fn task_state_returns_to_the_page_and_the_canvas() {
    let world = common::in_memory();
    push_elements(&world, None, vec![sticky("s1", "Who is it for?")]);
    block_on(world.team.new_canvas_page(&ana(), &new_page(CanvasPageView::Plan, Vec::new()))).unwrap();
    let page_at = Dependency::new(key(PAGE), Version(1));
    block_on(world.team.approve_canvas_page(
        &ana(),
        &ApproveCanvasPage { page: page_at.clone(), text: String::new(), moved: Vec::new() },
    ))
    .unwrap();
    let made = block_on(world.team.create_canvas_tasks(
        &ana(),
        &CreateCanvasTasks {
            page: page_at.clone(),
            tasks: vec![
                approved_task(&world, PAGE, "draft", "agents/writer"),
                approved_task(&world, PAGE, "review", "agents/writer"),
            ],
        },
    ))
    .unwrap();
    let (first, second) = (made.tasks[0].line.key.clone(), made.tasks[1].line.key.clone());

    let state_of = |world: &World<_>, task: &Key| -> (Option<TaskIs>, State) {
        let page = shown(world, PAGE).unwrap();
        let line =
            page.tasks.iter().find(|one| one.line.key == *task).expect("the page shows the task").clone();
        let canvas =
            block_on(world.team.read_canvas(
                &ana(),
                &ReadCanvas { key: key(CANVAS), version: None, after: None, limit: None },
            ))
            .unwrap();
        let on_canvas =
            canvas.tasks.iter().find(|one| one.line.key == *task).expect("the canvas shows the task").clone();
        assert_eq!(on_canvas.line.is, line.line.is, "the canvas and the page read one state");
        assert_eq!(on_canvas.line.state, line.line.state);
        (line.line.is, line.line.state)
    };

    // A task moves: it is claimed and worked on.
    let claimed = world.claim_named(&agent("writer"), &first).unwrap();
    let (is, state) = state_of(&world, &first);
    assert_eq!(is, Some(TaskIs::InWork), "the page and the canvas show the new state");
    assert!(matches!(state, State::Claimed(_)), "{state:?}");
    // The link to the task resolves, and it names the page and the canvas at their versions.
    assert!(world.get(first.as_str()).is_some());
    assert_eq!(task_input_version(&world, &first, CANVAS), Some(1));

    // A task is done.
    world.push(&agent("writer"), &common::done(&claimed.held)).unwrap();
    let (is, state) = state_of(&world, &first);
    assert_eq!((is, state), (Some(TaskIs::Done), State::Done), "done where the page and canvas are shown");

    // A task waits for a person.
    let claimed = world.claim_named(&agent("writer"), &second).unwrap();
    block_on(world.team.ask(
        &agent("writer"),
        &factkeep_team::shapes::Ask {
            held: claimed.held,
            question: "Which budget?".into(),
            questions: Vec::new(),
        },
    ))
    .unwrap();
    let (is, state) = state_of(&world, &second);
    assert_eq!(is, Some(TaskIs::Waits), "the page and canvas say that it waits for a person");
    assert!(matches!(state, State::Waiting(_)), "nothing is marked done: {state:?}");

    // The page is stale and tasks exist: the page says stale, the tasks and links remain, and a person updates it.
    push_elements(&world, Some(1), vec![sticky("s1", "Who is it for?"), sticky("s3", "After the tasks")]);
    let stale = shown(&world, PAGE).unwrap();
    assert!(stale.stale, "the page says stale");
    assert_eq!(stale.tasks.len(), 2, "the tasks remain");
    assert!(stale.tasks.iter().any(|one| one.line.key == first));
    assert!(stale.tasks.iter().any(|one| one.line.key == second));
    assert!(
        world.get(first.as_str()).is_some() && world.get(second.as_str()).is_some(),
        "their links remain"
    );
    let updated = block_on(world.team.update_canvas_page(
        &ana(),
        &UpdateCanvasPage {
            page: page_at,
            canvas: Dependency::new(key(CANVAS), Version(2)),
            elements: vec!["s1".into(), "s3".into()],
            title: None,
            text: None,
        },
    ))
    .unwrap();
    assert!(!updated.stale, "a person can update the page");
    assert_eq!(updated.tasks.len(), 2, "the tasks stay with the new page version");
}
