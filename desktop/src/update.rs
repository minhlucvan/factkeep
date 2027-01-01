//! The updater: check the public release feed, verify and stage a newer app, and swap it into place.
//!
//! Only the shell runs this: the menu, the checks it starts by itself and its own native dialogs. No page can call it,
//! and no Tauri capability or page command is added for it.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use std::{env, thread};

use base64::Engine;
use ed25519_dalek::{Signature, VerifyingKey};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};

use crate::Shell;
use crate::mac;

/// Where the app learns of a newer release.
const FEED: &str = "https://github.com/minhlucvan/factkeep/releases/latest/download/latest.json";
/// The only place a manifest may name a download: this repository's releases, over HTTPS.
const DOWNLOADS: &str = "https://github.com/minhlucvan/factkeep/releases/download/";
/// The public half of the update key, committed in the repository.
const KEY: &str = include_str!("../update-key.txt");
/// The app bundle inside a release zip, and inside the staging folder.
const APP: &str = "Factkeep.app";
/// The hidden folder beside the running app while the swap is made.
const STAGE: &str = ".factkeep-update";
/// About five seconds after the window opens, the first check runs.
const SOON: Duration = Duration::from_secs(5);
/// While the app runs, it asks again once a day.
const DAILY: Duration = Duration::from_secs(24 * 60 * 60);
/// The manifest and its signature are small and bounded.
const MANIFEST_MOST: u64 = 512 * 1024;
const SIGNATURE_MOST: u64 = 4096;

const CHECK_FAILED: &str = "Factkeep could not check for updates";
const UPDATE_FAILED: &str = "Factkeep could not update";
const UP_TO_DATE: &str = "Factkeep is up to date";
const BUSY_TITLE: &str = "Factkeep is already checking for updates";
const BUSY_SAYS: &str =
    "Factkeep is already checking or downloading an update. Wait for it to finish, then try again.";
const READY_SAYS: &str = "Restart Now quits Factkeep and opens the new version. Later keeps this version running; the next \
                          start opens the new version.";

/// What the release manifest says, as `cargo xtask release-manifest` writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct Manifest {
    version: String,
    #[serde(default)]
    published_at: String,
    #[serde(default)]
    notes: String,
    downloads: BTreeMap<String, Download>,
}

/// One Mac processor's zip.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct Download {
    url: String,
    size: u64,
    sha256: String,
}

/// What one check needs to know: where the app runs, what it is, and where the feed is.
struct UpdateEnv {
    data: PathBuf,
    running_bundle: PathBuf,
    current_version: String,
    feed: String,
    key: String,
    target: String,
    /// The origin of a local test feed, while a trial build uses one. None in a release build.
    trial_base: Option<String>,
    allow_http: bool,
}

/// Whether a check or a download is already running. Only one runs at a time.
#[derive(Default)]
pub struct Gate {
    busy: AtomicBool,
}

impl Gate {
    fn begin(&self) -> Option<Lease<'_>> {
        self.busy.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).ok().map(|_| Lease(self))
    }

    fn end(&self) {
        self.busy.store(false, Ordering::SeqCst);
    }
}

/// Gives the gate back when a check or a download ends, however it ends.
struct Lease<'a>(&'a Gate);

impl Drop for Lease<'_> {
    fn drop(&mut self) {
        self.0.end();
    }
}

/// How the updater talks to the person. A test answers in place of the native dialogs.
trait Talk {
    /// Asks a question; true is the first button.
    fn ask(&self, title: &str, says: &str, yes: &str, no: &str) -> bool;
    /// Says something with one button.
    fn tell(&self, title: &str, says: &str);
}

struct MacTalk<'a>(&'a AppHandle);

impl Talk for MacTalk<'_> {
    fn ask(&self, title: &str, says: &str, yes: &str, no: &str) -> bool {
        mac::ask(self.0, title, says, yes, no)
    }

    fn tell(&self, title: &str, says: &str) {
        mac::tell(self.0, title, says);
    }
}

/// What a check found.
enum Checked {
    Current,
    Newer(Manifest),
}

/// Starts the automatic checks: about five seconds after the window opens, then once a day.
pub fn start(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        thread::sleep(SOON);
        loop {
            check(&app, false);
            thread::sleep(DAILY);
        }
    });
}

/// Checks at once, because the person chose **Check for Updates…**.
pub fn check_now(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || check(&app, true));
}

fn check(app: &AppHandle, manual: bool) {
    let shell = app.state::<Shell>();
    let env = match env_for(&shell) {
        Ok(env) => env,
        Err(error) => {
            if manual {
                mac::tell(app, CHECK_FAILED, &error);
            } else {
                eprintln!("Factkeep could not check for updates: {error}");
            }
            return;
        }
    };
    let talk = MacTalk(app);
    let restart = || crate::restart(app);
    start_check(&talk, &env, manual, &restart, &shell.updates);
}

/// Runs one check and what follows from it, unless another is already running.
fn start_check(talk: &dyn Talk, env: &UpdateEnv, manual: bool, restart: &dyn Fn(), gate: &Gate) {
    let Some(_lease) = gate.begin() else {
        if manual {
            talk.tell(BUSY_TITLE, BUSY_SAYS);
        }
        return;
    };
    check_and_offer(talk, env, manual, restart);
}

fn check_and_offer(talk: &dyn Talk, env: &UpdateEnv, manual: bool, restart: &dyn Fn()) {
    let checked = match check_feed(env) {
        Ok(checked) => checked,
        Err(error) => {
            if manual {
                talk.tell(CHECK_FAILED, &error);
            } else {
                eprintln!("Factkeep could not check for updates: {error}");
            }
            return;
        }
    };
    match checked {
        Checked::Current => {
            if manual {
                talk.tell(UP_TO_DATE, &up_to_date(&env.current_version));
            }
        }
        Checked::Newer(manifest) => {
            if !talk.ask(&offer_title(&manifest.version), &offer_says(&manifest), "Update", "Later") {
                cleanup_pending(env);
                return;
            }
            match install(env, &manifest) {
                Ok(()) => {
                    if talk.ask(&ready_title(&manifest.version), READY_SAYS, "Restart Now", "Later") {
                        restart();
                    }
                }
                Err(error) => talk.tell(UPDATE_FAILED, &error),
            }
        }
    }
}

/// The feed and key a build reads, and whether a trial build allows a local HTTP feed.
fn feed_address() -> (String, Option<String>, bool) {
    #[cfg(feature = "trial")]
    if let Some(feed) = crate::trial::update_feed() {
        let base = local_http_base(&feed);
        let allow_http = base.is_some();
        return (feed, base, allow_http);
    }
    (FEED.to_owned(), None, false)
}

fn public_key() -> String {
    #[cfg(feature = "trial")]
    if let Some(key) = crate::trial::update_key() {
        return key;
    }
    KEY.to_owned()
}

/// The origin of a local HTTP feed, while a trial test uses one. A release build never does.
#[cfg(any(feature = "trial", test))]
fn local_http_base(feed: &str) -> Option<String> {
    let rest = feed.strip_prefix("http://")?;
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    let loopback = authority == "127.0.0.1"
        || authority.starts_with("127.0.0.1:")
        || authority == "localhost"
        || authority.starts_with("localhost:")
        || authority == "[::1]"
        || authority.starts_with("[::1]:");
    if !loopback || path.contains("..") {
        return None;
    }
    Some(format!("http://{authority}/"))
}

fn env_for(shell: &Shell) -> Result<UpdateEnv, String> {
    if let Some(says) = system_message(cfg!(target_os = "macos")) {
        return Err(says.to_owned());
    }
    let exe =
        env::current_exe().map_err(|error| format!("Factkeep could not find where it runs: {error}"))?;
    let bundle = running_bundle(&exe).ok_or_else(|| not_packed().to_owned())?;
    let current_version = bundle_version(&bundle).unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned());
    let target = this_target()?;
    let (feed, trial_base, allow_http) = feed_address();
    Ok(UpdateEnv {
        data: shell.data().to_path_buf(),
        running_bundle: bundle,
        current_version,
        feed,
        key: public_key(),
        target: target.to_owned(),
        trial_base,
        allow_http,
    })
}

/// The updater runs only on macOS. Elsewhere it says so.
fn system_message(is_mac: bool) -> Option<&'static str> {
    (!is_mac).then_some("Factkeep updates itself on macOS only.")
}

/// Where a program runs, when it runs from inside a packed `Factkeep.app`.
fn running_bundle(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    let packed = macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && bundle.extension()? == "app"
        && bundle.join("Contents/Info.plist").is_file();
    packed.then(|| bundle.to_path_buf())
}

fn not_packed() -> &'static str {
    "This copy is not the packed app: only the packed app updates itself. Run Factkeep from Factkeep.app to get \
     updates; nothing was changed."
}

/// The Mac processor a release carries a download for.
fn target_for(arch: &str) -> Option<&'static str> {
    match arch {
        "aarch64" => Some("aarch64-apple-darwin"),
        "x86_64" => Some("x86_64-apple-darwin"),
        _ => None,
    }
}

fn this_target() -> Result<&'static str, String> {
    let arch = env::consts::ARCH;
    target_for(arch).ok_or_else(|| {
        format!(
            "This Mac's processor ({arch}) is not one that Factkeep updates: releases cover Apple silicon and Intel \
             Macs. Factkeep updates itself on macOS only."
        )
    })
}

