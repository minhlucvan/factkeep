//! The ZIP package that an Office file is.
//!
//! Two programs that read one package in two ways are the danger here. So the list of parts and the parts themselves
//! must tell the same, lie one behind the other, and use only what Office uses. Everything else is refused.

use std::collections::{BTreeMap, HashMap};
use std::hash::Hasher;
use std::ops::Range;

use miniz_oxide::deflate::compress_to_vec;
use miniz_oxide::inflate::TINFLStatus;
use miniz_oxide::inflate::core::inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF;
use miniz_oxide::inflate::core::{DecompressorOxide, decompress};

use crate::Refusal;
use crate::room::Room;

const MB: usize = 1 << 20;
/// The largest file. Whoever calls holds it whole, and a change makes a second one.
const LARGEST: usize = 64 * MB;
/// What all parts may say that they unpack to. Pictures and films count too, and are never unpacked.
const LARGEST_UNPACKED: usize = 256 * MB;
const MOST_PARTS: usize = 10_000;
/// How many times smaller packing may make a part, once it is larger than 1 MB.
const MOST_PACKED: usize = 200;

/// Enough bytes to tell a picture from a text.
const FIRST: usize = 64;
/// How far back packed bytes can point. It must be this number.
const WINDOW: usize = 32 << 10;

const STORED: usize = 0;
const DEFLATED: usize = 8;
/// How hard to pack, from 0 to 10. 6 is what most programs use.
const LEVEL: u8 = 6;

struct Part<'a> {
    name: &'a str,
    /// Its line in the list.
    line: Range<usize>,
    /// Everything about it before the list: its head, its bytes and what may follow them.
    whole: Range<usize>,
    head: usize,
    packed: Range<usize>,
    method: usize,
    crc: u32,
    size: usize,
}

pub struct Package<'a> {
    bytes: &'a [u8],
    /// Counts what is kept of it.
    pub room: &'a Room<'a>,
    parts: Vec<Part<'a>>,
    /// Names in lower case, because Office does not tell `A.xml` from `a.xml`.
    by_name: HashMap<String, usize>,
    /// The end of the list, where the last record begins.
    list_end: usize,
}

fn broken(problem: impl Into<String>) -> Refusal {
    Refusal::Broken { at: "package".into(), problem: problem.into() }
}

fn two(bytes: &[u8], at: usize) -> Result<usize, Refusal> {
    let found =
        bytes.get(at..).and_then(|rest| rest.first_chunk()).ok_or_else(|| broken("it ends too early"))?;
    Ok(usize::from(u16::from_le_bytes(*found)))
}

fn four(bytes: &[u8], at: usize) -> Result<usize, Refusal> {
    let found =
        bytes.get(at..).and_then(|rest| rest.first_chunk()).ok_or_else(|| broken("it ends too early"))?;
    usize::try_from(u32::from_le_bytes(*found)).map_err(|_| broken("a number is too large"))
}

fn begins(bytes: &[u8], at: usize, with: &[u8]) -> bool {
    bytes.get(at..).is_some_and(|rest| rest.starts_with(with))
}

/// Tells an old Office file from a locked one. Both are a small file system with names in UTF-16.
fn old_file(bytes: &[u8]) -> Refusal {
    let has = |name: &str| {
        let name: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
        bytes.windows(name.len()).any(|found| found == name)
    };
    if has("EncryptedPackage") {
        Refusal::Locked
    } else if has("WordDocument") {
        Refusal::Old(".doc", ".docx")
    } else if has("PowerPoint Document") {
        Refusal::Old(".ppt", ".pptx")
    } else if has("Workbook") {
        Refusal::Old(".xls", ".xlsx")
    } else {
        Refusal::NotOffice
    }
}

/// Why this must not be the name of a part.
fn wrong_name(name: &str) -> bool {
    let name = name.strip_suffix('/').unwrap_or(name);
    name.chars().any(|sign| sign.is_control() || matches!(sign, '\\' | ':'))
        || name.split('/').any(|step| matches!(step, "" | "." | ".."))
}

