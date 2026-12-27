//! How a computer without a key logs in: it shows a short code, and a person who is signed in types it.
//!
//! The computer waits with a long secret of its own, so the code alone gives nobody the login. Whoever asks has no key.
//! So all of it is in memory, takes no time on the disk, has few places, and says nothing about any workspace.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use factkeep_contract::{Author, Clock, Key, MAX_NAME, Timestamp};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::Semaphore;

use crate::caller::Caller;
use crate::keys::{KeyLine, Login, hash, random};
use crate::refused::Refused;
use crate::routes::Json;
use crate::space::Named;
use crate::{Server, body};

/// How long a code can be typed.
const LASTS_MINUTES: i64 = 10;
/// How many computers may wait at once, for all workspaces together.
const MOST_WAITING: usize = 100;
/// After this many wrong codes in a row, no code of that person is taken for [`LASTS_MINUTES`].
const MOST_WRONG: u32 = 5;
/// How many requests without a key are read at once, and how long each may take to come.
const PLACES: usize = 64;
const COMING: Duration = Duration::from_secs(5);

/// Consonants only, so that no code is a word. None of them looks like a digit.
const LETTERS: &[u8; 20] = b"BCDFGHJKLMNPQRSTVWXZ";
const LONG: usize = 8;

/// The computers that wait, and the wrong codes of each person.
pub(crate) struct Joins {
    waiting: Mutex<Waiting>,
    places: Semaphore,
}

#[derive(Default)]
struct Waiting {
    /// Under the hash of the secret of the computer.
    computers: HashMap<String, Computer>,
    /// Under the workspace and the name.
    wrong: HashMap<(String, Key), Wrong>,
}

struct Computer {
    /// The space that it named, if it did. Only a person there may let it in.
    space: Option<String>,
    /// The hash of the code.
    code: String,
    /// What it calls itself. These are the words of a stranger.
    name: Option<String>,
    ends: Timestamp,
    answer: Answer,
}

enum Answer {
    None,
    Allowed(Box<KeyLine>),
    Refused,
}

struct Wrong {
    times: u32,
    /// When they are forgotten.
    until: Timestamp,
}

/// What a computer hears when it asks again.
enum Heard {
    Wait,
    Refused,
    /// The login is to be made from the key of this person, under this name of the computer.
    Allowed(Box<KeyLine>, Option<String>),
}

impl Joins {
    pub(crate) fn new() -> Self {
        Self { waiting: Mutex::default(), places: Semaphore::new(PLACES) }
    }

