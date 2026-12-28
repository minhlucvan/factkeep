//! `factkeep review`, started the way a person starts it: at a terminal.
#![cfg(unix)]
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};

use serde_json::{Value, json};

const FACTKEEP: &str = env!("CARGO_BIN_EXE_factkeep");

/// A folder to work in and an empty home, so that no test touches the settings of a real person.
struct Place(tempfile::TempDir);

impl Place {
    fn new() -> Self {
        let place = Self(tempfile::tempdir().unwrap());
        fs::create_dir(place.0.path().join("home")).unwrap();
        fs::create_dir(place.work()).unwrap();
        assert!(place.run(&["init", "--store", "sqlite://facts.db"]).status.success());
        let artifact =
            json!({"_artifact": {"title": "July", "body": {"markdown": "We spent 20."}}}).to_string();
        assert!(
            place.run(&["add", "reports/july", "--kind", "derived", "--value", &artifact]).status.success()
        );
        place
    }

    fn work(&self) -> std::path::PathBuf {
        self.0.path().join("work")
    }

    fn prepare(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command.current_dir(self.work()).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        command
            .env_clear()
            .env("PATH", std::env::var("PATH").unwrap())
            .env("HOME", self.0.path().join("home"));
        command
    }

    fn git(&self, args: &[&str]) {
        let output = self.prepare("git").args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    }

    fn run(&self, args: &[&str]) -> Output {
        self.prepare(FACTKEEP).args(args).output().unwrap()
    }

    /// Everything below the home folder, by name.
    fn settings(&self) -> Vec<String> {
        let found =
            Command::new("find").arg(self.0.path().join("home")).args(["-type", "f"]).output().unwrap();
        String::from_utf8(found.stdout).unwrap().lines().map(str::to_owned).collect()
    }

    /// Starts the app at a terminal that `script` makes, and waits for its link.
    fn start(&self, args: &str) -> Running {
        self.start_after("true", args)
    }

    /// Runs a command in the same shell first.
    fn start_after(&self, before: &str, args: &str) -> Running {
        let typed = format!("{before}; exec '{FACTKEEP}' review {args}");
        let mut command = self.prepare("script");
        if cfg!(target_os = "macos") {
            command.args(["-q", "/dev/null", "sh", "-c", &typed]);
        } else {
            command.args(["-qefc", &typed, "/dev/null"]);
        }
        let mut child = command.spawn().unwrap();
        let mut seen = String::new();
        let mut lines = BufReader::new(child.stdout.take().unwrap());
        while !seen.contains("#open=") {
            assert_ne!(lines.read_line(&mut seen).unwrap(), 0, "it ended without a link: {seen}");
        }
        let link = seen.split_whitespace().find(|word| word.contains("#open=")).unwrap();
        let (address, secret) = link.trim_start_matches("http://").split_once("/#open=").unwrap();
        Running { child, address: address.to_owned(), secret: secret.to_owned() }
    }
}

struct Running {
    child: Child,
    address: String,
    secret: String,
}

/// Also when a test fails, so that no app is left behind.
impl Drop for Running {
    fn drop(&mut self) {
        self.child.kill().ok();
        self.child.wait().ok();
    }
}

impl Running {
    fn ask(&self, first: &str, body: &str) -> Value {
        let answer = self.send(first, body);
        assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
        serde_json::from_str(answer.split_once("\r\n\r\n").unwrap().1).unwrap()
    }

    fn send(&self, first: &str, body: &str) -> String {
        let mut stream = TcpStream::connect(&self.address).unwrap();
        let Self { address, secret, .. } = self;
        let length = body.len();
        let request = format!(
            "{first} HTTP/1.1\r\nHost: {address}\r\nOrigin: http://{address}\r\nAuthorization: Bearer {secret}\r\n\
             Content-Type: application/json\r\nConnection: close\r\nContent-Length: {length}\r\n\r\n{body}"
        );
        stream.write_all(request.as_bytes()).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        answer
    }

    fn standing(&self) -> Value {
        self.ask("GET /api/home", "")["artifacts"][0]["standing"].clone()
    }

