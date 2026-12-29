//! What every request needs: the store, the seal and the open frames.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use factkeep_contract::{
    Act, Artifact, At, Body, Dependency, Key, Mandate, Meant, Page, Record, Review, Ruling, Status, Store,
    StoreError, Timestamp, Unreadable, Version, is_kept,
};
use factkeep_core::{
    Finding, Past, Reason, Sources, Stand, Standing, about, accepted_by, mandate_files_problem, review,
    ruling_on, standing,
};

use crate::files::Files;
use crate::folder::alone;
use crate::seal::{Trust, digest, secret};

/// A request that cannot be answered, in words for the person.
#[derive(Debug)]
pub struct Refusal {
    /// The status of HTTP.
    pub status: u16,
    /// What is wrong, and what to do.
    pub problem: String,
}

impl Refusal {
    pub(crate) fn new(status: u16, problem: impl Into<String>) -> Self {
        Self { status, problem: problem.into() }
    }
}

impl From<StoreError> for Refusal {
    fn from(error: StoreError) -> Self {
        let status = match error {
            StoreError::Unreadable(_) | StoreError::NotRecorded(_) => 409,
            StoreError::NotAllowed(_) => 403,
            _ => 500,
        };
        Self::new(status, error.to_string())
    }
}

/// Reads the text of a `mandate.toml` that stands at this key. The app does not know its format.
pub type ReadMandate = fn(&Key, &str) -> Result<Mandate, String>;

/// What everyone who looks at one store shares.
pub struct Room {
    pub(crate) trust: Trust,
    /// In minutes. The page shows every date in it, so that a day is the same day everywhere.
    pub(crate) utc_offset: i32,
    pub(crate) files: Files,
    mandate: ReadMandate,
    tickets: Mutex<VecDeque<(String, Framed)>>,
}

impl Room {
    pub(crate) fn new(trust: Trust, utc_offset: i32, files: Files, mandate: ReadMandate) -> Self {
        Self { trust, utc_offset, files, mandate, tickets: Mutex::default() }
    }

    /// A room for a store where the author of a commit is proved: only a person can write below `sys/reviews`, under
    /// their own name, and a stored version never changes. Anywhere else, an agent could approve its own work.
    pub fn with_proved_authors(files: Files, mandate: ReadMandate) -> Self {
        Self::new(Trust::Author, 0, files, mandate)
    }

    /// The mandate that a version holds. Nothing if it is none, or if nobody can read it, and then it accepts nothing.
    pub(crate) fn mandate(&self, record: &Record) -> Option<Mandate> {
        if !Mandate::is_place(&record.key) {
            return None;
        }
        let Body::Folder(files) = Artifact::read(&record.fact)?.ok()?.body else { return None };
        if mandate_files_problem(files.keys().map(String::as_str)).is_some() {
            return None;
        }
        let file = alone(record, Mandate::FILE).ok()?;
        let text = String::from_utf8(self.files.read(&file).ok()?).ok()?;
        (self.mandate)(&record.key, &text).ok()
    }
}

/// Says of a link on a page, by its address and its words, whether the words name the page that it leads to.
pub type NamesItsPage = Arc<dyn Fn(&Record, &Artifact, &str, &str) -> bool + Send + Sync>;

/// One person at the store of a room.
pub struct Desk<S> {
    pub(crate) store: Arc<S>,
    pub(crate) by: String,
    pub(crate) room: Arc<Room>,
    /// Without it, the address of each link to a page is told as words that are not shown.
    pub(crate) names_its_page: Option<NamesItsPage>,
}

/// What an open frame shows: a version of a fact, and for a folder the path of the file.
pub type Framed = (Key, Version, Option<String>);

/// How many facts to read at once.
pub const PAGE: usize = 500;
/// How many frames stay open for everyone in a room. The oldest closes first.
const TICKETS: usize = 1_000;

/// The facts that the store holds and cannot read, each with what is wrong and what to do. Whoever reads around them
/// must say so.
pub type Bad = BTreeMap<Key, String>;

/// Every version of a fact, and every version of its decision.
pub struct Reviewed {
    pub versions: Vec<Record>,
    pub decisions: Vec<Record>,
    /// What mandates said about it. Empty where nothing proves who wrote them.
    pub rulings: Vec<Record>,
    /// The last version of the decision that was here before, if its page left this address and nobody decided since.
    pub left: Option<Version>,
    /// What each approved version rests on, as it is stored now. A version is missing if that cannot be read.
    under: BTreeMap<Version, String>,
}

