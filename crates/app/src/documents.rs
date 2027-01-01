//! Reading a document in parts, and changing one part of it. It is the same for every kind of document, so that every
//! door gives the same answers.
//!
//! Nothing here stores anything. A change gives the new artifact and the new files, in which it found no new key. Whoever
//! asked for it keeps the files, and writes the artifact over the version that was read, and over no other one.

mod keys;
mod looked;
mod since;

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use factkeep_contract::{Artifact, Body, Bytes, Cell, CellBlock, DocumentEdit, DocumentPart, FileRef, Span};
use factkeep_core::{NoSuchPart, WordEdits, added_key, lines_of, near, nearly, sections, text_part, visible};
use factkeep_office as office;
use office::{Area, Place, Refusal};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::csv::{edited, to_csv};
pub use keys::{look_for_keys, look_for_new_keys, unseen_files};
pub use looked::{FileLine, LookAsk, look_at_file, searched_files, words_of_files};
pub use since::{DocumentDiffers, what_differs};

/// The most bytes of a card as JSON.
const MOST_CARD: usize = 2_000;
/// The most bytes of one part in one answer.
const MOST_TEXT: usize = 60_000;
/// The largest file that is opened here, and the most of all files that one change opens.
const MOST_BYTES: u64 = 64_000_000;
/// How many edits one change takes.
const MOST_EDITS: usize = 200;
/// How many letters of the old and the new words an answer shows.
const SHOWN: usize = 80;

/// Brings the bytes of a file, wherever they are kept.
pub type Bring<'a> = dyn FnMut(&Bytes) -> Result<Vec<u8>, String> + 'a;

/// What a document is and which parts it has, in at most 2 kB.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DocumentCard {
    /// What it is, such as `Excel` or `a folder of files`.
    pub what: String,
    /// Its parts, each with the words that ask for it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<CardPart>,
    /// How many more parts there are, for which the card has no room.
    #[serde(skip_serializing_if = "is_none")]
    pub more: usize,
    /// What a reader should know, such as that it holds macros.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

#[allow(clippy::trivially_copy_pass_by_ref, reason = "serde asks for it")]
fn is_none(count: &usize) -> bool {
    *count == 0
}

/// One line of a card.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CardPart {
    /// The file, in a folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The part, to be asked for with the same words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<DocumentPart>,
    /// What it is.
    pub says: String,
}

/// A part of a document.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PartText {
    /// The part that is given. It is smaller than the one that was asked for if the document ends before, or if that
    /// was too long.
    pub part: DocumentPart,
    /// What it says. The lines of a text are as they stand there. Cells and paragraphs have their address before them.
    pub text: String,
    /// What was asked for and had no room, to be asked for next.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rest: Vec<DocumentPart>,
    /// What a reader should know.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// A document after its edits. Nothing of it is stored yet.
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentChanged {
    /// The new version.
    pub artifact: Artifact,
    /// The files that it names and the old version did not. Keep them before the artifact.
    pub files: Vec<NewFile>,
    /// What each edit did, in the order of the edits.
    pub changes: Vec<DocumentChange>,
    /// What a person should know, such as a chart that keeps old numbers until Excel opens the file.
    pub notes: Vec<DocumentNote>,
}

/// What a person should know after a change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentNote {
    /// The file that it is about, in a folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The words.
    pub says: String,
}

/// The bytes of a file that is new.
#[derive(Clone, PartialEq, Eq)]
pub struct NewFile {
    /// Its SHA-256, as 64 lower case hex digits.
    pub sha256: String,
    /// What it holds.
    pub bytes: Vec<u8>,
}

impl fmt::Debug for NewFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({} bytes)", self.sha256, self.bytes.len())
    }
}

/// What one edit did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentChange {
    /// The file, in a folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Where, in the new version: `line 12`, `May!B7` or `paragraph 3`.
    pub at: String,
    /// What stood there, cut if it is long. `None` if the cell was empty.
    pub old: Option<String>,
    /// What stands there now, cut if it is long.
    pub new: Option<String>,
}

