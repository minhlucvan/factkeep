//! The address that takes the bytes of one file once.
//!
//! An agent asks for it with `push` over MCP, and sends the file from its shell. Whoever has the secret can only bring the
//! bytes: what happens with them was said by the key that asked, and is allowed only if that key may do it when they come.
//! Nothing of this is on the disk, so no backup holds an open address, and a restart ends all of them.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::body::{Body, Bytes, HttpBody as _};
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::response::{IntoResponse as _, Response};
use factkeep_contract::{Clock, Dependency, Drafted, Key, Timestamp, Version};
use factkeep_team::NotTaken;
use factkeep_team::files::{Files, Unnamed};
use factkeep_team::shapes::{Push, Unseen, Who};
use pollster::block_on;
use schemars::JsonSchema;
use serde::Serialize;

use crate::api::table::Refusal;
use crate::caller::LogName;
use crate::door::Guest;
use crate::keys::{KeyLine, hash, random};
use crate::refused::Refused;
use crate::routes::Json;
use crate::space::Named;
use crate::{Server, body, caller};

/// Where all of them are. The secret stands in a header, so no log and no Referer holds it.
pub(crate) const PATH: &str = "/v1/bytes";
/// How long an address is open, and also how long the last byte may take.
pub(crate) const LIVES: Duration = Duration::from_secs(10 * 60);
/// What each secret begins with, so that people and programs that look for secrets know it.
const MARK: &str = "fb_";
/// How many addresses a key has at once, open or in use.
const OF_A_KEY: usize = 8;
/// How many a person has, with all agents and computers.
const OF_A_PERSON: usize = 32;
/// How many files come in at once on the whole server.
const AT_ONCE: usize = 16;
/// How often the largest file fits into all that come in at once.
const LARGEST: u64 = 4;
/// Of both, nobody gets more than one part in this many, or a slow sender would keep everybody else waiting.
const SHARE: usize = 2;
/// The most that is kept of what somebody asked, in bytes of JSON.
const MOST_ASKED: usize = 64 * 1024;

/// A moment by two clocks. The steady one can stand still while the computer sleeps, and the one of the wall can be set.
/// So a time is over as soon as one of them says so.
#[derive(Clone, Copy)]
pub(crate) struct Moment {
    steady: Instant,
    wall: Timestamp,
}

impl Moment {
    /// Now, with what the clock of the wall says.
    pub(crate) fn at(wall: Timestamp) -> Self {
        Self { steady: Instant::now(), wall }
    }

    pub(crate) fn after(self, time: Duration) -> Self {
        let millis = i64::try_from(time.as_millis()).unwrap_or(i64::MAX);
        let wall = Timestamp::from_millis(self.wall.as_millis().saturating_add(millis));
        // After the last moment that a clock can say, nothing stays open longer.
        Self { steady: self.steady + time, wall: wall.unwrap_or(self.wall) }
    }

    pub(crate) fn wall(self) -> Timestamp {
        self.wall
    }

    fn is_before(self, end: Self) -> bool {
        self.steady < end.steady && self.wall < end.wall
    }
}

/// What it refuses besides what is common to all.
pub(crate) const REFUSES: &[Refusal] = &[
    (400, "looks_like_a_key"),
    (400, "wrong_size"),
    (401, "no_key"),
    (403, "forbidden"),
    (403, "only_sees"),
    (403, "out"),
    (403, "outside_scope"),
    (404, "not_open"),
    (409, "conflict"),
    (409, "locked"),
    (409, "lost"),
    (409, "moved"),
    (409, "name_taken"),
    (409, "names_no_task"),
    (409, "place_taken"),
    (503, "busy"),
];

/// What a key asked for.
#[derive(Clone)]
pub(crate) struct Asked {
    key: String,
    space: String,
    /// Whom it counts for: a person with everything of theirs.
    person: Option<Key>,
    who: Who,
    /// Whether `who` names the running program, and not only the key.
    named: bool,
    document: Key,
    push: Push,
    size: u64,
    /// Whom the log names.
    log: LogName,
}

