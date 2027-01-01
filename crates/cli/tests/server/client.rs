//! A server in a folder of its own, and a small client for HTTP.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tempfile::TempDir;

pub const WAIT: Duration = Duration::from_secs(60);
/// How long a request to `/mcp` may wait for its answer. A tool can wait for news for up to 50 s, and with a thousand
/// programs on a slow computer its answer can come after the 60 s of a plain request.
pub const TOOL_WAIT: Duration = Duration::from_secs(180);

/// The vault master key that every test server uses: 32 bytes as 64 hex digits. Tests never touch a real Keychain
/// or key file, because the server reads this first.
pub const VAULT_KEY: &str = "0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20";

pub fn factkeep(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_factkeep"));
    command.args(args).stdin(Stdio::null());
    // The one who runs the tests may be logged in somewhere, and no test may write there.
    for name in ["XDG_CONFIG_HOME", "APPDATA"] {
        command.env(name, concat!(env!("CARGO_TARGET_TMPDIR"), "/nobody"));
    }
    for name in ["STORE", "AGENT", "MODEL", "SESSION", "PERSON"] {
        command.env_remove(format!("FACTKEEP_{name}"));
    }
    // Access seals with this key, and never with the login Keychain or a key file of the person who runs the tests.
    command.env_remove("FACTKEEP_VAULT_KEY_FILE");
    command.env("FACTKEEP_VAULT_KEY", VAULT_KEY);
    command
}

/// Runs a command that must end by itself. One that goes on is a failure and not a wait without end.
pub fn run(args: &[&str]) -> Output {
    let mut child = factkeep(args).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let end = Instant::now() + Duration::from_secs(60);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() > end {
            child.kill().unwrap();
            let output = child.wait_with_output().unwrap();
            panic!("{args:?} did not end: {}", String::from_utf8_lossy(&output.stderr));
        }
        thread::sleep(Duration::from_millis(5));
    }
    child.wait_with_output().unwrap()
}

/// What a command printed. It must have worked.
pub fn said(args: &[&str]) -> String {
    let output = run(args);
    assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

/// The folder of a server with the workspaces `acme` and `beta`.
pub struct Folder {
    _temp: TempDir,
    pub path: PathBuf,
}

impl Folder {
    pub fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let folder = Self { path: temp.path().join("team"), _temp: temp };
        said(&["server", "init", folder.text()]);
        for name in ["acme", "beta"] {
            said(&["server", "workspace", "add", name, "--dir", folder.text()]);
        }
        folder
    }

    pub fn text(&self) -> &str {
        self.path.to_str().unwrap()
    }

    /// Makes a key and gives its id and itself.
    pub fn key(&self, workspace: &str, name: &str, role: &str) -> (String, String) {
        let args = ["--workspace", workspace, "--name", name, "--role", role, "--dir", self.text(), "--json"];
        let made: Value =
            serde_json::from_str(&said(&[&["server", "key", "add"], &args[..]].concat())).unwrap();
        let text = |field: &str| made[field].as_str().unwrap().to_owned();
        (text("id"), text("secret"))
    }

    pub fn serve(&self) -> Server {
        Server::start(&self.path, &[])
    }
}

/// A server that runs. It is killed at the end of the test.
pub struct Server {
    pub child: Child,
    pub address: String,
    pub log: Arc<Mutex<Vec<String>>>,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    pub fn start(folder: &Path, more: &[&str]) -> Self {
        let args = [&["server", "run", folder.to_str().unwrap(), "--listen", "127.0.0.1:0"], more].concat();
        Self::run(factkeep(&args))
    }

    /// The same on a computer that allows few open files, so that the server takes only 16 clients.
    #[cfg(unix)]
    pub fn small(folder: &Path) -> Self {
        let whole = factkeep(&["server", "run", folder.to_str().unwrap(), "--listen", "127.0.0.1:0"]);
        let mut small = Command::new("sh");
        small
            .args(["-c", r#"ulimit -n 288 && exec "$0" "$@""#])
            .arg(whole.get_program())
            .args(whole.get_args());
        for (name, value) in whole.get_envs() {
            match value {
                Some(value) => small.env(name, value),
                None => small.env_remove(name),
            };
        }
        Self::run(small)
    }

    pub fn run(mut command: Command) -> Self {
        // A group of its own, so that a stop reaches this server and not the tests.
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x200);
        let mut child = command.stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap();
        let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
        let first = lines.next().unwrap_or_else(|| panic!("the server ended at once")).unwrap();
        let address =
            first.strip_prefix("factkeep: listening on http://").unwrap_or_else(|| panic!("{first}"));
        let address = address.to_owned();
        let log = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&log);
        thread::spawn(move || {
            for line in lines.map_while(Result::ok) {
                kept.lock().unwrap().push(line);
            }
        });
        Self { child, address, log }
    }

