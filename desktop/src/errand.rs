//! What the app does when the page asks its server for the one click: start a built-in agent's runner, or open a fixed
//! program with the prompt. A page never calls this: it records a fixed request at its server, and the app, signed in as
//! itself, takes it there. Only two kinds of request exist, and only a fixed set of programs is ever opened.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::{Done, Shell};

/// How often to ask the server whether a request waits. The server counts a desktop present for 10 seconds.
const LOOK: Duration = Duration::from_secs(1);
/// A server that is not there yet, or begins again.
const REST: Duration = Duration::from_millis(500);
/// How long the bundled `factkeep` may take to prepare a runner. The harness can come from the network slowly.
const MOST: Duration = Duration::from_secs(14 * 60);
/// The app of Claude Cowork, by its bundle, and of Codex, by its name. Nothing else is opened, and nothing is run by a
/// shell.
const CLAUDE_APP: App = App::Bundle("com.anthropic.claudefordesktop");
const CODEX_APP: App = App::Name("Codex");
/// How long a prompt that goes in the deep link of Claude Code may be. The link handler refuses more than 5000.
const LINK_MOST: usize = 4_000;

/// The fixed requests that a server can record for its desktop. Anything else is refused and does nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub id: String,
    /// `runner-start` or `open`.
    pub kind: String,
    /// Such as `agents/researcher`.
    pub agent: String,
    /// For `open`: `claude-code`, `cowork` or `codex`.
    pub program: Option<String>,
    /// For `open`: the prompt, which is not secret.
    pub prompt: Option<String>,
}

/// A fixed program that the app may bring forward. Only these two names are ever passed to the system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum App {
    /// By bundle identifier.
    Bundle(&'static str),
    /// By the name of the application.
    Name(&'static str),
}

/// What acts on this computer. The real one opens programs and copies text; a test gives its own, so no window opens.
pub trait Desk {
    /// Opens one address that a fixed program of this app understands, such as `claude-cli://open?q=...`.
    fn open_url(&self, url: &str) -> Result<(), String>;
    /// Brings a fixed application forward.
    fn open_app(&self, app: App) -> Result<(), String>;
    /// Puts text on the clipboard of this person.
    fn copy(&self, text: &str) -> Result<(), String>;
}

/// What opening a program does, worked out before anything on the computer changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opening {
    /// Claude Code takes the prompt in the deep link of a new window. A prompt too long for the link is copied instead,
    /// and the link opens the window without it.
    ClaudeCode { link: String, clipboard: Option<String> },
    /// Claude Cowork has no deep link: the prompt goes on the clipboard and the Claude app comes forward.
    Cowork { prompt: String },
    /// Codex, likewise: the prompt goes on the clipboard and the Codex app comes forward.
    Codex { prompt: String },
}

/// One run of the bundled `factkeep` to prepare a runner, on the app's own server only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    pub program: PathBuf,
    pub args: Vec<String>,
    /// The address of the space on this Mac, such as `http://127.0.0.1:4711/s/Tea`.
    pub address: String,
    pub agent: String,
}

/// Where a runner start finds the bundled program, the port of the app's server and a login for this computer.
pub trait Runner {
    fn program(&self) -> PathBuf;
    /// A folder for the run to stand in, so that nothing depends on where the app itself was opened.
    fn folder(&self) -> PathBuf;
    fn port(&self) -> Option<u16>;
    /// Gets a login of this computer from the server, with the window's own session. Never a person's key.
    fn mint(&self, space: &str) -> Result<String, String>;
}

/// The app's own bundled `factkeep` and window session.
pub struct ShellRunner<'a> {
    pub shell: &'a Shell,
}

impl Runner for ShellRunner<'_> {
    fn program(&self) -> PathBuf {
        runner_program(self.shell)
    }

    fn folder(&self) -> PathBuf {
        self.shell.data.clone()
    }

    fn port(&self) -> Option<u16> {
        self.shell.port()
    }

    fn mint(&self, space: &str) -> Result<String, String> {
        let port = self.shell.port().ok_or("the server of Factkeep is not running")?;
        mint_login(self.shell, port, space)
    }
}

/// The programs of this Mac.
pub struct Mac;

