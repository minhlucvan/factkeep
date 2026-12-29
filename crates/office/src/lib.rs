//! Reads an Excel, Word or PowerPoint file place by place, and changes one part of it.
//!
//! The real file stays the truth: a change replaces the bytes of one cell or of some words, and every other part of
//! the package is copied as it lies. What this crate does not fully understand, it refuses to change.
//!
//! It is pure: bytes in, and bytes or a [`Refusal`] out. It never runs a macro and never follows a link.
//!
//! ```no_run
//! use factkeep_office::{Edit, Value, change, read};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let bytes: Vec<u8> = Vec::new();
//! for piece in read(&bytes)?.text {
//!     println!("{}: {}", piece.place, piece.content); // May!B7: 440
//! }
//! let edit = Edit::Cell { sheet: "May".into(), cell: "B7".parse()?, value: Value::Number(443.0) };
//! let changed = change(&bytes, &[edit])?;
//! # let _ = changed.bytes;
//! # Ok(())
//! # }
//! ```
// Bytes from strangers must never bring the program down, so nothing here may index, cut or unwrap unchecked.
#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::string_slice,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod compare;
mod done;
mod edit;
mod excel;
mod look;
mod package;
mod place;
mod powerpoint;
mod reading;
mod refusal;
mod relations;
mod setting;
mod word;
mod words;
mod xml;

pub use compare::compare;
pub use edit::{Changed, ChangedPlace, Difference, Edit, Suggestion, Value};
pub use place::{Area, Cell, InvalidCell, Place};
pub use reading::{Card, Content, Heading, Kind, OutsideLink, Piece, Reading, Sheet, Slide};
pub use refusal::Refusal;

use relations::File;

/// Reads the card and the text of a file.
pub fn read(bytes: &[u8]) -> Result<Reading, Refusal> {
    read_file(&File::open(bytes)?)
}

fn read_file(file: &File) -> Result<Reading, Refusal> {
    let mut reading = match file.kind {
        Kind::Excel => excel::read(file)?,
        Kind::Word => word::Document::open(file)?.read(file),
        Kind::PowerPoint => powerpoint::Show::open(file)?.read(file),
    };
    reading.card = Card {
        kind: Some(file.kind),
        pieces: reading.text.len(),
        macros: file.macros,
        signed: file.signed,
        outside_links: file.outside_links()?,
        ..reading.card
    };
    Ok(reading)
}

/// Reads the card of a file. A file that cannot be read has a card too, which gives the reason.
pub fn card(bytes: &[u8]) -> Card {
    let file = match File::open(bytes) {
        Ok(file) => file,
        Err(refusal) => return Card { unreadable: Some(refusal), ..Card::default() },
    };
    read_file(&file).map(|reading| reading.card).unwrap_or_else(|refusal| Card {
        kind: Some(file.kind),
        macros: file.macros,
        signed: file.signed,
        unreadable: Some(refusal),
        ..Card::default()
    })
}

/// Does all edits or none. Each edit looks at the file as it was before the call.
///
/// Every part that the change does not need is copied as it lies. The new file is read again before it is returned, and
/// must hold exactly the old text with these changes.
pub fn change(bytes: &[u8], edits: &[Edit]) -> Result<Changed, Refusal> {
    if edits.is_empty() {
        return Err(Refusal::Invalid("there is no edit: say what to change".into()));
    }
    let file = File::open(bytes)?;
    if file.signed {
        return Err(Refusal::Signed);
    }
    let done = match file.kind {
        Kind::Excel => setting::change(&file, excel::read(&file)?.text, edits)?,
        Kind::Word => word::Document::open(&file)?.change(&file, edits)?,
        Kind::PowerPoint => powerpoint::Show::open(&file)?.change(edits)?,
    };
    let bytes = file.package.with(&done.texts)?;
    read_back(&bytes, &done.expected)?;
    Ok(Changed { bytes, places: done.places, results_removed: done.results_removed, notes: done.notes })
}

/// Guards against our own mistakes: the new file must read exactly as it should.
fn read_back(bytes: &[u8], expected: &[Piece]) -> Result<(), Refusal> {
    match read(bytes) {
        Ok(reading) if reading.text == expected => Ok(()),
        _ => Err(Refusal::ReadBack),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_reads_otherwise_is_never_given_back() {
        let bytes = include_bytes!("../tests/files/streamed.docx");
        let mut text = read(bytes).unwrap().text;
        assert_eq!(read_back(bytes, &text), Ok(()));
        assert_eq!(read_back(&bytes[1..], &text), Err(Refusal::ReadBack));
        text.pop();
        assert_eq!(read_back(bytes, &text), Err(Refusal::ReadBack));
    }
}
