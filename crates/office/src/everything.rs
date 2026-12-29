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

/// Whose words belong into the line around them. Office splits a text over many of these.
const RUNS: &[&str] = &["t", "delText", "instrText", "delInstrText", "font", "span"];
/// What has a line of its own. `rPh` is a help for reading, and stands in the middle of the words that it is for.
const LINES: &[&str] = &["p", "si", "is", "text", "rPh", "div", "li"];
/// What a tracked change put in, and what it took out.
const PUT_IN: &[&str] = &["ins", "moveTo"];
const TAKEN_OUT: &[&str] = &["del", "moveFrom", "delText", "delInstrText"];

/// The words of a paragraph or of a row.
#[derive(Default)]
struct Line {
    now: String,
    /// The words before the tracked changes, if they were others.
    before: Option<String>,
    is_row: bool,
}

/// To which words of a line something belongs.
#[derive(Clone, Copy)]
enum Since {
    Always,
    New,
    Gone,
}

impl Line {
    fn push(&mut self, words: &str, since: Since) {
        if !matches!(since, Since::Always) && self.before.is_none() {
            self.before = Some(self.now.clone());
        }
        if !matches!(since, Since::Gone) {
            self.now += words;
        }
        if let (Some(before), Since::Always | Since::Gone) = (&mut self.before, since) {
            *before += words;
        }
    }

    fn each(&mut self) -> impl Iterator<Item = &mut String> {
        std::iter::once(&mut self.now).chain(self.before.as_mut())
    }

    /// Whether words that come now would grow together with a word.
    fn ends_in_a_word(&self) -> bool {
        [Some(&self.now), self.before.as_ref()]
            .into_iter()
            .flatten()
            .any(|words| words.ends_with(|sign: char| sign.is_ascii_alphanumeric()))
    }

    /// Ends the line. A paragraph in a row goes into the row.
    fn end(self, around: Option<&mut Line>, see: &mut dyn FnMut(&str)) {
        match around.filter(|around| around.is_row) {
            Some(row) => {
                match self.before {
                    None => row.push(&self.now, Since::Always),
                    Some(before) => {
                        row.push(&self.now, Since::New);
                        row.push(&before, Since::Gone);
                    }
                }
                row.push(" ", Since::Always);
            }
            None => {
                for words in [Some(self.now), self.before].into_iter().flatten() {
                    if !words.trim().is_empty() {
                        see(words.trim());
                    }
                }
            }
        }
    }
}

/// The sign that `<w:sym>` shows. Fonts for symbols have their signs at F000 and behind it.
fn symbol(code: &str) -> Option<char> {
    let code = u32::from_str_radix(code, 16).ok()?;
    char::from_u32(if (0xF000..0xF100).contains(&code) { code - 0xF000 } else { code })
}

/// Gives the words of a part as a reader sees them: the runs of a paragraph together, and a row of a table in one line.
/// If a tracked change is in it, the words before the change come too. What stands between the runs, such as a text
/// box, has lines of its own. What stands in attributes, such as the words for a picture, comes one by one.
fn lines(part: &str, text: &str, see: &mut dyn FnMut(&str)) -> Result<(), Refusal> {
    let mut reader = Reader::of_all(part, text);
    // For each open tag, whether it is a run.
    let mut open: Vec<bool> = Vec::new();
    // The lines that have not ended, each with how deep its tag stands. The first is for runs outside of all others.
    let mut lines = vec![(0, Line::default())];
    // How many tags are open whose words a tracked change put in, or took out.
    let (mut new, mut gone) = (0_usize, 0_usize);
    while let Some(event) = reader.next()? {
        let since = match (new, gone) {
            (_, 1..) => Since::Gone,
            (1.., 0) => Since::New,
            (0, 0) => Since::Always,
        };
        match event {
            Event::Aside(aside) => see(aside),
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
                open.push(RUNS.contains(&tag.name));
                // A table in a cell belongs to the row around it.
                let is_row = tag.name == "tr" && !lines.last().is_some_and(|(_, line)| line.is_row);
                if is_row || LINES.contains(&tag.name) {
                    lines.push((open.len(), Line { is_row, ..Line::default() }));
                }
                new += usize::from(PUT_IN.contains(&tag.name));
                gone += usize::from(TAKEN_OUT.contains(&tag.name));
                let sign = match tag.name {
                    "br" | "cr" => Some('\n'),
                    "noBreakHyphen" => Some('-'),
                    "sym" => tag.get("char").and_then(|code| symbol(&code)),
                    _ => None,
                };
                if let Some((_, line)) = lines.last_mut() {
                    if let Some(sign) = sign {
                        line.push(sign.encode_utf8(&mut [0; 4]), since);
                    }
                    // A tab parts two columns, as a cell does. In front of all words it is only a setting.
                    if matches!(tag.name, "tab" | "ptab") && line.each().any(|words| !words.is_empty()) {
                        line.push(" | ", since);
                    }
                }
            }
            Event::Text(words) => {
                if !open.last().is_some_and(|is_run| *is_run) {
                    // This is how the file is set, and nobody sees it.
                    if words.trim().is_empty() {
                        continue;
                    }
                    if lines.last().is_some_and(|(depth, _)| *depth != open.len()) {
                        lines.push((open.len(), Line::default()));
                    }
                }
                if let Some((_, line)) = lines.last_mut() {
                    // Behind another word, a key would not look like one.
                    if words.len() >= SHORTEST && line.ends_in_a_word() {
                        see(&words);
                    }
                    line.push(&words, since);
                }
            }
            Event::End(_, name, _) => {
                if let Some((_, line)) = lines.pop_if(|(depth, _)| *depth == open.len()) {
                    line.end(lines.last_mut().map(|(_, around)| around), see);
                }
                open.pop();
                new -= usize::from(PUT_IN.contains(&name));
                gone -= usize::from(TAKEN_OUT.contains(&name));
                if let ("tc" | "td" | "th", Some((_, row))) = (name, lines.last_mut())
                    && row.is_row
                {
                    for words in row.each() {
                        words.truncate(words.trim_end().len());
                        *words += " | ";
                    }
                }
            }
        }
    }
    for (_, line) in lines {
        line.end(None, see);
    }
    Ok(())
}