impl Desk for Mac {
    fn open_url(&self, url: &str) -> Result<(), String> {
        #[cfg(feature = "trial")]
        if crate::trial::opened("url", url) {
            return Ok(());
        }
        let done = Command::new("/usr/bin/open")
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|error| error.to_string())?;
        if done.success() { Ok(()) } else { Err(format!("open ended with {done}")) }
    }

    fn open_app(&self, app: App) -> Result<(), String> {
        let (how, what) = match app {
            App::Bundle(bundle) => ("-b", bundle),
            App::Name(name) => ("-a", name),
        };
        #[cfg(feature = "trial")]
        if crate::trial::opened("app", &format!("{how} {what}")) {
            return Ok(());
        }
        let done = Command::new("/usr/bin/open")
            .args([how, what])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|error| error.to_string())?;
        if done.success() { Ok(()) } else { Err(format!("open ended with {done}")) }
    }

    fn copy(&self, text: &str) -> Result<(), String> {
        #[cfg(feature = "trial")]
        if crate::trial::opened("copy", text) {
            return Ok(());
        }
        use std::io::Write;
        let mut child = Command::new("/usr/bin/pbcopy")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| error.to_string())?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(text.as_bytes()).map_err(|error| error.to_string())?;
        }
        let done = child.wait().map_err(|error| error.to_string())?;
        if done.success() { Ok(()) } else { Err(format!("pbcopy ended with {done}")) }
    }
}

/// Watches for the server's fixed requests and carries them out one by one, until the app ends.
pub fn watch(app: &AppHandle) {
    let (send, take) = channel::<Taken>();
    let worker = app.clone();
    thread::spawn(move || work(&worker, take));
    loop {
        let shell = app.state::<Shell>();
        if shell.is_ending.load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let Some(port) = shell.port() else {
            thread::sleep(REST);
            continue;
        };
        let spaces = match spaces(&shell, port) {
            Ok(spaces) => spaces,
            Err(_) => {
                thread::sleep(REST);
                continue;
            }
        };
        for space in spaces {
            let steps = match next(&shell, port, &space) {
                Ok(steps) => steps,
                Err(_) => continue,
            };
            for taken in steps {
                let _ = send.send(taken);
            }
        }
        thread::sleep(LOOK);
    }
}

/// A request that was taken from the server, with the space it belongs to.
enum Taken {
    Ask {
        space: String,
        ask: Ask,
    },
    /// A request whose shape or kind this app does not know: it is reported as not done and changes nothing.
    Bad {
        space: String,
        id: String,
        says: String,
    },
}

impl Taken {
    fn space(&self) -> &str {
        match self {
            Self::Ask { space, .. } | Self::Bad { space, .. } => space,
        }
    }
}

/// The spaces that the app's window is signed in to, on the app's own server.
fn spaces(shell: &Shell, port: u16) -> Done<Vec<String>> {
    let told = shell.line.ask(port, "GET /v1/spaces", "", 0, || shell.code())?;
    Ok(told["spaces"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|space| space["address"].as_str().map(str::to_owned))
        .collect())
}

/// Asks one space for its fixed requests. The server marks this desktop present and gives each request once.
fn next(shell: &Shell, port: u16, space: &str) -> Done<Vec<Taken>> {
    let told = shell.line.ask(port, &format!("GET /s/{space}/v1/desktop/next"), "", 0, || shell.code())?;
    let mut taken = Vec::new();
    for value in told["requests"].as_array().into_iter().flatten() {
        let Some(id) = value["id"].as_str().filter(|id| !id.is_empty()) else { continue };
        match ask_of(id, value) {
            Ok(ask) => taken.push(Taken::Ask { space: space.to_owned(), ask }),
            Err(says) => taken.push(Taken::Bad { space: space.to_owned(), id: id.to_owned(), says }),
        }
    }
    Ok(taken)
}

/// Reads one request of the server. Only the two fixed kinds exist; nothing in it names a command or a path.
fn ask_of(id: &str, value: &Value) -> Result<Ask, String> {
    let kind = value["kind"].as_str().unwrap_or_default();
    let agent = value["agent"].as_str().unwrap_or_default().to_owned();
    match kind {
        "runner-start" => {
            let agent = agent_key(&agent)
                .ok_or_else(|| {
                    format!("`{agent}` is no agent's name that Factkeep can start: nothing was started")
                })?
                .to_owned();
            Ok(Ask { id: id.to_owned(), kind: kind.to_owned(), agent, program: None, prompt: None })
        }
        "open" => {
            let program = value["program"]
                .as_str()
                .ok_or("a request to open a program named none, so nothing was opened")?;
            let prompt = value["prompt"]
                .as_str()
                .filter(|prompt| !prompt.trim().is_empty())
                .ok_or("a request to open a program carried no prompt, so nothing was opened")?;
            Ok(Ask {
                id: id.to_owned(),
                kind: kind.to_owned(),
                agent,
                program: Some(program.to_owned()),
                prompt: Some(prompt.to_owned()),
            })
        }
        other => {
            Err(format!("Factkeep does not know the request `{other}`, so it did nothing on this computer"))
        }
    }
}

