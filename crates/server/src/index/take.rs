//! How the index takes in what the store told: one part in one transaction, whole or not at all.

use std::cell::RefCell;
use std::collections::BTreeSet;

use factkeep_app::plain;
use factkeep_contract::{At, Changed, CommitId, Dependency, Key, Meant, Record, Review, Store, StoreError};
use pollster::block_on;
use rusqlite::{Connection, OptionalExtension as _, TransactionBehavior, params};
use serde_json::json;

use super::derive::{Derived, Says};
use super::file::{Index, Stands, Unfit, stand};
use super::lines::{Changes, parsed};
use crate::holds;

/// Of how many facts all versions are in memory at once, or the newest version of a source. Nobody knows before how
/// large they are.
const FEW: usize = 10;

/// Where the index stands after a part, and which lines changed.
pub(crate) struct Taken {
    pub(crate) stands: Stands,
    pub(crate) changes: Changes,
}

impl Index {
    /// Takes in the next part, of about so many facts.
    pub(crate) fn take(&mut self, store: &impl Store, part: usize) -> Result<Taken, Unfit> {
        let before = self.stands()?;
        let news = block_on(store.changed(before.upto, part))?;
        let (upto, last) = (news.upto, news.last);
        // Only an answer that reaches its own end leaves nothing out. A page that changes meanwhile is told once, at its
        // new place. So whoever stops at the commit that was the last one before may have heard neither of the old state
        // nor of the new one.
        let stands = Stands { upto, whole: upto >= last || upto == before.upto };
        let changes = RefCell::default();
        if stands != before {
            let transaction = self.connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            Step { lines: &transaction, store, news: &news, changes: &changes }.write(before.upto)?;
            stand(&transaction, stands, news.records.last())?;
            transaction.commit()?;
        }
        Ok(Taken { stands, changes: changes.into_inner() })
    }
}

/// One part, in its transaction.
struct Step<'a, S> {
    lines: &'a Connection,
    store: &'a S,
    news: &'a Changed,
    changes: &'a RefCell<Changes>,
}

