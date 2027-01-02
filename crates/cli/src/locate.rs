//! Which store a command means, and the key to it.

use std::path::Path;

use factkeep_app::{Address, AnyStore, Error, Project, visible, worker};
use factkeep_contract::{Author, Clock, Key};
use factkeep_store_remote::{Client, RemoteStore};
use factkeep_team::workspace::{From, Workspace};
use serde_json::Value;

use crate::problem::Problem;
use crate::settings::{self, Agents, Logins, Mark};

/// A store that was named.
pub struct Located {
    pub address: Address,
    /// The address as the person knows it.
    pub named: String,
    /// How many minutes days are ahead of UTC, if the store does not say so.
    pub utc_offset: i32,
    /// The project around this folder, if there is one.
    pub project: Option<Project>,
}

pub fn variable(name: &str) -> Result<Option<String>, Error> {
    let Some(value) = std::env::var_os(name).filter(|value| !value.is_empty()) else { return Ok(None) };
    let value = value.into_string();
    value.map(Some).map_err(|_| Error::Address(format!("{name} is not readable text: set it again")))
}

/// The store on the command line, or else in the environment.
pub fn named_store(typed: Option<&str>) -> Result<Option<String>, Error> {
    match typed {
        Some(typed) => Ok(Some(typed.to_owned())),
        None => variable("FACTKEEP_STORE"),
    }
}

/// Finds the store: the one that is named, or that of the task or the project around this folder, or the server of
/// the last login.
pub fn locate(typed: Option<&str>, here: &Path) -> Result<Located, Problem> {
    // A mistake in the project file always stops the command.
    let project = Project::find(here)?;
    let utc_offset = project.as_ref().map_or(0, |project| project.utc_offset);
    let (named, base) = if let Some(named) = named_store(typed)? {
        (named, here.to_owned())
    } else if let Some((folder, list)) = Workspace::around(here)? {
        (list.from.store, folder)
    } else if let Some(project) = &project {
        (project.store.clone(), project.folder.clone())
    } else if let Some(last) = Logins::read()?.last {
        (last, here.to_owned())
    } else {
        return Err(no_store().into());
    };
    Ok(Located { address: Address::parse(&named, &base)?, named, utc_offset, project })
}

pub fn no_store() -> Error {
    Error::Project(
        "no store is named: start a project with `factkeep init --store vault://./knowledge`, log in to a server \
         with `factkeep login https://YOUR.SERVER`, or pass --store"
            .into(),
    )
}

/// The running copy: as given, or the window, or one name for this person on this computer.
pub fn instance(author: &Author) -> Result<String, Error> {
    let given = variable("FACTKEEP_INSTANCE")?.or_else(|| author.session.as_deref().map(window_of));
    Ok(given.unwrap_or_else(settings::instance))
}

/// The name of the window of a session, which is that of its first one.
pub fn window_of(session: &str) -> String {
    // A mark that cannot be read is told of where it counts.
    let marked = Mark::of(session).ok().flatten().and_then(|mark| mark.instance);
    marked.unwrap_or_else(|| session.to_owned())
}

/// The running copy in the folder of a task: the one that claimed it, or this window if it took the place of that one.
pub fn instance_of(from: &From, address: &Address, author: &Author) -> Result<String, Error> {
    let own = instance(author)?;
    let is_ours = match (address, &from.agent) {
        (Address::Remote(server), Some(agent)) if own != from.instance => {
            settings::has_place_of(server, agent, &from.instance, &own)?
        }
        _ => false,
    };
    Ok(if is_ours { own } else { from.instance.clone() })
}

/// The running copy that writes from this folder. In the folder of a task that is not finished, it is the one that
/// claimed the task, as for a push: else a new session would leave the scope of the task it works on.
pub fn instance_at(here: &Path, address: &Address, author: &Author) -> Result<String, Problem> {
    if let Some((root, list)) = Workspace::around(here)?.filter(|(_, list)| !list.finished)
        && Address::parse(&list.from.store, &root)? == *address
    {
        return Ok(instance_of(&list.from, address, author)?);
    }
    Ok(instance(author)?)
}

/// The key for one command, and which agent it belongs to if that agent logged in on this computer.
struct Access {
    key: String,
    agent: Option<Key>,
}

/// The key for exactly this server.
///
/// A project file or the folder of a task may come from someone else, and so may the address in it. So the key in the
/// environment goes only to a server that this person named, on the command line, in the environment or by a login.
fn access(address: &str, typed: Option<&str>, here: &Path, author: &Author) -> Result<Access, Problem> {
    let logins = Logins::read()?;
    let is_it = |named: &str| named.trim_end_matches('/') == address;
    let own = named_store(typed)?.is_some_and(|named| is_it(&named))
        || logins.last.as_deref().is_some_and(is_it)
        || logins.keys.contains_key(address);
    if let Some(key) = if own { variable("FACTKEEP_KEY")? } else { None } {
        return Ok(Access { key, agent: None });
    }
    let kept = logins.keys.get(address).ok_or_else(|| {
        Problem::new("no_key", format!("there is no key for {address}: run `factkeep login {address}` first"))
    })?;
    let place = Agents::at(address)?;
    let puller = puller(address, here)?;
    let named = puller.or(named_agent()?);
    let agent = named.as_ref().or_else(|| place.agent_of(author.session.as_deref()?));
    if let Some((agent, key)) = agent.and_then(|agent| place.keys.get_key_value(agent)) {
        return Ok(Access { key: key.clone(), agent: Some(agent.clone()) });
    }
    let is_agent = agent.is_some() || author.agent.is_some() || author.session.is_some();
    if is_agent && is_of_a_person(place.login.as_ref(), address, kept)? {
        return Err(no_agent(agent, author));
    }
    Ok(Access { key: kept.clone(), agent: None })
}

