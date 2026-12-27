//! The line that stays open, as server-sent events.
//!
//! Each event is made when there is room for it, so a reader who takes nothing costs no memory and holds up nobody.

use std::collections::HashMap;
use std::convert::Infallible;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll};
use std::time::Duration;

use axum::body::{Body, Bytes};
use axum::extract::{Request, State};
use axum::http::HeaderValue;
use axum::http::header::{CONTENT_TYPE, HeaderName};
use axum::response::Response;
use hyper::body::Frame;
use tokio::sync::mpsc;
use tokio::time::Instant;

use crate::Server;
use crate::caller::{self, LogName};
use crate::door::Guest;
use crate::keys::{KeyLine, random};
use crate::news::{Event, Listener};
use crate::page::Browser;
use crate::refused::Refused;
use crate::routes::in_time;

/// How many lines one login has. A browser needs one for all its tabs.
const MOST: usize = 8;
/// A line says something at least this often, so that a browser notices when a network holds it back.
const BEAT: Duration = Duration::from_secs(8);

/// How many lines each login has open.
#[derive(Default)]
pub(crate) struct Lines(Mutex<HashMap<String, usize>>);

/// The place of one line. It is free again when this goes away.
struct Place {
    server: Arc<Server>,
    login: String,
}

impl Place {
    fn take(server: &Arc<Server>, login: String) -> Result<Self, Refused> {
        let mut open = server.lines.0.lock().unwrap_or_else(PoisonError::into_inner);
        let lines = open.entry(login.clone()).or_default();
        if *lines >= MOST {
            return Err(Refused::busy(
                "this login has 8 lines open already: close one, or ask with POST /v1/ask/news",
            ));
        }
        *lines += 1;
        Ok(Self { server: Arc::clone(server), login })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut open = self.server.lines.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(lines) = open.get_mut(&self.login) {
            *lines -= 1;
            if *lines == 0 {
                open.remove(&self.login);
            }
        }
    }
}

/// What a line says, as it comes.
struct Said(mpsc::Receiver<Bytes>);

impl hyper::body::Body for Said {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        self.0.poll_recv(cx).map(|said| said.map(|said| Ok(Frame::data(said))))
    }
}

pub(crate) async fn open(State(server): State<Arc<Server>>, request: Request) -> Result<Response, Refused> {
    let (parts, _) = request.into_parts();
    let (lines, browser) = caller::listening(&server, &parts).await?;
    let name = match (&lines[..], browser) {
        ([line], None) => format!("{} {}", line.workspace, line.name),
        (lines, _) => format!("a browser with {} spaces", lines.len()),
    };
    let login = browser.map_or_else(|| lines[0].id.clone(), |browser| format!("browser {}", browser.number));
    let place = Place::take(&server, login)?;
    let mark = parts.headers.get("last-event-id").and_then(|mark| mark.to_str().ok());
    let (listener, events) = Listener::begin(&server, &lines, browser, mark).await?;
    let first = [listener.hello()].into_iter().chain(events).collect();
    let (says, said) = mpsc::channel(1);
    let guest = parts.extensions.get::<Guest>().cloned();
    tokio::spawn(async move {
        let _place = place;
        tell(&server, listener, first, &says, guest).await;
    });
    let mut response = Response::new(Body::new(Said(said)));
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("text/event-stream"));
    // A proxy that collects an answer first would hold back every event.
    headers.insert(HeaderName::from_static("x-accel-buffering"), HeaderValue::from_static("no"));
    response.extensions_mut().insert(LogName(name));
    Ok(response)
}

/// Tells until the login or the server ends, or nobody listens any more.
async fn tell(
    server: &Arc<Server>,
    mut listener: Listener,
    first: Vec<Event>,
    says: &mpsc::Sender<Bytes>,
    guest: Option<Guest>,
) {
    let mut stop = server.stop.subscribe();
    let mut events = first;
    let mut beat = Instant::now() + BEAT;
    loop {
        let room = tokio::select! {
            room = says.reserve() => match room {
                Ok(room) => room,
                Err(_) => return,
            },
            _ = stop.wait_for(|stop| *stop) => {
                // It takes nothing, so it would hold up the end.
                if let Some(guest) = guest {
                    guest.leave();
                }
                return;
            }
        };
        while events.is_empty() {
            if listener.is_over {
                return;
            }
            events = match listener.events(server).await {
                Ok(events) => events,
                // It comes again with its mark, and is refused there with the reason.
                Err(_) => return,
            };
            if !events.is_empty() || listener.is_over {
                continue;
            }
            if Instant::now() >= beat {
                events.push(Event::Beat {});
                continue;
            }
            tokio::select! {
                () = listener.rest(beat) => {}
                () = says.closed() => return,
                _ = stop.wait_for(|stop| *stop) => {
                    room.send(format!("retry: {}\n\n", later()).into());
                    return;
                }
            }
        }
        beat = Instant::now() + BEAT;
        room.send(written(&std::mem::take(&mut events), &listener.mark(server)).into());
    }
}

/// When a browser comes back after a stop, in milliseconds: not all at the same moment.
fn later() -> u64 {
    let chance = random().ok().and_then(|text| u64::from_str_radix(text.get(..8)?, 16).ok());
    1_000 + chance.unwrap_or_default() % 4_001
}

/// One message. The mark says that all of it was heard, so only the last event has it: a browser keeps the mark of before
/// until then, and a line that breaks in between loses nothing.
fn written(events: &[Event], mark: &str) -> String {
    let mut text = String::new();
    for (at, event) in events.iter().enumerate() {
        let id = if at + 1 == events.len() { format!("id: {mark}\n") } else { String::new() };
        // JSON has no line break, so nothing in it can begin another field.
        let data = serde_json::to_string(event).unwrap_or_default();
        text += &format!("event: {}\n{id}data: {data}\n\n", event.name());
    }
    text
}

/// The same news in one answer, for whoever cannot have a line.
pub(crate) async fn wait(
    server: &Arc<Server>,
    (lines, browser): (Vec<KeyLine>, Option<Browser>),
    from: Option<&str>,
    seconds: u64,
) -> Result<(Vec<Event>, String), Refused> {
    in_time(seconds)?;
    let end = Instant::now() + Duration::from_secs(seconds);
    let _place = server.loads.of(&lines[0]).waits()?;
    let (mut listener, mut events) = Listener::begin(server, &lines, browser, from).await?;
    if from.is_none() {
        events.push(listener.hello());
    }
    let mut stop = server.stop.subscribe();
    loop {
        events.extend(listener.events(server).await?);
        if !events.is_empty() || listener.is_over || Instant::now() >= end || *stop.borrow() {
            return Ok((events, listener.mark(server)));
        }
        tokio::select! {
            () = listener.rest(end) => {}
            _ = stop.wait_for(|stop| *stop) => {}
        }
    }
}