/// Carries out the requests one at a time, and reports each one done. The polling goes on meanwhile, so a slow
/// download does not let the server think that no desktop is here.
fn work(app: &AppHandle, take: Receiver<Taken>) {
    let desk = Mac;
    for taken in take {
        let shell = app.state::<Shell>();
        let space = taken.space().to_owned();
        let (id, outcome) = match &taken {
            Taken::Ask { ask, .. } => (ask.id.clone(), carry(&shell, &space, ask, &desk)),
            Taken::Bad { id, says, .. } => (id.clone(), Err(says.clone())),
        };
        report(&shell, &space, &id, outcome);
    }
}

/// Does one fixed request. Nothing else reaches a program or the computer.
fn carry(shell: &Shell, space: &str, ask: &Ask, desk: &impl Desk) -> Result<(), String> {
    match ask.kind.as_str() {
        "runner-start" => start_runner(&ShellRunner { shell }, space, &ask.agent),
        "open" => {
            let program = ask.program.as_deref().ok_or("the request names no program to open")?;
            let prompt = ask.prompt.as_deref().ok_or("the request has no prompt to open")?;
            open_program(desk, program, prompt)
        }
        other => {
            Err(format!("Factkeep does not know the request `{other}`, so it did nothing on this computer"))
        }
    }
}

/// Tells the server what came of a request, on the space that recorded it. A request that ended or expired is ignored.
fn report(shell: &Shell, space: &str, id: &str, outcome: Result<(), String>) {
    let body = match &outcome {
        Ok(()) => json!({"id": id, "ok": true}),
        Err(says) => json!({"id": id, "ok": false, "says": says}),
    }
    .to_string();
    for turn in 0..8 {
        let Some(port) = shell.port() else {
            thread::sleep(REST);
            continue;
        };
        let path = format!("POST /s/{space}/v1/do/desktop.done");
        match shell.line.ask(port, &path, &body, 10, || shell.code()) {
            Ok(_) => return,
            // The request ended or the server began again: nobody waits for this answer any more.
            Err(error) if error.to_string().contains("gave 404") => return,
            Err(_) if turn < 7 => thread::sleep(Duration::from_secs(1)),
            Err(error) => {
                eprintln!("the app could not report a request done: {error}");
                return;
            }
        }
    }
}

// ---- opening a program

/// What opening this program with this prompt will do. Only Claude Code, Claude Cowork and Codex exist.
pub fn opening(program: &str, prompt: &str) -> Result<Opening, String> {
    match program {
        "claude-code" => {
            if fits_link(prompt) {
                Ok(Opening::ClaudeCode { link: claude_link(prompt), clipboard: None })
            } else {
                Ok(Opening::ClaudeCode { link: claude_link(""), clipboard: Some(prompt.to_owned()) })
            }
        }
        "cowork" => Ok(Opening::Cowork { prompt: prompt.to_owned() }),
        "codex" => Ok(Opening::Codex { prompt: prompt.to_owned() }),
        other => Err(format!(
            "Factkeep opens only Claude Code, Claude Cowork or Codex, and not `{other}`: copy the prompt into the window of \
             your program instead"
        )),
    }
}

/// The deep link of Claude Code, with the prompt in the prompt box of a new window. The prompt is data in the query.
pub fn claude_link(prompt: &str) -> String {
    if prompt.is_empty() {
        "claude-cli://open".to_owned()
    } else {
        format!("claude-cli://open?q={}", encode(prompt))
    }
}

/// Whether a prompt fits in the deep link: the link handler refuses over 5000 characters and control characters.
fn fits_link(prompt: &str) -> bool {
    prompt.chars().count() <= LINK_MOST
        && !prompt.chars().any(|letter| {
            let code = u32::from(letter);
            (code <= 31 && letter != '\n' && letter != '\t') || (127..=159).contains(&code)
        })
}

/// Every byte that is not plain in a URL escaped, so that the prompt stays data in the query.
fn encode(text: &str) -> String {
    let is_plain = |byte: u8| byte.is_ascii_alphanumeric() || b"-._~".contains(&byte);
    text.bytes()
        .map(|byte| if is_plain(byte) { char::from(byte).to_string() } else { format!("%{byte:02X}") })
        .collect()
}

