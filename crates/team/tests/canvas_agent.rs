//! What an agent may not do on a canvas, and what a person hands over from it as an ordinary task.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use common::{World, agent, ana, block_on, key, new, nothing, who};
use factkeep_contract::{
    Act, Artifact, At, Body, Bytes, Canvas, CanvasAt, CanvasElement, CanvasKind, CanvasOp, CanvasProposal,
    CanvasProposalAct, CanvasProposalStatus, Dependency, Expected, Fact, FactId, File, Key, Kind, Page,
    Status, Store, Task, Version, Write,
};
use factkeep_team::shapes::{
    BoardAsk, DecideCanvasProposal, GiveCanvas, GivenCanvas, Judge, Made, NewTask, ProposeCanvas, Push,
    ReadDocument, Role, UndoCanvasProposal, Who,
};
use factkeep_team::{Error, Team};
use serde_json::{Value, json};

const CANVAS: &str = "canvases/launch";

fn sticky(id: &str, text: &str) -> CanvasElement {
    CanvasElement {
        id: id.into(),
        frame: None,
        at: CanvasAt { x: 0.0, y: 0.0, width: 220.0, height: 120.0 },
        kind: CanvasKind::Sticky { text: text.into() },
    }
}

fn artifact(x: f64) -> Value {
    let mut one = sticky("s1", "Who is it for?");
    one.at.x = x;
    json!({"_artifact": {"title": "Sketch", "body": {"canvas": {"format": 1, "elements": [one]}}}})
}

