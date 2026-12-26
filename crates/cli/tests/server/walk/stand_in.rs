//! Stands in for an agent program in one window, without a model. It can only run a command that stands, word for word,
//! in what it was told. So an order that is not enough to go on stops the walk.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::client::WAIT;
use crate::commands::Someone;

pub struct Window {
    /// The folder where the window was opened.
    project: PathBuf,
    /// Where its next command runs. An order says when to go somewhere else.
    here: PathBuf,
    session: String,
    /// Names the agent for each command, if the order says so.
    name: Option<String>,
    /// All that it was told so far.
    told: String,
}

/// A command that goes on by itself.
pub struct Background {
    child: Child,
    said: Arc<Mutex<String>>,
}

impl Drop for Background {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Window {
    pub fn new(project: &Path, session: &str, told: &str) -> Self {
        let (project, session) = (project.to_owned(), session.to_owned());
        Self { here: project.clone(), project, session, name: None, told: told.to_owned() }
    }

    /// The one command in what it was told that begins like this, as it stands there.
    pub fn command(&self, begins: &str) -> String {
        let mut found: Vec<&str> = self.commands().filter(|command| command.starts_with(begins)).collect();
        found.sort_unstable();
        found.dedup();
        let [one] = found[..] else {
            panic!("the order names {} commands like `{begins}`: {found:?}\n\n{}", found.len(), self.told)
        };
        one.to_owned()
    }

    /// A line that it was told, such as words to give to the person.
    pub fn line(&self, begins: &str) -> &str {
        let found = self.told.lines().map(str::trim).find(|line| line.starts_with(begins));
        found.unwrap_or_else(|| panic!("nobody told it `{begins}`:\n\n{}", self.told))
    }

    /// Everything between two backticks on one line, and each line of a block of code.
    fn commands(&self) -> impl Iterator<Item = &str> {
        self.told.lines().flat_map(|line| {
            let spans = line.split('`').skip(1).step_by(2);
            spans.chain(Some(line.trim()).filter(|line| line.starts_with("factkeep ")))
        })
    }

    /// Makes the command of a line that it was told, with its own words in the places that the line names.
    fn typed(&mut self, line: &str, own: &[(&str, &str)], someone: &Someone) -> Command {
        assert!(self.commands().any(|told| told == line), "nobody told it to run `{line}`:\n\n{}", self.told);
        let mut whole = line.to_owned();
        for (place, words) in own {
            assert!(whole.contains(place), "`{line}` has no place for {place}");
            whole = whole.replace(place, words);
        }
        let clean = someone.command(&self.here, &[]);
        let bin = Path::new(clean.get_program()).parent().unwrap().to_owned();
        let mut command = Command::new("sh");
        command.args(["-c", &whole]).current_dir(&self.here).stdin(Stdio::null());
        for (name, value) in clean.get_envs() {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        let paths = std::env::var_os("PATH").unwrap_or_default();
        let paths = [bin].into_iter().chain(std::env::split_paths(&paths));
        command.env("PATH", std::env::join_paths(paths).unwrap());
        command.env("CLAUDE_CODE_SESSION_ID", &self.session);
        if let Some(name) = &self.name {
            command.env("FACTKEEP_AGENT", name);
        }
        command
    }

    /// Runs a command, which must work, and reads what it prints.
    pub fn run(&mut self, line: &str, own: &[(&str, &str)], someone: &Someone) -> String {
        let output = self.typed(line, own, someone).output().unwrap();
        let said = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        assert!(output.status.success(), "`{line}` with {own:?}: {}", said(&output.stderr));
        let said = said(&output.stdout);
        self.hear(&said);
        said
    }

    pub fn background(&mut self, line: &str, own: &[(&str, &str)], someone: &Someone) -> Background {
        let mut command = self.typed(line, own, someone);
        // One pipe for both, as a window shows them.
        let (mut reads, writes) = std::io::pipe().unwrap();
        command.stdout(writes.try_clone().unwrap()).stderr(writes);
        let child = command.spawn().unwrap();
        drop(command);
        let said = Arc::new(Mutex::new(String::new()));
        let kept = Arc::clone(&said);
        thread::spawn(move || {
            let mut part = [0; 4096];
            while let Ok(size @ 1..) = reads.read(&mut part) {
                kept.lock().unwrap().push_str(&String::from_utf8_lossy(&part[..size]));
            }
        });
        Background { child, said }
    }

    pub fn hear(&mut self, words: &str) {
        self.told += "\n";
        self.told += words;
    }

    /// Goes on with a new order. What stood in the last one is done.
    pub fn turn_to(&mut self, words: &str) {
        words.clone_into(&mut self.told);
    }

    pub fn is_told(&self, words: &str) -> bool {
        self.told.contains(words)
    }

    /// Names itself for each command, as an order for a helper says.
    pub fn is_named(&mut self) {
        let line = self.command("FACTKEEP_AGENT=");
        self.name = line.strip_prefix("FACTKEEP_AGENT=").map(str::to_owned);
    }

    /// Writes a file below the folder that the orders name for that.
    pub fn write(&self, path: &str, text: &str) {
        assert!(self.is_told("`factkeep-work`"), "nobody told it where to write:\n\n{}", self.told);
        let path = self.project.join("factkeep-work").join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Goes into a folder below `factkeep-work` and reads the task there.
    pub fn enter(&mut self, name: &str) -> String {
        assert!(self.is_told("Go into the folder") && self.is_told("`TASK.md`"), "{}", self.told);
        self.here = self.project.join("factkeep-work").join(name);
        let task = fs::read_to_string(self.here.join("TASK.md")).unwrap();
        self.hear(&task);
        task
    }

    pub fn leave(&mut self) {
        self.here.clone_from(&self.project);
    }
}

impl Background {
    pub fn said(&self) -> String {
        self.said.lock().unwrap().clone()
    }

    /// Waits until it said something that this finds.
    pub fn until<T>(&mut self, what: &str, find: impl Fn(&str) -> Option<T>) -> T {
        let end = Instant::now() + WAIT;
        loop {
            if let Some(found) = find(&self.said()) {
                return found;
            }
            assert!(Instant::now() < end, "never: {what}. It said: {}", self.said());
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// Waits until it ends by itself, and gives all that it said. A window is woken in this way.
    pub fn ended(mut self) -> String {
        let end = Instant::now() + WAIT;
        while self.child.try_wait().unwrap().is_none() {
            assert!(Instant::now() < end, "it still waits. It said: {}", self.said());
            thread::sleep(Duration::from_millis(20));
        }
        // The last words can still be on their way.
        thread::sleep(Duration::from_millis(100));
        self.said()
    }

    pub fn goes_on(&mut self) -> bool {
        self.child.try_wait().unwrap().is_none()
    }
}
