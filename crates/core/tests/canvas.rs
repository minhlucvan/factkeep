//! What an agent reads of a canvas, and what it must not read.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use factkeep_contract::{
    Body, Canvas, CanvasAt, CanvasElement, CanvasKind, CanvasOp, CanvasPoint, CanvasProposal,
    CanvasProposalStatus, CanvasShape, Key, Place, Version,
};
use factkeep_core::{ProposalProblem, Spot, apply_proposal, canvas_outline, find};

fn at() -> CanvasAt {
    CanvasAt { x: 0.0, y: 0.0, width: 100.0, height: 40.0 }
}

fn element(id: &str, kind: CanvasKind) -> CanvasElement {
    CanvasElement { id: id.into(), frame: None, at: at(), kind }
}

fn sticky(id: &str, text: &str) -> CanvasElement {
    element(id, CanvasKind::Sticky { text: text.into() })
}

fn sketch() -> Canvas {
    let mut text = element("t1", CanvasKind::Text { text: "What we know".into() });
    text.frame = Some("f1".into());
    let mut note = sticky("s1", "Call if the alarm fires");
    note.frame = Some("f1".into());
    Canvas {
        format: Canvas::FORMAT,
        elements: vec![
            element("f1", CanvasKind::Frame { title: "Pilot".into() }),
            text,
            note,
            element("shape1", CanvasKind::Shape { shape: CanvasShape::Ellipse, text: "".into() }),
            element(
                "conn1",
                CanvasKind::Connector { from: "s1".into(), to: "t1".into(), text: "flows".into() },
            ),
            element(
                "ink1",
                CanvasKind::Ink {
                    points: vec![CanvasPoint { x: 0.0, y: 0.0 }, CanvasPoint { x: 1.0, y: 1.0 }],
                },
            ),
            element(
                "card1",
                CanvasKind::Card { key: Key::parse("pages/brief").unwrap(), version: Some(Version(2)) },
            ),
        ],
        properties: String::new(),
    }
}

#[test]
/// Scenario: canvas: An agent reads the canvas
fn reads_the_elements_and_their_references() {
    let outline = canvas_outline(&sketch(), |_| true, None, 50);
    assert_eq!((outline.total, outline.left, outline.next), (7, 0, None));
    let find = |id: &str| outline.elements.iter().find(|element| element.id == id).unwrap();
    assert_eq!(find("f1").kind, "frame");
    assert_eq!(find("f1").text, "Pilot");
    assert_eq!(find("t1").frame.as_deref(), Some("f1"));
    assert_eq!(find("s1").kind, "sticky");
    assert_eq!(find("s1").text, "Call if the alarm fires");
    assert_eq!(find("shape1").shape, Some(CanvasShape::Ellipse));
    assert_eq!(find("conn1").from.as_deref(), Some("s1"));
    assert_eq!(find("conn1").to.as_deref(), Some("t1"));
    assert_eq!(find("ink1").kind, "ink");
    let card = find("card1");
    assert_eq!(card.key, Some(Key::parse("pages/brief").unwrap()));
    assert_eq!(card.version, Some(Version(2)));
    assert!(card.readable);
}

#[test]
/// Scenario: canvas: A linked fact is closed to the reader
fn a_card_whose_fact_is_closed_is_not_readable() {
    let closed = Key::parse("pages/secret").unwrap();
    let mut canvas = sketch();
    canvas
        .elements
        .push(element("card2", CanvasKind::Card { key: closed.clone(), version: Some(Version(3)) }));
    let outline = canvas_outline(&canvas, |key| key != &closed, None, 50);
    let card = outline.elements.iter().find(|element| element.id == "card2").unwrap();
    assert!(!card.readable);
    assert_eq!(card.key, None);
    assert_eq!(card.version, None);
    assert_eq!(card.kind, "card");
    let open = outline.elements.iter().find(|element| element.id == "card1").unwrap();
    assert!(open.readable);
    assert_eq!(open.key, Some(Key::parse("pages/brief").unwrap()));
}

#[test]
/// Scenario: canvas: The outline is long
fn a_long_outline_is_cut_and_names_the_way_on() {
    let canvas = sketch();
    let mut after: Option<String> = None;
    let mut seen = 0;
    let mut pages = 0;
    loop {
        let page = canvas_outline(&canvas, |_| true, after.as_deref(), 2);
        seen += page.elements.len();
        pages += 1;
        assert!(page.elements.len() <= 2);
        if page.next.is_none() {
            assert_eq!(page.left, 0);
            break;
        }
        assert!(page.left > 0);
        after = page.next;
    }
    assert_eq!(seen, 7);
    assert_eq!(pages, 4);
}

#[test]
fn an_empty_canvas_has_an_empty_outline() {
    let outline = canvas_outline(
        &Canvas { format: Canvas::FORMAT, elements: Vec::new(), properties: String::new() },
        |_| false,
        None,
        20,
    );
    assert!(outline.elements.is_empty());
    assert_eq!((outline.total, outline.left, outline.next), (0, 0, None));
}

