//! The shell's own way to the server: plain HTTP on this computer, signed in as the window is.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde_json::Value;

use crate::Done;

/// What came back.
pub struct Said {
    pub status: u16,
    pub cookie: Option<String>,
    pub to: Option<String>,
    body: String,
}

/// Asks the server on this port. With 1.0, the answer comes whole and in one piece.
fn ask(port: u16, start: &str, cookie: Option<&str>, kind: &str, body: &str, wait: u64) -> Done<Said> {
    let mut line = TcpStream::connect(("127.0.0.1", port))?;
    line.set_read_timeout(Some(Duration::from_secs(wait + 10)))?;
    let cookie = cookie.map(|cookie| format!("Cookie: {cookie}\r\n")).unwrap_or_default();
    write!(
        line,
        "{start} HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://127.0.0.1:{port}\r\n{cookie}Content-Type: \
         {kind}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )?;
    let mut all = Vec::new();
    line.read_to_end(&mut all)?;
    read(&String::from_utf8_lossy(&all)).ok_or_else(|| "the server gave no answer".into())
}

fn read(all: &str) -> Option<Said> {
    let (head, body) = all.split_once("\r\n\r\n")?;
    let status = head.split(' ').nth(1)?.parse().ok()?;
    let named = |wanted: &str| {
        head.lines().skip(1).find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case(wanted).then(|| value.trim().to_owned())
        })
    };
    Some(Said { status, cookie: named("set-cookie"), to: named("location"), body: body.to_owned() })
}

/// Signs in with a code. The answer has the cookie and the place to go to.
pub fn sign_in(port: u16, code: &str) -> Done<(String, String)> {
    let said =
        ask(port, "POST /sign-in", None, "application/x-www-form-urlencoded", &format!("window={code}"), 0)?;
    match (said.cookie, said.to) {
        (Some(cookie), Some(to)) => Ok((cookie, to)),
        _ => Err("the server did not let the window in".into()),
    }
}

/// Makes the first space of a new server, as the link does. The name and the title come from the app, so that
/// nobody has to write them on a page. The link and its code stay on this computer.
pub fn make_first_space(port: u16, link: &str, name: &str, space: &str) -> Done<()> {
    let code = link.split_once("/begin#").ok_or("the link to begin is not here")?.1;
    let code = code.split(|c: char| c.is_whitespace() || c == '&').next().unwrap_or_default();
    if code.is_empty() {
        return Err("the link to begin has no code".into());
    }
    let body = format!("code={}&name={}&space={}", encode(code), encode(name), encode(space));
    let said = ask(port, "POST /begin", None, "application/x-www-form-urlencoded", &body, 30)?;
    // The server signs this window in and sends it to Home.
    if said.status != 303 {
        return Err(format!("the first space could not be made: the server said {}.", said.status).into());
    }
    Ok(())
}

/// A part of a form, with every byte that is not plain escaped.
fn encode(text: &str) -> String {
    let is_plain = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte);
    text.bytes()
        .map(|byte| if is_plain(byte) { char::from(byte).to_string() } else { format!("%{byte:02X}") })
        .collect()
}

/// Keeps a login of its own, so that nothing is asked of the window.
#[derive(Default)]
pub struct Line(Mutex<Option<(u16, String)>>);

impl Line {
    /// Asks and gives the answer. If the login is not good any more, a new one is made once.
    pub fn ask(
        &self,
        port: u16,
        start: &str,
        body: &str,
        wait: u64,
        code: impl Fn() -> Done<String>,
    ) -> Done<Value> {
        for _ in 0..2 {
            let known = self.0.lock().unwrap_or_else(PoisonError::into_inner).clone();
            let cookie = match known {
                Some((of, cookie)) if of == port => cookie,
                _ => {
                    let (cookie, _) = sign_in(port, &code()?)?;
                    let cookie = cookie.split(';').next().unwrap_or_default().to_owned();
                    *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some((port, cookie.clone()));
                    cookie
                }
            };
            let said = ask(port, start, Some(&cookie), "application/json", body, wait)?;
            match said.status {
                200 => return Ok(serde_json::from_str(&said.body)?),
                401 => *self.0.lock().unwrap_or_else(PoisonError::into_inner) = None,
                status => return Err(format!("{start} gave {status}").into()),
            }
        }
        Err("the login did not hold".into())
    }

    /// Forgets the login, because more spaces may have come.
    pub fn forget(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

#[cfg(test)]
mod tests {
    use super::read;

    #[test]
    fn an_answer_is_read_whole() {
        let said =
            read("HTTP/1.0 303 See Other\r\nLocation: /today\r\nset-cookie: a=b; Path=/\r\n\r\nx\r\n\r\ny")
                .unwrap();
        assert_eq!(
            (said.status, said.to.as_deref(), said.cookie.as_deref()),
            (303, Some("/today"), Some("a=b; Path=/"))
        );
        assert_eq!(said.body, "x\r\n\r\ny");
        assert!(read("").is_none() && read("HTTP/1.0 200 OK\r\n").is_none());
    }
}
