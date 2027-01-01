//! Applying a person's accepted canvas proposal as pure changes: all operations, or none.

use std::fmt;

use factkeep_contract::{Canvas, CanvasElement, CanvasKind, CanvasOp, CanvasProposal, Version};

/// Why a canvas proposal was not applied. Nothing was written when this is returned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProposalProblem {
    /// The canvas moved since the agent read it. It is never rebased.
    Moved {
        /// The version that the agent saw.
        base: Version,
        /// The version that the canvas has now.
        now: Version,
    },
    /// One operation cannot be applied. The operation and its reason are named.
    Operation {
        /// Which operation, from 1.
        number: usize,
        /// How many there are.
        of: usize,
        /// What it does, in one word.
        operation: &'static str,
        /// What is wrong, and what to do next.
        reason: String,
    },
    /// The operations together would make a canvas that the contract refuses.
    Canvas {
        /// What is wrong with the resulting canvas.
        reason: String,
    },
}

impl fmt::Display for ProposalProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Moved { base, now } => write!(
                f,
                "the canvas is at version {}, and this proposal was made on version {}: read the canvas again \
                 and propose against the current version",
                now.0, base.0
            ),
            Self::Operation { number, of, operation, reason } => {
                write!(f, "operation {number} of {of} ({operation}) cannot be applied: {reason}")
            }
            Self::Canvas { reason } => write!(f, "the operations would make an invalid canvas: {reason}"),
        }
    }
}

impl std::error::Error for ProposalProblem {}

/// Applies every operation of a proposal to a canvas at `now`. The old canvas is never changed.
///
/// A proposal applies only to the version it saw. If the canvas moved, the answer names both versions and nothing
/// is applied. Operations are applied in order; if one cannot be applied, no new version is written.
pub fn apply_proposal(
    canvas: &Canvas,
    now: Version,
    proposal: &CanvasProposal,
) -> Result<Canvas, ProposalProblem> {
    if proposal.base != now {
        return Err(ProposalProblem::Moved { base: proposal.base, now });
    }
    let of = proposal.operations.len();
    let mut next = canvas.clone();
    for (index, operation) in proposal.operations.iter().enumerate() {
        let number = index + 1;
        apply_one(&mut next, operation).map_err(|reason| ProposalProblem::Operation {
            number,
            of,
            operation: name_of(operation),
            reason,
        })?;
    }
    if let Some(reason) = next.problem() {
        return Err(ProposalProblem::Canvas { reason });
    }
    Ok(next)
}

fn name_of(operation: &CanvasOp) -> &'static str {
    match operation {
        CanvasOp::Add { .. } => "add",
        CanvasOp::Remove { .. } => "remove",
        CanvasOp::Move { .. } => "move",
        CanvasOp::SetText { .. } => "set_text",
    }
}

fn element_at<'a>(
    canvas: &'a mut Canvas,
    id: &str,
    operation: &str,
) -> Result<&'a mut CanvasElement, String> {
    canvas.elements.iter_mut().find(|element| element.id == id).ok_or_else(|| {
        format!("there is no element with the id `{id}` to {operation}: read the canvas again")
    })
}

fn apply_one(canvas: &mut Canvas, operation: &CanvasOp) -> Result<(), String> {
    match operation {
        CanvasOp::Add { element } => {
            if element.id.is_empty() {
                return Err("an element needs an id and the one here is empty".into());
            }
            if canvas.elements.iter().any(|one| one.id == element.id) {
                return Err(format!("there is already an element with the id `{}`", element.id));
            }
            canvas.elements.push(element.clone());
        }
        CanvasOp::Remove { id } => {
            if !canvas.elements.iter().any(|element| element.id == *id) {
                return Err(format!(
                    "there is no element with the id `{id}` to remove: read the canvas again"
                ));
            }
            canvas.elements.retain(|element| {
                element.id != *id
                    && !matches!(&element.kind, CanvasKind::Connector { from, to, .. } if from == id || to == id)
            });
            // What was inside a removed frame stays, without a frame.
            for element in &mut canvas.elements {
                if element.frame.as_deref() == Some(id.as_str()) {
                    element.frame = None;
                }
            }
        }
        CanvasOp::Move { id, at } => {
            let element = element_at(canvas, id, "move")?;
            element.at = at.clone();
        }
        CanvasOp::SetText { id, text } => {
            let element = element_at(canvas, id, "set words on")?;
            match &mut element.kind {
                CanvasKind::Text { text: words }
                | CanvasKind::Sticky { text: words }
                | CanvasKind::Shape { text: words, .. }
                | CanvasKind::Connector { text: words, .. } => words.clone_from(text),
                CanvasKind::Frame { title } => title.clone_from(text),
                CanvasKind::Ink { .. } => return Err("ink holds no words: add or remove it instead".into()),
                CanvasKind::Card { .. } => {
                    return Err("a card names a fact instead of words: add or remove it instead".into());
                }
            }
        }
    }
    Ok(())
}
