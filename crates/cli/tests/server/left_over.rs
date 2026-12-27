//! A program that waits for a window of an agent, and what is left when the window is gone. The window is a shell that
//! names itself as Claude Code does, and what it starts has a group of its own, so no signal of the window reaches it.

use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::CommandExt;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread;
use std::time::Duration;

use serde_json::json;

use crate::client::{Server, WAIT, factkeep};
use crate::commands::{Someone, text};
use crate::folders::World;
use crate::spaces::Space;
use crate::starting::{approve, begun, give, prepare, window};

/// Longer than a program needs to notice that its window is gone.
const A_WHILE: Duration = Duration::from_secs(4);
const WAITS: &str = "start next --wait";

struct Opened {
    shell: Child,
    /// The window reads from this until it is closed.
    _keys: ChildStdin,
    /// The number of the program that waits.
    waits: String,
    /// All that it said, as soon as it ended.
    said: Receiver<String>,
}

impl Drop for Opened {
    fn drop(&mut self) {
        self.close();
        Command::new("kill").args(["-9", &self.waits]).stderr(Stdio::null()).status().ok();
    }
}

impl Opened {
    /// Opens a window that runs `script`, in which `WAITS` starts the program. Its first line is the number of that.
    fn new(someone: &Someone, args: &str, script: &str) -> Self {
        let clean = someone.command(&someone.work, &[]);
        let program = clean.get_program().to_str().unwrap();
        let script = script.replace("WAITS", &format!("'{program}' {args}"));
        let mut shell = Command::new("/bin/sh");
        shell.args(["-c", &script]).current_dir(&someone.work).process_group(0);
        for (name, value) in clean.get_envs() {
            match value {
                Some(value) => shell.env(name, value),
                None => shell.env_remove(name),
            };
        }
        shell.env("CLAUDE_CODE_SESSION_ID", "two").env_remove("CLAUDE_PID");
        let mut shell = shell.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let mut reads: BufReader<ChildStdout> = BufReader::new(shell.stdout.take().unwrap());
        let mut waits = String::new();
        reads.read_line(&mut waits).unwrap();
        let (tell, said) = channel();
        thread::spawn(move || {
            let mut all = String::new();
            reads.read_to_string(&mut all).ok();
            tell.send(all).ok();
        });
        let keys = shell.stdin.take().unwrap();
        Self { shell, _keys: keys, waits: waits.trim().to_owned(), said }
    }

    /// Kills the window alone, as `kill -9` does.
    fn close(&mut self) {
        self.shell.kill().ok();
        self.shell.wait().ok();
    }

    /// The program ends by itself, and this is what it said.
    fn ends(&self) -> String {
        self.said.recv_timeout(A_WHILE).expect("it still waits, and nobody listens")
    }

    fn goes_on(&self) {
        let said = self.said.recv_timeout(A_WHILE);
        assert_eq!(said, Err(RecvTimeoutError::Timeout), "it waits no more");
    }
}

/// As a command in the background: the shell of the command stands between the window and the program.
const COMMAND: &str = r#"export CLAUDE_PID=$$; sh -c 'WAITS 2>&1 & echo $!; wait' & exec >&-; read end"#;
/// The same, and the shell between them ends early.
const SHORT: &str = r#"export CLAUDE_PID=$$; sh -c 'WAITS 2>&1 & echo $!; sleep 2' & exec >&-; read end"#;
/// As a hook: the program itself is a child of the window.
const HOOK: &str =
    r#"export CLAUDE_PID=$$; echo '{"session_id": "two"}' | WAITS 2>&1 & echo $!; exec >&-; read end"#;
/// Another program than Claude Code, which does not say who it is.
const UNKNOWN: &str = r"WAITS 2>&1 & echo $!; exec >&-; read end";
/// A terminal that a window once opened. The window that it names is not around it.
const ELSEWHERE: &str = r"sleep 1 & export CLAUDE_PID=$!; WAITS 2>&1 & echo $!; exec >&-; read end";

