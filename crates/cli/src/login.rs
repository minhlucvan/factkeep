//! Logs a computer or an agent in to a server, and keeps what the server gives for it.

use std::io::{BufRead, IsTerminal, Write};
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use factkeep_app::{Address, Error, visible};
use factkeep_contract::{Author, Key};
use factkeep_store_remote::Client;
use serde_json::{Value, json};

use crate::args::Login;
use crate::problem::Problem;
use crate::settings::{Agents, Logins, Mark};
use crate::team::whole_pages;
use crate::{Said, locate};

const WHERE: &str = "give the key on standard input, or in FACTKEEP_KEY";
/// How long to listen for a key before a code is shown. After that, a key is still taken.
const LISTEN: Duration = Duration::from_secs(2);
/// How often to ask whether a person let this computer in.
const AGAIN: Duration = Duration::from_secs(2);
/// A code lives for ten minutes. If the server cannot be reached meanwhile, this ends the waiting.
const MOST: Duration = Duration::from_secs(11 * 60);

/// Logs in a person, or an agent through the person who is logged in on this computer.
pub fn login(asked: &Login, typed: Option<&str>, here: &Path, author: &Author) -> Result<Said, Problem> {
    let Login { address, name, computer, extra, key } = asked;
    let looks_like_a_key = address.as_deref().is_some_and(|address| address.starts_with("fk_"));
    if extra.is_some() || key.is_some() || looks_like_a_key {
        return Err(Problem::new(
            "usage",
            format!(
                "a key on the command line can be read by every program here and stays in the history of the shell: \
                 {WHERE}. If it was a real key, ask for a new one. Example: factkeep login https://facts.example.com"
            ),
        ));
    }
    match (name, address) {
        (Some(name), _) => agent(&locate::agent(name)?, None, address.as_deref(), typed, here, author, true),
        (None, Some(address)) => person(address, computer.as_deref(), author, &code_in_words),
        (None, None) => {
            Err(Error::Invalid("name the server: factkeep login https://YOUR.SERVER".into()).into())
        }
    }
}

/// A key that comes later than it should, from a program that asks its person first.
type Coming = Receiver<String>;

/// The key that was given, or where one may still come from.
///
/// The shell of an agent often leaves standard input open and says nothing. So nobody waits for its end.
fn given_key() -> Result<Result<String, Option<Coming>>, Problem> {
    if let Some(key) = locate::variable("FACTKEEP_KEY")?
        && !key.trim().is_empty()
    {
        return Ok(Ok(key.trim().to_owned()));
    }
    if std::io::stdin().is_terminal() {
        return Ok(Err(None));
    }
    let (send, come) = channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        // What cannot be read is no key, and then a code is shown.
        if std::io::stdin().lock().read_line(&mut line).is_ok() && !line.trim().is_empty() {
            let _ = send.send(line.trim().to_owned());
        }
    });
    Ok(match come.recv_timeout(LISTEN) {
        Ok(key) => Ok(key),
        Err(RecvTimeoutError::Timeout) => Err(Some(come)),
        Err(RecvTimeoutError::Disconnected) => Err(None),
    })
}

/// What came of a login that a person made with their key or their code.
struct Entered {
    key: String,
    me: Value,
    /// Whether it is the new login of this computer.
    is_new: bool,
}

/// What a person reads who shall let this computer in: the address and the code.
fn code_in_words(address: &str, code: &str) -> String {
    format!(
        "This computer is not logged in to {address} yet. A person lets it in:\n\
         1. Open {address}/start and sign in\n\
         2. Type this code: {code}\n\
         It works once, for 10 minutes. This command waits, and you can stop it with Ctrl-C.\n"
    )
}