/// Why a document was not read or not changed. Nothing was written.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum DocumentError {
    /// It is in the trash.
    #[error("this document is in the trash: bring it back first")]
    Trashed,
    /// It is a folder, and no file was named.
    #[error("this document is a folder: name one of its files, such as {}", .0.join(", "))]
    WhichFile(Vec<String>),
    /// The folder has no such file.
    #[error("there is no file `{asked}` in this folder{}", meant(near))]
    NoFile {
        /// What was asked for.
        asked: String,
        /// Those that have almost this name.
        near: Vec<String>,
    },
    /// It is one document, and a file was named.
    #[error("this document is no folder, so it has no file `{0}`: leave `file` out")]
    NoFolder(String),
    /// It has no such part.
    #[error("{0}")]
    NoPart(String),
    /// It is a picture, a PDF or something else without words that can be read here.
    #[error("{0} cannot be read here or changed in parts: download it, and put it in again as a whole")]
    NoWords(String),
    /// It is data, and nobody could say that it is still good data after an edit of its words.
    #[error("{0} can be read here, but not changed in parts: put it in again as a whole")]
    OnlyRead(&'static str),
    /// Something in it looks like a key or a password. This is where, and never what.
    #[error(
        "{0} holds something that looks like a key or a password. Nothing was written: take that out, and say only \
         where it is kept"
    )]
    Key(String),
    /// A file has a name that only a file with keys or logins has.
    #[error("`{0}` has the name of a file for keys or logins. Nothing was written: leave that file out")]
    KeyFile(String),
    /// A table would be none after the edits.
    #[error(
        "this would be no table any more, such as a row with a cell too many or a quote that never ends: nothing was \
         written. Put a cell with a comma in \"…\""
    )]
    NoTable,
    /// One of the edits does not fit, so none was made.
    #[error("edit {number} of {of}: {problem}")]
    Edit {
        /// Which one, from 1.
        number: usize,
        /// How many there are.
        of: usize,
        /// Why, and what to do next.
        problem: String,
    },
    /// There are no edits, or too many.
    #[error("{0}")]
    Edits(String),
    /// The Office file was refused as a whole. If it is [`Refusal::Busy`], the same call can work in some seconds.
    #[error(transparent)]
    Office(#[from] Refusal),
    /// The bytes of a file did not come, or are not those that the document names.
    #[error("{0}")]
    Bytes(String),
}

impl DocumentError {
    /// Whether the same call can work in some seconds, because another file is being opened now.
    pub fn is_busy(&self) -> bool {
        matches!(self, Self::Office(Refusal::Busy))
    }
}

fn meant(near: &[String]) -> String {
    match near {
        [] => ": read the document without a part to see its files".into(),
        _ => format!(": did you mean {}?", near.join(" or ")),
    }
}