impl Reviewed {
    /// Where the page stands now. There is always a version, see [`Desk::one`].
    pub fn now(&self) -> &Key {
        self.newest().now()
    }

    pub fn newest(&self) -> &Record {
        &self.versions[self.versions.len() - 1]
    }
}

/// What links mean, wherever it stands now.
#[derive(Default)]
pub struct Followed {
    /// Every version of each fact, or only the newest. Empty if a store has none.
    facts: Vec<Vec<Record>>,
    /// Which of them a link means.
    meant: BTreeMap<Dependency, usize>,
    /// Why the fact of a link cannot be read.
    pub unread: BTreeMap<Dependency, String>,
}

impl Followed {
    /// The versions of the fact that a link means. If nobody wrote this version there, they are those of the fact that
    /// stands there, so that a reader hears about which one the link is wrong.
    pub fn of(&self, link: &Dependency) -> &[Record] {
        self.meant.get(link).map_or(&[], |place| self.facts[*place].as_slice())
    }

    /// Exactly the version that a link means.
    pub fn used(&self, link: &Dependency) -> Option<&Record> {
        self.of(link).iter().find(|record| record.version == link.version)
    }
}

/// Names the exact facts that a record rests on directly.
pub fn under(record: &Record, sources: &Followed) -> String {
    let each = record.fact.rests_on.iter();
    let each = each.map(|link| (link, sources.used(link).map(|used| digest(&used.fact))));
    digest(&each.collect::<Vec<_>>())
}

/// The versions of what belongs to a page and stands at `key`, and the last version that something else had there, which
/// left with another page. A store leads on to that one.
pub fn here(key: &Key, versions: Vec<Record>) -> (Vec<Record>, Option<Version>) {
    let Some(newest) = versions.last().filter(|newest| newest.now() != key) else { return (versions, None) };
    let left = newest.addresses.iter().rfind(|address| address.key == *key);
    (Vec::new(), left.map(|address| address.version))
}

/// Names exactly what a person was shown: the record, and what it rests on directly.
pub fn shown(record: &Record, under: &str) -> String {
    digest(&(&record.key, record.version, &record.fact, under))
}

impl<S: Store> Desk<S> {
    /// What this person sees and does. The store must already know what they may write.
    pub fn new(store: Arc<S>, by: String, room: Arc<Room>) -> Self {
        Self { store, by, room, names_its_page: None }
    }

    /// The same for a store whose pages somebody knows by their names.
    #[must_use]
    pub fn with_names(self, names_its_page: NamesItsPage) -> Self {
        Self { names_its_page: Some(names_its_page), ..self }
    }

    pub(crate) async fn latest(&self, keys: &[Key], bad: &mut Bad) -> Result<Vec<Record>, StoreError> {
        Ok(self.read(keys, false, bad).await?.into_iter().flatten().collect())
    }

    /// Every version of each fact, in the order asked.
    pub(crate) async fn histories(
        &self,
        keys: &[Key],
        bad: &mut Bad,
    ) -> Result<Vec<Vec<Record>>, StoreError> {
        self.read(keys, true, bad).await
    }

    /// What each link means, with all its versions or only the newest. What cannot be read is added to `bad` by the key
    /// that the link names.
    pub(crate) async fn follow(
        &self,
        links: &[Dependency],
        all: bool,
        bad: &mut Bad,
    ) -> Result<Followed, StoreError> {
        let mut unread = Bad::new();
        let mut keys: Vec<Key> = links.iter().map(|link| link.key.clone()).collect();
        keys.sort();
        keys.dedup();
        let mut facts = self.read(&keys, all, &mut unread).await?;
        // Another fact can stand there now, and then the one that is meant is read by its id.
        let mut meant = BTreeMap::new();
        let mut ids: BTreeMap<Key, Vec<&Dependency>> = BTreeMap::new();
        for link in links {
            let Ok(place) = keys.binary_search(&link.key) else { continue };
            match facts[place].last().map(|newest| newest.meant_by(link)) {
                Some(Meant::Other(id)) => ids.entry(id.address()).or_default().push(link),
                _ => drop(meant.insert(link.clone(), place)),
            }
        }
        for (place, links) in (facts.len()..).zip(ids.values()) {
            meant.extend(links.iter().map(|link| ((*link).clone(), place)));
        }
        keys.extend(ids.into_keys());
        facts.extend(self.read(&keys[facts.len()..], all, &mut unread).await?);
        let why =
            |(link, place): (&Dependency, &usize)| Some((link.clone(), unread.get(&keys[*place])?.clone()));
        let unread: BTreeMap<Dependency, String> = meant.iter().filter_map(why).collect();
        bad.extend(unread.iter().map(|(link, problem)| (link.key.clone(), problem.clone())));
        Ok(Followed { facts, meant, unread })
    }

