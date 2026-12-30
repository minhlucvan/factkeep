//! The packed app, started as a person starts it, with a script in its page. First pack it with `--trial`:
//!
//! ```bash
//! FACTKEEP_APP=$(desktop/pack.sh target/release/factkeep --trial) cargo test --manifest-path desktop/Cargo.toml
//! ```

use std::io::Read;
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use std::{env, fs, thread};

const WAIT: Duration = Duration::from_secs(25);

/// A folder of its own for one test, which goes with it.
struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Self {
        let path = env::temp_dir().join(format!("factkeep-desktop-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// Starts the app, runs a script in its page, and gives what the script gave. Then the app has quit.
    fn run(&self, script: &str, more: &[(&str, &str)]) -> String {
        let app = env::var("FACTKEEP_APP").expect("FACTKEEP_APP names the app that `pack.sh --trial` packed");
        let (told, asked) = (self.0.join("told"), self.0.join("script.js"));
        let _ = fs::remove_file(&told);
        fs::write(&asked, script).unwrap();
        let mut child = Command::new(Path::new(&app).join("Contents/MacOS/factkeep-desktop"))
            .env("FACTKEEP_DESKTOP_DATA", self.0.join("data"))
            .env("FACTKEEP_TRIAL_SCRIPT", &asked)
            .env("FACTKEEP_TRIAL_TOLD", &told)
            .envs(more.iter().copied())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let end = Instant::now() + WAIT;
        while child.try_wait().unwrap().is_none() {
            if Instant::now() > end {
                let _ = child.kill();
                let _ = child.wait();
                panic!("the app did not end, and told: {:?}", fs::read_to_string(&told));
            }
            thread::sleep(Duration::from_millis(20));
        }
        fs::read_to_string(&told).expect("the page told nothing")
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const SEEN: &str = "for (let i = 0; i < 200 && !document.body.innerText.includes('New page'); i++) await new Promise(r => setTimeout(r, 50));";

/// Scenario: desktop-app: A later start
#[test]
fn a_packed_app_shows_the_space_and_stays_signed_in() {
    let place = Place::new("shows");
    let script = format!(
        "{SEEN} const me = await fetch('/v1/me'); return [me.status, document.body.innerText.includes('New page'), document.cookie, location.origin].join(' ')"
    );
    let first = place.run(&script, &[]);
    assert!(first.starts_with("200 true  http://127.0.0.1:"), "{first}");
    assert_eq!(place.run(&script, &[]), first, "a later start has the same address, and asks for no key");
}

/// Scenario: desktop-app: A page calls the shell
#[test]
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
fn nothing_runs_after_quitting() {
    let place = Place::new("quits");
    let port = place.run(&format!("{SEEN} return location.port"), &[]);
    let port: u16 = port.parse().unwrap();
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err(), "the server still listens");
}
