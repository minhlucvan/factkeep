//! Canvas proposals: an agent proposes, a person accepts or rejects, and an accepted change can be undone.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, block_on, key, nothing, who};
use factkeep_contract::{
    Artifact, At, Body, Canvas, CanvasAt, CanvasElement, CanvasKind, CanvasOp, CanvasProposal,
    CanvasProposalAct, CanvasProposalStatus, Dependency, FactId, Key, Store, Version,
};
use factkeep_team::Error;
use factkeep_team::shapes::{
    CanvasProposalDone, DecideCanvasProposal, Made, ProposeCanvas, Push, Role, UndoCanvasProposal, Who,
};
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
) -> Result<CanvasProposalDone, Error> {
    block_on(
        world.team.propose_canvas(by, &ProposeCanvas { key: key(CANVAS), saw: Version(saw), operations }),
    )
}

fn decide<S: Store>(
    world: &World<S>,
    by: &Who,
    proposal: &Dependency,
    act: CanvasProposalAct,
) -> Result<CanvasProposalDone, Error> {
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
) -> Result<CanvasProposalDone, Error> {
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

/// Scenario: canvas-proposals: An agent proposes changes
/// Scenario: canvas-proposals: A person accepts
/// Scenario: canvas-proposals: The proposal is accepted on its base
/// Scenario: canvas-proposals: One accept is one version
#[test]
fn an_agent_proposes_and_a_person_accepts_one_version() {
    let world = common::in_memory();
    push_canvas(&world, None, 0.0);
    let made = propose(&world, &agent("writer"), 1, vec![add("s3", "A new idea")]).unwrap();
    assert!(made.proposal.key.as_str().ends_with("/agents/writer/1"), "{}", made.proposal.key);
    assert!(CanvasProposal::of(&made.proposal.key).is_some());
    assert!(made.canvas.is_none(), "a proposal writes no canvas version");
    assert_eq!(history(&world, &key(CANVAS)).len(), 1);
    assert_eq!(canvas_of(&world, &key(CANVAS)).elements.len(), 1);
    let pending = proposal_of(&world, &made.proposal.key);
    assert_eq!(pending.status, CanvasProposalStatus::Pending);

    let done = decide(&world, &ana(), &made.proposal, CanvasProposalAct::Accept).unwrap();
    let next = done.canvas.unwrap();
    assert_eq!(next.version, Version(2));
    assert_eq!(history(&world, &key(CANVAS)).len(), 2, "one accept is one version");
    let canvas = canvas_of(&world, &key(CANVAS));
    assert_eq!(canvas.elements.len(), 2);
    assert!(canvas.elements.iter().any(|one| one.id == "s3"));
    let accepted = proposal_of(&world, &made.proposal.key);
    assert_eq!(accepted.status, CanvasProposalStatus::Accepted);
    let decision = accepted.decision.unwrap();
    assert_eq!((decision.act, decision.by.as_str()), (CanvasProposalAct::Accept, "people/ana"));
}

/// Scenario: canvas-proposals: The canvas moved
#[test]
fn a_proposal_on_an_old_version_is_refused_and_names_both() {
    let world = common::in_memory();
    push_canvas(&world, None, 0.0);
    let made = propose(&world, &agent("writer"), 1, vec![add("s3", "A new idea")]).unwrap();
    push_canvas(&world, Some(1), 80.0);
    let error = decide(&world, &ana(), &made.proposal, CanvasProposalAct::Accept).unwrap_err();
    match error {
        Error::Conflict(moved) => {
            assert_eq!(
                (moved[0].key.as_str(), moved[0].saw, moved[0].now),
                (CANVAS, Some(Version(1)), Some(Version(2)))
            );
        }
        other => panic!("expected a conflict, got {other:?}"),
    }
    assert_eq!(history(&world, &key(CANVAS)).len(), 2, "nothing more is written");
    assert_eq!(canvas_of(&world, &key(CANVAS)).elements.len(), 1);
    assert_eq!(proposal_of(&world, &made.proposal.key).status, CanvasProposalStatus::Pending);
    // A new proposal on the current version is fine.
    let again = propose(&world, &agent("writer"), 2, vec![add("s4", "Later")]).unwrap();
    assert!(again.proposal.key.as_str().ends_with("/agents/writer/2"), "{}", again.proposal.key);
}

/// Scenario: canvas-proposals: An agent proposes changes
#[test]
fn an_agent_cannot_propose_on_a_moved_base() {
    let world = common::in_memory();
    push_canvas(&world, None, 0.0);
    push_canvas(&world, Some(1), 80.0);
    let error = propose(&world, &agent("writer"), 1, vec![add("s3", "Old base")]).unwrap_err();
    assert!(matches!(error, Error::Conflict(ref moved) if moved[0].now == Some(Version(2))), "{error:?}");
    let found = block_on(world.store.scan(
        Some(&key("sys/canvas-proposals")),
        factkeep_contract::Page::first(10),
        At::Latest,
    ))
    .unwrap();
    assert!(found.is_empty(), "nothing was stored: {found:?}");
}

/// Scenario: canvas-proposals: A person rejects
#[test]
fn a_person_rejects_without_adding_a_version() {
    let world = common::in_memory();
    push_canvas(&world, None, 0.0);
    let made = propose(&world, &agent("writer"), 1, vec![add("s3", "A new idea")]).unwrap();
    let done = decide(&world, &ana(), &made.proposal, CanvasProposalAct::Reject).unwrap();
    assert!(done.canvas.is_none());
    assert_eq!(history(&world, &key(CANVAS)).len(), 1);
    let rejected = proposal_of(&world, &made.proposal.key);
    assert_eq!(rejected.status, CanvasProposalStatus::Rejected);
    assert_eq!(rejected.decision.unwrap().act, CanvasProposalAct::Reject);
}

/// Scenario: canvas-proposals: Undo an accepted change
#[test]
fn undo_restores_the_earlier_canvas_and_keeps_the_accepted_version() {
    let world = common::in_memory();
    push_canvas(&world, None, 0.0);
    let made = propose(&world, &agent("writer"), 1, vec![add("s3", "A new idea")]).unwrap();
    let accepted = decide(&world, &ana(), &made.proposal, CanvasProposalAct::Accept).unwrap();
    let accepted_version = accepted.canvas.clone().unwrap().version;
    let undone = undo(&world, &ana(), &accepted.proposal, accepted_version.0).unwrap();
    let version = undone.canvas.unwrap().version;
    assert_eq!(version, Version(3));
    assert_eq!(history(&world, &key(CANVAS)).len(), 3, "the accepted version stays in the history");
    let canvas = canvas_of(&world, &key(CANVAS));
    assert_eq!(canvas.elements.len(), 1);
    assert!(!canvas.elements.iter().any(|one| one.id == "s3"));
    assert_eq!(proposal_of(&world, &made.proposal.key).status, CanvasProposalStatus::Accepted);
    // A second undo would overwrite the newer version: it is refused with both versions.
    let error = undo(&world, &ana(), &accepted.proposal, accepted_version.0).unwrap_err();
    assert!(
        matches!(error, Error::Conflict(ref moved) if moved[0].saw == Some(Version(2)) && moved[0].now == Some(Version(3))),
        "{error:?}"
    );
}

/// Scenario: canvas-proposals: An agent tries to accept
/// Scenario: canvas-proposals: A reader tries to accept
/// Scenario: canvas-proposals: A reader tries to undo
#[test]
fn only_a_person_who_may_work_decides_or_undoes() {
    let world = common::in_memory();
    push_canvas(&world, None, 0.0);
    let made = propose(&world, &agent("writer"), 1, vec![add("s3", "A new idea")]).unwrap();
    let reader = who("people/guest", Role::Read, "page");
    for (by, error) in [(agent("writer"), "only a person"), (reader.clone(), "your key may")] {
        let refused = decide(&world, &by, &made.proposal, CanvasProposalAct::Accept).unwrap_err();
        assert!(refused.to_string().contains(error), "{refused}");
    }
    assert_eq!(history(&world, &key(CANVAS)).len(), 1);
    assert_eq!(proposal_of(&world, &made.proposal.key).status, CanvasProposalStatus::Pending);
    let accepted = decide(&world, &ana(), &made.proposal, CanvasProposalAct::Accept).unwrap();
    let refused = undo(&world, &reader, &accepted.proposal, 2).unwrap_err();
    assert!(refused.to_string().contains("your key may"), "{refused}");
    assert_eq!(history(&world, &key(CANVAS)).len(), 2);
}

/// Scenario: canvas-proposals: An agent writes the canvas directly
#[test]
fn an_agent_cannot_push_a_canvas_or_write_a_proposal() {
    let world = common::in_memory();
    push_canvas(&world, None, 0.0);
    let made = Made { key: key(CANVAS), saw: Some(Version(1)), artifact: artifact(50.0) };
    let refused = world.push(&agent("writer"), &Push { artifacts: vec![made], ..nothing(None) }).unwrap_err();
    assert!(refused.to_string().contains("canvas") && refused.to_string().contains("propose"), "{refused}");
    assert_eq!(canvas_of(&world, &key(CANVAS)).elements[0].at.x, 0.0);

    let proposal = CanvasProposal {
        canvas: key(CANVAS),
        base: Version(1),
        operations: vec![add("s3", "Direct")],
        author: key("agents/writer"),
        status: CanvasProposalStatus::Pending,
        decision: None,
    };
    let at = CanvasProposal::key(&FactId::parse("F1042-K9F2A7QX3M").unwrap(), &key("agents/writer"), 1);
    let write =
        factkeep_contract::Write::new(at.clone(), proposal.fact(Dependency::new(key(CANVAS), Version(1))));
    let refused = block_on(world.team.write(&agent("writer"), vec![write], vec![])).unwrap_err();
    assert!(
        refused.to_string().contains("canvas proposal") || refused.to_string().contains("task"),
        "{refused}"
    );
}
