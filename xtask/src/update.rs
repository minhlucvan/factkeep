//! The update key that signs desktop releases, and the signed manifest they carry.

use std::collections::BTreeMap;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use base64::Engine as _;
use base64::prelude::{BASE64_STANDARD, BASE64_STANDARD_NO_PAD, BASE64_URL_SAFE, BASE64_URL_SAFE_NO_PAD};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{Finding, notes};

/// Where the public half of the update key is committed.
pub const PUBLIC_KEY: &str = "desktop/update-key.txt";
/// The GitHub secret that holds the private half, in the `release` environment.
pub const SECRET: &str = "FACTKEEP_UPDATE_KEY";
/// Where the app reads the manifest and its signature.
const FEED: &str = "https://github.com/minhlucvan/factkeep/releases/latest/download/";
/// Where the zips of a release live.
const DOWNLOAD: &str = "https://github.com/minhlucvan/factkeep/releases/download/";
/// The Macs a release carries an app for.
const TARGETS: &[&str] = &["aarch64-apple-darwin", "x86_64-apple-darwin"];
/// The folder below the person's home where the private key goes unless `--key-file` says otherwise.
const KEY_FOLDER: [&str; 2] = [".config", "factkeep"];
/// The name of the private key file outside the repository.
pub const KEY_FILE: &str = "update-key.secret";

/// The manifest the app reads, in the order of the design.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Manifest {
    version: String,
    published_at: String,
    notes: String,
    downloads: BTreeMap<String, Download>,
}

/// One Mac processor's zip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Download {
    url: String,
    size: u64,
    sha256: String,
}

/// What `update-key` wrote.
struct KeyPaths {
    public: PathBuf,
    private: PathBuf,
}

/// `cargo xtask update-key [--replace] [--key-file <path>]`.
pub fn update_key_command(root: &Path, args: Vec<String>) -> Result<(), String> {
    let mut replace = false;
    let mut key_file: Option<PathBuf> = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--replace" => replace = true,
            "--key-file" => {
                let path = args.next().ok_or("`--key-file` needs a path")?;
                key_file = Some(PathBuf::from(path));
            }
            other => {
                return Err(format!(
                    "`update-key` does not know `{other}`: use `cargo xtask update-key [--replace] [--key-file <path>]`"
                ));
            }
        }
    }
    let key_file = match key_file {
        Some(path) => path,
        None => default_key_file()?,
    };
    let written = update_key(root, &key_file, replace)?;
    if replace {
        println!(
            "replaced {PUBLIC_KEY}: an app that has the old public key refuses updates signed with the new private key"
        );
    }
    println!("wrote the public update key to {}", notes::relative(root, &written.public));
    println!("wrote the private update key to {}", written.private.display());
    println!(
        "copy the contents of that file into the GitHub secret {SECRET} in the `release` environment, which has a required reviewer"
    );
    println!("keep the private key outside the repository, and never paste it into a file, a log or a chat");
    Ok(())
}

/// Where the private key goes when `--key-file` is not given.
fn default_key_file() -> Result<PathBuf, String> {
    let home = env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .ok_or("HOME is not set: set it or pass `--key-file <path outside the repository>`")?;
    let mut path = PathBuf::from(home);
    for part in KEY_FOLDER {
        path.push(part);
    }
    path.push(KEY_FILE);
    Ok(path)
}

/// Writes a new keypair once: the public key in the repository and the private key outside it.
fn update_key(root: &Path, key_file: &Path, replace: bool) -> Result<KeyPaths, String> {
    let public = root.join(PUBLIC_KEY);
    if public.exists() && !replace {
        return Err(format!(
            "{PUBLIC_KEY} already exists: the update key is made once. If you really mean to replace it, pass `--replace`, but an app that has the old public key refuses updates signed with a new one"
        ));
    }
    let root_real = real(root).map_err(|error| format!("cannot read {}: {error}", root.display()))?;
    let key_real = real(key_file).map_err(|error| format!("cannot read {}: {error}", key_file.display()))?;
    if key_real.starts_with(&root_real) {
        return Err(format!(
            "the private key must be written outside the repository, not at {}: pass `--key-file` with a path outside it",
            key_real.display()
        ));
    }
    if key_real.exists() {
        return Err(format!(
            "{} already exists: move it away or pass `--key-file` for another place, so the old private key is not lost",
            key_real.display()
        ));
    }
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).map_err(|error| format!("no random source for the update key: {error}"))?;
    let signing = SigningKey::from_bytes(&seed);
    let public_text = BASE64_STANDARD.encode(signing.verifying_key().to_bytes());
    let private_text = BASE64_STANDARD.encode(seed);
    let parent =
        key_real.parent().ok_or_else(|| format!("{} has no folder to write to", key_real.display()))?;
    make_private_folder(parent).map_err(|error| format!("cannot make {}: {error}", parent.display()))?;
    write_private_key(&key_real, format!("{private_text}\n").as_bytes())
        .map_err(|error| format!("cannot write {}: {error}", key_real.display()))?;
    if let Some(parent) = public.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("cannot make {}: {error}", parent.display()))?;
    }
    fs::write(&public, format!("{public_text}\n"))
        .map_err(|error| format!("cannot write {}: {error}", public.display()))?;
    Ok(KeyPaths { public, private: key_real })
}

