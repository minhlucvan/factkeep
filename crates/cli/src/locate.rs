//! Which store a command means, and the key to it.

use std::path::Path;

use factkeep_app::{Address, AnyStore, Error, Project};
use factkeep_contract::{Author, Clock};
use factkeep_store_remote::{Client, RemoteStore};
use factkeep_team::workspace::Workspace;

use crate::problem::Problem;
use crate::settings::{self, Logins};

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

fn variable(name: &str) -> Result<Option<String>, Error> {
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

/// The running copy: as given, or the session, or one name for this person on this computer.
pub fn instance(author: &Author) -> Result<String, Error> {
    let given = variable("FACTKEEP_INSTANCE")?.or_else(|| author.session.clone());
    Ok(given.unwrap_or_else(settings::instance))
}

/// The running copy that writes from this folder. In the folder of a task that is not finished, it is the one that
/// claimed the task, as for a push: else a new session would leave the scope of the task it works on.
pub fn instance_at(here: &Path, address: &Address, author: &Author) -> Result<String, Problem> {
    if let Some((root, list)) = Workspace::around(here)?.filter(|(_, list)| !list.finished)
        && Address::parse(&list.from.store, &root)? == *address
    {
        return Ok(list.from.instance);
    }
    Ok(instance(author)?)
}

/// The key for exactly this server.
///
/// A project file or the folder of a task may come from someone else, and so may the address in it. So the key in the
/// environment goes only to a server that this person named, on the command line, in the environment or by a login.
fn key(address: &str, typed: Option<&str>) -> Result<String, Problem> {
    let logins = Logins::read()?;
    let is_it = |named: &str| named.trim_end_matches('/') == address;
    let own = named_store(typed)?.is_some_and(|named| is_it(&named))
        || logins.last.as_deref().is_some_and(is_it)
        || logins.keys.contains_key(address);
    let given = if own { variable("FACTKEEP_KEY")? } else { None };
    given.or_else(|| logins.keys.get(address).cloned()).ok_or_else(|| {
        Problem::new("no_key", format!("there is no key for {address}: run `factkeep login {address}` first"))
    })
}

/// A client for a server.
pub fn client(
    address: &str,
    typed: Option<&str>,
    author: &Author,
    instance: &str,
) -> Result<Client, Problem> {
    let key = key(address, typed)?;
    Client::new(address, &key, instance, author.model.as_deref())
        .map_err(|problem| Error::Address(problem).into())
}

/// Opens the store at an address, as this running copy.
pub fn open(
    address: &Address,
    typed: Option<&str>,
    author: &Author,
    instance: Option<&str>,
    clock: Clock,
) -> Result<AnyStore, Problem> {
    match address {
        Address::Remote(server) => {
            let instance = instance.map_or_else(|| self::instance(author), |given| Ok(given.to_owned()))?;
            Ok(AnyStore::Remote(RemoteStore::new(client(server, typed, author, &instance)?)))
        }
        _ => Ok(AnyStore::open(address, clock)?),
    }
}