impl Asked {
    /// `push` holds the one document, as [`factkeep_team::Team::announce`] gave it.
    pub(crate) fn new(key: &KeyLine, who: Who, named: bool, push: Push, size: u64) -> Result<Self, Refused> {
        let long = serde_json::to_string(&push).map_or(usize::MAX, |text| text.len());
        let document = push.artifacts.first().map(|made| made.key.clone());
        let Some(document) = document.filter(|_| long <= MOST_ASKED) else {
            return Err(Refused::invalid(
                "this is too much for one file: shorten `title` and `rests_on`. Nothing was written",
            ));
        };
        Ok(Self {
            key: key.id.clone(),
            space: key.workspace.clone(),
            person: key.person().cloned(),
            who,
            named,
            document,
            push,
            size,
            log: LogName::of(key),
        })
    }

    /// Who has a share of what comes in: a person with everything of theirs, or an agent that belongs to nobody. More keys
    /// or addresses give no more.
    fn sender(&self) -> (&str, &Key) {
        (&self.space, self.person.as_ref().unwrap_or(&self.who.name))
    }
}

struct Address {
    asked: Asked,
    ends: Moment,
    /// Whether its bytes come just now.
    in_use: bool,
}

/// All addresses that are open or in use, by the hash of their secret. The secret itself is kept nowhere.
pub(crate) struct Addresses {
    all: Mutex<HashMap<String, Address>>,
    /// How many bytes all files that come in at once may have.
    together: u64,
}

impl Addresses {
    pub(crate) fn new(most_file: u64) -> Self {
        Self { all: Mutex::default(), together: most_file.saturating_mul(LARGEST) }
    }

    /// Opens one, and gives its secret. The same program that asks for the same document again ends its older one.
    pub(crate) fn open(&self, asked: Asked, now: Moment) -> Result<String, Refused> {
        let secret = format!("{MARK}{}", random()?);
        let mut all = self.all.lock().unwrap_or_else(PoisonError::into_inner);
        all.retain(|_, one| one.in_use || now.is_before(one.ends));
        let is_again = |one: &Address| {
            let old = &one.asked;
            let is_same =
                old.named && old.who.instance == asked.who.instance && old.document == asked.document;
            asked.named && is_same && old.key == asked.key && !one.in_use
        };
        let left = || all.values().filter(|one| !is_again(one)).map(|one| &one.asked);
        let of_key = left().filter(|one| one.key == asked.key).count();
        let of_person = left()
            .filter(|one| {
                asked.person.is_some() && (&one.space, &one.person) == (&asked.space, &asked.person)
            })
            .count();
        for (has, most, whose) in [
            (of_key, OF_A_KEY, "your key has"),
            (of_person, OF_A_PERSON, "you have, with all your agents and computers,"),
        ] {
            if has >= most {
                return Err(Refused::busy(&format!(
                    "{whose} {most} files on their way already: send those first, or wait until their ten minutes are \
                     over. Nothing was written"
                )));
            }
        }
        all.retain(|_, one| !is_again(one));
        all.insert(hash(secret.as_bytes()), Address { asked, ends: now.after(LIVES), in_use: false });
        Ok(secret)
    }

    /// Whom the log names, if there is such an address. It says nothing to whoever sent the secret.
    fn whose(&self, secret: &str) -> Option<LogName> {
        let all = self.all.lock().unwrap_or_else(PoisonError::into_inner);
        all.get(&hash(secret.as_bytes())).map(|one| one.asked.log.clone())
    }

    /// Takes it for the bytes that come now. From here it is used up, whatever becomes of them. Only if there is
    /// no room, on the server or in the share of the sender, it stays open.
    fn take(self: &Arc<Self>, secret: &str, space: Option<&str>, now: Moment) -> Result<Taken, Refused> {
        let hash = hash(secret.as_bytes());
        let mut all = self.all.lock().unwrap_or_else(PoisonError::into_inner);
        let is_open = |one: &&Address| {
            !one.in_use && now.is_before(one.ends) && space.is_none_or(|space| space == one.asked.space)
        };
        let asked = &all.get(&hash).filter(is_open).ok_or_else(not_open)?.asked;
        let coming = || all.values().filter(|one| one.in_use).map(|one| &one.asked);
        let has_room = |(count, bytes): (usize, u64), share: usize| {
            count < AT_ONCE / share && bytes.saturating_add(asked.size) <= self.together / share as u64
        };
        let own = coming().filter(|one| one.sender() == asked.sender());
        let why = if !has_room(taken_by(own), SHARE) {
            "you, or all your logins together, send too many files at once. Finish one first"
        } else if !has_room(taken_by(coming()), 1) {
            "too many files come in just now. Wait some seconds"
        } else {
            ""
        };
        if !why.is_empty() {
            let message = format!("{why}. This address is still open: send the file again then");
            return Err(Refused::new(StatusCode::SERVICE_UNAVAILABLE, "busy", message));
        }
        let one = all.get_mut(&hash).ok_or_else(not_open)?;
        one.in_use = true;
        Ok(Taken { asked: one.asked.clone(), ends: one.ends, hash, addresses: Arc::clone(self) })
    }
}

