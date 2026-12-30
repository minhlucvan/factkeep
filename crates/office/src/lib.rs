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
mod everything;
mod excel;
mod look;
mod package;
mod place;
mod powerpoint;
mod reading;
mod refusal;
mod relations;
mod room;
mod setting;
mod unseen;
mod word;
mod words;
mod xml;

pub use compare::compare;
pub use edit::{Changed, ChangedPlace, Difference, Edit, Suggestion};
pub use everything::every_text;
pub use factkeep_contract::{Cell, CellValue as Value};
pub use place::{Area, Place};
pub use reading::{Card, Content, Heading, Kind, OutsideLink, Piece, Reading, Sheet, Slide};
pub use refusal::Refusal;
pub use unseen::{Print, unseen, unsure};

use relations::File;
use room::{Room, Turn};

/// How many edits one change takes. Each looks at everything that a sheet closes.
const MOST_EDITS: usize = 200;

/// Reads the card and the text of a file.
///
/// As for all functions here that take the bytes of a file, only one large file and a few small ones are worked on at
/// one time in the whole program. The next one waits up to ten seconds, and is then refused with [`Refusal::Busy`]. So
/// call them where a thread may wait.
pub fn read(bytes: &[u8]) -> Result<Reading, Refusal> {
    read_in(bytes, &Room::new(&Turn::begin()?))
}

/// Reads a file, and what it takes to say later what changed in it beside its text: see [`unseen()`]. The second one is
/// missing if the file is too large for that.
pub fn read_with_print(bytes: &[u8]) -> Result<(Reading, Option<Print>), Refusal> {
    let turn = Turn::begin()?;
    let reading = read_in(bytes, &Room::new(&turn))?;
    match unseen::print(bytes, &turn) {
        Ok(print) => Ok((reading, Some(print))),
        Err(Refusal::Busy) => Err(Refusal::Busy),
        Err(_) => Ok((reading, None)),
    }
}

fn read_in(bytes: &[u8], room: &Room) -> Result<Reading, Refusal> {
    read_file(&File::open(bytes, room)?)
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
///
/// If the reason is [`Refusal::Busy`], it says nothing about the file: do not keep the card.
pub fn card(bytes: &[u8]) -> Card {
    let turn = match Turn::begin() {
        Ok(turn) => turn,
        Err(refusal) => return Card { unreadable: Some(refusal), ..Card::default() },
    };
    let room = Room::new(&turn);
    let file = match File::open(bytes, &room) {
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
    if edits.len() > MOST_EDITS {
        return Err(Refusal::Invalid(format!(
            "there are {} edits, and one change takes at most {MOST_EDITS}: make several changes",
            edits.len()
        )));
    }
    let turn = Turn::begin()?;
    let room = Room::new(&turn);
    let file = File::open(bytes, &room)?;
    if file.signed {
        return Err(Refusal::Signed);
    }
    let done = match file.kind {
        // The old text is counted by itself, so that a file which can be read can be changed too.
        Kind::Excel => setting::change(&file, read_in(bytes, &Room::new(&turn))?.text, edits)?,
        Kind::Word => word::Document::open(&file)?.change(&file, edits)?,
        Kind::PowerPoint => powerpoint::Show::open(&file)?.change(edits)?,
    };
    let bytes = file.package.with(&done.texts)?;
    drop(done.texts);
    read_back(&bytes, &done.expected, &turn)?;
    Ok(Changed { bytes, places: done.places, results_removed: done.results_removed, notes: done.notes })
}

/// Guards against our own mistakes: the new file must read exactly as it should.
fn read_back(bytes: &[u8], expected: &[Piece], turn: &Turn) -> Result<(), Refusal> {
    match read_in(bytes, &Room::new(turn)) {
        Ok(reading) if reading.text == expected => Ok(()),
        // It grew over a limit, or others came first. That is no mistake of ours.
        Err(why @ (Refusal::Busy | Refusal::TooLarge(_))) => Err(why),
        _ => Err(Refusal::ReadBack),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_reads_otherwise_is_never_given_back() {
        let bytes = include_bytes!("../tests/files/streamed.docx");
        let (mut text, turn) = (read(bytes).unwrap().text, Turn::begin().unwrap());
        assert_eq!(read_back(bytes, &text, &turn), Ok(()));
        assert_eq!(read_back(&bytes[1..], &text, &turn), Err(Refusal::ReadBack));
        text.pop();
        assert_eq!(read_back(bytes, &text, &turn), Err(Refusal::ReadBack));
    }
}