/// One document, or one file of a folder, as it can be read here.
enum Held {
    Text { what: &'static str, text: String, is_markdown: bool },
    Office(Vec<u8>),
    Other { what: &'static str, why: DocumentError },
}

/// What a document is and which parts it has. Without a file, the card of a folder has its files.
///
/// All three functions here read Office files, one large one at a time. So call them where a thread may wait.
pub fn document_card(
    artifact: &Artifact,
    file: Option<&str>,
    bring: &mut Bring<'_>,
) -> Result<DocumentCard, DocumentError> {
    if let (Body::Folder(files), None) = (&artifact.body, file) {
        let one = |(name, file): (&String, &FileRef)| CardPart {
            file: Some(name.clone()),
            part: None,
            says: size_in_words(file.size),
        };
        return Ok(small("a folder of files", files.iter().map(one).collect(), Vec::new()));
    }
    Ok(match open(artifact, file, bring)? {
        Held::Text { what, text, is_markdown } => small(what, parts_of_text(&text, is_markdown), Vec::new()),
        Held::Other { what, why } => small(what, Vec::new(), vec![why.to_string()]),
        Held::Office(bytes) => match office::read(&bytes) {
            Ok(reading) => card_of_office(&reading),
            // It says nothing about the file.
            Err(Refusal::Busy) => return Err(Refusal::Busy.into()),
            Err(why) => small("an Office file", Vec::new(), vec![why.to_string()]),
        },
    })
}

/// One part of a document, or as much of it as one answer holds.
pub fn document_part(
    artifact: &Artifact,
    file: Option<&str>,
    part: &DocumentPart,
    bring: &mut Bring<'_>,
) -> Result<PartText, DocumentError> {
    match open(artifact, file, bring)? {
        Held::Text { text, is_markdown, .. } => {
            let lines = text_part(&text, part, is_markdown).map_err(no_part)?;
            let pieces = (lines.first..).zip(lines.text.split_inclusive('\n').map(str::to_owned));
            Ok(as_much_as_fits(pieces.collect(), DocumentPart::Lines))
        }
        Held::Office(bytes) => part_of_office(&office::read(&bytes)?, part),
        Held::Other { why, .. } => Err(why),
    }
}

/// Makes all edits or none.
///
/// Edits of a text come one after the other, and each sees the words that the one before it left. Edits of an Office
/// file each look at the file as it was.
pub fn change_document(
    artifact: &Artifact,
    edits: &[DocumentEdit],
    bring: &mut Bring<'_>,
) -> Result<DocumentChanged, DocumentError> {
    let of = edits.len();
    if artifact.trashed {
        return Err(DocumentError::Trashed);
    }
    if of == 0 {
        return Err(DocumentError::Edits("there is no edit: say what to change".into()));
    }
    if of > MOST_EDITS {
        return Err(DocumentError::Edits(format!(
            "there are {of} edits, and one change takes at most {MOST_EDITS}: make several changes"
        )));
    }
    if matches!(artifact.body, Body::Json(_)) {
        return Err(DocumentError::OnlyRead("data in JSON"));
    }
    let wrong = |index: usize, problem: String| DocumentError::Edit { number: index + 1, of, problem };
    let mut by_file: BTreeMap<Option<&str>, Vec<usize>> = BTreeMap::new();
    for (index, edit) in edits.iter().enumerate() {
        let (DocumentEdit::Words { file, .. } | DocumentEdit::Cell { file, .. }) = edit;
        by_file.entry(file.as_deref()).or_default().push(index);
    }
    if let Body::Folder(files) = &artifact.body {
        // One that is too large by itself has its own refusal, and more changes would not help it.
        let sizes: Vec<u64> = by_file
            .keys()
            .filter_map(|name| Some(files.get((*name)?)?.size))
            .filter(|size| *size <= MOST_BYTES)
            .collect();
        let all: u64 = sizes.iter().sum();
        if all > MOST_BYTES {
            return Err(DocumentError::Edits(format!(
                "these edits are in {} files with {} together, and one change opens at most {}: make several changes",
                sizes.len(),
                size_in_words(all),
                size_in_words(MOST_BYTES)
            )));
        }
    }
    let mut done = DocumentChanged {
        artifact: artifact.clone(),
        files: Vec::new(),
        changes: Vec::new(),
        notes: Vec::new(),
    };
    let mut changes = BTreeMap::new();
    for (file, numbers) in by_file {
        let its: Vec<&DocumentEdit> = numbers.iter().filter_map(|index| edits.get(*index)).collect();
        let named = |index: usize, problem| wrong(numbers.get(index).copied().unwrap_or_default(), problem);
        let made = match open(artifact, file, bring)? {
            Held::Text { text, .. } => {
                let pairs = its
                    .iter()
                    .enumerate()
                    .map(|(index, edit)| words_of(edit).map_err(|problem| named(index, problem.into())));
                let pairs: Vec<(&str, &str)> = pairs.collect::<Result<_, _>>()?;
                let edited =
                    WordEdits::on(&text, &pairs).map_err(|(number, problem)| named(number - 1, problem))?;
                if let Some(line) = added_key(&text, &edited.text) {
                    return Err(keys::refusal(file.or(name_of(artifact)), Some(line)));
                }
                put_text(&mut done, file, &text, &edited)?;
                let one = |((old, new), line): (&(&str, &str), usize)| {
                    (format!("line {line}"), Some(cut(old)), Some(cut(new)))
                };
                pairs.iter().zip(edited.lines()).map(one).collect()
            }
            Held::Office(bytes) => {
                if let Some((index, problem)) =
                    its.iter().enumerate().find_map(|(index, edit)| Some((index, edit.problem()?)))
                {
                    return Err(named(index, problem));
                }
                change_office(&mut done, file, &bytes, &its, &named)?
            }
            Held::Other { why, .. } => return Err(why),
        };
        for (index, (at, old, new)) in numbers.into_iter().zip(made) {
            changes.insert(index, DocumentChange { file: file.map(str::to_owned), at, old, new });
        }
    }
    done.changes = changes.into_values().collect();
    Ok(done)
}

/// The name of a document that is one file.
fn name_of(artifact: &Artifact) -> Option<&str> {
    match &artifact.body {
        Body::File(file) => Some(&file.name),
        _ => None,
    }
}

/// Where an edit was made, and what stood and stands there.
type Did = (String, Option<String>, Option<String>);

/// The old and the new words of an edit of a text.
fn words_of(edit: &DocumentEdit) -> Result<(&str, &str), &'static str> {
    match edit {
        DocumentEdit::Words { slide: Some(_), .. } => Err("this is no presentation: leave `slide` out"),
        DocumentEdit::Words { old, new, .. } => Ok((old, new)),
        DocumentEdit::Cell { .. } => {
            Err("this is no workbook, so it has no such cell: send the `old` words and the `new` ones")
        }
    }
}

/// Puts the new text where the old one was.
fn put_text(
    done: &mut DocumentChanged,
    file: Option<&str>,
    old: &str,
    edited_words: &WordEdits,
) -> Result<(), DocumentError> {
    match &mut done.artifact.body {
        Body::Markdown(text) | Body::Html(text) => text.clone_from(&edited_words.text),
        Body::Table(table) => {
            *table = edited(edited_words, table, old).ok_or(DocumentError::NoTable)?;
        }
        Body::Json(_) => return Err(DocumentError::OnlyRead("data in JSON")),
        Body::Canvas(_) => return Err(DocumentError::OnlyRead("a canvas")),
        Body::File(_) | Body::Folder(_) => put_file(done, file, edited_words.text.clone().into_bytes()),
    }
    Ok(())
}

/// Names the new bytes where the old ones were.
fn put_file(done: &mut DocumentChanged, file: Option<&str>, bytes: Vec<u8>) {
    let (sha256, size) = (hash(&bytes), bytes.len() as u64);
    match (&mut done.artifact.body, file) {
        (Body::File(file), _) => file.bytes = Bytes::Outside { sha256: sha256.clone(), size },
        (Body::Folder(files), Some(name)) => {
            files.insert(name.to_owned(), FileRef { sha256: sha256.clone(), size });
        }
        _ => {}
    }
    done.files.push(NewFile { sha256, bytes });
}

fn change_office(
    done: &mut DocumentChanged,
    file: Option<&str>,
    bytes: &[u8],
    edits: &[&DocumentEdit],
    named: &dyn Fn(usize, String) -> DocumentError,
) -> Result<Vec<Did>, DocumentError> {
    let one = |edit: &&DocumentEdit| match *edit {
        DocumentEdit::Cell { cell: at, value, .. } => {
            office::Edit::Cell { sheet: at.sheet.clone(), cell: at.cell, value: value.clone() }
        }
        DocumentEdit::Words { slide: Some(slide), old, new, .. } => {
            office::Edit::SlideWords { slide: slide.get(), old: old.clone(), new: new.clone() }
        }
        DocumentEdit::Words { slide: None, old, new, .. } => {
            office::Edit::Words { old: old.clone(), new: new.clone(), suggest: None }
        }
    };
    let edits: Vec<office::Edit> = edits.iter().map(one).collect();
    let changed = office::change(bytes, &edits).map_err(|refusal| match refusal {
        Refusal::Edit { number, refusal } => named(number - 1, with_a_hint(bytes, *refusal)),
        // One edit alone comes without its number.
        Refusal::WrongKind(_)
        | Refusal::NoSheet { .. }
        | Refusal::NoSlide { .. }
        | Refusal::NotThere(_)
        | Refusal::NotOnce { .. }
        | Refusal::Belongs { .. }
        | Refusal::Invalid(_)
            if edits.len() == 1 =>
        {
            named(0, with_a_hint(bytes, refusal))
        }
        whole => DocumentError::Office(whole),
    })?;
    keys::no_key_added(file.or(name_of(&done.artifact)), bytes, &changed.bytes)?;
    put_file(done, file, changed.bytes);
    let mut notes = changed.notes;
    if changed.results_removed > 0 {
        notes.push(format!(
            "{} formulas have no result until Excel opens the file and calculates it",
            changed.results_removed
        ));
    }
    done.notes.extend(notes.into_iter().map(|says| DocumentNote { file: file.map(str::to_owned), says }));
    let one = |place: office::ChangedPlace| {
        let words = |content: Option<office::Content>| content.map(|content| cut(&content.to_string()));
        (place.place.to_string(), words(place.before), words(place.after))
    };
    Ok(changed.places.into_iter().map(one).collect())
}

/// The reason, and where almost the same words stand.
fn with_a_hint(bytes: &[u8], refusal: Refusal) -> String {
    let said = refusal.to_string();
    let Refusal::NotThere(words) = refusal else { return said };
    let Ok(reading) = office::read(bytes) else { return said };
    let lines: Vec<String> =
        reading.text.iter().map(|piece| piece.content.to_string().replace(['\n', '\r'], " ")).collect();
    let near = nearly(&lines.join("\n"), &words);
    match near.and_then(|(line, how)| Some((reading.text.get(line - 1)?, how))) {
        Some((piece, how)) => {
            format!("{said}. Almost the same words stand in {}, with other {how}", piece.place)
        }
        None => said,
    }
}

/// Whether the name is that of an Excel, Word or PowerPoint file. What is in it can still be something else.
pub fn is_office(name: &str) -> bool {
    let ending = name.rsplit_once('.').map(|(_, ending)| ending.to_ascii_lowercase()).unwrap_or_default();
    matches!(
        ending.as_str(),
        "xlsx"
            | "xlsm"
            | "xltx"
            | "xltm"
            | "xlsb"
            | "xls"
            | "docx"
            | "docm"
            | "dotx"
            | "dotm"
            | "doc"
            | "pptx"
            | "pptm"
            | "potx"
            | "potm"
            | "ppsx"
            | "ppsm"
            | "ppt"
    )
}

/// Finds the document or the file, and brings its bytes if it can be read here.
fn open(artifact: &Artifact, file: Option<&str>, bring: &mut Bring<'_>) -> Result<Held, DocumentError> {
    let text = |what, text: String, is_markdown| Ok(Held::Text { what, text, is_markdown });
    if let (false, Some(file)) = (matches!(artifact.body, Body::Folder(_)), file) {
        return Err(DocumentError::NoFolder(cut(file)));
    }
    let (name, bytes) = match &artifact.body {
        Body::Markdown(words) => return text("a page in Markdown", words.clone(), true),
        Body::Html(words) => return text("a page in HTML", words.clone(), false),
        Body::Table(table) => return text("a table, as CSV", to_csv(table), false),
        Body::Json(value) => return text("data in JSON", format!("{value:#}\n"), false),
        Body::Canvas(_) => return Err(DocumentError::NoWords("a canvas".into())),
        Body::File(_) | Body::Folder(_) => match named(artifact, file)? {
            Some(found) => found,
            None => return Err(DocumentError::NoPart("this document has no file".into())),
        },
    };
    let other = |what, why: String| Ok(Held::Other { what, why: DocumentError::NoWords(why) });
    if let Bytes::Outside { size, .. } = &bytes
        && *size > MOST_BYTES
    {
        let (has, most) = (size_in_words(*size), size_in_words(MOST_BYTES));
        return other(
            "a file",
            format!("{} is too large ({has}, and at most {most} are opened), so it", quoted(name)),
        );
    }
    let brought = bring(&bytes).map_err(DocumentError::Bytes)?;
    if let Bytes::Outside { sha256, size } = &bytes
        && (brought.len() as u64 != *size || hash(&brought) != *sha256)
    {
        return Err(DocumentError::Bytes(format!(
            "{} has other bytes than this document names: nothing was done. Put the file in again",
            quoted(name)
        )));
    }
    let ending = name.rsplit_once('.').map(|(_, ending)| ending.to_ascii_lowercase()).unwrap_or_default();
    if is_office(name) {
        return Ok(Held::Office(brought));
    }
    match text_of_file(name, brought) {
        Ok(words) => text("a text", words, matches!(ending.as_str(), "md" | "markdown")),
        Err(what) => other(what, quoted(name)),
    }
}

/// What a file is that has no words to read, as far as its name says it. An Office file is another matter.
pub fn no_text_by_name(name: &str) -> Option<&'static str> {
    let (_, ending) = name.rsplit_once('.')?;
    match ending.to_ascii_lowercase().as_str() {
        "pdf" => Some("a PDF"),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "avif" | "heic" | "bmp" | "tif" | "tiff" | "ico"
        | "emf" | "wmf" => Some("a picture"),
        _ => None,
    }
}

