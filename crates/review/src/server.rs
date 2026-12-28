//! The app's own small server: who may ask on this computer.

use factkeep_contract::{Key, Store};
use pollster::block_on;

use crate::api::{Answer, Asked, JSON};
use crate::desk::{Desk, Refusal};
use crate::http::{Listener, Request, Response};

const PAGE: &str = include_str!("../page/index.html");

pub struct Door {
    /// Such as `127.0.0.1:4517`.
    pub address: String,
    pub secret: String,
}

/// Answers requests until the listener is told to stop.
pub fn serve<S: Store>(listener: &Listener, door: &Door, desk: &Desk<S>) {
    let refuse = |status, problem: &str| response(Refusal::new(status, problem).into());
    listener.serve(
        |request| knows(request, door, desk),
        |request| response(answer(request, door, desk).unwrap_or_else(Answer::from)),
        refuse,
    );
}

fn response(answer: Answer) -> Response {
    Response { status: answer.status, headers: answer.headers(), body: answer.body }
}

/// The value of a header that may be sent once.
fn header<'a>(request: &'a Request, wanted: &'static str) -> Result<Option<&'a str>, Refusal> {
    let mut found = request.headers.iter().filter(|(name, _)| name.eq_ignore_ascii_case(wanted));
    let first = found.next().map(|(_, value)| value.as_str());
    if found.next().is_some() {
        Err(Refusal::new(403, format!("{wanted} was sent twice")))
    } else {
        Ok(first)
    }
}

fn has_secret(request: &Request, door: &Door) -> Result<bool, Refusal> {
    let secret = header(request, "Authorization")?.and_then(|value| value.strip_prefix("Bearer "));
    Ok(secret.is_some_and(|secret| same(secret, &door.secret)))
}

/// Whether this comes from the page of the person. The address of an open frame is a secret too.
fn knows<S: Store>(request: &Request, door: &Door, desk: &Desk<S>) -> bool {
    has_secret(request, door).unwrap_or(false)
        || request.url.strip_prefix("/frame/").is_some_and(|ticket| desk.framed(ticket).is_some())
}

fn answer<S: Store>(request: &Request, door: &Door, desk: &Desk<S>) -> Result<Answer, Refusal> {
    let own = format!("http://{}", door.address);
    // A website can point its own name at this computer. Then the host is that name.
    if header(request, "Host")? != Some(&door.address) {
        return Err(Refusal::new(403, format!("this app answers only at {own}")));
    }
    let post = match request.method.as_str() {
        "GET" => false,
        "POST" => true,
        _ => return Err(Refusal::new(405, "this app reads and writes with GET and POST only")),
    };
    let (path, query) = request.url.split_once('?').unwrap_or((&request.url, ""));
    if !post {
        match path {
            "/" => return Ok(Answer::page(PAGE)),
            _ if path.strip_prefix("/w/").is_some_and(|key| Key::parse(key).is_ok()) => {
                return Ok(Answer::page(PAGE));
            }
            _ => {
                if let Some(part) = Answer::part(path) {
                    return Ok(part);
                }
            }
        }
    }

    let elsewhere = || Refusal::new(403, "this request came from another website");
    if header(request, "Origin")?.map_or(post, |origin| origin != own) {
        return Err(elsewhere());
    }
    if header(request, "Sec-Fetch-Site")?.is_some_and(|site| site != "same-origin") {
        return Err(elsewhere());
    }
    // A frame cannot send the secret. Its own address is one.
    let framed = !post && path.starts_with("/frame/");
    if !framed && !has_secret(request, door)? {
        return Err(Refusal::new(
            401,
            "open the link that `factkeep review` printed. Each start has a new one",
        ));
    }

    if post && header(request, "Content-Type")? != Some(JSON) {
        return Err(Refusal::new(415, "send JSON"));
    }
    Ok(block_on(desk.answer(Asked { post, path, query, body: &request.body })))
}

/// Compares in the same time wherever the texts differ, so that timing tells nothing.
fn same(one: &str, two: &str) -> bool {
    let differs = one.bytes().zip(two.bytes()).fold(0, |differs, (one, two)| differs | (one ^ two));
    one.len() == two.len() && std::hint::black_box(differs) == 0
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Version;
    use factkeep_store_memory::MemoryStore;

    use super::*;
    use crate::desk::Room;
    use crate::files::Files;
    use crate::seal::{Seal, Trust};

    /// Scenario: review-app: Programs do not take their answers
    #[test]
    fn only_the_secret_or_an_open_frame_is_known() {
        let folder = tempfile::tempdir().unwrap();
        let seal = Seal::open(&folder.path().join("seal"), "test".into()).unwrap();
        let store = MemoryStore::new(std::sync::Arc::new(crate::desk::now)).into();
        let room = Room::new(Trust::Seal(seal), 0, Files::folder(None), |_, _| Err(String::new()));
        let desk = Desk::new(store, "Mai".into(), std::sync::Arc::new(room));
        let door = Door { address: "127.0.0.1:1".into(), secret: "right".into() };
        let ticket = desk.ticket((Key::parse("page").unwrap(), Version(1), None)).unwrap();
        for (url, secret, expected) in [
            ("/api/home", Some("Bearer right"), true),
            ("/api/home", Some("Bearer wrong"), false),
            ("/app.js", None, false),
            (&*format!("/frame/{ticket}"), None, true),
            ("/frame/guessed", None, false),
        ] {
            let headers = secret.map(|secret| ("Authorization".to_owned(), secret.to_owned()));
            let headers = headers.into_iter().collect();
            let request = Request { method: "GET".into(), url: url.into(), headers, body: Vec::new() };
            assert_eq!(knows(&request, &door, &desk), expected, "{url}");
        }
    }
}
