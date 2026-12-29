//! Looking for keys and passwords before a document is kept. A refusal says where one is, and never what stands there.

use factkeep_core::{Held as HeldBack, KeyLines, added_key, held_name, looks_like_a_key};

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
    if looks_like_a_key(&artifact.title) {
        return Err(DocumentError::Key("the title".into()));
    }
    let files: Vec<Option<&str>> = match &artifact.body {
        Body::Folder(files) => files.keys().map(|name| Some(name.as_str())).collect(),
        _ => vec![None],
    };
    let mut unseen = Vec::new();
    for file in files {
        let name = file.or(name_of(artifact));
        if name.is_some_and(looks_like_a_key) {
            return Err(DocumentError::Key("the name of a file".into()));
        }
        if let Some(name) = name.filter(|name| held_name(name) == Some(HeldBack::KeyFile)) {
            return Err(DocumentError::KeyFile(cut(name)));
        }
        let mut note = |says| unseen.push(DocumentNote { file: file.map(str::to_owned), says });
        match open(artifact, file, bring)? {
            Held::Text { text, .. } => {
                if let Some(line) = added_key("", &text) {
                    return Err(refusal(name, Some(line)));
                }
            }
            Held::Office(bytes) => match key_lines(&bytes) {
                Ok((lines, _)) if looks_like_a_key(lines.text()) => return Err(refusal(name, None)),
                Ok((_, parts)) if parts.is_empty() => {}
                Ok((_, parts)) => {
                    let named: Vec<String> = parts.iter().take(5).map(|part| quoted(part)).collect();
                    let more = parts.len() - named.len();
                    let more = if more == 0 { String::new() } else { format!(" and {more} more") };
                    note(format!("nobody can look for keys in {}{more}", named.join(", ")));
                }
                Err(Refusal::Busy) => return Err(Refusal::Busy.into()),
                Err(why) => note(format!("nobody can look for keys in it: {why}")),
            },
            Held::Other { .. } => {
                let ending = name.unwrap_or_default().to_ascii_lowercase();
                if !PICTURES.iter().any(|picture| ending.ends_with(picture)) {
                    note("nobody can look for keys in it".into());
                }
            }
        }
    }
    Ok(unseen)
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
