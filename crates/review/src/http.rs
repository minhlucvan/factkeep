//! The small part of HTTP that one page on this computer needs: one request and one answer on each connection.
//!
//! Any program on the computer can connect, so nothing here may wait for ever, grow without a limit or end the app.

use std::collections::VecDeque;
use std::io::{self, Read as _, Write as _};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// The longest request line and headers.
const HEAD: usize = 16 << 10;
/// The longest body. A comment has at most 10,000 characters, so nothing the page sends is longer.
const BODY: usize = 100_000;
/// How long a request may take to arrive, and how long one part of an answer may wait to be taken.
const PATIENCE: Duration = Duration::from_secs(10);
/// How many connections are open at once. Below the 256 files that some systems allow a program.
const CONNECTIONS: usize = 64;

pub struct Request {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

pub struct Response {
    pub status: u16,
    pub headers: Vec<(&'static str, &'static str)>,
    pub body: Vec<u8>,
}

pub struct Listener {
    listener: TcpListener,
    stopped: AtomicBool,
    /// Every open connection, the oldest first.
    open: Mutex<VecDeque<(Arc<TcpStream>, Phase)>>,
}

/// How far a connection has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    /// Its request has not arrived in full.
    Silent,
    /// The app works on its answer, or sends it.
    Answering,
    /// It was answered, and only has to close.
    Answered,
}

impl Listener {
    pub fn new(address: SocketAddr) -> io::Result<Self> {
        let listener = TcpListener::bind(address)?;
        Ok(Self { listener, stopped: AtomicBool::new(false), open: Mutex::default() })
    }

    pub fn address(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Answers requests until [`Self::stop`]. `refuse` turns a status and a problem into an answer.
    pub fn serve(
        &self,
        answer: impl Fn(&Request) -> Response + Sync,
        refuse: impl Fn(u16, &str) -> Response + Sync,
    ) {
        thread::scope(|scope| {
            loop {
                let stream = match self.listener.accept() {
                    Ok((stream, _)) => Arc::new(stream),
                    // Too many open files, or a connection that is gone already. Neither may end the app.
                    Err(_) => {
                        thread::sleep(Duration::from_millis(20));
                        continue;
                    }
                };
                if self.stopped.load(Ordering::SeqCst) {
                    break;
                }
                if !self.admit(&stream) {
                    let _ = stream.shutdown(Shutdown::Both);
                    continue;
                }
                let kept = Arc::clone(&stream);
                let (answer, refuse) = (&answer, &refuse);
                let work = move || {
                    let handled = catch_unwind(AssertUnwindSafe(|| self.handle(&stream, answer, refuse)));
                    if handled.is_err() {
                        let broken = "the app failed on this request. This is a fault in Factkeep";
                        let _ = send(&stream, &refuse(500, broken));
                    }
                    self.close(&stream);
                };
                // With no thread to spare the connection closes, and the next one is tried again.
                if thread::Builder::new().spawn_scoped(scope, work).is_err() {
                    self.close(&kept);
                }
            }
            self.open().iter().for_each(|(stream, _)| drop(stream.shutdown(Shutdown::Both)));
        });
    }

    /// Ends [`Self::serve`].
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        // Wakes the thread that waits for a connection.
        let _ = self.address().and_then(TcpStream::connect);
    }

    /// Makes room for a new connection, or says that there is none. The oldest one that has not sent its request goes
    /// first: it is most likely a program that says nothing. One that is being answered never goes.
    fn admit(&self, stream: &Arc<TcpStream>) -> bool {
        let mut open = self.open();
        if open.len() >= CONNECTIONS {
            let first = |wanted| open.iter().position(|(_, phase)| *phase == wanted);
            let Some(goes) = first(Phase::Silent).or_else(|| first(Phase::Answered)) else { return false };
            if let Some((goes, _)) = open.remove(goes) {
                let _ = goes.shutdown(Shutdown::Both);
            }
        }
        open.push_back((Arc::clone(stream), Phase::Silent));
        true
    }

    /// Notes how far a connection has come. `false` means that it had to go before.
    fn reached(&self, stream: &Arc<TcpStream>, phase: Phase) -> bool {
        let mut open = self.open();
        let found = open.iter_mut().find(|(open, _)| Arc::ptr_eq(open, stream));
        found.map(|(_, now)| *now = phase).is_some()
    }