fn processor(target: &str) -> &'static str {
    match target {
        "aarch64-apple-darwin" => "Apple silicon",
        "x86_64-apple-darwin" => "Intel",
        _ => "an unsupported processor",
    }
}

fn choose_download<'a>(manifest: &'a Manifest, target: &str) -> Result<&'a Download, String> {
    manifest.downloads.get(target).ok_or_else(|| {
        format!(
            "This Mac is {} ({target}), and this release has no download for it. Nothing was changed; try the next \
             release or download a Mac release by hand.",
            processor(target)
        )
    })
}

/// Whether a manifest may name this download: a release of this repository over HTTPS, or under trial a local feed.
fn url_allowed(url: &str, trial_base: Option<&str>) -> bool {
    let clean =
        !url.is_empty() && !url.chars().any(|character| character.is_whitespace() || character.is_control());
    if !clean || url.contains("..") {
        return false;
    }
    if url.len() > DOWNLOADS.len() && url.starts_with(DOWNLOADS) {
        return true;
    }
    trial_base.is_some_and(|base| url.starts_with(base) && url.len() > base.len())
}

fn check_download_rule(download: &Download, trial_base: Option<&str>) -> Result<(), String> {
    if url_allowed(&download.url, trial_base) {
        return Ok(());
    }
    Err(format!(
        "The update manifest names a download that is not a Factkeep release over HTTPS ({}). The update was \
         refused; nothing was changed.",
        download.url
    ))
}

fn validate_sha_text(sha: &str) -> Result<(), String> {
    let sha = sha.trim();
    if sha.len() != 64 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!(
            "The update manifest names a SHA-256 that is not a SHA-256 ({sha}). The update was refused; nothing was \
             changed."
        ));
    }
    Ok(())
}

fn offer_title(version: &str) -> String {
    format!("Factkeep {version} is available")
}

fn offer_says(manifest: &Manifest) -> String {
    let notes = manifest.notes.trim();
    let tail = "Update Factkeep to this version? Later downloads nothing and asks again on the next start or the next \
                day.";
    if notes.is_empty() { tail.to_owned() } else { format!("{notes}\n\n{tail}") }
}

fn ready_title(version: &str) -> String {
    format!("Factkeep {version} is ready")
}

fn up_to_date(version: &str) -> String {
    format!("Factkeep {version} is the newest version.")
}

fn pending_paths(data: &Path) -> (PathBuf, PathBuf) {
    let updates = data.join("updates");
    (updates.join("latest.json.pending"), updates.join("latest.json.sig.pending"))
}

/// Downloads and checks the manifest. Nothing is kept when it is not a newer release for this Mac.
fn check_feed(env: &UpdateEnv) -> Result<Checked, String> {
    let updates = env.data.join("updates");
    fs::create_dir_all(&updates).map_err(|error| {
        format!(
            "Factkeep could not make the update folder {}: {error}. Nothing was changed.",
            updates.display()
        )
    })?;
    let (manifest_path, sig_path) = pending_paths(&env.data);
    let _ = fs::remove_file(&manifest_path);
    let _ = fs::remove_file(&sig_path);
    let done = check_feed_files(env, &manifest_path, &sig_path);
    if !matches!(done, Ok(Checked::Newer(_))) {
        cleanup_pending(env);
    }
    done
}

/// Removes the manifest and signature of a check that led to no update.
fn cleanup_pending(env: &UpdateEnv) {
    let (manifest, sig) = pending_paths(&env.data);
    let _ = fs::remove_file(manifest);
    let _ = fs::remove_file(sig);
    tidy(&env.data.join("updates"));
}

fn check_feed_files(env: &UpdateEnv, manifest_path: &Path, sig_path: &Path) -> Result<Checked, String> {
    let manifest = download_manifest(env, manifest_path, sig_path)?;
    let offered = Version::parse(&manifest.version).map_err(|error| {
        format!(
            "The update manifest names a version that is not a version ({}): {error}. The update was refused; nothing \
             was changed.",
            manifest.version
        )
    })?;
    let current = Version::parse(&env.current_version).map_err(|error| {
        format!("Factkeep's own version ({}) could not be read: {error}.", env.current_version)
    })?;
    if offered <= current {
        return Ok(Checked::Current);
    }
    let download = choose_download(&manifest, &env.target)?;
    check_download_rule(download, env.trial_base.as_deref())?;
    validate_sha_text(&download.sha256)?;
    if download.size == 0 {
        return Err(
            "The update manifest names a download of 0 bytes. The update was refused; nothing was changed."
                .to_owned(),
        );
    }
    Ok(Checked::Newer(manifest))
}

fn download_manifest(env: &UpdateEnv, manifest_path: &Path, sig_path: &Path) -> Result<Manifest, String> {
    let sig_url = format!("{}.sig", env.feed);
    fetch(&env.feed, manifest_path, MANIFEST_MOST, env.allow_http)
        .map_err(|why| format!("The update feed could not be reached: {why}"))?;
    fetch(&sig_url, sig_path, SIGNATURE_MOST, env.allow_http)
        .map_err(|why| format!("The update signature could not be downloaded from {sig_url}: {why}"))?;
    let bytes =
        fs::read(manifest_path).map_err(|error| format!("The update manifest could not be read: {error}"))?;
    let signature = fs::read_to_string(sig_path)
        .map_err(|error| format!("The update signature could not be read: {error}"))?;
    verify_manifest(&bytes, &signature, &env.key)
}

/// Checks the detached Ed25519 signature of the exact manifest bytes before reading the manifest.
fn verify_manifest(bytes: &[u8], sig_text: &str, key_text: &str) -> Result<Manifest, String> {
    let key = verifying_key(key_text)?;
    let signature = parse_signature(sig_text)?;
    key.verify_strict(bytes, &signature).map_err(|_| {
        "The update manifest is not signed by Factkeep. The update was refused; nothing was changed."
            .to_owned()
    })?;
    serde_json::from_slice(bytes).map_err(|error| {
        format!(
            "The update manifest could not be read: {error}. The update was refused; nothing was changed."
        )
    })
}

fn verifying_key(text: &str) -> Result<VerifyingKey, String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(text.trim())
        .map_err(|error| format!("The update public key is not valid base64: {error}"))?;
    let key: [u8; 32] = bytes.try_into().map_err(|_| "The update public key is not 32 bytes.".to_owned())?;
    VerifyingKey::from_bytes(&key).map_err(|_| "The update public key is not a valid Ed25519 key.".to_owned())
}

fn parse_signature(text: &str) -> Result<Signature, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(
            "The update has no signature from Factkeep. The update was refused; nothing was changed."
                .to_owned(),
        );
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(trimmed).map_err(|error| {
        format!("The update signature is not valid base64: {error}. The update was refused.")
    })?;
    let signature: [u8; 64] = bytes.try_into().map_err(|_| {
        "The update signature is not 64 bytes. The update was refused; nothing was changed.".to_owned()
    })?;
    Ok(Signature::from_bytes(&signature))
}

