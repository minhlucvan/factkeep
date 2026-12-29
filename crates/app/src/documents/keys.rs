//! Looking for keys and passwords before a document is kept. A refusal says where one is, and never what stands there.

use std::collections::BTreeSet;

use factkeep_core::{Held as HeldBack, held_name, looks_like_a_key};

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
                    return Err(refusal(name, line));
                }
            }
            Held::Office(bytes) => match lines_with_keys(&bytes) {
                Ok((keys, _)) if !keys.is_empty() => return Err(refusal(name, None)),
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

/// Where a new text has a key that the old one had not: in one of its lines, if it can be said. Whoever changes
/// something else cannot take out one that was there before.
pub(super) fn added_key(old: &str, new: &str) -> Option<Option<usize>> {
    if !looks_like_a_key(new) {
        return None;
    }
    let before: BTreeSet<&str> = old.lines().filter(|line| looks_like_a_key(line)).collect();
    let line = new.lines().position(|line| looks_like_a_key(line) && !before.contains(line));
    match line {
        Some(line) => Some(Some(line + 1)),
        // Some keys need more than one line to be seen.
        None => (!looks_like_a_key(old)).then_some(None),
    }
}

/// The same for the bytes of an Office file. All words in it count, also those of a comment or a chart.
pub(super) fn no_key_added(file: Option<&str>, old: &[u8], new: &[u8]) -> Result<(), DocumentError> {
    let (now, _) = lines_with_keys(new)?;
    if now.is_empty() || now.is_subset(&lines_with_keys(old)?.0) {
        return Ok(());
    }
    Err(refusal(file, None))
}

/// Each line with a key, and the parts that nobody can look into.
fn lines_with_keys(bytes: &[u8]) -> Result<(BTreeSet<String>, Vec<String>), Refusal> {
    let mut keys = BTreeSet::new();
    let unseen = office::every_text(bytes, &mut |line| {
        if looks_like_a_key(line) {
            keys.insert(line.to_owned());
        }
    })?;
    Ok((keys, unseen))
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
