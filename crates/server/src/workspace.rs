//! One open workspace, and the store that a caller gets of it.

use std::io::{self, Read as _};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard};

use factkeep_app::Error;
use factkeep_contract::{
    Artifact, At, Changed, Clock, Commit, CommitId, Committed, Folder, HandIn, Key, Lock, Message, Page,
    Record, Review, Store, StoreError, Suggestion, is_desk,
};
use factkeep_review::Room;
use factkeep_store_sqlite::SqliteStore;
use factkeep_team::Team;
use factkeep_team::files::Files;
use factkeep_team::shapes::Who;
use pollster::block_on;
use serde::Serialize;
use serde_json::Value;
use tokio::sync::watch;

use crate::acting::Acting;
use crate::files::parts;
use crate::folder::{FACTS, FILES, make_private};
use crate::index::{Bell, FileWords, Follower, ReadFiles};
use crate::keys::Keys;
use crate::load::{Line, Turns};
use crate::news::ring::Feed;
use crate::refused::Refused;

/// How many facts are read at once, before anyone looks how large they are.
const PART: usize = 10;
/// The most bytes that an answer with facts may have.
const MOST_ANSWER: usize = 64 * 1024 * 1024;

/// The facts, files and tasks behind one kind of key.
pub(crate) struct Workspace {
    pub store: Arc<ReadOnly>,
    pub files: Arc<Files>,
    pub team: Arc<Team<Told>>,
    /// Does what kinds do by themselves.
    _acting: Acting,
    /// What the lists and the search read.
    pub(crate) index: Follower,
    /// What everyone who looks at its artifacts in a browser shares.
    pub room: Arc<Room>,
    /// The last commit that the web app has heard of. It may be behind, and never ahead.
    pub seen: AtomicU64,
    /// What changed, for all who listen.
    pub(crate) feed: Feed,
    /// Bounds the threads that one team can hold.
    pub(crate) turns: Turns,
    /// Where the searches of its agents wait.
    pub(crate) line: Line,
    /// The routes, each agent's access and the use of Access. Its file is made when Access first reads it.
    pub(crate) settings: crate::access::Settings,
}