impl<'a> Package<'a> {
    pub fn open(bytes: &'a [u8], room: &'a Room<'a>) -> Result<Self, Refusal> {
        let old = bytes.starts_with(b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1");
        if !old && !bytes.starts_with(b"PK\x03\x04") {
            return Err(Refusal::NotOffice);
        }
        if bytes.len() > LARGEST {
            return Err(Refusal::TooLarge("it has more than 64 MB".into()));
        }
        if old {
            return Err(old_file(bytes));
        }
        let end = last_record(bytes)?;
        let (count, list_size, list) =
            (two(bytes, end + 10)?, four(bytes, end + 12)?, four(bytes, end + 16)?);
        if two(bytes, end + 4)? != 0 || two(bytes, end + 6)? != 0 || two(bytes, end + 8)? != count {
            return Err(broken("it is split over several files"));
        }
        if count == 0xFFFF || list_size == 0xFFFF_FFFF || list == 0xFFFF_FFFF {
            return Err(broken("it uses the form for very large files (ZIP64)"));
        }
        if count > MOST_PARTS {
            return Err(Refusal::TooLarge("it has more than 10,000 parts".into()));
        }
        if list.checked_add(list_size) != Some(end) {
            return Err(broken("the list of parts does not end where it should"));
        }
        let mut package =
            Self { bytes, room, parts: Vec::with_capacity(count), by_name: HashMap::new(), list_end: end };
        let mut at = list;
        for _ in 0..count {
            at = package.add(at, end)?;
        }
        if at != end {
            return Err(broken("the list of parts has more than it says"));
        }
        package.check_parts(list)?;
        Ok(package)
    }

    /// Reads one line of the list, and gives where the next one begins.
    fn add(&mut self, at: usize, end: usize) -> Result<usize, Refusal> {
        let bytes = self.bytes;
        if !begins(bytes, at, b"PK\x01\x02") {
            return Err(broken("the list of parts is damaged"));
        }
        let (flags, method) = (two(bytes, at + 8)?, two(bytes, at + 10)?);
        let (packed, size) = (four(bytes, at + 20)?, four(bytes, at + 24)?);
        let (name, extra, remark) = (two(bytes, at + 28)?, two(bytes, at + 30)?, two(bytes, at + 32)?);
        let head = four(bytes, at + 42)?;
        let next = at + 46 + name + extra + remark;
        if next > end {
            return Err(broken("the list of parts is damaged"));
        }
        let name = bytes.get(at + 46..at + 46 + name).and_then(|name| std::str::from_utf8(name).ok());
        let name = name.ok_or_else(|| broken("the name of a part is not written in UTF-8"))?;
        if wrong_name(name) {
            return Err(broken(format!("`{}` is no safe name for a part", name.escape_debug())));
        }
        if flags & 1 != 0 {
            return Err(Refusal::Locked);
        }
        if method != STORED && method != DEFLATED {
            return Err(broken(format!("`{name}` is packed in a way that Office does not use")));
        }
        if [packed, size, head].contains(&0xFFFF_FFFF) {
            return Err(broken("it uses the form for very large files (ZIP64)"));
        }
        let crc = four(bytes, at + 16)? as u32;
        if self.by_name.insert(name.to_ascii_lowercase(), self.parts.len()).is_some() {
            return Err(broken(format!("the part `{name}` is there twice")));
        }
        self.parts.push(Part {
            name,
            line: at..next,
            whole: head..head,
            head,
            packed: 0..packed,
            method,
            crc,
            size,
        });
        Ok(next)
    }

    /// Checks that the parts lie one behind the other up to the list, and are what the list says.
    fn check_parts(&mut self, list: usize) -> Result<(), Refusal> {
        let mut order: Vec<usize> = (0..self.parts.len()).collect();
        order.sort_by_key(|index| self.parts.get(*index).map(|part| part.head));
        let heads: Vec<usize> = order.iter().filter_map(|index| Some(self.parts.get(*index)?.head)).collect();
        if heads.first().is_some_and(|first| *first != 0) {
            return Err(broken("something stands before the first part"));
        }
        // The limits first, so that a file which only says that it is large is refused for that.
        if self.parts.iter().map(|part| part.size).sum::<usize>() > LARGEST_UNPACKED {
            return Err(Refusal::TooLarge("it unpacks to more than 256 MB".into()));
        }
        for (nth, index) in order.iter().enumerate() {
            let end = heads.get(nth + 1).copied().unwrap_or(list);
            let Some(part) = self.parts.get_mut(*index) else { continue };
            check_part(self.bytes, part, end)?;
            if part.size > MB && part.size / MOST_PACKED > part.packed.len() {
                return Err(Refusal::TooLarge(format!(
                    "`{}` is packed more than 200 times smaller",
                    part.name
                )));
            }
        }
        Ok(())
    }

    /// The names of all parts, in the order of the list. Folders are left out.
    pub fn names(&self) -> impl Iterator<Item = &'a str> {
        self.parts.iter().map(|part| part.name).filter(|name| !name.ends_with('/'))
    }

