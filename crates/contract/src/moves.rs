//! Who stands at an address, worked out from the moves that a store kept. Memory, SQLite and a vault all ask this, so
//! none of them can answer in its own way. It only asks for moves and versions, and stores nothing.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::{
    Address, Author, Before, CommitId, Expected, FactId, Key, Record, StoreError, Timestamp, Version, Write,
};

/// One move, as a store keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    /// Its number among all moves of the store, from 1. Later moves have larger numbers.
    pub number: u64,
    /// The commit that moved the fact.
    pub commit: CommitId,
    /// When the store recorded it.
    pub moved_at: Timestamp,
    /// Who moved it.
    pub by: Author,
    /// The address it left.
    pub from: Key,
    /// The address it went to.
    pub to: Key,
    /// The last version it had at `from`.
    pub version: Version,
}

/// The moves of a store that has them in memory.
#[derive(Clone, Debug, Default)]
pub struct Moves {
    /// The oldest first. The first one is number 1.
    all: Vec<Move>,
    /// Where in `all` each key was left, and where each one was gone to.
    left: BTreeMap<Key, Vec<usize>>,
    came: BTreeMap<Key, Vec<usize>>,
}

impl Moves {
    /// Adds a move after all others. Its number is given here.
    pub fn add(&mut self, one: Move) {
        self.left.entry(one.from.clone()).or_default().push(self.all.len());
        self.came.entry(one.to.clone()).or_default().push(self.all.len());
        self.all.push(Move { number: self.all.len() as u64 + 1, ..one });
    }

    /// How many there were after this commit.
    pub fn upto(&self, commit: CommitId) -> u64 {
        self.all.partition_point(|one| one.commit <= commit) as u64
    }

    /// Every key that something ever left, in order.
    pub fn left_keys(&self) -> impl Iterator<Item = &Key> {
        self.left.keys()
    }

    /// Every key that something ever went to, in order.
    pub fn came_keys(&self) -> impl Iterator<Item = &Key> {
        self.came.keys()
    }

    /// [`Log::left`] as it was after this commit.
    pub fn left(&self, key: &Key, end: u64, at: CommitId) -> Option<Move> {
        self.last(&self.left, key, end, at)
    }

    /// [`Log::came`] as it was after this commit.
    pub fn came(&self, key: &Key, end: u64, at: CommitId) -> Option<Move> {
        self.last(&self.came, key, end, at)
    }

    /// [`Log::next`] as it was after this commit.
    pub fn next(&self, key: &Key, start: u64, at: CommitId) -> Option<Move> {
        let all = self.left.get(key)?;
        let next = &self.all[*all.get(all.partition_point(|index| (*index as u64) < start))?];
        (next.commit <= at).then(|| next.clone())
    }

    fn last(&self, of: &BTreeMap<Key, Vec<usize>>, key: &Key, end: u64, at: CommitId) -> Option<Move> {
        let all = of.get(key)?;
        let end = end.min(self.upto(at) + 1);
        let last = all.partition_point(|index| (*index as u64) + 1 < end).checked_sub(1)?;
        Some(self.all[all[last]].clone())
    }
}

/// What a store must be able to say about its moves and versions, as they were after one commit. It leaves out everything
/// later, so that no answer about the past can tell of it. "Before" a number leaves out that move and later ones.
pub trait Log {
    /// The last move away from `key` before `end`.
    fn left(&self, key: &Key, end: u64) -> Result<Option<Move>, StoreError>;
    /// The last move to `key` before `end`.
    fn came(&self, key: &Key, end: u64) -> Result<Option<Move>, StoreError>;
    /// The first move away from `key` after `start`.
    fn next(&self, key: &Key, start: u64) -> Result<Option<Move>, StoreError>;
    /// The id that begins with the first version above `above` that was written at `key`, if there is one.
    fn begun(&self, key: &Key, above: Version) -> Result<Option<FactId>, StoreError>;
    /// The key of the version with this place in a commit, counted from 1 in the order of the keys, and the number of the
    /// last move up to that commit.
    fn written(&self, commit: CommitId, place: usize) -> Result<Option<(Key, u64)>, StoreError>;
    /// The newest version above `above` that was written at `key`, and not above `upto` if there is one.
    fn newest(&self, key: &Key, above: Version, upto: Option<Version>)
    -> Result<Option<Version>, StoreError>;
    /// Whether the store still has what stands at `key`. Only one that others can change too, such as a folder, ever says
    /// no, and it gives an error if something is there that it cannot read.
    fn holds(&self, _key: &Key) -> Result<bool, StoreError> {
        Ok(true)
    }
}

/// A stretch of the versions of one fact, all written at one address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stretch {
    /// The address.
    pub key: Key,
    /// Its versions here are larger than this.
    pub above: Version,
    /// The move that ended it. The versions here go up to the one that it names.
    pub left: Option<Move>,
}

/// One fact with all its addresses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trace {
    /// The oldest first. There is always one.
    pub stretches: Vec<Stretch>,
}