    pub fn connect(&self) -> TcpStream {
        self.connect_for(WAIT)
    }

    /// A connection that waits so long for its answer.
    fn connect_for(&self, patience: Duration) -> TcpStream {
        let stream = TcpStream::connect(&self.address).unwrap();
        stream.set_read_timeout(Some(patience)).unwrap();
        stream
    }

    /// Asks as a client does. A list can be behind what was just written, and says so: then a GET is asked again.
    pub fn ask(&self, method: &str, path: &str, headers: &[(&str, &str)], body: &[u8]) -> Answer {
        // A tool call may wait for news, and under a crowd of programs for longer than a plain request.
        if path == "/mcp" {
            return self.once_for(TOOL_WAIT, method, path, headers, body);
        }
        self.ask_for(WAIT, method, path, headers, body)
    }

    /// The same for so long. A list that is still behind then is a failure.
    pub fn ask_for(
        &self,
        patience: Duration,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> Answer {
        let ask = || self.once(method, path, headers, body);
        if method == "GET" { until_ready(patience, &format!("GET {path}"), ask) } else { ask() }
    }

    /// Sends one request over a connection of its own, and gives whatever comes. For a test that wants to see a list
    /// that is behind, or that measures how long an answer takes.
    pub fn once(&self, method: &str, path: &str, headers: &[(&str, &str)], body: &[u8]) -> Answer {
        self.once_for(WAIT, method, path, headers, body)
    }

    /// The same, waiting so long for its answer.
    fn once_for(
        &self,
        patience: Duration,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> Answer {
        let mut stream = self.connect_for(patience);
        let mut head = format!("{method} {path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n", self.address);
        for (name, value) in headers {
            head += &format!("{name}: {value}\r\n");
        }
        head += &format!("Content-Length: {}\r\n\r\n", body.len());
        stream.write_all(head.as_bytes()).unwrap();
        // A server that refuses early may close before it has read everything.
        let sent = stream.write_all(body);
        let started = Instant::now();
        let answer = Answer::told(stream, method == "HEAD");
        let answer = answer.unwrap_or_else(|why| {
            panic!("no answer to {method} {path} after {:?}: {why}, sent: {sent:?}", started.elapsed())
        });
        crate::described::fits(method, path, &answer);
        answer
    }

    pub fn with(&self, key: &str, method: &str, path: &str, body: &[u8]) -> Answer {
        self.ask(method, path, &[("Authorization", &format!("Bearer {key}"))], body)
    }

    /// [`Self::once`] with a key.
    pub fn get_once(&self, key: &str, path: &str) -> Answer {
        self.once("GET", path, &[("Authorization", &format!("Bearer {key}"))], b"")
    }

    /// Speaks as a program that has a name.
    pub fn post(&self, key: &str, path: &str, body: &Value) -> Answer {
        let key = format!("Bearer {key}");
        let headers = [("Authorization", &*key), ("X-Factkeep-Instance", "run-1")];
        self.ask("POST", path, &headers, body.to_string().as_bytes())
    }

    /// Writes one new fact and gives the answer.
    pub fn write(&self, key: &str, fact: &str, value: &Value, status: &str) -> Answer {
        self.post(key, "/v1/store/commit", &commit(fact, value, status))
    }

    /// The page of a mandate that says this. Its files are on the server after this.
    pub fn mandate(&self, key: &str, terms: &Value) -> Value {
        let texts = [("mandate.toml", toml(terms)), ("README.md", "Because the list is long.".into())];
        let files: serde_json::Map<_, _> = texts
            .iter()
            .map(|(name, text)| {
                let sha = factkeep_team::files::Hash::of(text.as_bytes()).to_string();
                self.with(key, "PUT", &format!("/v1/files/{sha}"), text.as_bytes());
                ((*name).to_owned(), json!({"sha256": sha, "size": text.len()}))
            })
            .collect();
        json!({"_artifact": {"title": "A mandate", "body": {"folder": files}}})
    }

    /// Speaks to `/mcp` as today's clients do.
    pub fn rpc(&self, key: &str, method: &str, params: &Value) -> Answer {
        let call = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
        self.ask("POST", "/mcp", &mcp_headers(&format!("Bearer {key}")), call.to_string().as_bytes())
    }

    /// Calls a tool. `Err` holds what it said when it refused.
    pub fn tool(&self, key: &str, name: &str, given: &Value) -> Result<Value, Value> {
        self.tool_as(key, None, name, given)
    }

    /// The same for a program that may send a name of its own.
    pub fn tool_as(&self, key: &str, run: Option<&str>, name: &str, given: &Value) -> Result<Value, Value> {
        let call = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": {"name": name, "arguments": given}});
        let key = format!("Bearer {key}");
        let mut headers = mcp_headers(&key).to_vec();
        headers.extend(run.map(|run| ("X-Factkeep-Instance", run)));
        let answer = self.ask("POST", "/mcp", &headers, call.to_string().as_bytes()).json();
        let Some(text) = answer["result"]["content"][0]["text"].as_str() else { return Err(answer) };
        // The manual answers in Markdown.
        let said = serde_json::from_str(text).unwrap_or_else(|_| json!(text));
        if answer["result"]["isError"] == true { Err(said) } else { Ok(said) }
    }

    /// Asks the program to stop, as a system does.
    pub fn stop(&self) {
        let id = self.child.id();
        let mut command = if cfg!(windows) {
            // Windows has no such signal, and only a call of the system sends Ctrl-Break, which is event 1.
            let script = format!(
                "$k = Add-Type -PassThru -Name Keys -MemberDefinition '[DllImport(\"kernel32.dll\")] public static \
                 extern bool GenerateConsoleCtrlEvent(uint what, uint group);'; \
                 if (-not $k::GenerateConsoleCtrlEvent(1, {id})) {{ exit 1 }}"
            );
            let mut command = Command::new("powershell");
            command.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
            command
        } else {
            let mut command = Command::new("kill");
            command.args(["-TERM", &id.to_string()]);
            command
        };
        assert!(command.status().unwrap().success());
    }

    /// The code that the program ended with.
    pub fn ended(&mut self) -> Option<i32> {
        let start = Instant::now();
        while start.elapsed() < WAIT {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status.code();
            }
            thread::sleep(Duration::from_millis(20));
        }
        panic!("the server did not end");
    }
}

/// The terms of a mandate as its `mandate.toml`.
pub fn toml(terms: &Value) -> String {
    fn inline(value: &Value) -> String {
        match value {
            Value::Object(all) => {
                let all: Vec<_> = all.iter().map(|(name, one)| format!("{name} = {}", inline(one))).collect();
                format!("{{ {} }}", all.join(", "))
            }
            Value::Array(all) => format!("[{}]", all.iter().map(inline).collect::<Vec<_>>().join(", ")),
            one => one.to_string(),
        }
    }
    let all = terms.as_object().unwrap().iter();
    all.map(|(name, one)| format!("{name} = {}\n", inline(one))).collect()
}

pub fn mcp_headers(key: &str) -> [(&str, &str); 4] {
    [
        ("Authorization", key),
        ("Content-Type", "application/json"),
        ("Accept", "application/json, text/event-stream"),
        ("MCP-Protocol-Version", "2025-06-18"),
    ]
}

pub fn commit(fact: &str, value: &Value, status: &str) -> Value {
    json!({
        "writes": [{"key": fact, "fact": {"value": value, "kind": "observed", "status": status}}],
        "expected": [{"key": fact, "version": null}],
    })
}

#[derive(Debug)]
pub struct Answer {
    pub status: u16,
    pub head: String,
    pub body: Vec<u8>,
}

/// Asks again while a list is behind. Only for what reads, because it can be asked twice.
pub fn until_ready(patience: Duration, what: &str, ask: impl Fn() -> Answer) -> Answer {
    let end = Instant::now() + patience;
    loop {
        let answer = ask();
        if !answer.is_behind() {
            return answer;
        }
        assert!(Instant::now() < end, "{what} was behind for {patience:?}: {}", answer.text());
        thread::sleep(Duration::from_millis(50));
    }
}

impl Answer {
    /// Reads one answer. `None` means that the connection ended without one.
    pub fn read(stream: TcpStream, only_head: bool) -> Option<Self> {
        Self::told(stream, only_head).ok()
    }

