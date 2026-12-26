//! Logs a computer or an agent in to a server, and keeps what the server gives for it.

use std::io::{BufRead, IsTerminal};
use std::path::Path;

use factkeep_app::{Address, Error, visible};
use factkeep_contract::{Author, Key};
use factkeep_store_remote::Client;
use serde_json::{Value, json};

use crate::args::Login;
use crate::problem::Problem;
use crate::settings::{Agents, Logins};
use crate::{Said, locate};

const WHERE: &str = "give the key on standard input, or in FACTKEEP_KEY";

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
        (Some(name), _) => agent(&locate::agent(name)?, address.as_deref(), typed, here, author),
        (None, Some(address)) => person(address, computer.as_deref(), author),
        (None, None) => {
            Err(Error::Invalid("name the server: factkeep login https://YOUR.SERVER".into()).into())
        }
    }
}

/// Reads the key that nobody else shall see.
fn given_key() -> Result<String, Problem> {
    let key = match std::env::var("FACTKEEP_KEY") {
        Ok(key) if !key.trim().is_empty() => key,
        _ => {
            if std::io::stdin().is_terminal() {
                eprintln!("Paste your key and press Enter. It is shown as you type:");
            }
            let mut line = String::new();
            std::io::stdin()
                .lock()
                .read_line(&mut line)
                .map_err(|error| Error::Invalid(format!("standard input cannot be read: {error}")))?;
            line
        }
    };
    let key = key.trim();
    if key.is_empty() {
        return Err(Error::Invalid(format!("there is no key: {WHERE}")).into());
    }
    Ok(key.to_owned())
}

/// Asks the server who this key is, and keeps the login. The own key of a person is swapped for one that cannot
/// decide, and is not kept.
fn person(address: &str, computer: Option<&str>, author: &Author) -> Result<Said, Problem> {
    let mut key = given_key()?;
    let client = Client::new(address, &key, &locate::instance(author)?, author.model.as_deref())
        .map_err(Error::Address)?;
    let mut me: Value = client.get("/v1/me")?;
    let is_person = me["name"].as_str().is_some_and(|name| name.starts_with("people/"));
    let is_own = is_person && me["parent"].is_null();
    if computer.is_some() && !is_own {
        let help = "only a login with a person's own key gives this computer a name: leave --computer out";
        return Err(Error::Invalid(help.into()).into());
    }
    if is_own {
        let ask = computer.map_or_else(|| json!({}), |computer| json!({"computer": computer}));
        let made: Value = client.tell("/v1/login/computer", &ask).map_err(|refusal| {
            if refusal.code != "not_found" {
                return Problem::from(refusal);
            }
            let help = "this server is older than this program and cannot log in a computer, so your key was not \
                        kept: update the server, or set FACTKEEP_KEY for each command";
            Problem::new("network", help)
        })?;
        key = secret(&made)?;
        me = made["key"].clone();
    }
    let file = Agents::change(client.address(), |place| {
        place.login = me["name"].as_str().and_then(|name| Key::parse(name).ok());
        let mut logins = Logins::read()?;
        logins.keys.insert(client.address().to_owned(), key);
        logins.last = Some(client.address().to_owned());
        Ok(logins.save()?)
    })?;
    let word = |name: &str| visible(me[name].as_str().unwrap_or("?"));
    let mut text = format!(
        "Logged in to {} as {}, who may {}, in the workspace {}\n",
        client.address(),
        word("name"),
        word("role"),
        word("workspace"),
    );
    text += &if is_own {
        format!(
            "This computer now has a login of its own, in {}. It decides nothing, and your own key is not kept.\n\
             You approve and answer in the browser: {}\n",
            file.display(),
            client.address()
        )
    } else {
        format!("Your key is in {}\n", file.display())
    };
    if is_own && computer.is_none() {
        text += "To give this computer a name in your list of logins, log in with --computer 'a name'.\n";
    }
    text += "Next:\n  factkeep inbox\n";
    let mut json = json!({"address": client.address(), "file": file});
    if is_own {
        json["decide_at"] = client.address().into();
    }
    Ok(Said::new(text, about(json, &me)))
}

/// Gives an agent a key of its own, or finds the one that it has here.
fn agent(
    name: &Key,
    address: Option<&str>,
    typed: Option<&str>,
    here: &Path,
    author: &Author,
) -> Result<Said, Problem> {
    let address = match address {
        Some(address) => Address::parse(address, here)?,
        None => locate::locate(typed, here)?.address,
    };
    let Address::Remote(server) = address else {
        let help = format!("only a server has logins: on your own store, set FACTKEEP_AGENT={name}");
        return Err(Error::Invalid(help).into());
    };
    let instance = locate::instance(author)?;
    let client = |key: &str| Client::new(&server, key, &instance, author.model.as_deref());
    let named = locate::named_agent()?;
    let me = Agents::change(&server, |place| {
        let logins = Logins::read()?;
        let kept = logins.keys.get(&server).ok_or_else(|| {
            let help = format!(
                "no person is logged in to {server} on this computer: ask the person you work for to run `factkeep \
                 login {server}` and give their key there"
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
            let made: Value = owner.tell("/v1/login/agent", &json!({"as": name}))?;
            place.keys.insert(name.clone(), secret(&made)?);
            made["key"].clone()
        };
        // Helpers that share a session say who they are, and leave the session to the agent they help.
        if let (None, Some(session)) = (&named, &author.session) {
            place.remember(session, name.clone());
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
        word("workspace")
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
