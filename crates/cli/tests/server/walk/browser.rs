//! A browser of this computer, and just enough of its protocol for tests to press real keys.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::client::{Answer, WAIT};

/// Names another browser than the ones that are looked for.
const CHOSEN: &str = "FACTKEEP_TEST_BROWSER";
/// Browsers that speak this protocol: programs on the path, and where macOS and Windows keep them.
const KNOWN: [&str; 10] = [
    "google-chrome",
    "google-chrome-stable",
    "chromium",
    "chromium-browser",
    "microsoft-edge",
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/Applications/Chromium.app/Contents/MacOS/Chromium",
    "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
];

/// The key that goes with letters to give orders.
const MOD: u32 = if cfg!(target_os = "macos") { 4 } else { 2 };

/// One tab of a browser. The first one is the program too, and ends it.
pub struct Browser {
    _program: Option<(Killed, TempDir)>,
    /// Where the browser listens for tests.
    door: String,
    line: TcpStream,
    asked: u64,
    /// So often the browser asked whether to leave, if the test wants that. Nobody else would ever answer it.
    leaves: Option<u32>,
    /// The default script context of each frame that the browser has told of, by the id of the frame.
    contexts: HashMap<String, i64>,
    /// What the browser told while a test waited for an answer.
    events: Vec<Value>,
}

fn program() -> PathBuf {
    if let Some(chosen) = env::var_os(CHOSEN) {
        let chosen = PathBuf::from(chosen);
        assert!(chosen.is_file(), "{CHOSEN} names {}, and there is no such file", chosen.display());
        return chosen;
    }
    let folders: Vec<PathBuf> =
        env::var_os("PATH").map(|path| env::split_paths(&path).collect()).unwrap_or_default();
    // A whole path stays as it is when it is joined to a folder.
    let places = KNOWN
        .iter()
        .flat_map(|name| folders.iter().map(move |folder| folder.join(name)).chain([PathBuf::from(name)]));
    places.into_iter().find(|place| place.is_absolute() && place.is_file()).unwrap_or_else(|| {
        panic!(
            "this test needs Chrome, Chromium or Edge, and found none of them. Nothing was tested. Install one, or \
             put the whole path of its program into {CHOSEN}. Looked for: {}",
            KNOWN.join(", ")
        )
    })
}

impl Browser {
    /// Starts a browser with an empty profile that can reach nothing but this computer, and opens an address. A `calm`
    /// one asks pages not to move, so that scrolling is over at once.
    pub fn open(address: &str, calm: bool) -> Self {
        Self::open_with(address, calm, &[])
    }

    /// The same with more of the browser's own flags, such as one that turns off its popup blocker.
    pub fn open_with(address: &str, calm: bool, extra: &[&str]) -> Self {
        let profile = tempfile::tempdir().unwrap();
        let program = program();
        let child = Command::new(&program)
            .arg(format!("--user-data-dir={}", profile.path().display()))
            .args([
                "--headless=new",
                "--remote-debugging-port=0",
                "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-background-networking",
                "--disable-component-update",
                "--disable-extensions",
                "--disable-sync",
                "--use-mock-keychain",
                "--window-size=1200,900",
                if calm { "--force-prefers-reduced-motion" } else { "--force-prefers-no-reduced-motion" },
                "about:blank",
            ])
            .args(extra)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap_or_else(|error| panic!("{} did not start: {error}", program.display()));
        let mut child = Killed(Some(child));
        let end = Instant::now() + WAIT;
        let (door, line) = loop {
            if let Some(found) = first(&profile) {
                break found;
            }
            if let Some(status) = child.0.as_mut().unwrap().try_wait().unwrap() {
                panic!("{} ended at once: {status}", program.display());
            }
            assert!(Instant::now() < end, "{} opened no page", program.display());
            thread::sleep(Duration::from_millis(50));
        };
        Self {
            _program: Some((child, profile)),
            door,
            line,
            asked: 0,
            leaves: None,
            contexts: HashMap::new(),
            events: Vec::new(),
        }
        .at_address(address)
    }

    /// One more tab of the same browser, which has the same cookies, locks and channels.
    pub fn beside(&self, address: &str) -> Self {
        let made = asks(&self.door, "PUT", "/json/new?about:blank").expect("the browser opens a tab");
        let line = speaks(&self.door, &made).expect("the new tab listens");
        Self {
            _program: None,
            door: self.door.clone(),
            line,
            asked: 0,
            leaves: None,
            contexts: HashMap::new(),
            events: Vec::new(),
        }
        .at_address(address)
    }