/// The words of a file that is no Office file, or what it is instead. A whole PDF can be good UTF-8, so this alone says
/// nothing.
pub fn text_of_file(name: &str, bytes: Vec<u8>) -> Result<String, &'static str> {
    if let Some(what) = no_text_by_name(name) {
        return Err(what);
    }
    if bytes.starts_with(b"%PDF-") {
        return Err("a PDF");
    }
    let no_sign = |sign: char| sign < ' ' && !"\t\n\r\u{c}".contains(sign);
    String::from_utf8(bytes).ok().filter(|words| !words.contains(no_sign)).ok_or("a file")
}

/// The name and the bytes of the file that is asked for. `None` if the document has no files.
fn named<'a>(artifact: &'a Artifact, file: Option<&str>) -> Result<Option<(&'a str, Bytes)>, DocumentError> {
    Ok(match &artifact.body {
        Body::File(file) => Some((file.name.as_str(), file.bytes.clone())),
        Body::Folder(files) => {
            let names = || files.keys().map(String::as_str);
            let asked =
                file.ok_or_else(|| DocumentError::WhichFile(names().take(5).map(quoted).collect()))?;
            let (name, FileRef { sha256, size }) = files.get_key_value(asked).ok_or_else(|| {
                DocumentError::NoFile { asked: cut(asked), near: meant_files(asked, names().collect()) }
            })?;
            Some((name.as_str(), Bytes::Outside { sha256: sha256.clone(), size: *size }))
        }
        _ => None,
    })
}

