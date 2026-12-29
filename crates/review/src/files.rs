use std::fs;
use std::io::{self, Read as _};
use std::path::PathBuf;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use factkeep_contract::{Bytes, File, document_type};
use sha2::{Digest as _, Sha256};

use crate::Refusal;
use crate::seal::to_hex;

/// How the page shows a file.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Show {
    /// As an image, which cannot act.
    Image,
    /// In the closed frame, because SVG can hold scripts.
    Frame,
    /// Only as a download.
    Nothing,
}

const IMAGES: &[&str] = &["image/png", "image/jpeg", "image/gif", "image/webp"];
pub const SVG: &str = "image/svg+xml";
/// The largest file that is read at once.
const LARGEST: u64 = 200 << 20;
/// Bytes that a browser never tries to show.
pub const PLAIN: &str = "application/octet-stream";

pub fn show(file: &File) -> Show {
    match file.media.as_str() {
        SVG => Show::Frame,
        media if IMAGES.contains(&media) => Show::Image,
        _ => Show::Nothing,
    }
}

/// Whether it is a picture that a page can show. A drawing of SVG can hold a program, and is none.
#[must_use]
pub fn is_picture(file: &File) -> bool {
    matches!(show(file), Show::Image)
}

/// The type to send a file as: one from our own list, never the text in the record.
pub fn media(file: &File) -> &'static str {
    let documents = ["a.xlsx", "a.docx", "a.pptx", "a.pdf"].into_iter().filter_map(document_type);
    let known = IMAGES.iter().copied().chain(documents).find(|media| *media == file.media);
    // One from before says only that it is a file, and then its name says more.
    let is_plain = [PLAIN, "text/plain"].contains(&file.media.as_str());
    known.or_else(|| document_type(&file.name).filter(|_| is_plain)).unwrap_or(PLAIN)
}

pub fn size(file: &File) -> u64 {
    match &file.bytes {
        Bytes::Base64(text) => (text.trim_end_matches('=').len() * 3 / 4) as u64,
        Bytes::Outside { size, .. } => *size,
    }
}

/// Reads the bytes under a SHA-256, which is always 64 lower case hex digits. The number is the size they should have.
/// `None` means that they are not there, and [`io::ErrorKind::InvalidData`] that something else is.
pub type ReadFile = Box<dyn Fn(&str, u64) -> io::Result<Option<Vec<u8>>> + Send + Sync>;

/// Where the large files are. Their bytes are checked here, whoever keeps them.
pub struct Files {
    read: ReadFile,
    /// The beginning of the address that has a file by its hash, if there is one.
    link: Option<String>,
}

impl Files {
    /// Files that someone else keeps, and that a browser can also fetch at `link` and the hash.
    pub fn kept(read: ReadFile, link: impl Into<String>) -> Self {
        Self { read, link: Some(link.into()) }
    }

    /// Files in one folder, each named by its hash.
    pub(crate) fn folder(folder: Option<PathBuf>) -> Self {
        let read = move |sha256: &str, size: u64| {
            let Some(folder) = &folder else { return Ok(None) };
            // The folder beside a store keeps its files in smaller folders, named by two digits.
            let paths = [folder.join(sha256), folder.join(&sha256[..2]).join(sha256)];
            let found = paths.iter().find_map(|path| Some((path, fs::symlink_metadata(path).ok()?)));
            let Some((path, found)) = found else { return Ok(None) };
            // A pipe or a device could keep the app reading for ever.
            if !found.is_file() || found.len() != size {
                return Err(io::ErrorKind::InvalidData.into());
            }
            let mut bytes = Vec::new();
            fs::File::open(path)?.take(size).read_to_end(&mut bytes)?;
            Ok(Some(bytes))
        };
        Self { read: Box::new(read), link: None }
    }

    /// Where a browser can fetch this file itself.
    pub(crate) fn elsewhere(&self, file: &File) -> Option<String> {
        let Bytes::Outside { sha256, .. } = &file.bytes else { return None };
        let ending = document_type(&file.name).and(file.name.rsplit_once('.'));
        let kind = ending.map(|(_, ending)| format!("?as={ending}")).unwrap_or_default();
        self.link.as_ref().map(|link| format!("{link}{sha256}{kind}"))
    }

    /// Reads the bytes of a file. The record's hash is the only thing that names a file on disk, and
    /// [`factkeep_contract::Artifact::read`] has checked that it is a hash.
    pub(crate) fn read(&self, file: &File) -> Result<Vec<u8>, Refusal> {
        let (sha256, size) = match &file.bytes {
            Bytes::Base64(text) => {
                return STANDARD
                    .decode(text)
                    .map_err(|_| Refusal::new(400, "the bytes in this fact are not base64"));
            }
            Bytes::Outside { sha256, size } => (sha256, *size),
        };
        let absent = || Refusal::new(404, format!("the file {sha256} is not in the folder of large files"));
        let changed = || {
            Refusal::new(
                409,
                format!("the bytes under {sha256} have changed: this is not the file the artifact names"),
            )
        };
        if size > LARGEST {
            return Err(Refusal::new(
                413,
                format!("the file {sha256} is too large to open here: open it in its folder"),
            ));
        }
        let bytes = match (self.read)(sha256, size) {
            Ok(found) => found.ok_or_else(absent)?,
            Err(error) if error.kind() == io::ErrorKind::InvalidData => return Err(changed()),
            Err(_) => return Err(absent()),
        };
        let right = bytes.len() as u64 == size && to_hex(&Sha256::digest(&bytes)) == *sha256;
        if right { Ok(bytes) } else { Err(changed()) }
    }
}