    /// The page or frame of one target that the browser lists, such as a sandboxed frame in a process of its own.
    pub fn on_target(&self, target: &Value) -> Self {
        let line = speaks(&self.door, target).expect("the target listens");
        Self {
            _program: None,
            door: self.door.clone(),
            line,
            asked: 0,
            leaves: None,
            contexts: HashMap::new(),
            events: Vec::new(),
        }
    }

    fn at_address(mut self, address: &str) -> Self {
        // Without a window, a page would believe that the person looks elsewhere.
        self.call("Emulation.setFocusEmulationEnabled", &json!({"enabled": true}));
        self.call("Page.navigate", &json!({"url": address}));
        self
    }

    /// Presses a key as a person does. A script in a page cannot: the browser ignores its Tab.
    pub fn key(&mut self, key: &str) {
        let (key, held) = key.strip_prefix("Mod+").map_or((key, 0), |name| (name, MOD));
        let (key, held) = key.strip_prefix("Alt+").map_or((key, held), |name| (name, held | 1));
        let (name, back) = key.strip_prefix("Shift+").map_or((key, held), |name| (name, held | 8));
        // On a Mac the system turns these keys into orders, and a browser without a window hears none.
        let order = match name {
            "ArrowDown" => "moveDown",
            "ArrowUp" => "moveUp",
            "ArrowLeft" => "moveLeft",
            "ArrowRight" => "moveRight",
            "Backspace" => "deleteBackward",
            "a" if held == MOD => "selectAll",
            _ => "",
        };
        let (code, text) = match name {
            "ArrowLeft" => (37, ""),
            "ArrowUp" => (38, ""),
            "ArrowRight" => (39, ""),
            "ArrowDown" => (40, ""),
            "Backspace" => (8, ""),
            "Tab" => (9, ""),
            "Enter" => (13, "\r"),
            "Escape" => (27, ""),
            " " => (32, " "),
            // By its letter it would be the key that deletes.
            "." => (190, "."),
            other => {
                (u32::from(other.to_ascii_uppercase().as_bytes()[0]), if held == 0 { other } else { "" })
            }
        };
        let what = if name == " " { "Space" } else { name };
        let mut event = json!({"key": name, "code": what, "windowsVirtualKeyCode": code, "modifiers": back});
        event["type"] = json!(if text.is_empty() { "rawKeyDown" } else { "keyDown" });
        if !text.is_empty() {
            event["text"] = json!(text);
        }
        if cfg!(target_os = "macos") && !order.is_empty() {
            event["commands"] = json!([order]);
        }
        self.call("Input.dispatchKeyEvent", &event);
        event["type"] = json!("keyUp");
        for only_down in ["text", "commands"] {
            event.as_object_mut().unwrap().remove(only_down);
        }
        self.call("Input.dispatchKeyEvent", &event);
    }

    /// What a script gives, run in the page. It may wait for something.
    pub fn run(&mut self, script: &str) -> Value {
        let given = json!({"expression": script, "awaitPromise": true, "returnByValue": true});
        let said = self.call("Runtime.evaluate", &given);
        assert!(said["exceptionDetails"].is_null(), "{script}: {}", said["exceptionDetails"]);
        said["result"]["value"].clone()
    }

    pub fn press(&mut self, keys: &[&str]) {
        for key in keys {
            self.key(key);
            // Nobody presses the next key before the page has drawn the last one.
            self.run("new Promise((done) => requestAnimationFrame(() => setTimeout(done, 30)))");
        }
    }

    pub fn write(&mut self, letters: &str) {
        let letters: Vec<_> = letters.chars().map(String::from).collect();
        self.press(&letters.iter().map(String::as_str).collect::<Vec<_>>());
    }

    /// The id of the element that has the keyboard.
    pub fn at(&mut self) -> String {
        self.run("document.activeElement.id || document.activeElement.className").as_str().unwrap().to_owned()
    }

    /// What a screen reader is told about each element that has a name or a state: role, name, states.
    pub fn heard(&mut self) -> Vec<String> {
        let tree = self.call("Accessibility.getFullAXTree", &json!({}));
        let one = |node: &Value| {
            let role = node["role"]["value"].as_str().unwrap_or_default();
            if node["ignored"] == true || ["none", "generic", "StaticText", "InlineTextBox"].contains(&role) {
                return None;
            }
            let states = node["properties"].as_array().into_iter().flatten().filter_map(|state| {
                let known =
                    ["checked", "expanded", "focused", "multiline", "selected", "hasPopup", "live", "level"];
                let name = state["name"].as_str().filter(|name| known.contains(name))?;
                Some(format!(" {name}={}", state["value"]["value"]))
            });
            let value = node["value"]["value"].as_str().map(|value| format!(" value={value:?}"));
            let description = node["description"]["value"].as_str().map(|words| format!(" says={words:?}"));
            let more: String = states.chain(value).chain(description).collect();
            Some(format!("{role} {:?}{more}", node["name"]["value"].as_str().unwrap_or_default()))
        };
        tree["nodes"].as_array().unwrap().iter().filter_map(one).collect()
    }