impl Trace {
    /// The fact that a read of `key` gives: the one that stands there, or else the one that left it last. Below
    /// [`FactId::SCOPE`] it is the one with this id. `None` if nobody ever wrote or moved anything there.
    pub fn find(log: &impl Log, key: &Key) -> Result<Option<Self>, StoreError> {
        let Some(id) = FactId::at(key) else {
            let trace = Self::of(log, key)?;
            return Ok(trace.newest(log)?.is_some().then_some(trace));
        };
        let (commit, place) = id.first();
        let Some((written_at, start)) = log.written(commit, place)? else { return Ok(None) };
        let trace = Self::on(log, written_at, start)?;
        Ok((trace.id(log)? == Some(id)).then_some(trace))
    }

    /// Like [`Trace::find`] for an address, also if nothing was ever there.
    pub fn of(log: &impl Log, key: &Key) -> Result<Self, StoreError> {
        match log.left(key, u64::MAX)? {
            Some(left) if !is_taken_again(log, key, &left)? => Self::on(log, left.to, left.number),
            _ => Self::back(log, key.clone(), u64::MAX),
        }
    }

    /// The fact that stood at `key` after the move with the number `start`, wherever it went from there.
    pub fn on(log: &impl Log, mut key: Key, mut start: u64) -> Result<Self, StoreError> {
        while let Some(next) = log.next(&key, start)? {
            (key, start) = (next.to, next.number);
        }
        Self::back(log, key, u64::MAX)
    }

    /// The fact that stands at `key`, with every address before it.
    fn back(log: &impl Log, mut key: Key, mut end: u64) -> Result<Self, StoreError> {
        let (mut stretches, mut left) = (Vec::new(), None);
        loop {
            let gone = log.left(&key, end)?;
            match log.came(&key, end)? {
                Some(came) if gone.as_ref().is_none_or(|gone| gone.number < came.number) => {
                    stretches.push(Stretch { key, above: came.version, left });
                    key = came.from.clone();
                    end = came.number;
                    left = Some(came);
                }
                _ => {
                    let above = gone.map_or(Version(0), |gone| gone.version);
                    stretches.push(Stretch { key, above, left });
                    stretches.reverse();
                    return Ok(Self { stretches });
                }
            }
        }
    }

    /// Where it stands.
    pub fn key(&self) -> &Key {
        &self.stretches[self.stretches.len() - 1].key
    }

    /// Its id, or `None` if no version of it was written.
    pub fn id(&self, log: &impl Log) -> Result<Option<FactId>, StoreError> {
        log.begun(&self.stretches[0].key, self.stretches[0].above)
    }

    /// The newest version, and the address at which it was written.
    pub fn newest(&self, log: &impl Log) -> Result<Option<(&Key, Version)>, StoreError> {
        for Stretch { key, above, left } in self.stretches.iter().rev() {
            if let Some(version) = log.newest(key, *above, left.as_ref().map(|left| left.version))? {
                return Ok(Some((key, version)));
            }
        }
        Ok(None)
    }

    /// The addresses it left, the oldest first.
    pub fn addresses(&self) -> Vec<Address> {
        let left = self.stretches.iter().filter_map(|stretch| stretch.left.as_ref());
        let address = |left: &Move| Address {
            key: left.from.clone(),
            to: left.to.clone(),
            version: left.version,
            commit: left.commit,
            moved_at: left.moved_at,
            by: left.by.clone(),
        };
        left.map(address).collect()
    }

    /// Fills in what a store does not keep with a version: the id, and for the newest version its address of now and the
    /// ones before.
    pub fn complete(&self, log: &impl Log, newest: Record) -> Result<Record, StoreError> {
        Ok(Record {
            id: self.id(log)?,
            key: self.key().clone(),
            addresses: self.addresses(),
            before: self.before(log)?,
            ..newest
        })
    }

    /// The facts that stood at one of its addresses before it. A fact that moves never takes an address of another
    /// one, so this can only be where it began.
    pub fn before(&self, log: &impl Log) -> Result<Vec<Before>, StoreError> {
        let mut found: Vec<Before> = Vec::new();
        let first = &self.stretches[0];
        let (key, mut above) = (&first.key, first.above);
        let mut end = first.left.as_ref().map_or(u64::MAX, |left| left.number);
        while above > Version(0) {
            let Some(gone) = log.left(key, end)? else { break };
            // One that left, came back and left again is one fact, so its first stretch says where to look on.
            let other = Self::back(log, key.clone(), gone.number)?;
            if let Some(id) = other.id(log)? {
                found.push(Before { key: key.clone(), version: gone.version, id });
            }
            above = other.stretches[0].above;
            end = other.stretches[0].left.as_ref().map_or(gone.number, |left| left.number);
        }
        found.reverse();
        Ok(found)
    }
}

/// Whether a fact stands at `key`, so that a list names it.
pub fn stands(log: &impl Log, key: &Key) -> Result<bool, StoreError> {
    match log.left(key, u64::MAX)? {
        Some(left) => is_taken_again(log, key, &left),
        None => Ok(log.came(key, u64::MAX)?.is_some() || log.newest(key, Version(0), None)?.is_some()),
    }
}

