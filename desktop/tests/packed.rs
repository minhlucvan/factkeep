//! The packed app, started as a person starts it, with a script in its page. First pack it with `--trial`:
//!
//! ```bash
//! FACTKEEP_APP=$(desktop/pack.sh target/release/factkeep --trial) cargo test --manifest-path desktop/Cargo.toml -- --ignored
//! ```

use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::{env, fs, thread};

use base64::Engine as _;
use ed25519_dalek::{Signer, SigningKey};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const WAIT: Duration = Duration::from_secs(25);
/// An update downloads, verifies, unpacks and swaps an app; a packed test gives it longer.
const LONG: Duration = Duration::from_secs(60);

/// A folder of its own for one test, which goes with it.
struct Place(PathBuf);

/// The app while it runs. It goes with the test, however that ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Running {
    /// Waits until the app has quit.
    fn ends(mut self) {
        wait("the app did not end", || self.0.try_wait().unwrap().is_some());
    }

    /// Waits longer, for an app that downloads and installs an update first.
    fn ends_long(mut self) {
        wait_until("the app did not end", LONG, || self.0.try_wait().unwrap().is_some());
    }
}

fn wait(says: &str, is_so: impl FnMut() -> bool) {
    wait_until(says, WAIT, is_so);
}

fn wait_until(says: &str, limit: Duration, is_so: impl FnMut() -> bool) {
    let (end, mut is_so) = (Instant::now() + limit, is_so);
    while !is_so() {
        assert!(Instant::now() < end, "{says}");
        thread::sleep(Duration::from_millis(20));
    }
}

fn packed(name: &str) -> PathBuf {
    let app = env::var("FACTKEEP_APP").expect("FACTKEEP_APP names the app that `pack.sh --trial` packed");
    Path::new(&app).join("Contents/MacOS").join(name)
}

