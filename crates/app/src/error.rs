use factkeep_contract::tree::Refused;
use factkeep_contract::{CommitId, Key, Record, StoreError, Timestamp, Version};
use serde::Serialize;

use crate::{AnyStore, PageUnfit};

/// Why a question or a change was refused.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum Error {
    /// The view holds no such fact.
    #[error("there is no fact `{0}` in this view: search for it, or check the key")]
    NotFound(Key),
    /// The key is taken.
    #[error("`{}` already has a fact, at version {}: change that one, or use another key", .0.key, .0.version.0)]
    Exists(Box<Record>),
    /// A fact is not at the version its author saw.
    #[error("`{key}` is {}, not {}: read it again, then redo the change from there", at(current.as_ref().map(|now| now.version)), at(*saw))]
    Conflict {
        /// The fact that moved.
        key: Key,
        /// What the author saw.
        saw: Option<Version>,
        /// What the store holds now.
        current: Option<Box<Record>>,
    },
    /// A task of a team holds a lock on it. Nothing was written.
    #[error(
        "`{key}` is locked by `{task}` until {until}: nothing was written. Wait until that task is finished"
    )]
    Locked {
        /// What is locked.
        key: Key,
        /// The task that holds the lock.
        task: Key,
        /// When the lock ends.
        until: Timestamp,
    },
    /// An agent holds tasks with a scope, and this lies in none of them. Nothing was written.
    #[error("{}", outside(key, scopes))]
    OutsideScope {
        /// What lies outside.
        key: Key,
        /// The scopes of the tasks that the agent holds.
        scopes: Vec<Key>,
    },
    /// A page would get values that its kind does not take. Nothing was written.
    #[error("{}", unfit(.0))]
    DoesNotFit(Vec<PageUnfit>),
    /// A change was asked of a past view.
    #[error("this is a view of the past, which is read-only: make the change without a past date")]
    PastView,
    /// Another view was asked of a past view.
    #[error("this view is fixed to a past date and cannot show another one: open the store again")]
    FixedView,
    /// The store changed during every reading.
    #[error("the store kept changing while it was read: try again")]
    Busy,
    /// The request makes no sense.
    #[error("{0}")]
    Invalid(String),
    /// The address names no store that can be opened.
    #[error("{0}")]
    Address(String),
    /// The project file is missing, wrong or already there.
    #[error("{0}")]
    Project(String),
    /// An edge cannot be filled like this.
    #[error("{0}")]
    Edge(String),
    /// The server with the ledger gave no answer that can be used. The edge stays as it is.
    #[error(
        "{0}. Nothing more was copied, and what the edge has stays as it is: `factkeep check` there shows its date"
    )]
    Away(String),
    /// An edge has a commit that the copy did not make.
    #[error("{}", foreign(*commit, name.as_deref(), facts))]
    Foreign {
        /// Its number at the edge.
        commit: CommitId,
        /// What Git calls it.
        name: Option<String>,
        /// The facts it changed, as far as that can be seen.
        facts: Vec<Key>,
    },
    /// There are no notes and no surfaces to build.
    #[error(
        "there is nothing to build: this store has no notes with lists, and `.factkeep.toml` names no `[[surface]]` \
         for it"
    )]
    NotAVault,
    /// The store refused or failed.
    #[error(transparent)]
    Store(#[from] StoreError),
}

fn at(version: Option<Version>) -> String {
    version.map_or("missing".into(), |version| format!("at version {}", version.0))
}

fn outside(key: &Key, scopes: &[Key]) -> String {
    let mut named: Vec<String> = Vec::new();
    for scope in scopes.iter().map(|scope| format!("`{scope}`")) {
        if !named.contains(&scope) {
            named.push(scope);
        }
    }
    let of = if named.len() == 1 { "the scope of the task" } else { "the scopes of the tasks" };
    let place = key.as_str().rsplit_once('/').map_or(key.as_str(), |(place, _)| place);
    format!(
        "`{key}` is outside {}, {of} you hold: nothing was written. If it is needed, ask for a task with \
         \"scope\": \"{place}\", and say in its goal what is needed there",
        named.join(" and ")
    )
}

fn unfit(pages: &[PageUnfit]) -> String {
    let one = |page: &PageUnfit| {
        let all: Vec<&str> = page.values.iter().map(|value| value.fits.as_str()).collect();
        format!("{} (`{}`)", all.join(". "), page.key)
    };
    let pages: Vec<String> = pages.iter().map(one).collect();
    format!("{}. Nothing was written: change this, and try again", pages.join(". "))
}

