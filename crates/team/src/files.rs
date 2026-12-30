//! Files kept once, by the SHA-256 of their bytes, in a folder beside a store.

use std::borrow::Cow;
use std::fmt::{self, Write as _};
use std::fs::{self, File};
use std::io::{self, Read, Write as _};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Duration;

use factkeep_contract::{Artifact, Fact, Kind, Status};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The SHA-256 of some bytes. As text it is 64 lower case hex digits, and nothing else can become one, so it is
/// safe as the name of a file.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Hash([u8; 32]);

/// By hand, because serde reads it from a text and would say no more than that.
impl JsonSchema for Hash {
    fn schema_name() -> Cow<'static, str> {
        "Hash".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string", "pattern": "^[0-9a-f]{64}$",
            "description": "A SHA-256 as 64 lower case hex digits.",
        })
    }
}

/// Why a text is not a hash.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a SHA-256: write 64 digits of 0-9 and a-f")]
pub struct InvalidHash(String);

/// What was stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kept {
    /// The name of the file from now on.
    pub sha256: Hash,
    /// How many bytes it has.
    pub size: u64,
}

/// Why a file was not stored or read. Nothing is left of it.
#[derive(Debug, thiserror::Error)]
pub enum FilesError {
    /// The bytes are others than announced.
    #[error("these bytes have the SHA-256 {got}, not {expected}: send the file again")]
    WrongBytes {
        /// What was announced.
        expected: Hash,
        /// What came.
        got: Hash,
    },
    /// The file is larger than allowed.
    #[error("the file has more than {limit} bytes, and larger ones are not kept here: split it")]
    TooLarge {
        /// The most bytes that a file may have.
        limit: u64,
    },
    /// The bytes stopped coming.
    #[error("the file could not be read to its end: {0}")]
    Reading(io::Error),
    /// The folder failed.
    #[error("the folder of files failed: {0}: look at its rights and the free space, then try again")]
    Writing(io::Error),
}

/// A folder of files. Many programs may use one at the same time.
#[derive(Clone, Debug)]
pub struct Files {
    folder: PathBuf,
}

/// A file on its way in.
#[derive(Debug)]
pub struct Coming {
    file: tempfile::NamedTempFile,
    hasher: Sha256,
    size: u64,
    limit: u64,
}

impl Coming {
    /// Takes the next piece.
    pub fn add(&mut self, bytes: &[u8]) -> Result<(), FilesError> {
        self.size += bytes.len() as u64;
        if self.size > self.limit {
            return Err(FilesError::TooLarge { limit: self.limit });
        }
        self.hasher.update(bytes);
        self.file.write_all(bytes).map_err(FilesError::Writing)
    }

    /// Ends it after the last piece, without giving it a name.
    pub fn end(self) -> Unnamed {
        let Self { file, hasher, size, .. } = self;
        Unnamed { file, kept: Kept { sha256: Hash(hasher.finalize().into()), size } }
    }
}

/// A file whose last byte is here. It has no name yet, so nobody can ask for it, and dropping it leaves nothing behind.
#[derive(Debug)]
pub struct Unnamed {
    file: tempfile::NamedTempFile,
    kept: Kept,
}

impl Unnamed {
    /// Its hash and its size.
    pub fn kept(&self) -> Kept {
        self.kept
    }

    /// All of it, to look into it.
    pub(crate) fn whole(&self) -> Result<Vec<u8>, String> {
        if self.kept.size > DOCUMENT {
            return Err(format!("it has {} bytes, and at most {DOCUMENT} are read", self.kept.size));
        }
        let mut bytes = Vec::new();
        let mut file = self.file.reopen().map_err(|error| error.to_string())?;
        file.read_to_end(&mut bytes).map_err(|error| error.to_string())?;
        Ok(bytes)
    }
}

/// Where bytes wait until they are whole. No hash has this name, so nobody can ask for one of them.
const COMING: &str = "coming";
/// The largest file that is read whole to understand it.
const SMALL: u64 = 64 * 1024;
/// The largest file of a document that is opened, as in `factkeep_app::change_document`.
const DOCUMENT: u64 = 64_000_000;
const A_DAY: Duration = Duration::from_secs(24 * 60 * 60);

impl Hash {
    /// The hash of these bytes.
    pub fn of(bytes: &[u8]) -> Self {
        Self(Sha256::digest(bytes).into())
    }