/// Opens a fixed program with the prompt, or says plainly why not and what to do next.
pub fn open_program(desk: &impl Desk, program: &str, prompt: &str) -> Result<(), String> {
    match opening(program, prompt)? {
        Opening::ClaudeCode { link, clipboard } => {
            if let Some(prompt) = clipboard {
                desk.copy(&prompt).map_err(|why| {
                    format!(
                        "the prompt could not be put on the clipboard ({why}): copy the prompt from the page instead"
                    )
                })?;
            }
            desk.open_url(&link).map_err(|_| {
                "Claude Code could not be opened on this Mac: install Claude Code and press Open Claude Code again, or \
                 copy the prompt into a Claude Code window you already have."
                    .to_owned()
            })
        }
        Opening::Cowork { prompt } => {
            desk.copy(&prompt).map_err(|why| {
                format!("the prompt could not be put on the clipboard ({why}): copy the prompt from the page instead")
            })?;
            desk.open_app(CLAUDE_APP).map_err(|_| {
                "Claude Cowork could not be opened on this Mac: the prompt is on the clipboard, so paste it into Cowork \
                 when you open it, or copy the prompt from the page."
                    .to_owned()
            })
        }
        Opening::Codex { prompt } => {
            desk.copy(&prompt).map_err(|why| {
                format!("the prompt could not be put on the clipboard ({why}): copy the prompt from the page instead")
            })?;
            desk.open_app(CODEX_APP).map_err(|_| {
                "Codex could not be opened on this Mac: the prompt is on the clipboard, so paste it into Codex when you \
                 open it, or copy the prompt from the page."
                    .to_owned()
            })
        }
    }
}

// ---- starting a runner

/// The agent key of a name that a server may ask for. Anything else is refused before a program starts.
fn agent_key(word: &str) -> Option<&str> {
    let short = word.strip_prefix("agents/")?;
    let first = |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit();
    let part = |letter: char| first(letter) || letter == '-';
    ((1..=60).contains(&short.len()) && short.starts_with(first) && short.chars().all(part)).then_some(word)
}

/// The address of a space on the app's own server. The server of a page on another computer is never addressed.
pub fn space_address(port: u16, space: &str) -> String {
    format!("http://127.0.0.1:{port}/s/{space}")
}

/// What the app runs for a runner start: the bundled `factkeep`, on this computer's own server only, with no question
/// and with the app's own settings, apart from the file a person may have for a workspace in the terminal.
pub fn runner_start(
    program: &Path,
    port: u16,
    space: &str,
    agent: &str,
    settings: &Path,
) -> Result<Start, String> {
    let agent = agent_key(agent)
        .ok_or_else(|| format!("`{agent}` is no agent's name that Factkeep can start: nothing was started"))?
        .to_owned();
    let address = space_address(port, space);
    let settings = settings
        .to_str()
        .ok_or_else(|| "the folder of the app is not a path that can be given to the program".to_owned())?;
    let args = ["runner", "setup", &agent, &address, "--settings", settings, "--click", "--json"]
        .map(str::to_owned)
        .to_vec();
    Ok(Start { program: program.to_owned(), args, address, agent })
}

/// The bundled program, or the stand-in that a test gives in its place.
fn runner_program(shell: &Shell) -> PathBuf {
    #[cfg(feature = "trial")]
    if let Some(program) = crate::trial::runner_program() {
        return program;
    }
    shell.program.clone()
}

/// Prepares and starts the runner with the bundled CLI, with no terminal and no question. When the CLI has no login for
/// this computer yet, the app gets one with its own window session and gives it in the environment, never in the words.
pub fn start_runner(runner: &impl Runner, space: &str, agent: &str) -> Result<(), String> {
    let port =
        runner.port().ok_or("the server of Factkeep is not running, so the runner was not prepared")?;
    let folder = runner.folder();
    let start = runner_start(&runner.program(), port, space, agent, &folder.join("runner.toml"))?;
    let first = run_setup(&start.program, &start.args, None, &folder)?;
    if first.ok {
        return Ok(());
    }
    if first.code.as_deref() == Some("needs_login") {
        let login = runner.mint(space)?;
        let second = run_setup(&start.program, &start.args, Some(&login), &folder)?;
        return done(second);
    }
    Err(plain_failure(&first))
}

/// What came of one run of `factkeep runner setup --click`.
struct Ran {
    ok: bool,
    stderr: String,
    /// The code of the error that it printed as JSON, if it did.
    code: Option<String>,
}