/// Downloads a file with the curl that macOS carries. A release build allows only HTTPS.
fn fetch(url: &str, to: &Path, limit: u64, allow_http: bool) -> Result<(), String> {
    let _ = fs::remove_file(to);
    let proto = if allow_http { "=http,https" } else { "=https" };
    let done = Command::new("/usr/bin/curl")
        .args(["--fail", "--location", "--silent", "--show-error", "--proto", proto, "--proto-redir", proto])
        .arg("--max-filesize")
        .arg(limit.to_string())
        .arg("--output")
        .arg(to)
        .arg("--url")
        .arg(url)
        .output()
        .map_err(|error| format!("curl could not run: {error}"))?;
    if done.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&done.stderr).trim().to_owned();
    let _ = fs::remove_file(to);
    Err(if why.is_empty() { format!("curl failed for {url}") } else { why })
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file =
        fs::File::open(path).map_err(|error| format!("The downloaded update could not be read: {error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("The downloaded update could not be read: {error}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    Ok(hex)
}

fn verify_archive(path: &Path, download: &Download) -> Result<(), String> {
    let size = fs::metadata(path)
        .map_err(|error| format!("The downloaded update could not be read: {error}"))?
        .len();
    if size != download.size {
        return Err(format!(
            "The downloaded update is {size} bytes, not {} bytes as the manifest names. The update was refused; \
             nothing was changed. Try again, or download Factkeep yourself from the release page.",
            download.size
        ));
    }
    let actual = sha256_file(path)?;
    let expected = download.sha256.trim().to_ascii_lowercase();
    if actual != expected {
        return Err("The downloaded update's SHA-256 does not match the manifest. It may have been changed on the way; \
                    the update was refused, and nothing was changed. Try again, or download Factkeep yourself from the \
                    release page."
            .to_owned());
    }
    Ok(())
}

fn run(command: &mut Command, what: &str) -> Result<String, String> {
    let done = command.output().map_err(|error| format!("{what} could not run: {error}"))?;
    if !done.status.success() {
        let why = String::from_utf8_lossy(&done.stderr).trim().to_owned();
        return Err(if why.is_empty() { format!("{what} failed") } else { format!("{what} failed: {why}") });
    }
    Ok(String::from_utf8_lossy(&done.stdout).trim().to_owned())
}

/// The short version that an app bundle's Info.plist says.
fn bundle_version(bundle: &Path) -> Option<String> {
    let plist = bundle.join("Contents/Info.plist");
    let out = Command::new("/usr/libexec/PlistBuddy")
        .args(["-c", "Print :CFBundleShortVersionString"])
        .arg(&plist)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let said = String::from_utf8(out.stdout).ok()?;
    let said = said.trim();
    (!said.is_empty()).then(|| said.to_owned())
}

/// Checks that the unpacked app is the one the manifest names: signed, its version, and its `factkeep --version`.
fn verify_unpacked(app: &Path, version: &str) -> Result<(), String> {
    let signed = Command::new("/usr/bin/codesign").args(["--verify", "--deep", "--strict"]).arg(app).output();
    match signed {
        Ok(done) if done.status.success() => {}
        Ok(done) => {
            let why = String::from_utf8_lossy(&done.stderr).trim().to_owned();
            let why = if why.is_empty() { String::new() } else { format!(": {why}") };
            return Err(format!(
                "The new app's code signature does not verify{why}. The update was refused; nothing was changed. Try \
                 again, or download Factkeep yourself from the release page."
            ));
        }
        Err(error) => {
            return Err(format!(
                "The new app's code signature could not be checked: {error}. The update was refused; nothing was changed."
            ));
        }
    }
    let found = bundle_version(app).ok_or_else(|| {
        "The app in the update does not say its version in its Info.plist. The update was refused; nothing was changed."
            .to_owned()
    })?;
    if found != version {
        return Err(format!(
            "The app in the update is version {found}, not {version} as the manifest names. The update was refused; \
             nothing was changed."
        ));
    }
    let program = app.join("Contents/MacOS/factkeep");
    if !program.is_file() {
        return Err(
            "The app in the update has no factkeep program. The update was refused; nothing was changed."
                .to_owned(),
        );
    }
    let done = Command::new(&program).arg("--version").output().map_err(|error| {
        format!(
            "The factkeep program in the update could not run: {error}. The update was refused; nothing was changed."
        )
    })?;
    let said = String::from_utf8_lossy(&done.stdout).trim().to_owned();
    let wanted = format!("factkeep {version}");
    if !done.status.success() || said != wanted {
        return Err(format!(
            "The factkeep program in the update said \"{said}\", not \"{wanted}\". The update was refused; nothing was \
             changed."
        ));
    }
    Ok(())
}

/// Copies the verified app beside the running bundle. A hidden folder there shows that the place can be written.
fn stage_beside(new_app: &Path, stage_dir: &Path) -> Result<(), String> {
    let parent = stage_dir.parent().unwrap_or_else(|| Path::new("."));
    let cannot = |error: std::io::Error| {
        format!(
            "Factkeep cannot write in {}. Move Factkeep.app to Applications or another folder you can write, then try \
             again. ({error})",
            parent.display()
        )
    };
    if stage_dir.exists() {
        fs::remove_dir_all(stage_dir).map_err(cannot)?;
    }
    fs::create_dir(stage_dir).map_err(cannot)?;
    let staged = stage_dir.join(APP);
    let done = Command::new("/usr/bin/ditto").arg(new_app).arg(&staged).output();
    match done {
        Ok(done) if done.status.success() => Ok(()),
        Ok(done) => {
            let why = String::from_utf8_lossy(&done.stderr).trim().to_owned();
            Err(format!("The new app could not be copied beside Factkeep: {why}. Nothing was changed."))
        }
        Err(error) => {
            Err(format!("The new app could not be copied beside Factkeep: {error}. Nothing was changed."))
        }
    }
}

/// Swaps the running bundle with the staged one, keeping the old bundle as a backup.
///
/// The rename is a parameter so a test can make the second one fail and see the first one undone.
fn swap(
    running: &Path,
    staged: &Path,
    backup: &Path,
    mut rename: impl FnMut(&Path, &Path) -> std::io::Result<()>,
) -> Result<(), String> {
    if let Some(parent) = backup.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!("The old app could not be kept in {}: {error}. Nothing was changed.", parent.display())
        })?;
    }
    if backup.exists() {
        fs::remove_dir_all(backup).map_err(|error| {
            format!(
                "The old kept app at {} could not be replaced: {error}. Nothing was changed.",
                backup.display()
            )
        })?;
    }
    rename(running, backup).map_err(|error| {
        format!(
            "The app bundle at {} could not be moved aside: {error}. Nothing was changed.",
            running.display()
        )
    })?;
    if let Err(error) = rename(staged, running) {
        return Err(match rename(backup, running) {
            Ok(()) => format!(
                "The new app could not be moved into {}: {error}. The old app was kept in place; nothing was changed.",
                running.display()
            ),
            Err(undo) => format!(
                "The new app could not be moved into {}, and the old app could not be put back ({undo}). The old app is \
                 kept at {}; move it back to {} to open it.",
                running.display(),
                backup.display(),
                running.display()
            ),
        });
    }
    Ok(())
}

fn install(env: &UpdateEnv, manifest: &Manifest) -> Result<(), String> {
    let updates = env.data.join("updates");
    let version_dir = updates.join(&manifest.version);
    let stage_dir = env.running_bundle.parent().map(|parent| parent.join(STAGE));
    let done = match &stage_dir {
        Some(stage_dir) => install_files(env, manifest, &updates, &version_dir, stage_dir),
        None => Err(
            "Factkeep could not find the folder that holds its app bundle. The update was refused; nothing was changed."
                .to_owned(),
        ),
    };
    if done.is_err() {
        cleanup_failed(&env.data, &updates, &version_dir, stage_dir.as_deref());
    }
    done
}

fn install_files(
    env: &UpdateEnv,
    manifest: &Manifest,
    updates: &Path,
    version_dir: &Path,
    stage_dir: &Path,
) -> Result<(), String> {
    let (pending_manifest, pending_sig) = pending_paths(&env.data);
    let _ = fs::remove_dir_all(version_dir);
    fs::create_dir_all(version_dir).map_err(|error| {
        format!(
            "The update folder {} could not be made: {error}. Nothing was changed.",
            version_dir.display()
        )
    })?;
    fs::rename(&pending_manifest, version_dir.join("latest.json")).map_err(|error| {
        format!(
            "The update manifest could not be kept in {}: {error}. Nothing was changed.",
            version_dir.display()
        )
    })?;
    fs::rename(&pending_sig, version_dir.join("latest.json.sig")).map_err(|error| {
        format!(
            "The update signature could not be kept in {}: {error}. Nothing was changed.",
            version_dir.display()
        )
    })?;
    let download = choose_download(manifest, &env.target)?;
    check_download_rule(download, env.trial_base.as_deref())?;
    validate_sha_text(&download.sha256)?;
    let zip = version_dir.join(format!("factkeep-desktop-{}-{}.zip", manifest.version, env.target));
    fetch(&download.url, &zip, download.size, env.allow_http).map_err(|why| {
        format!(
            "The update could not be downloaded from {}: {why} The update was refused; nothing was changed.",
            download.url
        )
    })?;
    verify_archive(&zip, download)?;
    let unpacked = version_dir.join("unpacked");
    let _ = fs::remove_dir_all(&unpacked);
    fs::create_dir_all(&unpacked).map_err(|error| {
        format!("The update could not be unpacked in {}: {error}. Nothing was changed.", unpacked.display())
    })?;
    run(Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(&zip).arg(&unpacked), "ditto").map_err(|error| {
        format!("The update archive could not be unpacked: {error}. The update was refused; nothing was changed.")
    })?;
    let new_app = unpacked.join(APP);
    if !new_app.is_dir() {
        return Err(
            "The update archive does not contain Factkeep.app. The update was refused; nothing was changed."
                .to_owned(),
        );
    }
    verify_unpacked(&new_app, &manifest.version)?;
    stage_beside(&new_app, stage_dir)?;
    let staged = stage_dir.join(APP);
    let backup = updates.join("previous").join(APP);
    swap(&env.running_bundle, &staged, &backup, |from, to| fs::rename(from, to))?;
    if let Err(error) = fs::remove_dir_all(stage_dir) {
        eprintln!("Factkeep could not remove the staging folder {}: {error}", stage_dir.display());
    }
    Ok(())
}

fn cleanup_failed(data: &Path, updates: &Path, version_dir: &Path, stage_dir: Option<&Path>) {
    let _ = fs::remove_dir_all(version_dir);
    if let Some(stage_dir) = stage_dir {
        let _ = fs::remove_dir_all(stage_dir);
    }
    let (manifest, sig) = pending_paths(data);
    let _ = fs::remove_file(manifest);
    let _ = fs::remove_file(sig);
    tidy(updates);
}

/// Removes the folder of a failed check or update when nothing that must be kept is in it.
fn tidy(updates: &Path) {
    let previous = updates.join("previous");
    if previous.is_dir() && fs::read_dir(&previous).is_ok_and(|mut entries| entries.next().is_none()) {
        let _ = fs::remove_dir(&previous);
    }
    if updates.is_dir() && fs::read_dir(updates).is_ok_and(|mut entries| entries.next().is_none()) {
        let _ = fs::remove_dir(updates);
    }
}

/// The version of the app that runs: the bundle's for a packed app, else the program's own.
pub fn running_version() -> String {
    let Ok(exe) = env::current_exe() else { return env!("CARGO_PKG_VERSION").to_owned() };
    running_bundle(&exe)
        .and_then(|bundle| bundle_version(&bundle))
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned())
}

