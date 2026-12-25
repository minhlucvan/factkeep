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
    /// The app answers it, and it does not know the secret.
    Stranger,
    /// The app works on its answer for the person, or sends it.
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

    /// Answers requests until [`Self::stop`]. `knows` says whether a request has a secret of the app. `refuse` turns a status and a problem into an answer.
    pub fn serve(
        &self,
        knows: impl Fn(&Request) -> bool + Sync,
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
                let (knows, answer, refuse) = (&knows, &answer, &refuse);
                let work = move || {
                    let handled =
                        catch_unwind(AssertUnwindSafe(|| self.handle(&stream, knows, answer, refuse)));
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

    /// Makes room for a new connection, or says that there is none. The oldest one that has not shown the secret
    /// goes first: it is most likely a program that says nothing, or that does not read. An answer to the person never
    /// goes.
    fn admit(&self, stream: &Arc<TcpStream>) -> bool {
        let mut open = self.open();
        if open.len() >= CONNECTIONS {
            let first = |wanted: &[Phase]| open.iter().position(|(_, phase)| wanted.contains(phase));
            let goes = first(&[Phase::Silent, Phase::Stranger]).or_else(|| first(&[Phase::Answered]));
            let Some(goes) = goes else { return false };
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
        knows: impl Fn(&Request) -> bool,
        answer: impl Fn(&Request) -> Response,
        refuse: impl Fn(u16, &str) -> Response,
    ) {
        let received = receive(stream);
        let known = received.as_ref().is_ok_and(|request| request.as_ref().is_some_and(&knows));
        if !self.reached(stream, if known { Phase::Answering } else { Phase::Stranger }) {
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

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;
    use std::sync::mpsc::channel;

    use super::*;

    fn ask(address: SocketAddr, path: &str) -> TcpStream {
        let mut stream = TcpStream::connect(address).unwrap();
        stream.write_all(format!("GET {path} HTTP/1.1\r\n\r\n").as_bytes()).unwrap();
        stream.set_read_timeout(Some(PATIENCE / 5)).unwrap();
        stream
    }

    fn status(mut stream: TcpStream) -> String {
        let mut answer = String::new();
        let _ = stream.read_to_string(&mut answer);
        answer.lines().next().unwrap_or_default().to_owned()
    }

    fn wait(until: impl Fn() -> bool) {
        let started = Instant::now();
        while !until() {
            assert!(started.elapsed() < PATIENCE / 2, "this never happened");
            thread::sleep(Duration::from_millis(2));
        }
    }

    /// Also when the test fails, or it would never end.
    struct Stop<'a>(&'a Listener);

    impl Drop for Stop<'_> {
        fn drop(&mut self) {
            self.0.stop();
        }
    }

    /// Scenario: review-app: Programs do not take their answers
    #[test]
    fn who_does_not_know_the_secret_makes_room() {
        let listener = Listener::new(SocketAddr::from(([127, 0, 0, 1], 0))).unwrap();
        let address = listener.address().unwrap();
        let (strangers, held) = (AtomicUsize::new(0), AtomicBool::new(false));
        let (release, released) = channel::<()>();
        let released = Mutex::new(released);
        let response = |status, size| Response { status, headers: Vec::new(), body: vec![b'x'; size] };
        let answer = |request: &Request| match request.url.as_str() {
            "/person" => response(200, 1),
            "/slow" => {
                held.store(true, Ordering::SeqCst);
                let _ = released.lock().unwrap().recv_timeout(PATIENCE);
                response(200, 1)
            }
            _ => {
                strangers.fetch_add(1, Ordering::SeqCst);
                // More than a system takes in for a program that does not read.
                response(200, 32 << 20)
            }
        };
        thread::scope(|scope| {
            scope.spawn(|| {
                listener.serve(|request| request.url != "/stranger", answer, |status, _| response(status, 0));
            });
            let _stop = Stop(&listener);
            let slow = ask(address, "/slow");
            wait(|| held.load(Ordering::SeqCst));
            let mut unread = Vec::new();
            for count in 1..=2 * CONNECTIONS {
                unread.push(ask(address, "/stranger"));
                if count < CONNECTIONS {
                    wait(|| strangers.load(Ordering::SeqCst) == count);
                }
            }
            let person = status(ask(address, "/person"));
            release.send(()).unwrap();
            let slow = status(slow);
            assert_eq!((person.as_str(), slow.as_str()), ("HTTP/1.1 200 OK", "HTTP/1.1 200 OK"));
        });
    }
}
