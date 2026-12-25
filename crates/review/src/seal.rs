use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use factkeep_contract::{Fact, Key, Record, Review, Version};
use hmac::{Hmac, KeyInit as _, Mac as _};
use sha2::Sha256;

/// Why the seal key cannot be used.
#[derive(Debug, thiserror::Error)]
pub enum SealError {
    /// Other users of the computer could read it.
    #[error(
        "other users can read the seal key {0:?}, so they could forge an approval: run `chmod 600` on it"
    )]
    Shared(PathBuf),
    /// The file holds something else.
    #[error(
        "{0:?} is not a seal key: it must hold 64 hex digits. Choose another file, or move it away to get a new key"
    )]
    NotAKey(PathBuf),
    /// The file cannot be read or made.
    #[error("cannot use the seal key {0:?}: {1}")]
    File(PathBuf, io::Error),
}

/// Marks what the person did, so that a record an agent wrote cannot pass for it.
///
/// A right seal means that someone who could read the key wrote the record. It does not prove that a human did.
pub struct Seal(Hmac<Sha256>);

impl Seal {
    /// Reads the key, or makes one that only this user can read.
    pub fn open(path: &Path) -> Result<Self, SealError> {
        let failed = |error| SealError::File(path.to_owned(), error);
        let text = match fs::read_to_string(path) {
            Ok(text) => {
                if shared(path).map_err(failed)? {
                    return Err(SealError::Shared(path.to_owned()));
                }
                text
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => create(path).map_err(failed)?,
            Err(error) if error.kind() == io::ErrorKind::InvalidData => String::new(),
            Err(error) => return Err(failed(error)),
        };
        let key = from_hex(text.trim()).filter(|key| key.len() == 32);
        let key = key.ok_or_else(|| SealError::NotAKey(path.to_owned()))?;
        Hmac::new_from_slice(&key).map(Self).map_err(|_| SealError::NotAKey(path.to_owned()))
    }

    /// Seals a review that is about to become `version` of `key`. `about` is the exact record it rests on.
    pub fn close(&self, key: &Key, version: Version, fact: &mut Fact, mut review: Review, about: &Record) {
        review.seal = None;
        fact.value = review.to_value();
        review.seal = Some(to_hex(&self.over(key, version, fact, about).finalize().into_bytes()));
        fact.value = review.to_value();
    }

    /// Whether this app sealed a review of exactly this record, at this version of its key.
    pub fn holds(&self, stored: &Record, about: &Record) -> bool {
        let Some(Ok(mut review)) = Review::read(&stored.fact) else { return false };
        let Some(seal) = review.seal.take().and_then(|seal| from_hex(&seal)) else { return false };
        let mut fact = stored.fact.clone();
        fact.value = review.to_value();
        self.over(&stored.key, stored.version, &fact, about).verify_slice(&seal).is_ok()
    }

    fn over(&self, key: &Key, version: Version, fact: &Fact, about: &Record) -> Hmac<Sha256> {
        let mut mac = self.0.clone();
        // A JSON list keeps the parts apart, so that no two records give the same text.
        let parts = ("factkeep seal 1", key, version, fact, &about.key, about.version, &about.fact);
        let text = serde_json::to_vec(&parts).unwrap_or_else(|_| unreachable!("records are always JSON"));
        mac.update(&text);
        mac
    }
}

fn create(path: &Path) -> io::Result<String> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let key = secret()?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)?.write_all(key.as_bytes())?;
    Ok(key)
}

#[cfg(unix)]
fn shared(path: &Path) -> io::Result<bool> {
    use std::os::unix::fs::PermissionsExt as _;
    Ok(fs::metadata(path)?.permissions().mode() & 0o077 != 0)
}

/// Windows keeps a user's own settings folder private, and has no such mode to check.
#[cfg(not(unix))]
fn shared(_: &Path) -> io::Result<bool> {
    Ok(false)
}

/// 32 random bytes as hex.
pub fn secret() -> io::Result<String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|error| io::Error::other(error.to_string()))?;
    Ok(to_hex(&bytes))
}

pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    let digits: Option<Vec<u8>> = text.chars().map(|c| c.to_digit(16).map(|digit| digit as u8)).collect();
    let digits = digits.filter(|digits| digits.len().is_multiple_of(2))?;
    Some(digits.chunks(2).map(|pair| pair[0] * 16 + pair[1]).collect())
}
