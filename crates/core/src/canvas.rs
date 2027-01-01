//! Reading a canvas without an image: the elements, their words and what they name.

mod proposal;

use factkeep_contract::{Canvas, CanvasKind, CanvasShape, Dependency, Key, Version};

pub use proposal::{ProposalProblem, apply_proposal};

/// The facts that a canvas rests on: each card that names a version, at that version. A card without a version is not
/// pinned, so it is no source. Two cards for one fact count once, and a card for the canvas itself is left out.
#[must_use]
pub fn canvas_sources(canvas: &Canvas) -> Vec<Dependency> {
    let mut found: Vec<Dependency> = Vec::new();
    for element in &canvas.elements {
        if let CanvasKind::Card { key, version: Some(version) } = &element.kind
            && !found.iter().any(|one| one.key == *key)
        {
            found.push(Dependency::new(key.clone(), *version));
        }
    }
    found
}

/// What an agent or a text reader gets of a canvas.
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasOutline {
    /// The elements of this part, in drawing order.
    pub elements: Vec<OutlineElement>,
    /// How many elements the whole canvas has.
    pub total: usize,
    /// How many elements come after this part.
    pub left: usize,
    /// The ID to pass as `after` for the next part, if any.
    pub next: Option<String>,
}

/// One element of a canvas outline.
#[derive(Clone, Debug, PartialEq)]
pub struct OutlineElement {
    /// The stable ID of the element.
    pub id: String,
    /// What it is: text, sticky, shape, connector, ink, frame or card.
    pub kind: &'static str,
    /// The words it holds, if any.
    pub text: String,
    /// The frame that holds it, if any.
    pub frame: Option<String>,
    /// The shape, for a shape element.
    pub shape: Option<CanvasShape>,
    /// The element a connector starts at.
    pub from: Option<String>,
    /// The element a connector ends at.
    pub to: Option<String>,
    /// The fact a card names, if the reader may read it.
    pub key: Option<Key>,
    /// The version a card was made from, if the reader may read it.
    pub version: Option<Version>,
    /// Whether the reader may read what a card names.
    pub readable: bool,
}

/// Reads a canvas as an outline. `may_read` decides whether a card's fact is named; its value is never in the
/// outline. `after` is the ID of the last element of the previous part and `limit` is how many to show.
#[must_use]
pub fn canvas_outline(
    canvas: &Canvas,
    may_read: impl Fn(&Key) -> bool,
    after: Option<&str>,
    limit: usize,
) -> CanvasOutline {
    let total = canvas.elements.len();
    let start = after
        .and_then(|id| canvas.elements.iter().position(|element| element.id == id))
        .map_or(0, |at| at + 1);
    let limit = limit.max(1);
    let shown = &canvas.elements[start.min(total)..(start + limit).min(total)];
    let elements = shown
        .iter()
        .map(|element| {
            let (shape, from, to, key, version, readable) = match &element.kind {
                CanvasKind::Shape { shape, .. } => (Some(*shape), None, None, None, None, true),
                CanvasKind::Connector { from, to, .. } => {
                    (None, Some(from.clone()), Some(to.clone()), None, None, true)
                }
                CanvasKind::Card { key, version } => {
                    let readable = may_read(key);
                    if readable {
                        (None, None, None, Some(key.clone()), *version, true)
                    } else {
                        (None, None, None, None, None, false)
                    }
                }
                _ => (None, None, None, None, None, true),
            };
            OutlineElement {
                id: element.id.clone(),
                kind: element.kind_name(),
                text: element.words().to_owned(),
                frame: element.frame.clone(),
                shape,
                from,
                to,
                key,
                version,
                readable,
            }
        })
        .collect();
    let shown_count = shown.len();
    let left = total.saturating_sub(start + shown_count);
    let next = if left > 0 { shown.last().map(|element| element.id.clone()) } else { None };
    CanvasOutline { elements, total, left, next }
}
