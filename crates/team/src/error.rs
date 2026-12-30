use factkeep_app::UnfitValue;
use factkeep_contract::{Dependency, Key, StoreError, Timestamp, Version};
use serde::Serialize;

use crate::shapes::Role;

/// Why something was refused.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum Error {
    /// The key does not allow this.
    #[error("your key may {}, and {what} needs {}: ask a person who may", .has.word(), .needs.word())]
    Forbidden {
        /// What was asked.
        what: &'static str,
        /// What it needs.
        needs: Role,
        /// What the key allows.
        has: Role,
    },
    /// There is no such task, fact or artifact.
    #[error("there is nothing at `{0}`: check the key")]
    NotFound(Key),
    /// Someone else holds the task that was named.
    #[error("`{task}` is claimed by {by} until {until}: claim another one, or wait")]
    Taken {
        /// The task.
        task: Key,
        /// Who holds it, with its instance.
        by: String,
        /// When the claim ends.
        until: Timestamp,
    },
    /// The task that was named cannot be claimed now.
    #[error("`{task}` cannot be claimed: {why}")]
    NotReady {
        /// The task.
        task: Key,
        /// What it waits for, and what to do.
        why: String,
    },
    /// The claim is not yours any more. Nothing was written.
    #[error(
        "you no longer hold `{task}`: {why}. Nothing was written. Keep your files and claim the task again"
    )]
    Lost {
        /// The task.
        task: Key,
        /// What happened.
        why: String,
    },
    /// Another task holds a lock on something that this would write. Nothing was written.
    #[error(
        "`{key}` is locked by `{task}` until {until}: nothing was written. Wait until that task is finished, or \
         ask for a task with the same lock"
    )]
    Locked {
        /// What is locked.
        key: Key,
        /// The task that holds the lock.
        task: Key,
        /// When the lock ends.
        until: Timestamp,
    },
    /// A person took back every approval of this agent.
    #[error(
        "a person took back every approved version of `{0}`, so it gets no task: ask for an approval of a better one"
    )]
    Withdrawn(Key),
    /// A person put another window in the place of this running copy. It may still read.
    #[error("{0}")]
    Replaced(String),
    /// An agent asks for more than its place allows.
    #[error(
        "`{agent}` only sees: it may read and answer questions under a page, and not {what}. Nothing was written. A \
         person can give it another place in its `agent.toml` and approve that"
    )]
    OnlySees {
        /// The agent.
        agent: Key,
        /// What it asked for.
        what: &'static str,
    },
    /// An agent asks for something that only people do, whatever its key allows.
    #[error("only a person may do this, and `{agent}` is an agent: ask one for {what}. Nothing was written")]
    OnlyPeople {
        /// The agent.
        agent: Key,
        /// What it asked for.
        what: &'static str,
    },
    /// A person took this agent out of the team.
    #[error(
        "a person took `{0}` out of the team, so it gets no work and writes nothing: ask them to take it in again"
    )]
    Out(Key),
    /// A yes would put a draft where something stands. Nothing was written.
    #[error(
        "something stands at `{0}` already, and a yes replaces nothing: nothing was written. Read what is there, then \
         choose another place, or leave the draft with its task"
    )]
    PlaceTaken(Key),
    /// Another mandate has this name, also if it still waits. Nothing was written.
    #[error(
        "there is a mandate at `{}` already, at version {}: nothing was written. Take another name, or read that one and \
         hand in a new version of it with the version that you saw", .0.key, .0.version.0
    )]
    NameTaken(Dependency),
    /// The words that a suggestion changes do not stand on the page any more. Nothing was written.
    #[error("{0}")]
    WordsGone(String),
    /// Something is not as it was when it was handed in, or when it was read. Nothing was written.
    #[error("{0}")]
    OutOfDate(String),
    /// Something moved since it was read. Nothing was written.
    #[error("{}: nothing was written. Read the newest versions, put your changes on them, and push again", moved(.0))]
    Conflict(Vec<Moved>),
    /// The same, for whoever reads it: it also says what another one changed.
    #[error(
        "{}: nothing was written. Put your changes on the newest version, and push again.{changed}", moved(.pages)
    )]
    ConflictWith {
        /// What moved.
        pages: Vec<Moved>,
        /// What they changed, in lines that each begin a new one.
        changed: String,
    },
    /// The request makes no sense.
    #[error("{0}")]
    Invalid(String),
    /// Something that is done one at a time is being done for somebody else.
    #[error("{0}")]
    Later(String),
    /// Others wrote at the same moment, again and again.
    #[error("too many others wrote at the same moment: try again")]
    Busy,
    /// An answer took longer than anybody should wait. The words are the same for everybody and for every view, so they tell
    /// nothing of what was read.
    #[error("this view takes too long to answer: ask for less, such as fewer days or one kind of page")]
    Slow,
    /// A change to a fact was refused.
    #[error(transparent)]
    Facts(#[from] factkeep_app::Error),
    /// The store refused or failed.
    #[error(transparent)]
    Store(#[from] StoreError),
}

/// A fact or artifact that is not at the version its author saw.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Moved {
    /// The fact or artifact.
    pub key: Key,
    /// The version its author saw, or nothing if it was meant to be new.
    pub saw: Option<Version>,
    /// The version it has now.
    pub now: Option<Version>,
}

fn moved(all: &[Moved]) -> String {
    let at = |version: Option<Version>| version.map_or("missing".into(), |version| version.0.to_string());
    let one = |moved: &Moved| format!("`{}` is at {}, not {}", moved.key, at(moved.now), at(moved.saw));
    all.iter().map(one).collect::<Vec<_>>().join(", ")
}

/// An error as data. This is the JSON a caller gets.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Report {
    /// A word that does not change between releases.
    pub code: &'static str,
    /// What is wrong and what to do next.
    pub message: String,
    /// What moved, if something did.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub moved: Vec<Moved>,
    /// The mandate that has this name, if that is why.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taken: Option<Dependency>,
    /// The values that the kind of a page does not take, if that is why.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<UnfitValue>,
}

impl Error {
    /// The error as data.
    pub fn report(&self) -> Report {
        let moved = match self {
            Self::Conflict(pages) | Self::ConflictWith { pages, .. } => pages.clone(),
            _ => Vec::new(),
        };
        let taken = if let Self::NameTaken(there) = self { Some(there.clone()) } else { None };
        let values = if let Self::Facts(error) = self { error.report().values } else { Vec::new() };
        Report { code: self.code(), message: self.to_string(), moved, taken, values }
    }

    fn code(&self) -> &'static str {
        match self {
            Self::Forbidden { .. } | Self::OnlyPeople { .. } => "forbidden",
            Self::NotFound(_) => "not_found",
            Self::Taken { .. } => "taken",
            Self::NotReady { .. } => "not_ready",
            Self::Lost { .. } => "lost",
            Self::Locked { .. } => "locked",
            Self::Withdrawn(_) => "withdrawn",
            Self::Replaced(_) => "replaced",
            Self::OnlySees { .. } => "only_sees",
            Self::Out(_) => "out",
            Self::PlaceTaken(_) => "place_taken",
            Self::NameTaken(_) => "name_taken",
            Self::WordsGone(_) => "words_gone",
            Self::OutOfDate(_) => "out_of_date",
            Self::Conflict(_) | Self::ConflictWith { .. } => "conflict",
            Self::Invalid(_) => "invalid",
            Self::Busy | Self::Later(_) | Self::Slow => "busy",
            Self::Facts(error) => error.report().code,
            Self::Store(error) => factkeep_app::Error::from(error.clone()).report().code,
        }
    }
}