fn foreign(commit: CommitId, name: Option<&str>, facts: &[Key]) -> String {
    let what = named(facts).map(|facts| format!(", and changed {facts}")).unwrap_or_default();
    let (which, keep) = match name {
        Some(name) => (
            format!("commit {}", name.chars().take(12).collect::<String>()),
            format!("Keep it on a branch of its own with `git branch my-change {name}`. Then "),
        ),
        None => (format!("commit {}", commit.0), "Keep what you need of it. Then ".into()),
    };
    format!(
        "someone else made {which} at this edge{what}. Nothing was copied, because a copy never overwrites anything, \
         and the numbers of the versions would no longer be those of the server. {keep}begin a new edge in an empty \
         place"
    )
}

/// A few facts, for a message.
pub(crate) fn named(facts: &[Key]) -> Option<String> {
    const SHOWN: usize = 5;
    let shown: Vec<_> = facts.iter().take(SHOWN).map(|key| format!("`{key}`")).collect();
    let more = facts.len().saturating_sub(SHOWN);
    let more = if more > 0 { format!(" and {more} more") } else { String::new() };
    (!facts.is_empty()).then(|| shown.join(", ") + &more)
}

/// An error as data. This is the JSON a caller gets.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Report {
    /// A word that does not change between releases.
    pub code: &'static str,
    /// What is wrong and what to do next.
    pub message: String,
    /// The fact as it is now, if the change must be redone from it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<Record>,
    /// The values that do not fit, if that is why.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<UnfitValue>,
}

/// A value that the kind of its page does not take.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UnfitValue {
    /// The page.
    pub key: Key,
    /// The word in the page.
    pub name: String,
    /// What fits, in a sentence for people.
    pub fits: String,
}

impl Error {
    /// The same, with the name that a store in Git has for a foreign commit.
    pub fn with_name_from(self, edge: &AnyStore) -> Self {
        match (self, edge) {
            (Self::Foreign { commit, name: None, facts }, AnyStore::Vault(vault)) => {
                // Without its name the message still has its number.
                Self::Foreign { commit, name: vault.commit_name(commit).ok().flatten(), facts }
            }
            (error, _) => error,
        }
    }

    /// The error as data.
    pub fn report(&self) -> Report {
        let current = match self {
            Self::Exists(record) => Some((**record).clone()),
            Self::Conflict { current, .. } => current.as_deref().cloned(),
            _ => None,
        };
        let values = match self {
            Self::DoesNotFit(pages) => pages.iter().flat_map(PageUnfit::told).collect(),
            _ => Vec::new(),
        };
        Report { code: self.code(), message: self.to_string(), current, values }
    }

    fn code(&self) -> &'static str {
        match self {
            Self::NotFound(_) => "not_found",
            Self::Exists(_) => "exists",
            Self::Conflict { .. } | Self::Store(StoreError::Conflict { .. }) => "conflict",
            Self::Store(StoreError::Moved { .. } | StoreError::Tree(Refused::Left { .. })) => "moved",
            Self::Store(StoreError::Tree(Refused::MovedSince { .. })) => "conflict",
            Self::Locked { .. } => "locked",
            Self::OutsideScope { .. } => "outside_scope",
            Self::DoesNotFit(_) => "does_not_fit",
            Self::PastView => "past_view",
            Self::FixedView => "fixed_view",
            Self::Busy => "busy",
            Self::Invalid(_)
            | Self::Store(
                StoreError::MissingExpectation(_)
                | StoreError::DuplicateWrite(_)
                | StoreError::TooDeep(_)
                | StoreError::ReservedValue { .. }
                | StoreError::WrongTip { .. }
                | StoreError::WrongFolder { .. }
                | StoreError::WrongMandate { .. }
                | StoreError::WrongCanvasProposal { .. }
                | StoreError::ReservedKey(_)
                | StoreError::ReservedMove { .. }
                | StoreError::WrongMove { .. }
                | StoreError::WrongRecipe { .. }
                | StoreError::Tree(_)
                | StoreError::WrongName(_)
                | StoreError::LongKey { .. }
                | StoreError::LongPart { .. }
                | StoreError::Invalid(_),
            ) => "invalid",
            Self::Store(StoreError::Unreadable(_)) => "unreadable",
            Self::Store(StoreError::NotAllowed(_)) => "forbidden",
            Self::Store(StoreError::Replaced(_)) => "replaced",
            Self::Address(_) => "address",
            Self::Project(_) => "project",
            Self::Edge(_) => "edge",
            Self::Away(_) => "away",
            Self::Foreign { .. } => "foreign_commit",
            Self::NotAVault => "not_a_vault",
            Self::Store(
                StoreError::UnknownCommit(_) | StoreError::NotRecorded(_) | StoreError::Backend(_),
            ) => "storage",
        }
    }
}