/// Removes what an update kept once the new version runs. An old backup stays while the old version still runs.
pub fn after_start(data: &Path, running: &str) {
    let updates = data.join("updates");
    if !updates.is_dir() {
        return;
    }
    let previous = updates.join("previous").join(APP);
    let old = previous.is_dir().then(|| bundle_version(&previous)).flatten();
    if old.as_deref() == Some(running) {
        return;
    }
    if let Err(error) = fs::remove_dir_all(&updates) {
        eprintln!("Factkeep could not remove the old update files in {}: {error}", updates.display());
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};

    use ed25519_dalek::{Signer, SigningKey};

    use super::*;

    /// A folder of its own for one test, which goes with it.
    struct Place(PathBuf);

    impl Place {
        fn new(name: &str) -> Self {
            let path = env::temp_dir().join(format!("factkeep-update-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn key(seed: u8) -> (SigningKey, String) {
        let key = SigningKey::from_bytes(&[seed; 32]);
        let public = base64::engine::general_purpose::STANDARD.encode(key.verifying_key().to_bytes());
        (key, public)
    }

    fn signed(key: &SigningKey, bytes: &[u8]) -> String {
        let signature: Signature = key.sign(bytes);
        let mut text = base64::engine::general_purpose::STANDARD.encode(signature.to_bytes());
        text.push('\n');
        text
    }

    fn hex(bytes: &[u8]) -> String {
        let mut out = String::new();
        for byte in bytes {
            let _ = write!(&mut out, "{byte:02x}");
        }
        out
    }

    fn sha256_of(bytes: &[u8]) -> String {
        hex(&Sha256::digest(bytes))
    }

    fn sha256(path: &Path) -> String {
        sha256_of(&fs::read(path).unwrap())
    }

    fn release_url(version: &str, target: &str) -> String {
        format!(
            "https://github.com/minhlucvan/factkeep/releases/download/v{version}/factkeep-desktop-{version}-{target}.zip"
        )
    }

    fn manifest_text(version: &str, notes: &str, downloads: &[(&str, &str, u64, &str)]) -> String {
        let mut out = String::new();
        out.push_str("{\n");
        out.push_str(&format!("  \"version\": {},\n", serde_json::to_string(version).unwrap()));
        out.push_str("  \"published_at\": \"2027-01-15T00:00:00Z\",\n");
        out.push_str(&format!("  \"notes\": {},\n", serde_json::to_string(notes).unwrap()));
        out.push_str("  \"downloads\": {\n");
        for (index, (target, url, size, sha)) in downloads.iter().enumerate() {
            out.push_str(&format!("    \"{target}\": {{\n"));
            out.push_str(&format!("      \"url\": {},\n", serde_json::to_string(url).unwrap()));
            out.push_str(&format!("      \"size\": {size},\n"));
            out.push_str(&format!("      \"sha256\": {}\n", serde_json::to_string(sha).unwrap()));
            out.push_str(if index + 1 == downloads.len() { "    }\n" } else { "    },\n" });
        }
        out.push_str("  }\n}\n");
        out
    }

    fn plist(version: &str) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
             <plist version=\"1.0\"><dict>\n\
             <key>CFBundleExecutable</key><string>factkeep-desktop</string>\n\
             <key>CFBundleIdentifier</key><string>dev.factkeep.desktop</string>\n\
             <key>CFBundleName</key><string>Factkeep</string>\n\
             <key>CFBundlePackageType</key><string>APPL</string>\n\
             <key>CFBundleShortVersionString</key><string>{version}</string>\n\
             <key>CFBundleVersion</key><string>{version}</string>\n\
             </dict></plist>\n"
        )
    }

    /// The app that runs now, before any update.
    fn old_app(bundle: &Path, version: &str) {
        let contents = bundle.join("Contents");
        fs::create_dir_all(contents.join("MacOS")).unwrap();
        fs::write(contents.join("Info.plist"), plist(version)).unwrap();
        fs::write(contents.join("MacOS/factkeep-desktop"), "old shell").unwrap();
        fs::write(contents.join("old.txt"), "old app").unwrap();
    }

    /// A small app bundle with an ad-hoc signature: a Mach-O `factkeep` that says its version, and a quiet executable.
    fn write_app(bundle: &Path, version: &str, factkeep_version: Option<&str>, sign: bool) {
        let macos = bundle.join("Contents/MacOS");
        fs::create_dir_all(&macos).unwrap();
        fs::write(bundle.join("Contents/Info.plist"), plist(version)).unwrap();
        fs::copy("/usr/bin/true", macos.join("factkeep-desktop")).unwrap();
        if let Some(reported) = factkeep_version {
            let source = bundle.parent().unwrap().join("factkeep-helper.c");
            fs::write(
                &source,
                "#include <stdio.h>\n#include <string.h>\nint main(int argc, char **argv) {\n    if (argc > 1 && strcmp(argv[1], \"--version\") == 0) { printf(\"factkeep %s\\n\", VERSION); return 0; }\n    return 1;\n}\n",
            )
            .unwrap();
            let compiler = env::var_os("CC").unwrap_or_else(|| "cc".into());
            let built = Command::new(compiler)
                .arg(format!("-DVERSION=\"{reported}\""))
                .arg("-o")
                .arg(macos.join("factkeep"))
                .arg(&source)
                .status()
                .unwrap();
            assert!(built.success(), "cc could not build the fake factkeep");
        }
        if sign {
            for name in ["factkeep-desktop", "factkeep"] {
                let file = macos.join(name);
                if file.is_file() {
                    let done = Command::new("/usr/bin/codesign")
                        .args(["--force", "--sign", "-"])
                        .arg(&file)
                        .status()
                        .unwrap();
                    assert!(done.success(), "codesign failed for {name}");
                }
            }
            let done = Command::new("/usr/bin/codesign")
                .args(["--force", "--sign", "-"])
                .arg(bundle)
                .status()
                .unwrap();
            assert!(done.success(), "codesign failed for the bundle");
        }
    }

    fn zip_app(app: &Path, zip: &Path) {
        let parent = app.parent().unwrap();
        let done = Command::new("/usr/bin/ditto")
            .args(["-c", "-k", "--keepParent", "--norsrc"])
            .arg(app.file_name().unwrap())
            .arg(zip)
            .current_dir(parent)
            .status()
            .unwrap();
        assert!(done.success(), "ditto could not zip the app");
    }

    fn bound() -> (TcpListener, String) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        (listener, addr)
    }

    fn target() -> &'static str {
        target_for(env::consts::ARCH).unwrap()
    }

    /// A feed of files on this computer, as a trial build allows.
    struct Feed {
        addr: String,
        stop: Arc<AtomicBool>,
        hits: Arc<Mutex<Vec<String>>>,
        handle: Option<std::thread::JoinHandle<()>>,
    }

    impl Feed {
        fn start(listener: TcpListener, files: Vec<(String, Vec<u8>)>) -> Self {
            listener.set_nonblocking(true).unwrap();
            let addr = listener.local_addr().unwrap().to_string();
            let stop = Arc::new(AtomicBool::new(false));
            let hits = Arc::new(Mutex::new(Vec::new()));
            let files = Arc::new(files);
            let handle = {
                let (stop, hits) = (stop.clone(), hits.clone());
                std::thread::spawn(move || {
                    while !stop.load(Ordering::SeqCst) {
                        match listener.accept() {
                            Ok((mut stream, _)) => {
                                let _ = stream.set_nonblocking(false);
                                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                                let mut request = Vec::new();
                                let mut buffer = [0u8; 1024];
                                while !request.windows(4).any(|window| window == b"\r\n\r\n") {
                                    match stream.read(&mut buffer) {
                                        Ok(0) | Err(_) => break,
                                        Ok(read) => request.extend_from_slice(&buffer[..read]),
                                    }
                                }
                                let request = String::from_utf8_lossy(&request);
                                let path = request
                                    .lines()
                                    .next()
                                    .and_then(|line| line.split_whitespace().nth(1))
                                    .unwrap_or("/")
                                    .to_owned();
                                hits.lock().unwrap().push(path.clone());
                                let found = files.iter().find(|(name, _)| *name == path);
                                let (status, body): (&str, &[u8]) = match found {
                                    Some((_, body)) => ("200 OK", body.as_slice()),
                                    None => ("404 Not Found", b"not found".as_slice()),
                                };
                                let head = format!(
                                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                    body.len()
                                );
                                let _ = stream.write_all(head.as_bytes());
                                let _ = stream.write_all(body);
                                let _ = stream.flush();
                            }
                            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                                std::thread::sleep(Duration::from_millis(5));
                            }
                            Err(_) => break,
                        }
                    }
                })
            };
            Self { addr, stop, hits, handle: Some(handle) }
        }

        fn url(&self, path: &str) -> String {
            format!("http://{}{path}", self.addr)
        }

        fn base(&self) -> String {
            format!("http://{}/", self.addr)
        }

        fn hits(&self) -> Vec<String> {
            self.hits.lock().unwrap().clone()
        }

        fn zip_hits(&self) -> usize {
            self.hits().iter().filter(|path| path.ends_with(".zip")).count()
        }
    }

    impl Drop for Feed {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct Dialog {
        kind: &'static str,
        title: String,
        says: String,
        buttons: Vec<String>,
    }

    /// Answers the dialogs as a test, and keeps what was said.
    struct Script {
        choices: Vec<(String, String)>,
        seen: RefCell<Vec<Dialog>>,
    }

    impl Script {
        fn new(choices: &[(&str, &str)]) -> Self {
            Self {
                choices: choices
                    .iter()
                    .map(|(prefix, button)| ((*prefix).to_owned(), (*button).to_owned()))
                    .collect(),
                seen: RefCell::new(Vec::new()),
            }
        }

        fn seen(&self) -> Vec<Dialog> {
            self.seen.borrow().clone()
        }

        fn asks(&self) -> Vec<Dialog> {
            self.seen().into_iter().filter(|dialog| dialog.kind == "ask").collect()
        }

        fn tells(&self) -> Vec<Dialog> {
            self.seen().into_iter().filter(|dialog| dialog.kind == "tell").collect()
        }
    }

    impl Talk for Script {
        fn ask(&self, title: &str, says: &str, yes: &str, no: &str) -> bool {
            self.seen.borrow_mut().push(Dialog {
                kind: "ask",
                title: title.to_owned(),
                says: says.to_owned(),
                buttons: vec![yes.to_owned(), no.to_owned()],
            });
            self.choices
                .iter()
                .find(|(prefix, _)| title.contains(prefix))
                .is_some_and(|(_, button)| button == yes)
        }

        fn tell(&self, title: &str, says: &str) {
            self.seen.borrow_mut().push(Dialog {
                kind: "tell",
                title: title.to_owned(),
                says: says.to_owned(),
                buttons: vec!["OK".to_owned()],
            });
        }
    }

    fn buttons(dialog: &Dialog) -> Vec<&str> {
        dialog.buttons.iter().map(String::as_str).collect()
    }

    fn update_env(
        place: &Place,
        bundle: &Path,
        feed: &Feed,
        current: &str,
        public: &str,
        target: &str,
        feed_path: &str,
    ) -> UpdateEnv {
        UpdateEnv {
            data: place.0.join("data"),
            running_bundle: bundle.to_path_buf(),
            current_version: current.to_owned(),
            feed: feed.url(feed_path),
            key: public.to_owned(),
            target: target.to_owned(),
            trial_base: Some(feed.base()),
            allow_http: true,
        }
    }

    struct Update {
        place: Place,
        feed: Feed,
        env: UpdateEnv,
    }

    /// A running old app, a signed feed and a fake newer app for it.
    fn fixture(
        name: &str,
        current: &str,
        new_version: &str,
        notes: &str,
        sign_seed: u8,
        trust_seed: u8,
    ) -> Update {
        let place = Place::new(name);
        let bundle = place.0.join("Applications/Factkeep.app");
        old_app(&bundle, current);
        fs::create_dir_all(place.0.join("data")).unwrap();
        fs::write(place.0.join("data/keep.txt"), "kept").unwrap();
        let new_app = place.0.join("new/Factkeep.app");
        write_app(&new_app, new_version, Some(new_version), true);
        let zip = place.0.join("new/update.zip");
        zip_app(&new_app, &zip);
        let (signer, _) = key(sign_seed);
        let (_, trusted) = key(trust_seed);
        let target = target();
        let (listener, addr) = bound();
        let base = format!("http://{addr}/");
        let zip_name = format!("factkeep-desktop-{new_version}-{target}.zip");
        let zip_url = format!("{base}{zip_name}");
        let size = fs::metadata(&zip).unwrap().len();
        let manifest = manifest_text(new_version, notes, &[(target, &zip_url, size, &sha256(&zip))]);
        let signature = signed(&signer, manifest.as_bytes());
        let feed = Feed::start(
            listener,
            vec![
                ("/latest.json".to_owned(), manifest.into_bytes()),
                ("/latest.json.sig".to_owned(), signature.into_bytes()),
                (format!("/{zip_name}"), fs::read(&zip).unwrap()),
            ],
        );
        let env = update_env(&place, &bundle, &feed, current, &trusted, target, "/latest.json");
        Update { place, feed, env }
    }

    /// Puts the folder's write right back when a test ends, so its files can be removed.
    struct Restore(PathBuf);

    impl Drop for Restore {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
        }
    }

    #[test]
    fn versions_compare_as_semver() {
        let newer = |current: &str, offered: &str| {
            Version::parse(offered).unwrap() > Version::parse(current).unwrap()
        };
        assert!(newer("0.5.0", "0.5.1"));
        assert!(!newer("0.5.0", "0.5.0"));
        assert!(!newer("0.5.0", "0.4.9"));
        assert!(newer("0.9.9", "0.10.0"));
    }

    /// Scenario: desktop-update: A newer release is offered
    /// Scenario: desktop-update: A verified release
    #[test]
    fn a_newer_release_is_offered_and_a_verified_one_replaces_the_bundle() {
        let update = fixture("offered", "0.5.0", "0.5.1", "Fixes the peas.\n", 7, 7);
        let script = Script::new(&[("is available", "Update"), ("is ready", "Later")]);
        let restarts = Cell::new(0);
        let restart = || restarts.set(restarts.get() + 1);
        start_check(&script, &update.env, false, &restart, &Gate::default());

        let asks = script.asks();
        assert_eq!(asks.len(), 2, "{asks:?}");
        assert_eq!(asks[0].title, "Factkeep 0.5.1 is available");
        assert!(asks[0].says.contains("Fixes the peas."), "{}", asks[0].says);
        assert_eq!(buttons(&asks[0]), ["Update", "Later"]);
        assert_eq!(asks[1].title, "Factkeep 0.5.1 is ready");
        assert_eq!(buttons(&asks[1]), ["Restart Now", "Later"]);
        assert_eq!(restarts.get(), 0);
        assert!(script.tells().is_empty(), "{:?}", script.tells());

        assert_eq!(
            bundle_version(&update.env.running_bundle).as_deref(),
            Some("0.5.1"),
            "{:?}",
            script.tells()
        );
        assert!(!update.env.running_bundle.join("Contents/old.txt").exists());
        assert_eq!(
            bundle_version(&update.env.data.join("updates/previous/Factkeep.app")).as_deref(),
            Some("0.5.0")
        );
        let kept = update.env.data.join("updates/0.5.1");
        assert!(kept.join("latest.json").is_file());
        assert!(kept.join("latest.json.sig").is_file());
        assert!(kept.join("unpacked/Factkeep.app").is_dir());
        assert_eq!(fs::read_to_string(update.env.data.join("keep.txt")).unwrap(), "kept");
        assert!(!update.place.0.join("Applications/.factkeep-update").exists());
        assert_eq!(update.feed.zip_hits(), 1);
    }

    /// Scenario: desktop-update: Later after the install
    #[test]
    fn later_after_the_install_keeps_the_old_app_and_the_next_start_opens_the_new_one() {
        let update = fixture("later-install", "0.5.0", "0.5.1", "Notes.", 7, 7);
        let script = Script::new(&[("is available", "Update"), ("is ready", "Later")]);
        let restarts = Cell::new(0);
        let restart = || restarts.set(restarts.get() + 1);
        start_check(&script, &update.env, false, &restart, &Gate::default());
        assert_eq!(restarts.get(), 0);
        assert_eq!(
            bundle_version(&update.env.running_bundle).as_deref(),
            Some("0.5.1"),
            "{:?}",
            script.tells()
        );
        let previous = update.env.data.join("updates/previous/Factkeep.app");
        assert_eq!(bundle_version(&previous).as_deref(), Some("0.5.0"));
        assert!(update.env.data.join("updates/0.5.1").is_dir());

        // The old version still runs: an old backup stays for recovery.
        after_start(&update.env.data, "0.5.0");
        assert!(previous.is_dir());
        assert!(update.env.data.join("updates/0.5.1").is_dir());

        // The next start is the new version: what the update kept is removed.
        after_start(&update.env.data, "0.5.1");
        assert!(!update.env.data.join("updates").exists());
        assert!(!previous.exists());
        assert_eq!(fs::read_to_string(update.env.data.join("keep.txt")).unwrap(), "kept");
        assert_eq!(update.feed.zip_hits(), 1, "the next start downloaded the update again");
    }

    /// Scenario: desktop-update: Later
    #[test]
    fn later_at_the_offer_downloads_nothing_and_asks_again_only_at_the_next_check() {
        let update = fixture("later-offer", "0.5.0", "0.5.1", "Notes.", 7, 7);
        let script = Script::new(&[("is available", "Later")]);
        let restarts = Cell::new(0);
        let restart = || restarts.set(restarts.get() + 1);
        start_check(&script, &update.env, false, &restart, &Gate::default());
        assert_eq!(script.asks().len(), 1);
        assert!(script.tells().is_empty());
        assert_eq!(restarts.get(), 0);
        assert_eq!(update.feed.zip_hits(), 0, "Later downloaded the archive");
        assert!(!update.env.data.join("updates").exists(), "Later kept update files");
        assert_eq!(bundle_version(&update.env.running_bundle).as_deref(), Some("0.5.0"));
        assert!(!update.env.data.join("updates/previous").exists());
        // The automatic checks are about five seconds after a window opens, then once a day.
        assert_eq!(SOON, Duration::from_secs(5));
        assert_eq!(DAILY, Duration::from_secs(24 * 60 * 60));
    }

    /// Scenario: desktop-update: Nothing newer
    #[test]
    fn nothing_newer_is_said_only_when_the_person_asks() {
        let place = Place::new("nothing-newer");
        let bundle = place.0.join("Applications/Factkeep.app");
        old_app(&bundle, "0.5.0");
        fs::create_dir_all(place.0.join("data")).unwrap();
        let (key, public) = key(7);
        let target = target();
        let (listener, addr) = bound();
        let base = format!("http://{addr}/");
        let mut files: Vec<(String, Vec<u8>)> = Vec::new();
        for (path, version) in [("same", "0.5.0"), ("older", "0.4.9")] {
            let url = format!("{base}zip-{version}.zip");
            let zero = "0".repeat(64);
            let manifest = manifest_text(version, "", &[(target, url.as_str(), 10, zero.as_str())]);
            let signature = signed(&key, manifest.as_bytes());
            files.push((format!("/{path}/latest.json"), manifest.into_bytes()));
            files.push((format!("/{path}/latest.json.sig"), signature.into_bytes()));
        }
        let feed = Feed::start(listener, files);
        let env = |path: &str| {
            update_env(&place, &bundle, &feed, "0.5.0", &public, target, &format!("/{path}/latest.json"))
        };
        for path in ["same", "older"] {
            let script = Script::new(&[]);
            let restarts = Cell::new(0);
            let restart = || restarts.set(restarts.get() + 1);
            start_check(&script, &env(path), true, &restart, &Gate::default());
            let tells = script.tells();
            assert_eq!(tells.len(), 1, "{path}: {tells:?}");
            assert_eq!(tells[0].title, "Factkeep is up to date");
            assert!(tells[0].says.contains("0.5.0 is the newest version"), "{}", tells[0].says);
            assert!(script.asks().is_empty());
            assert_eq!(restarts.get(), 0);
        }
        let script = Script::new(&[]);
        let restarts = Cell::new(0);
        let restart = || restarts.set(restarts.get() + 1);
        start_check(&script, &env("same"), false, &restart, &Gate::default());
        assert!(script.asks().is_empty() && script.tells().is_empty());
        assert_eq!(feed.zip_hits(), 0);
        assert!(!place.0.join("data/updates").exists());
        assert_eq!(bundle_version(&bundle).as_deref(), Some("0.5.0"));
    }

    /// Scenario: desktop-update: The feed cannot be reached
    #[test]
    fn a_feed_that_cannot_be_reached_is_quiet_when_automatic_and_says_why_when_asked() {
        let place = Place::new("unreachable");
        let bundle = place.0.join("Applications/Factkeep.app");
        old_app(&bundle, "0.5.0");
        fs::create_dir_all(place.0.join("data")).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        drop(listener);
        let target = target();
        let env = UpdateEnv {
            data: place.0.join("data"),
            running_bundle: bundle.clone(),
            current_version: "0.5.0".to_owned(),
            feed: format!("http://{addr}/latest.json"),
            key: key(7).1,
            target: target.to_owned(),
            trial_base: Some(format!("http://{addr}/")),
            allow_http: true,
        };
        let restarts = Cell::new(0);
        let restart = || restarts.set(restarts.get() + 1);
        let script = Script::new(&[]);
        start_check(&script, &env, false, &restart, &Gate::default());
        assert!(script.asks().is_empty() && script.tells().is_empty());
        let script = Script::new(&[]);
        start_check(&script, &env, true, &restart, &Gate::default());
        let tells = script.tells();
        assert_eq!(tells.len(), 1);
        assert_eq!(tells[0].title, CHECK_FAILED);
        assert!(tells[0].says.contains("The update feed could not be reached"), "{}", tells[0].says);
        assert!(
            tells[0].says.len() > "The update feed could not be reached: ".len() + 4,
            "{}",
            tells[0].says
        );
        assert!(!place.0.join("data/updates").exists(), "a failed check left update files");
        assert_eq!(bundle_version(&bundle).as_deref(), Some("0.5.0"));
    }

    /// Scenario: desktop-update: One check at a time
    #[test]
    fn only_one_check_or_download_runs_at_a_time() {
        let update = fixture("one-at-a-time", "0.5.0", "0.5.1", "Notes.", 7, 7);
        let gate = Gate::default();
        let first = gate.begin().expect("the first check begins");
        let script = Script::new(&[]);
        let restarts = Cell::new(0);
        let restart = || restarts.set(restarts.get() + 1);
        start_check(&script, &update.env, true, &restart, &gate);
        let tells = script.tells();
        assert_eq!(tells.len(), 1);
        assert_eq!(tells[0].title, BUSY_TITLE);
        assert!(tells[0].says.contains("already checking") && tells[0].says.contains("download"));
        assert!(script.asks().is_empty());
        assert_eq!(update.feed.hits().len(), 0, "a second check reached the feed");
        let script = Script::new(&[]);
        start_check(&script, &update.env, false, &restart, &gate);
        assert!(script.asks().is_empty() && script.tells().is_empty());
        drop(first);
        let script = Script::new(&[("is available", "Later")]);
        start_check(&script, &update.env, false, &restart, &gate);
        assert_eq!(script.asks().len(), 1, "the gate did not open again");
    }

    /// Scenario: desktop-update: A manifest not signed by Factkeep
    #[test]
    fn a_manifest_is_only_read_after_its_signature_verifies() {
        let (signer, public) = key(7);
        let (other, other_public) = key(8);
        let url = release_url("0.5.1", "aarch64-apple-darwin");
        let sha = "ab".repeat(32);
        let text =
            manifest_text("0.5.1", "Notes.", &[("aarch64-apple-darwin", url.as_str(), 10, sha.as_str())]);
        let good = signed(&signer, text.as_bytes());
        let parsed = verify_manifest(text.as_bytes(), &good, &public).unwrap();
        assert_eq!(parsed.version, "0.5.1");
        assert_eq!(parsed.published_at, "2027-01-15T00:00:00Z");
        assert_eq!(parsed.notes, "Notes.");
        assert_eq!(parsed.downloads.len(), 1);
        let one = &parsed.downloads["aarch64-apple-darwin"];
        assert_eq!((one.url.as_str(), one.size, one.sha256.as_str()), (url.as_str(), 10, sha.as_str()));

        // Changed after signing.
        let changed = text.replace("0.5.1", "0.5.2");
        let error = verify_manifest(changed.as_bytes(), &good, &public).unwrap_err();
        assert!(error.contains("not signed by Factkeep"), "{error}");
        // Signed by another key.
        let error = verify_manifest(text.as_bytes(), &good, &other_public).unwrap_err();
        assert!(error.contains("not signed by Factkeep"), "{error}");
        // Without a signature, or with a broken one.
        for bad in ["", "  \n", "not base64!", &"A".repeat(86)] {
            assert!(verify_manifest(text.as_bytes(), bad, &public).is_err(), "{bad}");
        }
        let short = base64::engine::general_purpose::STANDARD.encode([0u8; 63]);
        assert!(verify_manifest(text.as_bytes(), &short, &public).is_err());
        // A bad public key.
        assert!(verify_manifest(text.as_bytes(), &good, "not a key").is_err());
        assert!(
            verify_manifest(
                text.as_bytes(),
                &good,
                &base64::engine::general_purpose::STANDARD.encode([1u8; 31])
            )
            .is_err()
        );
        // Signed bytes that are not the manifest the app needs.
        for broken in ["not json", "{\"version\":\"0.5.1\"}", "{\"version\":\"0.5.1\",\"downloads\":[]}"] {
            let signature = signed(&signer, broken.as_bytes());
            let error = verify_manifest(broken.as_bytes(), &signature, &public).unwrap_err();
            assert!(error.contains("could not be read"), "{broken}: {error}");
        }
        let _ = other;
    }

    /// Scenario: desktop-update: A manifest not signed by Factkeep
    #[test]
    fn a_manifest_signed_with_another_key_is_refused_before_a_download() {
        let update = fixture("wrong-key", "0.5.0", "0.5.1", "Notes.", 8, 7);
        let script = Script::new(&[("is available", "Update")]);
        let restarts = Cell::new(0);
        let restart = || restarts.set(restarts.get() + 1);
        start_check(&script, &update.env, true, &restart, &Gate::default());
        let tells = script.tells();
        assert_eq!(tells.len(), 1, "{tells:?}");
        assert_eq!(tells[0].title, CHECK_FAILED);
        assert!(tells[0].says.contains("not signed by Factkeep"), "{}", tells[0].says);
        assert!(script.asks().is_empty());
        assert_eq!(update.feed.zip_hits(), 0);
        assert!(!update.env.data.join("updates").exists());
        assert_eq!(bundle_version(&update.env.running_bundle).as_deref(), Some("0.5.0"));
        assert!(!update.env.data.join("updates/previous").exists());
    }

    /// Scenario: desktop-update: A tampered archive
    #[test]
    fn a_tampered_archive_is_refused_and_nothing_changes() {
        let place = Place::new("tampered");
        let bundle = place.0.join("Applications/Factkeep.app");
        old_app(&bundle, "0.5.0");
        fs::create_dir_all(place.0.join("data")).unwrap();
        fs::write(place.0.join("data/keep.txt"), "kept").unwrap();
        let new_app = place.0.join("new/Factkeep.app");
        write_app(&new_app, "0.5.1", Some("0.5.1"), true);
        let zip = place.0.join("new/update.zip");
        zip_app(&new_app, &zip);
        let original = fs::read(&zip).unwrap();
        let mut tampered = original.clone();
        let middle = tampered.len() / 2;
        tampered[middle] ^= 0x01;
        let (signer, public) = key(7);
        let target = target();
        let (listener, addr) = bound();
        let base = format!("http://{addr}/");
        let zip_name = format!("factkeep-desktop-0.5.1-{target}.zip");
        let zip_url = format!("{base}{zip_name}");
        let sha = sha256_of(&original);
        let manifest = manifest_text(
            "0.5.1",
            "Notes.",
            &[(target, zip_url.as_str(), original.len() as u64, sha.as_str())],
        );
        let signature = signed(&signer, manifest.as_bytes());
        let feed = Feed::start(
            listener,
            vec![
                ("/latest.json".to_owned(), manifest.into_bytes()),
                ("/latest.json.sig".to_owned(), signature.into_bytes()),
                (format!("/{zip_name}"), tampered),
            ],
        );
        let env = update_env(&place, &bundle, &feed, "0.5.0", &public, target, "/latest.json");
        let script = Script::new(&[("is available", "Update")]);
        let restarts = Cell::new(0);
        let restart = || restarts.set(restarts.get() + 1);
        start_check(&script, &env, false, &restart, &Gate::default());
        let asks = script.asks();
        assert_eq!(asks.len(), 1, "{asks:?}");
        assert!(asks[0].title.contains("0.5.1"));
        let tells = script.tells();
        assert_eq!(tells.len(), 1, "{tells:?}");
        assert_eq!(tells[0].title, UPDATE_FAILED);
        assert!(tells[0].says.contains("SHA-256"), "{}", tells[0].says);
        assert!(tells[0].says.contains("nothing was changed"), "{}", tells[0].says);
        assert_eq!(restarts.get(), 0);
        assert_eq!(feed.zip_hits(), 1);
        assert_eq!(bundle_version(&bundle).as_deref(), Some("0.5.0"));
        assert!(!env.data.join("updates").exists(), "a refused update left files in the data folder");
        assert_eq!(fs::read_to_string(env.data.join("keep.txt")).unwrap(), "kept");
    }

    #[test]
    fn size_and_sha256_are_checked_before_anything_is_unpacked() {
        let place = Place::new("archive-check");
        let file = place.0.join("archive.zip");
        fs::write(&file, b"hello").unwrap();
        let good = Download {
            url: release_url("0.5.1", "aarch64-apple-darwin"),
            size: 5,
            sha256: sha256_of(b"hello"),
        };
        assert!(verify_archive(&file, &good).is_ok());
        let wrong_size = Download { size: 6, ..good.clone() };
        let error = verify_archive(&file, &wrong_size).unwrap_err();
        assert!(error.contains("5 bytes, not 6 bytes"), "{error}");
        let wrong_sha = Download { sha256: "00".repeat(32), ..good.clone() };
        let error = verify_archive(&file, &wrong_sha).unwrap_err();
        assert!(error.contains("SHA-256"), "{error}");
        assert!(validate_sha_text(&good.sha256).is_ok());
        let bad = ["".to_owned(), "abc".to_owned(), "zz".repeat(32), "ab".repeat(31)];
        for bad in &bad {
            assert!(validate_sha_text(bad).is_err(), "{bad}");
        }
    }

    /// Scenario: desktop-update: A download or network failure
    #[test]
    fn a_download_that_fails_leaves_the_app_and_its_data_alone() {
        let place = Place::new("download-fails");
        let bundle = place.0.join("Applications/Factkeep.app");
        old_app(&bundle, "0.5.0");
        fs::create_dir_all(place.0.join("data")).unwrap();
        fs::write(place.0.join("data/keep.txt"), "kept").unwrap();
        let (signer, public) = key(7);
        let target = target();
        let (listener, addr) = bound();
        let base = format!("http://{addr}/");
        let zip_name = format!("factkeep-desktop-0.5.1-{target}.zip");
        let zip_url = format!("{base}{zip_name}");
        let sha = "ab".repeat(32);
        let manifest = manifest_text("0.5.1", "Notes.", &[(target, zip_url.as_str(), 100, sha.as_str())]);
        let signature = signed(&signer, manifest.as_bytes());
        // The manifest names a zip that the feed does not have.
        let feed = Feed::start(
            listener,
            vec![
                ("/latest.json".to_owned(), manifest.into_bytes()),
                ("/latest.json.sig".to_owned(), signature.into_bytes()),
            ],
        );
        let env = update_env(&place, &bundle, &feed, "0.5.0", &public, target, "/latest.json");
        let script = Script::new(&[("is available", "Update")]);
        let restarts = Cell::new(0);
        let restart = || restarts.set(restarts.get() + 1);
        start_check(&script, &env, false, &restart, &Gate::default());
        let tells = script.tells();
        assert_eq!(tells.len(), 1, "{tells:?}");
        assert_eq!(tells[0].title, UPDATE_FAILED);
        assert!(tells[0].says.contains("could not be downloaded"), "{}", tells[0].says);
        assert!(tells[0].says.contains("nothing was changed"), "{}", tells[0].says);
        assert_eq!(feed.zip_hits(), 1);
        assert_eq!(bundle_version(&bundle).as_deref(), Some("0.5.0"));
        assert!(!env.data.join("updates").exists());
        assert_eq!(fs::read_to_string(env.data.join("keep.txt")).unwrap(), "kept");
    }

    /// Scenario: desktop-update: No download for this Mac
    #[test]
    fn a_release_without_this_macs_processor_is_refused_and_names_it() {
        let place = Place::new("no-download");
        let bundle = place.0.join("Applications/Factkeep.app");
        old_app(&bundle, "0.5.0");
        fs::create_dir_all(place.0.join("data")).unwrap();
        let (signer, public) = key(7);
        let (listener, addr) = bound();
        let base = format!("http://{addr}/");
        let other =
            if target() == "aarch64-apple-darwin" { "x86_64-apple-darwin" } else { "aarch64-apple-darwin" };
        let url = format!("{base}zip.zip");
        let sha = "ab".repeat(32);
        let manifest = manifest_text("0.5.1", "Notes.", &[(other, url.as_str(), 10, sha.as_str())]);
        let signature = signed(&signer, manifest.as_bytes());
        let feed = Feed::start(
            listener,
            vec![
                ("/latest.json".to_owned(), manifest.into_bytes()),
                ("/latest.json.sig".to_owned(), signature.into_bytes()),
            ],
        );
        let env = update_env(&place, &bundle, &feed, "0.5.0", &public, target(), "/latest.json");
        let script = Script::new(&[]);
        let restarts = Cell::new(0);
        let restart = || restarts.set(restarts.get() + 1);
        start_check(&script, &env, true, &restart, &Gate::default());
        let tells = script.tells();
        assert_eq!(tells.len(), 1, "{tells:?}");
        assert_eq!(tells[0].title, CHECK_FAILED);
        assert!(tells[0].says.contains(processor(target())), "{}", tells[0].says);
        assert!(tells[0].says.contains(&format!("({})", target())), "{}", tells[0].says);
        assert!(tells[0].says.contains("no download for it"), "{}", tells[0].says);
        assert!(script.asks().is_empty());
        assert_eq!(feed.zip_hits(), 0);
        assert!(!place.0.join("data/updates").exists());

        assert_eq!(target_for("aarch64"), Some("aarch64-apple-darwin"));
        assert_eq!(target_for("x86_64"), Some("x86_64-apple-darwin"));
        assert_eq!(target_for("arm"), None);
        let both = Manifest {
            version: "0.5.1".into(),
            published_at: String::new(),
            notes: String::new(),
            downloads: BTreeMap::from([
                ("aarch64-apple-darwin".into(), Download { url: "a".into(), size: 1, sha256: String::new() }),
                ("x86_64-apple-darwin".into(), Download { url: "b".into(), size: 1, sha256: String::new() }),
            ]),
        };
        assert_eq!(choose_download(&both, "aarch64-apple-darwin").unwrap().url, "a");
        assert_eq!(choose_download(&both, "x86_64-apple-darwin").unwrap().url, "b");
    }

    /// Scenario: desktop-update: An address that is not a Factkeep release over HTTPS
    #[test]
    fn only_a_factkeep_release_over_https_is_a_download_address() {
        assert!(url_allowed(&release_url("0.5.1", "aarch64-apple-darwin"), None));
        for bad in [
            "http://github.com/minhlucvan/factkeep/releases/download/v0.5.1/factkeep-desktop-0.5.1-aarch64-apple-darwin.zip",
            "https://example.invalid/factkeep-desktop.zip",
            "https://github.com/other/factkeep/releases/download/v0.5.1/factkeep-desktop.zip",
            "https://github.com/minhlucvan/factkeep/releases/download/../other.zip",
            "https://github.com/minhlucvan/factkeep/releases/download/",
            "file:///tmp/factkeep.zip",
            "https://github.com/minhlucvan/factkeep/releases/download/v0.5.1/zip with space.zip",
        ] {
            assert!(!url_allowed(bad, None), "{bad}");
        }
        let base = "http://127.0.0.1:4567/";
        assert!(url_allowed("http://127.0.0.1:4567/factkeep.zip", Some(base)));
        assert!(!url_allowed("http://127.0.0.1:9999/factkeep.zip", Some(base)));
        assert!(!url_allowed("http://example.invalid/factkeep.zip", Some(base)));
        assert!(local_http_base("http://127.0.0.1:4567/latest.json").is_some());
        assert!(local_http_base("http://localhost:4567/latest.json").is_some());
        assert!(local_http_base("http://example.invalid/latest.json").is_none());
        assert!(local_http_base("https://github.com/x/latest.json").is_none());

        // A signed manifest that names another host is refused before any download.
        let place = Place::new("bad-url");
        let bundle = place.0.join("Applications/Factkeep.app");
        old_app(&bundle, "0.5.0");
        fs::create_dir_all(place.0.join("data")).unwrap();
        let (signer, public) = key(7);
        let (listener, _) = bound();
        let sha = "ab".repeat(32);
        let manifest = manifest_text(
            "0.5.1",
            "Notes.",
            &[(target(), "https://example.invalid/factkeep.zip", 10, sha.as_str())],
        );
        let signature = signed(&signer, manifest.as_bytes());
        let feed = Feed::start(
            listener,
            vec![
                ("/latest.json".to_owned(), manifest.into_bytes()),
                ("/latest.json.sig".to_owned(), signature.into_bytes()),
            ],
        );
        let env = update_env(&place, &bundle, &feed, "0.5.0", &public, target(), "/latest.json");
        let script = Script::new(&[]);
        let restarts = Cell::new(0);
        let restart = || restarts.set(restarts.get() + 1);
        start_check(&script, &env, true, &restart, &Gate::default());
        let tells = script.tells();
        assert_eq!(tells.len(), 1, "{tells:?}");
        assert_eq!(tells[0].title, CHECK_FAILED);
        assert!(tells[0].says.contains("not a Factkeep release over HTTPS"), "{}", tells[0].says);
        assert!(script.asks().is_empty());
        assert_eq!(feed.zip_hits(), 0);
        assert!(!place.0.join("data/updates").exists());
        assert_eq!(bundle_version(&bundle).as_deref(), Some("0.5.0"));
    }

    /// Scenario: desktop-update: An app that is not the one the manifest names
    #[test]
    fn an_app_that_is_not_the_one_the_manifest_names_is_refused() {
        let place = Place::new("not-the-app");
        // Another version.
        let wrong = place.0.join("wrong/Factkeep.app");
        write_app(&wrong, "0.5.2", Some("0.5.2"), true);
        let error = verify_unpacked(&wrong, "0.5.1").unwrap_err();
        assert!(error.contains("0.5.2, not 0.5.1"), "{error}");
        // No valid code signature.
        let unsigned = place.0.join("unsigned/Factkeep.app");
        write_app(&unsigned, "0.5.1", Some("0.5.1"), false);
        let error = verify_unpacked(&unsigned, "0.5.1").unwrap_err();
        assert!(error.contains("code signature does not verify"), "{error}");
        // No factkeep program.
        let missing = place.0.join("missing/Factkeep.app");
        write_app(&missing, "0.5.1", None, true);
        let error = verify_unpacked(&missing, "0.5.1").unwrap_err();
        assert!(error.contains("no factkeep program"), "{error}");
        // A factkeep program that says another version.
        let other = place.0.join("other/Factkeep.app");
        write_app(&other, "0.5.1", Some("0.5.0"), true);
        let error = verify_unpacked(&other, "0.5.1").unwrap_err();
        assert!(error.contains("factkeep 0.5.0"), "{error}");
        // The good one passes.
        let good = place.0.join("good/Factkeep.app");
        write_app(&good, "0.5.1", Some("0.5.1"), true);
        assert!(verify_unpacked(&good, "0.5.1").is_ok());
    }

    /// Scenario: desktop-update: The bundle cannot be written
    #[test]
    fn a_read_only_folder_is_refused_before_anything_changes() {
        let update = fixture("read-only", "0.5.0", "0.5.1", "Notes.", 7, 7);
        let apps = update.env.running_bundle.parent().unwrap().to_path_buf();
        let _restore = Restore(apps.clone());
        fs::set_permissions(&apps, fs::Permissions::from_mode(0o555)).unwrap();
        let script = Script::new(&[("is available", "Update")]);
        let restarts = Cell::new(0);
        let restart = || restarts.set(restarts.get() + 1);
        start_check(&script, &update.env, false, &restart, &Gate::default());
        let tells = script.tells();
        assert_eq!(tells.len(), 1, "{tells:?}");
        assert_eq!(tells[0].title, UPDATE_FAILED);
        assert!(tells[0].says.contains("Factkeep cannot write in"), "{}", tells[0].says);
        assert!(tells[0].says.contains("Move Factkeep.app to Applications"), "{}", tells[0].says);
        assert_eq!(bundle_version(&update.env.running_bundle).as_deref(), Some("0.5.0"));
        assert!(!apps.join(".factkeep-update").exists());
        assert!(!update.env.data.join("updates").exists(), "a refused update left files");
        assert_eq!(fs::read_to_string(update.env.data.join("keep.txt")).unwrap(), "kept");
    }

    /// Scenario: desktop-update: A failure while replacing the bundle
    #[test]
    fn a_failed_swap_restores_the_old_bundle_and_keeps_the_backup_when_it_cannot() {
        let place = Place::new("swap");
        let running = place.0.join("Applications/Factkeep.app");
        let backup = place.0.join("data/updates/previous/Factkeep.app");
        let staged = place.0.join("Applications/.factkeep-update/Factkeep.app");
        fs::create_dir_all(&running).unwrap();
        fs::write(running.join("old.txt"), "old").unwrap();
        fs::create_dir_all(&staged).unwrap();
        fs::write(staged.join("new.txt"), "new").unwrap();

        // The second rename fails; the first is undone.
        let mut calls = 0;
        let error = swap(&running, &staged, &backup, |from, to| {
            calls += 1;
            if calls == 2 {
                return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "simulated"));
            }
            fs::rename(from, to)
        })
        .unwrap_err();
        assert!(error.contains("old app was kept in place"), "{error}");
        assert_eq!(fs::read_to_string(running.join("old.txt")).unwrap(), "old");
        assert!(!running.join("new.txt").exists());
        assert!(!backup.exists());
        assert_eq!(fs::read_to_string(staged.join("new.txt")).unwrap(), "new");

        // If the old bundle cannot be put back, the alert says where it is.
        let mut calls = 0;
        let error = swap(&running, &staged, &backup, |from, to| {
            calls += 1;
            if calls == 2 || calls == 3 {
                return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "simulated"));
            }
            fs::rename(from, to)
        })
        .unwrap_err();
        assert!(error.contains(&backup.display().to_string()), "{error}");
        assert!(error.contains(&running.display().to_string()), "{error}");
        assert_eq!(fs::read_to_string(backup.join("old.txt")).unwrap(), "old");
        assert!(!running.exists());
    }

    #[test]
    fn a_staged_app_is_copied_beside_and_swapped_with_a_kept_backup() {
        let place = Place::new("stage-swap");
        let running = place.0.join("Applications/Factkeep.app");
        old_app(&running, "0.5.0");
        let new_app = place.0.join("new/Factkeep.app");
        write_app(&new_app, "0.5.1", Some("0.5.1"), true);
        let stage_dir = place.0.join("Applications/.factkeep-update");
        stage_beside(&new_app, &stage_dir).unwrap();
        let staged = stage_dir.join(APP);
        assert_eq!(bundle_version(&staged).as_deref(), Some("0.5.1"));
        let backup = place.0.join("data/updates/previous/Factkeep.app");
        swap(&running, &staged, &backup, |from, to| fs::rename(from, to)).unwrap();
        assert_eq!(bundle_version(&running).as_deref(), Some("0.5.1"));
        assert_eq!(bundle_version(&backup).as_deref(), Some("0.5.0"));
        assert!(!staged.exists());
    }

    /// Scenario: desktop-update: The old bundle after the new one starts
    #[test]
    fn the_old_bundle_is_removed_when_the_new_version_starts() {
        let place = Place::new("cleanup");
        let data = place.0.join("data");
        let previous = data.join("updates/previous/Factkeep.app");
        old_app(&previous, "0.4.0");
        fs::create_dir_all(data.join("updates/0.5.1/unpacked/Factkeep.app")).unwrap();
        fs::write(data.join("updates/0.5.1/latest.json"), "{}").unwrap();
        // While the old version still runs, its backup stays for recovery.
        after_start(&data, "0.4.0");
        assert!(previous.is_dir());
        assert!(data.join("updates/0.5.1").is_dir());
        // When the new version starts, all update files go.
        after_start(&data, "0.5.1");
        assert!(!data.join("updates").exists());
        assert!(!previous.exists());
        // A start with no backup clears a staging folder that an update left.
        let other = Place::new("cleanup-stale");
        let other_data = other.0.join("data");
        fs::create_dir_all(other_data.join("updates/0.5.1")).unwrap();
        fs::write(other_data.join("updates/0.5.1/latest.json"), "{}").unwrap();
        after_start(&other_data, "0.4.0");
        assert!(!other_data.join("updates").exists());
    }

    /// Scenario: desktop-update: A build that is not a packed app
    #[test]
    fn a_build_from_a_folder_says_only_the_packed_app_updates_itself() {
        let place = Place::new("not-packed");
        let build = place.0.join("target/release/factkeep-desktop");
        fs::create_dir_all(build.parent().unwrap()).unwrap();
        fs::write(&build, "").unwrap();
        assert_eq!(running_bundle(&build), None);
        assert!(not_packed().contains("only the packed app updates itself"), "{}", not_packed());
        let bundle = place.0.join("Applications/Factkeep.app");
        let exe = bundle.join("Contents/MacOS/factkeep-desktop");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(&exe, "").unwrap();
        // A bundle layout without its Info.plist is not a packed app either.
        assert_eq!(running_bundle(&exe), None);
        fs::write(bundle.join("Contents/Info.plist"), plist("0.5.0")).unwrap();
        assert_eq!(running_bundle(&exe), Some(bundle.clone()));
        assert_eq!(system_message(true), None);
        let says = system_message(false).unwrap();
        assert!(says.contains("macOS only"), "{says}");
    }
}
