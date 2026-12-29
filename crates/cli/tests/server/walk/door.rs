//! What stands between the browser and the server in a walk. It signs in, passes everything on, can cut the line, can
//! start the server again, and lets the walk speak as an agent or press a key.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::browser::Browser;
use super::journey::Journey;
use crate::client::{Answer, Folder, Server, WAIT};
use crate::people::sign_in;

/// The script is read when a walk asks for it, so that a change to it needs no new build. Cargo names the folder of the
/// package when it runs the walks. Without Cargo it is the one where they were built.
fn script() -> String {
    let package = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| env!("CARGO_MANIFEST_DIR").into());
    let path = format!("{package}/tests/server/walk/walk.js");
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
}
/// What a person does with an artifact. The answer comes late here, as over a slow line, so that the news of the act
/// is always there first.
const ACTS: [&str; 3] = ["/api/decide", "/api/comment", "/api/settle"];
const SLOW: Duration = Duration::from_millis(400);
const KEYS: [(&str, &str); 6] = [
    ("agents/writer", "work"),
    ("agents/checker", "work"),
    ("people/ana", "manage"),
    ("people/bo", "read"),
    ("people/cy", "approve"),
    ("people/di", "work"),
];

/// It is closed at the end of the test, with the server and the browser.
pub struct Door {
    pub address: String,
    room: Arc<Room>,
}

struct Room {
    /// A journey makes its own server, which is never started again.
    folder: Option<Folder>,
    journey: Option<Mutex<Journey>>,
    keys: BTreeMap<String, String>,
    server: Mutex<Option<Server>>,
    /// Where the server listens. A request waits up to a minute, so it must not hold the server itself.
    upstream: Mutex<String>,
    cookie: Mutex<String>,
    away: Mutex<bool>,
    /// Passes on nothing of an open line, as some networks do until an answer ends.
    held: Mutex<bool>,
    /// How many lines for news are open.
    lines: AtomicUsize,
    browser: Mutex<Option<Browser>>,
    say: Mutex<Sender<Value>>,
    elsewhere: Elsewhere,
}

/// An address that is not the one of the app. It gives no answer, and remembers that it was asked.
struct Elsewhere {
    address: String,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Elsewhere {
    fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let asked = Arc::new(Mutex::new(Vec::new()));
        let heard = Arc::clone(&asked);
        thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                let mut first = String::new();
                // A line that says nothing was opened too.
                let _ = stream.set_read_timeout(Some(SLOW));
                let _ = BufReader::new(stream).read_line(&mut first);
                heard.lock().unwrap().push(first.trim_end().to_owned());
            }
        });
        Self { address, asked }
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        // A walk that failed may have held one of them.
        self.room.browser.lock().unwrap_or_else(PoisonError::into_inner).take();
        self.room.server.lock().unwrap_or_else(PoisonError::into_inner).take();
        // Without both, each answer that is still on its way ends soon. The last one to let go of the room clears it.
        let end = Instant::now() + Duration::from_secs(5);
        while Arc::strong_count(&self.room) > 1 && Instant::now() < end {
            thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Door {
    pub fn open(say: Sender<Value>) -> Self {
        let folder = Folder::new();
        let keys = KEYS.map(|(name, role)| (name.to_owned(), folder.key("acme", name, role).1)).into();
        let server = folder.serve();
        let door = Self::before(say, server, Some(folder), keys, None);
        door.room.sign_in("people/ana");
        door
    }

    /// The door to a server on which nobody has a space yet.
    pub fn journey(say: Sender<Value>) -> Self {
        let (journey, server) = Journey::begin();
        Self::before(say, server, None, BTreeMap::new(), Some(Mutex::new(journey)))
    }

    fn before(
        say: Sender<Value>,
        server: Server,
        folder: Option<Folder>,
        keys: BTreeMap<String, String>,
        journey: Option<Mutex<Journey>>,
    ) -> Self {
        let room = Arc::new(Room {
            folder,
            journey,
            keys,
            upstream: Mutex::new(server.address.clone()),
            server: Mutex::new(Some(server)),
            cookie: Mutex::default(),
            away: Mutex::default(),
            held: Mutex::default(),
            lines: AtomicUsize::new(0),
            browser: Mutex::default(),
            say: Mutex::new(say),
            elsewhere: Elsewhere::new(),
        });
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        // This thread never ends, so what it kept would never be dropped: neither a folder nor a program that waits.
        let own = Arc::downgrade(&room);
        thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                let Some(room) = own.upgrade() else { break };
                thread::spawn(move || room.serve(stream));
            }
        });
        Self { address, room }
    }

    /// The server itself, for what others do meanwhile.
    pub fn server(&self) -> MutexGuard<'_, Option<Server>> {
        self.room.server.lock().unwrap()
    }

    pub fn folder(&self) -> &Folder {
        self.room.folder.as_ref().unwrap()
    }

    /// From now on the browser is whoever has this key.
    pub fn sign_in_with(&self, key: &str) {
        let cookie = sign_in(self.server().as_ref().unwrap(), key);
        *self.room.cookie.lock().unwrap() = cookie;
    }

    pub fn sign_out(&self) {
        self.room.cookie.lock().unwrap().clear();
    }

    pub fn key_of(&self, who: &str) -> &str {
        &self.room.keys[who]
    }

    pub fn set(&self, given: &Value) {
        self.room.act("/set", given);
    }

    /// Stops the server and starts it on the same folder.
    pub fn restart(&self) {
        self.room.act("/restart", &Value::Null);
    }

    /// How many lines for news the browser has open.
    pub fn lines(&self) -> usize {
        self.room.lines.load(Ordering::SeqCst)
    }

    pub fn give(&self, browser: Browser) {
        *self.room.browser.lock().unwrap() = Some(browser);
    }
}

