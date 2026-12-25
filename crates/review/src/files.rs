use std::fs;
use std::io::Read as _;
use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use factkeep_contract::{Bytes, File};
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

/// The type to send a file as: one from our own list, never the text in the record.
pub fn media(file: &File) -> &'static str {
    IMAGES.iter().find(|media| **media == file.media).copied().unwrap_or(PLAIN)
}

pub fn size(file: &File) -> u64 {
    match &file.bytes {
        Bytes::Base64(text) => (text.trim_end_matches('=').len() * 3 / 4) as u64,
        Bytes::Outside { size, .. } => *size,
    }
}

/// Reads the bytes of a file. The record's hash is the only thing that names a file on disk, and
/// [`factkeep_contract::Artifact::read`] has checked that it is a hash.
pub fn read(file: &File, folder: Option<&Path>) -> Result<Vec<u8>, Refusal> {
    let (sha256, size) = match &file.bytes {
        Bytes::Base64(text) => {
            return STANDARD
                .decode(text)
                .map_err(|_| Refusal::new(400, "the bytes in this fact are not base64"));
        }
        Bytes::Outside { sha256, size } => (sha256, *size),
    };
    let absent = || Refusal::new(404, format!("the file {sha256} is not in the folder of large files"));
    let folder = folder.ok_or_else(absent)?;
    // The folder beside a store keeps its files in smaller folders, named by two digits.
    let path = [folder.join(sha256), folder.join(&sha256[..2]).join(sha256)];
    let path = path.iter().find(|path| path.symlink_metadata().is_ok()).ok_or_else(absent)?;
    let changed = || {
        Refusal::new(
            409,
            format!("the bytes under {sha256} have changed: this is not the file the artifact names"),
        )
    };
    let found = fs::symlink_metadata(&path).map_err(|_| absent())?;
    // A pipe or a device could keep the app reading for ever.
    if !found.is_file() || found.len() != size {
        return Err(changed());
    }
    if size > LARGEST {
        return Err(Refusal::new(
            413,
            format!("the file {sha256} is too large to open here: open it in its folder"),
        ));
    }
    let mut bytes = Vec::new();
    let file = fs::File::open(&path).map_err(|_| absent())?;
    file.take(size).read_to_end(&mut bytes).map_err(|_| absent())?;
    if to_hex(&Sha256::digest(&bytes)) == *sha256 { Ok(bytes) } else { Err(changed()) }
}
