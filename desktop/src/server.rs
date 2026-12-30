//! The server that the app starts, as a program of its own.

use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Duration;

type Done<T> = Result<T, Box<dyn Error>>;

pub struct Server {
    child: Child,
    port: u16,
    key: String,
}

impl Server {
    /// Starts it on the folder, and makes a space there if it is new. The port stays the same after the first start.
    pub fn start(program: &Path, data: &Path) -> Done<Self> {
        let folder = data.join("server");
        let key = if folder.exists() { fs::read_to_string(data.join("key"))? } else { begin(program, data)? };
        let known = fs::read_to_string(data.join("port")).unwrap_or_else(|_| "0".into());
        let mut child = Command::new(program)
            .args(["server", "run"])
            .arg(&folder)
            .args(["--listen", &format!("127.0.0.1:{known}")])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut said = BufReader::new(child.stderr.take().ok_or("the server cannot be heard")?).lines();
        let mut before = String::new();
        let port = loop {
            let Some(line) = said.next().transpose()? else {
                child.wait()?;
                return Err(format!("the server ended: {before}").into());
            };
            if let Some((_, port)) = line.split_once("listening on http://127.0.0.1:") {
                break port.trim().parse::<u16>()?;
            }
            before = line;
        };
        // It writes a line for each request, and would stand still if nobody read them.
        thread::spawn(move || said.map_while(Result::ok).for_each(drop));
        fs::write(data.join("port"), port.to_string())?;
        Ok(Self { child, port, key })
    }

    pub fn address(&self) -> String {
        format!("http://127.0.0.1:{}/", self.port)
    }

    /// Signs in as a browser does, and gives the cookie. No page ever has the key.
    pub fn sign_in(&self) -> Done<String> {
        let (port, body) = (self.port, format!("key={}", self.key));
        let mut line = TcpStream::connect(("127.0.0.1", port))?;
        line.set_read_timeout(Some(Duration::from_secs(10)))?;
        write!(
            line,
            "POST /sign-in HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://127.0.0.1:{port}\r\nContent-Type: \
             application/x-www-form-urlencoded\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )?;
        let mut said = String::new();
        line.read_to_string(&mut said)?;
        let cookie = said.lines().take_while(|line| !line.is_empty()).find_map(|line| {
            let (name, value) = line.split_once(": ")?;
            name.eq_ignore_ascii_case("set-cookie").then_some(value)
        });
        // Without a domain, the engine would not know whose it is.
        Ok(format!("{}; Domain=127.0.0.1", cookie.ok_or("the server did not let the window in")?))
    }
}

impl Drop for Server {
    /// Asks it to stop, so that it finishes what it writes.
    fn drop(&mut self) {
        let asked = Command::new("/bin/kill").args(["-TERM", &self.child.id().to_string()]).status();
        if !asked.is_ok_and(|status| status.success()) {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

/// Makes the folder, a space and a key for this person.
///
/// Not a precedent: the key lies in a file beside the server, because a server gives no link for a space that exists.
/// Task 2.1 of the change makes that link, and then this goes.
fn begin(program: &Path, data: &Path) -> Done<String> {
    let folder = data.join("server");
    fs::create_dir_all(data)?;
    let run = |args: &[&str]| -> Done<String> {
        let done = Command::new(program).arg("server").args(args).output()?;
        if !done.status.success() {
            return Err(String::from_utf8_lossy(&done.stderr).into_owned().into());
        }
        Ok(String::from_utf8(done.stdout)?)
    };
    let place = folder.to_str().ok_or("the path of the folder is no text")?;
    run(&["init", place])?;
    run(&["workspace", "add", "home", "--dir", place])?;
    let said = run(&[
        "key",
        "add",
        "--workspace",
        "home",
        "--name",
        "people/me",
        "--role",
        "manage",
        "--dir",
        place,
    ])?;
    let key = said
        .split(|letter: char| letter.is_whitespace() || letter == '`')
        .find(|word| word.starts_with("fk_"));
    let key = key.ok_or("the server gave no key")?.to_owned();
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(data.join("key"))?
        .write_all(key.as_bytes())?;
    Ok(key)
}