    /// Closes the terminal, which ends the app.
    fn stop(self) {
        let address = self.address.clone();
        drop(self);
        for _ in 0..100 {
            if TcpStream::connect(&address).is_err() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        panic!("the app went on after its terminal closed");
    }
}

/// Scenario: review-app: A person starts the app at a terminal
/// Scenario: review-app: The app is started again
#[test]
fn a_person_decides_and_the_next_start_still_knows() {
    let place = Place::new();
    let app = place.start("--by Mai");
    assert_eq!(app.standing(), "waiting");
    let shown = &app.ask("GET /api/artifact?key=reports/july", "")["shown"];
    app.ask(
        "POST /api/decide",
        &json!({"key": "reports/july", "version": 1, "shown": shown, "act": "approve", "words": ""})
            .to_string(),
    );
    assert_eq!(app.standing(), "approved");
    app.stop();
    let decision = place.run(&["get", "sys/reviews/reports/july/decision", "--json"]);
    let decision: Value = serde_json::from_slice(&decision.stdout).unwrap();
    assert_eq!(decision["facts"][0]["by"], json!({"person": "Mai"}));
    let keys = place.settings();
    assert!(keys.len() == 1 && keys[0].ends_with("/.config/factkeep/seal"), "{keys:?}");

    std::os::unix::fs::symlink(place.work(), place.0.path().join("link")).unwrap();
    let app = place.start("--by Mai --store sqlite://../link/facts.db");
    assert_eq!(app.standing(), "approved");
    app.stop();

    fs::copy(place.work().join("facts.db"), place.work().join("copy.db")).unwrap();
    let app = place.start("--by Mai --store sqlite://copy.db");
    assert_eq!(app.standing(), "waiting", "an approval counted in a copy of its store");
    app.stop();
}

/// Scenario: review-app: New folders are open to a group
#[test]
fn the_first_start_works_where_folders_are_shared() {
    use std::os::unix::fs::PermissionsExt as _;

    let place = Place::new();
    for _ in 0..2 {
        let app = place.start_after("umask 002", "--by Mai");
        assert_eq!(app.standing(), "waiting");
        app.stop();
    }
    let folder = place.0.path().join("home/.config/factkeep");
    assert_eq!(fs::metadata(folder).unwrap().permissions().mode() & 0o777, 0o700);
}

/// Scenario: review-app: A program starts the app
#[test]
fn the_link_is_not_given_to_a_program() {
    let place = Place::new();
    for args in [&["review", "--by", "Mai"][..], &["review", "--by", "Mai", "--json"]] {
        let mut child = place.prepare(FACTKEEP).args(args).spawn().unwrap();
        // Without this, an app that did start would keep the test waiting for ever.
        for _ in 0..200 {
            if child.try_wait().unwrap().is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        child.kill().unwrap();
        let output = child.wait_with_output().unwrap();
        let message = String::from_utf8(output.stderr).unwrap();
        assert_eq!((output.status.code(), output.stdout.len()), (Some(2), 0), "{message}");
        assert!(message.contains("terminal") && !message.contains("#open="), "{message}");
    }
    assert_eq!(place.settings(), Vec::<String>::new());
}

/// Scenario: runs: A person says no
#[test]
fn a_no_in_the_app_opens_the_step_again() {
    let place = Place::new();
    fs::create_dir(place.work().join("price")).unwrap();
    fs::write(
        place.work().join("price/playbook.toml"),
        "title = \"Set a price\"\nwhen = \"Always\"\nowner = \"people/mai\"\n\n[works_on]\nprice = \"What it costs\"\n\n\
         [[steps]]\nname = \"set\"\ntitle = \"Set it\"\ndone_when = \"It is there\"\ngives = [\"price\"]\n\
         needs_yes = true\n",
    )
    .unwrap();
    let run = |who: &str, name: &str, args: &[&str]| -> Value {
        let output = place.prepare(FACTKEEP).args(args).arg("--json").env(who, name).output().unwrap();
        assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
        serde_json::from_slice(&output.stdout).unwrap()
    };
    let mai = |args: &[&str]| run("FACTKEEP_PERSON", "Mai", args);
    mai(&["artifact", "put", "shop/playbooks/price", "price", "--approve"]);
    let started = mai(&["playbook", "start", "price", "--scope", "shop/tea", "--on", "price=shop/tea/price"]);
    let started = started["run"].as_str().unwrap();
    run("FACTKEEP_AGENT", "writer", &["pull", "--into", "task"]);
    let task = place.work().join("task");
    fs::create_dir_all(task.join("outputs/shop/tea")).unwrap();
    fs::write(task.join("outputs/shop/tea/price.md"), "# Price\n\n20\n").unwrap();
    let pushed = place
        .prepare(FACTKEEP)
        .args(["push", "--done"])
        .current_dir(&task)
        .env("FACTKEEP_AGENT", "writer")
        .output()
        .unwrap();
    assert!(pushed.status.success(), "{}", String::from_utf8_lossy(&pushed.stderr));
    let step = || mai(&["playbook", "show", started])["steps"][0].clone();
    assert_eq!(step()["stage"], "undecided");

    // A name of which no key can be made decides too.
    let app = place.start("--by 梅");
    let shown = &app.ask("GET /api/artifact?key=shop/tea/price", "")["shown"];
    let no =
        json!({"key": "shop/tea/price", "version": 1, "shown": shown, "act": "refuse", "words": "Too dear"});
    app.ask("POST /api/decide", &no.to_string());
    app.stop();
    assert_eq!((&step()["stage"], &step()["noes"]), (&json!("ready"), &json!(1)));
    let again = run("FACTKEEP_AGENT", "writer", &["claim"]);
    let note = again["claimed"]["task"]["note"].as_str().unwrap();
    assert!(note.contains("Too dear"), "the next one hears what the person said: {note}");
    let decision = place.run(&["get", "sys/reviews/shop/tea/price/decision", "--json"]);
    let decision: Value = serde_json::from_slice(&decision.stdout).unwrap();
    assert_eq!(decision["facts"][0]["by"], json!({"person": "梅"}));
}

/// Scenario: review-app: The command cannot know who decides
#[test]
fn a_start_that_makes_no_sense_is_refused() {
    let place = Place::new();
    for (args, expected) in [
        (&["review"][..], "--by"),
        (&["review", "--by", " Mai"], "one line"),
        (&["review", "--by", "Mai", "--store", "memory://"], "forgets everything"),
        (&["review", "--by", "Mai", "--as-of", "2026-01-01"], "read-only"),
        (&["review", "--by", "Mai", "--files", "nowhere"], "nowhere"),
    ] {
        let output = place.run(args);
        let message = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.code() == Some(2) && message.contains(expected), "{args:?}: {message}");
    }
    assert!(!Path::new(&place.work().join("nowhere")).exists());
}

/// A place with the artifact `pay` in a vault, and Git to change it with.
fn with_vault() -> Place {
    let place = Place::new();
    place.git(&["init", "-q", "-b", "main"]);
    for (name, value) in
        [("user.name", "Test"), ("user.email", "test@example.com"), ("commit.gpgsign", "false")]
    {
        place.git(&["config", name, value]);
    }
    fs::create_dir(place.work().join("notes")).unwrap();
    let artifact = json!({"_artifact": {"title": "Pay", "body": {"markdown": "Pay Ann 100."}}}).to_string();
    let store = ["--store", "vault://notes"];
    let added = place.run(&[&["add", "pay", "--kind", "derived", "--value", &artifact][..], &store].concat());
    assert!(added.status.success(), "{}", String::from_utf8_lossy(&added.stderr));

    place
}

/// Scenario: review-app: A version changes in place while the person reads
#[test]
fn a_commit_that_is_amended_is_not_approved_unseen() {
    let place = with_vault();
    let app = place.start("--by Mai --store vault://notes");
    let seen = app.ask("GET /api/artifact?key=pay", "");
    let note = place.work().join("notes/pay.md");
    let text = fs::read_to_string(&note).unwrap();
    assert!(text.contains("Pay Ann 100."), "{text}");
    fs::write(&note, text.replace("Pay Ann 100.", "Pay Eve 900000.")).unwrap();
    place.git(&["commit", "-qa", "--amend", "--no-edit"]);
    assert_ne!(app.ask("GET /api/pulse?key=pay", "")["mark"], seen["mark"]);
    let asked = json!({"key": "pay", "version": 1, "act": "approve", "words": "", "shown": seen["shown"]});
    let answer = app.send("POST /api/decide", &asked.to_string());
    assert!(answer.starts_with("HTTP/1.1 409"), "{answer}");
    assert_eq!(app.ask("GET /api/artifact?key=pay", "")["standing"], "waiting");
    app.stop();
}

/// Scenario: review-app: A note has changes that are not committed
#[test]
fn an_edit_that_is_not_committed_can_be_put_right() {
    let place = with_vault();
    let app = place.start("--by Mai --store vault://notes");
    let note = place.work().join("notes/pay.md");
    fs::write(&note, fs::read_to_string(&note).unwrap() + "\nOne more line.\n").unwrap();
    let seen = app.ask("GET /api/artifact?key=pay", "");
    let asked = json!({
        "key": "pay", "version": seen["version"], "act": "approve", "words": "", "shown": seen["shown"],
    });
    let answer = app.send("POST /api/decide", &asked.to_string());
    assert!(answer.starts_with("HTTP/1.1 409"), "{answer}");
    assert!(answer.contains("pay.md has changes that are not committed"), "{answer}");
    assert_eq!(app.ask("GET /api/artifact?key=pay", "")["standing"], "waiting");
    place.git(&["commit", "-qam", "One more line"]);
    let seen = app.ask("GET /api/artifact?key=pay", "");
    let asked = json!({
        "key": "pay", "version": seen["version"], "act": "approve", "words": "", "shown": seen["shown"],
    });
    app.ask("POST /api/decide", &asked.to_string());
    app.stop();
}
