use std::future::Future;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::author::MAX_NAME;
use crate::reserved;
use crate::tree::Refused;
use crate::{Author, Change, Entry, Fact, FactId, Key, Recipe, Record, Still, Timestamp, Version};

/// A point in one store's history. Later commits have larger numbers.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct CommitId(pub u64);

/// Which past to read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum At {
    /// Everything recorded so far.
    #[default]
    Latest,
    /// Everything up to and including this commit.
    Commit(CommitId),
    /// Everything recorded on or before this moment. No commits by then means no facts, not an error.
    Time(Timestamp),
}

/// How many lists and objects a value may hold inside each other.
pub const MAX_NESTING: usize = 64;

/// The longest key that a store writes, in characters. Our own names below `sys/` may add 100, because they hold the
/// key of something else.
pub const MAX_KEY: usize = 500;

/// The most bytes that a key may have between two slashes when a store writes it. A file name takes 255, and the rest is
/// for endings such as `.md`.
pub const MAX_PART: usize = 240;

/// One fact to add a version of.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Write {
    /// The fact's name.
    pub key: Key,
    /// The new version's content.
    pub fact: Fact,
    /// The fact stands at this address and moves to `key`. If its content stays the same, it gets no new version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<Key>,
    /// It is a new fact, at an address that another one left. Without this word it is refused.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub anew: bool,
    /// How the new version was made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made: Option<Recipe>,
}

impl Write {
    /// One version to add. The way to make one, so that a new field changes no other place.
    pub fn new(key: Key, fact: Fact) -> Self {
        Self { key, fact, from: None, anew: false, made: None }
    }

    /// The fact stands at `from` until this write.
    #[must_use]
    pub fn moved_from(self, from: Key) -> Self {
        Self { from: Some(from), ..self }
    }

    /// It is meant that this address belonged to another fact.
    #[must_use]
    pub fn anew(self) -> Self {
        Self { anew: true, ..self }
    }

    /// How it was made.
    #[must_use]
    pub fn made(self, recipe: Recipe) -> Self {
        Self { made: Some(recipe), ..self }
    }

    /// Refuses what no store may accept. Every store calls this for each write before it stores anything.
    pub fn check(&self) -> Result<(), StoreError> {
        let length = self.key.as_str().len();
        if length > MAX_KEY + if reserved::is_ours(&self.key) { 100 } else { 0 } {
            return Err(StoreError::LongKey { start: self.key.as_str().chars().take(60).collect(), length });
        }
        if let Some(part) = self.key.as_str().split('/').find(|part| part.len() > MAX_PART) {
            return Err(StoreError::LongPart { start: part.chars().take(60).collect(), length: part.len() });
        }
        if let Some(problem) = self.made.as_ref().and_then(Recipe::problem) {
            return Err(StoreError::WrongRecipe { key: self.key.clone(), problem });
        }
        if let Some(from) = &self.from {
            reserved::check_move(from, &self.key)?;
            let problem = match () {
                () if *from == self.key => "it stands there already: name another address",
                () if self.anew => {
                    "a page that exists cannot be a new one: leave out `anew`, or leave out `from`"
                }
                () => "",
            };
            if !problem.is_empty() {
                return Err(StoreError::WrongMove { key: self.key.clone(), problem: problem.into() });
            }
        }
        if !fits(&self.fact.value, MAX_NESTING) {
            return Err(StoreError::TooDeep(self.key.clone()));
        }
        reserved::check(&self.key, &self.fact.value)
    }
}

/// Stops at the limit, so a hostile value cannot use up the stack here.
fn fits(value: &serde_json::Value, levels: usize) -> bool {
    match value {
        serde_json::Value::Array(items) => levels > 0 && items.iter().all(|item| fits(item, levels - 1)),
        serde_json::Value::Object(fields) => levels > 0 && fields.values().all(|item| fits(item, levels - 1)),
        _ => true,
    }
}

/// The version the author saw. `None` means the key had no fact.
///
/// It may name keys that are only read, so a derived fact can require that its sources have not moved.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expected {
    /// The key that was read.
    pub key: Key,
    /// The version seen there.
    pub version: Option<Version>,
}