    pub fn call(&mut self, method: &str, given: &Value) -> Value {
        self.ask(method, given).unwrap_or_else(|error| panic!("{method}: {error}"))
    }

    /// Runs a script in one frame's script context, which [`Browser::context_of`] gives. The frame may be a child.
    #[allow(dead_code, reason = "part of the browser attack harness")]
    pub fn run_in(&mut self, context: i64, script: &str) -> Value {
        let given =
            json!({"expression": script, "contextId": context, "awaitPromise": true, "returnByValue": true});
        let said = self.call("Runtime.evaluate", &given);
        assert!(said["exceptionDetails"].is_null(), "{script}: {}", said["exceptionDetails"]);
        said["result"]["value"].clone()
    }

    /// Hears about frames and their script contexts as they come and go.
    pub fn watch_frames(&mut self) {
        self.call("Runtime.enable", &json!({}));
        self.call("Page.enable", &json!({}));
    }

    /// Signs this browser in to an address with a cookie as a sign in gives it.
    pub fn keep_cookie(&mut self, cookie: &str, origin: &str) {
        let (name, value) = cookie.split_once('=').expect("a cookie has a name and a value");
        self.call("Network.enable", &json!({}));
        let set = self.call(
            "Network.setCookie",
            &json!({
                "name": name,
                "value": value,
                "url": origin,
                "path": "/",
                "httpOnly": true,
                "sameSite": "Strict",
            }),
        );
        assert_eq!(set["success"], json!(true), "the browser kept no cookie: {set}");
    }

    /// Every frame of this tab, with its id and address, the one on top first.
    #[allow(dead_code, reason = "part of the browser attack harness")]
    pub fn frames(&mut self) -> Vec<(String, String)> {
        fn walk(frame: &Value, all: &mut Vec<(String, String)>) {
            if let Some(id) = frame["frame"]["id"].as_str() {
                all.push((id.to_owned(), frame["frame"]["url"].as_str().unwrap_or_default().to_owned()));
            }
            for child in frame["childFrames"].as_array().into_iter().flatten() {
                walk(child, all);
            }
        }
        let tree = self.call("Page.getFrameTree", &json!({}));
        let mut all = Vec::new();
        if let Some(root) = tree.get("frameTree") {
            walk(root, &mut all);
        }
        all
    }

    /// The script context of one frame, if the browser has told of it.
    #[allow(dead_code, reason = "part of the browser attack harness")]
    pub fn context_of(&mut self, frame: &str) -> Option<i64> {
        self.frames();
        self.contexts.get(frame).copied()
    }

    /// The tabs that the browser has open, as its debugging port lists them.
    pub fn tabs(&self) -> Vec<Value> {
        asks(&self.door, "GET", "/json/list").and_then(|all| all.as_array().cloned()).unwrap_or_default()
    }

    /// How many pages the browser has open, counting this one.
    pub fn pages(&self) -> usize {
        self.tabs().iter().filter(|tab| tab["type"] == "page").count()
    }

    /// Goes there like a person whose words are not saved: the browser asks first, and they leave all the same.
    pub fn leaves(&mut self, address: &str) {
        self.leaves = Some(0);
        self.call("Page.navigate", &json!({"url": address}));
        assert_eq!(self.leaves.take(), Some(1), "the browser asks once before it leaves");
    }

    /// The address where the browser is. None while one page goes and the next one comes.
    pub fn address(&mut self) -> Option<String> {
        let past = self.ask("Page.getNavigationHistory", &json!({})).ok()?;
        let at = usize::try_from(past["currentIndex"].as_u64()?).ok()?;
        past["entries"][at]["url"].as_str().map(str::to_owned)
    }

