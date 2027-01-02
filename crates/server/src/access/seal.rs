//! The vault master key and the seal that keeps secrets at rest: the login Keychain, an environment
//! variable or a key file; ChaCha20-Poly1305 from `aws-lc-rs`.

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};

use aws_lc_rs::aead::{Aad, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey};
use hmac::{Hmac, KeyInit, Mac as _};
use sha2::{Digest as _, Sha256};

/// The variable that holds the master key as 64 hex digits. It is used by tests and by an explicit server config.
pub(crate) const MASTER_KEY_ENV: &str = "FACTKEEP_VAULT_KEY";
/// The variable that names a key file instead of the one in the config folder.
pub(crate) const MASTER_KEY_FILE_ENV: &str = "FACTKEEP_VAULT_KEY_FILE";
/// The Keychain item that holds the master key of a Mac.
#[cfg_attr(not(target_os = "macos"), allow(dead_code, reason = "only a Mac has a login Keychain"))]
const KEYCHAIN_SERVICE: &str = "dev.factkeep.vault";
/// What the agent token key is derived from.
const TOKEN_LABEL: &[u8] = b"factkeep agent token";

/// Where the master key was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Where {
    /// The login Keychain of this Mac.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code, reason = "only a Mac has a login Keychain"))]
    Keychain,
    /// An environment variable or a key file.
    Server,
}

impl Where {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Keychain => "keychain",
            Self::Server => "server",
        }
    }
}

/// Why the master key cannot be used. Its words never hold a secret.
#[derive(Clone, Debug)]
pub(crate) struct KeyError(pub String);

impl std::fmt::Display for KeyError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(&self.0)
    }
}

/// The 32 bytes that seal the vault.
#[derive(Clone, Debug)]
pub(crate) struct MasterKey {
    key: [u8; 32],
    pub(crate) source: Where,
}

impl MasterKey {
    /// A key from fixed bytes, for tests only.
    #[cfg(test)]
    pub(crate) fn from_bytes_for_tests(bytes: [u8; 32]) -> Self {
        Self { key: bytes, source: Where::Server }
    }

    /// Reads the master key, or makes one on first use. A Mac keeps it in its login Keychain where it can.
    pub(crate) fn load(vault_path: &Path) -> Result<Self, KeyError> {
        if let Some(text) = std::env::var_os(MASTER_KEY_ENV) {
            let text = text.to_str().unwrap_or_default().trim().to_owned();
            let bytes = from_hex(&text).filter(|key| key.len() == 32).ok_or_else(|| {
                KeyError(format!(
                    "{MASTER_KEY_ENV} must hold 64 hex digits: write 32 random bytes as hex, or unset it to use the \
                     login Keychain or a key file"
                ))
            })?;
            let mut key = [0_u8; 32];
            key.copy_from_slice(&bytes);
            return Ok(Self { key, source: Where::Server });
        }
        #[cfg(target_os = "macos")]
        if let Some(found) = keychain_make(vault_path)? {
            return Ok(Self { key: found, source: Where::Keychain });
        }
        Self::from_file(vault_path)
    }

    fn from_file(_vault_path: &Path) -> Result<Self, KeyError> {
        let path = key_file()?;
        let failed = |error: std::io::Error| {
            KeyError(format!(
                "the vault key {path:?} cannot be read or made: {error}: set {MASTER_KEY_FILE_ENV} to a folder \
                 this user may write"
            ))
        };
        let text = match fs::symlink_metadata(&path) {
            Ok(found) => {
                if !found.is_file() {
                    return Err(KeyError(format!(
                        "the vault key {path:?} is a link or not a plain file: choose another key file"
                    )));
                }
                #[cfg(unix)]
                if std::os::unix::fs::PermissionsExt::mode(&found.permissions()) & 0o077 != 0 {
                    return Err(KeyError(format!(
                        "other users can read the vault key {path:?}: run chmod 600 on it"
                    )));
                }
                fs::read_to_string(&path).map_err(failed)?
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let key = random_key()?;
                make_key_file(&path, &key).map_err(failed)?;
                return Ok(Self { key, source: Where::Server });
            }
            Err(error) => return Err(failed(error)),
        };
        let bytes = from_hex(text.trim()).filter(|key| key.len() == 32).ok_or_else(|| {
            KeyError(format!(
                "the vault key {path:?} is not a key: it must hold 64 hex digits. Choose another key file, or move it \
                 away to make a new key (the old secrets cannot be read without it)"
            ))
        })?;
        let mut key = [0_u8; 32];
        key.copy_from_slice(&bytes);
        Ok(Self { key, source: Where::Server })
    }