    /// What is there now. Whatever has ended is forgotten first.
    fn at(&self, now: Timestamp) -> MutexGuard<'_, Waiting> {
        let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.computers.retain(|_, computer| now < computer.ends);
        waiting.wrong.retain(|_, wrong| now < wrong.until);
        waiting
    }

    /// Lets one more computer wait. Gives its code, its secret and the end.
    fn start(
        &self,
        space: Option<String>,
        name: Option<String>,
        clock: &Clock,
    ) -> Result<(String, String, Timestamp), Refused> {
        let now = clock();
        let mut waiting = self.at(now);
        let count = waiting.computers.values().filter(|one| matches!(one.answer, Answer::None)).count();
        if count >= MOST_WAITING {
            return Err(Refused::busy(
                "many computers wait for a code at this moment: try again in ten minutes, or log in with a key",
            ));
        }
        let (secret, ends) = (random()?, soon(now)?);
        let code = loop {
            let code = code()?;
            if !waiting.computers.values().any(|one| one.code == hash(code.as_bytes())) {
                break code;
            }
        };
        let computer = Computer { space, code: hash(code.as_bytes()), name, ends, answer: Answer::None };
        waiting.computers.insert(hash(secret.as_bytes()), computer);
        Ok((format!("{}-{}", &code[..LONG / 2], &code[LONG / 2..]), secret, ends))
    }

    /// What became of the computer with this secret. A yes or a no is said once, and then it is forgotten.
    fn hear(&self, secret: &str, clock: &Clock) -> Result<Heard, Refused> {
        let mut waiting = self.at(clock());
        let own = hash(secret.as_bytes());
        match waiting.computers.get(&own) {
            None => return Err(gone()),
            Some(Computer { answer: Answer::None, .. }) => return Ok(Heard::Wait),
            Some(_) => {}
        }
        let Some(computer) = waiting.computers.remove(&own) else { return Err(gone()) };
        Ok(match computer.answer {
            Answer::Allowed(line) => Heard::Allowed(line, computer.name),
            _ => Heard::Refused,
        })
    }

    /// Finds the computer that shows this code, for this person. Each code that is not there counts against them.
    fn find<T>(
        &self,
        person: &KeyLine,
        typed: &str,
        clock: &Clock,
        then: impl FnOnce(&mut Computer) -> T,
    ) -> Result<T, Refused> {
        let now = clock();
        let mut waiting = self.at(now);
        let who = (person.workspace.clone(), person.name.clone());
        if waiting.wrong.get(&who).is_some_and(|wrong| wrong.times >= MOST_WRONG) {
            return Err(Refused::new(
                StatusCode::FORBIDDEN,
                "forbidden",
                "you typed five wrong codes, so no code of yours is taken for 10 minutes. Then start again on the \
                 other computer, for a new code",
            ));
        }
        let typed: String = typed.chars().filter(|one| !one.is_whitespace() && *one != '-').collect();
        let typed = hash(typed.to_uppercase().as_bytes());
        // A code of another space sounds like no code, so nobody learns what waits there.
        let ours = |one: &Computer| one.space.as_ref().is_none_or(|space| *space == person.workspace);
        let open = |one: &&mut Computer| matches!(one.answer, Answer::None) && one.code == typed && ours(one);
        if let Some(computer) = waiting.computers.values_mut().find(open) {
            return Ok(then(computer));
        }
        let until = soon(now)?;
        let wrong = waiting.wrong.entry(who).or_insert(Wrong { times: 0, until });
        wrong.times += 1;
        wrong.until = until;
        Err(Refused::not_found(
            "no computer waits with this code for this space: look for a wrong letter. A code works once and for 10 \
             minutes. After that, start again on the other computer",
        ))
    }

    fn allow(
        &self,
        person: &KeyLine,
        typed: &str,
        name: Option<String>,
        clock: &Clock,
    ) -> Result<(), Refused> {
        self.find(person, typed, clock, |computer| {
            computer.name = name.or(computer.name.take());
            computer.answer = Answer::Allowed(Box::new(person.clone()));
        })?;
        self.at(clock()).wrong.remove(&(person.workspace.clone(), person.name.clone()));
        Ok(())
    }
}

fn soon(now: Timestamp) -> Result<Timestamp, Refused> {
    Timestamp::from_millis(now.as_millis() + LASTS_MINUTES * 60 * 1000)
        .map_err(|_| Refused::broken("the clock is wrong"))
}

/// Eight letters, each as likely as the others.
fn code() -> Result<String, Refused> {
    let mut code = String::new();
    while code.len() < LONG {
        let random = random()?;
        let bytes =
            random.as_bytes().as_chunks::<2>().0.iter().filter_map(|pair| std::str::from_utf8(pair).ok());
        let numbers = bytes.filter_map(|pair| usize::from_str_radix(pair, 16).ok());
        // The bytes above the last whole round would make the first letters more likely.
        let fair = numbers.filter(|number| *number < 256 / LETTERS.len() * LETTERS.len());
        code.extend(fair.map(|number| char::from(LETTERS[number % LETTERS.len()])).take(LONG - code.len()));
    }
    Ok(code)
}

fn gone() -> Refused {
    Refused::not_found(
        "nobody let this computer in, and its code works no more: run `factkeep login` again for a new one",
    )
}

fn one_line(name: Option<String>) -> Result<Option<String>, Refused> {
    match name {
        Some(name) if !Author::fits(&name) => Err(Refused::invalid(format!(
            "the name of a computer is one line of 1 to {MAX_NAME} characters: choose another"
        ))),
        name => Ok(name),
    }
}

/// Reads what someone without a key sends: little, and in a short time.
async fn little<T: DeserializeOwned>(server: &Server, sent: Body) -> Result<T, Refused> {
    let busy = "many computers ask at this moment: try again in a few seconds";
    let _place = server.joins.places.try_acquire().map_err(|_| Refused::busy(busy))?;
    let sent = tokio::time::timeout(COMING, body::whole(sent, body::MOST_FORM)).await;
    let sent = sent.map_err(|_| Refused::busy("the request came too slowly: try again"))??;
    let sent = if sent.is_empty() { b"{}".as_slice() } else { &sent };
    serde_json::from_slice(sent)
        .map_err(|error| Refused::invalid(format!("the request is not right: {error}")))
}

