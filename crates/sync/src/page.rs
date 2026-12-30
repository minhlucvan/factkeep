//! A file as a page, and a page as a file. The bytes are the same on both sides.

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use factkeep_app::is_office;
use factkeep_contract::{Artifact, Asks, Body, Bytes, Fact, File, FromFile, Key, Kind, Status};
use factkeep_core::{blocks, find};

use crate::Error;
use crate::disk::hash;

/// A file with more bytes is kept outside the store.
const SMALL: usize = 64 * 1024;

/// Where files are kept that are too large for a store, by the SHA-256 of their bytes.
pub trait Files {
    /// Keeps these bytes, if they are not there yet.
    fn put(&self, sha256: &str, bytes: &[u8]) -> Result<(), String>;
    /// Gives them back. More than `most` bytes are refused.
    fn get(&self, sha256: &str, most: u64) -> Result<Vec<u8>, String>;
}

/// What a page is as a file.
pub(crate) enum Content {
    Here(Vec<u8>),
    Outside { sha256: String, size: u64 },
}

impl Content {
    /// `None` if the fact is no page that can be one file.
    pub fn of(fact: &Fact) -> Option<Self> {
        match Artifact::read(fact)?.ok()?.body {
            Body::Markdown(text) => Some(Self::Here(text.into_bytes())),
            Body::File(File { bytes: Bytes::Base64(text), .. }) => {
                BASE64_STANDARD.decode(text).ok().map(Self::Here)
            }
            Body::File(File { bytes: Bytes::Outside { sha256, size }, .. }) => {
                Some(Self::Outside { sha256, size })
            }
            _ => None,
        }
    }

    pub fn sha256(&self) -> String {
        match self {
            Self::Here(bytes) => hash(bytes),
            Self::Outside { sha256, .. } => sha256.clone(),
        }
    }

    /// The bytes, wherever they are.
    pub fn bytes(self, files: &impl Files, most: u64) -> Result<Vec<u8>, Error> {
        match self {
            Self::Here(bytes) => Ok(bytes),
            Self::Outside { size, .. } if size > most => Err(Error::Files("it is too large".into())),
            Self::Outside { sha256, .. } => {
                let bytes = files.get(&sha256, most).map_err(Error::Files)?;
                if hash(&bytes) == sha256 {
                    return Ok(bytes);
                }
                Err(Error::Files(format!("other bytes came than those with the SHA-256 {sha256}")))
            }
        }
    }
}

/// Whether the page of this path is Markdown, or else a file with a type.
fn is_markdown(path: &str) -> bool {
    let path = path.to_lowercase();
    path.ends_with(".md") || path.ends_with(".markdown")
}

/// Whether the page of a fact is Markdown.
pub(crate) fn is_a_text(fact: &Fact) -> bool {
    matches!(Artifact::read(fact), Some(Ok(Artifact { body: Body::Markdown(_), .. })))
}

fn media(path: &str) -> &'static str {
    match &*path.rsplit('.').next().unwrap_or_default().to_lowercase() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "csv" => "text/csv",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        // Never as text: a browser would show the bytes.
        _ if is_office(path) => "application/octet-stream",
        _ => "text/plain",
    }
}

/// The new version of a page, with exactly these bytes. A large file is kept outside before. `from` says which file it
/// is, and which bytes of it are in here.
pub(crate) fn from_file(
    bytes: &[u8],
    from: FromFile,
    old: Option<&Fact>,
    files: &impl Files,
) -> Result<Fact, Error> {
    let path = &*from.path;
    let name = path.rsplit('/').next().unwrap_or(path);
    let text = std::str::from_utf8(bytes).ok().filter(|_| is_markdown(path));
    let body = match text {
        Some(text) => Body::Markdown(text.to_owned()),
        None => {
            let bytes = if bytes.len() <= SMALL {
                Bytes::Base64(BASE64_STANDARD.encode(bytes))
            } else {
                let sha256 = hash(bytes);
                files.put(&sha256, bytes).map_err(Error::Files)?;
                Bytes::Outside { sha256, size: bytes.len() as u64 }
            };
            Body::File(File { name: name.to_owned(), media: media(path).into(), bytes })
        }
    };
    let title = |text: Option<&str>| {
        let heading = text.and_then(|text| text.lines().find_map(|line| line.strip_prefix("# ")));
        let heading = heading.map(str::trim).filter(|heading| !heading.is_empty());
        heading
            .map_or_else(|| name.rsplit_once('.').map_or(name, |(stem, _)| stem), |heading| heading)
            .to_owned()
    };
    let title_now = title(text);
    let mut artifact =
        Artifact { title: title_now, body, cites: Vec::new(), from_file: None, trashed: false, asks: None };
    let mut fact = Fact::new(serde_json::Value::Null, Kind::Observed, Status::Proposed);
    if let Some(old) = old {
        if let Some(Ok(before)) = Artifact::read(old) {
            let words = if let Body::Markdown(text) = &before.body { Some(&**text) } else { None };
            // Someone gave it a title of its own.
            if before.title != title(words) {
                artifact.title = before.title;
            }
            if !before.cites.is_empty() {
                let shown = blocks(&artifact.body);
                artifact.cites = before.cites;
                artifact.cites.retain(|cite| find(&artifact.body, &shown, &cite.at).is_some());
            }
        }
        fact = old.clone();
        fact.kind = Kind::Observed;
        fact.status = Status::Proposed;
        // Nobody has said when this text became public.
        fact.public_at = None;
        // A quote proves the text it was written with.
        fact.evidence.retain(|evidence| evidence.quote.is_none());
    }
    fact.text = from.words();
    artifact.from_file = Some(from);
    fact.value = artifact.to_value();
    Ok(fact)
}

/// The same page in the trash. `None` if it is no page.
pub(crate) fn to_trash(old: &Fact) -> Option<Fact> {
    let artifact = Artifact::read(old)?.ok()?;
    let value = Artifact { trashed: true, asks: None, ..artifact }.to_value();
    Some(Fact { value, status: Status::Proposed, ..old.clone() })
}

/// Whether a page is in the trash, or someone wants it there and a person has yet to answer. A round does the same with
/// both, or it would ask again each time. A person can also have marked it as `wrong` or `superseded`.
pub(crate) fn is_gone(fact: &Fact) -> bool {
    matches!(fact.status, Status::Wrong | Status::Superseded)
        || Artifact::asks(fact) == Some(Asks::Trash)
        || matches!(Artifact::read(fact), Some(Ok(Artifact { trashed: true, .. })))
}

/// The path that a page says it has in this folder. Anyone can write that, so it is a wish and no more.
pub(crate) fn path_of(rule: &Key, fact: &Fact) -> Option<String> {
    let from = Artifact::read(fact)?.ok()?.from_file?;
    (from.folder == *rule).then_some(from.path)
}

/// The SHA-256 of the file that a page says is in it.
pub(crate) fn says_of(fact: &Fact) -> Option<String> {
    Some(Artifact::read(fact)?.ok()?.from_file?.sha256)
}
