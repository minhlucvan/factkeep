//! What changed between two versions of a document, for somebody who was slower than another.

use std::collections::HashMap;

use factkeep_core::other_lines;
use office::{Content, Kind, Piece, Reading};
use serde::Serialize;

use super::{
    Artifact, Body, Bring, Bytes, DocumentChange, DocumentNote, Held, MOST_BYTES, cut, is_none, office, open,
    quoted,
};

/// How many changes an answer shows, and how many notes.
const MOST: usize = 20;

/// What is another in a newer version. It is short, because whoever asked can read the new version.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct DocumentDiffers {
    /// What changed, in the order of the document. Cells whose result alone is another come last.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<DocumentChange>,
    /// How many more changes and notes there are at least.
    #[serde(skip_serializing_if = "is_none")]
    pub more: usize,
    /// What is no change of words, such as a new title, or a file that cannot be compared.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<DocumentNote>,
}

impl DocumentDiffers {
    fn note(&mut self, file: Option<&str>, says: impl Into<String>) {
        if self.notes.len() == MOST {
            self.more += 1;
        } else {
            self.notes.push(DocumentNote { file: file.map(str::to_owned), says: says.into() });
        }
    }

    fn change(&mut self, file: Option<&str>, at: String, old: Option<&str>, new: Option<&str>) {
        if self.changes.len() == MOST {
            self.more += 1;
        } else {
            let file = file.map(str::to_owned);
            self.changes.push(DocumentChange { file, at, old: old.map(cut), new: new.map(cut) });
        }
    }
}

/// Says what is another in the newer one of two versions. It always answers: what cannot be compared is named.
///
/// As it reads Office files, call it where a thread may wait. Whoever gets the answer must be allowed to read both.
pub fn what_differs(old: &Artifact, new: &Artifact, bring: &mut Bring<'_>) -> DocumentDiffers {
    let mut found = DocumentDiffers::default();
    match (old.trashed, new.trashed) {
        (false, true) => found.note(None, "it is in the trash now"),
        (true, false) => found.note(None, "it is back from the trash"),
        _ => {}
    }
    if old.title != new.title {
        found.note(None, format!("its title is {} now", quoted(&cut(&new.title))));
    }
    let mut room = MOST_BYTES;
    match (&old.body, &new.body) {
        (Body::Folder(before), Body::Folder(after)) => {
            let gone = before.keys().filter(|name| !after.contains_key(*name));
            let mut names: Vec<&String> = after.keys().chain(gone).collect();
            names.sort();
            for name in names {
                let file = Some(name.as_str());
                match (before.get(name), after.get(name)) {
                    (Some(was), Some(is)) if was.sha256 == is.sha256 => {}
                    (Some(was), Some(is)) => {
                        let size = was.size.saturating_add(is.size);
                        // Whoever hears of so many changes reads the document again anyway.
                        if found.changes.len() == MOST || size > room {
                            found.note(file, "it has other bytes now");
                        } else {
                            room -= size;
                            compare(&mut found, old, new, file, bring);
                        }
                    }
                    (None, _) => found.note(file, "it is new"),
                    (_, None) => found.note(file, "it is gone"),
                }
            }
        }
        (before, after) if std::mem::discriminant(before) != std::mem::discriminant(after) => {
            found.note(None, "it is another kind of document now: read it again");
        }
        (before, after) => {
            if let (Body::File(was), Body::File(is)) = (before, after)
                && was.name != is.name
            {
                found.note(None, format!("its file is called {} now", quoted(&cut(&is.name))));
            }
            let is_same = match (before, after) {
                (Body::File(was), Body::File(is)) => was.bytes == is.bytes,
                _ => before == after,
            };
            if !is_same {
                let size = |body: &Body| match body {
                    Body::File(file) => match &file.bytes {
                        Bytes::Outside { size, .. } => *size,
                        Bytes::Base64(_) => 0,
                    },
                    _ => 0,
                };
                if size(before).saturating_add(size(after)) > room {
                    found.note(None, "it is too large to say what changed: read it again");
                } else {
                    compare(&mut found, old, new, None, bring);
                }
            }
        }
    }
    if found == DocumentDiffers::default() {
        found.note(None, "its words are the same: only something about it changed, such as an approval");
    }
    found
}