    pub fn has(&self, name: &str) -> bool {
        self.by_name.contains_key(&name.to_ascii_lowercase())
    }

    /// The names that end like a folder and have bytes all the same.
    pub fn odd_folders(&self) -> impl Iterator<Item = &'a str> {
        self.parts.iter().filter(|part| part.name.ends_with('/') && part.size > 0).map(|part| part.name)
    }

    /// What stands beside the parts: all names, the fields that programs add, and remarks.
    pub fn beside(&self) -> impl Iterator<Item = &'a [u8]> {
        let bytes = self.bytes;
        let of_parts = self
            .parts
            .iter()
            .flat_map(move |part| [part.line.start + 46..part.line.end, part.head + 30..part.packed.start]);
        of_parts.chain(std::iter::once(self.list_end + 22..bytes.len())).filter_map(move |at| bytes.get(at))
    }

    /// The first bytes of a part, to see what it is. They are few, so nothing is counted.
    pub fn first_bytes(&self, name: &str) -> Vec<u8> {
        let part = self.by_name.get(&name.to_ascii_lowercase()).and_then(|index| self.parts.get(*index));
        let Some(part) = part else { return Vec::new() };
        let packed = self.bytes.get(part.packed.clone()).unwrap_or_default();
        if part.method == STORED {
            return packed.get(..FIRST).unwrap_or(packed).to_vec();
        }
        let mut out = vec![0; FIRST.min(part.size)];
        let flags = TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF;
        let (_, _, written) = decompress(&mut DecompressorOxide::new(), packed, &mut out, 0, flags);
        out.truncate(written);
        out
    }

    /// Gives the unpacked bytes of a part to a sum, a window at a time, so that a film takes no memory. A part that
    /// cannot be unpacked gives what it can, and then its packed bytes.
    pub fn feed(&self, name: &str, into: &mut impl Hasher) {
        let part = self.by_name.get(&name.to_ascii_lowercase()).and_then(|index| self.parts.get(*index));
        let Some(part) = part else { return };
        let packed = self.bytes.get(part.packed.clone()).unwrap_or_default();
        if part.method == STORED {
            packed.chunks(WINDOW).for_each(|window| into.write(window));
            return;
        }
        let (mut state, mut window) = (DecompressorOxide::new(), vec![0_u8; WINDOW]);
        let (mut read, mut all) = (0, 0);
        loop {
            let rest = packed.get(read..).unwrap_or_default();
            // Each time but the last it fills the whole window, so the sum does not depend on the packing.
            let (status, used, written) = decompress(&mut state, rest, &mut window, 0, 0);
            read += used;
            all += written;
            match window.get(..written) {
                Some(window) if !window.is_empty() => into.write(window),
                _ => {}
            }
            match status {
                TINFLStatus::HasMoreOutput if all <= part.size => {}
                TINFLStatus::Done if all == part.size => return,
                _ => return into.write(packed),
            }
        }
    }

    /// The unpacked bytes of a part.
    pub fn content(&self, name: &str) -> Result<Vec<u8>, Refusal> {
        let broken = |problem: &str| Refusal::Broken { at: name.to_owned(), problem: problem.to_owned() };
        let index = self.by_name.get(&name.to_ascii_lowercase());
        let part =
            index.and_then(|index| self.parts.get(*index)).ok_or_else(|| broken("this part is missing"))?;
        self.room.take(part.size)?;
        let packed = self.bytes.get(part.packed.clone()).unwrap_or_default();
        let content = match part.method {
            STORED => packed.to_vec(),
            _ => unpacked(packed, part.size).ok_or_else(|| broken("it cannot be unpacked"))?,
        };
        if content.len() != part.size || crc(&content) != part.crc {
            return Err(broken("its sum is wrong, so it was damaged on the way"));
        }
        Ok(content)
    }

    /// The text of an XML part.
    pub fn text(&self, name: &str) -> Result<String, Refusal> {
        let text = String::from_utf8(self.content(name)?).map_err(|_| Refusal::Broken {
            at: name.to_owned(),
            problem: "it is not written in UTF-8".into(),
        })?;
        Ok(text.strip_prefix('\u{FEFF}').map(str::to_owned).unwrap_or(text))
    }

    /// The package with new texts for some parts. All other parts are copied as they lie.
    pub fn with(&self, texts: &BTreeMap<String, String>) -> Result<Vec<u8>, Refusal> {
        let texts: HashMap<String, &String> =
            texts.iter().map(|(name, text)| (name.to_ascii_lowercase(), text)).collect();
        let copy = |at: Range<usize>| self.bytes.get(at).ok_or_else(|| broken("it ends too early"));
        let mut order: Vec<&Part> = self.parts.iter().collect();
        order.sort_by_key(|part| part.head);
        let mut out = Vec::with_capacity(self.bytes.len());
        let mut moved: HashMap<&str, (usize, Option<Vec<u8>>)> = HashMap::new();
        for part in order {
            let head = out.len();
            let Some(text) = texts.get(&part.name.to_ascii_lowercase()) else {
                out.extend(copy(part.whole.clone())?);
                moved.insert(part.name, (head, None));
                continue;
            };
            let packed = if part.method == STORED {
                text.as_bytes().to_vec()
            } else {
                compress_to_vec(text.as_bytes(), LEVEL)
            };
            let mut sizes = Vec::with_capacity(12);
            for number in [crc(text.as_bytes()), small(packed.len())?, small(text.len())?] {
                sizes.extend(number.to_le_bytes());
            }
            out.extend(copy(part.head..part.head + 14)?);
            // Its sizes stand in the head from now on, not behind the bytes.
            if let Some(flags) = out.get_mut(head + 6) {
                *flags &= !8;
            }
            out.extend(&sizes);
            out.extend(small_name(part.name)?);
            // The free room that Excel leaves for itself is not kept.
            out.extend([0, 0]);
            out.extend(part.name.as_bytes());
            out.extend(packed);
            moved.insert(part.name, (head, Some(sizes)));
        }
        let list = out.len();
        for part in &self.parts {
            let at = out.len();
            out.extend(copy(part.line.clone())?);
            let Some((head, sizes)) = moved.get(part.name) else { continue };
            if let Some(sizes) = sizes {
                if let Some(flags) = out.get_mut(at + 8) {
                    *flags &= !8;
                }
                if let Some(slot) = out.get_mut(at + 16..at + 28) {
                    slot.copy_from_slice(sizes);
                }
            }
            if let Some(slot) = out.get_mut(at + 42..at + 46) {
                slot.copy_from_slice(&small(*head)?.to_le_bytes());
            }
        }
        let (size, at) = (out.len() - list, out.len());
        out.extend(copy(self.list_end..self.bytes.len())?);
        if let Some(slot) = out.get_mut(at + 12..at + 16) {
            slot.copy_from_slice(&small(size)?.to_le_bytes());
        }
        if let Some(slot) = out.get_mut(at + 16..at + 20) {
            slot.copy_from_slice(&small(list)?.to_le_bytes());
        }
        Ok(out)
    }
}

