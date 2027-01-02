//! A canvas: a versioned artifact of elements, frames and references.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::artifact::{unwrap, wrap};
use crate::reserved::CANVAS_PROPOSAL;
use crate::{Dependency, Fact, FactId, InvalidShape, Key, Kind, Status, Timestamp, Version};

/// A canvas whose elements, geometry and references are kept as one body.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Canvas {
    /// Which shape of canvas this is. Only [`Canvas::FORMAT`] is read.
    pub format: u32,
    /// The elements, in drawing order.
    #[serde(default)]
    pub elements: Vec<CanvasElement>,
    /// The properties of its page, as the front matter of a page holds them. Empty when it has none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub properties: String,
}

impl Canvas {
    /// The one shape of canvas that this program reads.
    pub const FORMAT: u32 = 1;

    /// What is wrong with the canvas, if anything.
    pub fn problem(&self) -> Option<String> {
        if self.format != Self::FORMAT {
            return Some(format!("only canvas format {} is read, not {}", Self::FORMAT, self.format));
        }
        let mut seen = BTreeSet::new();
        for element in &self.elements {
            if element.id.is_empty() {
                return Some("a canvas element has an empty id".into());
            }
            if !seen.insert(element.id.as_str()) {
                return Some(format!("two canvas elements have the id `{}`", element.id));
            }
        }
        let frames: BTreeSet<&str> = self
            .elements
            .iter()
            .filter(|element| element.is_frame())
            .map(|element| element.id.as_str())
            .collect();
        for element in &self.elements {
            if let Some(frame) = &element.frame {
                if frame == &element.id {
                    return Some(format!("the element `{}` is in itself as a frame", element.id));
                }
                if !frames.contains(frame.as_str()) {
                    return Some(format!(
                        "the element `{}` is in `{frame}`, which is not a frame",
                        element.id
                    ));
                }
            }
            if let CanvasKind::Connector { from, to, .. } = &element.kind {
                for end in [from, to] {
                    if !seen.contains(end.as_str()) {
                        return Some(format!(
                            "the connector `{}` names `{end}`, which is not an element of the canvas",
                            element.id
                        ));
                    }
                }
            }
        }
        None
    }
}

/// One thing on a canvas, with the ID that stays with it.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanvasElement {
    /// What stays with this element across versions and in a comment's anchor.
    pub id: String,
    /// The frame that holds it, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<String>,
    /// Where it stands, and how large it is.
    pub at: CanvasAt,
    /// What it is.
    pub kind: CanvasKind,
}

/// Where an element stands on a canvas. The camera is not part of a version.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanvasAt {
    /// The horizontal place.
    pub x: f64,
    /// The vertical place.
    pub y: f64,
    /// The width.
    pub width: f64,
    /// The height.
    pub height: f64,
}

/// One point of a freehand line.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanvasPoint {
    /// The horizontal place.
    pub x: f64,
    /// The vertical place.
    pub y: f64,
}

/// What an element is.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CanvasKind {
    /// A block of words.
    Text {
        /// The words.
        text: String,
    },
    /// A sticky note.
    Sticky {
        /// The words.
        text: String,
    },
    /// A shape, with optional words.
    Shape {
        /// Which shape.
        shape: CanvasShape,
        /// The words, if any.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        text: String,
    },
    /// A line between two elements.
    Connector {
        /// The element it starts at.
        from: String,
        /// The element it ends at.
        to: String,
        /// The words on it, if any.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        text: String,
    },
    /// A freehand line.
    Ink {
        /// The points of the line, in order.
        points: Vec<CanvasPoint>,
    },
    /// A frame that groups elements and can be a slide.
    Frame {
        /// What it is called.
        title: String,
    },
    /// A card that names a page, fact or task.
    Card {
        /// The fact it names.
        key: Key,
        /// The version it was made from, if it is pinned to one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        version: Option<Version>,
    },
}

/// The shapes that a shape element can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanvasShape {
    /// A rectangle.
    Rectangle,
    /// An ellipse.
    Ellipse,
    /// A diamond.
    Diamond,
}