impl Workspace {
    /// Opens the one in this folder. `place` is where its pages and files are on the server.
    /// `keys` say who looks after an agent.
    pub(crate) fn open(path: &Path, place: &str, clock: &Clock, keys: &Arc<Keys>) -> Result<Self, Error> {
        let store = SqliteStore::open(&path.join(FACTS), clock.clone())?;
        // Nothing is after this commit, so the answer has no facts.
        let CommitId(last) = block_on(store.changed(CommitId(u64::MAX), 1)).map_err(Error::from)?.last;
        let bell = Bell::default();
        let store = Arc::new(Told {
            store,
            bell: bell.clone(),
            last: AtomicU64::new(last),
            news: watch::Sender::new(0),
            still: RwLock::new(()),
        });
        let kept = path.join(FILES);
        make_private(&kept)?;
        let files = Files::open_alone(&kept)
            .map_err(|error| Error::Address(format!("{}: {error}", kept.display())))?;
        let files = Arc::new(files);
        let kept = Arc::clone(&files);
        let small = Arc::clone(&files);
        let whole = Arc::clone(&files);
        let made = Arc::clone(&files);
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let (keys, space) = (Arc::clone(keys), name.clone());
        let (approvers, of) = (Arc::clone(&keys), name.clone());
        let (replaced, within) = (Arc::clone(&keys), name.clone());
        let team = Team::new(Arc::clone(&store), clock.clone())
            .with_files(move |_, value| all_here(&kept, value))
            .with_reader(move |sha256| small.small(sha256))
            .with_opener(move |sha256| whole.whole(sha256))
            .with_keeper(move |mut bytes| {
                let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
                made.put(&mut bytes, None, size).map(|_| ()).map_err(|error| error.to_string())
            })
            .with_carers(move |agent| {
                keys.carer(&space, agent).map_err(|error| {
                    eprintln!(
                        "factkeep: workspace {space}: who looks after an agent cannot be read: {error}"
                    );
                    "who looks after this agent cannot be read now".into()
                })
            })
            .with_approvers(move |person, since| {
                approvers.approves_since(&of, person, since).map_err(|error| {
                    eprintln!("factkeep: workspace {of}: who may approve cannot be read: {error}");
                    "the keys cannot be read now".into()
                })
            })
            .with_replaced(move |who| {
                replaced.why_replaced(&within, who).map_err(|error| {
                    eprintln!(
                        "factkeep: workspace {within}: which windows were replaced cannot be read: {error}"
                    );
                    "the keys cannot be read now".into()
                })
            })
            .with_pages();
        let team = Arc::new(team);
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
        // Only the team writes below `sys/`, and the name of the key goes on each commit: see `Guarded`.
        let files_at = format!("{place}/v1/files/");
        let room = Arc::new(Room::with_proved_authors(
            factkeep_review::Files::kept(read, files_at),
            factkeep_team::mandate_from,
        ));
        let (of, newest) = (name.clone(), Arc::clone(&store));
        let acting = Acting::start(
            Arc::clone(&team),
            move || CommitId(newest.last.load(Ordering::SeqCst)),
            move |what| eprintln!("factkeep: workspace {of}: {what}"),
        )
        .map_err(|error| Error::Address(format!("the rules of a space cannot start: {error}")))?;
        let say = move |what: &str| eprintln!("factkeep: workspace {name}: {what}");
        let index =
            Follower::start(bell, path.to_owned(), Arc::clone(&store), words_in(Arc::clone(&team)), say)
                .map_err(|error| Error::Address(format!("the index of a space cannot start: {error}")))?;
        let settings = crate::access::settings_in(path, clock.clone());
        Ok(Self {
            store: Arc::new(ReadOnly(store)),
            files,
            team,
            _acting: acting,
            index,
            room,
            seen: AtomicU64::new(0),
            feed: Feed::new(CommitId(last)),
            turns: Turns::default(),
            line: Line::default(),
            settings,
        })
    }
}

/// Reads the words of files for the index. Whoever searches is asked for their rights when they do.
fn words_in(team: Arc<Team<Told>>) -> ReadFiles {
    Arc::new(move |files| {
        let artifact: Artifact = match serde_json::from_str(files) {
            Ok(artifact) => artifact,
            Err(error) => return FileWords::Away(error.to_string()),
        };
        match team.words_of_files(&artifact) {
            Ok(lines) => FileWords::Read(lines),
            Err(error) if error.is_busy() => FileWords::Busy,
            Err(error) => FileWords::Away(error.to_string()),
        }
    })
}

/// Refuses an artifact that names a file which was not sent.
fn all_here(files: &Files, value: &Value) -> Result<(), String> {
    let gone = parts(value)?.into_iter().find(|part| !part.sha256.parse().is_ok_and(|hash| files.has(&hash)));
    gone.map_or(Ok(()), |gone| {
        Err(format!("the file {} with the SHA-256 {} is not here", gone.name, gone.sha256))
    })
}

/// A store that tells those who wait when something was written.
pub(crate) struct Told {
    store: SqliteStore,
    /// Wakes the one who keeps the index.
    bell: Bell,
    /// Counts the commits, so that those who wait can tell them apart.
    news: watch::Sender<u64>,
    /// The newest commit.
    last: AtomicU64,
    /// Held to read by whoever reads in parts, so that all parts are of one moment.
    still: RwLock<()>,
}

/// The store of a space for all of this server but the team. The rules about who may write what are those of the team, so
/// nothing here can write past it.
///
/// It holds nothing of what was handed in, for nobody: whoever handed it in may see more than who reads it later. Only the
/// team opens that, and gives each reader their part. So a new way to read facts is closed before anyone thinks of it.
pub(crate) struct ReadOnly(Arc<Told>);

/// Whether something is a space that somebody handed in as files.
pub(crate) fn is_handed_in(key: &Key) -> bool {
    is_within(key.as_str(), HandIn::SCOPE)
}

/// Whether something is kept for one person alone: what somebody handed in, or a view only for them on their desk.
fn is_private(key: &Key) -> bool {
    is_handed_in(key) || is_desk(key)
}

