//! When each name was last heard from. It comes from the requests, is kept beside the keys, and is no fact.

use std::collections::HashMap;

use factkeep_app::Error;
use factkeep_contract::{Key, Timestamp};
use rusqlite::params;

use crate::keys::{KeyLine, Keys, failed};

/// How often a name that asks all the time is written down.
const OFTEN: u64 = 60_000;

/// What was written down already, by workspace and name, so that a request needs no look at the file.
pub(crate) type Heard = HashMap<(String, Key), Timestamp>;

impl Keys {
    /// Whether it is time to write down that someone asked. It looks at no file, and says yes once.
    pub(crate) fn is_time_to_hear(&self, line: &KeyLine) -> bool {
        let (now, who) = (self.now(), (line.workspace.clone(), line.name.clone()));
        let mut heard = self.heard();
        let last = heard.get(&who);
        // A clock that was wrong once must not keep a name silent for years.
        if last.is_some_and(|last| last.as_millis().abs_diff(now.as_millis()) < OFTEN) {
            return false;
        }
        heard.insert(who, now);
        true
    }

    /// Writes down that someone asked just now.
    pub(crate) fn hear(&self, line: &KeyLine) -> Result<(), Error> {
        let now = self.now();
        self.lock()
            .execute(
                "INSERT INTO heard (workspace, name, at) VALUES (?1, ?2, ?3)
                 ON CONFLICT (workspace, name) DO UPDATE SET at = excluded.at",
                params![line.workspace, line.name.as_str(), now.as_millis()],
            )
            .map(drop)
            .map_err(failed)
    }

    /// When each name of a workspace was last heard from, to the minute.
    pub(crate) fn heard_in(&self, workspace: &str) -> Result<HashMap<String, Timestamp>, Error> {
        let connection = self.lock();
        let mut query =
            connection.prepare_cached("SELECT name, at FROM heard WHERE workspace = ?1").map_err(failed)?;
        let rows = query.query_map([workspace], |row| Ok((row.get(0)?, row.get::<_, i64>(1)?)));
        let rows = rows.map_err(failed)?.collect::<Result<Vec<_>, _>>().map_err(failed)?;
        Ok(rows.into_iter().filter_map(|(name, at)| Some((name, Timestamp::from_millis(at).ok()?))).collect())
    }
}
