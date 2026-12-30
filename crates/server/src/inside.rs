//! One file of a page that is a folder, in the editor of the web app: the handbook of an agent, or one of its skills.
//!
//! Only its words are changed here. What says how an agent runs and what it may do stands in other files of the folder,
//! and this refuses them. The folder stays one page with its versions, so one yes counts for all of it.

use std::collections::BTreeMap;
use std::path::Path;

use axum::http::StatusCode;
use factkeep_contract::{Artifact, Body, FileRef, Key, Record, Version};
use factkeep_review::{from_editor, joined, to_editor};
use factkeep_team::files::Hash;
use factkeep_team::shapes::Role;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::caller::Caller;
use crate::editor::{TRIES, at, both, gone, history, is_page, stands, write};
use crate::listing::{LeadsTo, leads};
use crate::refused::Refused;
use crate::routes::may_write;

/// One file as the editor holds it.
#[derive(JsonSchema, Serialize)]
pub(crate) struct FileOpened {
    key: Key,
    path: String,
    /// The version of the folder that this file is from.
    version: Version,
    /// The newest version of the folder.
    newest: Version,
    /// Whether whoever asks may change it.
    writes: bool,
    /// A document of `ProseMirror`.
    doc: Value,
    /// Where each link leads, by how it is written there.
    links: BTreeMap<String, LeadsTo>,
    /// Whether nobody can say yet where the links lead.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    links_unknown: bool,
}

/// What a file is after it was saved.
#[derive(JsonSchema, Serialize)]
pub(crate) struct FileSaved {
    #[serde(flatten)]
    file: FileOpened,
    /// Whether that made a version.
    written: bool,
    /// Whether somebody else changed the folder meanwhile.
    joined: bool,
}

/// What a person left in the editor.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SaveFile {
    key: Key,
    path: String,
    /// The version of the folder that was opened.
    saw: Version,
    /// For each part, `same` or what stands there now.
    left: Value,
}

/// Which file to open, and which version of its folder.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct OpenFile {
    key: Key,
    path: String,
    /// Without it, the newest version.
    #[serde(default)]
    version: Option<Version>,
}

/// The file in one version of the folder, or in the newest one.
pub(crate) fn open(caller: &Caller, ask: &OpenFile) -> Result<FileOpened, Refused> {
    let OpenFile { key, path, version } = ask;
    has_words(path)?;
    is_page(key)?;
    let history = history(caller, key)?;
    let newest = newest(&history, key)?;
    let record = at(&history, version.unwrap_or(newest.version))?;
    let (artifact, files) = folder(record)?;
    let text = text(caller, &files, path)?;
    Ok(opened(caller, record, newest.version, &artifact, path.clone(), &text))
}

/// Saves the file as a new version of its folder. All other files stay as they are. What somebody else changed in the same
/// file meanwhile is joined, or both are shown.
pub(crate) fn save(caller: &Caller, ask: SaveFile) -> Result<FileSaved, Refused> {
    let SaveFile { key, path, saw, left } = ask;
    may_write(&caller.who)?;
    has_words(&path)?;
    is_page(&key)?;
    for _ in 0..TRIES {
        let history = history(caller, &key)?;
        let newest = newest(&history, &key)?;
        let base = text(caller, &folder(at(&history, saw)?)?.1, &path)?;
        let (mut artifact, mut files) = folder(newest)?;
        stands(&key, &artifact)?;
        let stored = text(caller, &files, &path)?;
        let mine = from_editor(&base, &left).map_err(Refused::invalid)?;
        let now = newest.version;
        let faster = now != saw;
        let words = if faster {
            joined(&base, &mine, &stored).map_err(|clashes| both(&clashes, Some(now)))?
        } else {
            mine
        };
        if words == stored {
            let file = opened(caller, newest, now, &artifact, path, &words);
            return Ok(FileSaved { file, written: false, joined: faster });
        }
        files.insert(path.clone(), keep(caller, &words)?);
        artifact.body = Body::Folder(files);
        if let Some(written) = write(caller, &key, Some(now), &artifact)? {
            let history = self::history(caller, &key)?;
            let newest = self::newest(&history, &key)?.version;
            let file = opened(caller, at(&history, written)?, newest, &artifact, path, &words);
            return Ok(FileSaved { file, written: true, joined: faster });
        }
    }
    Err(Refused::busy("many people save this folder at this moment: save it again"))
}

fn opened(
    caller: &Caller,
    record: &Record,
    newest: Version,
    artifact: &Artifact,
    path: String,
    text: &str,
) -> FileOpened {
    let links = leads(caller, record, artifact, text);
    FileOpened {
        key: record.now().clone(),
        path,
        version: record.version,
        newest,
        writes: caller.who.role >= Role::Work && record.version == newest && !artifact.trashed,
        doc: to_editor(text),
        links_unknown: links.is_none(),
        links: links.unwrap_or_default(),
    }
}

/// Refuses what says how something runs, or what an agent may do.
fn has_words(path: &str) -> Result<(), Refused> {
    if Path::new(path).extension().is_some_and(|end| end.eq_ignore_ascii_case("md")) {
        return Ok(());
    }
    Err(Refused::invalid(format!(
        "`{path}` is no text in Markdown, and only words are changed here: name a file such as `AGENTS.md`"
    )))
}

fn newest<'a>(history: &'a [Record], key: &Key) -> Result<&'a Record, Refused> {
    history.iter().max_by_key(|record| record.version).ok_or_else(|| gone(key))
}

fn folder(record: &Record) -> Result<(Artifact, BTreeMap<String, FileRef>), Refused> {
    let key = &record.key;
    match Artifact::read(&record.fact) {
        Some(Ok(artifact)) => match &artifact.body {
            Body::Folder(files) => {
                let files = files.clone();
                Ok((artifact, files))
            }
            _ => Err(Refused::invalid(format!("`{key}` is no folder of files: open it as a page"))),
        },
        Some(Err(problem)) => Err(Refused::invalid(format!("`{key}` cannot be read: {problem}"))),
        None => Err(gone(key)),
    }
}

fn text(caller: &Caller, files: &BTreeMap<String, FileRef>, path: &str) -> Result<String, Refused> {
    let file = files.get(path).ok_or_else(|| {
        let help = format!("there is no file `{path}` in this folder now: open the folder again");
        Refused::new(StatusCode::NOT_FOUND, "not_found", help)
    })?;
    let bytes = caller.workspace.files.small(&file.sha256).map_err(Refused::invalid)?;
    String::from_utf8(bytes).map_err(|_| Refused::invalid(format!("`{path}` is no text")))
}

/// Keeps the new words. Until a version names them, nobody can ask for them.
fn keep(caller: &Caller, text: &str) -> Result<FileRef, Refused> {
    let hash = Hash::of(text.as_bytes());
    let kept = caller.workspace.files.put(&mut text.as_bytes(), Some(&hash), text.len() as u64)?;
    Ok(FileRef { sha256: kept.sha256.to_string(), size: kept.size })
}