/// The same error without the words of what was handed in.
fn without_words(error: StoreError) -> StoreError {
    let StoreError::Unreadable(mut all) = error else { return error };
    for bad in all.iter_mut().filter(|bad| is_private(&bad.key)) {
        "it cannot be read".clone_into(&mut bad.problem);
    }
    StoreError::Unreadable(all)
}

impl ReadOnly {
    pub(crate) fn news(&self) -> watch::Receiver<u64> {
        self.0.news.subscribe()
    }

    /// The newest commit. Only one server runs on a folder, so nobody else adds one.
    pub(crate) fn last(&self) -> CommitId {
        CommitId(self.0.last.load(Ordering::SeqCst))
    }

    /// Held by whoever reads in parts, so that all parts are of one moment.
    fn still(&self) -> RwLockReadGuard<'_, ()> {
        self.0.still.read().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Store for ReadOnly {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        // The answer says where each one stands, because it can be asked for by its id too.
        let mut found = self.0.get_many(keys, at).await.map_err(without_words)?;
        for one in &mut found {
            one.take_if(|record| is_private(&record.key));
        }
        Ok(found)
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        let mut found = self.0.history(keys, at).await.map_err(without_words)?;
        for all in &mut found {
            all.retain(|record| !is_private(&record.key));
        }
        Ok(found)
    }

    async fn scan(&self, scope: Option<&Key>, mut page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        let (wanted, mut all) = (page.limit, Vec::new());
        loop {
            let found = self.0.scan(scope, page.clone(), at).await?;
            let (many, before, last) = (found.len(), all.len(), found.last().cloned());
            all.extend(found.into_iter().filter(|key| !is_private(key)));
            // A part with fewer keys than there are would look like the end.
            if all.len() - before == many || all.len() >= wanted {
                return Ok(all);
            }
            page.limit = wanted - all.len();
            page.after = last;
        }
    }

    async fn apply(&self, _: Commit) -> Result<Committed, StoreError> {
        Err(StoreError::NotAllowed("nothing in the server writes past the team: use `Caller::store`".into()))
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        let mut news = self.0.changed(after, limit).await?;
        news.records.retain(|record| !is_private(&record.key));
        news.unreadable.retain(|bad| !is_private(&bad.key));
        Ok(news)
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

    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        // This store does its work at once and never waits, so the lock is not held over anything else.
        let done = {
            let _still = self.still.write().unwrap_or_else(PoisonError::into_inner);
            block_on(self.store.apply(commit))?
        };
        self.last.fetch_max(done.commit.0, Ordering::SeqCst);
        self.bell.ring();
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
    space: Arc<Workspace>,
    who: Who,
}

impl Guarded {
    pub(crate) fn new(space: &Arc<Workspace>, who: Who) -> Self {
        Self { space: Arc::clone(space), who }
    }