/// The files that somebody could mean: with the same name in another folder, or with almost this path.
fn meant_files(asked: &str, names: Vec<&str>) -> Vec<String> {
    let last = |path: &str| path.rsplit('/').next().unwrap_or_default().to_lowercase();
    let mut meant: Vec<&str> = names.iter().copied().filter(|name| last(name) == last(asked)).collect();
    if meant.is_empty() {
        meant = near(asked, names);
    }
    meant.into_iter().take(3).map(quoted).collect()
}

/// A name in a message. Nobody looks at the name of a file before it is kept, so it could break a line.
fn quoted(name: &str) -> String {
    format!("`{}`", visible(name))
}

/// A card with as many parts as it has room for.
fn small(what: impl Into<String>, all: Vec<CardPart>, mut notes: Vec<String>) -> DocumentCard {
    fn size(value: &impl Serialize) -> usize {
        serde_json::to_string(value).map_or(usize::MAX, |json| json.len())
    }
    notes.truncate(6);
    let notes: Vec<String> = notes.into_iter().map(|note| cut_at(&note, 240)).collect();
    let mut card = DocumentCard { what: what.into(), parts: Vec::new(), more: all.len(), notes };
    let mut room = MOST_CARD.saturating_sub(size(&card));
    for part in all {
        let takes = size(&part) + 1;
        if takes > room {
            break;
        }
        room -= takes;
        card.more -= 1;
        card.parts.push(part);
    }
    card
}