/// Everything that one commit does. All of it counts, or nothing.
#[derive(Clone, Debug, Default, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Commit {
    /// What to write.
    pub writes: Vec<Write>,
    /// What its author saw.
    pub expected: Vec<Expected>,
    /// Who writes. A server that knows who asks puts in the names it knows.
    #[serde(default)]
    pub by: Author,
    /// What gets another place in the tree.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<Change>,
    /// What must stand where its author saw it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub still: Vec<Still>,
    /// Entries of another store, with their ids. Only a store that is a copy of it takes them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub copied: Vec<Entry>,
}

impl Commit {
    /// Only writes, as most commits are.
    pub fn new(writes: Vec<Write>, expected: Vec<Expected>, by: Author) -> Self {
        Self { writes, expected, by, ..Self::default() }
    }

    /// Refuses what a store without a tree would pass over in silence.
    pub fn check_only_writes(&self) -> Result<(), StoreError> {
        let has_id = |write: &Write| write.fact.rests_on.iter().any(|link| link.id.is_some());
        let is_old = self.changes.is_empty() && self.still.is_empty() && self.copied.is_empty();
        if is_old && !self.writes.iter().any(has_id) {
            return Ok(());
        }
        Err(StoreError::NotAllowed(
            "this store keeps no tree yet, so nothing of this commit was stored".into(),
        ))
    }
}

/// The result of a commit.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Committed {
    /// The new commit.
    pub commit: CommitId,
    /// When the store recorded it.
    pub recorded_at: Timestamp,
    /// The new version of each write, in the order given.
    pub versions: Vec<Version>,
}

/// What changed after a commit.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
pub struct Changed {
    /// Every change of a place, the oldest first. Take these before the records, and show nothing before `upto` reaches
    /// `last`: until then a new page can be there without its words.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entries: Vec<Entry>,
    /// The newest version of each fact that changed, the oldest change first.
    pub records: Vec<Record>,
    /// The facts that changed and cannot be read. A store that cannot tell when they changed names them each time.
    pub unreadable: Vec<Unreadable>,
    /// Ask again from here. If it is the commit that was asked from, nothing has changed since.
    pub upto: CommitId,
    /// The newest commit that the store had when it answered. Who reads in parts can stop there, even if others go on
    /// writing.
    pub last: CommitId,
}

/// Which items a listing names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Which {
    /// Those with a version, as every fact has one.
    #[default]
    Words,
    /// Also pages in which nobody has written yet, and shortcuts.
    All,
    /// What is in the trash. Two items there can have one address, so it gives where each is read by its id.
    Trash,
}

impl Which {
    fn is_words(&self) -> bool {
        *self == Self::Words
    }
}

/// Which part of a listing to return.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    /// Return only keys after this one.
    pub after: Option<Key>,
    /// Return at most this many keys.
    pub limit: usize,
    /// Which items count.
    #[serde(default, skip_serializing_if = "Which::is_words")]
    pub which: Which,
}

impl Page {
    /// The first keys.
    pub fn first(limit: usize) -> Self {
        Self::next(None, limit)
    }

    /// The keys after this one, or the first ones.
    pub fn next(after: Option<Key>, limit: usize) -> Self {
        Self { after, limit, which: Which::Words }
    }

    /// Refuses what a store without a tree would answer as if it was asked for something else.
    pub fn check_only_words(&self) -> Result<(), StoreError> {
        if self.which.is_words() {
            return Ok(());
        }
        Err(StoreError::NotAllowed("this store keeps no tree yet, so it can list only what has words".into()))
    }
}

