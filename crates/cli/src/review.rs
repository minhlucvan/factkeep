//! Starts the review app for a person at a terminal.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use factkeep_app::{Address, AnyStore, Error};
use factkeep_review::{App, Options, StartError, start};
use serde_json::json;

use crate::Said;

/// What the person typed, or what stands in for it.
pub struct Review {
    pub by: Option<String>,
    pub files: Option<PathBuf>,
    /// The address as the person knows it.
    pub named: String,
    pub utc_offset: i32,
}

/// Starts the app over an open store. It runs until what this returns is dropped.
pub fn review(store: AnyStore, address: &Address, asked: Review) -> Result<(Said, App), Error> {
    let Review { by, files, named, utc_offset } = asked;
    let by = by.ok_or_else(|| {
        invalid("nobody is named, and each decision carries a name: add --by and your name, or set FACTKEEP_PERSON")
    })?;
    let place = match address {
        Address::Memory => {
            let problem =
                "`memory://` forgets everything when the command ends: use `vault://` or `sqlite://`";
            return Err(Error::Address(problem.into()));
        }
        Address::Sqlite(place) | Address::Vault(place) => place,
    };
    if let Some(folder) = files.as_ref().filter(|folder| !folder.is_dir()) {
        return Err(Error::Invalid(format!("there is no folder {}: check --files", folder.display())));
    }
    // This stops an agent that tries the command. It does not stop one that sets out to deceive.
    if !std::io::stdout().is_terminal() {
        return Err(invalid(
            "the review app is for a person: its link lets whoever has it decide in their name, so it is shown \
             only at a terminal. Ask the person to run `factkeep review` there",
        ));
    }
    let seal_key = settings()?.join("seal");
    let options = Options { port: 0, by: by.clone(), store: name(place)?, utc_offset, seal_key, files };
    let app =
        start(Arc::new(store), options).map_err(|error: StartError| Error::Invalid(error.to_string()))?;
    let text = format!(
        "Reviewing {named} as {by}. Open this link in your browser:\n\n  {}\n\n\
         Keep it to yourself: whoever has it can decide in your name.\nPress Ctrl+C to stop.\n",
        app.link()
    );
    let json = json!({"link": app.link(), "store": named, "by": by});
    Ok((Said::new(text, json), app))
}

fn invalid(problem: &str) -> Error {
    Error::Invalid(problem.into())
}

/// Tells this store from every other one: its place on this computer, however the address was written. An approval
/// counts only in the store with this name.
fn name(place: &Path) -> Result<String, Error> {
    let place = place
        .canonicalize()
        .map_err(|error| Error::Address(format!("{} cannot be used: {error}", place.display())))?;
    // Not `display`, which could give two places one name.
    Ok(format!("{place:?}"))
}

/// The person's own folder for Factkeep, which is in no store and no repository.
fn settings() -> Result<PathBuf, Error> {
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|folder| folder.is_absolute());
    let found = if cfg!(windows) {
        folder("APPDATA")
    } else {
        folder("XDG_CONFIG_HOME").or_else(|| Some(folder("HOME")?.join(".config")))
    };
    let missing = if cfg!(windows) { "APPDATA" } else { "HOME" };
    found.map(|folder| folder.join("factkeep")).ok_or_else(|| {
        Error::Invalid(format!("there is no place for your seal key: set {missing} to your folder"))
    })
}