    fn ask(&mut self, method: &str, given: &Value) -> Result<Value, Value> {
        self.asked += 1;
        let ask = json!({"id": self.asked, "method": method, "params": given}).to_string();
        self.line.write_all(&frame(ask.as_bytes())).unwrap();
        loop {
            let mut said: Value = serde_json::from_slice(&message(&mut self.line)).unwrap();
            if said["id"] == self.asked {
                let error = said["error"].take();
                return if error.is_null() { Ok(said["result"].take()) } else { Err(error) };
            }
            if said["method"] == "Page.javascriptDialogOpening" {
                let count = self.leaves.as_mut().expect("the browser asks something, and nobody answers");
                *count += 1;
                let yes =
                    json!({"id": 0, "method": "Page.handleJavaScriptDialog", "params": {"accept": true}});
                self.line.write_all(&frame(yes.to_string().as_bytes())).unwrap();
            } else if said["method"] == "Runtime.executionContextCreated" {
                let one = &said["params"]["context"];
                if let (Some(id), Some(frame), Some(true)) = (
                    one["id"].as_i64(),
                    one["auxData"]["frameId"].as_str(),
                    one["auxData"]["isDefault"].as_bool(),
                ) {
                    self.contexts.insert(frame.to_owned(), id);
                }
            } else if said["method"] == "Runtime.executionContextDestroyed" {
                let id = said["params"]["executionContextId"].as_i64();
                self.contexts.retain(|_, one| Some(*one) != id);
            }
            self.events.push(said);
        }
    }
}

/// Ends the program also if the test fails before the browser stands.
struct Killed(Option<Child>);

impl Drop for Killed {
    fn drop(&mut self) {
        if let Some(child) = &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Where the browser listens, and the line to its first page. `None` as long as there is none.
fn first(profile: &TempDir) -> Option<(String, TcpStream)> {
    let port = fs::read_to_string(profile.path().join("DevToolsActivePort")).ok()?;
    let door = format!("127.0.0.1:{}", port.lines().next()?);
    let pages = asks(&door, "GET", "/json/list")?;
    let line = speaks(&door, pages.as_array()?.iter().find(|page| page["type"] == "page")?)?;
    Some((door, line))
}

fn dial(door: &str) -> Option<TcpStream> {
    let line = TcpStream::connect(door).ok()?;
    line.set_read_timeout(Some(WAIT)).ok()?;
    Some(line)
}

fn asks(door: &str, method: &str, path: &str) -> Option<Value> {
    let mut line = dial(door)?;
    write!(line, "{method} {path} HTTP/1.1\r\nHost: {door}\r\nConnection: close\r\n\r\n").ok()?;
    Some(Answer::read(line, false)?.json())
}

/// The line to one page.
fn speaks(door: &str, page: &Value) -> Option<TcpStream> {
    let path = page["webSocketDebuggerUrl"].as_str()?.split_once(door)?.1.to_owned();
    let mut line = dial(door)?;
    write!(
        line,
        "GET {path} HTTP/1.1\r\nHost: {door}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n\
         Sec-WebSocket-Version: 13\r\nSec-WebSocket-Key: AAAAAAAAAAAAAAAAAAAAAA==\r\n\r\n"
    )
    .ok()?;
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        line.read_exact(&mut byte).ok()?;
        head.extend(byte);
    }
    head.starts_with(b"HTTP/1.1 101").then_some(line)
}

/// One text message as a client sends it: with a mask, which may be zero.
fn frame(text: &[u8]) -> Vec<u8> {
    let mut all = vec![0x81];
    match u16::try_from(text.len()) {
        Ok(short) if short < 126 => all.push(0x80 | text.len().to_le_bytes()[0]),
        Ok(long) => {
            all.push(0x80 | 126);
            all.extend(long.to_be_bytes());
        }
        Err(_) => {
            all.push(0x80 | 127);
            all.extend(u64::try_from(text.len()).unwrap().to_be_bytes());
        }
    }
    all.extend([0; 4]);
    all.extend(text);
    all
}

fn message(line: &mut TcpStream) -> Vec<u8> {
    let mut all = Vec::new();
    loop {
        let mut head = [0; 2];
        line.read_exact(&mut head).unwrap();
        let length = match head[1] & 0x7f {
            126 => {
                let mut long = [0; 2];
                line.read_exact(&mut long).unwrap();
                u64::from(u16::from_be_bytes(long))
            }
            127 => {
                let mut long = [0; 8];
                line.read_exact(&mut long).unwrap();
                u64::from_be_bytes(long)
            }
            short => u64::from(short),
        };
        let had = all.len();
        all.resize(had + usize::try_from(length).unwrap(), 0);
        line.read_exact(&mut all[had..]).unwrap();
        if head[0] & 0x80 != 0 {
            return all;
        }
    }
}
