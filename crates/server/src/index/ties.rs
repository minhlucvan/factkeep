//! What hangs together in a space: what each fact rests on, and every link as it is written.

use std::collections::BTreeMap;

use factkeep_contract::Key;

use super::file::Index;
use super::lines::parsed;

/// A fact that a list of facts shows and that is no page.
pub(crate) struct Value {
    pub(crate) key: Key,
    /// The agent that wrote it, or else the person.
    pub(crate) by: Option<Key>,
}

/// The ties of all facts. The numbers are those of the index, and hold only for this answer.
pub(crate) struct Ties {
    /// Where each fact stands, without what Factkeep keeps for itself.
    pub(crate) keys: BTreeMap<i64, Key>,
    pub(crate) rests: Vec<Rests>,
    /// The number of a page, and a link as it is written there.
    pub(crate) links: Vec<(i64, String)>,
}

pub(crate) struct Rests {
    pub(crate) thing: i64,
    /// Nothing if there is none any more.
    pub(crate) source: Option<i64>,
    /// Whether the source has another version now, or is gone.
    pub(crate) is_behind: bool,
}

impl Index {
    /// All facts that are no pages. Some can be pages that turned out wrong: only their record tells.
    pub(crate) fn values(&self) -> rusqlite::Result<Vec<Value>> {
        let query = "SELECT key, writers FROM says JOIN things ON id = thing
            WHERE small IS NULL AND key NOT GLOB 'sys/*'";
        let mut query = self.connection.prepare_cached(query)?;
        let value = |row: &rusqlite::Row<'_>| {
            let writers: Vec<String> = parsed(row, 1, |names| serde_json::from_str(names))?;
            Ok(Value { key: parsed(row, 0, Key::parse)?, by: writer(writers.iter().map(String::as_str)) })
        };
        query.query_map([], value)?.collect()
    }

    pub(crate) fn ties(&self) -> rusqlite::Result<Ties> {
        let all = |query| self.connection.prepare_cached(query);
        let keys = all("SELECT id, key FROM things WHERE key NOT GLOB 'sys/*'")?
            .query_map([], |row| Ok((row.get(0)?, parsed(row, 1, Key::parse)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let rests = all("SELECT thing, source, moved FROM rests")?
            .query_map([], |row| {
                Ok(Rests { thing: row.get(0)?, source: row.get(1)?, is_behind: row.get(2)? })
            })?
            .collect::<rusqlite::Result<_>>()?;
        // Each stands there once for every word under which it is looked for.
        let links = all("SELECT DISTINCT thing, written FROM links")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Ties { keys, rests, links })
    }
}

/// The agent among these names, or else the person.
pub(crate) fn writer<'a>(names: impl Iterator<Item = &'a str> + Clone) -> Option<Key> {
    let one = |place: &str| names.clone().find(|name| name.starts_with(place));
    Key::parse(one("agents/").or_else(|| one("people/"))?).ok()
}