    /// A short name of this key, kept beside the vault to notice a wrong one.
    pub(crate) fn id(&self) -> String {
        hex(&Sha256::digest(self.key))
    }

    /// The key with which agent tokens are signed: HMAC-SHA256(master, "factkeep agent token").
    pub(crate) fn token_key(&self) -> [u8; 32] {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(&self.key).unwrap_or_else(|_| unreachable!());
        mac.update(TOKEN_LABEL);
        let mut out = [0_u8; 32];
        out.copy_from_slice(&mac.finalize().into_bytes());
        out
    }
}

/// The file that holds the master key on a computer without a login Keychain.
fn key_file() -> Result<PathBuf, KeyError> {
    if let Some(named) = std::env::var_os(MASTER_KEY_FILE_ENV) {
        return Ok(PathBuf::from(named));
    }
    let folder = if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|value| !value.is_empty()) {
        PathBuf::from(xdg).join("factkeep")
    } else if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA")
            .filter(|value| !value.is_empty())
            .map(|app| PathBuf::from(app).join("factkeep"))
            .ok_or_else(|| KeyError("no config folder is known: set FACTKEEP_VAULT_KEY_FILE".into()))?
    } else {
        std::env::var_os("HOME")
            .filter(|value| !value.is_empty())
            .map(|home| PathBuf::from(home).join(".config").join("factkeep"))
            .ok_or_else(|| KeyError("no home folder is known: set FACTKEEP_VAULT_KEY_FILE".into()))?
    };
    Ok(folder.join("vault.key"))
}

fn random_key() -> Result<[u8; 32], KeyError> {
    let mut key = [0_u8; 32];
    getrandom::fill(&mut key)
        .map_err(|error| KeyError(format!("this computer gives no random numbers: {error}")))?;
    Ok(key)
}

fn make_key_file(path: &Path, key: &[u8; 32]) -> std::io::Result<()> {
    if let Some(folder) = path.parent().filter(|folder| !folder.as_os_str().is_empty()) {
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder.create(folder)?;
    }
    let mut options = OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    file.write_all(hex(key).as_bytes())?;
    file.write_all(b"\n")?;
    file.sync_all()
}

#[cfg(target_os = "macos")]
fn keychain_make(vault_path: &Path) -> Result<Option<[u8; 32]>, KeyError> {
    use std::process::{Command, Stdio};
    let account = vault_path.display().to_string();
    let run = |args: &[&str]| {
        Command::new("/usr/bin/security")
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
    };
    match run(&["find-generic-password", "-s", KEYCHAIN_SERVICE, "-a", &account, "-w"]) {
        Ok(output) if output.status.success() => {
            let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            let bytes = from_hex(&text).filter(|key| key.len() == 32).ok_or_else(|| {
                KeyError(format!(
                    "the vault key in the login Keychain for {vault_path:?} is not 64 hex digits: remove that item \
                     and start again"
                ))
            })?;
            let mut key = [0_u8; 32];
            key.copy_from_slice(&bytes);
            Ok(Some(key))
        }
        // 44: there is no such item. Other failures mean the Keychain is not there for this process: use a file.
        Ok(output) if output.status.code() == Some(44) => {
            let key = random_key()?;
            let quote = |text: &str| format!("'{}'", text.replace('\'', "'\\''"));
            let line = format!(
                "add-generic-password -U -s {} -a {} -w {}\n",
                quote(KEYCHAIN_SERVICE),
                quote(&account),
                hex(&key)
            );
            let added = Command::new("/usr/bin/security")
                .arg("-i")
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .and_then(|mut child| {
                    child.stdin.take().map(|mut stdin| stdin.write_all(line.as_bytes()));
                    child.wait()
                });
            if added.is_ok_and(|status| status.success())
                && let Ok(output) =
                    run(&["find-generic-password", "-s", KEYCHAIN_SERVICE, "-a", &account, "-w"])
                && output.status.success()
            {
                return Ok(Some(key));
            }
            Ok(None)
        }
        _ => Ok(None),
    }
}