    /// Reads around the facts that cannot be read: they have no records here, and are added to `bad`.
    async fn read(&self, keys: &[Key], all: bool, bad: &mut Bad) -> Result<Vec<Vec<Record>>, StoreError> {
        let mut found = Vec::new();
        for keys in keys.chunks(PAGE) {
            loop {
                let good: Vec<Key> = keys.iter().filter(|key| !bad.contains_key(key)).cloned().collect();
                let read = if all {
                    self.store.history(&good, At::Latest).await
                } else {
                    let read = self.store.get_many(&good, At::Latest).await;
                    read.map(|read| read.into_iter().map(|one| one.into_iter().collect()).collect())
                };
                match read {
                    Ok(read) => {
                        let mut read = read.into_iter();
                        let each = keys.iter().map(|key| {
                            if bad.contains_key(key) { Vec::new() } else { read.next().unwrap_or_default() }
                        });
                        found.extend(each);
                        break;
                    }
                    // Each turn takes away at least one key, so this ends.
                    Err(StoreError::Unreadable(more)) if more.iter().any(|one| good.contains(&one.key)) => {
                        bad.extend(more.into_iter().map(|one| (one.key, one.problem)));
                    }
                    // One of these keys leads on to it, and a store names it by the address of now.
                    Err(StoreError::Unreadable(more)) => {
                        let before = bad.len();
                        for key in &good {
                            let one = self.store.get_many(std::slice::from_ref(key), At::Latest).await;
                            if let Err(StoreError::Unreadable(all)) = one {
                                bad.extend(all.into_iter().take(1).map(|one| (key.clone(), one.problem)));
                            }
                        }
                        if bad.len() == before {
                            return Err(StoreError::Unreadable(more));
                        }
                    }
                    Err(error) => return Err(error),
                }
            }
        }
        Ok(found)
    }

    pub(crate) async fn keys(&self, scope: Option<&Key>) -> Result<Vec<Key>, StoreError> {
        let mut found: Vec<Key> = Vec::new();
        loop {
            let page = Page::next(found.last().cloned(), PAGE);
            let keys = self.store.scan(scope, page, At::Latest).await?;
            let last = keys.len() < PAGE;
            found.extend(keys);
            if last {
                // Tasks and locks have a page of their own.
                found.retain(|key| scope.is_some() || !is_kept(key) || Review::is_review_key(key));
                return Ok(found);
            }
        }
    }

    /// The latest record of everything under these records, however deep. A fact that is missing is left out.
    pub(crate) async fn underneath(
        &self,
        records: &[Record],
        bad: &mut Bad,
    ) -> Result<Vec<Record>, StoreError> {
        let mut seen: BTreeSet<Key> = records.iter().map(|record| record.now().clone()).collect();
        let mut links = BTreeSet::new();
        let mut found: Vec<Record> = Vec::new();
        let mut next = sources(records, &mut links);
        while !next.is_empty() {
            let followed = self.follow(&next, false, bad).await?;
            let level = next.iter().filter_map(|link| followed.of(link).last());
            let level: Vec<Record> = level.filter(|one| seen.insert(one.now().clone())).cloned().collect();
            next = sources(&level, &mut links);
            found.extend(level);
        }
        Ok(found)
    }