/// One typed change that a proposal wants to make to a canvas.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum CanvasOp {
    /// Add an element whose ID is not on the canvas yet.
    Add {
        /// The whole element, with its stable ID.
        element: CanvasElement,
    },
    /// Take an element away. Connectors that end on it go too, and what stood in a frame stays without it.
    Remove {
        /// The element that goes.
        id: String,
    },
    /// Put an element at another place, or give it another size.
    Move {
        /// The element that moves.
        id: String,
        /// Where it stands now.
        at: CanvasAt,
    },
    /// Change the words of an element that holds words. A frame's words are its title.
    SetText {
        /// The element whose words change.
        id: String,
        /// The new words.
        text: String,
    },
}

/// What a person said about a canvas proposal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanvasProposalAct {
    /// Apply the operations as one new canvas version.
    Accept,
    /// Keep the canvas as it is, and mark the proposal rejected.
    Reject,
}

/// How a canvas proposal stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanvasProposalStatus {
    /// It waits for a person.
    Pending,
    /// A person accepted it.
    Accepted,
    /// A person rejected it.
    Rejected,
}

/// The person's decision about a canvas proposal.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanvasProposalDecision {
    /// What the person said.
    pub act: CanvasProposalAct,
    /// The person. On a server this comes from the key, never from the request.
    pub by: Key,
    /// When the person decided.
    pub at: Timestamp,
}

/// Changes that an agent proposes for a canvas, outside the accepted versions of the canvas.
///
/// It is the value of a fact under the single name `_canvas_proposal`, at
/// `sys/canvas-proposals/<canvas-id>/<agent>/<n>`. It rests on the version of the canvas that the agent read.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanvasProposal {
    /// The canvas that it changes.
    pub canvas: Key,
    /// The version of the canvas that the agent saw.
    pub base: Version,
    /// The typed changes, in order. One accept applies all of them or none.
    pub operations: Vec<CanvasOp>,
    /// The agent that made it. On a server this comes from the key.
    pub author: Key,
    /// Whether it waits, was accepted or was rejected.
    pub status: CanvasProposalStatus,
    /// What a person said, when one has decided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision: Option<CanvasProposalDecision>,
}

impl CanvasProposal {
    /// Every canvas proposal is below this key.
    pub const SCOPE: &str = "sys/canvas-proposals";
    /// The most operations that one proposal may have.
    pub const MOST_OPERATIONS: usize = 500;

    /// Where the proposals for a canvas are, by the id of the canvas. So a canvas can move.
    #[must_use]
    pub fn place(canvas: &FactId) -> Key {
        Key::known(format!("{}/{}", Self::SCOPE, canvas.as_str().to_lowercase()))
    }

    /// Where the proposal of this agent for this canvas is. The first one has the number 1.
    #[must_use]
    pub fn key(canvas: &FactId, author: &Key, number: usize) -> Key {
        Key::known(format!("{}/{author}/{number}", Self::place(canvas)))
    }

    /// The canvas, the agent and the number that a key names. `None` means that this is no place for a proposal.
    #[must_use]
    pub fn of(key: &Key) -> Option<(FactId, Key, usize)> {
        let rest = key.as_str().strip_prefix(Self::SCOPE)?.strip_prefix('/')?;
        let (path, number) = rest.rsplit_once('/')?;
        let number = number.parse::<usize>().ok().filter(|number| *number > 0)?;
        let (canvas, author) = path.split_once('/')?;
        Some((FactId::parse(&canvas.to_uppercase()).ok()?, Key::parse(author).ok()?, number))
    }

    /// Reads the proposal that a fact holds, if it holds a whole one.
    #[must_use]
    pub fn read(fact: &Fact) -> Option<Self> {
        unwrap::<Self>(&fact.value, CANVAS_PROPOSAL)?.ok().filter(|one| one.problem().is_none())
    }