/// Seals a secret under the master key. The address binds it to its place, so rows cannot be swapped.
pub(crate) fn seal(key: &MasterKey, aad: &str, plain: &[u8]) -> Result<Vec<u8>, KeyError> {
    let unbound = UnboundKey::new(&CHACHA20_POLY1305, &key.key).map_err(|_| bad_key())?;
    let sealer = LessSafeKey::new(unbound);
    let mut nonce = [0_u8; 12];
    getrandom::fill(&mut nonce).map_err(|error| KeyError(format!("no random nonce: {error}")))?;
    let mut out = Vec::with_capacity(1 + nonce.len() + plain.len() + 16);
    out.push(1);
    out.extend_from_slice(&nonce);
    let mut held = plain.to_vec();
    sealer
        .seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::from(aad.as_bytes()), &mut held)
        .map_err(|_| bad_key())?;
    out.extend_from_slice(&held);
    Ok(out)
}

/// Opens a sealed secret. A key that is not the one that sealed it is named as such, and says what to do.
pub(crate) fn open(key: &MasterKey, aad: &str, sealed: &[u8]) -> Result<Vec<u8>, KeyError> {
    if sealed.len() < 1 + 12 + 16 || sealed[0] != 1 {
        return Err(KeyError(
            "the vault holds a sealed value that this Factkeep cannot read: update Factkeep, or restore a backup".into(),
        ));
    }
    let mut nonce = [0_u8; 12];
    nonce.copy_from_slice(&sealed[1..13]);
    let unbound = UnboundKey::new(&CHACHA20_POLY1305, &key.key).map_err(|_| bad_key())?;
    let sealer = LessSafeKey::new(unbound);
    let mut held = sealed[13..].to_vec();
    let plain = sealer
        .open_in_place(Nonce::assume_unique_for_key(nonce), Aad::from(aad.as_bytes()), &mut held)
        .map_err(|_| wrong_key())?;
    Ok(plain.to_vec())
}

fn bad_key() -> KeyError {
    KeyError("the vault master key cannot be used: it must be 32 random bytes".into())
}

/// What a wrong key says.
pub(crate) fn wrong_key() -> KeyError {
    KeyError(
        "the vault key is not the one that sealed this secret: put back the old key, or start a new vault. The old \
         secrets cannot be read without it"
            .into(),
    )
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len()).step_by(2).map(|at| u8::from_str_radix(text.get(at..at + 2)?, 16).ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_is_sealed_and_only_the_same_key_opens_it() {
        let key = MasterKey { key: [7_u8; 32], source: Where::Server };
        let sealed = seal(&key, "secret|shop_db|global", b"marzipan").unwrap();
        assert!(!sealed.windows(8).any(|part| part == b"marzipan"), "the secret stands in clear");
        assert_eq!(open(&key, "secret|shop_db|global", &sealed).unwrap(), b"marzipan");
        // A row moved to another place does not open.
        assert!(open(&key, "secret|other|global", &sealed).is_err());
        // A changed byte does not open.
        let mut changed = sealed.clone();
        changed[20] ^= 1;
        assert!(open(&key, "secret|shop_db|global", &changed).is_err());
        // Another key does not open, and says so.
        let other = MasterKey { key: [8_u8; 32], source: Where::Server };
        let why = open(&other, "secret|shop_db|global", &sealed).unwrap_err();
        assert!(why.0.contains("not the one that sealed"), "{why}");
    }

    #[test]
    fn a_key_is_32_bytes_of_hex() {
        assert_eq!(from_hex("00ff").unwrap(), vec![0, 255]);
        assert!(from_hex("0").is_none());
        assert!(from_hex("zz").is_none());
        let key = random_key().unwrap();
        assert_eq!(from_hex(&hex(&key)).unwrap(), key.to_vec());
    }
}
