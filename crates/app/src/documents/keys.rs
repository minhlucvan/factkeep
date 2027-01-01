//! Looking for keys and passwords before a document is kept. A refusal says where one is, and never what stands there.

use factkeep_core::{KeyLines, added_key, is_key_file, looks_like_a_key};

use super::{
    Artifact, Body, Bring, DocumentError, DocumentNote, Held, Refusal, cut, name_of, office, open, quoted,
};

/// Endings of pictures. What they show is not looked at, as in a folder that is kept in step.
const PICTURES: &[&str] = &[".png", ".jpg", ".jpeg", ".gif", ".webp"];

/// Refuses a document that somebody puts in if something in it looks like a key or a password. It gives the files and
/// parts that nobody can look into, such as a PDF or macros. Whoever asks decides whether these may come in.
///
/// An edit needs no call of this, because [`change_document`](super::change_document) looks for itself.
pub fn look_for_keys(artifact: &Artifact, bring: &mut Bring<'_>) -> Result<Vec<DocumentNote>, DocumentError> {
    look_for_new_keys(None, artifact, bring)
}

/// The same for a document that takes the place of another. What stood there before is not looked at again, because
/// whoever puts in something else cannot take it out: every version stays.
pub fn look_for_new_keys(
    old: Option<&Artifact>,
    artifact: &Artifact,
    bring: &mut Bring<'_>,
) -> Result<Vec<DocumentNote>, DocumentError> {
    if looks_like_a_key(&artifact.title) && old.is_none_or(|old| old.title != artifact.title) {
        return Err(DocumentError::Key("the title".into()));
    }
    let files: Vec<Option<&str>> = match &artifact.body {
        Body::Folder(files) => files.keys().map(|name| Some(name.as_str())).collect(),
        _ => vec![None],
    };
    let mut unseen = Vec::new();
    for file in files {
        let name = file.or(name_of(artifact));
        if old.is_some_and(|old| is_same(old, artifact, file)) {
            continue;
        }
        if name.is_some_and(looks_like_a_key) {
            return Err(DocumentError::Key("the name of a file".into()));
        }
        if let Some(name) = name.filter(|name| is_key_file(name)) {
            return Err(DocumentError::KeyFile(cut(name)));
        }
        let mut note = |says| unseen.push(DocumentNote { file: file.map(str::to_owned), says });
        // A canvas is JSON: its words are looked at, but it is not opened as a document of parts.
        if let Body::Canvas(canvas) = &artifact.body {
            let text = serde_json::to_string(canvas).unwrap_or_default();
            let old = old.and_then(|old| match &old.body {
                Body::Canvas(canvas) => serde_json::to_string(canvas).ok(),
                _ => None,
            });
            let line = added_key("", &text).and_then(|_| added_key(old.as_deref().unwrap_or(""), &text));
            if let Some(line) = line {
                return Err(refusal(name, Some(line)));
            }
            continue;
        }
        match open(artifact, file, bring)? {
            Held::Text { text, .. } => {
                let line = added_key("", &text).and_then(|_| {
                    let old = old.and_then(|old| open(old, file, bring).ok());
                    let old = if let Some(Held::Text { text, .. }) = old { text } else { String::new() };
                    added_key(&old, &text)
                });
                if let Some(line) = line {
                    return Err(refusal(name, Some(line)));
                }
            }
            Held::Office(bytes) => match key_lines(&bytes) {
                Ok((lines, parts)) => {
                    if looks_like_a_key(lines.text()) {
                        let old = old.and_then(|old| open(old, file, bring).ok());
                        let Some(Held::Office(old)) = old else { return Err(refusal(name, None)) };
                        no_key_added(name, &old, &bytes)?;
                    }
                    if parts.is_empty() {
                        continue;
                    }
                    let named: Vec<String> = parts.iter().take(5).map(|part| quoted(part)).collect();
                    let more = parts.len() - named.len();
                    let more = if more == 0 { String::new() } else { format!(" and {more} more") };
                    note(format!("nobody can look for keys in {}{more}", named.join(", ")));
                }
                Err(Refusal::Busy) => return Err(Refusal::Busy.into()),
                Err(why) => note(format!("nobody can look for keys in it: {why}")),
            },
            Held::Other { .. } => {
                if !is_picture(name.unwrap_or_default()) {
                    note("nobody can look for keys in it".into());
                }
            }
        }
    }
    Ok(unseen)
}

/// The files of a stored document that nobody can look into for keys, or not in all of them. The empty name is the
/// document itself. What cannot be read now counts too, because nobody looked.
pub fn unseen_files(artifact: &Artifact, bring: &mut Bring<'_>) -> Vec<String> {
    let files: Vec<Option<&str>> = match &artifact.body {
        Body::Folder(files) => files.keys().map(|name| Some(name.as_str())).collect(),
        Body::File(_) => vec![None],
        _ => return Vec::new(),
    };
    let mut is_unseen = |file: &Option<&str>| match open(artifact, *file, bring) {
        Ok(Held::Text { .. }) => false,
        Ok(Held::Office(bytes)) => key_lines(&bytes).map_or(true, |(_, parts)| !parts.is_empty()),
        Ok(Held::Other { .. }) => !is_picture(file.or(name_of(artifact)).unwrap_or_default()),
        Err(_) => true,
    };
    files.into_iter().filter(|file| is_unseen(file)).map(|file| file.unwrap_or_default().to_owned()).collect()
}

fn is_picture(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    PICTURES.iter().any(|picture| name.ends_with(picture))
}

/// Whether a file, or the whole document if it is none, is the same in both and has the same name.
fn is_same(old: &Artifact, new: &Artifact, file: Option<&str>) -> bool {
    match (&old.body, &new.body, file) {
        (Body::Folder(old), Body::Folder(new), Some(file)) => {
            old.get(file).is_some_and(|old| Some(old) == new.get(file))
        }
        (old, new, _) => old == new,
    }
}

/// Refuses the new bytes of an Office file if they have a key that the old ones had not. All words in it count, also
/// those of a comment or a chart. Whoever changes something else cannot take out one that was there before.
pub(super) fn no_key_added(file: Option<&str>, old: &[u8], new: &[u8]) -> Result<(), DocumentError> {
    let (now, _) = key_lines(new)?;
    if !looks_like_a_key(now.text()) || added_key(key_lines(old)?.0.text(), now.text()).is_none() {
        return Ok(());
    }
    // The lines are not those of the file, so none is named.
    Err(refusal(file, None))
}

/// The lines of a file that say whether a key is in it, and the parts that nobody can look into.
fn key_lines(bytes: &[u8]) -> Result<(KeyLines, Vec<String>), Refusal> {
    let mut lines = KeyLines::default();
    let unseen = office::every_text(bytes, &mut |line| lines.see(line))?;
    Ok((lines, unseen))
}

pub(super) fn refusal(file: Option<&str>, line: Option<usize>) -> DocumentError {
    let file = file.map(|file| quoted(&cut(file)));
    DocumentError::Key(match (line, file) {
        (Some(line), Some(file)) => format!("line {line} of {file}"),
        (Some(line), None) => format!("line {line}"),
        (None, Some(file)) => file,
        (None, None) => "the text".into(),
    })
}
