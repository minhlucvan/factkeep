//! One open workspace, and the store that a caller gets of it.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use factkeep_app::Error;
use factkeep_contract::{
    At, Author, Changed, Clock, CommitId, Committed, Expected, Key, Page, Record, Status, Store, StoreError,
    Write,
};
use factkeep_review::Room;
use factkeep_store_sqlite::SqliteStore;
use factkeep_team::Team;
use factkeep_team::shapes::{Role, Who};
use serde_json::Value;
use tokio::sync::watch;

use crate::files::{Files, Sha, parts};
use crate::folder::{FACTS, FILES};

/// The facts, files and tasks behind one kind of key.
pub(crate) struct Workspace {
    pub store: Arc<Told>,
    pub files: Arc<Files>,
    pub team: Team<Told>,
    /// What everyone who looks at its artifacts in a browser shares.
    pub room: Arc<Room>,
    /// The last commit that the web app has heard of. It may be behind, and never ahead.
    pub seen: AtomicU64,
}

impl Workspace {
    pub(crate) fn open(path: &Path, clock: &Clock) -> Result<Self, Error> {
        let store = Arc::new(Told {
            store: SqliteStore::open(&path.join(FACTS), clock.clone())?,
            news: watch::Sender::new(()),
        });
        let files = Arc::new(Files::open(&path.join(FILES))?);
        let kept = Arc::clone(&files);
        let team = Team::new(Arc::clone(&store), clock.clone())
            .with_files(move |key, value| missing(&kept, key, value).map_or(Ok(()), Err));
        let kept = Arc::clone(&files);
        let read = Box::new(move |sha: &str, size: u64| match Sha::parse(sha) {
            Some(sha) => kept.small(&sha, size),
            None => Ok(None),
        });
        // Only a key of a person can write below `sys/`, and its name goes on the commit: see `Guarded`.
        let room = Arc::new(Room::with_proved_authors(factkeep_review::Files::kept(read, "/v1/files/")));
        Ok(Self { store, files, team, room, seen: AtomicU64::new(0) })
    }
}

/// Says which file of an artifact was not sent, if one is missing.
fn missing(files: &Files, key: &Key, value: &Value) -> Option<String> {
    let gone =
        parts(value).into_iter().find(|part| !Sha::parse(&part.sha256).is_some_and(|sha| files.has(&sha)))?;
    Some(format!(
        "`{key}` names the file {} with the SHA-256 {}, which is not here: send its bytes first, then this again",
        gone.name, gone.sha256
    ))
}

/// A store that tells those who wait when something was written.
pub(crate) struct Told {
    store: SqliteStore,
    news: watch::Sender<()>,
}

impl Told {
    pub(crate) fn news(&self) -> watch::Receiver<()> {
        self.news.subscribe()
    }
}

impl Store for Told {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.store.get_many(keys, at).await
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.store.history(keys, at).await
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.store.scan(scope, page, at).await
    }

    async fn commit(
        &self,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        by: Author,
    ) -> Result<Committed, StoreError> {
        let done = self.store.commit(writes, expected, by).await?;
        self.news.send_replace(());
        Ok(done)
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        self.store.changed(after, limit).await
    }
}

/// The store as one caller may use it. Whoever writes through it needs no check of their own.
///
/// It refuses what the role may not write, and puts the name of the key on every commit.
pub struct Guarded {
    store: Arc<Told>,
    files: Arc<Files>,
    who: Who,
}

impl Guarded {
    pub(crate) fn new(workspace: &Workspace, who: Who) -> Self {
        Self { store: Arc::clone(&workspace.store), files: Arc::clone(&workspace.files), who }
    }

    fn check(&self, Write { key, fact }: &Write) -> Result<(), StoreError> {
        let refuse = |problem: String| Err(StoreError::NotAllowed(problem));
        let below = |place: &str| key.as_str().starts_with(place);
        if self.who.role == Role::Read {
            return refuse("your key may only read: ask for a key that may work".into());
        }
        if below("sys/tasks/") || below("sys/locks/") {
            return refuse(format!("`{key}` belongs to the tasks: use claim, push, assign and the like"));
        }
        if self.who.role == Role::Work {
            if below("sys/") {
                return refuse(format!("`{key}` belongs to the people of this workspace: use another key"));
            }
            if fact.status != Status::Proposed {
                return refuse(format!(
                    "your key may only propose, and `{key}` is {}: give it the status `proposed`",
                    json(&fact.status)
                ));
            }
        }
        missing(&self.files, key, &fact.value).map_or(Ok(()), |problem| Err(StoreError::NotAllowed(problem)))
    }
}

fn json(status: &Status) -> String {
    serde_json::to_string(status).unwrap_or_default().trim_matches('"').to_owned()
}

/// The author of what this caller writes. The name is proved by the key. The rest is what the caller says.
pub(crate) fn author(who: &Who, said: Author) -> Author {
    let name = Some(who.name.to_string());
    let (agent, person) = if who.name.as_str().starts_with("people/") { (None, name) } else { (name, None) };
    Author {
        agent,
        person,
        model: said.model.or_else(|| who.model.clone()),
        session: said.session.or_else(|| Some(who.instance.clone())),
    }
}

impl Store for Guarded {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.store.get_many(keys, at).await
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.store.history(keys, at).await
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.store.scan(scope, page, at).await
    }

    async fn commit(
        &self,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        by: Author,
    ) -> Result<Committed, StoreError> {
        if self.who.role == Role::Read {
            return Err(StoreError::NotAllowed("your key may only read: ask for a key that may work".into()));
        }
        writes.iter().try_for_each(|write| self.check(write))?;
        self.store.commit(writes, expected, author(&self.who, by)).await
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        self.store.changed(after, limit).await
    }
}
