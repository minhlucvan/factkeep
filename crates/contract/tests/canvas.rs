//! What a canvas says of itself, and what it refuses.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use factkeep_contract::{
    Artifact, Body, Canvas, CanvasAt, CanvasElement, CanvasKind, CanvasOp, CanvasPoint, CanvasProposal,
    CanvasProposalStatus, CanvasShape, Dependency, Fact, FactId, Key, Kind, Status, Timestamp, Version,
};

fn at() -> CanvasAt {
    CanvasAt { x: 0.0, y: 0.0, width: 100.0, height: 40.0 }
}

fn element(id: &str, kind: CanvasKind) -> CanvasElement {
    CanvasElement { id: id.into(), frame: None, at: at(), kind }
}

fn sticky(id: &str, text: &str) -> CanvasElement {
    element(id, CanvasKind::Sticky { text: text.into() })
}

fn canvas(elements: Vec<CanvasElement>) -> Canvas {
    Canvas { format: Canvas::FORMAT, elements, properties: String::new() }
}

fn fact(canvas: Canvas) -> Fact {
    Fact::new(
        Artifact {
            title: "A canvas".into(),
            body: Body::Canvas(canvas),
            cites: Vec::new(),
            from_file: None,
            trashed: false,
            asks: None,
        }
        .to_value(),
        Kind::Derived,
        Status::Proposed,
    )
}

fn refusal(canvas: Canvas) -> String {
    Artifact::read(&fact(canvas)).unwrap().unwrap_err().to_string()
}

fn a_sketch() -> Vec<CanvasElement> {
    let mut text = element("t1", CanvasKind::Text { text: "What we know".into() });
    text.frame = Some("f1".into());
    let mut note = sticky("s1", "Call if the alarm fires");
    note.frame = Some("f1".into());
    vec![
        element("f1", CanvasKind::Frame { title: "Pilot".into() }),
        text,
        note,
        element("shape1", CanvasKind::Shape { shape: CanvasShape::Rectangle, text: String::new() }),
        element("conn1", CanvasKind::Connector { from: "s1".into(), to: "t1".into(), text: "flows".into() }),
        element(
            "ink1",
            CanvasKind::Ink { points: vec![CanvasPoint { x: 1.0, y: 2.0 }, CanvasPoint { x: 3.0, y: 4.0 }] },
        ),
        element(
            "card1",
            CanvasKind::Card { key: Key::parse("pages/brief").unwrap(), version: Some(Version(2)) },
        ),
    ]
}

#[test]
fn a_canvas_reads_back() {
    let sketch = canvas(a_sketch());
    let artifact = Artifact {
        title: "A canvas".into(),
        body: Body::Canvas(sketch.clone()),
        cites: Vec::new(),
        from_file: None,
        trashed: false,
        asks: None,
    };
    let stored = fact(sketch);
    assert_eq!(Artifact::read(&stored).unwrap().unwrap(), artifact);
}

fn proposal() -> CanvasProposal {
    CanvasProposal {
        canvas: Key::parse("canvases/launch").unwrap(),
        base: Version(2),
        operations: vec![
            CanvasOp::Add { element: sticky("s3", "Third") },
            CanvasOp::SetText { id: "s1".into(), text: "Call the fire brigade".into() },
            CanvasOp::Move {
                id: "s1".into(),
                at: CanvasAt { x: 10.0, y: 20.0, width: 220.0, height: 120.0 },
            },
        ],
        author: Key::parse("agents/writer").unwrap(),
        status: CanvasProposalStatus::Pending,
        decision: None,
    }
}

/// Scenario: canvas-proposals: An agent proposes changes
#[test]
fn a_proposal_is_a_record_outside_the_canvas() {
    let one = proposal();
    let at = Dependency::new(one.canvas.clone(), one.base);
    let fact = one.fact(at.clone());
    assert_eq!(CanvasProposal::read(&fact), Some(one.clone()));
    assert_eq!(fact.rests_on, vec![at]);
    let id = FactId::parse("F1042-K9F2A7QX3M").unwrap();
    let at = CanvasProposal::key(&id, &one.author, 1);
    assert_eq!(CanvasProposal::of(&at), Some((id, one.author.clone(), 1)));
    assert!(at.as_str().starts_with("sys/canvas-proposals/"), "{at}");
}

/// Scenario: canvas-proposals: An agent proposes changes
#[test]
fn a_proposal_names_the_version_it_saw() {
    let mut one = proposal();
    assert_eq!(one.problem(), None);
    one.base = Version(0);
    assert!(one.problem().unwrap().contains("version"), "{:?}", one.problem());
    let mut empty = proposal();
    empty.operations.clear();
    assert!(empty.problem().unwrap().contains("operation"), "{:?}", empty.problem());
    let mut decided = proposal();
    decided.status = CanvasProposalStatus::Accepted;
    assert!(decided.problem().unwrap().contains("decision"), "{:?}", decided.problem());
    decided.decision = Some(factkeep_contract::CanvasProposalDecision {
        act: factkeep_contract::CanvasProposalAct::Accept,
        by: Key::parse("people/ana").unwrap(),
        at: Timestamp::from_millis(0).unwrap(),
    });
    assert_eq!(decided.problem(), None);
}

#[test]
fn an_empty_canvas_still_names_its_elements() {
    let stored = fact(canvas(Vec::new()));
    assert_eq!(stored.value["_artifact"]["body"]["canvas"]["elements"], serde_json::json!([]));
}

#[test]
/// Scenario: canvas: Two elements have one ID
fn two_elements_cannot_share_an_id() {
    let error = refusal(canvas(vec![sticky("s1", "One"), sticky("s1", "Two")]));
    assert!(error.contains("s1"), "{error}");
}

#[test]
/// Scenario: canvas: The canvas is malformed
fn an_empty_id_is_refused() {
    let error = refusal(canvas(vec![sticky("", "No name")]));
    assert!(error.contains("id"), "{error}");
}

#[test]
/// Scenario: canvas: The canvas is malformed
fn an_unknown_field_is_refused() {
    let mut value = fact(canvas(a_sketch())).value;
    value["_artifact"]["body"]["canvas"]["elements"][1]["extra"] = serde_json::json!(true);
    let stored = Fact::new(value, Kind::Derived, Status::Proposed);
    let error = Artifact::read(&stored).unwrap().unwrap_err().to_string();
    assert!(error.contains("extra"), "{error}");
}

#[test]
/// Scenario: canvas: The canvas is malformed
fn an_unknown_format_is_refused() {
    let error =
        refusal(Canvas { format: Canvas::FORMAT + 1, elements: a_sketch(), properties: String::new() });
    assert!(error.contains("format"), "{error}");
}

#[test]
/// Scenario: canvas: The canvas is malformed
fn a_connector_names_an_element_of_the_canvas() {
    let error = refusal(canvas(vec![
        sticky("s1", "One"),
        element("c1", CanvasKind::Connector { from: "s1".into(), to: "nope".into(), text: String::new() }),
    ]));
    assert!(error.contains("nope"), "{error}");
}

#[test]
/// Scenario: canvas: The canvas is malformed
fn a_frame_must_be_a_frame() {
    let mut note = sticky("s1", "One");
    note.frame = Some("s1".into());
    let error = refusal(canvas(vec![note]));
    assert!(error.contains("frame"), "{error}");
}