/// Logs in with a key, or else asks a person to let this computer in, with these words around the code.
pub fn person(
    address: &str,
    computer: Option<&str>,
    author: &Author,
    words: &dyn Fn(&str, &str) -> String,
) -> Result<Said, Problem> {
    let stranger = Client::without_key(address).map_err(Error::Address)?;
    let Entered { key, me, is_new } = match given_key()? {
        Ok(key) => with_key(address, &key, computer, author)?,
        Err(coming) => {
            if let Some(me) = known(stranger.address(), author)? {
                return Ok(already(stranger.address(), &me));
            }
            match join(&stranger, computer, coming, words)? {
                Joined::Entered(entered) => entered,
                Joined::Key(key) => with_key(address, &key, computer, author)?,
            }
        }
    };
    let address = stranger.address();
    keep(address, Entered { key, me, is_new }, "Next:\n  factkeep inbox\n")
}

/// Logs this computer in for the app's one click: with the login that the app gave in `FACTKEEP_KEY`, or with one
/// that this computer already has. It shows no code and waits for nobody. Only a login of a computer is kept, never a
/// person's own key.
pub fn computer(address: &str, author: &Author) -> Result<Said, Problem> {
    let stranger = Client::without_key(address).map_err(Error::Address)?;
    let address = stranger.address();
    let given = locate::variable("FACTKEEP_KEY")?.filter(|key| !key.trim().is_empty());
    let Some(key) = given else {
        return match known(address, author)? {
            Some(me) => Ok(already(address, &me)),
            None => Err(Problem::new(
                "needs_login",
                "this computer has no login to the app's server yet: the Factkeep app logs it in for the one click",
            )),
        };
    };
    let entered = with_key(address, key.trim(), None, author)?;
    keep(address, entered, "Next:\n  factkeep runner setup\n")
}

/// Keeps the login that was made for this computer, in the person's own folder, and says what it means.
fn keep(address: &str, entered: Entered, next: &str) -> Result<Said, Problem> {
    let Entered { key, me, is_new } = entered;
    let file = Agents::change(address, |place| {
        place.login = me["name"].as_str().and_then(|name| Key::parse(name).ok());
        let mut logins = Logins::read()?;
        logins.keys.insert(address.to_owned(), key);
        logins.last = Some(address.to_owned());
        Ok(logins.save()?)
    })?;
    let mut text = format!("Logged in to {}\n", who(address, &me));
    text += &if is_new {
        format!(
            "This computer now has a login of its own, in {}. It decides nothing, and your own key is not kept.\n\
             You approve and answer in the browser: {address}\n",
            file.display(),
        )
    } else {
        format!("Your key is in {}\n", file.display())
    };
    if is_new && me["computer"].is_null() {
        text += "To give this computer a name in your list of logins, log in with --computer 'a name'.\n";
    }
    text += next;
    let mut json = json!({"address": address, "file": file});
    if is_new {
        json["decide_at"] = address.into();
    }
    Ok(Said::new(text, about(json, &me)))
}

fn who(address: &str, me: &Value) -> String {
    let word = |name: &str| visible(me[name].as_str().unwrap_or("?"));
    format!("{address} as {}, who may {}, in the workspace {}", word("name"), word("role"), called(me))
}

/// What people call the workspace. A server from before says only its address.
fn called(me: &Value) -> String {
    visible(me["title"].as_str().or(me["workspace"].as_str()).unwrap_or("?"))
}

/// Who this computer is to that server, if its login is still good.
fn known(address: &str, author: &Author) -> Result<Option<Value>, Problem> {
    let logins = Logins::read()?;
    let Some(key) = logins.keys.get(address) else { return Ok(None) };
    let client = Client::new(address, key, &locate::instance(author)?, author.model.as_deref());
    match client.map_err(Error::Address)?.get("/v1/me") {
        Ok(me) => Ok(Some(me)),
        Err(refusal) if refusal.code == "no_key" => Ok(None),
        Err(refusal) => Err(refusal.into()),
    }
}

/// The same line can be pasted twice, and nobody shall type a code for nothing.
fn already(address: &str, me: &Value) -> Said {
    let text = format!(
        "This computer is logged in already: {}. Nothing was changed.\nTo log in as someone else, give their key on \
         standard input, or end this login on the page {address}/agents first.\nNext:\n  factkeep inbox\n",
        who(address, me),
    );
    Said::new(text, about(json!({"address": address, "already": true}), me))
}