/// How many files these are, and how many bytes they have together.
fn taken_by<'a>(coming: impl Iterator<Item = &'a Asked>) -> (usize, u64) {
    coming.fold((0, 0), |(count, bytes), one| (count + 1, bytes.saturating_add(one.size)))
}

/// An address whose bytes come. When this goes, the address is gone.
struct Taken {
    asked: Asked,
    ends: Moment,
    hash: String,
    addresses: Arc<Addresses>,
}

impl Drop for Taken {
    fn drop(&mut self) {
        self.addresses.all.lock().unwrap_or_else(PoisonError::into_inner).remove(&self.hash);
    }
}

/// The same to the letter for one that was used, one whose time is over and one that never was.
fn not_open() -> Refused {
    let message = "no file can come in here: the secret was used, its ten minutes are over, or it was never one. Ask for \
                   a new one with the tool `push`";
    Refused::new(StatusCode::NOT_FOUND, "not_open", message)
}

/// What was written.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Came {
    /// The document with its version.
    written: Vec<Dependency>,
    /// The same if it is a draft. It goes to its place when a person approves it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    drafts: Vec<Drafted>,
    /// What nobody can look into for keys and passwords.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unseen: Vec<Unseen>,
    /// For a task: the number of its claim from now on, for `claim` in `held`.
    #[serde(skip_serializing_if = "Option::is_none")]
    claim: Option<Version>,
}

pub(crate) async fn take_in(State(server): State<Arc<Server>>, request: Request) -> Response {
    let (parts, body) = request.into_parts();
    let Some(secret) = caller::secret_in(&parts.headers) else { return not_open().into_response() };
    let whose = server.addresses.whose(&secret);
    let mut response = with(&server, &secret, &parts, body).await.map(Json).into_response();
    if let Some(name) = whose {
        response.extensions_mut().insert(name);
    }
    response
}

async fn with(server: &Arc<Server>, secret: &str, parts: &Parts, body: Body) -> Result<Came, Refused> {
    let space = parts.extensions.get::<Named>().map(|named| named.0.as_str());
    let taken = server.addresses.take(secret, space, Moment::at((server.clock())()))?;
    if let Some(guest) = parts.extensions.get::<Guest>() {
        guest.is_known();
    }
    write(server, taken, body).await.map_err(plainly)
}

async fn write(server: &Arc<Server>, taken: Taken, body: Body) -> Result<Came, Refused> {
    let Asked { key, who, size, .. } = &taken.asked;
    let files = {
        let asks = caller::again(server, key, who).await?;
        asks.run(server, |asks| Ok(block_on(asks.workspace.team.may_send(&asks.who))?)).await?;
        Arc::clone(&asks.workspace.files)
        // The turn ends here, so that a slow file keeps nobody from working.
    };
    let pieces = Pieces::new(body, *size, taken.ends, server.clock().clone())?;
    let file = receive(server, files, pieces).await?;
    // It may have taken long, and the key may do less now.
    let asks = caller::again(server, key, who).await?;
    asks.run(server, move |asks| {
        let space = &asks.workspace;
        let pushed = block_on(space.team.push_unnamed(&asks.who, &taken.asked.push, file, &space.files));
        let pushed = pushed.map_err(|refused| match refused {
            NotTaken::Looked(_) => Refused::invalid_as("looks_like_a_key", ""),
            NotTaken::NamesNoTask => Refused::new(StatusCode::CONFLICT, "names_no_task", ""),
            NotTaken::Refused(error) => error.into(),
        })?;
        Ok(Came {
            written: pushed.written,
            drafts: pushed.drafts,
            unseen: pushed.unseen,
            claim: pushed.held.map(|held| held.claim),
        })
    })
    .await
}

