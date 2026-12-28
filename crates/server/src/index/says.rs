//! Which facts fit what an agent finds over MCP. The rule is that of [`Looked`], and the rows come from the store.

use factkeep_app::{Facts, Finding, Found, Looked, Reason, Search};
use factkeep_contract::{CommitId, Key, Store};
use pollster::block_on;
use rusqlite::params;

use super::file::Index;
use super::lines::parsed;

/// Which facts fit, without their rows.
pub(crate) struct Fitting {
    /// The first ones, in the order of their addresses.
    pub(crate) keys: Vec<Key>,
    /// How many fit.
    pub(crate) total: usize,
    /// Those that nobody can read, so nobody knows whether they fit.
    pub(crate) unreadable: Vec<Finding>,
}

impl Index {
    /// The facts that fit, and at most so many of them. What this reader may not see is left out before anything is
    /// counted.
    pub(crate) fn fitting(
        &self,
        search: &Search,
        most: usize,
        may_see: impl Fn(&Key) -> bool,
    ) -> rusqlite::Result<Fitting> {
        let looked = Looked::new(search);
        let has_words = !search.words.trim().is_empty();
        // Without words, nobody needs the long part.
        let query =
            "SELECT key, writers, CASE WHEN ?1 THEN says ELSE '' END FROM says JOIN things ON id = thing";
        let mut query = self.connection.prepare_cached(query)?;
        let mut rows = query.query(params![has_words])?;
        let mut keys = Vec::new();
        while let Some(row) = rows.next()? {
            let key = parsed(row, 0, Key::parse)?;
            let writers: Vec<String> = parsed(row, 1, |names| serde_json::from_str(names))?;
            let says = row.get_ref(2)?.as_str()?;
            if looked.fits(&key, &writers, || says) && may_see(&key) {
                keys.push(key);
            }
        }
        keys.sort_unstable();
        let total = keys.len();
        keys.truncate(most);
        let is_here = |key: &Key| {
            // One of ours is only read when someone asks for it.
            search
                .scope
                .as_ref()
                .map_or_else(|| !factkeep_contract::is_kept(key), |scope| key.is_within(scope))
        };
        let unreadable = if search.after.is_none() { self.unreadable()? } else { Default::default() };
        let unreadable = unreadable.into_iter().filter(|(key, _)| is_here(key) && may_see(key));
        let unreadable = unreadable
            .map(|(key, problem)| Finding { key, reasons: vec![Reason::Unreadable { problem }] })
            .collect();
        Ok(Fitting { keys, total, unreadable })
    }
}

/// The answer with the rows of these facts, as of the commit of the index. Nothing if the store cannot show one of them:
/// then the index does not know something, and whoever asks reads the facts themselves.
pub(crate) fn found(facts: &Facts<impl Store>, fitting: Fitting, upto: CommitId) -> Option<Found> {
    let Fitting { keys, total, unreadable } = fitting;
    let rows = block_on(facts.rows(&keys, upto)).ok()?;
    if rows.len() < keys.len() {
        return None;
    }
    let next = keys.last().filter(|_| total > keys.len()).cloned();
    Some(Found { facts: rows, total, next, unreadable })
}

#[cfg(test)]
mod tests;
