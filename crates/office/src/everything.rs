//! Every text of a file, wherever it stands. It is for a program that looks for keys, and not for a person.

use crate::package::Package;
use crate::room::{Room, Turn};
use crate::xml::{Event, Reader};
use crate::{Kind, Place, Refusal};

/// Pictures, fonts, sounds and films. What they show is not looked at, as with a picture in a folder.
const SEEN_ONLY: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "bmp", "tif", "tiff", "emf", "wmf", "webp", "ico", "wdp", "odttf", "ttf",
    "fntdata", "mp3", "wav", "m4a", "wma", "mp4", "m4v", "mov", "avi", "wmv",
];
/// No key is shorter, with the word before it.
const SHORTEST: usize = 8;
/// A chart in Word has a workbook inside. Nothing that people make goes deeper.
const DEEPEST: usize = 1;

/// Gives every text of a file to `see`, line by line, and returns the names of the parts that it could not look into.
///
/// That includes comments, charts, hidden parts, words that a tracked change took out, and files inside of the file.
/// The cells of a row come in one line. A text can come twice. If a part is named here, or if the file is refused,
/// nobody can say that there is no key in it.
pub fn every_text(bytes: &[u8], see: &mut dyn FnMut(&str)) -> Result<Vec<String>, Refusal> {
    let turn = Turn::default();
    rows(bytes, &Room::new(&turn), see)?;
    let mut unseen = Vec::new();
    parts(bytes, &Room::new(&turn), 0, see, &mut unseen)?;
    Ok(unseen)
}

/// The rows of a workbook. Their words stand in a part of their own, so only a reader of cells can join them.
fn rows(bytes: &[u8], room: &Room, see: &mut dyn FnMut(&str)) -> Result<(), Refusal> {
    let reading = crate::read_in(bytes, room)?;
    if reading.card.kind != Some(Kind::Excel) {
        return Ok(());
    }
    let row = |place: &Place| match place {
        Place::Cell { sheet, cell } => Some((sheet.clone(), cell.row())),
        _ => None,
    };
    for cells in reading.text.chunk_by(|one, next| row(&one.place) == row(&next.place)) {
        let mut line = String::from("|");
        for cell in cells {
            line += &format!(" {} |", cell.content);
        }
        see(&line);
    }
    Ok(())
}

/// The texts of all parts, also of those that no reader here understands.
fn parts(
    bytes: &[u8],
    room: &Room,
    depth: usize,
    see: &mut dyn FnMut(&str),
    unseen: &mut Vec<String>,
) -> Result<(), Refusal> {
    let package = Package::open(bytes, room)?;
    for name in package.names() {
        let lower = name.to_ascii_lowercase();
        if SEEN_ONLY.contains(&lower.rsplit('.').next().unwrap_or_default())
            || lower.contains("/printersettings/")
        {
            continue;
        }
        let content = package.content(name)?;
        if content.starts_with(b"PK\x03\x04") && depth < DEEPEST {
            let mut inside = Vec::new();
            let looked =
                rows(&content, room, see).and_then(|()| parts(&content, room, depth + 1, see, &mut inside));
            match looked {
                Ok(()) => unseen.extend(inside.iter().map(|part| format!("{name}: {part}"))),
                Err(_) => unseen.push(name.to_owned()),
            }
        } else if let Some(text) = text(content) {
            if lines(name, &text, see).is_err() {
                // It is no good XML, as old drawings often are.
                see(&text);
            }
        } else {
            unseen.push(name.to_owned());
        }
    }
    Ok(())
}

/// The bytes as text, if they are text.
fn text(content: Vec<u8>) -> Option<String> {
    let wide = |two: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = content.chunks(2).filter_map(|pair| Some(two(pair.try_into().ok()?))).collect();
        String::from_utf16(&units).ok()
    };
    let text = match content.first_chunk() {
        Some([0xFF, 0xFE]) => wide(u16::from_le_bytes),
        Some([0xFE, 0xFF]) => wide(u16::from_be_bytes),
        _ => String::from_utf8(content).ok(),
    };
    text.filter(|text| !text.contains(|sign: char| sign < ' ' && !matches!(sign, '\t' | '\n' | '\r')))
}

/// Gives the words of a part as a reader sees them: the runs of a paragraph together, and a row of a table in one line.
/// What stands in attributes, such as the words for a picture, comes one by one.
fn lines(part: &str, text: &str, see: &mut dyn FnMut(&str)) -> Result<(), Refusal> {
    let mut reader = Reader::new(part, text)?;
    let mut line = String::new();
    let mut rows = 0;
    // How deep the last words stood.
    let mut words_at = 0;
    while let Some(event) = reader.next()? {
        let ends = match event {
            Event::Start(tag) => {
                for value in tag.attributes.iter().map(|attribute| attribute.value()) {
                    if value.len() >= SHORTEST {
                        see(&value);
                    }
                }
                match tag.name {
                    "tr" => rows += 1,
                    "tab" => line.push('\t'),
                    "noBreakHyphen" => line.push('-'),
                    _ => {}
                }
                matches!(tag.name, "br" | "cr")
            }
            Event::Text(words) => {
                line += &words;
                words_at = reader.depth();
                false
            }
            Event::End(_, name, _) => {
                let had_words = words_at == reader.depth() + 1;
                match name {
                    "tr" => {
                        rows -= 1;
                        rows == 0
                    }
                    "tc" => {
                        line.truncate(line.trim_end().len());
                        line += " | ";
                        false
                    }
                    "p" if rows > 0 => {
                        line.push(' ');
                        false
                    }
                    // Office splits words over many of these.
                    "t" | "delText" | "instrText" | "delInstrText" => false,
                    "p" | "si" | "is" | "text" => true,
                    _ => had_words,
                }
            }
        };
        if ends {
            words_at = 0;
            if !line.trim().is_empty() {
                see(line.trim());
            }
            line.clear();
        }
    }
    if !line.trim().is_empty() {
        see(line.trim());
    }
    Ok(())
}