    fn close(&self, stream: &Arc<TcpStream>) {
        let _ = stream.shutdown(Shutdown::Both);
        self.open().retain(|(open, _)| !Arc::ptr_eq(open, stream));
    }

    fn open(&self) -> std::sync::MutexGuard<'_, VecDeque<(Arc<TcpStream>, Phase)>> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn handle(
        &self,
        stream: &Arc<TcpStream>,
        answer: impl Fn(&Request) -> Response,
        refuse: impl Fn(u16, &str) -> Response,
    ) {
        let received = receive(stream);
        if !self.reached(stream, Phase::Answering) {
            return;
        }
        let answer = match received {
            Ok(Some(request)) => answer(&request),
            Ok(None) => return,
            Err((status, problem)) => refuse(status, problem),
        };
        let sent = send(stream, &answer);
        self.reached(stream, Phase::Answered);
        if sent.is_ok() {
            // Closing with words unread would throw the answer away, so take what is still on its way, for a moment.
            let _ = stream.shutdown(Shutdown::Write);
            let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
            let _ = io::copy(&mut stream.as_ref().take(1 << 20), &mut io::sink());
        }
    }
}

type Broken = (u16, &'static str);

/// Reads one request. `None` means that the other side left or took too long.
fn receive(mut stream: &TcpStream) -> Result<Option<Request>, Broken> {
    let deadline = Instant::now() + PATIENCE;
    let mut read = Vec::new();
    let mut more = |read: &mut Vec<u8>| {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() || stream.set_read_timeout(Some(left)).is_err() {
            return false;
        }
        let mut part = [0; 8 << 10];
        let count = stream.read(&mut part).unwrap_or_default();
        read.extend_from_slice(&part[..count]);
        count > 0
    };
    let end = loop {
        if let Some(end) = read.windows(4).position(|part| part == b"\r\n\r\n") {
            break end;
        }
        if read.len() > HEAD {
            return Err((431, "the headers of this request are too long"));
        }
        if !more(&mut read) {
            return Ok(None);
        }
    };
    let mut body = read.split_off(end + 4);
    let (mut request, length) = head(&read[..end])?;
    while body.len() < length {
        if !more(&mut body) {
            return Ok(None);
        }
    }
    body.truncate(length);
    request.body = body;
    Ok(Some(request))
}

/// Reads the request line and the headers, and how long the body is. Anything unusual is refused, not guessed at.
fn head(head: &[u8]) -> Result<(Request, usize), Broken> {
    let bad = || (400, "this is not a request that the app understands");
    let text = std::str::from_utf8(head).ok().filter(|text| text.is_ascii()).ok_or_else(bad)?;
    let mut lines = text.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split(' ');
    let (Some(method), Some(url), Some("HTTP/1.1"), None) =
        (first.next(), first.next(), first.next(), first.next())
    else {
        return Err(bad());
    };
    if !url.starts_with('/') {
        return Err(bad());
    }
    let mut headers = Vec::new();
    for line in lines {
        let (name, value) = line.split_once(':').ok_or_else(bad)?;
        let sound = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
        if name.is_empty() || !name.chars().all(sound) || value.contains(['\r', '\n', '\0']) {
            return Err(bad());
        }
        headers.push((name.to_owned(), value.trim().to_owned()));
    }
    let of = |wanted: &'static str| {
        headers.iter().filter(move |(name, _)| name.eq_ignore_ascii_case(wanted)).map(|(_, value)| value)
    };
    if of("Transfer-Encoding").next().is_some() || of("Content-Length").count() > 1 {
        return Err((400, "say how long the request is, once, with Content-Length"));
    }
    let length = match of("Content-Length").next() {
        None => 0,
        Some(text) if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) => return Err(bad()),
        // A number too long to read is also too long to save.
        Some(text) => {
            text.parse().ok().filter(|length| *length <= BODY).ok_or((413, "this is too long to save"))?
        }
    };
    Ok((Request { method: method.into(), url: url.into(), headers, body: Vec::new() }, length))
}

fn send(mut stream: &TcpStream, answer: &Response) -> io::Result<()> {
    stream.set_write_timeout(Some(PATIENCE))?;
    let mut head = format!(
        "HTTP/1.1 {} {}\r\nConnection: close\r\nContent-Length: {}\r\n",
        answer.status,
        if answer.status == 200 { "OK" } else { "Refused" },
        answer.body.len()
    );
    for (name, value) in &answer.headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    stream.write_all(format!("{head}\r\n").as_bytes())?;
    stream.write_all(&answer.body)
}
