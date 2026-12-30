//! What an artifact says about its files. The files themselves are in [`factkeep_team::files`].

use factkeep_contract::{Artifact, Body, Bytes, Fact, Kind, Status};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

/// A file that an artifact names, kept outside the facts.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize)]
pub(crate) struct Part {
    /// Its name or path in the artifact, to show.
    #[serde(rename = "file")]
    pub name: String,
    /// The SHA-256 of its bytes.
    pub sha256: String,
    /// How many bytes it has.
    pub size: u64,
}

/// The name and the size of a file whose bytes stand in the value itself.
pub(crate) fn inside(value: &Value) -> Option<(String, u64)> {
    let fact = Fact::new(value.clone(), Kind::Asserted, Status::Proposed);
    let Body::File(file) = Artifact::read(&fact)?.ok()?.body else { return None };
    let Bytes::Base64(text) = &file.bytes else { return None };
    let size = text.trim_end_matches('=').len() * 3 / 4;
    Some((file.name, size as u64))
}

/// The files that the value of a fact names. Only an artifact names files. Any other value may hold a `sha256` of
/// its own. An artifact that cannot be read names none, and says why.
pub(crate) fn parts(value: &Value) -> Result<Vec<Part>, String> {
    let fact = Fact::new(value.clone(), Kind::Asserted, Status::Proposed);
    let Some(artifact) = Artifact::read(&fact) else { return Ok(Vec::new()) };
    Ok(match artifact.map_err(|error| error.to_string())?.body {
        Body::File(file) => match file.bytes {
            Bytes::Outside { sha256, size } => vec![Part { name: file.name, sha256, size }],
            Bytes::Base64(_) => Vec::new(),
        },
        Body::Folder(files) => files
            .into_iter()
            .map(|(name, file)| Part { name, sha256: file.sha256, size: file.size })
            .collect(),
        _ => Vec::new(),
    })
}