/// What a failed run says as one plain sentence, for the page to show.
fn plain_failure(ran: &Ran) -> String {
    let last = ran.stderr.lines().rev().find(|line| line.trim_start().starts_with('{'));
    if let Some(last) = last
        && let Ok(said) = serde_json::from_str::<Value>(last.trim())
        && let Some(message) = said["message"].as_str().filter(|message| !message.trim().is_empty())
    {
        return message.trim().to_owned();
    }
    let said = ran.stderr.lines().rev().map(str::trim).find(|line| !line.is_empty());
    let said = match said {
        Some(said) if !said.starts_with('{') => Some(said.to_owned()),
        _ => None,
    };
    said.unwrap_or_else(|| {
        "the runner could not be prepared: the Factkeep program in the app stopped without saying why"
            .to_owned()
    })
}

fn done(ran: Ran) -> Result<(), String> {
    if ran.ok { Ok(()) } else { Err(plain_failure(&ran)) }
}

/// Runs the bundled `factkeep` with the click flag, without a terminal. The login, when there is one, goes in the
/// environment only: never in the words, where every program on this computer could read it.
fn run_setup(program: &Path, args: &[String], login: Option<&str>, folder: &Path) -> Result<Ran, String> {
    // One run has files of its own, so two tests or two requests never read each other's answer.
    static RUNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let run = RUNS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let scratch = std::env::temp_dir().join(format!("factkeep-runner-{}-{run}", std::process::id()));
    std::fs::create_dir_all(&scratch).map_err(|error| format!("the runner cannot be prepared: {error}"))?;
    let out = scratch.join("out");
    let err = scratch.join("err");
    let made = |path: &Path| {
        std::fs::File::create(path).map_err(|error| format!("the runner cannot be prepared: {error}"))
    };
    let mut command = Command::new(program);
    command.args(args).current_dir(folder).stdin(Stdio::null()).stdout(made(&out)?).stderr(made(&err)?);
    for name in [
        "FACTKEEP_AGENT",
        "AI_AGENT",
        "FACTKEEP_MODEL",
        "FACTKEEP_SESSION",
        "CLAUDE_CODE_SESSION_ID",
        "CLAUDECODE",
        "FACTKEEP_PERSON",
        "FACTKEEP_INSTANCE",
        "FACTKEEP_KEY",
    ] {
        command.env_remove(name);
    }
    if let Some(login) = login {
        command.env("FACTKEEP_KEY", login);
    }
    let mut child = command
        .spawn()
        .map_err(|error| format!("the Factkeep program in the app could not start: {error}"))?;
    let end = Instant::now() + MOST;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < end => thread::sleep(Duration::from_millis(120)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_dir_all(&scratch);
                return Err(
                    "preparing the runner took longer than 14 minutes, so it was stopped: try Start again"
                        .to_owned(),
                );
            }
            Err(error) => {
                return Err(format!("the Factkeep program in the app ended without a word: {error}"));
            }
        }
    };
    let stderr = std::fs::read_to_string(&err).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&scratch);
    let last = stderr.lines().rev().find(|line| line.trim_start().starts_with('{'));
    let code = last
        .and_then(|line| serde_json::from_str::<Value>(line.trim()).ok())
        .and_then(|said| said["code"].as_str().map(str::to_owned));
    Ok(Ran { ok: status.success(), stderr, code })
}