impl Room {
    fn sign_in(&self, who: &str) {
        let server = self.server.lock().unwrap();
        *self.cookie.lock().unwrap() = sign_in(server.as_ref().unwrap(), &self.keys[who]);
    }

    /// Answers one request. A connection that ends without an answer is a server that is away.
    fn serve(&self, stream: TcpStream) -> Option<()> {
        let mut out = stream.try_clone().ok()?;
        let mut stream = BufReader::new(stream);
        let mut first = String::new();
        stream.read_line(&mut first).ok()?;
        let mut parts = first.split(' ');
        let (method, path) = (parts.next()?, parts.next()?);
        let (mut length, mut kind, mut accept, mut mark) = (0, String::new(), String::new(), String::new());
        loop {
            let mut line = String::new();
            if stream.read_line(&mut line).ok()? == 0 {
                return None;
            }
            let Some((name, value)) = line.split_once(':') else { break };
            match name.to_ascii_lowercase().as_str() {
                "content-length" => length = value.trim().parse().ok()?,
                "content-type" => value.trim().clone_into(&mut kind),
                "accept" => value.trim().clone_into(&mut accept),
                "last-event-id" => value.trim().clone_into(&mut mark),
                _ => {}
            }
        }
        let mut body = vec![0; length];
        stream.read_exact(&mut body).ok()?;

        let own =
            path.strip_prefix("/walk").filter(|rest| !rest.starts_with(|next: char| next.is_alphabetic()));
        let answer = match own {
            Some("/script") => page("text/javascript", &script()),
            Some("/elsewhere") => {
                let Elsewhere { address, asked } = &self.elsewhere;
                page(
                    "application/json",
                    &json!({"address": address, "asked": *asked.lock().unwrap()}).to_string(),
                )
            }
            Some(rest) if rest.starts_with("/as/") => {
                let mut rest = rest["/as/".len()..].splitn(3, '/');
                let key = self.keys.get(&format!("{}/{}", rest.next()?, rest.next()?))?;
                let who = format!("Authorization: Bearer {key}\r\nX-Factkeep-Instance: walk\r\n");
                self.pass(method, &format!("/{}", rest.next()?), &who, &kind, &body)?
            }
            Some(rest) if rest.starts_with("/with/") => {
                let (key, path) = rest["/with/".len()..].split_once('/')?;
                self.pass(
                    method,
                    &format!("/{path}"),
                    &format!("Authorization: Bearer {key}\r\nX-Factkeep-Instance: walk\r\n"),
                    &kind,
                    &body,
                )?
            }
            Some(rest) if rest.starts_with("/journey/") => {
                let given = serde_json::from_slice(&body).ok()?;
                let mut journey = self.journey.as_ref()?.lock().ok()?;
                let part = || journey.go(&rest["/journey/".len()..], &given);
                let said = catch_unwind(AssertUnwindSafe(part)).unwrap_or_else(|why| {
                    let why = why.downcast_ref::<String>().cloned();
                    json!({"failed": why.unwrap_or_else(|| "it stopped without a word".into())})
                });
                page("application/json", &said.to_string())
            }
            Some(rest) if method == "POST" => {
                self.act(rest, &serde_json::from_slice(&body).ok()?);
                page("application/json", "{}")
            }
            Some(_) => page(
                "text/html; charset=utf-8",
                "<!doctype html><title>A walk</title><body><script src=\"/walk/script\"></script>",
            ),
            None if *self.away.lock().unwrap() => return None,
            None if path == "/v1/news" => {
                self.lines.fetch_add(1, Ordering::SeqCst);
                let _ = self.pass_on(&mark, stream.get_ref(), &mut out);
                self.lines.fetch_sub(1, Ordering::SeqCst);
                return None;
            }
            None => {
                let who = format!("Cookie: {}\r\nAccept: {accept}\r\n", self.cookie.lock().unwrap());
                let answer = self.pass(method, path, &who, &kind, &body)?;
                if ACTS.contains(&path) {
                    thread::sleep(SLOW);
                }
                answer
            }
        };
        let mut head = answer.head;
        write!(head, "Content-Length: {}\r\nConnection: close\r\n\r\n", answer.body.len()).ok()?;
        out.write_all(head.as_bytes()).ok()?;
        out.write_all(&answer.body).ok()
    }