impl<S: Store> Step<'_, S> {
    fn write(&self, after: CommitId) -> Result<(), Unfit> {
        for bad in &self.news.unreadable {
            self.lose(&bad.key)?;
            self.run(
                "INSERT OR REPLACE INTO unreadable VALUES (?1, ?2, ?3)",
                params![bad.key.as_str(), bad.problem, self.news.upto.0.cast_signed()],
            )?;
        }
        let (mut sources, mut pages) = (BTreeSet::new(), BTreeSet::new());
        for record in &self.news.records {
            let derived = Derived::of(record);
            self.put(record, &derived, after)?;
            sources.extend(derived.rests_on.into_iter().map(|source| source.key));
            // Something may rest on it that came before it.
            sources.extend(record.addresses.iter().map(|left| left.key.clone()));
            sources.extend(
                [Some(record.key.clone()), record.id.as_ref().map(|id| id.address())].into_iter().flatten(),
            );
            pages.insert(Review::decides(&record.key).unwrap_or_else(|| record.key.clone()));
        }
        self.find(&sources)?;
        self.approve(pages)
    }

    fn run(&self, query: &str, values: impl rusqlite::Params) -> rusqlite::Result<usize> {
        self.lines.prepare_cached(query)?.execute(values)
    }

    /// The same for a change of what facts rest on. It returns whose lines it changed.
    fn shift(&self, query: &str, values: impl rusqlite::Params) -> rusqlite::Result<()> {
        let mut query = self.lines.prepare_cached(query)?;
        let things: Vec<i64> = query.query_map(values, |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
        self.changes.borrow_mut().things.extend(things);
        Ok(())
    }

    /// Nobody can say any more what it is, so nothing of it stays, and what rests on it needs a look.
    fn lose(&self, key: &Key) -> rusqlite::Result<()> {
        let mut query = self.lines.prepare_cached("SELECT id FROM things WHERE key = ?1")?;
        let all: Vec<i64> =
            query.query_map([key.as_str()], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
        for thing in all {
            self.changes.borrow_mut().left.insert(key.clone());
            self.clear(thing)?;
            self.shift(
                "UPDATE rests SET source = NULL, moved = 1 WHERE source = ?1 RETURNING thing",
                [thing],
            )?;
            self.run("DELETE FROM things WHERE id = ?1", [thing])?;
        }
        Ok(())
    }

    /// Takes away what follows from the state of before.
    fn clear(&self, thing: i64) -> rusqlite::Result<()> {
        for query in [
            "DELETE FROM addresses WHERE thing = ?1",
            "DELETE FROM rests WHERE thing = ?1",
            "DELETE FROM links WHERE thing = ?1",
            "DELETE FROM words WHERE rowid = ?1",
            "DELETE FROM says WHERE thing = ?1",
        ] {
            self.run(query, [thing])?;
        }
        Ok(())
    }

    /// Writes the lines of one fact. It is found by its id, wherever it stood before.
    fn put(&self, record: &Record, derived: &Derived, after: CommitId) -> Result<(), Unfit> {
        let Some(id) = &derived.id else {
            let problem = format!("the store gave no id for `{}`", record.key);
            return Err(StoreError::Backend(problem).into());
        };
        let query = "SELECT key FROM things WHERE page = ?1";
        let stood = |row: &rusqlite::Row<'_>| parsed(row, 0, Key::parse);
        let stood = self.lines.prepare_cached(query)?.query_row([id.as_str()], stood).optional()?;
        self.changes.borrow_mut().left.extend(stood);
        // A move gives no new version, so the commit of the record can be older.
        let touched = record.touched();
        let heard = if touched > after { touched } else { self.news.upto };
        let small = derived.small.as_ref().map(|small| json!(small).to_string());
        let query =
            "INSERT INTO things (page, key, version, commit_id, heard, title, small)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT (page) DO UPDATE SET key = excluded.key, version = excluded.version,
                commit_id = excluded.commit_id, heard = excluded.heard, title = excluded.title, small = excluded.small, yes = NULL,
                refused = 0
            RETURNING id";
        let title = derived.small.as_ref().map(|small| plain(&small.title));
        let version = record.version.0.cast_signed();
        let thing: i64 = self.lines.prepare_cached(query)?.query_row(
            params![
                id.as_str(),
                record.key.as_str(),
                version,
                record.commit.0.cast_signed(),
                heard.0.cast_signed(),
                title,
                small
            ],
            |row| row.get(0),
        )?;
        self.changes.borrow_mut().things.insert(thing);
        self.clear(thing)?;
        self.run("DELETE FROM unreadable WHERE key = ?1", [record.key.as_str()])?;
        for left in &record.addresses {
            // If it left after that, it was the one that nobody could read, or came after it.
            let line = params![left.key.as_str(), left.commit.0.cast_signed()];
            self.run("DELETE FROM unreadable WHERE key = ?1 AND heard < ?2", line)?;
        }
        let query = "UPDATE rests SET moved = version <> ?2 WHERE source = ?1 AND moved <> (version <> ?2)
            RETURNING thing";
        self.shift(query, [thing, version])?;
        // One that left an address twice keeps the later version.
        for (key, version) in &derived.earlier {
            let line = params![key.as_str(), thing, version.0.cast_signed()];
            self.run("INSERT OR REPLACE INTO addresses VALUES (?1, ?2, ?3)", line)?;
        }
        for Dependency { key, version, .. } in &derived.rests_on {
            let line = params![thing, key.as_str(), version.0.cast_signed()];
            self.run("INSERT OR IGNORE INTO rests VALUES (?1, ?2, ?3, NULL, 1)", line)?;
        }
        for (written, wanted) in &derived.links {
            for wanted in wanted {
                self.run("INSERT INTO links VALUES (?1, ?2, ?3)", params![thing, written, wanted])?;
            }
        }
        if let Some(words) = &derived.words {
            self.put_words(thing, words)?;
        }
        if let Some(Says { writers, says }) = &derived.says {
            self.run(
                "INSERT INTO says VALUES (?1, ?2, ?3)",
                params![thing, json!(writers).to_string(), says],
            )?;
        }
        Ok(())
    }

    fn put_words(&self, thing: i64, words: &[String; 3]) -> rusqlite::Result<()> {
        let [title, address, text] = words;
        let line = params![thing, title, address, text];
        self.run("INSERT INTO words (rowid, title, address, text) VALUES (?1, ?2, ?3, ?4)", line)?;
        let all: BTreeSet<&str> = words.iter().flat_map(|words| words.split_ascii_whitespace()).collect();
        // Shorter ones have no group of three letters, so nobody finds them by a part.
        for word in all.into_iter().filter(|word| word.chars().nth(2).is_some()) {
            if self.run("INSERT OR IGNORE INTO terms (word) VALUES (?1)", [word])? > 0 {
                let line = params![self.lines.last_insert_rowid(), word];
                self.run("INSERT INTO inside (rowid, word) VALUES (?1, ?2)", line)?;
            }
        }
        Ok(())
    }

    /// Finds the sources that nobody has found yet and that stand, or stood, at these addresses.
    fn find(&self, sources: &BTreeSet<Key>) -> Result<(), Unfit> {
        let open = |key: &Key| {
            let query = "SELECT DISTINCT version FROM rests WHERE key = ?1 AND source IS NULL";
            let mut query = self.lines.prepare_cached(query)?;
            let version = |row: &rusqlite::Row<'_>| row.get::<_, i64>(0);
            query.query_map([key.as_str()], version)?.collect::<rusqlite::Result<Vec<_>>>()
        };
        let mut wanted = Vec::new();
        for key in sources {
            let versions = open(key)?;
            if !versions.is_empty() {
                wanted.push((key.clone(), versions));
            }
        }
        let keys: Vec<Key> = wanted.iter().map(|(key, _)| key.clone()).collect();
        let found = each(&keys, |part| block_on(self.store.get_many(part, self.at())))?;
        for ((key, versions), record) in wanted.into_iter().zip(found) {
            let Some(record) = record.flatten() else { continue };
            for version in versions {
                let link = Dependency::new(key.clone(), factkeep_contract::Version(version.cast_unsigned()));
                let id = match record.meant_by(&link) {
                    Meant::This => record.id.clone(),
                    Meant::Other(id) => Some(id),
                    Meant::Missing => None,
                };
                let Some(id) = id else { continue };
                // If it is not here yet, it comes with a later part, and then this is asked again.
                let query = "SELECT id, version FROM things WHERE page = ?1";
                let thing = |row: &rusqlite::Row<'_>| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?));
                let thing = self.lines.prepare_cached(query)?.query_row([id.as_str()], thing).optional()?;
                if let Some((source, now)) = thing {
                    self.shift(
                        "UPDATE rests SET source = ?1, moved = ?2 WHERE key = ?3 AND version = ?4 AND source IS NULL
                            RETURNING thing",
                        params![source, now != version, key.as_str(), version],
                    )?;
                }
            }
        }
        Ok(())
    }

    /// Finds who approved these pages.
    fn approve(&self, pages: BTreeSet<Key>) -> Result<(), Unfit> {
        let query = "SELECT EXISTS (SELECT 1 FROM things WHERE key = ?1 AND small IS NOT NULL)";
        let mut listed = Vec::new();
        for page in pages {
            if self.lines.prepare_cached(query)?.query_row([page.as_str()], |row| row.get(0))? {
                listed.push(page);
            }
        }
        let history = |part: &[Key]| block_on(self.store.history(part, self.at()));
        let places: Vec<Key> = listed.iter().map(Review::decision_key).collect();
        let decisions = each(&places, history)?.into_iter().map(Option::unwrap_or_default);
        // Most pages have none, so their versions need not be read.
        let decided: Vec<(Key, Vec<Record>)> =
            listed.into_iter().zip(decisions).filter(|(_, decisions)| !decisions.is_empty()).collect();
        for part in decided.chunks(FEW) {
            let keys: Vec<Key> = part.iter().map(|(key, _)| key.clone()).collect();
            for ((key, decisions), history) in part.iter().zip(each(&keys, history)?) {
                let (yes, is_refused) = holds::yes(&history.unwrap_or_default(), decisions);
                let yes = yes.map(|yes| json!(yes).to_string());
                self.shift(
                    "UPDATE things SET yes = ?2, refused = ?3 WHERE key = ?1 RETURNING id",
                    params![key.as_str(), yes, is_refused],
                )?;
            }
        }
        Ok(())
    }

    /// The moment of the news. "Newest" could be later, and then two answers would not fit together.
    fn at(&self) -> At {
        At::Commit(self.news.last)
    }
}

/// Asks for each of these, a few at a time. What cannot be read is nothing, and leaves the others as they are.
fn each<T>(
    keys: &[Key],
    ask: impl Fn(&[Key]) -> Result<Vec<T>, StoreError>,
) -> Result<Vec<Option<T>>, StoreError> {
    let mut found = Vec::with_capacity(keys.len());
    for part in keys.chunks(FEW) {
        match ask(part) {
            Ok(all) => found.extend(all.into_iter().map(Some)),
            Err(StoreError::Unreadable(_)) => {
                for key in part {
                    found.push(match ask(std::slice::from_ref(key)) {
                        Ok(mut one) => one.pop(),
                        Err(StoreError::Unreadable(_)) => None,
                        Err(error) => return Err(error),
                    });
                }
            }
            Err(error) => return Err(error),
        }
    }
    Ok(found)
}

#[cfg(test)]
pub(crate) mod tests;