impl Place {
    /// A place on which the app never ran.
    fn empty(name: &str) -> Self {
        // No symlink in the path: Tauri's restart refuses a bundle under one, and /var is one.
        let base = fs::canonicalize(env::temp_dir()).unwrap_or_else(|_| env::temp_dir());
        let path = base.join(format!("factkeep-desktop-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(path.join("data")).unwrap();
        Self(path)
    }

    /// A place with a space that a person made before.
    fn new(name: &str) -> Self {
        let place = Self::empty(name);
        let (mut server, port) = place.serve("new", 0);
        let link = place.read("log");
        let code = link.split_once("/begin#").unwrap().1.split_whitespace().next().unwrap();
        let made = post(
            port,
            "/begin",
            "application/x-www-form-urlencoded",
            "",
            &format!("code={code}&name=Ana&space=Seeds"),
        );
        assert!(made.starts_with("HTTP/1.0 303"), "{made}");
        stop(&mut server);
        place
    }

    /// Runs a server on the folder of the app, as a person would in a terminal.
    fn serve(&self, how: &str, port: u16) -> (Child, u16) {
        let log = File::create(self.0.join("log")).unwrap();
        let mut server = Command::new(packed("factkeep"));
        let server =
            server.args(["server", how]).arg(self.folder()).args(["--listen", &format!("127.0.0.1:{port}")]);
        let server = server.stdout(Stdio::null()).stderr(log).spawn().unwrap();
        // This line comes after the link.
        wait("the server did not begin", || self.read("log").contains("clients at once"));
        let port = self
            .read("log")
            .split_once("listening on http://127.0.0.1:")
            .unwrap()
            .1
            .lines()
            .next()
            .unwrap()
            .parse();
        (server, port.unwrap())
    }

    fn folder(&self) -> PathBuf {
        self.0.join("data/server")
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).unwrap_or_default()
    }

    /// A key of an agent for the only space here, and the address of that space.
    fn agent(&self) -> (String, String) {
        let space =
            fs::read_dir(self.folder().join("workspaces")).unwrap().next().unwrap().unwrap().file_name();
        let space = space.into_string().unwrap();
        let mut key = Command::new(packed("factkeep"));
        key.args([
            "server",
            "key",
            "add",
            "--workspace",
            &space,
            "--name",
            "agents/reporter",
            "--role",
            "work",
            "--dir",
        ]);
        let key = key.arg(self.folder()).output().unwrap();
        (String::from_utf8(key.stdout).unwrap().trim().to_owned(), space)
    }

    /// Starts the app with a script in its first page.
    fn start(&self, script: &str, more: &[(&str, &str)]) -> Running {
        self.start_in(&packed("factkeep-desktop"), script, more, None)
    }

    /// Starts the app from another bundle, with a script in its first page, and a file for its error output.
    fn start_in(&self, exe: &Path, script: &str, more: &[(&str, &str)], stderr: Option<PathBuf>) -> Running {
        let (told, asked) = (self.0.join("told"), self.0.join("script.js"));
        let _ = fs::remove_file(&told);
        let _ = fs::remove_file(self.0.join("notes"));
        let _ = fs::remove_file(self.0.join("stderr"));
        fs::write(&asked, script).unwrap();
        let mut app = Command::new(exe);
        app.env("FACTKEEP_DESKTOP_DATA", self.0.join("data"))
            .env("FACTKEEP_TRIAL_SCRIPT", &asked)
            .env("FACTKEEP_TRIAL_TOLD", &told)
            .envs(more.iter().copied())
            .stdout(Stdio::null());
        if let Some(path) = stderr {
            app.stderr(File::create(path).unwrap());
        }
        Running(app.spawn().unwrap())
    }

    /// Starts the app from another bundle with its error output kept in `stderr`.
    fn start_logged(&self, exe: &Path, script: &str, more: &[(&str, &str)]) -> Running {
        self.start_in(exe, script, more, Some(self.0.join("stderr")))
    }

    /// What the script gave.
    fn told(&self) -> String {
        wait("the page told nothing", || !self.read("told").is_empty());
        self.read("told")
    }

    /// Starts the app, runs a script in its page, and gives what the script gave. Then the app has quit.
    fn run(&self, script: &str, more: &[(&str, &str)]) -> String {
        self.start(script, more).ends();
        self.read("told")
    }
}

/// Stops a program as a terminal does.
fn stop(program: &mut Child) {
    Command::new("/bin/kill").args(["-TERM", &program.id().to_string()]).status().unwrap();
    program.wait().unwrap();
}

fn listens(port: u16) -> bool {
    TcpStream::connect(("127.0.0.1", port)).is_ok()
}

fn post(port: u16, path: &str, kind: &str, more: &str, body: &str) -> String {
    let mut line = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let length = body.len();
    write!(line, "POST {path} HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://127.0.0.1:{port}\r\nX-Factkeep-Instance: one\r\n{more}Content-Type: {kind}\r\nContent-Length: {length}\r\n\r\n{body}").unwrap();
    let mut said = String::new();
    line.read_to_string(&mut said).unwrap();
    said
}

fn by_agent(port: u16, (key, space): &(String, String), path: &str, body: &str) {
    let said = post(
        port,
        &format!("/s/{space}{path}"),
        "application/json",
        &format!("Authorization: Bearer {key}\r\n"),
        body,
    );
    assert!(said.starts_with("HTTP/1.0 200"), "{path}: {said}");
}

/// The same, and what the server said as JSON.
fn by_agent_said(port: u16, (key, space): &(String, String), path: &str, body: &str) -> Value {
    let said = post(
        port,
        &format!("/s/{space}{path}"),
        "application/json",
        &format!("Authorization: Bearer {key}\r\n"),
        body,
    );
    assert!(said.starts_with("HTTP/1.0 200"), "{path}: {said}");
    serde_json::from_str(said.split_once("\r\n\r\n").unwrap().1).unwrap()
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const SEEN: &str = "for (let i = 0; i < 200 && !document.body.innerText.includes('New page'); i++) await new Promise(r => setTimeout(r, 50));";

/// Scenario: desktop-app: A later start
/// Scenario: first-day: A returning window lands on Home
#[test]
#[ignore = "needs the packed app"]
fn a_packed_app_shows_the_space_and_stays_signed_in() {
    let place = Place::new("shows");
    let script = format!(
        "{SEEN} const me = await fetch('/v1/me'); return [me.status, location.pathname, document.body.innerText.includes('New page'), document.cookie, location.origin].join(' ')"
    );
    let first = place.run(&script, &[]);
    assert!(first.starts_with("200 /home true  http://127.0.0.1:"), "{first}");
    assert_eq!(place.run(&script, &[]), first, "a later start has the same address, and asks for no key");
}

/// Scenario: desktop-app: A page calls the shell
/// Scenario: desktop-update: A page cannot update
#[test]
#[ignore = "needs the packed app"]
fn a_page_may_call_nothing() {
    let place = Place::new("calls");
    let mark = place.0.join("mark");
    let script = "const said = []; const all = window.__TAURI_INTERNALS__;
        for (const [name, given] of [['touch', {}], ['plugin:window|close', {label: 'main'}], ['plugin:event|listen', {event: 'x', target: {kind: 'Any'}, handler: 0}], ['plugin:webview|internal_toggle_devtools', {}]])
            said.push(!all ? 'none' : await Promise.race([all.invoke(name, given).then(() => 'DONE', () => 'refused'), new Promise(r => setTimeout(() => r('silent'), 2000))]));
        return said.join(' ')";
    let given = [("FACTKEEP_TRIAL_MARK", mark.to_str().unwrap())];
    // The shell's own page may call `touch`. Otherwise "refused" would say nothing.
    let own = place.run(script, &[given[0], ("FACTKEEP_TRIAL_OWN", "1")]);
    assert!(own.starts_with("DONE "), "{own}");
    fs::remove_file(&mark).unwrap();

    let page = place.run(&format!("{SEEN} {script}"), &given);
    assert!(!page.contains("DONE"), "{page}");
    assert!(!mark.exists(), "a page changed something on the computer");
}

/// Scenario: desktop-app: A link to another site
#[test]
#[ignore = "needs the packed app"]
fn another_address_does_not_open_in_the_window() {
    let place = Place::new("leaves");
    let other = TcpListener::bind("127.0.0.1:0").unwrap();
    other.set_nonblocking(true).unwrap();
    let to = format!("http://{}/other", other.local_addr().unwrap());
    let script = format!(
        "{SEEN} const was = location.origin; location.href = '{to}'; await new Promise(r => setTimeout(r, 700));
         const a = document.createElement('a'); a.href = '{to}'; a.target = '_blank'; document.body.append(a); a.click();
         await new Promise(r => setTimeout(r, 700)); return location.origin === was"
    );
    let outside = place.0.join("outside");
    assert_eq!(place.run(&script, &[("FACTKEEP_TRIAL_OUTSIDE", outside.to_str().unwrap())]), "true");
    assert_eq!(fs::read_to_string(outside).unwrap(), format!("{to}\n{to}\n"), "both go to the browser");
    // On a click, WebKit already opens a connection, before anyone decides. Nothing may be said on it.
    while let Ok((mut line, _)) = other.accept() {
        line.set_nonblocking(false).unwrap();
        line.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let mut said = Vec::new();
        let _ = line.read_to_end(&mut said);
        assert!(said.is_empty(), "the window asked the other address: {}", String::from_utf8_lossy(&said));
    }
}

/// Scenario: desktop-app: The shell ends by a fault
#[test]
#[ignore = "needs the packed app"]
fn nothing_runs_after_quitting() {
    let place = Place::new("quits");
    let port = place.run(&format!("{SEEN} return location.port"), &[]);
    let port: u16 = port.parse().unwrap();
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err(), "the server still listens");
}

const PORT: &str = "return location.port";
/// An invented task that an agent takes, and an invented page that it hands in.
const ASKS: &str =
    r#"{"tasks":[{"name":"peas","title":"Count the peas","goal":"One number","for":"agents/reporter"}]}"#;

/// Scenario: desktop-app: The first start
/// Scenario: first-day: The first open asks nothing
#[test]
#[ignore = "needs the packed app"]
fn a_first_start_makes_a_space_and_shows_home() {
    let place = Place::empty("first");
    let script = "for (let i = 0; i < 400 && !document.querySelector('[data-home]'); i++) await new Promise(r => setTimeout(r, 50));
        return [location.pathname, !!document.querySelector('[data-home]'), document.body.innerText.includes('Welcome to Factkeep'),
            !!document.querySelector('[name=code]'), !!document.querySelector('.steps'), document.body.innerText.includes('Set up ')].join('|')";
    assert_eq!(place.run(script, &[]), "/home|true|true|false|false|false");
    let workspaces = fs::read_dir(place.folder().join("workspaces")).unwrap().count();
    assert_eq!(workspaces, 1, "the app made one local space");
    assert!(!place.read("data/server.log").contains("/begin#"), "the link stays in no file");
}

/// Scenario: desktop-app: The port is taken
#[test]
#[ignore = "needs the packed app"]
fn a_taken_port_is_named_and_no_other_is_used() {
    let place = Place::new("taken");
    let port = place.run(&format!("{SEEN} {PORT}"), &[]);
    let other = TcpListener::bind(format!("127.0.0.1:{port}")).unwrap();
    place.start("return 1", &[]).ends();
    assert!(
        place.read("notes").contains(&format!("asked: Another program uses port {port}")),
        "{}",
        place.read("notes")
    );
    drop(other);
    assert_eq!(place.run(&format!("{SEEN} {PORT}"), &[]), port);
}

/// Scenario: desktop-app: A server already runs on the folder
#[test]
#[ignore = "needs the packed app"]
fn a_server_of_a_person_is_used_and_goes_on() {
    let place = Place::new("theirs");
    let (mut server, port) = place.serve("run", 0);
    assert_eq!(place.run(&format!("{SEEN} {PORT}"), &[]), port.to_string());
    assert!(listens(port), "the app stopped a server that is not its own");
    stop(&mut server);
}

/// Scenario: desktop-app: The shell ends by a fault
#[test]
#[ignore = "needs the packed app"]
fn a_killed_shell_leaves_one_server_that_the_next_start_stops() {
    let place = Place::new("killed");
    let app = place.start(&format!("{SEEN} {PORT}"), &[("FACTKEEP_TRIAL_END", "stay")]);
    let port: u16 = place.told().parse().unwrap();
    let lock = place.read("data/server/server.lock");
    drop(app);
    assert!(listens(port), "agents lost the server");
    let again = place.start(&format!("{SEEN} {PORT}"), &[("FACTKEEP_TRIAL_END", "stay")]);
    assert_eq!(place.told(), port.to_string());
    assert_eq!(place.read("data/server/server.lock"), lock, "a second server began");
    drop(again);
    place.run(&format!("{SEEN} {PORT}"), &[]);
    assert!(!listens(port), "nobody stops the server of the first start");
}

fn started(id: u32) -> String {
    let said =
        Command::new("/bin/ps").env("LC_ALL", "C").args(["-o", "lstart=", "-p", &id.to_string()]).output();
    String::from_utf8(said.unwrap().stdout).unwrap().trim().to_owned()
}

/// Several servers run on one computer. The lock of the first folder names the process of the second, as it can after a
/// fault, and somebody else has that lock. Whatever the app kept, the second server goes on.
#[test]
#[ignore = "needs the packed app"]
fn the_server_of_another_folder_is_never_stopped() {
    let (place, other) = (Place::new("first"), Place::new("second"));
    let (mut server, port) = other.serve("run", 0);
    let (id, lock) = (server.id(), place.folder().join("server.lock"));
    fs::write(&lock, format!("{id} 127.0.0.1:{port}\n")).unwrap();
    let held = File::options().write(true).open(&lock).unwrap();
    held.try_lock().unwrap();
    // The last one is the worst case: the number and the start both fit, and only the lock does not.
    for kept in [
        String::new(),
        id.to_string(),
        format!("{id} Thu Jan  1 00:00:00 1970"),
        format!("{id} {}", started(id)),
    ] {
        fs::write(place.0.join("data/pid"), &kept).unwrap();
        place.start("return 1", &[]).ends();
        assert!(
            place.read("notes").contains("asked: Factkeep could not start"),
            "{kept}: {}",
            place.read("notes")
        );
        assert!(
            server.try_wait().unwrap().is_none() && listens(port),
            "{kept}: the app stopped another server"
        );
    }
    drop(held);
    // With the lock free, the app starts its own, and quitting stops only that one.
    let own: u16 = place.run(&format!("{SEEN} {PORT}"), &[]).parse().unwrap();
    assert!(own != port && !listens(own) && listens(port));
    stop(&mut server);
}

/// The number that the app kept is that of a server which a person started later on the same folder. The start differs.
#[test]
#[ignore = "needs the packed app"]
fn a_number_that_came_again_stops_nobody() {
    let place = Place::new("number");
    let (mut server, port) = place.serve("run", 0);
    fs::write(place.0.join("data/pid"), format!("{} Thu Jan  1 00:00:00 1970", server.id())).unwrap();
    assert_eq!(place.run(&format!("{SEEN} {PORT}"), &[]), port.to_string());
    assert!(listens(port), "the app stopped a server that it did not start");
    stop(&mut server);
}

/// A server that ends by a fault begins again, and the window is signed in to it.
#[test]
#[ignore = "needs the packed app"]
fn a_server_that_ended_begins_again() {
    let place = Place::new("again");
    let app = place.start(&format!("{SEEN} {PORT}"), &[("FACTKEEP_TRIAL_END", "stay")]);
    let port: u16 = place.told().parse().unwrap();
    let lock = place.read("data/server/server.lock");
    Command::new("/bin/kill").args(["-KILL", lock.split(' ').next().unwrap()]).status().unwrap();
    wait("no server came", || listens(port) && place.read("data/server/server.lock") != lock);
    drop(app);
    place.run(&format!("{SEEN} {PORT}"), &[]);
}

/// Scenario: desktop-app: Quitting while an agent works
#[test]
#[ignore = "needs the packed app"]
fn quitting_names_the_agent_at_work_and_stops_only_after_a_yes() {
    let place = Place::new("asks");
    let agent = place.agent();
    let work = |answers: &str| {
        let app = place.start(
            &format!("{SEEN} {PORT}"),
            &[("FACTKEEP_TRIAL_END", "quit"), ("FACTKEEP_TRIAL_ANSWERS", answers)],
        );
        let port: u16 = place.told().parse().unwrap();
        (app, port)
    };
    let (mut server, port) = place.serve("run", 0);
    by_agent(port, &agent, "/v1/do/task.assign", ASKS);
    by_agent(port, &agent, "/v1/do/task.claim", "{}");
    stop(&mut server);

    let (app, port) = work("at work=Cancel");
    wait("nobody asked", || place.read("notes").contains("asked: reporter is at work"));
    thread::sleep(Duration::from_millis(500));
    assert!(listens(port), "the server stopped without a yes");
    drop(app);
    let (app, port) = work("at work=Quit");
    app.ends();
    assert!(!listens(port));
}

/// Scenario: desktop-app: The window is closed
/// Scenario: desktop-app: An agent hands in a page
#[test]
#[ignore = "needs the packed app"]
fn notices_come_while_the_window_is_closed_and_show_no_page() {
    let place = Place::new("notices");
    let agent = place.agent();
    let _app = place.start(&format!("{SEEN} {PORT}"), &[("FACTKEEP_TRIAL_END", "close")]);
    let port: u16 = place.told().parse().unwrap();
    // The shell first learns what waits already.
    thread::sleep(Duration::from_secs(4));
    // A page that waits for a yes is a draft of a claimed task that needs a yes, not a page pushed at its own address.
    let asks = r#"{"tasks":[{"name":"peas","title":"Count the peas","goal":"One number","for":"agents/reporter","needs_yes":true}]}"#;
    by_agent(port, &agent, "/v1/do/task.assign", asks);
    let claimed = by_agent_said(port, &agent, "/v1/do/task.claim", "{}");
    let page = serde_json::json!({
        "held": claimed["held"],
        "artifacts": [{"key": "shop/peas", "artifact": {"_artifact": {"title": "A secret price", "body": {"markdown": "12 for each"}}}}],
        "note": "Done",
        "done": true,
    });
    by_agent(port, &agent, "/v1/team/push", &page.to_string());
    wait("no notice came", || place.read("notes").contains("notice: reporter asks for your yes"));
    assert!(
        !place.read("notes").contains("secret") && !place.read("notes").contains("12 for"),
        "{}",
        place.read("notes")
    );
}

fn tree(root: &Path) -> Vec<(String, String)> {
    fn walk(root: &Path, at: &Path, out: &mut Vec<(String, String)>) {
        let Ok(entries) = fs::read_dir(at) else { return };
        let mut paths: Vec<PathBuf> = entries.map(|entry| entry.unwrap().path()).collect();
        paths.sort();
        for path in paths {
            let relative = path.strip_prefix(root).unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                // The shared files SQLite keeps and the search index it rebuilds are not the person's pages.
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                if name.ends_with("-wal")
                    || name.ends_with("-shm")
                    || name.ends_with("-journal")
                    || name.starts_with("index.db")
                {
                    continue;
                }
                out.push((relative, sha256(&fs::read(&path).unwrap_or_default())));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out
}

fn bundle_version(bundle: &Path) -> String {
    let said = Command::new("/usr/libexec/PlistBuddy")
        .args(["-c", "Print :CFBundleShortVersionString"])
        .arg(bundle.join("Contents/Info.plist"))
        .output()
        .unwrap();
    assert!(said.status.success(), "no version in {}", bundle.display());
    String::from_utf8(said.stdout).unwrap().trim().to_owned()
}

fn sha256(text: &[u8]) -> String {
    let mut out = String::new();
    for byte in Sha256::digest(text) {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn test_key(seed: u8) -> (SigningKey, String) {
    let key = SigningKey::from_bytes(&[seed; 32]);
    let public = base64::engine::general_purpose::STANDARD.encode(key.verifying_key().to_bytes());
    (key, public)
}

fn sign(key: &SigningKey, bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(key.sign(bytes).to_bytes())
}

fn manifest_text(version: &str, notes: &str, downloads: &[(&str, &str, u64, &str)]) -> String {
    let mut out = String::new();
    out.push_str("{\n");
    out.push_str(&format!("  \"version\": {},\n", serde_json::to_string(version).unwrap()));
    out.push_str("  \"published_at\": \"2027-01-15T00:00:00Z\",\n");
    out.push_str(&format!("  \"notes\": {},\n", serde_json::to_string(notes).unwrap()));
    out.push_str("  \"downloads\": {\n");
    for (index, (triple, url, size, sha)) in downloads.iter().enumerate() {
        out.push_str(&format!("    \"{triple}\": {{\n"));
        out.push_str(&format!("      \"url\": {},\n", serde_json::to_string(url).unwrap()));
        out.push_str(&format!("      \"size\": {size},\n"));
        out.push_str(&format!("      \"sha256\": {}\n", serde_json::to_string(sha).unwrap()));
        out.push_str(if index + 1 == downloads.len() { "    }\n" } else { "    },\n" });
    }
    out.push_str("  }\n}\n");
    out
}

fn codesign(path: &Path) {
    let said = Command::new("/usr/bin/codesign").args(["--force", "--sign", "-"]).arg(path).output().unwrap();
    assert!(
        said.status.success(),
        "codesign failed for {}: {}",
        path.display(),
        String::from_utf8_lossy(&said.stderr)
    );
}

fn raise_version(app: &Path, version: &str) {
    for key in ["CFBundleShortVersionString", "CFBundleVersion"] {
        let said = Command::new("/usr/libexec/PlistBuddy")
            .arg("-c")
            .arg(format!("Set :{key} {version}"))
            .arg(app.join("Contents/Info.plist"))
            .output()
            .unwrap();
        assert!(said.status.success(), "PlistBuddy failed for {key}");
    }
}

/// Writes a factkeep that reports the new version for --version and hands everything else to the real program.
fn write_wrapper(path: &Path, source: &Path, version: &str) {
    fs::write(
        source,
        "#include <libgen.h>\n#include <stdio.h>\n#include <string.h>\n#include <unistd.h>\nint main(int argc, char **argv) {\n    if (argc > 1 && strcmp(argv[1], \"--version\") == 0) { printf(\"factkeep %s\\n\", VERSION); return 0; }\n    char program[4096];\n    snprintf(program, sizeof program, \"%s\", argv[0]);\n    char real[4096];\n    snprintf(real, sizeof real, \"%s/factkeep.real\", dirname(program));\n    argv[0] = real;\n    execv(real, argv);\n    perror(\"factkeep.real\");\n    return 127;\n}\n",
    )
    .unwrap();
    let built = Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
        .arg(format!("-DVERSION=\"{version}\""))
        .arg("-o")
        .arg(path)
        .arg(source)
        .status()
        .unwrap();
    assert!(built.success(), "cc could not build the fake newer factkeep");
}

fn zip_app(app: &Path, zip: &Path) {
    let done = Command::new("/usr/bin/ditto")
        .args(["-c", "-k", "--keepParent", "--norsrc"])
        .arg(app.file_name().unwrap())
        .arg(zip)
        .current_dir(app.parent().unwrap())
        .status()
        .unwrap();
    assert!(done.success(), "ditto could not zip the app");
}

struct Feed {
    addr: String,
    stop: Arc<AtomicBool>,
    hits: Arc<Mutex<Vec<String>>>,
    handle: Option<thread::JoinHandle<()>>,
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
            thread::spawn(move || {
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
                            thread::sleep(Duration::from_millis(5));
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

    fn zip_hits(&self) -> usize {
        self.hits.lock().unwrap().iter().filter(|path| path.ends_with(".zip")).count()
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

fn pids_matching(pattern: &str) -> Vec<u32> {
    let said = Command::new("/usr/bin/pgrep").args(["-f", pattern]).output().unwrap();
    String::from_utf8_lossy(&said.stdout).lines().filter_map(|line| line.trim().parse().ok()).collect()
}

fn kill_matching(pattern: &str) {
    for _ in 0..100 {
        if pids_matching(pattern).is_empty() {
            return;
        }
        let _ = Command::new("/usr/bin/pkill").args(["-TERM", "-f", pattern]).status();
        thread::sleep(Duration::from_millis(50));
    }
    let _ = Command::new("/usr/bin/pkill").args(["-KILL", "-f", pattern]).status();
    thread::sleep(Duration::from_millis(100));
}

fn stop_server(place: &Place) {
    if let Ok(said) = fs::read_to_string(place.0.join("data/pid"))
        && let Some(id) = said.split_whitespace().next().and_then(|id| id.parse::<u32>().ok())
    {
        let _ = Command::new("/bin/kill").args(["-TERM", &id.to_string()]).status();
    }
}

/// Stops the app that a restart opened and its server, so a test leaves nothing behind.
fn pattern_of(bundle: &Path) -> String {
    fs::canonicalize(bundle)
        .unwrap_or_else(|_| bundle.to_path_buf())
        .join("Contents/MacOS/factkeep-desktop")
        .to_string_lossy()
        .into_owned()
}

fn clean_up(place: &Place, pattern: &str, port: u16) {
    kill_matching(pattern);
    stop_server(place);
    wait_until("the server did not stop", WAIT, || !listens(port));
}

struct Prepared {
    bundle: PathBuf,
    current: String,
    new_version: String,
    public: String,
    feed: Feed,
}

/// Copies the packed trial app where an update can write beside it, and builds a fake newer app and its signed feed.
fn prepare_update(place: &Place, tamper: bool, sign_seed: u8, trust_seed: u8) -> Prepared {
    let source = env::var("FACTKEEP_APP").expect("FACTKEEP_APP names the app that pack.sh --trial packed");
    let applications = place.0.join("Applications");
    fs::create_dir_all(&applications).unwrap();
    let bundle = applications.join("Factkeep.app");
    let copied = Command::new("/usr/bin/ditto").arg(&source).arg(&bundle).status().unwrap();
    assert!(copied.success(), "ditto could not copy the packed app");
    let current = bundle_version(&bundle);
    let mut next = semver::Version::parse(&current).unwrap();
    next.patch += 1;
    let new_version = next.to_string();

    let newer = place.0.join("new/Factkeep.app");
    let copied = Command::new("/usr/bin/ditto").arg(&source).arg(&newer).status().unwrap();
    assert!(copied.success(), "ditto could not copy the app for the newer version");
    raise_version(&newer, &new_version);
    let macos = newer.join("Contents/MacOS");
    let real = macos.join("factkeep");
    let kept = macos.join("factkeep.real");
    fs::rename(&real, &kept).unwrap();
    write_wrapper(&real, &place.0.join("new/factkeep-wrapper.c"), &new_version);
    codesign(&real);
    codesign(&kept);
    codesign(&macos.join("factkeep-desktop"));
    codesign(&newer);
    let zip = place.0.join("new/update.zip");
    zip_app(&newer, &zip);
    let zip_bytes = fs::read(&zip).unwrap();
    let served = if tamper {
        let mut changed = zip_bytes.clone();
        let middle = changed.len() / 2;
        changed[middle] ^= 0x01;
        changed
    } else {
        zip_bytes.clone()
    };

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let base = format!("http://{addr}/");
    let target = if cfg!(target_arch = "aarch64") { "aarch64-apple-darwin" } else { "x86_64-apple-darwin" };
    let zip_name = format!("factkeep-desktop-{new_version}-{target}.zip");
    let url = format!("{base}{zip_name}");
    let sha = sha256(&zip_bytes);
    let manifest = manifest_text(
        &new_version,
        "Fixes the peas in the update.",
        &[(target, &url, zip_bytes.len() as u64, &sha)],
    );
    let (signer, _) = test_key(sign_seed);
    let (_, public) = test_key(trust_seed);
    let signature = sign(&signer, manifest.as_bytes());
    let feed = Feed::start(
        listener,
        vec![
            ("/latest.json".to_owned(), manifest.into_bytes()),
            ("/latest.json.sig".to_owned(), signature.into_bytes()),
            (format!("/{zip_name}"), served),
        ],
    );
    Prepared { bundle, current, new_version, public, feed }
}

/// Scenario: desktop-update: A newer release is offered
/// Scenario: desktop-update: A verified release
/// Scenario: desktop-update: Restart into the new version
/// Scenario: desktop-update: The old bundle after the new one starts
#[test]
#[ignore = "needs the packed app"]
fn a_packed_app_updates_and_restarts_into_the_new_version() {
    let place = Place::new("update-restart");
    let prepared = prepare_update(&place, false, 11, 11);
    let exe = prepared.bundle.join("Contents/MacOS/factkeep-desktop");
    let pattern = pattern_of(&prepared.bundle);
    let workspaces = tree(&place.folder().join("workspaces"));
    let feed_url = prepared.feed.url("/latest.json");
    let answers = "is available=Update\nis ready=Restart Now";
    let app = place.start_in(
        &exe,
        "return location.port",
        &[
            ("FACTKEEP_TRIAL_END", "stay"),
            ("FACTKEEP_TRIAL_UPDATE_FEED", feed_url.as_str()),
            ("FACTKEEP_TRIAL_UPDATE_KEY", prepared.public.as_str()),
            ("FACTKEEP_TRIAL_ANSWERS", answers),
        ],
        None,
    );
    let port: u16 = place.told().parse().unwrap();
    let old_server = place.read("data/pid");
    app.ends_long();

    wait_until("the new version did not clean up the update files", LONG, || {
        !place.0.join("data/updates").exists()
    });
    wait_until("the new app did not open", LONG, || !pids_matching(&pattern).is_empty());
    wait_until("the new server did not begin", LONG, || {
        place.read("data/pid") != old_server && !place.read("data/pid").is_empty()
    });
    wait_until("the new server does not listen", LONG, || listens(port));

    assert_eq!(bundle_version(&prepared.bundle), prepared.new_version);
    let said =
        Command::new(prepared.bundle.join("Contents/MacOS/factkeep")).arg("--version").output().unwrap();
    assert!(said.status.success(), "the new app did not say its version");
    assert_eq!(
        String::from_utf8(said.stdout).unwrap().trim(),
        format!("factkeep {}", prepared.new_version),
        "the new app reports another version"
    );
    assert!(!place.0.join("data/updates").exists(), "the old bundle was not removed");
    assert_eq!(tree(&place.folder().join("workspaces")), workspaces, "the data folder changed");
    let notes = place.read("notes");
    assert!(notes.contains(&format!("asked: Factkeep {} is available", prepared.new_version)), "{notes}");
    assert!(notes.contains(&format!("asked: Factkeep {} is ready", prepared.new_version)), "{notes}");
    clean_up(&place, &pattern, port);
}

/// Scenario: desktop-update: Later
/// Scenario: desktop-update: Later after the install
#[test]
#[ignore = "needs the packed app"]
fn a_packed_app_keeps_running_on_later_and_opens_the_new_version_next_start() {
    let place = Place::new("update-later");
    let prepared = prepare_update(&place, false, 11, 11);
    let exe = prepared.bundle.join("Contents/MacOS/factkeep-desktop");
    let workspaces = tree(&place.folder().join("workspaces"));
    let feed_url = prepared.feed.url("/latest.json");
    let answers = "is available=Update\nis ready=Later";
    let mut app = place.start_in(
        &exe,
        "return location.port",
        &[
            ("FACTKEEP_TRIAL_END", "stay"),
            ("FACTKEEP_TRIAL_UPDATE_FEED", feed_url.as_str()),
            ("FACTKEEP_TRIAL_UPDATE_KEY", prepared.public.as_str()),
            ("FACTKEEP_TRIAL_ANSWERS", answers),
        ],
        None,
    );
    let port: u16 = place.told().parse().unwrap();
    wait_until("the update was not installed", LONG, || {
        bundle_version(&prepared.bundle) == prepared.new_version
    });
    wait_until("the ready dialog was not shown", LONG, || {
        place.read("notes").contains(&format!("asked: Factkeep {} is ready", prepared.new_version))
    });
    thread::sleep(Duration::from_millis(800));
    assert!(app.0.try_wait().unwrap().is_none(), "Later quit the old app");
    let previous = place.0.join("data/updates/previous/Factkeep.app");
    assert_eq!(bundle_version(&previous), prepared.current);
    assert!(place.0.join("data/updates").is_dir(), "Later removed the update files");
    assert_eq!(tree(&place.folder().join("workspaces")), workspaces);

    // Stop the old app and its server; the next start opens the new version without downloading it again.
    stop(&mut app.0);
    stop_server(&place);
    wait_until("the old server did not stop", WAIT, || !listens(port));
    let next = place.start_in(&exe, "return location.port", &[], None);
    next.ends_long();
    assert_eq!(bundle_version(&prepared.bundle), prepared.new_version);
    wait_until("the new version did not clean up the update files", LONG, || {
        !place.0.join("data/updates").exists()
    });
    assert!(!previous.exists());
    assert_eq!(tree(&place.folder().join("workspaces")), workspaces);
    assert_eq!(prepared.feed.zip_hits(), 1, "the next start downloaded the update again");
}

/// Scenario: desktop-update: A tampered archive
#[test]
#[ignore = "needs the packed app"]
fn a_packed_app_refuses_a_tampered_archive() {
    let place = Place::new("update-tampered");
    let prepared = prepare_update(&place, true, 11, 11);
    let exe = prepared.bundle.join("Contents/MacOS/factkeep-desktop");
    let pattern = pattern_of(&prepared.bundle);
    let workspaces = tree(&place.folder().join("workspaces"));
    let feed_url = prepared.feed.url("/latest.json");
    let answers = "is available=Update";
    let mut app = place.start_in(
        &exe,
        "return location.port",
        &[
            ("FACTKEEP_TRIAL_END", "stay"),
            ("FACTKEEP_TRIAL_UPDATE_FEED", feed_url.as_str()),
            ("FACTKEEP_TRIAL_UPDATE_KEY", prepared.public.as_str()),
            ("FACTKEEP_TRIAL_ANSWERS", answers),
        ],
        None,
    );
    let port: u16 = place.told().parse().unwrap();
    wait_until("the tampered archive was not refused", LONG, || {
        place.read("notes").contains("asked: Factkeep could not update")
    });
    let notes = place.read("notes");
    assert!(notes.contains(&format!("asked: Factkeep {} is available", prepared.new_version)), "{notes}");
    assert_eq!(bundle_version(&prepared.bundle), prepared.current);
    assert!(!place.0.join("data/updates").exists(), "a refused update left files");
    assert_eq!(tree(&place.folder().join("workspaces")), workspaces);
    assert_eq!(prepared.feed.zip_hits(), 1);
    stop(&mut app.0);
    stop_server(&place);
    wait_until("the server did not stop", WAIT, || !listens(port));
    kill_matching(&pattern);
}

/// Scenario: desktop-update: A manifest not signed by Factkeep
#[test]
#[ignore = "needs the packed app"]
fn a_packed_app_refuses_a_manifest_signed_with_another_key() {
    let place = Place::new("update-wrong-key");
    let prepared = prepare_update(&place, false, 12, 11);
    let exe = prepared.bundle.join("Contents/MacOS/factkeep-desktop");
    let pattern = pattern_of(&prepared.bundle);
    let workspaces = tree(&place.folder().join("workspaces"));
    let feed_url = prepared.feed.url("/latest.json");
    let answers = "is available=Update";
    let mut app = place.start_logged(
        &exe,
        "return location.port",
        &[
            ("FACTKEEP_TRIAL_END", "stay"),
            ("FACTKEEP_TRIAL_UPDATE_FEED", feed_url.as_str()),
            ("FACTKEEP_TRIAL_UPDATE_KEY", prepared.public.as_str()),
            ("FACTKEEP_TRIAL_ANSWERS", answers),
        ],
    );
    let port: u16 = place.told().parse().unwrap();
    wait_until("the wrong key was not refused", LONG, || {
        place.read("stderr").contains("not signed by Factkeep")
    });
    let notes = place.read("notes");
    assert!(!notes.contains("is available"), "a manifest with another key was offered: {notes}");
    assert!(
        !notes.contains("asked: Factkeep could not check"),
        "an automatic check showed an alert: {notes}"
    );
    assert_eq!(bundle_version(&prepared.bundle), prepared.current);
    assert!(!place.0.join("data/updates").exists());
    assert_eq!(prepared.feed.zip_hits(), 0);
    assert_eq!(tree(&place.folder().join("workspaces")), workspaces);
    stop(&mut app.0);
    stop_server(&place);
    wait_until("the server did not stop", WAIT, || !listens(port));
    kill_matching(&pattern);
}

/// Scenario: desktop-update: An agent is at work
#[test]
#[ignore = "needs the packed app"]
fn restarting_with_an_agent_at_work_asks_first_and_a_no_keeps_the_old_app() {
    let place = Place::new("update-work");
    let agent = place.agent();
    let (mut server, port) = place.serve("run", 0);
    by_agent(port, &agent, "/v1/do/task.assign", ASKS);
    by_agent(port, &agent, "/v1/do/task.claim", "{}");
    stop(&mut server);
    let prepared = prepare_update(&place, false, 11, 11);
    let exe = prepared.bundle.join("Contents/MacOS/factkeep-desktop");
    let pattern = pattern_of(&prepared.bundle);
    let workspaces = tree(&place.folder().join("workspaces"));
    let feed_url = prepared.feed.url("/latest.json");
    let answers = "is available=Update\nis ready=Restart Now\nat work=Cancel";
    let mut app = place.start_in(
        &exe,
        "return location.port",
        &[
            ("FACTKEEP_TRIAL_END", "stay"),
            ("FACTKEEP_TRIAL_UPDATE_FEED", feed_url.as_str()),
            ("FACTKEEP_TRIAL_UPDATE_KEY", prepared.public.as_str()),
            ("FACTKEEP_TRIAL_ANSWERS", answers),
        ],
        None,
    );
    let told: u16 = place.told().parse().unwrap();
    wait_until("the agent's question was not asked", LONG, || {
        place.read("notes").contains("asked: reporter is at work")
    });
    thread::sleep(Duration::from_millis(800));
    let notes = place.read("notes");
    assert!(notes.contains(&format!("asked: Factkeep {} is ready", prepared.new_version)), "{notes}");
    assert!(app.0.try_wait().unwrap().is_none(), "a no quit the old app");
    assert_eq!(bundle_version(&prepared.bundle), prepared.new_version);
    let previous = place.0.join("data/updates/previous/Factkeep.app");
    assert_eq!(bundle_version(&previous), prepared.current);
    assert!(place.0.join("data/updates").is_dir(), "a no removed the update files");
    assert_eq!(tree(&place.folder().join("workspaces")), workspaces);
    assert!(listens(told), "a no stopped the server");
    stop(&mut app.0);
    stop_server(&place);
    wait_until("the server did not stop", WAIT, || !listens(told));
    kill_matching(&pattern);
}

/// Scenario: desktop-update: An agent is at work
/// Scenario: desktop-update: Restart into the new version
#[test]
#[ignore = "needs the packed app"]
fn restarting_with_an_agent_at_work_after_a_yes_opens_the_new_version() {
    let place = Place::new("update-work-yes");
    let agent = place.agent();
    let (mut server, port) = place.serve("run", 0);
    by_agent(port, &agent, "/v1/do/task.assign", ASKS);
    by_agent(port, &agent, "/v1/do/task.claim", "{}");
    stop(&mut server);
    let prepared = prepare_update(&place, false, 11, 11);
    let exe = prepared.bundle.join("Contents/MacOS/factkeep-desktop");
    let pattern = pattern_of(&prepared.bundle);
    let workspaces = tree(&place.folder().join("workspaces"));
    let feed_url = prepared.feed.url("/latest.json");
    let answers = "is available=Update\nis ready=Restart Now\nat work=Restart Now";
    let app = place.start_in(
        &exe,
        "return location.port",
        &[
            ("FACTKEEP_TRIAL_END", "stay"),
            ("FACTKEEP_TRIAL_UPDATE_FEED", feed_url.as_str()),
            ("FACTKEEP_TRIAL_UPDATE_KEY", prepared.public.as_str()),
            ("FACTKEEP_TRIAL_ANSWERS", answers),
        ],
        None,
    );
    let told: u16 = place.told().parse().unwrap();
    let old_server = place.read("data/pid");
    app.ends_long();
    wait_until("the new app did not open", LONG, || !pids_matching(&pattern).is_empty());
    wait_until("the new version did not clean up the update files", LONG, || {
        !place.0.join("data/updates").exists()
    });
    wait_until("the new server did not begin", LONG, || {
        place.read("data/pid") != old_server && !place.read("data/pid").is_empty()
    });
    wait_until("the new server does not listen", LONG, || listens(told));
    let notes = place.read("notes");
    assert!(notes.contains("asked: reporter is at work"), "{notes}");
    assert_eq!(bundle_version(&prepared.bundle), prepared.new_version);
    assert_eq!(tree(&place.folder().join("workspaces")), workspaces);
    clean_up(&place, &pattern, told);
}

/// A stand-in for the bundled `factkeep` of the one click: it writes down its words and whether the login came in the
/// environment, asks for a login once (so the app must get one with its window session), and then says it is ready.
fn standin_runner(place: &Place) -> (PathBuf, PathBuf) {
    let folder = place.0.join("standin");
    fs::create_dir_all(&folder).unwrap();
    let (log, mark, script) = (folder.join("log"), folder.join("minted"), folder.join("factkeep"));
    let text = format!(
        "#!/bin/sh\necho \"args: $*\" >> '{log}'\nif [ -n \"$FACTKEEP_KEY\" ]; then echo 'key: in env' >> '{log}'; else echo 'key: none' >> '{log}'; fi\ncase \" $* \" in *\"fk_\"*) echo 'key: in args' >> '{log}' ;; *) echo 'key: not in args' >> '{log}' ;; esac\nif [ ! -f '{mark}' ]; then touch '{mark}'; echo '{{\"code\":\"needs_login\",\"message\":\"no login of this computer yet\"}}' >&2; exit 2; fi\necho '{{\"agent\":\"agents/admin\",\"ready\":true,\"tokens_per_day\":5000000}}'\nexit 0\n",
        log = log.display(),
        mark = mark.display(),
    );
    fs::write(&script, text).unwrap();
    let mut perms = fs::metadata(&script).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o755);
    fs::set_permissions(&script, perms).unwrap();
    (script, log)
}

/// Scenario: desktop-app: Start on the desktop
#[test]
#[ignore = "needs the packed app"]
fn a_packed_app_starts_a_runner_with_one_click() {
    let place = Place::empty("one-click-start");
    let (runner, log) = standin_runner(&place);
    let script = r#"
const me = await (await fetch('/v1/me')).json();
const base = '/s/' + me.workspace;
const post = async (path, body) => {
  const r = await fetch(base + path, {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify(body)});
  return [r.status, await r.json().catch(() => null)];
};
const setup = async (agent) => (await fetch(base + '/v1/agent/setup?agent=' + agent)).json();
let how = await setup('agents/admin');
for (let i = 0; i < 100 && !how.desktop; i++) { await new Promise((r) => setTimeout(r, 50)); how = await setup('agents/admin'); }
if (!how.desktop) return JSON.stringify({desktop: false});
const begun = await post('/v1/do/agent.begin', {agent: 'agents/admin', saw: how.version});
const started = await post('/v1/do/agent.start', {agent: 'agents/admin'});
let state = 'not read';
for (let i = 0; i < 600; i++) { await new Promise((r) => setTimeout(r, 50)); state = (await setup('agents/admin')).start; if (state === null || (state && state.state === 'failed')) break; }
return JSON.stringify({desktop: true, begun: begun[0], started: started[0], state});
"#;
    let said = place.run(script, &[("FACTKEEP_TRIAL_RUNNER", runner.to_str().unwrap())]);
    let told: Value =
        serde_json::from_str(&said).unwrap_or_else(|why| panic!("the script said {said}: {why}"));
    assert_eq!(
        (&told["desktop"], &told["begun"], &told["started"], &told["state"]),
        (&json!(true), &json!(200), &json!(200), &json!(null)),
        "{told}"
    );
    let log = fs::read_to_string(&log).unwrap_or_default();
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(lines.len(), 6, "{log}");
    for at in [0, 3] {
        assert!(lines[at].starts_with("args: runner setup agents/admin http://127.0.0.1:"), "{log}");
        assert!(lines[at].ends_with("/s/") || lines[at].contains("/s/"), "{log}");
        assert!(lines[at].ends_with("--click --json"), "{log}");
    }
    assert_eq!(
        (lines[1], lines[2], lines[4], lines[5]),
        ("key: none", "key: not in args", "key: in env", "key: not in args"),
        "{log}"
    );
}

/// Scenario: desktop-app: Open Claude Code from the agent page
/// Scenario: desktop-app: Cowork takes the prompt on the clipboard
#[test]
#[ignore = "needs the packed app"]
fn a_packed_app_opens_claude_code_and_cowork_with_the_prompt() {
    let place = Place::empty("one-click-open");
    let opened = place.0.join("opened");
    let script = r#"
const me = await (await fetch('/v1/me')).json();
const base = '/s/' + me.workspace;
const post = async (path, body) => {
  const r = await fetch(base + path, {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify(body)});
  return [r.status, await r.json().catch(() => null)];
};
const setup = async (agent) => (await fetch(base + '/v1/agent/setup?agent=' + agent)).json();
const hex = (buf) => [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, '0')).join('');
const keep = async (text) => {
  const bytes = new TextEncoder().encode(text);
  const sha = hex(await crypto.subtle.digest('SHA-256', bytes));
  const r = await fetch(base + '/v1/files/' + sha, {method: 'PUT', headers: {'Content-Type': 'text/plain'}, body: bytes});
  if (r.status !== 200 && r.status !== 201) throw new Error('file ' + r.status);
  return {sha256: sha, size: bytes.length};
};
const add = async (name, program) => {
  const md = await keep('# ' + name + '\n\n## Role\n\nWrites short notes.\n');
  const toml = await keep('place = "writes"\nwindow = true\n');
  const push = await post('/v1/team/push', {artifacts: [{key: 'agents/' + name, artifact: {_artifact: {title: name, body: {folder: {'AGENTS.md': md, 'agent.toml': toml}}}}}]});
  if (push[0] !== 200) return 'push ' + push[0];
  await post('/v1/do/collection.change', {in: 'agents/' + name, what: {page: {program}}});
  const how = await setup('agents/' + name);
  const yes = await post('/v1/do/agent.window', {agent: 'agents/' + name, saw: how.version});
  if (yes[0] !== 200) return 'window ' + yes[0];
  const asked = await post('/v1/do/agent.prompt', {agent: 'agents/' + name});
  if (asked[0] !== 200) return 'prompt ' + asked[0] + ' ' + JSON.stringify(asked[1]);
  for (let i = 0; i < 600; i++) {
    await new Promise((r) => setTimeout(r, 50));
    const state = (await setup('agents/' + name)).start;
    if (state === null) return {opened: asked[1].opened, prompt: asked[1].prompt, program: asked[1].program};
    if (state && state.state === 'failed') return {failed: state.says};
  }
  return 'timeout';
};
let how = await setup('agents/admin');
for (let i = 0; i < 100 && !how.desktop; i++) { await new Promise((r) => setTimeout(r, 50)); how = await setup('agents/admin'); }
if (!how.desktop) return JSON.stringify({desktop: false});
return JSON.stringify({desktop: true, one: await add('scribe', 'claude-code'), two: await add('coworker', 'cowork')});
"#;
    let said = place.run(script, &[("FACTKEEP_TRIAL_OPEN", opened.to_str().unwrap())]);
    let told: Value =
        serde_json::from_str(&said).unwrap_or_else(|why| panic!("the script said {said}: {why}"));
    assert_eq!(told["desktop"], json!(true), "{told}");
    assert_eq!(
        (&told["one"]["opened"], &told["one"]["program"]),
        (&json!(true), &json!("claude-code")),
        "{told}"
    );
    assert_eq!((&told["two"]["opened"], &told["two"]["program"]), (&json!(true), &json!("cowork")), "{told}");
    let one = told["one"]["prompt"].as_str().unwrap();
    let two = told["two"]["prompt"].as_str().unwrap();
    assert!(one.contains("agents/scribe") && two.contains("agents/coworker"), "{told}");
    assert!(
        !one.contains("fk_") && !two.contains("fk_") && !one.contains("fka_") && !two.contains("fka_"),
        "{told}"
    );
    let opened = place.read("opened");
    let url = opened
        .lines()
        .find(|line| line.starts_with("url: "))
        .unwrap_or_else(|| panic!("no URL was opened: {opened}"));
    assert!(url.starts_with("url: claude-cli://open?q="), "{url}");
    assert!(url.contains("agents%2Fscribe") && !url.contains(' ') && !url.contains("fk_"), "{url}");
    assert!(
        opened.contains(&format!("copy: {two}")),
        "Cowork did not get the prompt on the clipboard: {opened}"
    );
    assert!(opened.contains("app: -b com.anthropic.claudefordesktop"), "{opened}");
    assert!(!opened.contains("app: -a Codex"), "{opened}");
}