#[cfg(unix)]
fn make_private_folder(folder: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt as _;
    fs::DirBuilder::new().recursive(true).mode(0o700).create(folder)
}

#[cfg(not(unix))]
fn make_private_folder(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)
}

#[cfg(unix)]
fn write_private_key(path: &Path, text: &[u8]) -> io::Result<()> {
    use std::io::Write as _;
    use std::os::unix::fs::OpenOptionsExt as _;
    let mut file = fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)?;
    file.write_all(text)
}

#[cfg(not(unix))]
fn write_private_key(path: &Path, text: &[u8]) -> io::Result<()> {
    use std::io::Write as _;
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(text)
}

/// `cargo xtask release-manifest [--version <version>] [--dist <folder>] [--notes <file>] [--published-at <RFC 3339>]`.
pub fn release_manifest_command(root: &Path, args: Vec<String>) -> Result<(), String> {
    let mut version = None;
    let mut dist = None;
    let mut notes_file = None;
    let mut published_at = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--version" => version = Some(value(&mut args, "--version")?),
            "--dist" => dist = Some(PathBuf::from(value(&mut args, "--dist")?)),
            "--notes" => notes_file = Some(PathBuf::from(value(&mut args, "--notes")?)),
            "--published-at" => published_at = Some(value(&mut args, "--published-at")?),
            other => {
                return Err(format!(
                    "`release-manifest` does not know `{other}`: use `cargo xtask release-manifest [--version <version>] [--dist <folder>] [--notes <file>] [--published-at <RFC 3339>]`"
                ));
            }
        }
    }
    let version =
        version.or_else(|| env::var("VERSION").ok()).filter(|version| !version.trim().is_empty()).ok_or(
            "no version: pass `--version <version>` or set VERSION to the tag version without the leading v",
        )?;
    let dist = dist.unwrap_or_else(|| root.join("dist"));
    let notes_file = notes_file.unwrap_or_else(|| root.join("notes.md"));
    let published_at = match published_at {
        Some(text) => text,
        None => now_utc()?,
    };
    let secret = env::var(SECRET).unwrap_or_default();
    let manifest = release_manifest(root, &dist, &notes_file, &version, &published_at, &secret)?;
    println!("wrote {} and {}", dist.join("latest.json").display(), dist.join("latest.json.sig").display());
    println!("the app reads {FEED}latest.json and {FEED}latest.json.sig");
    println!("version {} with {} downloads", manifest.version, manifest.downloads.len());
    Ok(())
}