/// A computer that wants to come in.
#[derive(JsonSchema, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct JoinAsk {
    /// What the computer calls itself.
    #[serde(default)]
    computer: Option<String>,
}

/// How a computer waits for its login.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Code {
    /// To show, so that a person can type it.
    code: String,
    /// To wait with. Nobody else may see it.
    secret: String,
    /// After this, the code works no more.
    ends_at: Timestamp,
    /// Where the person types it.
    page: &'static str,
}

/// Gives a computer without a key a code to show, and a secret to wait with.
pub(crate) async fn ask(State(server): State<Arc<Server>>, request: Request) -> Result<Json<Code>, Refused> {
    let space = request.extensions().get::<Named>().map(|named| named.0.clone());
    let JoinAsk { computer } = little(&server, request.into_body()).await?;
    let (code, secret, ends_at) = server.joins.start(space, one_line(computer)?, server.clock())?;
    Ok(Json(Code { code, secret, ends_at, page: "/start" }))
}

/// A computer that waits for the answer of a person.
#[derive(JsonSchema, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WaitAsk {
    /// The one that came with the code.
    secret: String,
}

/// What a person decided about a computer.
#[derive(JsonSchema, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(crate) enum Decided {
    /// Nobody did so far: ask again.
    Waiting,
    /// They said no.
    Refused,
    /// They let it in.
    Allowed {
        /// The login that was made.
        key: Box<Login>,
        /// What to send as the key. It is shown only here.
        secret: String,
    },
}

/// Says whether a person has decided. The login is made here, so that nobody has to keep it.
pub(crate) async fn wait(
    State(server): State<Arc<Server>>,
    request: Request,
) -> Result<Json<Decided>, Refused> {
    let WaitAsk { secret } = little(&server, request.into_body()).await?;
    let (person, computer) = match server.joins.hear(&secret, server.clock())? {
        Heard::Wait => return Ok(Json(Decided::Waiting)),
        Heard::Refused => return Ok(Json(Decided::Refused)),
        Heard::Allowed(person, computer) => (person, computer),
    };
    let make = move |server: &Server| {
        let keys = server.folder.keys();
        let (line, secret) = keys.add_computer(&person, computer.as_deref())?.ok_or_else(gone)?;
        Ok(Decided::Allowed { key: Box::new(keys.shown(line)?), secret })
    };
    Ok(Json(server.blocking(make).await?))
}

/// The code that a person read on the other computer.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Typed {
    /// Capitals, spaces and lines in it do not matter.
    code: String,
    /// What the person calls the computer, if it gave no name or another one.
    #[serde(default)]
    computer: Option<String>,
}

/// Only a person who is here with their own key decides. The login of a computer could let in the next one.
fn person(caller: &Caller) -> Result<&KeyLine, Refused> {
    if caller.key.is_own() {
        return Ok(&caller.key);
    }
    let help =
        "only a person lets a computer in: sign in to the page with your own key, and type the code there";
    Err(Refused::new(StatusCode::FORBIDDEN, "forbidden", help))
}

/// Shows which computer waits with this code. It lets nobody in.
pub(crate) fn look(server: &Server, caller: &Caller, typed: &Typed) -> Result<AtTheDoor, Refused> {
    let shown = |one: &mut Computer| AtTheDoor { computer: one.name.clone(), ends_at: one.ends };
    server.joins.find(person(caller)?, &typed.code, server.clock(), shown)
}

/// A computer that waits for a person.
#[derive(JsonSchema, Serialize)]
pub(crate) struct AtTheDoor {
    /// What it calls itself, if it said so.
    computer: Option<String>,
    /// When its code ends.
    ends_at: Timestamp,
}

pub(crate) fn allow(server: &Server, caller: &Caller, typed: Typed) -> Result<Value, Refused> {
    let person = person(caller)?;
    server.joins.allow(person, &typed.code, one_line(typed.computer)?, server.clock())?;
    Ok(json!({"allowed": true}))
}