/// Where the last record begins. It must reach exactly to the end of the file.
fn last_record(bytes: &[u8]) -> Result<usize, Refusal> {
    let latest = bytes.len().saturating_sub(22);
    let earliest = latest.saturating_sub(0xFFFF);
    (earliest..=latest)
        .rev()
        .find(|at| {
            begins(bytes, *at, b"PK\x05\x06")
                && two(bytes, at + 20).is_ok_and(|remark| at + 22 + remark == bytes.len())
        })
        .ok_or_else(|| broken("its end is missing"))
}

fn check_part(bytes: &[u8], part: &mut Part, end: usize) -> Result<(), Refusal> {
    let differs = || broken(format!("the part `{}` is not what the list of parts says", part.name));
    let at = part.head;
    if !begins(bytes, at, b"PK\x03\x04") {
        return Err(differs());
    }
    let (flags, method) = (two(bytes, at + 6)?, two(bytes, at + 8)?);
    let start = at + 30 + two(bytes, at + 26)? + two(bytes, at + 28)?;
    let packed = start..start + part.packed.len();
    let same_name = two(bytes, at + 26)? == part.name.len() && begins(bytes, at + 30, part.name.as_bytes());
    if flags & 1 != 0 {
        return Err(Refusal::Locked);
    }
    if !same_name || method != part.method || packed.end > end {
        return Err(differs());
    }
    // A program that writes in one go puts the sizes behind the bytes, in 12 to 24 more bytes.
    let behind = end - packed.end;
    let fits = if flags & 8 != 0 {
        matches!(behind, 12 | 16 | 20 | 24)
    } else {
        behind == 0
            && four(bytes, at + 14)? == part.crc as usize
            && four(bytes, at + 18)? == packed.len()
            && four(bytes, at + 22)? == part.size
    };
    if !fits || (method == STORED && packed.len() != part.size) {
        return Err(differs());
    }
    part.whole = at..end;
    part.packed = packed;
    Ok(())
}