fn value(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, String> {
    args.next().ok_or_else(|| format!("`{flag}` needs a value"))
}

/// Writes `latest.json` and `latest.json.sig`, after checking that the signature verifies.
fn release_manifest(
    root: &Path,
    dist: &Path,
    notes_file: &Path,
    version: &str,
    published_at: &str,
    secret: &str,
) -> Result<Manifest, String> {
    let signing = signing_key(secret)?;
    let committed = committed_key(root).map_err(|problem| format!("{PUBLIC_KEY}: {problem}"))?;
    if signing.verifying_key() != committed {
        return Err(format!(
            "{SECRET} does not match {PUBLIC_KEY}: an app with the committed public key would refuse this release. Copy the contents of the private key file that belongs to the committed public key into the secret"
        ));
    }
    let version = check_version(version)?;
    let published_at = format_time(published_at)?;
    let notes = fs::read_to_string(notes_file).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => {
            format!("{} is missing: write the changelog text of this version there", notes_file.display())
        }
        _ => format!("cannot read {}: {error}", notes_file.display()),
    })?;
    let notes = notes.trim_end_matches(['\r', '\n']).to_owned();
    if notes.trim().is_empty() {
        return Err(format!(
            "{} is empty: the manifest needs the notes of this version",
            notes_file.display()
        ));
    }
    let mut downloads = BTreeMap::new();
    for target in TARGETS {
        let name = format!("factkeep-desktop-{version}-{target}.zip");
        let path = dist.join(&name);
        let bytes = fs::read(&path).map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => {
                format!("{} is missing: build the desktop app for {target} first", path.display())
            }
            _ => format!("cannot read {}: {error}", path.display()),
        })?;
        let size = u64::try_from(bytes.len()).map_err(|_| format!("{} is too large", path.display()))?;
        let sha256: String = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
        let url = format!("{DOWNLOAD}v{version}/{name}");
        downloads.insert((*target).to_owned(), Download { url, size, sha256 });
    }
    let manifest = Manifest { version, published_at, notes, downloads };
    let mut bytes = serde_json::to_vec_pretty(&manifest)
        .map_err(|error| format!("cannot write the manifest: {error}"))?;
    bytes.push(b'\n');
    let signature = signing.sign(&bytes);
    let signature_text = format!("{}\n", BASE64_STANDARD.encode(signature.to_bytes()));
    verify_signature(&signing.verifying_key(), &bytes, &signature_text)?;
    fs::create_dir_all(dist).map_err(|error| format!("cannot make {}: {error}", dist.display()))?;
    let json_path = dist.join("latest.json");
    let sig_path = dist.join("latest.json.sig");
    fs::write(&json_path, &bytes)
        .map_err(|error| format!("cannot write {}: {error}", json_path.display()))?;
    fs::write(&sig_path, &signature_text)
        .map_err(|error| format!("cannot write {}: {error}", sig_path.display()))?;
    // Check what is on disk, not only what was in memory.
    let written =
        fs::read(&json_path).map_err(|error| format!("cannot read {}: {error}", json_path.display()))?;
    let written_signature = fs::read_to_string(&sig_path)
        .map_err(|error| format!("cannot read {}: {error}", sig_path.display()))?;
    verify_signature(&committed, &written, &written_signature)
        .map_err(|problem| format!("{} does not verify after writing: {problem}", sig_path.display()))?;
    Ok(manifest)
}

/// The private key from the secret, without ever printing it.
fn signing_key(secret: &str) -> Result<SigningKey, String> {
    let text = secret.trim();
    if text.is_empty() {
        return Err(format!(
            "{SECRET} is not set: copy the contents of the private update key file into the {SECRET} secret of the `release` environment"
        ));
    }
    let wrong = || {
        format!(
            "{SECRET} is not base64 of a 32-byte Ed25519 private key: copy the contents of the private update key file into it"
        )
    };
    let bytes = BASE64_STANDARD.decode(text).map_err(|_| wrong())?;
    let seed: [u8; 32] = bytes.try_into().map_err(|_| wrong())?;
    Ok(SigningKey::from_bytes(&seed))
}

/// The public key committed in the repository.
pub fn committed_key(root: &Path) -> Result<VerifyingKey, String> {
    let text = fs::read_to_string(root.join(PUBLIC_KEY)).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => "it is missing".to_owned(),
        _ => format!("it cannot be read: {error}"),
    })?;
    parse_public_key(&text)
}

fn parse_public_key(text: &str) -> Result<VerifyingKey, String> {
    let wrong = || "it is not base64 of a 32-byte Ed25519 public key".to_owned();
    let bytes = BASE64_STANDARD.decode(text.trim()).map_err(|_| wrong())?;
    let bytes: [u8; 32] = bytes.try_into().map_err(|_| wrong())?;
    VerifyingKey::from_bytes(&bytes)
        .map_err(|_| "those 32 bytes are not a valid Ed25519 public key".to_owned())
}

/// Checks that the bundled signature is base64 of 64 bytes and verifies these exact bytes.
fn verify_signature(public: &VerifyingKey, bytes: &[u8], signature_text: &str) -> Result<(), String> {
    let raw = BASE64_STANDARD
        .decode(signature_text.trim())
        .map_err(|_| "the signature is not base64".to_owned())?;
    let raw: [u8; 64] = raw.try_into().map_err(|_| "the signature is not 64 bytes".to_owned())?;
    let signature = Signature::from_bytes(&raw);
    public
        .verify_strict(bytes, &signature)
        .map_err(|_| "the signature does not verify with this public key".to_owned())
}

fn check_version(version: &str) -> Result<String, String> {
    let version = version.trim();
    if let Some(without) = version.strip_prefix('v') {
        return Err(format!(
            "version `{version}` starts with `v`: use the version without it, such as `{without}`"
        ));
    }
    let right = !version.is_empty()
        && version.starts_with(|first: char| first.is_ascii_digit())
        && version.chars().all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '-' | '+'));
    if !right {
        return Err(format!(
            "`{version}` is not a version such as 0.5.1: use the tag version without the leading v"
        ));
    }
    Ok(version.to_owned())
}