    /// The same, and why there is no answer.
    fn told(stream: TcpStream, only_head: bool) -> Result<Self, String> {
        let mut stream = BufReader::new(stream);
        let mut head = String::new();
        loop {
            let mut line = String::new();
            if stream.read_line(&mut line).map_err(|error| error.to_string())? == 0 {
                return Err(format!("the connection ended after {head:?}"));
            }
            if line == "\r\n" {
                break;
            }
            head += &line;
        }
        let status = head.split(' ').nth(1).and_then(|status| status.parse().ok());
        let status = status.ok_or_else(|| format!("no status in {head:?}"))?;
        let mut answer = Self { status, head, body: Vec::new() };
        let length = answer.header("content-length").map_or(0, |length| length.parse().unwrap());
        if !only_head {
            answer.body = vec![0; length];
            stream.read_exact(&mut answer.body).map_err(|error| error.to_string())?;
        }
        Ok(answer)
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.head.lines().skip(1).find_map(|line| {
            let (found, value) = line.split_once(':')?;
            found.eq_ignore_ascii_case(name).then(|| value.trim())
        })
    }

    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or_else(|_| panic!("{}{}", self.head, self.text()))
    }

    pub fn is_behind(&self) -> bool {
        self.status == 503
            && serde_json::from_slice::<Value>(&self.body).is_ok_and(|said| said["code"] == "behind")
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    /// The answer, if it has this status.
    #[track_caller]
    pub fn is(self, status: u16) -> Self {
        assert_eq!(self.status, status, "{}{}", self.head, self.text());
        self
    }

    #[track_caller]
    pub fn refused(&self, status: u16, code: &str) {
        assert_eq!((self.status, self.json()["code"].as_str().unwrap()), (status, code), "{}", self.text());
    }
}

/// Counts answers, so that a test can end a server in the middle of the work however fast the computer is.
#[derive(Clone, Default)]
pub struct Counter(Arc<std::sync::atomic::AtomicUsize>);

impl Counter {
    pub fn add(&self) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn now(&self) -> usize {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn reach(&self, many: usize) {
        let start = Instant::now();
        while self.now() < many {
            assert!(start.elapsed() < WAIT, "the work does not go on");
            thread::sleep(Duration::from_millis(1));
        }
    }
}

/// Whether a running program may hold a lock on this file that stops Windows from reading it. The lock of a server
/// says which program listens where; the shared-memory index of SQLite (`<database>.db-shm`) holds page numbers and
/// checksums. Neither holds a fact or a key. The database files and their `-wal` files do, and are still read.
fn locked_from_other_program(name: &str) -> bool {
    name == "server.lock" || name.ends_with(".db-shm")
}

/// Every file below a folder, with its bytes.
pub fn everything(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    for entry in fs::read_dir(folder).unwrap().flatten() {
        if entry.path().is_dir() {
            all.extend(everything(&entry.path()));
        } else {
            let bytes = match fs::read(entry.path()) {
                // Windows lets nobody read a file that a running program holds locked. Only the server's lock and
                // SQLite's shared-memory index may be so, and neither holds a fact or a key.
                Err(error)
                    if cfg!(windows)
                        && error.raw_os_error() == Some(33)
                        && entry.file_name().to_str().is_some_and(locked_from_other_program) =>
                {
                    Vec::new()
                }
                // SQLite removes files of its own beside the work, so one may be gone since the folder was read.
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                read => read.unwrap(),
            };
            all.push((entry.path(), bytes));
        }
    }
    all
}

/// Only the files that a running program may hold locked, and that hold no fact or key, are read as empty on Windows.
#[test]
fn only_a_lock_or_a_sqlite_shared_memory_file_is_read_as_empty() {
    for name in ["server.lock", "keys.db-shm", "facts.db-shm", "index.db-shm"] {
        assert!(locked_from_other_program(name), "{name}");
    }
    for name in [
        "keys.db",
        "keys.db-wal",
        "facts.db",
        "facts.db-wal",
        "index.db",
        "index.db-wal",
        "db-shm",
        "other.lock",
        "server.lock.bak",
        "notes.md",
    ] {
        assert!(!locked_from_other_program(name), "{name}");
    }
}

pub fn contains(bytes: &[u8], word: &str) -> bool {
    bytes.windows(word.len()).any(|part| part == word.as_bytes())
}

/// The SHA-256 of some words that the tests send. The program says what it is when it takes a file, so a wrong one
/// here would fail at once.
pub const HELLO: (&[u8], &str) =
    (b"hello file", "f3877e8a3d98f809d9f844060fbea2864a4b66980a22ff22297014d0c168db2e");