    pub(crate) async fn reviewed(&self, keys: &[Key], bad: &mut Bad) -> Result<Vec<Reviewed>, StoreError> {
        let versions = self.histories(keys, bad).await?;
        let now = keys.iter().zip(&versions).map(|(key, all)| all.last().map_or(key, Record::now));
        let decisions: Vec<Key> = now.map(Review::decision_key).collect();
        let decided = self.histories(&decisions, bad).await?;
        let decided = decisions.iter().zip(decided).map(|(key, all)| here(key, all));
        // A ruling has no seal. So it only counts in a store where nobody but the ledger can write one.
        let rulings = if matches!(self.room.trust, Trust::Author) {
            let now = keys.iter().zip(&versions).map(|(key, all)| all.last().map_or(key, Record::now));
            let keys: Vec<Key> = now.map(Ruling::key).collect();
            self.histories(&keys, bad).await?
        } else {
            vec![Vec::new(); keys.len()]
        };
        let mut found: Vec<Reviewed> = versions
            .into_iter()
            .zip(decided)
            .zip(rulings)
            .map(|((versions, (decisions, left)), rulings)| Reviewed {
                versions,
                decisions,
                rulings,
                left,
                under: BTreeMap::new(),
            })
            .collect();

        // Only what the person approved counts, so that an agent cannot make the app read more.
        let approved = |reviewed: &Reviewed| -> Vec<Version> {
            let decisions = reviewed.decisions.iter().filter(|decision| {
                let review = Review::read(&decision.fact).and_then(Result::ok);
                review.is_some_and(|review| review.act == Act::Approve)
                    && self.sealed(decision, &reviewed.versions)
            });
            let of = |decision| about(decision, reviewed.versions.last()?);
            decisions.filter_map(of).collect()
        };
        let wanted: Vec<Vec<Version>> = found.iter().map(approved).collect();
        let records = |reviewed: &Reviewed, wanted: &[Version]| -> Vec<Record> {
            reviewed.versions.iter().filter(|record| wanted.contains(&record.version)).cloned().collect()
        };
        let records: Vec<Vec<Record>> =
            found.iter().zip(&wanted).map(|(reviewed, wanted)| records(reviewed, wanted)).collect();
        // Whoever shows an artifact reads what is under it too, and says there what cannot be read.
        let links: Vec<Dependency> =
            records.iter().flatten().flat_map(|record| &record.fact.rests_on).cloned().collect();
        let sources = self.follow(&links, true, &mut Bad::new()).await?;
        for (reviewed, records) in found.iter_mut().zip(&records) {
            let whole =
                |record: &&Record| !record.fact.rests_on.iter().any(|link| sources.unread.contains_key(link));
            let each = records.iter().filter(whole).map(|record| (record.version, under(record, &sources)));
            reviewed.under = each.collect();
        }
        Ok(found)
    }

    /// Refuses if someone removed the fact. Its history can still be read, so that is easy to miss.
    pub(crate) async fn present(&self, key: &Key) -> Result<(), Refusal> {
        let found = self.store.get_many(std::slice::from_ref(key), At::Latest).await?;
        if found.iter().any(Option::is_some) {
            return Ok(());
        }
        Err(Refusal::new(409, format!("`{key}` is no longer in the store, so nothing was saved")))
    }

    /// Every comment on the page that stands at `of`, each with its history, in the order they were made.
    pub(crate) async fn comments(&self, of: &Key, bad: &mut Bad) -> Result<Vec<Vec<Record>>, StoreError> {
        let mut keys: Vec<_> = self
            .keys(Some(&Review::scope(of)))
            .await?
            .into_iter()
            .filter_map(|key| Some((comment(of, &key)?, key)))
            .collect();
        keys.sort();
        let keys: Vec<Key> = keys.into_iter().map(|(_, key)| key).collect();
        self.histories(&keys, bad).await
    }

    /// Whether the app itself wrote a review, and what it is about has not been altered since.
    pub(crate) fn sealed(&self, stored: &Record, versions: &[Record]) -> bool {
        self.sealed_with(stored, versions).is_some()
    }

    fn sealed_with(&self, stored: &Record, versions: &[Record]) -> Option<(Version, String)> {
        let version = about(stored, versions.last()?)?;
        let about = versions.iter().find(|record| record.version == version)?;
        Some((version, self.room.trust.holds(stored, about)?))
    }