fn format_time(text: &str) -> Result<String, String> {
    let moment: jiff::Timestamp =
        text.parse().map_err(|_| format!("`{text}` is not an RFC 3339 time such as 2027-01-15T00:00:00Z"))?;
    Ok(moment.strftime("%Y-%m-%dT%H:%M:%SZ").to_string())
}

fn now_utc() -> Result<String, String> {
    Ok(jiff::Timestamp::now().strftime("%Y-%m-%dT%H:%M:%SZ").to_string())
}

/// The update key check: a valid public key is committed, and its private key is not in the repository.
pub fn key_check(root: &Path) -> io::Result<Vec<Finding>> {
    let mut findings = Vec::new();
    let key = match committed_key(root) {
        Ok(key) => Some(key),
        Err(problem) => {
            findings.push(Finding::new(
                PUBLIC_KEY,
                problem,
                "run `cargo xtask update-key` once and commit the public key it writes",
            ));
            None
        }
    };
    findings.extend(private_keys(root, key.as_ref())?);
    Ok(findings)
}

/// Looks in every file of the repository for the private half of the committed key, or a file named like it.
fn private_keys(root: &Path, key: Option<&VerifyingKey>) -> io::Result<Vec<Finding>> {
    let mut findings = Vec::new();
    let mut to_visit = vec![root.to_owned()];
    while let Some(folder) = to_visit.pop() {
        to_visit.extend(notes::folders(&folder)?.into_iter().filter(|inner| {
            let built = inner.ends_with("target") || inner.ends_with("node_modules");
            !built && !inner.ends_with(".git") && !inner.ends_with(".claude/worktrees")
        }));
        for file in notes::plain_files(&folder)? {
            let relative = notes::relative(root, &file);
            if relative == PUBLIC_KEY {
                continue;
            }
            let name = file.file_name().and_then(|name| name.to_str()).unwrap_or_default();
            if name == KEY_FILE || (name.starts_with("update-key.") && name != "update-key.txt") {
                findings.push(Finding::new(
                    relative,
                    "a file named like the update private key is in the repository",
                    "keep the private key outside the repository, where `cargo xtask update-key` writes it",
                ));
                continue;
            }
            let Some(key) = key else { continue };
            let text = String::from_utf8_lossy(&fs::read(&file)?).into_owned();
            for (index, line) in text.lines().enumerate() {
                if line_has_seed(line, key) {
                    findings.push(Finding::new(
                        format!("{relative}:{}", index + 1),
                        "the update private key is in the repository",
                        "remove it, keep the private key outside the repository, and make a new update key and secret if this one was committed",
                    ));
                    break;
                }
            }
        }
    }
    Ok(findings)
}

fn line_has_seed(line: &str, key: &VerifyingKey) -> bool {
    let mut token = String::new();
    for byte in line.bytes().chain(std::iter::once(b'\n')) {
        let part = byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=' | b'-' | b'_');
        if part {
            token.push(byte as char);
        } else {
            if !token.is_empty() && seed_matches(&token, key) {
                return true;
            }
            token.clear();
        }
    }
    false
}

fn seed_matches(token: &str, key: &VerifyingKey) -> bool {
    if !matches!(token.len(), 43 | 44 | 86 | 88) {
        return false;
    }
    let decoded = BASE64_STANDARD
        .decode(token)
        .or_else(|_| BASE64_STANDARD_NO_PAD.decode(token))
        .or_else(|_| BASE64_URL_SAFE.decode(token))
        .or_else(|_| BASE64_URL_SAFE_NO_PAD.decode(token));
    let Ok(bytes) = decoded else { return false };
    let seed: [u8; 32] = match bytes.len() {
        32 => match bytes.try_into() {
            Ok(seed) => seed,
            Err(_) => return false,
        },
        64 => match bytes[..32].try_into() {
            Ok(seed) => seed,
            Err(_) => return false,
        },
        _ => return false,
    };
    SigningKey::from_bytes(&seed).verifying_key() == *key
}

/// A path with no `.` or `..`, and a real path where its existing ancestors are resolved.
fn real(path: &Path) -> io::Result<PathBuf> {
    let absolute = if path.is_absolute() { path.to_owned() } else { env::current_dir()?.join(path) };
    let absolute = clean(&absolute);
    let mut ancestor = absolute.as_path();
    let mut tail: Vec<OsString> = Vec::new();
    while !ancestor.exists() {
        let (Some(parent), Some(name)) = (ancestor.parent(), ancestor.file_name()) else {
            return Ok(absolute);
        };
        tail.push(name.to_os_string());
        ancestor = parent;
    }
    let mut found = ancestor.canonicalize()?;
    for name in tail.into_iter().rev() {
        found.push(name);
    }
    Ok(found)
}