fn small(number: usize) -> Result<u32, Refusal> {
    let largest = || Refusal::TooLarge("the changed file has more than 64 MB".into());
    u32::try_from(number).ok().filter(|number| *number as usize <= LARGEST).ok_or_else(largest)
}

fn small_name(name: &str) -> Result<[u8; 2], Refusal> {
    u16::try_from(name.len()).map(u16::to_le_bytes).map_err(|_| broken("the name of a part is too long"))
}

/// Unpacks DEFLATE. The room is as large as the part says, and nothing is written past it. `None` if the bytes do not
/// fill it exactly, or if something stands behind their end.
fn unpacked(packed: &[u8], size: usize) -> Option<Vec<u8>> {
    let mut out = vec![0; size];
    let flags = TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF;
    let (status, read, written) = decompress(&mut DecompressorOxide::new(), packed, &mut out, 0, flags);
    (status == TINFLStatus::Done && read == packed.len() && written == size).then_some(out)
}

const CRC: [u32; 256] = {
    let mut table = [0; 256];
    let mut at = 0;
    while at < 256 {
        let mut sum = at as u32;
        let mut bit = 0;
        while bit < 8 {
            sum = (sum >> 1) ^ (0xEDB8_8320 & (sum & 1).wrapping_neg());
            bit += 1;
        }
        #[allow(
            clippy::indexing_slicing,
            reason = "the loop ends at the length, and it runs when this is compiled"
        )]
        {
            table[at] = sum;
        }
        at += 1;
    }
    table
};

fn crc(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0, |sum: u32, byte| {
        let at = usize::from(sum as u8 ^ byte);
        (sum >> 8) ^ CRC.get(at).copied().unwrap_or_default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_bytes_must_fill_the_room_and_end_there() {
        // One stored block of three bytes. Its first byte says whether it is the last one.
        let last = [1, 3, 0, 0xFC, 0xFF, b'T', b'e', b'a'];
        let not_last = [0, 3, 0, 0xFC, 0xFF, b'T', b'e', b'a'];
        assert_eq!(unpacked(&last, 3).unwrap(), b"Tea");
        assert_eq!(unpacked(&last, 2), None);
        assert_eq!(unpacked(&last, 4), None);
        assert_eq!(unpacked(&not_last, 3), None);
        assert_eq!(unpacked(&[&last[..], b"x"].concat(), 3), None);
    }

    #[test]
    fn the_sum_is_the_one_of_zip() {
        assert_eq!(crc(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn a_name_must_stay_inside() {
        for name in ["a", "a/b.xml", "[Content_Types].xml", "a/", "ä/ö", "a..b"] {
            assert!(!wrong_name(name), "{name}");
        }
        for name in ["", "/", "/a", "a//b", "..", "a/..", "./a", "a\\b", "c:a", "a\n"] {
            assert!(wrong_name(name), "{name}");
        }
    }
}
