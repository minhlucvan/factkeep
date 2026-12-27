//! What agents try, as the index knows it.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use factkeep_contract::{
    CommitId, FactId, Key, Record, Suggestion, Timestamp, TryState, Unreadable, Version,
};

use super::{Index, is_below};

/// The newest version of a suggestion.
#[derive(Clone)]
pub(crate) struct TryAt {
    pub key: Key,
    pub version: Version,
    pub commit: CommitId,
    pub at: Timestamp,
    /// The page that it is for, whatever its address is.
    pub of: FactId,
    /// Where that page stands now.
    pub page: Key,
    pub agent: Key,
    pub one: Suggestion,
}

impl Index {
    /// Takes in a suggestion. One that nobody can read is kept with what is wrong, so that a list can name it.
    pub(super) fn take_try(&mut self, record: Record) {
        let read = Suggestion::of(&record.key).zip(Suggestion::read(&record.fact));
        let (Some(((of, agent), one)), Some(page)) = (read, record.fact.rests_on.first()) else {
            let problem = what_is_wrong(&record);
            self.broken_tries.insert(record.key, problem);
            return;
        };
        let page = page.clone();
        let Record { key, version, commit, recorded_at: at, .. } = record;
        let known = TryAt { key: key.clone(), version, commit, at, of, page: page.key.clone(), agent, one };
        self.tries.insert(key, (page, known));
    }

    /// Every suggestion, the one that changed last first.
    pub fn tries(&self) -> Vec<TryAt> {
        let now = |(page, known): &(_, TryAt)| TryAt { page: self.names.link(page).key, ..known.clone() };
        let mut all: Vec<TryAt> = self.tries.values().map(now).collect();
        all.sort_by_key(|one| (Reverse(one.commit), one.key.clone()));
        all
    }

    /// What lies where suggestions are and cannot be read, with what is wrong.
    pub fn unreadable_tries(&self) -> Vec<Unreadable> {
        let damaged = self.unreadable.iter().filter(|(key, _)| is_below(key, Suggestion::SCOPE));
        let mut all: Vec<Unreadable> = damaged
            .chain(&self.broken_tries)
            .map(|(key, problem)| Unreadable { key: key.clone(), problem: problem.clone() })
            .collect();
        all.sort_by(|one, other| one.key.cmp(&other.key));
        all
    }

    /// The first number that no suggestion of this agent for this page has. One that nobody can read has its number too.
    pub fn next_try(&self, page: &FactId, agent: &Key) -> usize {
        let place = format!("{}/{agent}", Suggestion::place(page));
        let keys = self.tries.keys().chain(self.broken_tries.keys()).chain(self.unreadable.keys());
        let number = |key: &Key| key.as_str().strip_prefix(&place)?.strip_prefix('/')?.parse::<usize>().ok();
        keys.filter_map(number).max().unwrap_or(0) + 1
    }

    /// The pages that are only a result of something that is still tried. They are no news.
    pub fn only_tried(&self) -> BTreeSet<Key> {
        let open =
            self.tries.values().map(|(_, known)| &known.one).filter(|one| one.state() == TryState::Open);
        open.flat_map(|one| &one.results).map(|result| self.names.link(result).key).collect()
    }
}

/// Why this is no suggestion.
fn what_is_wrong(record: &Record) -> String {
    if Suggestion::of(&record.key).is_none() {
        return "it stands at a place where no suggestion is: a person must look at it".into();
    }
    if record.fact.rests_on.is_empty() {
        return "it does not name the page that it is for".into();
    }
    let read = record.fact.value.get("_suggestion").cloned().map(serde_json::from_value::<Suggestion>);
    match read {
        None => "it holds something else than a suggestion".into(),
        Some(Err(problem)) => problem.to_string(),
        Some(Ok(one)) => one.problem().unwrap_or_else(|| "it holds more than a suggestion".into()),
    }
}
