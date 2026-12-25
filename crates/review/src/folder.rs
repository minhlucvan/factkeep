//! One file of an artifact that is a folder: what the page shows of it, and what changed in it.

use factkeep_contract::{Artifact, Body, Bytes, File, FileRef, Key, Record, Store, Version};
use factkeep_core::{Block, Shape, left_out};
use serde_json::{Value, json};

use crate::Refusal;
use crate::change::lines;
use crate::desk::{Bad, Desk};
use crate::files::{self, SVG, Show};
use crate::view::{TOO_LARGE, at_version, block_json, compared, read, shown_blocks, source_changes};

/// What a file is to a reader. Its ending says so, and its bytes must agree.
enum Look {
    /// Markdown, or any other text line by line.
    Text { source: String, blocks: Vec<Block> },
    /// A page in HTML.
    Page(String),
    /// A picture or a drawing.
    Seen(Show),
    /// Bytes that only a download can give.
    Bytes,
}

/// The file at a path of a folder, as if it were stored alone.
pub fn alone(record: &Record, path: &str) -> Result<File, Refusal> {
    let artifact = read(&record.fact).map_err(|problem| Refusal::new(400, problem))?;
    let Artifact { body: Body::Folder(files), .. } = artifact else {
        return Err(Refusal::new(400, "this artifact is not a folder, so it has no files"));
    };
    let FileRef { sha256, size } =
        files.get(path).ok_or_else(|| Refusal::new(404, "this version has no file with this path"))?;
    let name = path.rsplit('/').next().unwrap_or(path).to_owned();
    Ok(File {
        name,
        media: media(path).into(),
        bytes: Bytes::Outside { sha256: sha256.clone(), size: *size },
    })
}

/// The type of a file by its ending. What the page does with it is decided from this and never by an agent.
fn media(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, ending)| ending.to_lowercase()).as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => SVG,
        Some("html" | "htm") => "text/html",
        Some("md" | "markdown") => "text/markdown",
        _ => files::PLAIN,
    }
}

impl<S: Store> Desk<S> {
    /// What the page shows of one file, and how it differs from the file at the same path in `since`.
    pub async fn file(
        &self,
        key: &Key,
        version: Version,
        since: Option<Version>,
        path: &str,
    ) -> Result<Value, Refusal> {
        let reviewed = self.one(key, &mut Bad::new()).await?;
        let file = alone(at_version(&reviewed.versions, version)?, path)?;
        let old = since.map(|since| at_version(&reviewed.versions, since)).transpose()?;
        // An older version may be something else than a folder, or have no such file. Then all of it is new.
        let before = old.and_then(|old| alone(old, path).ok());
        let same = before.as_ref().is_some_and(|before| before.bytes == file.bytes);
        let mut view = json!({
            "path": path,
            "size": files::size(&file),
            "change": match (&old, &before) {
                (None, _) => None,
                (_, None) => Some("new"),
                _ => (!same).then_some("changed"),
            },
        });
        if files::size(&file) > TOO_LARGE {
            view["show"] = json!("none");
            view["too_large"] = json!(true);
            return Ok(view);
        }
        let look = self.look(&file)?;
        let before = before.filter(|_| !same);
        let before = before.map(|before| {
            if files::size(&before) > TOO_LARGE {
                return Err("the file was too large before, so the two were not compared".to_owned());
            }
            self.look(&before)
                .map_err(|refusal| format!("the file before cannot be read: {}", refusal.problem))
        });
        let mut not_compared = match &before {
            Some(Err(problem)) => Some(problem.clone()),
            Some(Ok(_)) => Some("the bytes changed in a way that this page cannot mark".into()),
            None => None,
        };
        match &look {
            Look::Text { source, blocks } => {
                let hidden = if media(path) == "text/markdown" { left_out(source) } else { Vec::new() };
                view["show"] = json!("text");
                view["left_out"] = json!(hidden);
                view["blocks"] = if let Some(Ok(Look::Text { source: was, blocks: old })) = &before {
                    if old != blocks && (hidden.is_empty() || left_out(was) == hidden) {
                        not_compared = None;
                    }
                    compared(old, blocks, lines(old, blocks))
                } else {
                    blocks.iter().enumerate().map(|(n, block)| block_json(n, block)).collect()
                };
            }
            Look::Page(html) => {
                view["show"] = json!("frame");
                if let Some(Ok(Look::Page(was))) = &before {
                    view["source"] = source_changes(was, html);
                    if view["source"]["total"] != 0 {
                        not_compared = None;
                    }
                }
            }
            Look::Seen(Show::Image) => view["show"] = json!("image"),
            Look::Seen(Show::Frame) => view["show"] = json!("frame"),
            Look::Seen(Show::Nothing) | Look::Bytes => view["show"] = json!("none"),
        }
        view["not_compared"] = json!(not_compared);
        Ok(view)
    }

    fn look(&self, file: &File) -> Result<Look, Refusal> {
        // This also checks the hash, so nothing is said about bytes that are not the ones the artifact names.
        let bytes = files::read(file, self.files.as_deref())?;
        let show = files::show(file);
        if show != Show::Nothing {
            return Ok(Look::Seen(show));
        }
        let Some(source) = String::from_utf8(bytes).ok().filter(|text| !text.contains('\0')) else {
            return Ok(Look::Bytes);
        };
        if file.media == "text/html" {
            return Ok(Look::Page(source));
        }
        let blocks = if file.media == "text/markdown" {
            shown_blocks(&Body::Markdown(source.clone()))
        } else {
            let line = |line: &str| Block {
                shape: Shape::Code { problem: None },
                text: line.to_owned(),
                marks: Vec::new(),
            };
            // Not `lines`, which would hide that the ends of the lines changed.
            Some(source.split('\n').map(line).collect())
        };
        Ok(blocks.map_or(Look::Bytes, |blocks| Look::Text { source, blocks }))
    }
}