/// A space in which the window `two` is the agent writer, and nothing waits for it.
fn at_work() -> (Space, Someone) {
    let (space, someone) = begun();
    text(&window(&someone, "one", &["start", "admin"]));
    prepare(&someone, "writer", 0, "Write.");
    approve(&space, "agents/writer", 1).is(200);
    text(&window(&someone, "two", &["start", "agent", "writer"]));
    (space, someone)
}

/// Scenario: agent-onboarding: The window is closed
#[test]
fn what_waits_for_a_window_ends_with_it() {
    let (space, someone) = at_work();
    for (args, script) in [(WAITS, COMMAND), (WAITS, SHORT), ("hook stop", HOOK)] {
        let mut two = Opened::new(&someone, args, script);
        two.goes_on();
        two.close();
        assert_eq!(two.ends(), "", "{args}: nobody is there to be told");
        // Another program still waits already, if the old one kept the place of this window.
        let again = Opened::new(&someone, args, script);
        again.goes_on();
        drop(again);
    }
    // Work that comes when the window is closed is still there when it is opened again.
    give(&space.server, &space.key, "may", "agents/writer");
    let said = Opened::new(&someone, WAITS, COMMAND).ends();
    assert!(said.contains("factkeep pull"), "{said}");
    let inbox = text(&window(&someone, "two", &["inbox"]));
    assert!(inbox.contains("1 task is ready"), "{inbox}");
}

/// Scenario: agent-onboarding: The window is still there
/// A program that ends too early is worse than one that is left: the agent would wait for ever.
#[test]
fn what_waits_goes_on_as_long_as_it_can_be_heard() {
    let (space, someone) = at_work();
    let Space { mut server, key, place, temp } = space;
    let folder = temp.path().join("team");
    // Neither of these says surely that its window is gone.
    for script in [UNKNOWN, ELSEWHERE] {
        let mut two = Opened::new(&someone, WAITS, script);
        two.goes_on();
        two.close();
        two.goes_on();
    }
    // The shell of the command is gone, and the server is started again.
    let two = Opened::new(&someone, WAITS, SHORT);
    two.goes_on();
    server.stop();
    server.ended();
    two.goes_on();
    let address = server.address.clone();
    server = Server::run(factkeep(&["server", "run", folder.to_str().unwrap(), "--listen", &address]));
    server
        .post(
            &key,
            &format!("{place}/v1/team/assign"),
            &json!({"tasks": [
                {"name": "may", "title": "May", "goal": "Sum up.", "for": "agents/writer"}
            ]}),
        )
        .is(200);
    let said = two.said.recv_timeout(WAIT).expect("the work never came");
    assert!(said.contains("factkeep pull"), "{said}");
}

/// Scenario: agent-onboarding: The folder of the window is gone
#[test]
fn what_waits_ends_with_its_folder() {
    let (_space, someone) = at_work();
    let two = Opened::new(&someone, WAITS, COMMAND);
    two.goes_on();
    // A folder that only has another name now is still there.
    let other = someone.work.with_file_name("other");
    std::fs::rename(&someone.work, &other).unwrap();
    two.goes_on();
    std::fs::remove_dir_all(&other).unwrap();
    let said = two.ends();
    assert!(said.contains("is gone") && said.contains("start next --wait"), "{said}");
}

/// Scenario: agent-onboarding: A window that keeps a folder in step is closed
#[test]
fn a_folder_is_watched_for_as_long_as_its_window() {
    let world = World::agreed(&[("notes/a.md", "one")]);
    let watch = "folder sync shop --watch";
    let seen = |two: &Opened, words: &str| {
        world.save("notes/a.md", words);
        two.goes_on();
        thread::sleep(A_WHILE);
        assert_eq!(world.text_of("notes/a"), words);
    };
    let mut two = Opened::new(&world.keeper, watch, COMMAND);
    seen(&two, "in a window");
    two.close();
    two.said.recv_timeout(A_WHILE * 3).expect("it still watches for a window that is gone");
    // A person who starts it may close the terminal.
    let mut two = Opened::new(&world.keeper, watch, UNKNOWN);
    seen(&two, "in a terminal");
    two.close();
    seen(&two, "after the terminal");
}