/// Whether something came to `key` after this move away from it, or began there.
fn is_taken_again(log: &impl Log, key: &Key, left: &Move) -> Result<bool, StoreError> {
    let came = log.came(key, u64::MAX)?.is_some_and(|came| came.number > left.number);
    Ok(came || log.newest(key, left.version, None)?.is_some())
}

/// What a store does with one write that it may do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Admitted {
    /// The newest version of the fact and where it was written, or `None` if this write begins a fact.
    pub newest: Option<(Key, Version)>,
    /// A new version gets the number after this one.
    pub last: Version,
}

/// Decides about the writes of one commit, or refuses all of them. Every store asks this under its lock, before it stores
/// anything. The answer has one entry for each write, in the order given.
pub fn admit(log: &impl Log, writes: &[Write], expected: &[Expected]) -> Result<Vec<Admitted>, StoreError> {
    let seen: HashMap<&Key, Option<Version>> =
        expected.iter().map(|expected| (&expected.key, expected.version)).collect();
    let (mut written, mut left) = (HashSet::new(), HashSet::new());
    for write in writes {
        write.check()?;
        if !written.insert(&write.key) {
            return Err(StoreError::DuplicateWrite(write.key.clone()));
        }
        for key in write.from.iter().chain([&write.key]) {
            if !seen.contains_key(key) {
                return Err(StoreError::MissingExpectation(key.clone()));
            }
        }
        if let Some(from) = write.from.as_ref().filter(|from| !left.insert(*from)) {
            return Err(refused(
                &write.key,
                &format!("`{from}` is moved twice in one commit: keep one move"),
            ));
        }
    }
    if let Some(key) = writes.iter().map(|write| &write.key).find(|key| left.contains(key)) {
        return Err(refused(
            key,
            "the page that stands there leaves in the same commit: use one commit for each",
        ));
    }
    let admitted = writes.iter().map(|write| admit_one(log, write)).collect::<Result<Vec<_>, _>>()?;
    for Expected { key, version } in expected {
        let trace = Trace::of(log, key)?;
        // What is only read may have moved, and counts by its version. What is written must stand at this address.
        let there = trace.key() == key || !written.contains(key);
        let actual = if there { present(log, &trace)?.map(|(_, version)| version) } else { None };
        if actual != *version {
            return Err(StoreError::Conflict { key: key.clone(), expected: *version, actual });
        }
    }
    Ok(admitted)
}

/// The newest version, unless the store no longer has what stood there.
fn present(log: &impl Log, trace: &Trace) -> Result<Option<(Key, Version)>, StoreError> {
    let holds = log.holds(trace.key())?;
    Ok(trace.newest(log)?.filter(|_| holds).map(|(key, version)| (key.clone(), version)))
}

fn admit_one(log: &impl Log, write: &Write) -> Result<Admitted, StoreError> {
    if let Some(from) = &write.from {
        let (written_at, last) = may_go(log, from, &write.key)?;
        return Ok(Admitted { newest: Some((written_at, last)), last });
    }
    let target = Trace::of(log, &write.key)?;
    if *target.key() == write.key {
        let last = target.newest(log)?.map_or(Version(0), |(_, version)| version);
        return Ok(Admitted { newest: present(log, &target)?, last });
    }
    if !write.anew {
        return Err(StoreError::Moved { from: write.key.clone(), to: target.key().clone() });
    }
    let gone = log.left(&write.key, u64::MAX)?.map_or(Version(0), |gone| gone.version);
    Ok(Admitted { newest: None, last: gone })
}

/// Whether the fact at `from` may go to `to`. Gives the newest version it has, and where that was written.
pub fn may_go(log: &impl Log, from: &Key, to: &Key) -> Result<(Key, Version), StoreError> {
    let source = Trace::of(log, from)?;
    if source.key() != from {
        return Err(StoreError::Moved { from: from.clone(), to: source.key().clone() });
    }
    let Some(newest) = present(log, &source)? else {
        return Err(refused(to, &format!("there is no page at `{from}`: look where it stands now")));
    };
    let target = Trace::of(log, to)?;
    let is_new = target.key() == to && target.newest(log)?.is_none();
    if is_new || (target.key() == from && target.key() != to) {
        return Ok(newest);
    }
    if target.key() == to && present(log, &target)?.is_some() {
        return Err(refused(to, "another page stands there: move that one first, or choose another address"));
    }
    Err(StoreError::given_away(to))
}

impl StoreError {
    /// Says that a page which exists cannot go to an address that another one left.
    pub fn given_away(to: &Key) -> Self {
        refused(
            to,
            "another page stood there, and old links still name it: write a new page there with `anew`, and put the \
             words of this one into it",
        )
    }
}

fn refused(key: &Key, problem: &str) -> StoreError {
    StoreError::WrongMove { key: key.clone(), problem: problem.into() }
}
