//! What an artifact says about its files. The files themselves are in [`factkeep_team::files`].

use serde_json::{Map, Value};

/// A file that an artifact names, kept outside the facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Part {
    /// Its name or path in the artifact, to show.
    pub name: String,
    pub sha256: String,
    pub size: u64,
}

/// The files that the value of a fact names. Only an artifact names files. Any other value may hold a
/// `sha256` of its own.
pub(crate) fn parts(value: &Value) -> Vec<Part> {
    let marked = |fields: &Map<String, Value>| fields.get("_artifact").cloned();
    let body = value.as_object().filter(|fields| fields.len() == 1).and_then(marked);
    let mut found = Vec::new();
    // Data that an agent stores as JSON is its own, whatever its names are.
    if let Some(body) =
        body.as_ref().and_then(|made| made.get("body")).filter(|body| body.get("json").is_none())
    {
        walk(body, "", &mut found);
    }
    found
}

fn walk(value: &Value, name: &str, found: &mut Vec<Part>) {
    match value {
        Value::Object(fields) => {
            let own = ["path", "name"].iter().find_map(|field| fields.get(*field)?.as_str()).unwrap_or(name);
            if let Some(sha256) = fields.get("sha256") {
                let sha256 = sha256.as_str().unwrap_or("(no text)").to_owned();
                let size = fields.get("size").and_then(Value::as_u64).unwrap_or_default();
                found.push(Part { name: own.into(), sha256, size });
            }
            for (field, value) in fields {
                let own = if matches!(field.as_str(), "bytes" | "outside" | "file" | "files" | "folder") {
                    own
                } else {
                    field
                };
                walk(value, own, found);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| walk(item, name, found)),
        _ => {}
    }
}
