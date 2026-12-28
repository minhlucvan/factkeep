//! Why a command did not do what was asked, from wherever it comes.

use factkeep_contract::wire::Refusal;
use factkeep_contract::{Dependency, Record};
use factkeep_team::workspace::{Aside, Stopped};
use serde::Serialize;

/// This is the JSON a caller gets.
#[derive(Debug, Serialize)]
pub struct Problem {
    /// A word that does not change between releases.
    pub code: String,
    /// What is wrong and what to do next.
    pub message: String,
    /// The fact as it is now, if the change must be redone from it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<Box<Record>>,
    /// The versions of others that were put into the folder of a task.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub moved: Vec<Aside>,
    /// The mandate that has the name already, and its version, if that is why.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taken: Option<Box<Dependency>>,
}

impl Problem {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self { code: code.into(), message: message.into(), current: None, moved: Vec::new(), taken: None }
    }
}

impl From<factkeep_app::Error> for Problem {
    fn from(error: factkeep_app::Error) -> Self {
        let report = error.report();
        Self { current: report.current.map(Box::new), ..Self::new(report.code, report.message) }
    }
}

impl From<Box<Refusal>> for Problem {
    fn from(refusal: Box<Refusal>) -> Self {
        Self {
            current: refusal.current.map(Box::new),
            taken: refusal.taken.map(Box::new),
            ..Self::new(&refusal.code, refusal.message)
        }
    }
}

impl From<Stopped> for Problem {
    fn from(stopped: Stopped) -> Self {
        let (code, message) = (stopped.code().to_owned(), stopped.to_string());
        match stopped {
            Stopped::Desk(refusal) => refusal.into(),
            Stopped::Moved(moved) => Self { moved, ..Self::new(&code, message) },
            Stopped::Folder(_) | Stopped::Disk(_) => Self::new(&code, message),
        }
    }
}