/// The agent that pulled the task around this folder from this server.
fn puller(address: &str, here: &Path) -> Result<Option<Key>, Problem> {
    let Some((root, list)) = Workspace::around(here)? else { return Ok(None) };
    let is_from_here =
        matches!(Address::parse(&list.from.store, &root)?, Address::Remote(from) if from == address);
    Ok(list.from.agent.filter(|_| is_from_here))
}

/// The agent that `FACTKEEP_AGENT` names, written as a server knows it.
pub fn named_agent() -> Result<Option<Key>, Error> {
    let Some(name) = variable("FACTKEEP_AGENT")? else { return Ok(None) };
    agent(&name).map(Some)
}

/// The name of an agent, with its place in front if that was left out.
pub fn agent(name: &str) -> Result<Key, Error> {
    let author = Author { agent: Some(name.to_owned()), ..Author::default() };
    worker(&author).ok_or_else(|| {
        Error::Invalid(format!(
            "`{}` cannot be the name of an agent: use letters from a to z, digits and `-`",
            visible(name)
        ))
    })
}

/// Whether the key that was kept is that of a person. A program from before kept no name with it.
fn is_of_a_person(login: Option<&Key>, address: &str, key: &str) -> Result<bool, Problem> {
    let name = match login {
        Some(name) => name.to_string(),
        None => {
            let client = Client::new(address, key, "cli", None).map_err(Error::Address)?;
            client.get::<Value>("/v1/me")?["name"].as_str().unwrap_or_default().to_owned()
        }
    };
    Ok(!name.starts_with("agents/"))
}

fn no_agent(agent: Option<&Key>, author: &Author) -> Problem {
    let name = agent.map_or("agents/YOUR-NAME", Key::as_str);
    let mut message = format!(
        "you are an agent and have not logged in, so nothing was done in the name of your owner: run `factkeep \
         login --as {name}`"
    );
    if agent.is_none() && author.session.is_none() {
        message += &format!(", and set FACTKEEP_AGENT={name} for each command");
    }
    Problem::new("no_agent", message)
}

/// A client for a server, and which agent it is for if that agent logged in on this computer.
pub fn client(
    address: &str,
    typed: Option<&str>,
    here: &Path,
    author: &Author,
    instance: &str,
) -> Result<(Client, Option<Key>), Problem> {
    let Access { key, agent } = access(address, typed, here, author)?;
    let client = Client::new(address, &key, instance, author.model.as_deref()).map_err(Error::Address)?;
    Ok((client, agent))
}

/// A client for a door that only a person's own key or the login of their computer may open, never an agent's key.
///
/// The doors that resolve an agent's access or a launch are such doors. A key in `FACTKEEP_KEY` counts only for the store that it
/// names, as everywhere else.
pub fn vault_client(address: &str, typed: Option<&str>, instance: &str) -> Result<Client, Problem> {
    let logins = Logins::read()?;
    let is_it = |named: &str| named.trim_end_matches('/') == address;
    let named = named_store(typed)?.is_some_and(|named| is_it(&named))
        || logins.last.as_deref().is_some_and(is_it)
        || logins.keys.contains_key(address);
    let given = if named { variable("FACTKEEP_KEY")? } else { None };
    let key = match given {
        Some(key) => key,
        None => logins
            .keys
            .get(address)
            .or_else(|| logins.keys.get(address.trim_end_matches('/')))
            .cloned()
            .ok_or_else(|| {
                Problem::new(
                    "no_key",
                    format!(
                        "this computer has no login of a person for {address}: run `factkeep login {address}` first"
                    ),
                )
            })?,
    };
    Client::new(address, &key, instance, None).map_err(Error::Address).map_err(Problem::from)
}

/// The login of this computer for a server, for the doors that resolve an agent's access. It is always the login of a person's
/// computer, never the key of an agent.
pub fn computer_client(address: &str, instance: &str) -> Result<Client, Problem> {
    let logins = Logins::read()?;
    let key = logins
        .keys
        .get(address)
        .or_else(|| logins.keys.get(address.trim_end_matches('/')))
        .cloned()
        .ok_or_else(|| {
            Problem::new(
                "no_key",
                format!(
                    "this computer has no login for {address}: a person must log it in with `factkeep login {address}` or \
                     `factkeep runner setup`"
                ),
            )
        })?;
    Client::new(address, &key, instance, None).map_err(Error::Address).map_err(Problem::from)
}

/// A client for this agent, with the key that it got by its own login on this computer. No other key counts here.
pub fn client_of(agent: &Key, address: &str, instance: &str) -> Result<Option<Client>, Problem> {
    let place = Agents::at(address)?;
    let client = place.keys.get(agent).map(|key| Client::new(address, key, instance, None));
    Ok(client.transpose().map_err(Error::Address)?)
}

/// Opens the store at an address, as this running copy.
pub fn open(
    address: &Address,
    typed: Option<&str>,
    here: &Path,
    author: &Author,
    instance: Option<&str>,
    clock: Clock,
) -> Result<AnyStore, Problem> {
    match address {
        Address::Remote(server) => {
            let instance = instance.map_or_else(|| self::instance(author), |given| Ok(given.to_owned()))?;
            Ok(AnyStore::Remote(RemoteStore::new(client(server, typed, here, author, &instance)?.0)))
        }
        _ => Ok(AnyStore::open(address, clock)?),
    }
}