    /// Whether a decision is the person's, and still about what they saw. An approval also covers what is under the
    /// artifact, so it ends when someone changes that in place. A refusal stands, whatever the sources say.
    pub(crate) fn decided_by_person(&self, decision: &Record, reviewed: &Reviewed) -> bool {
        self.sealed_with(decision, &reviewed.versions).is_some_and(|(version, then)| {
            let now = reviewed.under.get(&version);
            // What cannot be read cannot be compared. The page says then that nobody can check the artifact.
            then.is_empty() || now.is_none_or(|now| *now == then)
        })
    }

    /// Whether a comment still asks for something. Only the person can settle what the person asked. A reply is never
    /// open by itself: its thread is.
    pub(crate) fn is_open(&self, history: &[Record], versions: &[Record]) -> bool {
        let said = history.first().and_then(|first| Review::read(&first.fact)?.ok());
        if said.is_some_and(|said| said.to.is_some()) {
            return false;
        }
        let settled = |record: &&Record| record.fact.status != Status::Proposed;
        if history.first().is_some_and(|first| self.sealed(first, versions)) {
            // What the person said last counts, because they can open it again.
            !history.iter().rfind(|record| self.sealed(record, versions)).as_ref().is_some_and(settled)
        } else {
            !history.last().as_ref().is_some_and(settled)
        }
    }

    pub(crate) fn stand<'a>(&self, record: &Record, reviewed: &'a Reviewed) -> Stand<'a> {
        standing(record, &reviewed.versions, &reviewed.decisions, |decision| {
            self.decided_by_person(decision, reviewed)
        })
    }

    /// What a mandate said about this version, if no person decided on it.
    pub(crate) fn ruling(&self, record: &Record, reviewed: &Reviewed) -> Option<Ruling> {
        let Reviewed { versions, decisions, rulings, .. } = reviewed;
        if !matches!(self.stand(record, reviewed).standing, Standing::Waiting(_)) {
            return None;
        }
        let (_, ruling) = ruling_on(record.version, versions, rulings)?;
        let holds = || accepted_by(record.version, Past { versions, decisions, rulings }).is_some();
        (!ruling.accepted || holds()).then_some(ruling)
    }

    /// Changes when anything a person sees about this fact may have changed.
    pub(crate) async fn mark(&self, of: &Key) -> Result<String, StoreError> {
        let mut bad = Bad::new();
        let mut all = self.latest(std::slice::from_ref(of), &mut bad).await?;
        let of = all.last().map_or(of, |newest| newest.now()).clone();
        // A newer script is no news for the page, and still it is shown.
        let made: Vec<Dependency> =
            all.iter().filter_map(|one| one.made.as_ref()?.names()).cloned().collect();
        let made = self.follow(&made, false, &mut bad).await?.facts.into_iter().flatten();
        all.extend(self.underneath(&all, &mut bad).await?);
        all.extend(made);
        all.extend(self.latest(&self.keys(Some(&Review::scope(&of))).await?, &mut bad).await?);
        Ok(mark(&all, &bad))
    }

    /// Changes when anything in the store has changed.
    pub(crate) async fn pulse(&self) -> Result<String, StoreError> {
        let mut bad = Bad::new();
        let all = self.latest(&self.keys(None).await?, &mut bad).await?;
        Ok(mark(&all, &bad))
    }

    /// Makes an address for a frame. A frame cannot send the secret, so the address is random and opens one version.
    pub(crate) fn ticket(&self, framed: Framed) -> io::Result<String> {
        let ticket = secret()?;
        let mut tickets = self.room.tickets.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if tickets.len() == TICKETS {
            tickets.pop_front();
        }
        tickets.push_back((ticket.clone(), framed));
        Ok(ticket)
    }

    pub(crate) fn framed(&self, ticket: &str) -> Option<Framed> {
        let tickets = self.room.tickets.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        tickets.iter().find(|(open, _)| open == ticket).map(|(_, framed)| framed.clone())
    }
}

fn sources(records: &[Record], seen: &mut BTreeSet<Dependency>) -> Vec<Dependency> {
    let all = records.iter().flat_map(|record| &record.fact.rests_on);
    all.filter(|link| seen.insert((*link).clone())).cloned().collect()
}

/// The page that a comment belongs to, or nothing if the key is something else.
pub fn commented(key: &Key) -> Option<Key> {
    let own = key.as_str().strip_prefix(Review::place().as_str())?.strip_prefix('/')?;
    let of = Key::parse(own.rsplit_once('/')?.0).ok()?;
    comment(&of, key).map(|_| of)
}