fn parts_of_text(text: &str, is_markdown: bool) -> Vec<CardPart> {
    let sections = if is_markdown { sections(text) } else { Vec::new() };
    let places = sections.iter().map(|one| (one.words.as_str(), one.first, one.last)).collect();
    whole_and_headings(lines_of(text), places, DocumentPart::Lines)
}

/// The lines of a card for a text of so many lines or paragraphs, and for each of its headings with its first and its
/// last one. The words of a heading ask for it only if no other heading has them.
fn whole_and_headings(
    of: usize,
    headings: Vec<(&str, usize, usize)>,
    part: fn(Span) -> DocumentPart,
) -> Vec<CardPart> {
    let mut how_often: HashMap<&str, usize> = HashMap::new();
    headings.iter().for_each(|(words, ..)| *how_often.entry(words).or_default() += 1);
    let whole = part(Span::counted(1, of));
    let whole = (of > 0).then(|| CardPart { file: None, part: Some(whole), says: "all of it".into() });
    let one = |(words, first, last): (&str, usize, usize)| {
        let place = part(Span::counted(first, last));
        let by_words = DocumentPart::Heading(words.to_owned());
        let reads_back = by_words.to_string().parse().is_ok_and(|part: DocumentPart| part == by_words);
        if how_often.get(words) == Some(&1) && reads_back {
            CardPart { file: None, says: place.to_string(), part: Some(by_words) }
        } else {
            CardPart { file: None, part: Some(place), says: format!("the heading `{}`", cut(words)) }
        }
    };
    whole.into_iter().chain(headings.into_iter().map(one)).collect()
}

fn card_of_office(reading: &office::Reading) -> DocumentCard {
    let card = &reading.card;
    let mut notes = Vec::new();
    let mut parts = Vec::new();
    let hidden = |is: bool| if is { ", hidden" } else { "" };
    match card.kind {
        Some(office::Kind::Excel) => {
            let used = used(reading);
            for sheet in &card.sheets {
                let cells = used.get(&*sheet.name).copied();
                let says = match (&cells, sheet.formulas) {
                    (None, _) => "empty".to_owned(),
                    (Some(_), 0) => format!("{} cells", sheet.filled),
                    (Some(_), formulas) => format!("{} cells, {formulas} of them formulas", sheet.filled),
                };
                let part = cells.or_else(|| Cell::new(1, 1).map(|first| CellBlock::new(first, first)));
                let part = part.map(|cells| DocumentPart::Cells { sheet: sheet.name.to_string(), cells });
                parts.push(CardPart { file: None, part, says: says + hidden(sheet.hidden) });
            }
        }
        Some(office::Kind::PowerPoint) => {
            for (number, slide) in (1..).zip(&card.slides) {
                let title = slide.title.as_deref().map_or("no title".to_owned(), cut);
                let part = Some(DocumentPart::Slides(Span::counted(number, number)));
                parts.push(CardPart { file: None, part, says: title + hidden(slide.hidden) });
            }
        }
        _ => {
            let last = paragraphs(reading);
            parts = whole_and_headings(last, headings(reading), DocumentPart::Paragraphs);
            if beside(reading).next().is_some() {
                notes.push("its headers, footers and notes come behind the last paragraph".into());
            }
        }
    }
    if card.macros {
        notes.push("it holds macros: they are never run, and a change leaves them as they are".into());
    }
    if card.signed {
        notes.push("it is signed, so it cannot be changed here".into());
    }
    if !card.not_read.is_empty() {
        notes.push(format!("not read here: {}", card.not_read.join(", ")));
    }
    if !card.outside_links.is_empty() {
        notes.push(format!("it points to {} places outside: no link is followed", card.outside_links.len()));
    }
    small(card.kind.map_or("an Office file".into(), |kind| kind.to_string()), parts, notes)
}

/// For each sheet the smallest block that holds all of its cells.
fn used(reading: &office::Reading) -> HashMap<&str, CellBlock> {
    let mut used: HashMap<&str, CellBlock> = HashMap::new();
    for piece in &reading.text {
        if let Place::Cell { sheet, cell } = &piece.place {
            let one = CellBlock::new(*cell, *cell);
            used.entry(sheet).and_modify(|all| *all = all.around(one)).or_insert(one);
        }
    }
    used
}

/// The number of a paragraph in the text itself.
fn in_body(place: &Place) -> Option<usize> {
    match place {
        Place::Paragraph { area: Area::Body, number } => Some(*number as usize),
        _ => None,
    }
}

/// The number of the last paragraph with words.
fn paragraphs(reading: &office::Reading) -> usize {
    reading.text.iter().filter_map(|piece| in_body(&piece.place)).max().unwrap_or_default()
}

/// Headers, footers and notes.
fn beside(reading: &office::Reading) -> impl Iterator<Item = &office::Piece> {
    reading.text.iter().filter(|piece| in_body(&piece.place).is_none())
}