/// Keeps the bytes where nobody can ask for them. If anything goes wrong, they are gone.
async fn receive(server: &Arc<Server>, files: Arc<Files>, mut pieces: Pieces) -> Result<Unnamed, Refused> {
    let size = pieces.size;
    let mut coming = server.blocking(move |_| Ok(files.start(size)?)).await?;
    while let Some(piece) = pieces.next().await? {
        coming = server
            .blocking(move |_| {
                coming.add(&piece)?;
                Ok(coming)
            })
            .await?;
    }
    Ok(coming.end())
}

/// The bytes of a file of which the size is known, until its time is over.
struct Pieces {
    coming: body::Coming,
    size: u64,
    so_far: u64,
    ends: Moment,
    clock: Clock,
}

impl Pieces {
    fn new(body: Body, size: u64, ends: Moment, clock: Clock) -> Result<Self, Refused> {
        // Refused at once, if the sender says how many come.
        if body.size_hint().exact().is_some_and(|says| says != size) {
            return Err(wrong_size(size));
        }
        let coming = body::Coming::new(body, size).map_err(|refused| sized(refused, size))?;
        Ok(Self { coming, size, so_far: 0, ends, clock })
    }

    async fn next(&mut self) -> Result<Option<Bytes>, Refused> {
        let slow = || Refused::new(StatusCode::REQUEST_TIMEOUT, "slow", "");
        let next = tokio::time::timeout_at(self.ends.steady.into(), self.coming.next()).await;
        let next = next.map_err(|_| slow())?;
        if !Moment::at((self.clock)()).is_before(self.ends) {
            return Err(slow());
        }
        let piece = next.map_err(|refused| sized(refused, self.size))?;
        self.so_far += piece.as_ref().map_or(0, |piece| piece.len() as u64);
        if piece.is_none() && self.so_far != self.size {
            return Err(wrong_size(self.size));
        }
        Ok(piece)
    }
}

fn sized(refused: Refused, size: u64) -> Refused {
    if refused.is("too_large") { wrong_size(size) } else { refused }
}

fn wrong_size(size: u64) -> Refused {
    let message = format!(
        "the file must have the {size} bytes that were announced, and it has others: nothing was written. Look at its size, \
         and ask for a new address with the tool `push`"
    );
    Refused::invalid_as("wrong_size", &message)
}

/// The reason and what to do, and nothing that stands in the space. Whoever has the address has no right to read, so no
/// page, task or lock is named.
fn plainly(refused: Refused) -> Refused {
    let why = match refused.code() {
        // These two name nothing that is in the space.
        "wrong_size" => return refused,
        "storage" => refused.message(),
        "slow" => "the bytes came too slowly, or the ten minutes are over",
        "looks_like_a_key" => {
            "the file, its name or its title holds something that looks like a key or a password. Take that out, and say \
             only where it is kept"
        }
        "no_key" => "the key that asked for this address has ended",
        "forbidden" | "only_sees" => "the key that asked for this address may not write any more",
        "out" => "a person took the agent that asked for this address out of the team",
        "outside_scope" => "the document is outside the task of whoever asked for this address",
        "lost" => "the task of this file is not held any more. Claim it again",
        "names_no_task" => {
            "whoever asked for this address holds a task now, and the file would be lost for it. Send the `held` of that \
             task with `push`"
        }
        "locked" => "another task has locked the document. Wait until it is finished",
        "conflict" | "exists" | "moved" | "name_taken" | "place_taken" => {
            "something else stands there since this address was made. Read the newest version, and put your changes on it"
        }
        "busy" => "the server has too much to do just now. Wait some seconds",
        _ => "it cannot be written like this any more, and `push` says why",
    };
    let message = format!(
        "{why}. Nothing was written, and this address is used up: ask for a new one with the tool `push`"
    );
    refused.only_says(&message)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]
