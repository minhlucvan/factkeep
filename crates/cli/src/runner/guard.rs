//! A small program between a runner and a script. It ends the script with all that it started as soon as the runner says
//! so or is gone, however that ended: at the time limit, by Ctrl-C, or killed.
//!
//! It gets everything over its input, because anyone on the computer can read the words of a command.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// The code of a script that never started, as a shell gives it.
const NOT_STARTED: i32 = 127;
const LOOK: Duration = Duration::from_millis(20);

/// What to start. It is the first line of the input, which then stays open for as long as the runner wants the script.
#[derive(Serialize, Deserialize)]
pub struct Plan {
    pub program: String,
    pub words: Vec<String>,
    /// All that the script finds in its environment.
    pub env: BTreeMap<String, String>,
    pub folder: PathBuf,
    /// What the script reads.
    pub input: String,
}

/// Runs the script and gives the code that it ended with. Its output goes where that of this program goes.
pub fn guard() -> i32 {
    let mut runner = BufReader::new(std::io::stdin());
    let mut line = String::new();
    let plan = runner.read_line(&mut line).ok().and_then(|_| serde_json::from_str::<Plan>(&line).ok());
    let Some(plan) = plan else {
        eprintln!("only `factkeep runner` starts this");
        return NOT_STARTED;
    };
    let mut command = Command::new(&plan.program);
    command.args(&plan.words).env_clear().envs(&plan.env).current_dir(&plan.folder).stdin(Stdio::piped());
    tree::apart(&mut command);
    let mut script = match command.spawn() {
        Ok(script) => script,
        Err(error) => {
            eprintln!("`{}` cannot be started on this computer: {error}", plan.program);
            return NOT_STARTED;
        }
    };
    if let Some(mut into) = script.stdin.take() {
        // A script need not read its request.
        thread::spawn(move || into.write_all(plan.input.as_bytes()).ok());
    }
    let (gone, is_gone) = channel();
    thread::spawn(move || {
        std::io::copy(&mut runner.by_ref(), &mut std::io::sink()).ok();
        gone.send(()).ok();
    });
    loop {
        if let Ok(Some(status)) = script.try_wait() {
            tree::end_rest(script.id());
            return code(status);
        }
        if is_gone.recv_timeout(LOOK) != Err(RecvTimeoutError::Timeout) {
            end_started(&mut script);
            return 1;
        }
    }
}

/// Ends a program that this one started, with its group and all that they started.
pub fn end_started(script: &mut Child) {
    tree::end(script.id());
    script.kill().ok();
    script.wait().ok();
}

#[cfg(unix)]
fn code(status: ExitStatus) -> i32 {
    use std::os::unix::process::ExitStatusExt;
    status.code().unwrap_or_else(|| 128 + status.signal().unwrap_or_default())
}

#[cfg(not(unix))]
fn code(status: ExitStatus) -> i32 {
    status.code().unwrap_or(1)
}

/// Keeps a program out of the reach of the Ctrl-C that is meant for the runner.
pub fn apart(command: &mut Command) {
    tree::apart(command);
}

/// Whether this program is around ours: it started ours, or it started one that did.
pub fn is_around(other: u32) -> bool {
    tree::is_around(other)
}

#[cfg(unix)]
mod tree {
    use std::collections::{BTreeMap, BTreeSet};
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};

    /// So often is it looked for new ones. Each look stops all that it finds, so they cannot start others for ever.
    const LOOKS: usize = 10;

    /// Gives the program a group of its own, with its own number as the name.
    pub fn apart(command: &mut Command) {
        command.process_group(0);
    }

    /// Ends a program that still runs, all of its group, and all that they started, also in other groups.
    pub fn end(root: u32) {
        end_all(root, BTreeSet::from([root]));
    }

    /// Ends what is left in the group of a program that has ended. What left the group and lost its parent is not found.
    pub fn end_rest(root: u32) {
        end_all(root, BTreeSet::new());
    }

    fn end_all(root: u32, mut found: BTreeSet<u32>) {
        for _ in 0..LOOKS {
            signal("STOP", &found);
            let all = running();
            let before = found.len();
            loop {
                let known = found.len();
                let ours = all.iter().filter(|(_, parent, group)| *group == root || found.contains(parent));
                let ours: Vec<u32> = ours.map(|(id, ..)| *id).collect();
                found.extend(ours);
                if found.len() == known {
                    break;
                }
            }
            if found.len() == before {
                break;
            }
        }
        signal("KILL", &found);
    }

    fn signal(name: &str, to: &BTreeSet<u32>) {
        if to.is_empty() {
            return;
        }
        // Every system has a shell, and not each has a program `kill`.
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "kill -\"$0\" \"$@\"", name]).args(to.iter().map(u32::to_string));
        command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().ok();
    }

    pub fn is_around(other: u32) -> bool {
        let parents: BTreeMap<u32, u32> = running().into_iter().map(|(id, parent, _)| (id, parent)).collect();
        let mut id = std::process::id();
        // Numbers are given again, so what was seen one after the other can form a ring.
        for _ in 0..parents.len() {
            match parents.get(&id) {
                Some(parent) if *parent == other => return other > 1,
                Some(parent) => id = *parent,
                None => return false,
            }
        }
        false
    }

    /// Everything that runs: its number, that of its parent and that of its group.
    fn running() -> Vec<(u32, u32, u32)> {
        if let Some(found) = in_proc() {
            return found;
        }
        let asked =
            Command::new("/bin/ps").args(["-A", "-o", "pid=,ppid=,pgid="]).stdin(Stdio::null()).output();
        let Ok(told) = asked else { return Vec::new() };
        let line = |line: &str| {
            let mut numbers = line.split_whitespace().map(str::parse);
            Some((numbers.next()?.ok()?, numbers.next()?.ok()?, numbers.next()?.ok()?))
        };
        String::from_utf8_lossy(&told.stdout).lines().filter_map(line).collect()
    }

    /// The same from the files that Linux has for it. A small Linux has no `ps`.
    fn in_proc() -> Option<Vec<(u32, u32, u32)>> {
        std::fs::metadata("/proc/self/stat").ok()?;
        let one = |entry: std::fs::DirEntry| {
            let id = entry.file_name().to_str()?.parse().ok()?;
            let stat = std::fs::read_to_string(entry.path().join("stat")).ok()?;
            // The name stands in brackets and can hold anything, also a bracket. Then come the state and the numbers.
            let mut rest = stat.rsplit_once(')')?.1.split_whitespace().skip(1);
            Some((id, rest.next()?.parse().ok()?, rest.next()?.parse().ok()?))
        };
        Some(std::fs::read_dir("/proc").ok()?.flatten().filter_map(one).collect())
    }
}

#[cfg(windows)]
mod tree {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    /// `CREATE_NEW_PROCESS_GROUP`: a Ctrl-C for the runner does not reach it.
    const OWN_GROUP: u32 = 0x200;

    pub fn apart(command: &mut Command) {
        command.creation_flags(OWN_GROUP);
    }

    /// Ends a program that still runs and all that it started.
    pub fn end(root: u32) {
        let mut command = Command::new("taskkill");
        command.args(["/T", "/F", "/PID", &root.to_string()]);
        command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().ok();
    }

    /// Windows does not tell what a program that has ended had started.
    pub fn end_rest(_root: u32) {}

    /// Windows does not tell it without more tools.
    pub fn is_around(_other: u32) -> bool {
        false
    }
}