/// Asks the server who a key is. The own key of a person is swapped for one that cannot decide.
fn with_key(address: &str, key: &str, computer: Option<&str>, author: &Author) -> Result<Entered, Problem> {
    let client = Client::new(address, key, &locate::instance(author)?, author.model.as_deref())
        .map_err(Error::Address)?;
    let me: Value = client.get("/v1/me")?;
    let is_person = me["name"].as_str().is_some_and(|name| name.starts_with("people/"));
    if !(is_person && me["parent"].is_null()) {
        if computer.is_some() {
            let help =
                "only a login with a person's own key gives this computer a name: leave --computer out";
            return Err(Error::Invalid(help.into()).into());
        }
        return Ok(Entered { key: key.to_owned(), me, is_new: false });
    }
    let made: Value = client.tell("/v1/login/computer", &named(computer)).map_err(|refusal| {
        if refusal.code != "not_found" {
            return Problem::from(refusal);
        }
        let help = "this server is older than this program and cannot log in a computer, so your key was not \
                    kept: update the server, or set FACTKEEP_KEY for each command";
        Problem::new("network", help)
    })?;
    Ok(Entered { key: secret(&made)?, me: made["key"].clone(), is_new: true })
}

fn named(computer: Option<&str>) -> Value {
    computer.map_or_else(|| json!({}), |computer| json!({"computer": computer}))
}

enum Joined {
    Entered(Entered),
    /// A key came while the code was shown.
    Key(String),
}

/// Shows a code, and waits until a person has typed it on the page of the server.
fn join(
    stranger: &Client,
    computer: Option<&str>,
    coming: Option<Coming>,
    words: &dyn Fn(&str, &str) -> String,
) -> Result<Joined, Problem> {
    let address = stranger.address();
    let asked: Value = stranger.tell("/v1/join", &named(computer)).map_err(|refusal| {
        if refusal.code != "no_key" {
            return Problem::from(refusal);
        }
        let help = format!("this server is older than this program and has no codes: {WHERE}");
        Problem::new("network", help)
    })?;
    let (Some(code), Some(secret_)) = (asked["code"].as_str(), asked["secret"].as_str()) else {
        return Err(Problem::new("network", "the server gave no code: update the server, and try again"));
    };
    let shown = words(address, &visible(code));
    // At once, because whoever runs this has to show it to someone.
    let mut out = std::io::stderr().lock();
    let _ = out.write_all(shown.as_bytes()).and_then(|()| out.flush());
    drop(out);

    let began = Instant::now();
    while began.elapsed() < MOST {
        match &coming {
            Some(coming) => match coming.recv_timeout(AGAIN) {
                Ok(key) => return Ok(Joined::Key(key)),
                Err(RecvTimeoutError::Timeout) => {}
                // It ended without a key.
                Err(RecvTimeoutError::Disconnected) => std::thread::sleep(AGAIN),
            },
            None => std::thread::sleep(AGAIN),
        }
        let mut heard: Value = match stranger.ask("/v1/join/wait", &json!({"secret": secret_})) {
            Ok(heard) => heard,
            // The network may come back while the code still works.
            Err(refusal) if matches!(&*refusal.code, "network" | "busy") => continue,
            Err(refusal) => return Err(refusal.into()),
        };
        match heard["state"].as_str() {
            Some("waiting") => {}
            Some("allowed") => {
                let me = heard["key"].take();
                return Ok(Joined::Entered(Entered { key: secret(&heard)?, me, is_new: true }));
            }
            Some("refused") => {
                let help = format!(
                    "the person refused this computer, and its code works no more: ask them, and then run `factkeep \
                     login {address}` again"
                );
                return Err(Problem::new("forbidden", help));
            }
            _ => {
                return Err(Problem::new(
                    "network",
                    "the server gave no answer that this program knows: update it",
                ));
            }
        }
    }
    Err(Problem::new(
        "network",
        format!("nobody let this computer in: run `factkeep login {address}` again for a new code"),
    ))
}