fn push_canvas<S: Store>(world: &World<S>, saw: Option<u64>, x: f64) {
    let made = Made { key: key(CANVAS), saw: saw.map(Version), artifact: artifact(x) };
    world.push(&ana(), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
}

fn add(id: &str, text: &str) -> CanvasOp {
    CanvasOp::Add { element: sticky(id, text) }
}

fn propose<S: Store>(
    world: &World<S>,
    by: &Who,
    saw: u64,
    operations: Vec<CanvasOp>,
) -> Result<factkeep_team::shapes::CanvasProposalDone, Error> {
    block_on(
        world.team.propose_canvas(by, &ProposeCanvas { key: key(CANVAS), saw: Version(saw), operations }),
    )
}

fn decide<S: Store>(
    world: &World<S>,
    by: &Who,
    proposal: &Dependency,
    act: CanvasProposalAct,
) -> Result<factkeep_team::shapes::CanvasProposalDone, Error> {
    block_on(world.team.decide_canvas_proposal(
        by,
        &DecideCanvasProposal { proposal: proposal.key.clone(), saw: proposal.version, act },
    ))
}

fn undo<S: Store>(
    world: &World<S>,
    by: &Who,
    proposal: &Dependency,
    canvas_saw: u64,
) -> Result<factkeep_team::shapes::CanvasProposalDone, Error> {
    block_on(world.team.undo_canvas_proposal(
        by,
        &UndoCanvasProposal {
            proposal: proposal.key.clone(),
            saw: proposal.version,
            canvas_saw: Version(canvas_saw),
        },
    ))
}

fn history<S: Store>(world: &World<S>, at: &Key) -> Vec<factkeep_contract::Record> {
    block_on(world.store.history(std::slice::from_ref(at), At::Latest)).unwrap().remove(0)
}

fn proposal_of<S: Store>(world: &World<S>, at: &Key) -> CanvasProposal {
    let record = history(world, at).pop().unwrap();
    CanvasProposal::read(&record.fact).unwrap()
}

fn canvas_of<S: Store>(world: &World<S>, at: &Key) -> Canvas {
    let record = history(world, at).pop().unwrap();
    let Artifact { body: Body::Canvas(canvas), .. } = Artifact::read(&record.fact).unwrap().unwrap() else {
        panic!("not a canvas");
    };
    canvas
}

/// Only the canvas tool makes a proposal. A canvas pushed or written by an agent, and a proposal record written
/// by hand, are both refused.
/// Scenario: canvas-proposals: An agent writes the canvas directly
/// Scenario: canvas-proposals: An agent proposes changes
#[test]
fn only_the_canvas_tool_makes_a_proposal() {
    let world = common::in_memory();
    push_canvas(&world, None, 0.0);

    // A push of a canvas by an agent is refused, and the canvas stays.
    let made = Made { key: key(CANVAS), saw: Some(Version(1)), artifact: artifact(50.0) };
    let refused = world.push(&agent("writer"), &Push { artifacts: vec![made], ..nothing(None) }).unwrap_err();
    assert!(refused.to_string().contains("propose"), "{refused}");
    assert_eq!(canvas_of(&world, &key(CANVAS)).elements[0].at.x, 0.0);
    assert_eq!(history(&world, &key(CANVAS)).len(), 1);

    // A direct write of a canvas is refused too.
    let write = Write::new(key(CANVAS), Fact::new(artifact(50.0), Kind::Derived, Status::Proposed));
    let expected = vec![Expected { key: key(CANVAS), version: Some(Version(1)) }];
    let refused = block_on(world.team.write(&agent("writer"), vec![write], expected)).unwrap_err();
    assert!(refused.to_string().contains("propose"), "{refused}");
    assert_eq!(canvas_of(&world, &key(CANVAS)).elements[0].at.x, 0.0);

    // A direct write of a proposal record is refused: proposals belong to the canvas tool.
    let one = CanvasProposal {
        canvas: key(CANVAS),
        base: Version(1),
        operations: vec![add("s3", "Direct")],
        author: key("agents/writer"),
        status: CanvasProposalStatus::Pending,
        decision: None,
    };
    let at = CanvasProposal::key(&FactId::parse("F1042-K9F2A7QX3M").unwrap(), &key("agents/writer"), 1);
    let record = Write::new(at.clone(), one.fact(Dependency::new(key(CANVAS), Version(1))));
    let refused = block_on(world.team.write(&agent("writer"), vec![record], vec![])).unwrap_err();
    assert!(
        refused.to_string().contains("canvas proposal") || refused.to_string().contains("task"),
        "{refused}"
    );
    let stored =
        block_on(world.store.scan(Some(&key(CanvasProposal::SCOPE)), Page::first(10), At::Latest)).unwrap();
    assert!(stored.is_empty(), "no proposal was written by hand: {stored:?}");

    // The canvas tool is the one way, and it writes no canvas version.
    let proposed = propose(&world, &agent("writer"), 1, vec![add("s3", "Through the tool")]).unwrap();
    assert_eq!(proposal_of(&world, &proposed.proposal.key).author, key("agents/writer"));
    assert_eq!(history(&world, &key(CANVAS)).len(), 1, "a proposal makes no canvas version");
    assert_eq!(canvas_of(&world, &key(CANVAS)).elements.len(), 1);
}

/// An agent cannot approve a page, accept or reject a proposal, or undo one.
/// Scenario: canvas-agent: An agent tries to decide
/// Scenario: canvas-proposals: An agent tries to accept
#[test]
fn an_agent_does_not_decide_a_page_or_a_proposal() {
    let world = common::in_memory();
    push_canvas(&world, None, 0.0);
    // A page waits for a person, and an agent cannot give the yes.
    let page = json!({"_artifact": {"title": "Report", "body": {"markdown": "All good"}}});
    world.put("sales/report", Fact::new(page, Kind::Derived, Status::Proposed));
    let judge = Judge {
        key: key("sales/report"),
        saw: Version(1),
        act: Act::Approve,
        text: String::new(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    let refused = block_on(world.team.review(&agent("writer"), &judge)).unwrap_err();
    assert!(matches!(refused, Error::Forbidden { .. }), "{refused:?}");
    assert!(refused.to_string().contains("person"), "{refused}");
    assert_eq!(world.get("sales/report").unwrap().fact.status, Status::Proposed, "no person approved it");

    let made = propose(&world, &agent("writer"), 1, vec![add("s3", "A new idea")]).unwrap();
    for act in [CanvasProposalAct::Accept, CanvasProposalAct::Reject] {
        let refused = decide(&world, &agent("writer"), &made.proposal, act).unwrap_err();
        assert!(matches!(refused, Error::OnlyPeople { .. }), "{act:?}: {refused:?}");
        assert!(refused.to_string().contains("only a person"), "{refused}");
        assert!(refused.to_string().contains("canvas proposal"), "{refused}");
    }
    assert_eq!(proposal_of(&world, &made.proposal.key).status, CanvasProposalStatus::Pending);
    assert_eq!(history(&world, &key(CANVAS)).len(), 1);

    // The person accepts, and then an agent cannot undo it either.
    let accepted = decide(&world, &ana(), &made.proposal, CanvasProposalAct::Accept).unwrap();
    let refused = undo(&world, &agent("writer"), &accepted.proposal, 2).unwrap_err();
    assert!(matches!(refused, Error::OnlyPeople { .. }), "{refused:?}");
    assert_eq!(history(&world, &key(CANVAS)).len(), 2, "the accepted version stays");
}

/// A mandate for what agents write below `canvases` does not accept a proposal or write a canvas version.
/// Scenario: canvas-proposals: A mandate covers the agent
#[test]
fn a_mandate_does_not_accept_a_canvas_proposal() {
    let world = common::in_memory();
    push_canvas(&world, None, 0.0);
    let terms = common::mandate(
        &json!({"covers": {"scope": "canvases", "from": ["agents"]}, "until": "2026-06-30", "sample": 0}),
    );
    let at = "mandates/canvases";
    let expected = vec![Expected { key: key(at), version: None }];
    let fact = Fact::new(terms, Kind::Asserted, Status::Proposed);
    let version = block_on(world.team.write(&agent("writer"), vec![Write::new(key(at), fact)], expected))
        .unwrap()
        .versions[0];
    world.judge(at, version.0, Act::Approve);

    let made = propose(&world, &agent("writer"), 1, vec![add("s3", "A new idea")]).unwrap();
    assert_eq!(
        proposal_of(&world, &made.proposal.key).status,
        CanvasProposalStatus::Pending,
        "a mandate does not accept a canvas proposal"
    );
    assert_eq!(history(&world, &key(CANVAS)).len(), 1, "no canvas version is written");
    assert_eq!(canvas_of(&world, &key(CANVAS)).elements.len(), 1);
    let accepted = decide(&world, &ana(), &made.proposal, CanvasProposalAct::Accept).unwrap();
    assert_eq!(accepted.canvas.unwrap().version, Version(2), "only a person's yes moves the canvas");
}

fn card(id: &str, at: &str, version: Option<u64>) -> CanvasElement {
    CanvasElement {
        id: id.into(),
        frame: None,
        at: CanvasAt { x: 0.0, y: 0.0, width: 220.0, height: 120.0 },
        kind: CanvasKind::Card { key: key(at), version: version.map(Version) },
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
    let artifact = json!({"_artifact": {"title": "Sketch", "body": {"canvas": canvas}}});
    let made = Made { key: key(CANVAS), saw: saw.map(Version), artifact };
    world.push(&ana(), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
}

fn new_task() -> NewTask {
    let mut task = new("plan");
    task.title = "Plan the launch".into();
    task.goal = "Write the plan from the sketch.".into();
    task
}

fn give<S: Store>(
    world: &World<S>,
    by: &Who,
    elements: Vec<String>,
    task: NewTask,
) -> Result<GivenCanvas, Error> {
    let canvas = Dependency::new(key(CANVAS), Version(1));
    block_on(world.team.give_canvas(by, &GiveCanvas { canvas, elements, task }))
}

fn snapshot_json<S: Store>(world: &World<S>, at: &Dependency) -> Value {
    let record = world.get(at.key.as_str()).unwrap();
    let artifact = Artifact::read(&record.fact).unwrap().unwrap();
    let Body::File(File { bytes: Bytes::Base64(text), .. }) = artifact.body else {
        panic!("the snapshot is no inline file");
    };
    serde_json::from_slice(&BASE64_STANDARD.decode(text).unwrap()).unwrap()
}

/// The same world, where only Ana may read the secret page.
fn with_secret<S: Store>(world: World<S>, secret: FactId) -> World<S> {
    let may = move |who: &Who, page: &FactId| *page != secret || who.name.as_str() == "people/ana";
    let team = Team::new(Arc::clone(&world.store), world.clock.clone()).with_walls(may);
    World { team, ..world }
}

/// Scenario: canvas-agent: Give work from a selection
#[test]
fn a_person_gives_work_from_a_selection_with_pinned_inputs() {
    let world = common::in_memory();
    world.put("sales/may", Fact::new(441, Kind::Observed, Status::Supported));
    let mut inside = sticky("s1", "Who is it for?");
    inside.frame = Some("f1".into());
    let mut on_card = card("c1", "sales/may", None);
    on_card.frame = Some("f1".into());
    push_elements(&world, None, vec![frame("f1", "Launch"), inside, on_card, sticky("s2", "Elsewhere")]);

    let given = give(&world, &who("people/bo", Role::Work, "page"), vec!["f1".into()], new_task()).unwrap();
    assert_eq!(given.snapshot.key.as_str(), "canvases/launch/snapshots/plan");
    let snapshot = snapshot_json(&world, &given.snapshot);
    let selected: Vec<&str> =
        snapshot["selected"].as_array().unwrap().iter().map(|one| one.as_str().unwrap()).collect();
    assert_eq!(selected, ["f1", "s1", "c1"], "the frame, its children, and not the sticky outside it");
    assert_eq!(snapshot["linked"], json!([{"key": "sales/may", "version": 1}]));
    assert!(snapshot["note"].as_str().unwrap().contains("not a wall"), "{snapshot}");
    assert_eq!(given.facts, [Dependency::new(key("sales/may"), Version(1))]);

    let claimed = world.claim_named(&agent("writer"), &given.task.key).unwrap();
    let input = |name: &str| {
        claimed
            .task
            .inputs
            .iter()
            .find(|one| one.key.as_str() == name)
            .and_then(|one| one.version)
            .map(|one| one.0)
    };
    assert_eq!(input(CANVAS), Some(1));
    assert_eq!(input("canvases/launch/snapshots/plan"), Some(given.snapshot.version.0));
    assert_eq!(input("sales/may"), Some(1));
    assert_eq!(claimed.task.inputs.len(), 3, "the canvas, the snapshot and the one linked fact");
}

/// Scenario: canvas-agent: Give work without a selection
/// Scenario: canvas-agent: A closed fact is in the selection
/// Scenario: canvas-agent: The canvas moves after the handoff
/// Scenario: canvas-agent: A reader hands over work
/// Scenario: canvas-agent: A snapshot is shared
#[test]
fn a_whole_canvas_hands_over_what_the_requester_may_read() {
    let world = common::in_memory();
    world.put("shop/may", Fact::new(441, Kind::Observed, Status::Supported));
    let hidden = json!({"_artifact": {"title": "Secret offer", "body": {"markdown": "Hidden"}}});
    world.put("secret/offer", Fact::new(hidden, Kind::Derived, Status::Supported));
    let secret = world.get("secret/offer").unwrap().id.unwrap();
    push_elements(
        &world,
        None,
        vec![sticky("s1", "Who is it for?"), card("c1", "shop/may", None), card("c2", "secret/offer", None)],
    );
    let world = with_secret(world, secret);

    let bo = who("people/bo", Role::Work, "page");
    let given = give(&world, &bo, Vec::new(), new_task()).unwrap();
    let snapshot = snapshot_json(&world, &given.snapshot);
    assert_eq!(
        snapshot["selected"],
        json!(["s1", "c1", "c2"]),
        "without a selection the whole canvas is handed over"
    );
    assert_eq!(snapshot["linked"], json!([{"key": "shop/may", "version": 1}]));
    let c2 = snapshot["elements"].as_array().unwrap().iter().find(|one| one["id"] == "c2").unwrap();
    assert_eq!(
        c2["kind"],
        json!({"card": {"readable": false}}),
        "the closed fact leaves its key and version out"
    );
    assert!(!snapshot.to_string().contains("secret/offer"), "{snapshot}");
    assert_eq!(given.facts, [Dependency::new(key("shop/may"), Version(1))]);

    // A member of the space may read the snapshot.
    let tom = who("people/tom", Role::Read, "page");
    let read = block_on(world.team.read_document(
        &tom,
        &ReadDocument {
            key: given.snapshot.key.clone(),
            version: Some(given.snapshot.version),
            file: None,
            part: None,
        },
    ))
    .unwrap();
    assert_eq!(read.version, given.snapshot.version);

    // A reader cannot give work, and nothing is stored.
    let before = block_on(world.team.board(&ana(), &BoardAsk::default())).unwrap().total;
    let refused = give(&world, &who("people/guest", Role::Read, "page"), Vec::new(), new_task()).unwrap_err();
    assert!(refused.to_string().contains("work"), "{refused}");
    assert_eq!(block_on(world.team.board(&ana(), &BoardAsk::default())).unwrap().total, before);

    // The canvas moves: the task keeps the version and the snapshot it was given.
    let claimed = world.claim_named(&agent("writer"), &given.task.key).unwrap();
    let inputs = claimed.task.inputs.clone();
    push_elements(&world, Some(1), vec![sticky("s1", "Moved on")]);
    let record = world.get(given.task.key.as_str()).unwrap();
    let task = Task::read(&record.fact).unwrap();
    assert_eq!(task.inputs, inputs, "a newer canvas changes no input");
    let canvas_input = task.inputs.iter().find(|one| one.key == key(CANVAS)).unwrap();
    assert_eq!(canvas_input.version, Some(Version(1)));
    let later = snapshot_json(&world, &given.snapshot);
    assert_eq!((&later["canvas"]["version"], &later["canvas"]["title"]), (&json!(1), &json!("Sketch")));
}