/// Why a store refused or failed.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoreError {
    /// Someone else wrote first.
    #[error("`{key}` is at {actual:?}, not {expected:?}: read it again, then redo the change")]
    Conflict {
        /// The key that moved.
        key: Key,
        /// What the author expected.
        expected: Option<Version>,
        /// What the store holds.
        actual: Option<Version>,
    },
    /// The author did not say which version they saw.
    #[error("the write to `{0}` has no expected version: read it first and pass the version you saw")]
    MissingExpectation(Key),
    /// One batch writes the same key twice.
    #[error("`{0}` is written twice in one commit: keep one write per key")]
    DuplicateWrite(Key),
    /// The key is too long to write. One that a store holds already can still be read.
    #[error(
        "the key `{start}…` has {length} characters, and at most {MAX_KEY} are allowed: use a shorter one"
    )]
    LongKey {
        /// How it starts.
        start: String,
        /// How many characters it has.
        length: usize,
    },
    /// A part of the key is too long to write. One that a store holds already can still be read.
    #[error(
        "the part `{start}…` of the key has {length} bytes, and at most {MAX_PART} are allowed, so \
         that it can be the name of a file: use a shorter one"
    )]
    LongPart {
        /// How the part starts.
        start: String,
        /// How many bytes it has.
        length: usize,
    },
    /// A value has too many lists and objects inside each other.
    #[error("the value of `{0}` is nested more than {MAX_NESTING} levels deep: split it into several facts")]
    TooDeep(Key),
    /// The value has a name of Factkeep's own that this version does not know.
    #[error(
        "the value of `{key}` has the single name {name:?}, and a single name that starts with `_` is reserved for \
         Factkeep: use a name without `_`. If a newer Factkeep made this fact, use that version to change it"
    )]
    ReservedValue {
        /// The fact.
        key: Key,
        /// The name in its value.
        name: String,
    },
    /// The value is a tip that is not whole, or it is in no place for one.
    #[error("`{key}`: {problem}")]
    WrongTip {
        /// The fact.
        key: Key,
        /// What is wrong, and what to do.
        problem: String,
    },
    /// The value is a rule of a folder that is not whole, or a rule and its place do not belong together.
    #[error("`{key}`: {problem}")]
    WrongFolder {
        /// The fact.
        key: Key,
        /// What is wrong, and what to do.
        problem: String,
    },
    /// What is about mandates and its place do not belong together.
    #[error("`{key}`: {problem}")]
    WrongMandate {
        /// The fact.
        key: Key,
        /// What is wrong, and what to do.
        problem: String,
    },
    /// A canvas proposal is not whole, or it is in no place for one.
    #[error("`{key}`: {problem}")]
    WrongCanvasProposal {
        /// The fact.
        key: Key,
        /// What is wrong, and what to do.
        problem: String,
    },
    /// The key is in a place of Factkeep's own that this version does not know.
    #[error(
        "`{0}` cannot be written, because `sys` and everything below it is reserved for Factkeep: use a key that \
         does not start with `sys/`. If this is a note or a folder of your own in a vault, rename it. If a newer \
         Factkeep made this fact, use that version to change it"
    )]
    ReservedKey(Key),
    /// A move would cross the border of Factkeep's own place.
    #[error(
        "`{from}` cannot move to `{to}`: `sys` is reserved for Factkeep, so nothing moves into or out of it. Leave \
         the fact where it is, or add a new one under a key that does not start with `sys/`"
    )]
    ReservedMove {
        /// Where the fact is.
        from: Key,
        /// Where it would go.
        to: Key,
    },
    /// The fact stands somewhere else now, so a write to its old address is refused.
    #[error(
        "the page at `{from}` moved to `{to}`: read it there, and write to it there. If you want a new page at \
         `{from}`, say so with `anew`"
    )]
    Moved {
        /// The address that was named.
        from: Key,
        /// Where the fact stands now.
        to: Key,
    },
    /// A move that no store may do.
    #[error("nothing can move to `{key}`: {problem}")]
    WrongMove {
        /// Where the fact would go.
        key: Key,
        /// What is wrong, and what to do.
        problem: String,
    },
    /// The tree does not allow it.
    #[error(transparent)]
    Tree(Refused),
    /// The recipe of a version is not whole, or too long.
    #[error("the recipe of `{key}` cannot be used: {problem}")]
    WrongRecipe {
        /// The fact.
        key: Key,
        /// What is wrong, and what to do. It never repeats the recipe.
        problem: String,
    },
    /// The store holds these facts, but cannot read them. It names every such key among those asked for.
    #[error("{}", unreadable(.0))]
    Unreadable(Vec<Unreadable>),
    /// A name of the author cannot be used.
    #[error(
        "the {0} name of the author cannot be used: give 1 to {MAX_NAME} characters, with no line break and no \
         space at the ends"
    )]
    WrongName(String),
    /// Whoever asks may not do this. Only a store that knows who asks says so.
    #[error("this is not allowed: {0}")]
    NotAllowed(String),
    /// A person put another window in the place of this running copy, so it writes nothing more.
    #[error("{0}")]
    Replaced(String),
    /// The content of the write is not right, and what to do instead.
    #[error("{0}")]
    Invalid(String),
    /// The requested point in history does not exist.
    #[error("commit {0:?} is not in this store: use a commit this store returned")]
    UnknownCommit(CommitId),
    /// Something the write depends on has a change that is not recorded yet, so it can still move.
    #[error("{0}")]
    NotRecorded(String),
    /// The storage underneath failed.
    #[error("the storage failed: {0}")]
    Backend(String),
}

