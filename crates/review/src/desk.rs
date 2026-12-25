//! What every request needs: the store, the seal and the open frames.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use factkeep_contract::{
    Act, At, Expected, Key, Page, Record, Review, Status, Store, StoreError, Timestamp, Unreadable, Version,
    is_kept,
};
use factkeep_core::{Finding, Reason, Stand, Standing, review, standing};

use crate::files::Files;
use crate::seal::{Trust, digest, secret};

/// A request that cannot be answered, in words for the person.
#[derive(Debug)]
pub struct Refusal {
    pub status: u16,
    pub problem: String,
}

impl Refusal {
    pub fn new(status: u16, problem: impl Into<String>) -> Self {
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

/// What everyone who looks at one store shares.
pub struct Room {
    pub(crate) trust: Trust,
    /// In minutes. The page shows every date in it, so that a day is the same day everywhere.
    pub(crate) utc_offset: i32,
    pub(crate) files: Files,
    tickets: Mutex<VecDeque<(String, Framed)>>,
}

impl Room {
    pub(crate) fn new(trust: Trust, utc_offset: i32, files: Files) -> Self {
        Self { trust, utc_offset, files, tickets: Mutex::default() }
    }

    /// A room for a store where the author of a commit is proved: only a person can write below `sys/reviews`, under
    /// their own name, and a stored version never changes. Anywhere else, an agent could approve its own work.
    pub fn with_proved_authors(files: Files) -> Self {
        Self::new(Trust::Author, 0, files)
    }
}

/// One person at the store of a room.
pub struct Desk<S> {
    pub(crate) store: Arc<S>,
    pub(crate) by: String,
    pub(crate) room: Arc<Room>,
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
    /// What each approved version rests on, as it is stored now. A version is missing if that cannot be read.
    under: BTreeMap<Version, String>,
}

/// The content of facts at exact versions, each as its digest.
pub type Contents = HashMap<(Key, Version), String>;

/// Names the exact facts that a record rests on directly.
pub fn under(record: &Record, contents: &Contents) -> String {
    let sources = record.fact.rests_on.iter();
    let each = sources.map(|source| (source, contents.get(&(source.key.clone(), source.version))));
    digest(&each.collect::<Vec<_>>())
}

/// Names exactly what a person was shown: the record, and what it rests on directly.
pub fn shown(record: &Record, under: &str) -> String {
    digest(&(&record.key, record.version, &record.fact, under))
}

impl<S: Store> Desk<S> {
    /// What this person sees and does. The store must already know what they may write.
    pub fn new(store: Arc<S>, by: String, room: Arc<Room>) -> Self {
        Self { store, by, room }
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
                    Err(error) => return Err(error),
                }
            }
        }
        Ok(found)
    }

    pub(crate) async fn keys(&self, scope: Option<&Key>) -> Result<Vec<Key>, StoreError> {
        let mut found: Vec<Key> = Vec::new();
        loop {
            let page = Page { after: found.last().cloned(), limit: PAGE };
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
        let mut seen: BTreeSet<Key> = records.iter().map(|record| record.key.clone()).collect();
        let mut found: Vec<Record> = Vec::new();
        let mut next = sources(records, &mut seen);
        while !next.is_empty() {
            let level = self.latest(&next, bad).await?;
            next = sources(&level, &mut seen);
            found.extend(level);
        }
        Ok(found)
    }

    pub(crate) async fn reviewed(&self, keys: &[Key], bad: &mut Bad) -> Result<Vec<Reviewed>, StoreError> {
        let decisions: Vec<Key> = keys.iter().map(Review::decision_key).collect();
        let versions = self.histories(keys, bad).await?;
        let decided = self.histories(&decisions, bad).await?;
        let both = versions.into_iter().zip(decided);
        let mut found: Vec<Reviewed> = both
            .map(|(versions, decisions)| Reviewed { versions, decisions, under: BTreeMap::new() })
            .collect();

        // Only what the person approved counts, so that an agent cannot make the app read more.
        let approved = |reviewed: &Reviewed| -> Vec<Version> {
            let decisions = reviewed.decisions.iter().filter(|decision| {
                let review = Review::read(&decision.fact).and_then(Result::ok);
                review.is_some_and(|review| review.act == Act::Approve)
                    && self.sealed(decision, &reviewed.versions)
            });
            let of = |decision| Review::version_of(decision, &reviewed.versions.first()?.key);
            decisions.filter_map(of).collect()
        };
        let wanted: Vec<Vec<Version>> = found.iter().map(approved).collect();
        let records = |reviewed: &Reviewed, wanted: &[Version]| -> Vec<Record> {
            reviewed.versions.iter().filter(|record| wanted.contains(&record.version)).cloned().collect()
        };
        let records: Vec<Vec<Record>> =
            found.iter().zip(&wanted).map(|(reviewed, wanted)| records(reviewed, wanted)).collect();
        // Whoever shows an artifact reads what is under it too, and says there what cannot be read.
        let mut unread = Bad::new();
        let contents = self.contents(&records.concat(), &mut unread).await?;
        for (reviewed, records) in found.iter_mut().zip(&records) {
            let whole = |record: &&Record| {
                !record.fact.rests_on.iter().any(|source| unread.contains_key(&source.key))
            };
            let each = records.iter().filter(whole).map(|record| (record.version, under(record, &contents)));
            reviewed.under = each.collect();
        }
        Ok(found)
    }

    /// The content of everything that these records rest on directly, at the versions they used.
    pub(crate) async fn contents(&self, records: &[Record], bad: &mut Bad) -> Result<Contents, StoreError> {
        let mut wanted: BTreeMap<Key, BTreeSet<Version>> = BTreeMap::new();
        for source in records.iter().flat_map(|record| &record.fact.rests_on) {
            wanted.entry(source.key.clone()).or_default().insert(source.version);
        }
        let keys: Vec<Key> = wanted.keys().cloned().collect();
        let mut found = Contents::new();
        for keys in keys.chunks(PAGE) {
            for record in self.histories(keys, bad).await?.iter().flatten() {
                if wanted.get(&record.key).is_some_and(|versions| versions.contains(&record.version)) {
                    found.insert((record.key.clone(), record.version), digest(&record.fact));
                }
            }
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

    /// Every comment on a fact, each with its history, in the order they were made.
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
        let version = Review::version_of(stored, &versions.first()?.key)?;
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

    /// Whether a comment still asks for something. Only the person can settle what the person asked.
    pub(crate) fn is_open(&self, history: &[Record], versions: &[Record]) -> bool {
        let settled = |record: &&Record| record.fact.status != Status::Proposed;
        if history.first().is_some_and(|first| self.sealed(first, versions)) {
            !history.iter().filter(settled).any(|record| self.sealed(record, versions))
        } else {
            !history.last().as_ref().is_some_and(settled)
        }
    }

    pub(crate) fn stand<'a>(&self, record: &Record, reviewed: &'a Reviewed) -> Stand<'a> {
        let stand =
            standing(record, &reviewed.decisions, |decision| self.decided_by_person(decision, reviewed));
        let Standing::Waiting(before) = stand.standing else { return stand };
        let accepted = |one: &&Record| self.room.trust.accepts(one);
        // A decision about this very version counts more than how it was written.
        let decided = self.decided(reviewed);
        let last = decided.iter().rev().find(|(version, ..)| *version == record.version);
        if accepted(&record) && last.is_some_and(|(_, act, _)| *act == Act::Approve) {
            return Stand { standing: Standing::Approved, ..stand };
        }
        let earlier = reviewed.versions.iter().filter(|one| one.version < record.version);
        let before = before.max(earlier.filter(accepted).map(|one| one.version).max());
        Stand { standing: Standing::Waiting(before), ..stand }
    }

    /// Changes when anything a person sees about this fact may have changed.
    pub(crate) async fn mark(&self, of: &Key) -> Result<String, StoreError> {
        let mut bad = Bad::new();
        let mut all = self.latest(std::slice::from_ref(of), &mut bad).await?;
        all.extend(self.underneath(&all, &mut bad).await?);
        all.extend(self.latest(&self.keys(Some(&Review::scope(of))).await?, &mut bad).await?);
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

fn sources(records: &[Record], seen: &mut BTreeSet<Key>) -> Vec<Key> {
    let all = records.iter().flat_map(|record| &record.fact.rests_on).map(|source| source.key.clone());
    all.filter(|key| seen.insert(key.clone())).collect()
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
    Err(StoreError::Unreadable(bad.into_iter().map(|(key, problem)| Unreadable { key, problem }).collect()))
}

/// The facts that rest on one that cannot be read, however deep. Nobody can say whether they hold.
pub fn unchecked(records: &[Record], bad: &Bad) -> BTreeSet<Key> {
    let mut above: BTreeMap<&Key, Vec<&Key>> = BTreeMap::new();
    for record in records {
        for source in &record.fact.rests_on {
            above.entry(&source.key).or_default().push(&record.key);
        }
    }
    let mut found = BTreeSet::new();
    let mut next: Vec<&Key> = bad.keys().collect();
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
pub fn unmoved(records: &[Record]) -> impl Iterator<Item = Expected> {
    let versions: BTreeMap<_, _> =
        records.iter().map(|record| (record.key.clone(), record.version)).collect();
    versions.into_iter().map(|(key, version)| Expected { key, version: Some(version) })
}
