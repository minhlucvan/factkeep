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
use std::time::{Duration, Instant};
use std::{env, fs, thread};

use serde_json::Value;

const WAIT: Duration = Duration::from_secs(25);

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
}

fn wait(says: &str, is_so: impl FnMut() -> bool) {
    let (end, mut is_so) = (Instant::now() + WAIT, is_so);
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
        let path = env::temp_dir().join(format!("factkeep-desktop-{name}-{}", std::process::id()));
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
        assert!(made.starts_with("HTTP/1.0 200"), "{made}");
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
        let (told, asked) = (self.0.join("told"), self.0.join("script.js"));
        let _ = fs::remove_file(&told);
        let _ = fs::remove_file(self.0.join("notes"));
        fs::write(&asked, script).unwrap();
        let mut app = Command::new(packed("factkeep-desktop"));
        app.env("FACTKEEP_DESKTOP_DATA", self.0.join("data"))
            .env("FACTKEEP_TRIAL_SCRIPT", &asked)
            .env("FACTKEEP_TRIAL_TOLD", &told)
            .envs(more.iter().copied())
            .stdout(Stdio::null());
        Running(app.spawn().unwrap())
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