    /// The raw value, for the store check that refuses a proposal in the wrong place or a malformed one.
    pub(crate) fn read_value(value: &serde_json::Value) -> Option<Result<Self, InvalidShape>> {
        unwrap(value, CANVAS_PROPOSAL)
    }

    /// The fact to store. It rests on the version of the canvas that the agent read.
    #[must_use]
    pub fn fact(&self, canvas: Dependency) -> Fact {
        let mut fact = Fact::new(wrap(self, CANVAS_PROPOSAL), Kind::Asserted, Status::Supported);
        fact.rests_on = vec![canvas];
        fact
    }

    /// What is wrong with it, and what to do.
    #[must_use]
    pub fn problem(&self) -> Option<String> {
        if self.canvas.as_str().is_empty() {
            return Some("a proposal names the canvas it changes".into());
        }
        if self.base.0 == 0 {
            return Some(
                "a proposal names the version of the canvas that the agent saw, starting at 1".into(),
            );
        }
        if self.operations.is_empty() || self.operations.len() > Self::MOST_OPERATIONS {
            return Some(format!(
                "a proposal has 1 to {} operations, and this one has {}",
                Self::MOST_OPERATIONS,
                self.operations.len()
            ));
        }
        if self.author.as_str().is_empty() {
            return Some("a proposal names the agent that made it".into());
        }
        let wrong = |what: &str| Some(format!("a {what} proposal has the matching decision"));
        match (&self.status, &self.decision) {
            (CanvasProposalStatus::Pending, None) => {}
            (CanvasProposalStatus::Accepted, Some(decision)) if decision.act == CanvasProposalAct::Accept => {
            }
            (CanvasProposalStatus::Rejected, Some(decision)) if decision.act == CanvasProposalAct::Reject => {
            }
            (CanvasProposalStatus::Pending, _) => return wrong("pending"),
            (CanvasProposalStatus::Accepted, _) => return wrong("accepted"),
            (CanvasProposalStatus::Rejected, _) => return wrong("rejected"),
        }
        if let Some(decision) = &self.decision
            && decision.by.as_str().is_empty()
        {
            return Some("a decision names the person who made it".into());
        }
        for (number, operation) in self.operations.iter().enumerate() {
            let (id, what) = match operation {
                CanvasOp::Add { element } => (&element.id, "add"),
                CanvasOp::Remove { id } => (id, "remove"),
                CanvasOp::Move { id, .. } => (id, "move"),
                CanvasOp::SetText { id, .. } => (id, "set_text"),
            };
            if id.is_empty() {
                return Some(format!("operation {} is a {what} with an empty id", number + 1));
            }
            if matches!(operation, CanvasOp::Add { .. })
                && self.operations[..number]
                    .iter()
                    .any(|earlier| matches!(earlier, CanvasOp::Add { element } if element.id == *id))
            {
                return Some(format!("operation {} adds the id `{id}` twice", number + 1));
            }
        }
        None
    }
}

impl CanvasElement {
    /// What kind of element this is, in one word.
    pub fn kind_name(&self) -> &'static str {
        match self.kind {
            CanvasKind::Text { .. } => "text",
            CanvasKind::Sticky { .. } => "sticky",
            CanvasKind::Shape { .. } => "shape",
            CanvasKind::Connector { .. } => "connector",
            CanvasKind::Ink { .. } => "ink",
            CanvasKind::Frame { .. } => "frame",
            CanvasKind::Card { .. } => "card",
        }
    }

    /// The words this element holds, if any. A card's words are the page or fact that it names.
    pub fn words(&self) -> &str {
        match &self.kind {
            CanvasKind::Text { text }
            | CanvasKind::Sticky { text }
            | CanvasKind::Shape { text, .. }
            | CanvasKind::Connector { text, .. } => text,
            CanvasKind::Frame { title } => title,
            CanvasKind::Ink { .. } | CanvasKind::Card { .. } => "",
        }
    }

    /// Whether this is a frame.
    pub fn is_frame(&self) -> bool {
        matches!(self.kind, CanvasKind::Frame { .. })
    }
}