pub(crate) fn refuse(server: &Server, caller: &Caller, typed: &Typed) -> Result<Value, Refused> {
    let refuse = |computer: &mut Computer| computer.answer = Answer::Refused;
    server.joins.find(person(caller)?, &typed.code, server.clock(), refuse)?;
    Ok(json!({"refused": true}))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicI64, Ordering};

    use factkeep_team::shapes::Role;

    use super::*;

    const MINUTE: i64 = 60 * 1000;

    fn time() -> (Arc<AtomicI64>, Clock) {
        let now = Arc::new(AtomicI64::new(1_800_000_000_000));
        let moment = Arc::clone(&now);
        (now, Arc::new(move || Timestamp::from_millis(moment.load(Ordering::Relaxed)).unwrap()))
    }

    fn ana(clock: &Clock) -> KeyLine {
        KeyLine {
            id: "k1".into(),
            workspace: "acme".into(),
            name: Key::parse("people/ana").unwrap(),
            role: Role::Manage,
            made_at: clock(),
            ends_at: None,
            ended_at: None,
            parent: None,
            owner: None,
            computer: None,
        }
    }

    /// Scenario: first-steps: Nobody lets it in
    #[test]
    fn a_code_works_for_ten_minutes() {
        let (now, clock) = time();
        let (joins, ana) = (Joins::new(), ana(&clock));
        let (code, secret, _) = joins.start(None, None, &clock).unwrap();
        now.fetch_add(10 * MINUTE - 1, Ordering::Relaxed);
        assert!(matches!(joins.hear(&secret, &clock), Ok(Heard::Wait)));
        joins.find(&ana, &code, &clock, |_| ()).unwrap();
        now.fetch_add(1, Ordering::Relaxed);
        assert!(joins.hear(&secret, &clock).is_err());
        assert!(joins.allow(&ana, &code, None, &clock).is_err());

        // A yes that nobody fetches ends as well.
        let (code, secret, _) = joins.start(None, None, &clock).unwrap();
        joins.allow(&ana, &code, None, &clock).unwrap();
        now.fetch_add(10 * MINUTE, Ordering::Relaxed);
        assert!(joins.hear(&secret, &clock).is_err());
        assert!(joins.at(clock()).computers.is_empty(), "nothing is left of it");
    }

    /// Scenario: first-steps: Someone guesses codes
    #[test]
    fn after_ten_minutes_a_person_may_type_again() {
        let (now, clock) = time();
        let (joins, ana) = (Joins::new(), ana(&clock));
        let wrong = || joins.find(&ana, "BBBB-BBBB", &clock, |_| ()).unwrap_err().json();
        let start = || joins.start(None, None, &clock).unwrap().0;
        (0..4).for_each(|_| assert!(wrong().contains("not_found")));
        // A code that was used begins the row anew.
        joins.allow(&ana, &start(), None, &clock).unwrap();
        (0..5).for_each(|_| assert!(wrong().contains("not_found")));
        let code = start();
        now.fetch_add(10 * MINUTE - 1, Ordering::Relaxed);
        assert!(joins.allow(&ana, &code, None, &clock).unwrap_err().json().contains("forbidden"));
        now.fetch_add(1, Ordering::Relaxed);
        joins.allow(&ana, &start(), None, &clock).unwrap();
    }

    /// Scenario: first-steps: A stranger asks to join many times
    #[test]
    fn those_who_gave_up_make_room() {
        let (now, clock) = time();
        let joins = Joins::new();
        (0..MOST_WAITING).for_each(|_| drop(joins.start(None, None, &clock).unwrap()));
        assert!(joins.start(None, None, &clock).is_err());
        now.fetch_add(10 * MINUTE, Ordering::Relaxed);
        joins.start(None, None, &clock).unwrap();
        assert_eq!(joins.at(clock()).computers.len(), 1);
    }

    #[test]
    fn a_code_is_eight_letters_that_nobody_can_guess() {
        let codes: Vec<_> = (0..500).map(|_| code().unwrap()).collect();
        assert!(
            codes.iter().all(|code| code.len() == LONG && code.bytes().all(|one| LETTERS.contains(&one)))
        );
        let mut counts = HashMap::new();
        codes.iter().flat_map(|code| code.bytes()).for_each(|one| *counts.entry(one).or_insert(0) += 1);
        // 4,000 letters are 200 of each. A letter that is twice as likely as another would stand out.
        assert!(LETTERS.iter().all(|one| (130..=270).contains(&counts[one])), "{counts:?}");
    }
}
