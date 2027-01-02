//! Reading a canvas, commenting on it, and proposing changes on the command line.

use std::fmt::Write as _;
use std::path::Path;

use factkeep_app::{Error, Source, visible};
use factkeep_contract::{CanvasOp, Place};
use factkeep_team::shapes::{BeginThread, ProposeCanvas, ReadCanvas};
use serde_json::json;

use super::Desktop;
use super::args::CanvasCommand;
use crate::Said;
use crate::args::input;
use crate::problem::Problem;

pub fn run(command: CanvasCommand, desktop: &Desktop) -> Result<Said, Problem> {
    Ok(match command {
        CanvasCommand::Read { key, version, after, limit } => {
            let shown = desktop.office()?.0.read_canvas(&ReadCanvas { key, version, after, limit })?;
            let mut text = format!("{}  version {}\n", shown.key, shown.version.0);
            for one in &shown.elements {
                let frame = one.frame.as_ref().map(|frame| format!(" in {frame}")).unwrap_or_default();
                let _ = writeln!(text, "  {}  {}{}: {}", one.id, one.kind, frame, visible(&one.text));
            }
            if shown.left > 0 {
                let next = shown.next.as_deref().unwrap_or("");
                let _ = writeln!(text, "  {} more; read again with --after {next}", shown.left);
            }
            Said::new(text, json!(shown))
        }
        CanvasCommand::Comment { page: Source { key, version }, text, element } => {
            let saw = needed_version(&key, version)?;
            let ask = BeginThread {
                id: None,
                key: Some(key),
                saw,
                text,
                at: element.map(Place::Element),
                mentions: Vec::new(),
                shown: None,
            };
            let done = desktop.office_to_write()?.begin_thread(&ask)?;
            let mut said = format!("{}  said about {}\n", done.thread, done.page.key);
            for question in &done.questions {
                let _ = writeln!(said, "  asked in {question}");
            }
            Said::new(said, json!(done))
        }
        CanvasCommand::Propose { page: Source { key, version }, ops } => {
            let saw = needed_version(&key, version)?;
            let json = if ops == "-" || ops.starts_with('@') {
                input(Path::new(ops.strip_prefix('@').unwrap_or(&ops)))?
            } else {
                ops
            };
            let operations: Vec<CanvasOp> = serde_json::from_str(&json).map_err(|error| {
                Error::Invalid(format!("`--ops` is no list of canvas operations: {error}"))
            })?;
            let done = desktop.office_to_write()?.propose_canvas(&ProposeCanvas { key, saw, operations })?;
            let text = format!("{}  waits at version {}\n", done.proposal.key, done.proposal.version.0);
            Said::new(text, json!(done))
        }
    })
}

fn needed_version(
    key: &factkeep_contract::Key,
    version: Option<factkeep_contract::Version>,
) -> Result<factkeep_contract::Version, Error> {
    version.ok_or_else(|| Error::Invalid(format!("say which version of `{key}` you read, such as {key}@3")))
}
