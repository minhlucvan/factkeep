//! By what the lists of a person keep a page: by what it is, and not by where it stands.
//!
//! What someone keeps at the side and what they have seen stands beside the keys. A page is named there by the address of
//! its identity, which no other page ever has. A folder has no identity, so it is named by its own address, and that
//! changes when the whole folder moves.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_app::Error;
use factkeep_contract::{At, FactId, Key, Page, Store, StoreError};
use pollster::block_on;
use rusqlite::params;

use crate::caller::Caller;
use crate::day::VALUES;
use crate::index::Derived;
use crate::keys::{Keys, failed};
use crate::refused::Refused;

/// How many pages are read at once.
const PART: usize = 10;

/// What a page is called in these lists.
pub(crate) fn name(id: Option<&FactId>, key: &Key) -> Key {
    id.map_or_else(|| key.clone(), FactId::address)
}

/// Gives each page that an older program named by its address the name of the one that stands there. It is done once,
/// when the space is opened, and so before anything in it can move.
pub(crate) fn name_pages(keys: &Keys, workspace: &str, store: &impl Store) -> Result<(), Error> {
    let Some(old) = keys.named_by_address(workspace)? else { return Ok(()) };
    let old: Vec<Key> = old.into_iter().collect();
    let mut found = BTreeMap::new();
    for part in old.chunks(PART) {
        let pages = match block_on(store.get_many(part, At::Latest)) {
            Err(StoreError::Unreadable(_)) => {
                // One that cannot be read stops no other.
                let one = |key| match block_on(store.get_many(std::slice::from_ref(key), At::Latest)) {
                    Err(StoreError::Unreadable(_)) => Ok(None),
                    page => page.map(|mut page| page.pop().flatten()),
                };
                part.iter().map(one).collect::<Result<Vec<_>, _>>()
            }
            pages => pages,
        };
        let ids = pages?.into_iter().map(|page| page.and_then(|page| page.id));
        found.extend(part.iter().zip(ids).filter_map(|(key, id)| Some((key.clone(), id?.address()))));
    }
    keys.name_pages(workspace, &found)
}

/// Lets the folders at the side follow what just moved. A folder has gone somewhere if nothing of it stands at its old
/// address, and all that moved from there went to one place.
pub(crate) fn follow_folders(keys: &Keys, caller: &Caller, went: &[(Key, Key)]) -> Result<(), Refused> {
    let workspace = &caller.key.workspace;
    let mut moved = Vec::new();
    for folder in keys.folders_kept(workspace)? {
        let mut places = BTreeSet::new();
        for (from, to) in went.iter().filter(|(from, _)| from.is_within(&folder)) {
            let rest = from.as_str().strip_prefix(folder.as_str()).unwrap_or_default();
            places.insert(to.as_str().strip_suffix(rest).and_then(|place| Key::parse(place).ok()));
        }
        let (Some(Some(place)), None) = (places.pop_first(), places.pop_first()) else { continue };
        if is_left(caller, &folder)? {
            moved.push((folder, place));
        }
    }
    Ok(keys.move_folders(workspace, &moved)?)
}

/// Whether no list shows a page at this address or below it. The store says it, because whoever moves something must not
/// wait until the lists know of it. What nobody can read may be such a page.
fn is_left(caller: &Caller, folder: &Key) -> Result<bool, StoreError> {
    let mut after = None;
    loop {
        let keys = block_on(caller.store().scan(Some(folder), Page { after, limit: PART }, At::Latest))?;
        let Some(last) = keys.last() else { return Ok(true) };
        let pages = match block_on(caller.store().get_many(&keys, At::Latest)) {
            Err(StoreError::Unreadable(_)) => return Ok(false),
            pages => pages?,
        };
        let is_shown = |page| Derived::of(page).small.is_some_and(|small| !small.trashed);
        if pages.iter().flatten().any(is_shown) {
            return Ok(false);
        }
        after = Some(last.clone());
    }
}

impl Keys {
    /// What the lists of this space name by address, if nobody looked at that since they are named by what they are.
    fn named_by_address(&self, workspace: &str) -> Result<Option<BTreeSet<Key>>, Error> {
        let connection = self.lock();
        let is_old = "SELECT EXISTS (SELECT 1 FROM by_address WHERE workspace = ?1)";
        if !connection.query_row(is_old, [workspace], |row| row.get::<_, bool>(0)).map_err(failed)? {
            return Ok(None);
        }
        let mut query = connection
            .prepare("SELECT page FROM favourites WHERE workspace = ?1 UNION SELECT page FROM seen WHERE workspace = ?1")
            .map_err(failed)?;
        let rows = query.query_map([workspace], |row| row.get::<_, String>(0)).map_err(failed)?;
        let rows = rows.collect::<Result<Vec<_>, _>>().map_err(failed)?;
        let names = rows.iter().filter_map(|row| Key::parse(row.strip_prefix(VALUES).unwrap_or(row)).ok());
        Ok(Some(names.collect()))
    }

    fn name_pages(&self, workspace: &str, found: &BTreeMap<Key, Key>) -> Result<(), Error> {
        let mut connection = self.lock();
        let change = connection.transaction().map_err(failed)?;
        for (old, name) in found {
            for (table, before) in [("favourites", ""), ("seen", ""), ("seen", VALUES)] {
                change
                    .execute(
                        &format!(
                            "UPDATE OR REPLACE {table} SET page = ?3 WHERE workspace = ?1 AND page = ?2"
                        ),
                        params![workspace, format!("{before}{old}"), format!("{before}{name}")],
                    )
                    .map_err(failed)?;
            }
        }
        change.execute("DELETE FROM by_address WHERE workspace = ?1", [workspace]).map_err(failed)?;
        change.commit().map_err(failed)
    }

    /// The folders that anyone in this space keeps at the side.
    fn folders_kept(&self, workspace: &str) -> Result<Vec<Key>, Error> {
        let connection = self.lock();
        let mut query = connection
            .prepare_cached("SELECT DISTINCT page FROM favourites WHERE workspace = ?1")
            .map_err(failed)?;
        let rows = query.query_map([workspace], |row| row.get::<_, String>(0)).map_err(failed)?;
        let rows = rows.collect::<Result<Vec<_>, _>>().map_err(failed)?;
        let keys = rows.iter().filter_map(|row| Key::parse(row).ok());
        Ok(keys.filter(|key| FactId::at(key).is_none()).collect())
    }

    fn move_folders(&self, workspace: &str, moved: &[(Key, Key)]) -> Result<(), Error> {
        let mut connection = self.lock();
        let change = connection.transaction().map_err(failed)?;
        for (from, to) in moved {
            // Whoever keeps both has one of them from now on.
            for what in [
                "UPDATE OR IGNORE favourites SET page = ?3 WHERE workspace = ?1 AND page = ?2",
                "DELETE FROM favourites WHERE workspace = ?1 AND page = ?2 AND page <> ?3",
            ] {
                change.execute(what, params![workspace, from.as_str(), to.as_str()]).map_err(failed)?;
            }
        }
        change.commit().map_err(failed)
    }
}