    /// Reads many facts for an answer, but refuses before the answer is larger than this server can carry.
    pub(crate) fn read(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, Refused> {
        self.in_parts(keys, |part| block_on(self.space.store.get_many(part, at)))
    }

    /// The same for all versions.
    pub(crate) fn read_history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, Refused> {
        self.in_parts(keys, |part| block_on(self.space.store.history(part, at)))
    }

    fn in_parts<T: Serialize>(
        &self,
        keys: &[Key],
        read: impl Fn(&[Key]) -> Result<Vec<T>, StoreError>,
    ) -> Result<Vec<T>, Refused> {
        let _still = self.space.store.still();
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
        let _still = self.space.store.still();
        let ask = |from, room: usize| block_on(self.space.store.changed(from, PART.min(room)));
        // `last` stays that of the first part. Whoever reads on stops there, so it must be the end of all parts.
        let mut all = ask(after, limit)?;
        let (mut from, mut size_now) = (after, size(&all.records));
        while all.upto != from && all.records.len() < limit && size_now < MOST_ANSWER {
            let part = ask(all.upto, limit - all.records.len())?;
            size_now += size(&part.records);
            all.records.extend(part.records);
            for lost in part.unreadable {
                if !all.unreadable.contains(&lost) {
                    all.unreadable.push(lost);
                }
            }
            from = all.upto;
            all.upto = part.upto;
        }
        Ok(all)
    }

    /// The team checks the role, the files and the locks. Here everything of ours is closed, for every role. Only the rule
    /// of a folder can be suggested like any fact: the store takes nothing else there, and it counts for nobody before a person
    /// approved it.
    fn check(&self, key: &Key) -> Result<(), StoreError> {
        if is_within(key.as_str(), "sys") && !Folder::is_place(key) {
            return Err(StoreError::NotAllowed(not_yours(key.as_str())));
        }
        Ok(())
    }
}

pub(crate) fn is_within(key: &str, place: &str) -> bool {
    key.strip_prefix(place).is_some_and(|rest| matches!(rest.as_bytes(), [] | [b'/', ..]))
}

/// What to do instead of writing below `sys`.
pub(crate) fn not_yours(key: &str) -> String {
    if is_within(key, Suggestion::SCOPE) {
        return format!(
            "`{key}` holds what an agent tries: suggest other words with `factkeep suggestion begin`, and a person \
             decides about them with `factkeep suggestion yes`"
        );
    }
    if is_within(key, Message::SCOPE) {
        return format!("`{key}` is a message to an agent: write one with `factkeep agent say`");
    }
    if is_within(key, HandIn::SCOPE) {
        return format!(
            "`{key}` is a space that somebody handed in: read it with `factkeep space show`, and hand in files with \
             `factkeep space hand-in`"
        );
    }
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

impl Store for Guarded {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.space.store.get_many(keys, at).await
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.space.store.history(keys, at).await
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.space.store.scan(scope, page, at).await
    }

    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        // The team decides about each change of a place, so none may go past it unseen.
        commit.check_only_writes()?;
        let Commit { writes, mut expected, by, .. } = commit;
        for write in &writes {
            // What people said about a page goes along with it. The team checks that it says the same, and that the page
            // goes too.
            let is_said = Review::is_review_key(&write.key);
            if !(is_said && write.from.as_ref().is_some_and(Review::is_review_key)) {
                write.from.iter().chain([&write.key]).try_for_each(|key| self.check(key))?;
            }
        }
        // Our own programs send what they saw of the locks. The team looks at each lock itself and trusts no caller.
        let is_lock =
            |key: &Key| key.as_str().strip_prefix(Lock::SCOPE).is_some_and(|of| of.starts_with('/'));
        expected.retain(|one| !is_lock(&one.key));
        // A refusal would say which version it has.
        if let Some(one) = expected.iter().find(|one| is_handed_in(&one.key)) {
            return Err(StoreError::NotAllowed(not_yours(one.key.as_str())));
        }
        // The key proves the name. The rest is what the program says.
        let mut who = self.who.clone();
        who.model = by.model.or(who.model);
        let session = by.session.unwrap_or_else(|| who.instance.clone());
        self.space.team.write_in(&who, &session, writes, expected).await.map_err(|error| match error {
            factkeep_team::Error::Store(error) => error,
            factkeep_team::Error::Busy => StoreError::Backend(error.to_string()),
            factkeep_team::Error::Replaced(why) => StoreError::Replaced(why),
            refused => StoreError::NotAllowed(refused.to_string()),
        })
    }

