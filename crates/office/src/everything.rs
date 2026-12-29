//! Every text of a file, wherever it stands. It is for a program that looks for keys, and not for a person.

use crate::package::Package;
use crate::room::{Room, Turn};
use crate::xml::{Event, Reader, says_utf_8};
use crate::{Kind, Place, Refusal};

/// Pictures, fonts, sounds and films, if their first bytes are no text. What they show is not looked at, as with a
/// picture in a folder.
const SEEN_ONLY: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "bmp", "tif", "tiff", "emf", "wmf", "webp", "ico", "wdp", "odttf", "ttf",
    "fntdata", "mp3", "wav", "m4a", "wma", "mp4", "m4v", "mov", "avi", "wmv",
];
/// No key is shorter, with the word before it.
const SHORTEST: usize = 8;
/// The name of a tag that is shorter holds no key.
const LONG_NAME: usize = 16;
/// A chart in Word has a workbook inside. Nothing that people make goes deeper.
const DEEPEST: usize = 1;

/// Gives every text of a file to `see`, line by line, and returns the names of the parts that it could not look into.
///
/// That includes comments, charts, hidden parts, words that a tracked change took out, and files inside of the file.
/// The cells of a row come in one line. A text can come twice. If a part is named here, or if the file is refused,
/// nobody can say that there is no key in it. A part that is no good XML is given as it stands and named too, because
/// words that belong together could not be joined.
///
/// `see` must not call a function of this crate that takes the bytes of a file. It would wait for this call to end.
pub fn every_text(bytes: &[u8], see: &mut dyn FnMut(&str)) -> Result<Vec<String>, Refusal> {
    let turn = Turn::begin()?;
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
    for beside in package.beside() {
        see(&String::from_utf8_lossy(beside));
    }
    unseen.extend(package.odd_folders().map(str::to_owned));
    for name in package.names() {
        let lower = name.to_ascii_lowercase();
        let seen_only = SEEN_ONLY.contains(&lower.rsplit('.').next().unwrap_or_default())
            || lower.contains("/printersettings/");
        if seen_only && !may_be_text(&package.first_bytes(name)) {
            continue;
        }
        let content = package.content(name)?;
        if content.starts_with(b"PK\x03\x04") && depth < DEEPEST {
            let mut inside = Vec::new();
            let looked =
                rows(&content, room, see).and_then(|()| parts(&content, room, depth + 1, see, &mut inside));
            match looked {
                Err(Refusal::Busy) => return Err(Refusal::Busy),
                Ok(()) => unseen.extend(inside.iter().map(|part| format!("{name}: {part}"))),
                Err(_) => unseen.push(name.to_owned()),
            }
        } else if let Some(text) = text(content, room)? {
            if text.words.is_empty() {
                continue;
            }
            // Bytes that mean something else in the encoding that they name are only looked over.
            let is_clear = text.decoded || says_utf_8(&text.words);
            if !is_clear || lines(name, &text.words, see).is_err() {
                see(&text.words);
                unseen.push(name.to_owned());
            }
        } else {
            unseen.push(name.to_owned());
        }
    }
    Ok(())
}

/// Whether these first bytes could be those of a text or of an Office file, whatever their name says.
fn may_be_text(first: &[u8]) -> bool {
    if in_utf_16(first).is_some() || first.starts_with(b"PK\x03\x04") {
        return true;
    }
    let text = match std::str::from_utf8(first) {
        Ok(text) => text,
        // The last sign may go on behind these bytes.
        Err(why) if why.error_len().is_none() => first
            .get(..why.valid_up_to())
            .and_then(|first| std::str::from_utf8(first).ok())
            .unwrap_or_default(),
        Err(_) => return false,
    };
    !text.contains(no_text)
}

fn no_text(sign: char) -> bool {
    sign < ' ' && !matches!(sign, '\t' | '\n' | '\r')
}

/// How to read two bytes, if this begins as UTF-16 does: with its mark, or with `<`.
fn in_utf_16(content: &[u8]) -> Option<fn([u8; 2]) -> u16> {
    match content.first_chunk() {
        Some([0xFF, 0xFE] | [b'<', 0]) => Some(u16::from_le_bytes),
        Some([0xFE, 0xFF] | [0, b'<']) => Some(u16::from_be_bytes),
        _ => None,
    }
}

struct Text {
    words: String,
    /// It was written in UTF-16.
    decoded: bool,
}

/// The bytes as text, if they are text.
fn text(content: Vec<u8>, room: &Room) -> Result<Option<Text>, Refusal> {
    let two = in_utf_16(&content);
    let words = match two {
        Some(two) => {
            room.take(content.len() * 5 / 2)?;
            let (pairs, rest) = content.as_chunks();
            let units: Vec<u16> = pairs.iter().map(|pair| two(*pair)).collect();
            String::from_utf16(&units).ok().filter(|_| rest.is_empty())
        }
        None => String::from_utf8(content).ok(),
    };
    let words = words.filter(|words| !words.contains(no_text));
    let words = words.map(|words| words.strip_prefix('\u{FEFF}').map(str::to_owned).unwrap_or(words));
    Ok(words.map(|words| Text { words, decoded: two.is_some() }))
}

/// Gives the words of a part as a reader sees them: the runs of a paragraph together, and a row of a table in one line.
/// What stands in attributes, such as the words for a picture, comes one by one.
fn lines(part: &str, text: &str, see: &mut dyn FnMut(&str)) -> Result<(), Refusal> {
    let mut reader = Reader::of_all(part, text);
    let mut line = String::new();
    let mut rows = 0;
    // How deep the last words stood.
    let mut words_at = 0;
    while let Some(event) = reader.next()? {
        let ends = match event {
            Event::Aside(aside) => {
                see(aside);
                false
            }
            Event::Start(tag) => {
                let mut see_name = |name: &str| {
                    if name.len() >= LONG_NAME {
                        see(name);
                    }
                };
                see_name(tag.prefix);
                see_name(tag.name);
                tag.attributes.iter().for_each(|attribute| see_name(attribute.name));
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