mod tests {
    use std::pin::Pin;
    use std::task::{Context, Poll};

    use axum::body::HttpBody;
    use axum::http::Error;
    use factkeep_team::shapes::{Made, Role};
    use hyper::body::Frame;
    use serde_json::json;

    use super::*;

    const LARGE: u64 = 1_000;

    fn now() -> Moment {
        Moment::at(Timestamp::from_millis(1_000_000).unwrap())
    }

    fn asked(document: &str, size: u64) -> Asked {
        asked_by("k1", "agents/writer", None, document, size)
    }

    fn asked_by(id: &str, name: &str, owner: Option<&str>, document: &str, size: u64) -> Asked {
        let name = Key::parse(name).unwrap();
        let line = KeyLine {
            id: id.into(),
            workspace: "acme".into(),
            name: name.clone(),
            role: Role::Work,
            made_at: Timestamp::from_millis(0).unwrap(),
            ends_at: None,
            ended_at: None,
            parent: owner.map(|_| "parent".into()),
            owner: owner.map(|owner| Key::parse(owner).unwrap()),
            computer: None,
        };
        let who = Who { name, role: Role::Work, instance: "run-1".into(), chosen: true, model: None };
        let made = Made { key: Key::parse(document).unwrap(), saw: None, artifact: json!({}) };
        let push: Push = serde_json::from_value(json!({"artifacts": [made]})).unwrap();
        Asked::new(&line, who, true, push, size).unwrap()
    }

    fn refused<T>(result: Result<T, Refused>) -> String {
        result.err().unwrap().code().to_owned()
    }

    /// Scenario: agent-documents: Used again
    #[test]
    fn it_ends_after_ten_minutes() {
        let all = Arc::new(Addresses::new(LARGE));
        let now = now();
        let secrets = ["a", "b"].map(|name| all.open(asked(name, 1), now).unwrap());
        assert!(all.take(&secrets[0], None, now.after(LIVES - Duration::from_millis(1))).is_ok());
        assert_eq!(refused(all.take(&secrets[1], None, now.after(LIVES))), "not_open");
        // Those that are over hold no place.
        for at in 0..OF_A_KEY {
            all.open(asked(&format!("c{at}"), 1), now.after(LIVES)).unwrap();
        }
        assert_eq!(all.all.lock().unwrap().len(), OF_A_KEY);
    }

    /// Scenario: agent-documents: Used again
    #[test]
    fn it_also_ends_by_the_clock_of_the_wall() {
        // The other clock can stand still while the computer sleeps.
        let all = Arc::new(Addresses::new(LARGE));
        let now = now();
        let secrets = ["a", "b"].map(|name| all.open(asked(name, 1), now).unwrap());
        let woken = |later: Duration| Moment { wall: now.after(later).wall, ..now };
        assert!(all.take(&secrets[0], None, woken(LIVES - Duration::from_millis(1))).is_ok());
        assert_eq!(refused(all.take(&secrets[1], None, woken(LIVES))), "not_open");
        // A clock that is set back gives no more time.
        let secret = all.open(asked("c", 1), now).unwrap();
        let back = Moment { wall: Timestamp::from_millis(0).unwrap(), ..now.after(LIVES) };
        assert_eq!(refused(all.take(&secret, None, back)), "not_open");
    }

    /// One that never says anything.
    struct Silent;

    impl HttpBody for Silent {
        type Data = Bytes;
        type Error = Error;

        fn poll_frame(
            self: Pin<&mut Self>,
            _: &mut Context<'_>,
        ) -> Poll<Option<Result<Frame<Bytes>, Error>>> {
            Poll::Pending
        }
    }

    /// Scenario: agent-documents: Used again
    #[tokio::test]
    async fn the_time_also_ends_in_the_middle_of_a_file() {
        let started = now();
        let clock = move |later: Duration| -> Clock { Arc::new(move || started.after(later).wall) };
        let ends = started.after(Duration::from_millis(50));
        let mut pieces = Pieces::new(Body::new(Silent), 9, ends, clock(Duration::ZERO)).unwrap();
        assert_eq!(refused(pieces.next().await), "slow");
        assert!(started.steady.elapsed() < Duration::from_secs(5));
        // The computer slept while the file came. The bytes are there, and too late.
        let mut pieces = Pieces::new(Body::from("123456789"), 9, started.after(LIVES), clock(LIVES)).unwrap();
        assert_eq!(refused(pieces.next().await), "slow");
    }