/// Gets a login of this computer from the app's own server, with the window's session. It decides nothing, and no key
/// of the person is ever on this Mac or in the words of a program.
fn mint_login(shell: &Shell, port: u16, space: &str) -> Result<String, String> {
    let body = json!({"computer": "This Mac"}).to_string();
    let told = shell
        .line
        .ask(port, &format!("POST /s/{space}/v1/do/login.computer"), &body, 10, || shell.code())
        .map_err(|error| format!("the app could not get a login for this computer: {error}"))?;
    told["secret"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| "the server gave no login for this computer: try Start again".to_owned())
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    /// A desk that writes down what it was asked to do, and can fail one kind on purpose.
    #[derive(Default)]
    struct Stand {
        done: RefCell<Vec<String>>,
        fail: Option<&'static str>,
    }

    impl Stand {
        fn failing(what: &'static str) -> Self {
            Self { done: RefCell::new(Vec::new()), fail: Some(what) }
        }

        fn done(&self) -> Vec<String> {
            self.done.borrow().clone()
        }
    }

    impl Desk for Stand {
        fn open_url(&self, url: &str) -> Result<(), String> {
            self.done.borrow_mut().push(format!("url {url}"));
            if self.fail == Some("url") { Err("no handler".into()) } else { Ok(()) }
        }

        fn open_app(&self, app: App) -> Result<(), String> {
            let told = match app {
                App::Bundle(bundle) => format!("bundle {bundle}"),
                App::Name(name) => format!("name {name}"),
            };
            self.done.borrow_mut().push(told);
            if self.fail == Some("app") { Err("no app".into()) } else { Ok(()) }
        }

        fn copy(&self, text: &str) -> Result<(), String> {
            self.done.borrow_mut().push(format!("copy {text}"));
            if self.fail == Some("copy") { Err("no clipboard".into()) } else { Ok(()) }
        }
    }

    const PROMPT: &str = "Read the handbook first.\nJoin: factkeep login http://127.0.0.1:4711/s/Tea --as agents/writer?x=1&y=2";

    /// Scenario: desktop-app: Open Claude Code from the agent page
    /// Scenario: desktop-app: Cowork takes the prompt on the clipboard
    #[test]
    fn each_fixed_program_is_opened_in_its_own_way() {
        // Claude Code takes the prompt in its own deep link, which opens a window with the prompt in the box.
        let desk = Stand::default();
        open_program(&desk, "claude-code", PROMPT).unwrap();
        let done = desk.done();
        assert_eq!(done.len(), 1, "{done:?}");
        let url = done[0].strip_prefix("url ").unwrap();
        assert!(url.starts_with("claude-cli://open?q="), "{url}");
        assert!(!url.contains('\n') && !url.contains(' '), "the prompt is not data: {url}");
        assert!(
            url.contains("%0A") && url.contains("%3F") && url.contains("%26") && url.contains("%3D"),
            "{url}"
        );
        // The prompt reaches the program whole, and holds no key of Factkeep or of a provider.
        assert_eq!(decode(url.strip_prefix("claude-cli://open?q=").unwrap()), PROMPT);
        assert!(!url.contains("fk_") && !url.contains("fka_"));

        // Cowork has no deep link: the prompt goes on the clipboard, and the Claude app comes forward.
        let desk = Stand::default();
        open_program(&desk, "cowork", PROMPT).unwrap();
        assert_eq!(
            desk.done(),
            [format!("copy {PROMPT}"), "bundle com.anthropic.claudefordesktop".to_owned()]
        );

        // Codex, likewise, with its own app.
        let desk = Stand::default();
        open_program(&desk, "codex", PROMPT).unwrap();
        assert_eq!(desk.done(), [format!("copy {PROMPT}"), "name Codex".to_owned()]);
    }

    /// Scenario: desktop-app: A request names a program that is not the app's
    #[test]
    fn only_the_three_fixed_programs_are_opened() {
        let desk = Stand::default();
        for program in ["sh", "Terminal", "another", "", "claude-code --dangerously-skip-permissions"] {
            let why = open_program(&desk, program, PROMPT).unwrap_err();
            assert!(why.contains("Claude Code, Claude Cowork or Codex"), "{program}: {why}");
            assert!(why.contains("copy the prompt") && why.contains("not `"), "{program}: {why}");
        }
        assert!(desk.done().is_empty(), "something was opened: {:?}", desk.done());
    }

    /// Scenario: desktop-app: Claude Code is not there
    #[test]
    fn a_missing_program_says_what_to_do_next() {
        let desk = Stand::failing("url");
        let why = open_program(&desk, "claude-code", PROMPT).unwrap_err();
        for part in ["Claude Code could not be opened", "install Claude Code", "copy the prompt"] {
            assert!(why.contains(part), "no `{part}`: {why}");
        }
        // Nothing else was opened in its place.
        assert_eq!(desk.done(), [format!("url {}", claude_link(PROMPT))]);

        let desk = Stand::failing("app");
        let why = open_program(&desk, "cowork", PROMPT).unwrap_err();
        for part in ["Claude Cowork could not be opened", "on the clipboard", "copy the prompt"] {
            assert!(why.contains(part), "no `{part}`: {why}");
        }
        let desk = Stand::failing("copy");
        let why = open_program(&desk, "cowork", PROMPT).unwrap_err();
        assert!(why.contains("clipboard") && why.contains("copy the prompt"), "{why}");
        assert!(
            desk.done().iter().all(|one| one.starts_with("copy ")),
            "an app opened anyway: {:?}",
            desk.done()
        );
    }

    /// A prompt too long or with control characters for the deep link goes on the clipboard, and the link opens the
    /// window without it.
    #[test]
    fn a_prompt_that_does_not_fit_the_link_goes_on_the_clipboard() {
        let long = "a".repeat(LINK_MOST + 1);
        let desk = Stand::default();
        open_program(&desk, "claude-code", &long).unwrap();
        assert_eq!(desk.done(), [format!("copy {long}"), "url claude-cli://open".to_owned()]);
        let odd = "a\u{0007}b";
        let desk = Stand::default();
        open_program(&desk, "claude-code", odd).unwrap();
        assert_eq!(desk.done(), ["copy a\u{0007}b".to_owned(), "url claude-cli://open".to_owned()]);
    }

    /// Scenario: desktop-app: A server on another computer
    #[test]
    fn the_app_addresses_only_its_own_server_on_this_computer() {
        // The address comes from the app's own port and its own workspace, never from a request or a page.
        assert_eq!(space_address(4711, "Tea"), "http://127.0.0.1:4711/s/Tea");
        let settings = Path::new("/invented/Factkeep/runner.toml");
        let start = runner_start(
            Path::new("/Applications/Factkeep.app/Contents/MacOS/factkeep"),
            4711,
            "Tea",
            "agents/admin",
            settings,
        )
        .unwrap();
        assert_eq!(
            start.args,
            [
                "runner",
                "setup",
                "agents/admin",
                "http://127.0.0.1:4711/s/Tea",
                "--settings",
                "/invented/Factkeep/runner.toml",
                "--click",
                "--json",
            ],
        );
        // A prompt that names another server changes nothing that the app addresses: it stays data for the program.
        let ask = ask_of(
            "r1",
            &json!({"kind": "open", "agent": "agents/writer", "program": "claude-code", "prompt": "open http://elsewhere.example/"}),
        )
        .unwrap();
        assert_eq!(ask.program.as_deref(), Some("claude-code"));
        assert!(ask.prompt.unwrap().contains("elsewhere.example"));
        assert_eq!(space_address(4711, "Tea"), "http://127.0.0.1:4711/s/Tea");
        // A name that is not an agent is refused before any program starts.
        for bad in ["../sh", "agents/", "agents/../x", "people/ana", "agents/a b", "admin"] {
            assert!(runner_start(Path::new("/bin/sh"), 4711, "Tea", bad, settings).is_err(), "{bad}");
        }
    }

    /// A request that is not one of the two fixed kinds is refused, and names what happened.
    #[test]
    fn a_request_of_another_kind_changes_nothing() {
        for value in [
            json!({"kind": "shell", "agent": "agents/admin", "command": "rm -rf /"}),
            json!({"kind": "runner-start"}),
            json!({"kind": "open", "agent": "agents/writer", "program": "claude-code"}),
            json!({"kind": "open", "agent": "agents/writer", "program": "claude-code", "prompt": "   "}),
        ] {
            let why = ask_of("r1", &value).unwrap_err();
            assert!(why.contains("nothing") || why.contains("no prompt"), "{value}: {why}");
        }
        let shell = json!({"kind": "shell", "agent": "agents/admin", "command": "rm -rf /"});
        let why = ask_of("r1", &shell).unwrap_err();
        assert!(why.contains("does not know the request `shell`"), "{why}");
    }

    /// A stand-in `factkeep` in a folder of its own, which writes down its words and environment.
    struct Fake {
        folder: PathBuf,
        program: PathBuf,
    }

    impl Fake {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("factkeep-errand-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&folder);
            std::fs::create_dir_all(&folder).unwrap();
            let program = folder.join("factkeep");
            Self { folder, program }
        }

        fn script(&self, body: &str) {
            let log = self.folder.join("words");
            let text = format!(
                "#!/bin/sh\necho \"$*\" >> '{}'\nif [ -n \"$FACTKEEP_KEY\" ]; then echo \"key in env: yes\" >> '{}'; else echo \"key in env: no\" >> '{}'; fi\n{body}\n",
                log.display(),
                log.display(),
                log.display(),
            );
            std::fs::write(&self.program, text).unwrap();
            std::fs::set_permissions(&self.program, std::fs::Permissions::from_mode(0o700)).unwrap();
        }

        fn log(&self) -> String {
            std::fs::read_to_string(self.folder.join("words")).unwrap_or_default()
        }
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.folder);
        }
    }

    struct StandRunner {
        program: PathBuf,
        minted: RefCell<Option<Result<String, String>>>,
        minted_times: RefCell<usize>,
    }

    impl StandRunner {
        fn new(program: &Path) -> Self {
            Self { program: program.to_owned(), minted: RefCell::new(None), minted_times: RefCell::new(0) }
        }
    }

    impl Runner for StandRunner {
        fn program(&self) -> PathBuf {
            self.program.clone()
        }

        fn folder(&self) -> PathBuf {
            std::env::temp_dir()
        }

        fn port(&self) -> Option<u16> {
            Some(4711)
        }

        fn mint(&self, space: &str) -> Result<String, String> {
            *self.minted_times.borrow_mut() += 1;
            assert_eq!(space, "Tea");
            self.minted.borrow().clone().unwrap_or_else(|| Err("no login".into()))
        }
    }

    /// Scenario: desktop-app: Start on the desktop
    #[test]
    fn a_runner_starts_with_the_bundled_program_and_a_login_of_this_computer() {
        // First with no login of this computer, then the app gets one with its window session and tries again.
        let fake = Fake::new("start");
        fake.script(
            "if [ -z \"$FACTKEEP_KEY\" ]; then\n  echo 'This Mac is in.' >&2\n  echo '{\"code\":\"needs_login\",\"message\":\"no login\"}' >&2\n  exit 2\nfi\necho '{\"agent\":\"agents/admin\",\"ready\":true,\"tokens_per_day\":5000000}'\nexit 0",
        );
        let runner = StandRunner::new(&fake.program);
        *runner.minted.borrow_mut() = Some(Ok("fkc_invented_login".into()));
        start_runner(&runner, "Tea", "agents/admin").unwrap();
        let log = fake.log();
        let lines: Vec<&str> = log.lines().collect();
        assert_eq!(lines.len(), 4, "{log}");
        let settings = std::env::temp_dir().join("runner.toml");
        let expected = format!(
            "runner setup agents/admin http://127.0.0.1:4711/s/Tea --settings {} --click --json",
            settings.display()
        );
        for line in [&lines[0], &lines[2]] {
            assert!(line.contains(&expected), "{line}");
            // No key is ever in the words: a program of this Mac could read them.
            assert!(!line.contains("fkc_"), "the login is in the words: {line}");
        }
        // No login on the first run; the login of the computer on the second, and only in the environment.
        assert_eq!((lines[1], lines[3]), ("key in env: no", "key in env: yes"), "{log}");
        assert_eq!(*runner.minted_times.borrow(), 1);

        // A runner that is ready at once needs no new login, and its words stay the same.
        let fake = Fake::new("ready");
        fake.script("echo '{\"agent\":\"agents/admin\",\"ready\":true}'\nexit 0");
        let runner = StandRunner::new(&fake.program);
        *runner.minted.borrow_mut() = Some(Err("must not be asked".into()));
        start_runner(&runner, "Tea", "agents/admin").unwrap();
        assert_eq!(*runner.minted_times.borrow(), 0);
    }

    /// Scenario: desktop-app: The app cannot prepare it
    #[test]
    fn what_the_runner_cannot_do_is_one_plain_sentence() {
        let fake = Fake::new("refuse");
        fake.script(
            "echo 'This Mac is in.' >&2\necho 'the provider DeepSeek is not in the vault: add its key in Settings > Access > Vault' >&2\necho '{\"code\":\"not_ready\",\"message\":\"the provider DeepSeek is not in the vault: add its key in Settings > Access > Vault\"}' >&2\nexit 2",
        );
        let runner = StandRunner::new(&fake.program);
        let why = start_runner(&runner, "Tea", "agents/admin").unwrap_err();
        assert_eq!(
            why,
            "the provider DeepSeek is not in the vault: add its key in Settings > Access > Vault"
        );
        assert_eq!(*runner.minted_times.borrow(), 0);

        // A program that says nothing in JSON still gives the plain last sentence.
        let fake = Fake::new("mute");
        fake.script("echo 'the download failed, and nothing of it was kept: run this again' >&2\nexit 2");
        let runner = StandRunner::new(&fake.program);
        assert_eq!(
            start_runner(&runner, "Tea", "agents/admin").unwrap_err(),
            "the download failed, and nothing of it was kept: run this again"
        );
    }

    /// Percent-decoding for the test of the deep link.
    fn decode(text: &str) -> String {
        let bytes = text.as_bytes();
        let mut out = Vec::new();
        let mut at = 0;
        while at < bytes.len() {
            if bytes[at] == b'%' && at + 2 < bytes.len() {
                let hex = std::str::from_utf8(&bytes[at + 1..at + 3]).unwrap();
                out.push(u8::from_str_radix(hex, 16).unwrap());
                at += 3;
            } else {
                out.push(bytes[at]);
                at += 1;
            }
        }
        String::from_utf8(out).unwrap()
    }
}
