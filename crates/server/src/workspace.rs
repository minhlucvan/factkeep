//! One open workspace, and the store that a caller gets of it.

use std::io::{self, Read as _};
use std::path::Path;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, PoisonError, RwLock};

use factkeep_app::Error;
use factkeep_contract::{
    At, Author, Changed, Clock, CommitId, Committed, Expected, Key, Page, Record, Status, Store, StoreError,
    Write,
};
use factkeep_review::Room;
use factkeep_store_sqlite::SqliteStore;
use factkeep_team::Team;
use factkeep_team::files::Files;
use factkeep_team::shapes::{Role, Who};
use pollster::block_on;
use serde::Serialize;
use serde_json::Value;
use tokio::sync::{Semaphore, watch};

use crate::files::parts;
use crate::folder::{FACTS, FILES, make_private};
use crate::refused::Refused;

/// How much work of one workspace runs at once.
const IN_A_WORKSPACE: usize = 32;
/// How many facts are read at once, before anyone looks how large they are.
const PART: usize = 10;
/// The most bytes that an answer with facts may have.
const MOST_ANSWER: usize = 64 * 1024 * 1024;

/// The facts, files and tasks behind one kind of key.
pub(crate) struct Workspace {
    pub store: Arc<Told>,
    pub files: Arc<Files>,
    pub team: Team<Told>,
    /// What everyone who looks at its artifacts in a browser shares.
    pub room: Arc<Room>,
    /// The last commit that the web app has heard of. It may be behind, and never ahead.
    pub seen: AtomicU64,
    /// Bounds the threads that one team can hold, so that the others go on.
    pub turns: Arc<Semaphore>,
}

impl Workspace {
    pub(crate) fn open(path: &Path, clock: &Clock) -> Result<Self, Error> {
        let store = Arc::new(Told {
            store: SqliteStore::open(&path.join(FACTS), clock.clone())?,
            news: watch::Sender::new(0),
            still: RwLock::new(()),
        });
        let place = path.join(FILES);
        make_private(&place)?;
        let files = Files::open_alone(&place)
            .map_err(|error| Error::Address(format!("{}: {error}", place.display())))?;
        let files = Arc::new(files);
        let kept = Arc::clone(&files);
        let team = Team::new(Arc::clone(&store), clock.clone())
            .with_files(move |key, value| missing(&kept, key, value).map_or(Ok(()), Err));
        let kept = Arc::clone(&files);
        let read = Box::new(move |sha: &str, size: u64| {
            let Some((file, found)) =
                kept.get(&sha.parse().map_err(io::Error::other)?).map_err(io::Error::other)?
            else {
                return Ok(None);
            };
            if found != size {
                return Err(io::ErrorKind::InvalidData.into());
            }
            let mut bytes = Vec::new();
            file.take(size).read_to_end(&mut bytes)?;
            Ok(Some(bytes))
        });
        // Only a key of a person can write below `sys/`, and its name goes on the commit: see `Guarded`.
        let room = Arc::new(Room::with_proved_authors(factkeep_review::Files::kept(read, "/v1/files/")));
        Ok(Self {
            store,
            files,
            team,
            room,
            seen: AtomicU64::new(0),
            turns: Arc::new(Semaphore::new(IN_A_WORKSPACE)),
        })
    }
}

/// Says what is wrong with an artifact, such as which of its files was not sent.
fn missing(files: &Files, key: &Key, value: &Value) -> Option<String> {
    let parts = match parts(value) {
        Ok(parts) => parts,
        Err(problem) => return Some(format!("`{key}`: {problem}")),
    };
    let gone = parts.into_iter().find(|part| !part.sha256.parse().is_ok_and(|hash| files.has(&hash)))?;
    Some(format!(
        "`{key}` names the file {} with the SHA-256 {}, which is not here: send its bytes first, then this again",
        gone.name, gone.sha256
    ))
}

/// A store that tells those who wait when something was written.
pub(crate) struct Told {
    store: SqliteStore,
    /// Counts the commits, so that those who wait can tell them apart.
    news: watch::Sender<u64>,
    /// Held to read by whoever reads in parts, so that all parts are of one moment.
    still: RwLock<()>,
}