    #[test]
    fn the_secret_is_kept_nowhere_and_one_wins() {
        let all = Arc::new(Addresses::new(LARGE));
        let now = now();
        let secret = all.open(asked("a", 1), now).unwrap();
        assert!(all.all.lock().unwrap().keys().all(|known| !known.contains(&secret[MARK.len()..])));
        assert_eq!(refused(all.take(&secret, Some("other"), now)), "not_open");
        let taken = all.take(&secret, Some("acme"), now).unwrap();
        assert_eq!(refused(all.take(&secret, None, now)), "not_open");
        drop(taken);
        assert_eq!(refused(all.take(&secret, None, now)), "not_open");
        assert!(all.all.lock().unwrap().is_empty());
    }

    /// Scenario: agent-documents: Too many uploads
    #[test]
    fn a_full_server_leaves_an_address_open() {
        let all = Arc::new(Addresses::new(LARGE));
        let now = now();
        // Two of each, because nobody gets more than half.
        let open = |at: usize| {
            let name = format!("agents/a{}", at / 2);
            all.open(asked_by(&name, &name, None, &format!("a{at}"), LARGE), now).unwrap()
        };
        let secrets: Vec<_> = (0..5).map(open).collect();
        let mut taken: Vec<_> = secrets[..4].iter().map(|one| all.take(one, None, now).unwrap()).collect();
        assert_eq!(refused(all.take(&secrets[4], None, now)), "busy");
        taken.pop();
        taken.push(all.take(&secrets[4], None, now).unwrap());
        // One of one byte more than fits.
        let small = all.open(asked("b", 1), now).unwrap();
        assert_eq!(refused(all.take(&small, None, now)), "busy");
    }

    /// Scenario: agent-documents: One person with many uploads
    #[test]
    fn nobody_takes_more_than_half() {
        // Many small ones are held by their number, and few large ones by their bytes.
        for (size, most) in [(1, 8), (LARGE, 2)] {
            let all = Arc::new(Addresses::new(LARGE));
            let now = now();
            // The own key, that of a computer and that of an agent: all of them count for the same person.
            let mine = [
                ("k1", "people/bo", None),
                ("k2", "people/bo", Some("people/bo")),
                ("k3", "agents/x", Some("people/bo")),
            ];
            let open = |at: usize| {
                let (id, name, owner) = mine[at % mine.len()];
                all.open(asked_by(id, name, owner, &format!("a{at}"), size), now).unwrap()
            };
            let secrets: Vec<_> = (0..=most).map(open).collect();
            let mut taken: Vec<_> =
                secrets[..most].iter().map(|one| all.take(one, None, now).unwrap()).collect();
            assert_eq!(refused(all.take(&secrets[most], None, now)), "busy", "{size}");
            // Two keys with the name of one agent that belongs to nobody have one share too, and it is another one.
            let other = |id: &str, at: usize| {
                all.open(asked_by(id, "agents/other", None, &format!("b{at}"), size), now).unwrap()
            };
            let others: Vec<_> = (0..most).map(|at| other(["k4", "k5"][at % 2], at)).collect();
            taken.extend(others.iter().map(|one| all.take(one, None, now).unwrap()));
            // Whoever had to wait gets on as soon as one of their own is done.
            drop(taken.remove(0));
            assert!(all.take(&secrets[most], None, now).is_ok(), "{size}");
        }
    }

    #[test]
    fn a_fault_of_the_server_uses_the_address_up_too() {
        let said = plainly(Refused::broken("No space left on device")).json();
        assert!(said.contains("the disk of this server is full") && said.contains("a new one"), "{said}");
    }

    #[test]
    fn no_refusal_quotes_anything() {
        for (_, code) in REFUSES {
            let said =
                plainly(Refused::with(StatusCode::CONFLICT, code, "Harbour", json!({"moved": "Harbour"})));
            assert!(said.is(code));
            assert!(*code == "wrong_size" || !said.json().contains("Harbour"), "{code}");
        }
    }
}