/// The headings of a Word file, each with its first paragraph and the last one below it.
fn headings(reading: &office::Reading) -> Vec<(&str, usize, usize)> {
    let known = reading.card.headings.iter();
    let all: Vec<_> =
        known.filter_map(|one| Some((one.level, one.words.as_str(), in_body(&one.place)?))).collect();
    let last = paragraphs(reading);
    let mut found = Vec::with_capacity(all.len());
    // The numbers of those that have not ended yet.
    let mut open: Vec<usize> = Vec::new();
    for (index, (level, words, first)) in all.iter().enumerate() {
        while let Some(before) = open.pop_if(|before| all[*before].0 >= *level) {
            let before: &mut (&str, usize, usize) = &mut found[before];
            before.2 = first - 1;
        }
        open.push(index);
        found.push((*words, *first, last));
    }
    found
}

fn part_of_office(reading: &office::Reading, part: &DocumentPart) -> Result<PartText, DocumentError> {
    let card = &reading.card;
    let other = |has: &str| Err(DocumentError::NoPart(format!("this file has no `{part}`: ask for {has}")));
    match (card.kind, part) {
        (Some(office::Kind::Excel), DocumentPart::Cells { sheet, cells }) => {
            let Some(sheet) = card.sheets.iter().find(|known| *known.name == *sheet) else {
                let sheets = card.sheets.iter().map(|sheet| sheet.name.to_string()).collect();
                return Err(Refusal::NoSheet { sheet: cut(sheet), sheets }.into());
            };
            Ok(cells_of(reading, &sheet.name, *cells))
        }
        (Some(office::Kind::Excel), _) => {
            let sheet = card.sheets.first().map(|sheet| factkeep_contract::sheet_in_address(&sheet.name));
            other(&format!("cells, such as `{}!A1:C20`", sheet.unwrap_or("May".into())))
        }
        (Some(office::Kind::PowerPoint), DocumentPart::Slides(span)) => {
            let (first, of) = (span.first(), card.slides.len());
            if first as usize > of {
                return Err(Refusal::NoSlide { slide: first, slides: of }.into());
            }
            let mut slides: Vec<(usize, String)> = Vec::new();
            for piece in &reading.text {
                if let Place::Slide { slide, .. } = piece.place
                    && (first..=span.last()).contains(&slide)
                {
                    let said = format!("{}: {}\n", piece.place, piece.content);
                    match slides.last_mut().filter(|(number, _)| *number == slide as usize) {
                        Some((_, words)) => *words += &said,
                        None => slides.push((slide as usize, said)),
                    }
                }
            }
            if slides.is_empty() {
                let last = (span.last() as usize).min(of);
                return Ok(nothing(DocumentPart::Slides(Span::counted(first as usize, last))));
            }
            Ok(as_much_as_fits(slides, DocumentPart::Slides))
        }
        (Some(office::Kind::PowerPoint), _) => other("slides, such as `slide 2`"),
        (_, DocumentPart::Paragraphs(span)) => {
            paragraphs_of(reading, span.first() as usize, span.last() as usize)
        }
        (_, DocumentPart::Heading(asked)) => {
            let all = headings(reading);
            let places: Vec<_> = all.iter().filter(|(words, ..)| words == asked).collect();
            match *places.as_slice() {
                [&(_, first, last)] => paragraphs_of(reading, first, last),
                [] => {
                    let near = near(asked, all.iter().map(|(words, ..)| *words));
                    Err(no_part(NoSuchPart::NoHeading(
                        asked.clone(),
                        near.first().map(|&near| near.to_owned()),
                    )))
                }
                _ => {
                    let named: Vec<String> = places
                        .iter()
                        .take(5)
                        .map(|(_, first, last)| {
                            DocumentPart::Paragraphs(Span::counted(*first, *last)).to_string()
                        })
                        .collect();
                    Err(DocumentError::NoPart(format!(
                        "{} headings say `{}`: ask for one of {}",
                        places.len(),
                        cut(asked),
                        named.join(", ")
                    )))
                }
            }
        }
        _ => other("paragraphs, such as `paragraphs 1-20`, or for a heading"),
    }
}

fn paragraphs_of(reading: &office::Reading, first: usize, last: usize) -> Result<PartText, DocumentError> {
    let of = paragraphs(reading);
    if first > of.max(1) {
        return Err(DocumentError::NoPart(format!(
            "there is no paragraph {first}: the text has {of} paragraphs, counted from 1"
        )));
    }
    let say = |piece: &office::Piece| format!("{}: {}\n", piece.place, piece.content);
    let mut pieces: Vec<(usize, String)> = reading
        .text
        .iter()
        .filter_map(|piece| {
            let number = in_body(&piece.place).filter(|number| (first..=last).contains(number))?;
            Some((number, say(piece)))
        })
        .collect();
    // They have no address of their own, so they belong to the end.
    if last >= of {
        pieces.extend(beside(reading).map(|piece| (of.max(1), say(piece))));
    }
    if pieces.is_empty() {
        return Ok(nothing(DocumentPart::Paragraphs(Span::counted(first, last.min(of)))));
    }
    Ok(as_much_as_fits(pieces, DocumentPart::Paragraphs))
}