impl Told {
    pub(crate) fn news(&self) -> watch::Receiver<u64> {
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
        // This store does its work at once and never waits, so the lock is not held over anything else.
        let done = {
            let _still = self.still.write().unwrap_or_else(PoisonError::into_inner);
            block_on(self.store.commit(writes, expected, by))?
        };
        self.news.send_modify(|count| *count += 1);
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
    reviews: bool,
}

impl Guarded {
    pub(crate) fn new(workspace: &Workspace, who: Who) -> Self {
        Self { store: Arc::clone(&workspace.store), files: Arc::clone(&workspace.files), who, reviews: false }
    }

    /// The same, which also takes reviews from someone who may accept. Only for the code that makes a review itself.
    pub(crate) fn with_reviews(self) -> Self {
        Self { reviews: true, ..self }
    }

    /// Reads many facts for an answer, but refuses before the answer is larger than this server can carry.
    pub(crate) fn read(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, Refused> {
        self.in_parts(keys, |part| block_on(self.store.get_many(part, at)))
    }

    /// The same for all versions.
    pub(crate) fn read_history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, Refused> {
        self.in_parts(keys, |part| block_on(self.store.history(part, at)))
    }

    fn in_parts<T: Serialize>(
        &self,
        keys: &[Key],
        read: impl Fn(&[Key]) -> Result<Vec<T>, StoreError>,
    ) -> Result<Vec<T>, Refused> {
        let _still = self.store.still.read().unwrap_or_else(PoisonError::into_inner);
        let (mut found, mut room) = (Vec::with_capacity(keys.len()), MOST_ANSWER);
        for part in keys.chunks(PART) {
            for one in read(part)? {
                room = room.checked_sub(size(&one)).ok_or_else(Refused::long_answer)?;
                found.push(one);
            }
        }
        Ok(found)
    }

    /// What changed, up to `limit` facts or as many as fit into an answer.
    pub(crate) fn read_changed(&self, after: CommitId, limit: usize) -> Result<Changed, Refused> {
        let _still = self.store.still.read().unwrap_or_else(PoisonError::into_inner);
        let (mut all, mut size_now) =
            (Changed { records: Vec::new(), unreadable: Vec::new(), upto: after }, 0);
        while all.records.len() < limit && size_now < MOST_ANSWER {
            let part = block_on(self.store.changed(all.upto, PART.min(limit - all.records.len())))?;
            let last = part.upto == all.upto;
            size_now += size(&part.records);
            all.records.extend(part.records);
            // A store that cannot tell when they changed names them in every part.
            let new = part.unreadable.into_iter().filter(|bad| !all.unreadable.contains(bad));
            let new: Vec<_> = new.collect();
            all.unreadable.extend(new);
            all.upto = part.upto;
            if last {
                break;
            }
        }
        Ok(all)
    }

    fn check(&self, Write { key, fact }: &Write) -> Result<(), StoreError> {
        let refuse = |problem: String| Err(StoreError::NotAllowed(problem));
        let within = |place: &str| is_within(key.as_str(), place);
        if self.who.role == Role::Read {
            return refuse("your key may only read: ask for a key that may work".into());
        }
        let may_review = self.reviews && self.who.role >= Role::Approve && within("sys/reviews");
        if within("sys") && !may_review {
            return refuse(not_yours(key.as_str()));
        }
        if self.who.role == Role::Work && fact.status != Status::Proposed {
            return refuse(format!(
                "your key may only propose, and `{key}` is {}: give it the status `proposed`",
                json(&fact.status)
            ));
        }
        missing(&self.files, key, &fact.value).map_or(Ok(()), |problem| Err(StoreError::NotAllowed(problem)))
    }
}

pub(crate) fn is_within(key: &str, place: &str) -> bool {
    key.strip_prefix(place).is_some_and(|rest| matches!(rest.as_bytes(), [] | [b'/', ..]))
}

/// What to do instead of writing below `sys`.
pub(crate) fn not_yours(key: &str) -> String {
    format!(
        "`{key}` belongs to Factkeep: use the calls for tasks, such as claim and push, and the page of the server \
         for reviews"
    )
}

/// How many bytes something has as JSON.
fn size(value: &impl Serialize) -> usize {
    struct Count(usize);
    impl std::io::Write for Count {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0 += bytes.len();
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut count = Count(0);
    // Counting never fails, and what cannot be written as JSON fails later, in the answer.
    let _ = serde_json::to_writer(&mut count, value);
    count.0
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