    /// Copies everything and gives the hash and the size of what was copied.
    pub fn copy(from: &mut dyn Read, into: &mut dyn io::Write, limit: u64) -> Result<Kept, FilesError> {
        let mut hasher = Sha256::new();
        let mut size = 0;
        let mut buffer = vec![0; 64 * 1024];
        loop {
            let count = match from.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(FilesError::Reading(error)),
            };
            size += count as u64;
            if size > limit {
                return Err(FilesError::TooLarge { limit });
            }
            hasher.update(&buffer[..count]);
            into.write_all(&buffer[..count]).map_err(FilesError::Writing)?;
        }
        Ok(Kept { sha256: Self(hasher.finalize().into()), size })
    }
}

/// Passes bytes on, and gives their hash at the end.
pub(crate) struct Hashing<'a> {
    into: &'a mut dyn io::Write,
    hasher: Sha256,
}

impl<'a> Hashing<'a> {
    pub fn new(into: &'a mut dyn io::Write) -> Self {
        Self { into, hasher: Sha256::new() }
    }

    pub fn finish(self) -> Hash {
        Hash(self.hasher.finalize().into())
    }
}

impl io::Write for Hashing<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let count = self.into.write(bytes)?;
        self.hasher.update(&bytes[..count]);
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.into.flush()
    }
}

impl Files {
    /// Uses this folder, and makes it if there is none. What a program that was killed left half written goes after
    /// a day.
    pub fn open(folder: &Path) -> Result<Self, FilesError> {
        Self::open_and_clear(folder, A_DAY)
    }

    /// The same for a program that knows it is the only one here, such as a server. Everything half written goes now.
    pub fn open_alone(folder: &Path) -> Result<Self, FilesError> {
        Self::open_and_clear(folder, Duration::ZERO)
    }

    fn open_and_clear(folder: &Path, older: Duration) -> Result<Self, FilesError> {
        let coming = folder.join(COMING);
        fs::create_dir_all(&coming).map_err(FilesError::Writing)?;
        for half in fs::read_dir(&coming).map_err(FilesError::Writing)?.flatten() {
            let age = half.metadata().and_then(|half| half.modified()).ok().and_then(|at| at.elapsed().ok());
            if older.is_zero() || age.is_some_and(|age| age > older) {
                // Another program may have removed it first.
                fs::remove_file(half.path()).ok();
            }
        }
        Ok(Self { folder: folder.to_owned() })
    }

    /// The files in this folder, which may not be there yet: then there are none. To add one, use [`Files::open`].
    pub fn seen(folder: &Path) -> Self {
        Self { folder: folder.to_owned() }
    }

    /// Stores a file of at most `limit` bytes. If its hash was announced, other bytes are refused.
    ///
    /// The bytes go to the disk before the file gets its name, so a file with a name is whole.
    pub fn put(&self, from: &mut dyn Read, expected: Option<&Hash>, limit: u64) -> Result<Kept, FilesError> {
        let mut coming = self.start(limit)?;
        let kept = Hash::copy(from, &mut coming.file, limit)?;
        self.keep(coming.file, kept, expected)?;
        Ok(kept)
    }

    /// Starts to take a file in for someone who gets the bytes in pieces. Dropping it leaves nothing behind.
    pub fn start(&self, limit: u64) -> Result<Coming, FilesError> {
        let file = tempfile::NamedTempFile::new_in(self.folder.join(COMING)).map_err(FilesError::Writing)?;
        Ok(Coming { file, hasher: Sha256::new(), size: 0, limit })
    }

    /// Stores a file whose last piece is there, as [`Files::put`] does. It says whether the file is new.
    pub fn finish(&self, coming: Coming, expected: Option<&Hash>) -> Result<bool, FilesError> {
        let Unnamed { file, kept } = coming.end();
        self.keep(file, kept, expected)
    }

    /// Gives a file its name, so that documents can name it.
    pub fn name(&self, unnamed: Unnamed) -> Result<bool, FilesError> {
        self.keep(unnamed.file, unnamed.kept, None)
    }

    fn keep(
        &self,
        mut coming: tempfile::NamedTempFile,
        kept: Kept,
        expected: Option<&Hash>,
    ) -> Result<bool, FilesError> {
        if let Some(expected) = expected.filter(|expected| **expected != kept.sha256) {
            return Err(FilesError::WrongBytes { expected: *expected, got: kept.sha256 });
        }
        let here = || self.size(&kept.sha256) == Some(kept.size);
        let new = !here();
        let place = self.place(&kept.sha256);
        let shelf = place.parent().unwrap_or(&self.folder);
        if new {
            coming.flush().and_then(|()| coming.as_file().sync_all()).map_err(FilesError::Writing)?;
            fs::create_dir_all(shelf).map_err(FilesError::Writing)?;
            match coming.persist(&place) {
                Ok(_) => {}
                // Windows refuses this while someone reads the same file, which is then there already.
                Err(_) if here() => {}
                Err(failed) => return Err(FilesError::Writing(failed.error)),
            }
        }
        // The names must also be on the disk before anyone hears that the file is here. If it was here already,
        // whoever brought it may not have come this far.
        #[cfg(unix)]
        for folder in [shelf, &self.folder] {
            File::open(folder).and_then(|folder| folder.sync_all()).map_err(FilesError::Writing)?;
        }
        Ok(new)
    }