/// A fact that is in the store but cannot be read.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Unreadable {
    /// The fact.
    pub key: Key,
    /// What is wrong with it and what to do.
    pub problem: String,
    /// The item, if the store can tell. Another one can have the same key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
}

impl Unreadable {
    /// One that only its key names.
    pub fn new(key: Key, problem: String) -> Self {
        Self { key, problem, id: None }
    }
}

fn unreadable(facts: &[Unreadable]) -> String {
    let each = facts.iter().map(|fact| format!("`{}` cannot be read: {}", fact.key, fact.problem));
    each.collect::<Vec<_>>().join("\n")
}

/// Collects every result, or names every fact that cannot be read.
pub fn all_or_unreadable<T>(
    found: impl Iterator<Item = Result<T, StoreError>>,
) -> Result<Vec<T>, StoreError> {
    let (mut all, mut unreadable) = (Vec::new(), Vec::new());
    for one in found {
        match one {
            Err(StoreError::Unreadable(bad)) => unreadable.extend(bad),
            one => all.push(one?),
        }
    }
    if unreadable.is_empty() { Ok(all) } else { Err(StoreError::Unreadable(unreadable)) }
}

/// Where facts are kept.
///
/// A store is opened with a [`Clock`](crate::Clock) and stamps each commit from it. If the clock goes back, it
/// uses the date of the commit before, so that no commit appears in a view of a time before it was made. It calls
/// [`Write::check`] for each write and [`Author::check`] for the author. Every store passes the same tests, in the `factkeep-conformance` crate.
pub trait Store: Send + Sync {
    /// Reads facts in the order asked, with `None` for each that does not exist.
    fn get_many(
        &self,
        keys: &[Key],
        at: At,
    ) -> impl Future<Output = Result<Vec<Option<Record>>, StoreError>> + Send;

    /// Reads every version of each key, oldest first, in the order asked. A key with no fact has no versions.
    fn history(
        &self,
        keys: &[Key],
        at: At,
    ) -> impl Future<Output = Result<Vec<Vec<Record>>, StoreError>> + Send;

    /// Lists keys in order. `scope` keeps that key and everything below it.
    fn scan(
        &self,
        scope: Option<&Key>,
        page: Page,
        at: At,
    ) -> impl Future<Output = Result<Vec<Key>, StoreError>> + Send;

    /// Does everything of a commit, or nothing if any expected version has moved.
    /// It adds versions and never overwrites one.
    ///
    /// A write that repeats the latest version exactly adds none and returns that version. If nothing changes at
    /// all, the result names the last commit, or commit 0 with the present time if there is none yet.
    ///
    /// Each new version shows `by`. If it is empty, a store may name whom its storage knows.
    fn apply(&self, commit: Commit) -> impl Future<Output = Result<Committed, StoreError>> + Send;

    /// [`Store::apply`] for a commit that only writes. No store has its own.
    fn commit(
        &self,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        by: Author,
    ) -> impl Future<Output = Result<Committed, StoreError>> + Send {
        self.apply(Commit::new(writes, expected, by))
    }

    /// Reads the newest version of each fact that changed after a commit, in the order of the commits. Commit 0
    /// gives every fact.
    ///
    /// It ends only between two commits, so it may give a few more than `limit`. A fact that cannot be read is left
    /// out. A store need not write this: it follows from the other calls. One that can answer faster should.
    fn changed(
        &self,
        after: CommitId,
        limit: usize,
    ) -> impl Future<Output = Result<Changed, StoreError>> + Send {
        crate::changed::from_the_other_calls(self, after, limit)
    }
}
