//! Servers for the tests: the real one, and a small one that does what a test says.

#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]
#![allow(dead_code, reason = "each test file uses a part")]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use factkeep_contract::{Clock, Key};
use factkeep_server::{Folder, Options, Role};
use factkeep_store_remote::Client;
use tempfile::TempDir;

/// Starts the real server in this process and gives a client with a key for this role.
pub fn real(clock: Clock, role: Role) -> (Client, TempDir) {
    let place = tempfile::tempdir().unwrap();
    let folder = Folder::init(&place.path().join("team"), clock).unwrap();
    folder.add_workspace("acme").unwrap();
    let (_, key) = folder.add_key("acme", &Key::parse("people/ana").unwrap(), role, None).unwrap();
    let listen = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let options = Options {
        listen,
        behind_tls_proxy: false,
        most_file: 1024 * 1024,
        begin: false,
        no_scripts: false,
        no_scripts_in: Vec::new(),
    };
    // It ends with the tests.
    thread::spawn(move || factkeep_server::run(folder, options));
    for _ in 0..200 {
        if TcpStream::connect(listen).is_ok() {
            return (client(&format!("http://{listen}"), &key), place);
        }
        thread::sleep(Duration::from_millis(20));
    }
    panic!("the server did not start");
}

pub fn client(address: &str, key: &str) -> Client {
    Client::new(address, key, "run-1", None).unwrap()
}

/// What a small server was asked.
pub struct Asked {
    pub line: String,
    pub headers: String,
    pub body: Vec<u8>,
}

/// Answers each request with the text that `answer` gives for it: a status, any headers, and a body.
pub fn small(answer: impl Fn(Asked) -> (String, Vec<u8>) + Send + Sync + 'static) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let answer = Arc::new(answer);
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let answer = Arc::clone(&answer);
            thread::spawn(move || one(stream, &*answer));
        }
    });
    address
}

fn one(mut stream: TcpStream, answer: &dyn Fn(Asked) -> (String, Vec<u8>)) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let (mut line, mut headers) = (String::new(), String::new());
    reader.read_line(&mut line).unwrap();
    while !headers.ends_with("\r\n\r\n") {
        if reader.read_line(&mut headers).unwrap_or(0) == 0 || headers == "\r\n" {
            break;
        }
    }
    let size = headers.to_ascii_lowercase();
    let size = size.lines().find_map(|line| line.strip_prefix("content-length: "));
    let mut body = vec![0; size.map_or(0, |size| size.trim().parse().unwrap())];
    if reader.read_exact(&mut body).is_err() {
        return;
    }
    let (head, body) = answer(Asked { line, headers, body });
    if head.is_empty() {
        return;
    }
    write!(stream, "HTTP/1.1 {head}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", body.len()).unwrap();
    stream.write_all(&body).ok();
}