    /// Opens a file, with its size. `None` means that it is not here. A link is not here, wherever it leads.
    ///
    /// This does not hash the bytes again. Whoever gets them knows the hash and checks it.
    pub fn get(&self, sha256: &Hash) -> Result<Option<(File, u64)>, FilesError> {
        if self.size(sha256).is_none() {
            return Ok(None);
        }
        let file = match File::open(self.place(sha256)) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(FilesError::Writing(error)),
        };
        let size = file.metadata().map_err(FilesError::Writing)?.len();
        Ok(Some((file, size)))
    }

    /// Reads a file that must be small, such as one with settings.
    pub fn small(&self, sha256: &str) -> Result<Vec<u8>, String> {
        self.read(sha256, SMALL)
    }

    /// Reads a file of a document, to show or to change a part of it.
    pub fn whole(&self, sha256: &str) -> Result<Vec<u8>, String> {
        self.read(sha256, DOCUMENT)
    }

    fn read(&self, sha256: &str, most: u64) -> Result<Vec<u8>, String> {
        let hash = sha256.parse().map_err(|error: InvalidHash| error.to_string())?;
        let found = self.get(&hash).map_err(|error| error.to_string())?;
        let (file, size) = found.ok_or_else(|| format!("the file {sha256} is not here"))?;
        if size > most {
            return Err(format!("it has {size} bytes, and at most {most} are read: make it shorter"));
        }
        let mut bytes = Vec::new();
        file.take(most).read_to_end(&mut bytes).map_err(|error| error.to_string())?;
        // Someone may have changed the folder by hand.
        if Hash::of(&bytes) != hash {
            return Err(format!("the file {sha256} was changed on the disk: send it again"));
        }
        Ok(bytes)
    }

    /// Whether this file is here.
    pub fn has(&self, sha256: &Hash) -> bool {
        self.size(sha256).is_some()
    }

    /// What is wrong if an artifact names a file that is not here.
    pub fn check(&self, value: &serde_json::Value) -> Result<(), String> {
        let fact = Fact::new(value.clone(), Kind::Asserted, Status::Proposed);
        let Some(artifact) = Artifact::read(&fact) else { return Ok(()) };
        let artifact = artifact.map_err(|error| error.to_string())?;
        let here = |sha256: &str| sha256.parse().is_ok_and(|sha256| self.has(&sha256));
        match artifact.files().into_iter().find(|(sha256, _)| !here(sha256)) {
            Some((sha256, _)) => Err(format!("the file {sha256} is not here")),
            None => Ok(()),
        }
    }

    fn size(&self, sha256: &Hash) -> Option<u64> {
        let place = self.place(sha256);
        let around = fs::symlink_metadata(place.parent()?).ok()?;
        let found = fs::symlink_metadata(&place).ok()?;
        (around.is_dir() && found.is_file()).then_some(found.len())
    }

    /// Two digits make a folder, so that no folder gets too many files.
    fn place(&self, sha256: &Hash) -> PathBuf {
        let name = sha256.to_string();
        self.folder.join(&name[..2]).join(name)
    }
}

impl fmt::Display for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut text = String::with_capacity(64);
        self.0.iter().try_for_each(|byte| write!(text, "{byte:02x}"))?;
        f.write_str(&text)
    }
}

impl fmt::Debug for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl FromStr for Hash {
    type Err = InvalidHash;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let digit = |byte: u8| match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            _ => None,
        };
        let read = || {
            let mut bytes = [0; 32];
            let (pairs, rest) = text.as_bytes().as_chunks::<2>();
            if pairs.len() != bytes.len() || !rest.is_empty() {
                return None;
            }
            for (byte, [high, low]) in bytes.iter_mut().zip(pairs) {
                *byte = digit(*high)? * 16 + digit(*low)?;
            }
            Some(Self(bytes))
        };
        read().ok_or_else(|| InvalidHash(text.chars().take(80).collect()))
    }
}

impl TryFrom<String> for Hash {
    type Error = InvalidHash;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Hash> for String {
    fn from(hash: Hash) -> Self {
        hash.to_string()
    }
}