#[test]
fn a_canvas_element_is_found_by_its_stable_id() {
    let body = Body::Canvas(sketch());
    let sticky = find(&body, &[], &Place::Element("s1".into())).unwrap();
    assert_eq!(sticky.spot, Spot::Element);
    assert_eq!(sticky.text, "Call if the alarm fires");
    assert!(find(&body, &[], &Place::Element("f1".into())).is_some());
    // A frame is a place too, and a removed element is lost rather than found by its words.
    assert!(find(&body, &[], &Place::Element("gone".into())).is_none());
    assert!(find(&body, &[], &Place::Element(String::new())).is_none());
}

fn proposal(base: u64, operations: Vec<CanvasOp>) -> CanvasProposal {
    CanvasProposal {
        canvas: Key::parse("canvases/launch").unwrap(),
        base: Version(base),
        operations,
        author: Key::parse("agents/writer").unwrap(),
        status: CanvasProposalStatus::Pending,
        decision: None,
    }
}

/// Scenario: canvas-proposals: The proposal is accepted on its base
#[test]
fn a_proposal_applies_all_its_operations_on_its_base() {
    let before = sketch();
    let operations = vec![
        CanvasOp::Add { element: sticky("s3", "Third") },
        CanvasOp::SetText { id: "s1".into(), text: "Call the fire brigade".into() },
        CanvasOp::Move { id: "s1".into(), at: CanvasAt { x: 10.0, y: 20.0, width: 220.0, height: 120.0 } },
        CanvasOp::Remove { id: "conn1".into() },
        CanvasOp::Add {
            element: element(
                "c9",
                CanvasKind::Connector { from: "s3".into(), to: "shape1".into(), text: String::new() },
            ),
        },
    ];
    let after = apply_proposal(&before, Version(3), &proposal(3, operations)).unwrap();
    assert_eq!(before.elements.len(), 7, "the old canvas is unchanged");
    let s1 = after.elements.iter().find(|one| one.id == "s1").unwrap();
    assert_eq!(s1.words(), "Call the fire brigade");
    assert_eq!((s1.at.x, s1.at.y), (10.0, 20.0));
    assert!(after.elements.iter().any(|one| one.id == "s3"));
    assert!(!after.elements.iter().any(|one| one.id == "conn1"));
    let c9 = after.elements.iter().find(|one| one.id == "c9").unwrap();
    assert_eq!(
        c9.kind,
        CanvasKind::Connector { from: "s3".into(), to: "shape1".into(), text: String::new() }
    );
    assert_eq!(after.problem(), None);
}

/// Scenario: canvas-proposals: The canvas moved
#[test]
fn a_proposal_on_an_old_version_names_both_versions() {
    let error =
        apply_proposal(&sketch(), Version(3), &proposal(1, vec![CanvasOp::Remove { id: "s1".into() }]))
            .unwrap_err();
    assert_eq!(error, ProposalProblem::Moved { base: Version(1), now: Version(3) });
    let words = error.to_string();
    assert!(words.contains('1') && words.contains('3'), "{words}");
}

/// Scenario: canvas-proposals: One operation does not fit
#[test]
fn a_bad_operation_names_its_number_and_writes_nothing() {
    let operations = vec![
        CanvasOp::SetText { id: "s1".into(), text: "Fine".into() },
        CanvasOp::Remove { id: "gone".into() },
    ];
    let error = apply_proposal(&sketch(), Version(3), &proposal(3, operations)).unwrap_err();
    match &error {
        ProposalProblem::Operation { number, of, operation, reason } => {
            assert_eq!((*number, *of, *operation), (2, 2, "remove"));
            assert!(reason.contains("gone"), "{reason}");
        }
        other => panic!("{other:?}"),
    }
    assert!(error.to_string().contains("2"), "{error}");
    // The same canvas still reads as it did: the helper never returned a half-applied value.
    assert_eq!(sketch().elements.len(), 7);
}

#[test]
fn a_proposal_that_would_break_the_canvas_is_refused() {
    let operations = vec![CanvasOp::Add {
        element: element(
            "c9",
            CanvasKind::Connector { from: "s1".into(), to: "gone".into(), text: String::new() },
        ),
    }];
    let error = apply_proposal(&sketch(), Version(3), &proposal(3, operations)).unwrap_err();
    assert!(matches!(error, ProposalProblem::Canvas { .. }), "{error:?}");
    assert!(error.to_string().contains("c9") || error.to_string().contains("gone"), "{error}");
}

/// Scenario: canvas-threads: The element is removed
#[test]
fn a_removed_element_is_lost_and_a_copy_does_not_take_its_place() {
    let mut after = sketch();
    after.elements.retain(|one| one.id != "s1");
    assert!(find(&Body::Canvas(after), &[], &Place::Element("s1".into())).is_none());

    // The same words in another element do not make the removed place come back.
    let mut copied = sketch();
    copied.elements.retain(|one| one.id != "s1");
    copied.elements.push(sticky("s9", "Call if the alarm fires"));
    assert!(find(&Body::Canvas(copied), &[], &Place::Element("s1".into())).is_none());
    assert!(find(&Body::Canvas(sketch()), &[], &Place::Element("s9".into())).is_none());

    // The old version still has it, with its words.
    let old = find(&Body::Canvas(sketch()), &[], &Place::Element("s1".into())).unwrap();
    assert_eq!(old.text, "Call if the alarm fires");
}
