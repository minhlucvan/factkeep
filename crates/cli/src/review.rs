//! Starts the review app for a person at a terminal.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use factkeep_app::{Address, AnyStore, Error, worker};
use factkeep_contract::{
    At, Author, Changed, Clock, Commit, CommitId, Committed, Key, Page, Record, Store, StoreError,
};
use factkeep_review::{App, Options, StartError, start};
use factkeep_team::Team;
use factkeep_team::shapes::{Role, Who};
use serde_json::json;

use crate::{Said, settings};

/// What the person typed, or what stands in for it.
pub struct Review {
    pub by: Option<String>,
    pub files: Option<PathBuf>,
    /// The address as the person knows it.
    pub named: String,
    pub utc_offset: i32,
}

/// The store as the app writes it. A no can open a step of a run again, and only the team knows the rule.
struct Decides {
    store: Arc<AnyStore>,
    team: Team<AnyStore>,
    who: Who,
}

impl Decides {
    fn new(store: AnyStore, by: &str, clock: Clock) -> Result<Self, Error> {
        // The app takes any name, also one of which no key can be made. The decision itself has the name as it is.
        let name = worker(&Author { person: Some(by.to_owned()), ..Author::default() })
            .map_or_else(|| Key::parse("people/someone"), Ok)
            .map_err(|error| Error::Invalid(error.to_string()))?;
        let store = Arc::new(store);
        let who = Who { name, role: Role::Approve, instance: "review".into(), chosen: true, model: None };
        Ok(Self { team: Team::new(Arc::clone(&store), clock), store, who })
    }
}

impl Store for Decides {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.store.get_many(keys, at).await
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.store.history(keys, at).await
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.store.scan(scope, page, at).await
    }

    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        commit.check_only_writes()?;
        let Commit { writes, expected, by, .. } = commit;
        self.team.write_sealed(&self.who, writes, expected, by).await.map_err(|error| match error {
            factkeep_team::Error::Store(error) => error,
            other => StoreError::Backend(other.to_string()),
        })
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        self.store.changed(after, limit).await
    }
}

/// Starts the app over an open store. It runs until what this returns is dropped.
pub fn review(store: AnyStore, address: &Address, asked: Review, clock: Clock) -> Result<(Said, App), Error> {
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
        Address::Remote(server) => {
            return Err(Error::Address(format!(
                "a server has its own page for this: open {server} in your browser"
            )));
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
    let seal_key = settings::folder()?.join("seal");
    let options = Options {
        port: 0,
        by: by.clone(),
        store: name(place)?,
        utc_offset,
        seal_key,
        files,
        mandate: factkeep_team::mandate_from,
    };
    let store = Decides::new(store, &by, clock)?;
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