/// Gives an agent a key of its own, or finds the one that it has here. `binds` says whether this session is that agent
/// from now on, unless a name is set for the command. `copy` is the name of the window, if it just got one.
pub fn agent(
    name: &Key,
    copy: Option<&str>,
    address: Option<&str>,
    typed: Option<&str>,
    here: &Path,
    author: &Author,
    binds: bool,
) -> Result<Said, Problem> {
    let address = match address {
        Some(address) => Address::parse(address, here)?,
        None => locate::locate(typed, here)?.address,
    };
    let Address::Remote(server) = address else {
        let help = format!("only a server has logins: on your own store, set FACTKEEP_AGENT={name}");
        return Err(Error::Invalid(help).into());
    };
    let instance = copy.map_or_else(|| locate::instance(author), |copy| Ok(copy.to_owned()))?;
    let client = |key: &str| Client::new(&server, key, &instance, author.model.as_deref());
    let named = locate::named_agent()?;
    let me = Agents::change(&server, |place| {
        let logins = Logins::read()?;
        let kept = logins.keys.get(&server).ok_or_else(|| {
            let help = format!(
                "no person is logged in to {server} on this computer: run `factkeep login {server}`. It shows a \
                 code: show it to the person you work for, who types it at {server}/start"
            );
            Problem::new("no_key", help)
        })?;
        let owner = client(kept).map_err(Error::Address)?;
        let person: Value = owner.get("/v1/me")?;
        let known = match place.keys.get(name) {
            Some(key) => match client(key).map_err(Error::Address)?.get::<Value>("/v1/me") {
                Ok(me) => Some(me)
                    .filter(|me| me["owner"] == person["name"] && me["workspace"] == person["workspace"]),
                Err(refusal) if refusal.code == "no_key" => None,
                Err(refusal) => return Err(refusal.into()),
            },
            None => None,
        };
        let me = if let Some(me) = known {
            me
        } else {
            let made: Value =
                owner.tell("/v1/login/agent", &json!({"as": name})).map_err(|mut refusal| {
                    refusal.message = whole_pages(&server, &refusal.message);
                    refusal
                })?;
            place.keys.insert(name.clone(), secret(&made)?);
            made["key"].clone()
        };
        // Helpers that share a session say who they are, and leave the session to the agent they help.
        if let (true, None, Some(session)) = (binds, &named, &author.session) {
            place.remember(session, name.clone());
            Mark::keep(session, &server, name, place)?;
        }
        Ok(me)
    })
    .map_err(|mut problem| {
        if problem.code == "storage" {
            problem.message += &format!(
                ". If you may write only in your own folder, ask your person to run `factkeep login --as {name}` in \
                 their own terminal, and set FACTKEEP_AGENT={name} for each of your commands"
            );
        }
        problem
    })?;
    let word = |name: &str| visible(me[name].as_str().unwrap_or("?"));
    let mut text = format!(
        "You are {name} on {server}, for {}. You may {}, in the workspace {}\n",
        word("owner"),
        word("role"),
        called(&me)
    );
    if locate::variable("FACTKEEP_KEY")?.is_some() {
        text += "FACTKEEP_KEY is set and counts more than this login: unset it.\n";
    }
    let is_known = named.as_ref().map_or(author.session.is_some(), |named| named == name);
    if !is_known {
        text += &format!("Set FACTKEEP_AGENT={name} for each command, or none knows that it is you.\n");
    }
    text += "Next:\n  factkeep inbox\n";
    Ok(Said::new(text, about(json!({"address": server}), &me)))
}

fn secret(made: &Value) -> Result<String, Problem> {
    let secret = made["secret"].as_str().map(str::to_owned);
    secret
        .ok_or_else(|| Problem::new("network", "the server gave no login: update the server, and try again"))
}

/// Adds who this is, and never the key.
fn about(mut json: Value, me: &Value) -> Value {
    for name in ["name", "role", "workspace", "ends_at", "owner"] {
        if !me[name].is_null() || name == "ends_at" {
            json[name] = me[name].clone();
        }
    }
    json
}