    /// Passes an open line on as it comes, until one of the two ends it or the line is cut.
    fn pass_on(&self, mark: &str, browser: &TcpStream, out: &mut TcpStream) -> Option<()> {
        let to = self.upstream.lock().unwrap().clone();
        let mut server = TcpStream::connect(&to).ok()?;
        let cookie = self.cookie.lock().unwrap().clone();
        let mark = if mark.is_empty() { String::new() } else { format!("Last-Event-ID: {mark}\r\n") };
        write!(
            server,
            "GET /v1/news HTTP/1.1\r\nHost: {to}\r\nConnection: close\r\nCookie: {cookie}\r\n{mark}\r\n"
        )
        .ok()?;
        server.set_read_timeout(Some(Duration::from_millis(30))).ok()?;
        browser.set_read_timeout(Some(Duration::from_millis(1))).ok()?;
        let mut part = [0; 4096];
        loop {
            // The browser says nothing more here, so this only shows whether it is still there.
            if *self.away.lock().unwrap() || browser.peek(&mut [0]).is_ok_and(|size| size == 0) {
                return None;
            }
            match server.read(&mut part) {
                Ok(0) => return None,
                Ok(_) if *self.held.lock().unwrap() => {}
                Ok(size) => out.write_all(&part[..size]).ok()?,
                Err(why) if matches!(why.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                Err(_) => return None,
            }
        }
    }

    /// Does what the walk asks for.
    fn act(&self, what: &str, given: &Value) {
        match what {
            "/set" => {
                if let Some(who) = given["who"].as_str() {
                    self.sign_in(who);
                }
                if let Some(away) = given["away"].as_bool() {
                    *self.away.lock().unwrap() = away;
                }
                if let Some(held) = given["held"].as_bool() {
                    *self.held.lock().unwrap() = held;
                }
            }
            "/restart" => {
                let mut server = self.server.lock().unwrap();
                // Two servers never run on one folder.
                server.take();
                let again = self.folder.as_ref().unwrap().serve();
                again.address.clone_into(&mut self.upstream.lock().unwrap());
                *server = Some(again);
            }
            "/press" => self.browser.lock().unwrap().as_mut().unwrap().key(given["key"].as_str().unwrap()),
            "/say" => self.say.lock().unwrap().send(given.clone()).unwrap_or_default(),
            other => {
                let failed = json!({"failed": format!("the door knows no {other}")});
                self.say.lock().unwrap().send(failed).unwrap_or_default();
            }
        }
    }

    /// Passes a request on as if it came to the server itself.
    fn pass(&self, method: &str, path: &str, who: &str, kind: &str, body: &[u8]) -> Option<Answer> {
        let to = self.upstream.lock().unwrap().clone();
        let mut stream = TcpStream::connect(&to).ok()?;
        stream.set_read_timeout(Some(WAIT)).ok()?;
        let origin =
            if who.starts_with("Cookie") { format!("Origin: http://{to}\r\n") } else { String::new() };
        let kind = if kind.is_empty() { String::new() } else { format!("Content-Type: {kind}\r\n") };
        write!(
            stream,
            "{method} {path} HTTP/1.1\r\nHost: {to}\r\nConnection: close\r\n{who}{origin}{kind}Content-Length: {}\r\n\r\n",
            body.len()
        )
        .ok()?;
        stream.write_all(body).ok()?;
        let mut answer = Answer::read(stream, method == "HEAD")?;
        // As a browser does. Several spaces are one cookie, and one more space gives a new one.
        if let Some(cookie) = answer.header("set-cookie").filter(|_| who.starts_with("Cookie")) {
            cookie.split(';').next()?.clone_into(&mut self.cookie.lock().unwrap());
        }
        // The walk looks at the page in a frame, which the server forbids to everyone.
        let ours = ["content-length", "connection", "transfer-encoding", "set-cookie", "x-frame-options"];
        let lines = answer.head.lines().filter(|line| {
            let name = line.split(':').next().unwrap_or_default().to_ascii_lowercase();
            !ours.contains(&name.as_str())
        });
        answer.head = lines
            .map(|line| line.replace("frame-ancestors 'none'", "frame-ancestors 'self'") + "\r\n")
            .collect();
        Some(answer)
    }
}

fn page(kind: &str, text: &str) -> Answer {
    let head = format!("HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nCache-Control: no-store\r\n");
    Answer { status: 200, head, body: text.as_bytes().to_vec() }
}

/// A walk that is over, or that failed, leaves nothing on this computer. What waits for a window of a journey is ended
/// together with its folder.
#[test]
fn a_door_that_is_closed_leaves_nothing() {
    let (say, _hear) = std::sync::mpsc::channel();
    let door = Door::open(say.clone());
    let team = door.folder().path.clone();
    assert!(team.exists());
    drop(door);
    assert!(!team.exists(), "the folder of the server is left");

    let door = Door::journey(say);
    let company = door.room.journey.as_ref().unwrap().lock().unwrap().company();
    assert!(company.exists());
    drop(door);
    assert!(!company.exists(), "the folder of the company is left");
}