/// The number of a comment on `of`, or nothing if the key is something else, such as a comment on a fact below it.
pub fn comment(of: &Key, key: &Key) -> Option<u64> {
    let number = key.as_str().rsplit_once("/c")?.1.parse().ok()?;
    (Review::comment_key(of, number) == *key).then_some(number)
}

/// A person who mends a fact that could not be read must see it, so those count too.
pub fn mark(records: &[Record], bad: &Bad) -> String {
    let mut all = DefaultHasher::new();
    bad.hash(&mut all);
    // The whole record counts and not only its version: with Git, someone can change a version in place.
    for record in records {
        serde_json::to_vec(record).unwrap_or_else(|_| unreachable!("records are always JSON")).hash(&mut all);
    }
    format!("{:x}", all.finish())
}

/// Refuses to go on around the facts that cannot be read.
pub fn whole(bad: Bad) -> Result<(), StoreError> {
    if bad.is_empty() {
        return Ok(());
    }
    Err(StoreError::Unreadable(bad.into_iter().map(|(key, problem)| Unreadable::new(key, problem)).collect()))
}

/// The facts that rest on one that cannot be read, however deep. Nobody can say whether they hold. `unread` has the
/// links to such a one from before it moved.
pub fn unchecked(records: &[Record], bad: &Bad, unread: &BTreeMap<Dependency, String>) -> BTreeSet<Key> {
    let known = Sources::new(records.iter().collect());
    let mut above: BTreeMap<&Key, Vec<&Key>> = BTreeMap::new();
    for record in records {
        for link in &record.fact.rests_on {
            let of = known.meant(link).map_or(&link.key, |place| &records[place].key);
            above.entry(of).or_default().push(&record.key);
        }
    }
    let is_first = |record: &&Record| record.fact.rests_on.iter().any(|link| unread.contains_key(link));
    let first: Vec<&Key> = records.iter().filter(is_first).map(|record| &record.key).collect();
    let mut found: BTreeSet<Key> = first.iter().map(|key| (*key).clone()).collect();
    let mut next: Vec<&Key> = bad.keys().chain(first).collect();
    while let Some(key) = next.pop() {
        for above in above.get(key).into_iter().flatten() {
            if found.insert((*above).clone()) {
                next.push(above);
            }
        }
    }
    found
}

pub fn now() -> Timestamp {
    let millis =
        SystemTime::now().duration_since(UNIX_EPOCH).map(|passed| passed.as_millis()).unwrap_or_default();
    let latest = || Timestamp::from_millis(0).unwrap_or_else(|_| unreachable!("1970 is a date"));
    i64::try_from(millis).ok().and_then(|millis| Timestamp::from_millis(millis).ok()).unwrap_or_else(latest)
}

/// What the core says is wrong underneath one fact.
#[derive(Default)]
pub struct Ground {
    /// Sources that moved, are missing or are stale themselves.
    pub moved: Vec<Key>,
    /// Sources marked wrong, superseded or disputed.
    pub weak: Vec<Key>,
    pub due: Option<Timestamp>,
}

impl Ground {
    pub fn of(finding: Option<&Finding>) -> Self {
        let mut ground = Self::default();
        for reason in finding.into_iter().flat_map(|finding| &finding.reasons) {
            match reason {
                Reason::Stale(keys) => ground.moved.clone_from(keys),
                Reason::WeakSource(keys) => ground.weak.clone_from(keys),
                Reason::Due(due) => ground.due = Some(*due),
                _ => {}
            }
        }
        ground
    }

    pub fn under(record: &Record, underneath: &[Record]) -> Self {
        let mut all = underneath.to_vec();
        all.push(record.clone());
        Self::of(review(&all, now()).iter().find(|finding| finding.key == record.key))
    }
}

/// What must not have moved for a decision to be about what the person saw.
pub fn unmoved(records: &[Record]) -> impl Iterator<Item = Dependency> {
    let versions: BTreeMap<_, _> =
        records.iter().map(|record| (record.key.clone(), record.version)).collect();
    versions.into_iter().map(|(key, version)| Dependency::new(key, version))
}