/// The cells of a block, a line for each row.
fn cells_of(reading: &office::Reading, sheet: &str, block: CellBlock) -> PartText {
    let part = |cells| DocumentPart::Cells { sheet: sheet.to_owned(), cells };
    let to = |column, row| Cell::new(column, row).unwrap_or(block.last());
    let mut given = PartText { part: part(block), text: String::new(), rest: Vec::new(), note: None };
    let cells = reading.text.iter().filter_map(|piece| match &piece.place {
        Place::Cell { sheet: of, cell } if **of == *sheet && block.holds(*cell) => {
            Some((*cell, &piece.content))
        }
        _ => None,
    });
    let mut row = 0;
    // The last cell that is given, and whether its row has others before it.
    let mut before: Option<Cell> = None;
    for (cell, content) in cells {
        let starts_row = cell.row() != row;
        // A line has one row, so a line in a cell is shown by a sign.
        let mut said =
            format!("{cell}: {}", content.to_string().replace("\r\n", "⏎").replace(['\n', '\r'], "⏎"));
        if said.len() > MOST_TEXT - 4 {
            said = cut_at_bytes(&said, MOST_TEXT - 8);
            given.note = Some(format!("{cell} is cut: download the file to see all of it"));
        }
        if given.text.len() + said.len() + 4 > MOST_TEXT {
            let last = before.unwrap_or(cell);
            let (left, right) = (block.first().column(), block.last().column());
            if starts_row {
                given.part = part(CellBlock::new(block.first(), to(right, last.row())));
                given.rest = vec![part(CellBlock::new(to(left, cell.row()), block.last()))];
                break;
            }
            // Whole rows are given if there is one. Else the row is parted.
            let whole = given.text.rfind('\n').map(|end| end + 1);
            if let Some(end) = whole {
                given.text.truncate(end);
                given.part = part(CellBlock::new(block.first(), to(right, row - 1)));
                given.rest = vec![part(CellBlock::new(to(left, row), block.last()))];
                return given;
            }
            given.part = part(CellBlock::new(to(left, row), last));
            given.rest = vec![part(CellBlock::new(cell, to(right, row)))];
            if row < block.last().row() {
                given.rest.push(part(CellBlock::new(to(left, row + 1), block.last())));
            }
            break;
        }
        given.text += match (starts_row, given.text.is_empty()) {
            (_, true) => "",
            (true, false) => "\n",
            (false, false) => " | ",
        };
        given.text += &said;
        row = cell.row();
        before = Some(cell);
    }
    if given.text.is_empty() {
        return nothing(given.part);
    }
    given.text.push('\n');
    given
}

/// The first pieces, as many as fit into one answer. Each has its number, and pieces with one number stay together if
/// they can.
fn as_much_as_fits(pieces: Vec<(usize, String)>, part: fn(Span) -> DocumentPart) -> PartText {
    let first = pieces.first().map_or(1, |(number, _)| *number);
    let last = pieces.last().map_or(first, |(number, _)| *number);
    let span = |first, last| part(Span::counted(first, last));
    let mut given = PartText { part: span(first, last), text: String::new(), rest: Vec::new(), note: None };
    let mut until = first;
    for (number, piece) in pieces {
        if given.text.len() + piece.len() > MOST_TEXT {
            if number == first || number == until {
                // Nothing has an address for the half of a line.
                let left = MOST_TEXT.saturating_sub(given.text.len());
                given.text += &cut_at_bytes(&piece, left);
                given.note =
                    Some(format!("{} is cut: download the file to see all of it", span(number, number)));
                until = number;
                if number < last {
                    given.rest = vec![span(number + 1, last)];
                }
            } else {
                given.rest = vec![span(number, last)];
            }
            given.part = span(first, until);
            return given;
        }
        given.text += &piece;
        until = number;
    }
    given
}

fn nothing(part: DocumentPart) -> PartText {
    PartText { part, text: String::new(), rest: Vec::new(), note: Some("nothing stands there".into()) }
}

fn no_part(problem: NoSuchPart) -> DocumentError {
    DocumentError::NoPart(problem.to_string())
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn size_in_words(size: u64) -> String {
    match size {
        0..1_000 => format!("{size} bytes"),
        1_000..1_000_000 => format!("{} kB", size.div_ceil(1_000)),
        _ => format!("{} MB", size.div_ceil(1_000_000)),
    }
}

fn cut(words: &str) -> String {
    cut_at(words, SHOWN)
}

fn cut_at(words: &str, most: usize) -> String {
    match words.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", &words[..end]),
        None => words.to_owned(),
    }
}

/// At most so many bytes of it, without half a letter.
fn cut_at_bytes(words: &str, most: usize) -> String {
    words[..words.floor_char_boundary(most)].to_owned()
}