    async fn changed(&self, after: CommitId, limit: usize) -> Result<Changed, StoreError> {
        self.space.store.changed(after, limit).await
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

    use std::path::PathBuf;

    use factkeep_app::{Facts, Search};
    use factkeep_contract::{
        Author, Expected, Fact, HandedNow, HandedPart, Kind, Status, Timestamp, Version, Write,
    };
    use factkeep_team::shapes::Role;

    use super::*;

    /// A space in a folder of its own, where somebody handed something in twice. Only they may read all of it.
    struct Waiting {
        space: Option<Arc<Workspace>>,
        folder: PathBuf,
        id: Key,
    }

    const WAITS: &str = "sys/hand-ins/5f0c2a917be34d18";
    const WORDS: &str = "marzipan";

    impl Waiting {
        fn new() -> Self {
            let folder =
                std::env::temp_dir().join(format!("factkeep-waiting-{}", crate::keys::random().unwrap()));
            std::fs::create_dir(&folder).unwrap();
            let clock: Clock = Arc::new(|| Timestamp::from_millis(0).unwrap());
            let store = SqliteStore::open(&folder.join(FACTS), clock.clone()).unwrap();
            let one = |title: &str| {
                let now = HandedNow::Page { title: WORDS.into(), text: Some(format!("All about {WORDS}")) };
                let part = HandedPart { key: Key::parse("types/sweet").unwrap(), saw: None, now };
                HandIn { title: format!("{title} {WORDS}"), parts: vec![part], ended: None }.fact()
            };
            let at = Key::parse(WAITS).unwrap();
            // Something stands before it and after it, also in the order of the keys.
            let page = |name: &str| {
                Write::new(Key::parse(name).unwrap(), Fact::new("tea", Kind::Asserted, Status::Proposed))
            };
            let put = |write: Write, version: Option<Version>| {
                let expected = vec![Expected { key: write.key.clone(), version }];
                block_on(store.commit(vec![write], expected, Author::default())).unwrap()
            };
            put(page("notes/tea"), None);
            let made = put(Write::new(at.clone(), one("First")), None);
            put(Write::new(at.clone(), one("Second")), Some(made.versions[0]));
            put(page("types/tea"), None);
            let id = block_on(store.get_many(&[at], At::Latest)).unwrap().remove(0).unwrap().id.unwrap();
            drop(store);
            let keys = Arc::new(Keys::open(&folder.join("keys.db"), clock.clone()).unwrap());
            let space = Arc::new(Workspace::open(&folder, "", &clock, &keys).unwrap());
            Self { space: Some(space), folder, id: id.address() }
        }

        /// The store of somebody with this role.
        fn store(&self, role: Role) -> Guarded {
            let name = Key::parse("people/bo").unwrap();
            let who = Who { name, role, instance: "page".into(), chosen: true, model: None };
            Guarded::new(self.space.as_ref().unwrap(), who)
        }

        fn names(&self) -> [Key; 2] {
            [Key::parse(WAITS).unwrap(), self.id.clone()]
        }
    }

    impl Drop for Waiting {
        fn drop(&mut self) {
            self.space = None;
            let _ = std::fs::remove_dir_all(&self.folder);
        }
    }

    /// The highest role too: what one may do says nothing about what one may read.
    const ROLES: [Role; 4] = [Role::Read, Role::Work, Role::Approve, Role::Manage];

    /// Scenario: space-code: No way around the doors
    #[test]
    fn nobody_opens_what_was_handed_in() {
        let waiting = Waiting::new();
        for role in ROLES {
            let store = waiting.store(role);
            for name in waiting.names() {
                let ask = [name.clone(), Key::parse("notes/tea").unwrap()];
                for at in [At::Latest, At::Commit(CommitId(2))] {
                    let found = block_on(store.get_many(&ask, at)).unwrap();
                    assert_eq!((found[0].as_ref(), found[1].is_some()), (None, true), "{name}");
                    assert!(store.read(&ask, at).unwrap()[0].is_none(), "{name}");
                }
            }
        }
    }

    /// Scenario: space-code: No way around the doors
    #[test]
    fn the_history_has_nothing_of_it() {
        let waiting = Waiting::new();
        for role in ROLES {
            let store = waiting.store(role);
            for name in waiting.names() {
                let ask = [name.clone(), Key::parse("notes/tea").unwrap()];
                let found = block_on(store.history(&ask, At::Latest)).unwrap();
                assert_eq!((found[0].len(), found[1].len()), (0, 1), "{name}");
                assert!(store.read_history(&ask, At::Latest).unwrap()[0].is_empty(), "{name}");
            }
        }
    }

    /// Scenario: space-code: No way around the doors
    #[test]
    fn a_search_does_not_find_it() {
        let waiting = Waiting::new();
        let clock: Clock = Arc::new(|| Timestamp::from_millis(0).unwrap());
        for role in ROLES {
            let facts = Facts::new(waiting.store(role), clock.clone());
            for scope in [None, Some("sys"), Some(HandIn::SCOPE), Some(WAITS)] {
                let scope = scope.map(|scope| Key::parse(scope).unwrap());
                let search = Search { words: WORDS.into(), scope, ..Search::default() };
                let found = block_on(facts.find(&search, 10)).unwrap();
                assert_eq!((found.facts, found.total), (Vec::new(), 0), "{:?}", search.scope);
            }
        }
    }

    /// Scenario: space-code: No way around the doors
    #[test]
    fn a_copy_of_the_space_leaves_it_out() {
        let waiting = Waiting::new();
        for role in ROLES {
            let store = waiting.store(role);
            // A copy reads the list part by part, and stops at a part without a key.
            for limit in [1, 2, 100] {
                let (mut all, mut after) = (Vec::new(), None);
                loop {
                    let page = Page::next(after, limit);
                    let part = block_on(store.scan(None, page, At::Latest)).unwrap();
                    let Some(last) = part.last() else { break };
                    after = Some(last.clone());
                    all.extend(part);
                }
                let names: Vec<&str> = all.iter().map(Key::as_str).collect();
                assert_eq!(names, ["notes/tea", "types/tea"], "in parts of {limit}");
            }
            let scope = Key::parse(HandIn::SCOPE).unwrap();
            assert_eq!(block_on(store.scan(Some(&scope), Page::first(10), At::Latest)).unwrap(), []);
        }
    }

    /// Scenario: space-code: No way around the doors
    #[test]
    fn whoever_keeps_in_step_hears_nothing_of_it() {
        let waiting = Waiting::new();
        for role in ROLES {
            let store = waiting.store(role);
            let news = store.read_changed(CommitId(0), 100).unwrap();
            let names: Vec<&str> = news.records.iter().map(|record| record.key.as_str()).collect();
            // It goes on past the commits that say nothing here, so nobody asks for ever.
            assert_eq!(
                (names, news.upto, news.last),
                (vec!["notes/tea", "types/tea"], CommitId(4), CommitId(4))
            );
            let small = store.read_changed(CommitId(1), 1).unwrap();
            assert!(!format!("{small:?}").contains(WORDS), "{small:?}");
        }
    }

    /// Scenario: space-code: No way around the doors
    #[test]
    fn a_write_does_not_tell_its_version() {
        let waiting = Waiting::new();
        let store = waiting.store(Role::Approve);
        let write =
            || Write::new(Key::parse("notes/b").unwrap(), Fact::new(1, Kind::Asserted, Status::Proposed));
        let none = |name: &str| Expected { key: Key::parse(name).unwrap(), version: None };
        let expects = vec![none("notes/b"), none(WAITS)];
        let refused = block_on(store.commit(vec![write()], expects, Author::default())).unwrap_err();
        assert!(matches!(refused, StoreError::NotAllowed(_)), "{refused:?}");
        assert!(refused.to_string().contains("factkeep space show"), "{refused}");
    }

    /// Only [`Guarded`] writes, and that goes through the team.
    #[test]
    fn nothing_in_the_server_writes_past_the_team() {
        let name = format!("factkeep-workspace-{}", crate::keys::random().unwrap());
        let folder = std::env::temp_dir().join(name);
        std::fs::create_dir(&folder).unwrap();
        let clock: Clock = Arc::new(|| Timestamp::from_millis(0).unwrap());
        let keys = Arc::new(Keys::open(&folder.join("keys.db"), clock.clone()).unwrap());
        let space = Workspace::open(&folder, "", &clock, &keys).unwrap();
        let write = Write::new(Key::parse("a").unwrap(), Fact::new(1, Kind::Asserted, Status::Proposed));
        let refused = block_on(space.store.commit(vec![write], Vec::new(), Author::default()));
        assert!(matches!(refused, Err(StoreError::NotAllowed(_))), "{refused:?}");
        assert_eq!(block_on(space.store.changed(CommitId(0), 10)).unwrap().records, []);
        drop(space);
        // Windows will not remove a folder while a file in it is still open.
        drop(keys);
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