/// Compares one document, or one file that both folders have.
fn compare(
    found: &mut DocumentDiffers,
    old: &Artifact,
    new: &Artifact,
    file: Option<&str>,
    bring: &mut Bring<'_>,
) {
    let (was, is) = match (open(old, file, bring), open(new, file, bring)) {
        (Ok(was), Ok(is)) => (was, is),
        (Err(why), _) | (_, Err(why)) => {
            return found.note(file, format!("it changed, and nobody can say how: {why}"));
        }
    };
    match (was, is) {
        (Held::Text { text: was, .. }, Held::Text { text: is, .. }) => lines(found, file, &was, &is),
        (Held::Office(was), Held::Office(is)) => match (office::read(&was), office::read(&is)) {
            (Ok(was), Ok(is)) if was.card.kind == is.card.kind => pieces(found, file, &was, &is),
            (Ok(_), Ok(_)) => found.note(file, "it is another kind of document now: read it again"),
            (Err(why), _) | (_, Err(why)) => {
                found.note(file, format!("it changed, and nobody can say how: {why}"));
            }
        },
        _ => found.note(file, "it has other bytes now"),
    }
}

const TOO_MUCH: &str = "too much of it changed to say what: read it again";

fn lines(found: &mut DocumentDiffers, file: Option<&str>, old: &str, new: &str) {
    let (old, new): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    let Some(places) = other_lines(&old, &new) else { return found.note(file, TOO_MUCH) };
    if places.is_empty() {
        return found.note(file, "only the ends of its lines are others");
    }
    for (was, is) in places {
        let at = match (is.start, is.len()) {
            (0, 0) => "before line 1".into(),
            (before, 0) => format!("after line {before}"),
            (before, 1) => format!("line {}", before + 1),
            (before, _) => format!("lines {}-{}", before + 1, is.end),
        };
        let words = |lines: &[&str]| (!lines.is_empty()).then(|| lines.join("\n"));
        found.change(file, at, words(&old[was]).as_deref(), words(&new[is]).as_deref());
    }
}

fn pieces(found: &mut DocumentDiffers, file: Option<&str>, old: &Reading, new: &Reading) {
    let before = found.changes.len() + found.notes.len() + found.more;
    if new.card.kind == Some(Kind::Excel) {
        cells(found, file, &old.text, &new.text);
    } else {
        paragraphs(found, file, &old.text, &new.text);
    }
    if found.changes.len() + found.notes.len() + found.more == before {
        found.note(file, "its words are the same, and something else in the file changed, such as its look");
    }
}

/// A cell has its address, so it is compared with the one that had the same.
fn cells(found: &mut DocumentDiffers, file: Option<&str>, old: &[Piece], new: &[Piece]) {
    let mut before: HashMap<_, _> = old.iter().map(|piece| (&piece.place, &piece.content)).collect();
    let mut follow = Vec::new();
    for Piece { place, content } in new {
        let was = before.remove(place);
        if was == Some(content) {
            continue;
        }
        let only_result = |was: &&Content| match (was, content) {
            (Content::Formula { formula: was, .. }, Content::Formula { formula: is, .. }) => was == is,
            _ => false,
        };
        let (is, words) = (content.to_string(), was.map(ToString::to_string));
        if was.as_ref().is_some_and(only_result) {
            follow.push((place, words, is));
        } else {
            found.change(file, place.to_string(), words.as_deref(), Some(&is));
        }
    }
    for Piece { place, content } in old.iter().filter(|piece| before.contains_key(&piece.place)) {
        found.change(file, place.to_string(), Some(&content.to_string()), None);
    }
    for (place, was, is) in follow {
        found.change(file, place.to_string(), was.as_deref(), Some(&is));
    }
}

/// A new paragraph moves the numbers of all behind it, so these are compared by their words.
fn paragraphs(found: &mut DocumentDiffers, file: Option<&str>, old: &[Piece], new: &[Piece]) {
    let words =
        |pieces: &[Piece]| pieces.iter().map(|piece| piece.content.to_string()).collect::<Vec<String>>();
    let (before, after) = (words(old), words(new));
    let (was, is): (Vec<&str>, Vec<&str>) =
        (before.iter().map(String::as_str).collect(), after.iter().map(String::as_str).collect());
    let Some(places) = other_lines(&was, &is) else { return found.note(file, TOO_MUCH) };
    for (gone, came) in places {
        for number in 0..gone.len().max(came.len()) {
            let old = was[gone.clone()].get(number).copied();
            let (at, new) = match new[came.clone()].get(number) {
                Some(piece) => (piece.place.to_string(), is[came.clone()].get(number).copied()),
                None => match (new.get(came.end), new.last()) {
                    (Some(next), _) => (format!("before {}", next.place), None),
                    (None, Some(last)) => (format!("after {}", last.place), None),
                    (None, None) => ("the whole text".into(), None),
                },
            };
            found.change(file, at, old, new);
        }
    }
}
