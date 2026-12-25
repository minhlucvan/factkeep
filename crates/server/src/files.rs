//! The files of a workspace, each kept once under the SHA-256 of its bytes.
//!
//! A file is written beside its place, checked, and moved there when all of it is on the disk. So a name here
//! always has the right bytes.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use factkeep_app::Error;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

use crate::folder::{make_private, unusable};
use crate::keys::{hex, random};

/// Holds what is on its way. Its name is no hash.
const ON_THE_WAY: &str = "on-the-way";

/// The SHA-256 of a file, as 64 lower case hex digits. It is the only thing that can become a path here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sha(String);

impl Sha {
    /// Reads a hash. `None` means that the text is something else.
    pub fn parse(text: &str) -> Option<Self> {
        (text.len() == 64 && text.bytes().all(is_hex)).then(|| Self(text.into()))
    }
}

fn is_hex(byte: u8) -> bool {
    byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
}

/// Whether a folder holds files that are complete.
pub(crate) fn is_shelf(name: &str) -> bool {
    name.len() == 2 && name.bytes().all(is_hex)
}

/// A file that an artifact names, kept outside the facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Part {
    /// Its name or path in the artifact, to show.
    pub name: String,
    pub sha256: String,
    pub size: u64,
}

/// The files that the value of a fact names. Only an artifact or a work names files. Any other value may hold a
/// `sha256` of its own.
pub(crate) fn parts(value: &Value) -> Vec<Part> {
    let marked =
        |fields: &Map<String, Value>| fields.get("_artifact").or_else(|| fields.get("_work")).cloned();
    let body = value.as_object().filter(|fields| fields.len() == 1).and_then(marked);
    let mut found = Vec::new();
    // Data that an agent stores as JSON is its own, whatever its names are.
    if let Some(body) =
        body.as_ref().and_then(|made| made.get("body")).filter(|body| body.get("json").is_none())
    {
        walk(body, "", &mut found);
    }
    found
}

fn walk(value: &Value, name: &str, found: &mut Vec<Part>) {
    match value {
        Value::Object(fields) => {
            let own = ["path", "name"].iter().find_map(|field| fields.get(*field)?.as_str()).unwrap_or(name);
            if let Some(sha256) = fields.get("sha256") {
                let sha256 = sha256.as_str().unwrap_or("(no text)").to_owned();
                let size = fields.get("size").and_then(Value::as_u64).unwrap_or_default();
                found.push(Part { name: own.into(), sha256, size });
            }
            for (field, value) in fields {
                let own = if matches!(field.as_str(), "bytes" | "outside" | "file" | "files" | "folder") {
                    own
                } else {
                    field
                };
                walk(value, own, found);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| walk(item, name, found)),
        _ => {}
    }
}

/// The files of one workspace.
pub struct Files {
    folder: PathBuf,
}

impl Files {
    /// Opens the files. What an earlier server did not finish is thrown away, so only one server may do this.
    pub(crate) fn open(folder: &Path) -> Result<Self, Error> {
        let on_the_way = folder.join(ON_THE_WAY);
        if on_the_way.exists() {
            fs::remove_dir_all(&on_the_way).map_err(|error| unusable(&on_the_way, &error))?;
        }
        make_private(&on_the_way)?;
        Ok(Self { folder: folder.into() })
    }

    fn place(&self, Sha(sha): &Sha) -> PathBuf {
        self.folder.join(&sha[..2]).join(sha)
    }

    /// Whether the file is here. This may block for a moment.
    pub fn has(&self, sha: &Sha) -> bool {
        self.place(sha).is_file()
    }

    /// Reads a file whole, if it is here and no larger than this. This may block.
    pub(crate) fn small(&self, sha: &Sha, most: u64) -> io::Result<Option<Vec<u8>>> {
        match fs::metadata(self.place(sha)) {
            Ok(file) if file.len() <= most => fs::read(self.place(sha)).map(Some),
            Ok(_) => Ok(None),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Opens a file to read, with its size. `None` means that it is not here.
    pub(crate) async fn read(&self, sha: &Sha) -> io::Result<Option<(File, u64)>> {
        match File::open(self.place(sha)).await {
            Ok(file) => {
                let size = file.metadata().await?.len();
                Ok(Some((file, size)))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Starts to take a file in. Dropping the result before the end leaves nothing behind.
    pub(crate) async fn start(&self) -> Result<Coming, Error> {
        let path = self.folder.join(ON_THE_WAY).join(random()?);
        let file = File::create_new(&path).await.map_err(|error| unusable(&path, &error))?;
        Ok(Coming { file, hash: Sha256::new(), rest: Rest(path) })
    }

    /// Ends a file. `Ok(None)` means that its bytes have another hash. Otherwise it says whether the file is new.
    pub(crate) async fn finish(&self, coming: Coming, sha: &Sha) -> io::Result<Option<bool>> {
        let Coming { mut file, hash, rest } = coming;
        if hex(&hash.finalize()) != sha.0 {
            return Ok(None);
        }
        let place = self.place(sha);
        let shelf = self.folder.join(&sha.0[..2]);
        let new = !tokio::fs::try_exists(&place).await?;
        if new {
            file.flush().await?;
            file.sync_all().await?;
            make_private(&shelf).map_err(|error| io::Error::other(error.to_string()))?;
            tokio::fs::rename(&rest.0, &place).await?;
        }
        // The names must also be on the disk before anyone hears that the file is here. If it was here already,
        // whoever brought it may not have come this far.
        for folder in [&shelf, &self.folder] {
            File::open(folder).await?.sync_all().await?;
        }
        Ok(Some(new))
    }
}

/// A file on its way in.
pub(crate) struct Coming {
    file: File,
    hash: Sha256,
    rest: Rest,
}

impl Coming {
    pub(crate) async fn add(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.hash.update(bytes);
        self.file.write_all(bytes).await
    }
}

/// Removes what is left of a file that did not get to its place.
struct Rest(PathBuf);

impl Drop for Rest {
    fn drop(&mut self) {
        // After a move there is nothing, and a later start removes what cannot be removed now.
        let _ = fs::remove_file(&self.0);
    }
}