fn clean(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const VERSION: &str = "9.8.7";
    const PUBLISHED: &str = "2027-01-15T00:00:00Z";
    const NOTES: &str = "## What changed\n\n- A test release.\n";

    fn test_key() -> SigningKey {
        SigningKey::from_bytes(&[7u8; 32])
    }

    fn public_text(key: &SigningKey) -> String {
        format!("{}\n", BASE64_STANDARD.encode(key.verifying_key().to_bytes()))
    }

    fn secret_text(key: &SigningKey) -> String {
        BASE64_STANDARD.encode(key.to_bytes())
    }

    /// A repository whose committed public key is the key given.
    fn repo(key: &SigningKey) -> tempfile::TempDir {
        let folder = tempfile::tempdir().unwrap();
        fs::create_dir_all(folder.path().join("desktop")).unwrap();
        fs::write(folder.path().join(PUBLIC_KEY), public_text(key)).unwrap();
        folder
    }

    fn make_dist(root: &Path, version: &str) -> PathBuf {
        let dist = root.join("dist");
        fs::create_dir_all(&dist).unwrap();
        for (index, target) in TARGETS.iter().enumerate() {
            let bytes = format!("invented zip for {target} number {index}\n").repeat(index + 2);
            fs::write(dist.join(format!("factkeep-desktop-{version}-{target}.zip")), bytes).unwrap();
        }
        dist
    }

    fn write_notes(root: &Path) -> PathBuf {
        let path = root.join("notes.md");
        fs::write(&path, NOTES).unwrap();
        path
    }

    #[test]
    fn update_key_writes_a_valid_public_key_and_a_usable_private_key() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().join("repo");
        fs::create_dir_all(&root).unwrap();
        let private = tempfile::tempdir().unwrap();
        let key_file = private.path().join(KEY_FILE);
        let written = update_key(&root, &key_file, false).unwrap();
        assert_eq!(written.public, root.join(PUBLIC_KEY));
        assert!(written.private.starts_with(private.path().canonicalize().unwrap()));
        let public_text = fs::read_to_string(&written.public).unwrap();
        assert!(public_text.ends_with('\n'));
        assert_eq!(public_text.lines().count(), 1);
        let public_bytes: [u8; 32] = BASE64_STANDARD.decode(public_text.trim()).unwrap().try_into().unwrap();
        let public = VerifyingKey::from_bytes(&public_bytes).unwrap();
        let private_text = fs::read_to_string(&written.private).unwrap();
        assert!(private_text.ends_with('\n'));
        assert_eq!(private_text.lines().count(), 1);
        let seed: [u8; 32] = BASE64_STANDARD.decode(private_text.trim()).unwrap().try_into().unwrap();
        let signing = SigningKey::from_bytes(&seed);
        assert_eq!(signing.verifying_key(), public);
        let message = b"a manifest for a test";
        let signature = signing.sign(message);
        assert!(public.verify_strict(message, &signature).is_ok());
        assert_ne!(private_text.trim(), public_text.trim());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = fs::metadata(&written.private).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
    }

    #[test]
    fn update_key_refuses_to_overwrite_a_key_without_replace() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().join("repo");
        fs::create_dir_all(&root).unwrap();
        let private = tempfile::tempdir().unwrap();
        let key_file = private.path().join(KEY_FILE);
        update_key(&root, &key_file, false).unwrap();
        let before = fs::read(root.join(PUBLIC_KEY)).unwrap();
        let error = match update_key(&root, &key_file, false) {
            Ok(_) => panic!("a second key must be refused without --replace"),
            Err(error) => error,
        };
        assert!(error.contains("already exists"), "{error}");
        assert_eq!(before, fs::read(root.join(PUBLIC_KEY)).unwrap());
        // With --replace the public key changes; the existing private key file is still not overwritten.
        let other = private.path().join("other.secret");
        update_key(&root, &other, true).unwrap();
        assert_ne!(before, fs::read(root.join(PUBLIC_KEY)).unwrap());
        let error = match update_key(&root, &other, true) {
            Ok(_) => panic!("an existing private key file must not be overwritten"),
            Err(error) => error,
        };
        assert!(error.contains("already exists"), "{error}");
    }

    #[test]
    fn update_key_refuses_a_private_key_inside_the_repository() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().join("repo");
        fs::create_dir_all(&root).unwrap();
        let inside = root.join(KEY_FILE);
        let error = match update_key(&root, &inside, false) {
            Ok(_) => panic!("a private key inside the repository must be refused"),
            Err(error) => error,
        };
        assert!(error.contains("outside the repository"), "{error}");
        assert!(!inside.exists());
        assert!(!root.join(PUBLIC_KEY).exists());
    }

    /// Scenario: desktop-update: A manifest made by hand
    #[test]
    fn release_manifest_writes_sizes_hashes_and_a_verifying_signature() {
        let signed = test_key();
        let folder = repo(&signed);
        let root = folder.path();
        let dist = make_dist(root, VERSION);
        let notes = write_notes(root);
        let manifest =
            release_manifest(root, &dist, &notes, VERSION, PUBLISHED, &secret_text(&signed)).unwrap();
        assert_eq!(manifest.version, VERSION);
        assert_eq!(manifest.published_at, PUBLISHED);
        assert_eq!(manifest.notes, NOTES.trim_end_matches('\n'));
        let bytes = fs::read(dist.join("latest.json")).unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(parsed["version"], VERSION);
        assert_eq!(parsed["published_at"], PUBLISHED);
        assert_eq!(parsed["notes"], NOTES.trim_end_matches('\n'));
        let downloads = parsed["downloads"].as_object().unwrap();
        assert_eq!(downloads.len(), 2);
        for target in TARGETS {
            let zip = dist.join(format!("factkeep-desktop-{VERSION}-{target}.zip"));
            let zip_bytes = fs::read(&zip).unwrap();
            let entry = &downloads[*target];
            assert_eq!(
                entry["url"],
                format!(
                    "https://github.com/minhlucvan/factkeep/releases/download/v{VERSION}/factkeep-desktop-{VERSION}-{target}.zip"
                )
            );
            assert_eq!(entry["size"], zip_bytes.len() as u64);
            let sha: String = Sha256::digest(&zip_bytes).iter().map(|byte| format!("{byte:02x}")).collect();
            assert_eq!(entry["sha256"], sha);
        }
        // The signature file is one line of base64 and verifies the exact bytes.
        let signature_text = fs::read_to_string(dist.join("latest.json.sig")).unwrap();
        assert!(signature_text.ends_with('\n'));
        assert_eq!(signature_text.lines().count(), 1);
        let raw: [u8; 64] = BASE64_STANDARD.decode(signature_text.trim()).unwrap().try_into().unwrap();
        let signature = Signature::from_bytes(&raw);
        signed.verifying_key().verify_strict(&bytes, &signature).unwrap();
        // A tampered manifest, a tampered signature, or another key does not verify.
        let mut tampered = bytes.clone();
        tampered[0] ^= b' ';
        assert!(signed.verifying_key().verify_strict(&tampered, &signature).is_err());
        assert!(verify_signature(&signed.verifying_key(), &tampered, &signature_text).is_err());
        let mut bad_signature = raw;
        bad_signature[0] ^= 1;
        let bad_text = format!("{}\n", BASE64_STANDARD.encode(bad_signature));
        assert!(verify_signature(&signed.verifying_key(), &bytes, &bad_text).is_err());
        let other = SigningKey::from_bytes(&[8u8; 32]);
        assert!(other.verifying_key().verify_strict(&bytes, &signature).is_err());
        // The committed public key of this test repository is the test key, so it verifies.
        let committed = committed_key(root).unwrap();
        assert_eq!(committed, signed.verifying_key());
        verify_signature(&committed, &bytes, &signature_text).unwrap();
    }

    /// Scenario: desktop-update: The signing key is missing
    #[test]
    fn release_manifest_needs_the_secret_notes_and_both_zips() {
        let signed = test_key();
        let folder = repo(&signed);
        let root = folder.path();
        let dist = make_dist(root, VERSION);
        let notes = write_notes(root);
        for secret in ["", "   ", "not base64!", &BASE64_STANDARD.encode([1u8; 16])] {
            let error = match release_manifest(root, &dist, &notes, VERSION, PUBLISHED, secret) {
                Ok(_) => panic!("a bad secret must be refused"),
                Err(error) => error,
            };
            assert!(error.contains(SECRET), "{error}");
            if !secret.trim().is_empty() {
                assert!(!error.contains(secret.trim()), "the secret must not be printed: {error}");
            }
            assert!(!dist.join("latest.json").exists());
            assert!(!dist.join("latest.json.sig").exists());
        }
        // A valid key other than the committed one is refused before writing.
        let other = SigningKey::from_bytes(&[9u8; 32]);
        let error = match release_manifest(root, &dist, &notes, VERSION, PUBLISHED, &secret_text(&other)) {
            Ok(_) => panic!("a key that does not match the committed public key must be refused"),
            Err(error) => error,
        };
        assert!(error.contains(PUBLIC_KEY), "{error}");
        assert!(!dist.join("latest.json").exists());
        // Missing or empty notes.
        fs::remove_file(&notes).unwrap();
        let error = match release_manifest(root, &dist, &notes, VERSION, PUBLISHED, &secret_text(&signed)) {
            Ok(_) => panic!("missing notes must be refused"),
            Err(error) => error,
        };
        assert!(error.contains("notes.md"), "{error}");
        fs::write(&notes, "  \n").unwrap();
        let error = match release_manifest(root, &dist, &notes, VERSION, PUBLISHED, &secret_text(&signed)) {
            Ok(_) => panic!("empty notes must be refused"),
            Err(error) => error,
        };
        assert!(error.contains("empty"), "{error}");
        write_notes(root);
        // Missing zip for one processor.
        let missing = format!("factkeep-desktop-{VERSION}-x86_64-apple-darwin.zip");
        fs::remove_file(dist.join(&missing)).unwrap();
        let error = match release_manifest(root, &dist, &notes, VERSION, PUBLISHED, &secret_text(&signed)) {
            Ok(_) => panic!("a missing zip must be refused"),
            Err(error) => error,
        };
        assert!(error.contains(&missing), "{error}");
        assert!(!dist.join("latest.json").exists());
        // A version with a leading v is refused.
        let error = match release_manifest(root, &dist, &notes, "v9.8.7", PUBLISHED, &secret_text(&signed)) {
            Ok(_) => panic!("a version with a leading v must be refused"),
            Err(error) => error,
        };
        assert!(error.contains("starts with"), "{error}");
    }

    #[test]
    fn the_committed_public_key_verifies_only_a_manifest_signed_by_its_key() {
        let signed = test_key();
        let folder = repo(&signed);
        let root = folder.path();
        let dist = make_dist(root, VERSION);
        let notes = write_notes(root);
        release_manifest(root, &dist, &notes, VERSION, PUBLISHED, &secret_text(&signed)).unwrap();
        let bytes = fs::read(dist.join("latest.json")).unwrap();
        let sig = fs::read_to_string(dist.join("latest.json.sig")).unwrap();
        // Where the committed key is the test key, verification passes.
        verify_signature(&committed_key(root).unwrap(), &bytes, &sig).unwrap();
        // Where another key is committed, the same manifest is refused.
        let other = SigningKey::from_bytes(&[42u8; 32]);
        let other_folder = repo(&other);
        assert!(verify_signature(&committed_key(other_folder.path()).unwrap(), &bytes, &sig).is_err());
        // The real repository's committed key is not the test key, so it refuses this test manifest.
        let real_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let real = committed_key(real_root).unwrap();
        assert_ne!(real, signed.verifying_key());
        assert!(verify_signature(&real, &bytes, &sig).is_err());
    }

    #[test]
    fn published_at_is_written_in_utc_seconds() {
        assert_eq!(format_time("2027-01-15T00:00:00Z").unwrap(), "2027-01-15T00:00:00Z");
        assert_eq!(format_time("2027-01-15T07:00:00+07:00").unwrap(), "2027-01-15T00:00:00Z");
        assert!(format_time("yesterday").is_err());
        let now = now_utc().unwrap();
        assert_eq!(now.len(), 20, "{now}");
        assert!(now.ends_with('Z'), "{now}");
    }

    #[test]
    fn the_update_key_check_reads_the_public_key() {
        let signed = test_key();
        let folder = repo(&signed);
        let root = folder.path();
        assert!(key_check(root).unwrap().is_empty());
        // y = 2 is not a valid point of the curve.
        let mut not_a_point = [0u8; 32];
        not_a_point[0] = 2;
        assert!(VerifyingKey::from_bytes(&not_a_point).is_err());
        for bad in [
            "not base64\n".to_owned(),
            format!("{}\n", BASE64_STANDARD.encode(not_a_point)),
            format!("{}\n", BASE64_STANDARD.encode([1u8; 31])),
        ] {
            fs::write(root.join(PUBLIC_KEY), bad).unwrap();
            let found = key_check(root).unwrap();
            assert_eq!(found.len(), 1, "{found:?}");
            assert_eq!(found[0].at, PUBLIC_KEY);
        }
        fs::remove_file(root.join(PUBLIC_KEY)).unwrap();
        let found = key_check(root).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].at, PUBLIC_KEY);
    }

    #[test]
    fn the_update_key_check_finds_the_private_key_in_the_repository() {
        let signed = test_key();
        let folder = repo(&signed);
        let root = folder.path();
        // The private key pasted into a file is found, even next to other text.
        fs::write(root.join("notes.txt"), format!("key: {}\n", secret_text(&signed))).unwrap();
        let found = key_check(root).unwrap();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].at.starts_with("notes.txt:"), "{found:?}");
        fs::remove_file(root.join("notes.txt")).unwrap();
        // A private key for another pair is not this update key.
        fs::write(
            root.join("test-key.txt"),
            format!("{}\n", secret_text(&SigningKey::from_bytes(&[3u8; 32]))),
        )
        .unwrap();
        assert!(key_check(root).unwrap().is_empty());
        fs::remove_file(root.join("test-key.txt")).unwrap();
        // A file named like the private key is found before its contents.
        fs::write(root.join("desktop/update-key.secret"), format!("{}\n", secret_text(&signed))).unwrap();
        let found = key_check(root).unwrap();
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].at, "desktop/update-key.secret");
        fs::remove_file(root.join("desktop/update-key.secret")).unwrap();
        // Build output is not searched.
        fs::create_dir_all(root.join("target")).unwrap();
        fs::write(root.join("target/leak.txt"), format!("{}\n", secret_text(&signed))).unwrap();
        assert!(key_check(root).unwrap().is_empty());
    }

    /// Scenario: desktop-update: A draft release
    #[test]
    fn the_draft_job_writes_the_manifest_and_attaches_it_beside_the_release_files() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release.yml");
        let workflow = fs::read_to_string(&path).unwrap();
        let draft = workflow.split_once("\n  draft:\n").expect("the workflow has a draft job").1;
        // Only a reviewer of the release environment can reach the update key.
        assert!(
            draft.contains("environment: release"),
            "the draft job does not wait in the release environment"
        );
        // A missing key stops the job before any draft is made, and names the secret.
        let secret_step =
            draft.find("The update key secret is there").expect("the draft job checks the secret first");
        let secret_end = draft[secret_step..].find("- name:").map_or(draft.len(), |at| secret_step + at);
        let check = &draft[secret_step..secret_end];
        assert!(check.contains("secrets.FACTKEEP_UPDATE_KEY"), "{check}");
        assert!(check.contains("-z \"$FACTKEEP_UPDATE_KEY\""), "{check}");
        assert!(check.contains("exit 1"), "{check}");
        assert!(check.contains(SECRET), "{check}");
        // The manifest is made from the tagged repository, the downloaded zips and notes.md, and attached with dist/*.
        let manifest =
            draft.find("cargo xtask release-manifest").expect("the draft job runs release-manifest");
        assert!(secret_step < manifest, "the secret is checked before the manifest is made");
        assert!(draft[..manifest].contains("actions/checkout"), "the tagged repository is not checked out");
        assert!(draft.contains("secrets.FACTKEEP_UPDATE_KEY"), "release-manifest gets no key");
        assert!(draft.contains("sha256sum factkeep-* > SHA256SUMS"), "SHA256SUMS changed");
        let create = draft.find("gh release create").expect("the draft job creates the release");
        assert!(draft[create..].contains("dist/*"), "the manifest is not attached with the other files");
        // The manifest and its signature are written next to the zips, in dist/.
        let dist = draft.find("path: dist").expect("the artifacts are downloaded into dist/");
        assert!(dist < manifest, "the manifest is made before the zips are there");
    }

    /// Scenario: desktop-update: Manual download still works
    #[test]
    fn a_manual_download_gets_the_same_zips_and_checksums_and_only_the_manifest_beside_them() {
        let signed = test_key();
        let folder = repo(&signed);
        let root = folder.path();
        let dist = make_dist(root, VERSION);
        let notes = write_notes(root);
        // What a release held before this change: the two zips and SHA256SUMS.
        let mut before: Vec<(String, Vec<u8>)> = Vec::new();
        let mut checksums = String::new();
        for target in TARGETS {
            let name = format!("factkeep-desktop-{VERSION}-{target}.zip");
            let bytes = fs::read(dist.join(&name)).unwrap();
            let sha: String = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
            checksums.push_str(&format!("{sha}  {name}\n"));
            before.push((name, bytes));
        }
        fs::write(dist.join("SHA256SUMS"), &checksums).unwrap();
        release_manifest(root, &dist, &notes, VERSION, PUBLISHED, &secret_text(&signed)).unwrap();
        // Each zip and SHA256SUMS are the same bytes, so a manual download still works as it did.
        for (name, bytes) in &before {
            assert_eq!(&fs::read(dist.join(name)).unwrap(), bytes, "{name}");
        }
        assert_eq!(fs::read_to_string(dist.join("SHA256SUMS")).unwrap(), checksums);
        // The manifest and its signature are only added beside them.
        let mut names: Vec<String> = fs::read_dir(&dist)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        let mut wanted: Vec<String> = before.iter().map(|(name, _)| name.clone()).collect();
        wanted.extend(["latest.json".to_owned(), "latest.json.sig".to_owned(), "SHA256SUMS".to_owned()]);
        wanted.sort();
        assert_eq!(names, wanted);
    }
}
