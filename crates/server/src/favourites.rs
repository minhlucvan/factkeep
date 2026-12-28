//! The pages and folders that a person keeps at the side, for them alone.
//!
//! They stand beside what this person has seen, and like that they are no fact. A page is kept by what it is, and a folder
//! by its address: see `kept`.

use axum::http::StatusCode;
use factkeep_app::Error;
use factkeep_contract::Key;
use rusqlite::params;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Server;
use crate::api::reads::named::named;
use crate::caller::Caller;
use crate::kept;
use crate::keys::{Keys, failed};
use crate::listing::{self, AtHand};
use crate::refused::Refused;
use crate::today::own_today;

/// So many stand at the side. A longer list helps nobody to find something.
const MOST: usize = 50;

impl Keys {
    fn favourites(&self, workspace: &str, name: &Key) -> Result<Vec<Key>, Error> {
        let connection = self.lock();
        let mut query = connection
            .prepare_cached("SELECT page FROM favourites WHERE workspace = ?1 AND name = ?2 ORDER BY place")
            .map_err(failed)?;
        let rows = query.query_map([workspace, name.as_str()], |row| row.get::<_, String>(0));
        let pages = rows.map_err(failed)?.collect::<Result<Vec<_>, _>>().map_err(failed)?;
        Ok(pages.iter().filter_map(|page| Key::parse(page).ok()).collect())
    }

    /// The newest one stands last. What is kept already keeps its place.
    fn keep(&self, workspace: &str, name: &Key, page: &Key) -> Result<(), Error> {
        let done = self.lock().execute(
            "INSERT INTO favourites (workspace, name, page, place)
             SELECT ?1, ?2, ?3, coalesce(max(place), 0) + 1 FROM favourites WHERE workspace = ?1 AND name = ?2
             ON CONFLICT (workspace, name, page) DO NOTHING",
            params![workspace, name.as_str(), page.as_str()],
        );
        done.map(|_| ()).map_err(failed)
    }

    /// Says whether it was kept.
    fn let_go(&self, workspace: &str, name: &Key, page: &Key) -> Result<bool, Error> {
        let done = self.lock().execute(
            "DELETE FROM favourites WHERE workspace = ?1 AND name = ?2 AND page = ?3",
            params![workspace, name.as_str(), page.as_str()],
        );
        done.map(|many| many > 0).map_err(failed)
    }
}

/// Only a person with their own key. A program on their computer has their name, and is not them.
fn own(caller: &Caller) -> Result<(), Refused> {
    if caller.key.is_own() {
        return Ok(());
    }
    let help = "favourites are for a person alone: sign in to the page with your own key";
    Err(Refused::new(StatusCode::FORBIDDEN, "forbidden", help))
}

/// What a person keeps at hand, in their own order.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Favourites {
    favourites: Vec<AtHand>,
}

/// The favourites of whoever asks. What is not there now, such as a page in the trash, is left out and stays kept.
pub(crate) fn look(server: &Server, caller: &Caller) -> Result<Favourites, Refused> {
    own(caller)?;
    let kept = server.folder.keys().favourites(&caller.key.workspace, &caller.key.name)?;
    // Each kept Today is the own one, and no list has it.
    let (before, today) = match kept.iter().position(|key| own_today(caller, key)) {
        Some(place) => (place, Some(AtHand::today(caller, &kept[place])?)),
        None => (kept.len(), None),
    };
    let mut favourites = listing::lines(caller, &kept[..before])?;
    favourites.extend(today);
    favourites.extend(listing::lines(caller, kept.get(before + 1..).unwrap_or_default())?);
    Ok(Favourites { favourites })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Keep {
    pub(crate) key: Key,
    pub(crate) keep: bool,
}

pub(crate) fn keep(server: &Server, caller: &Caller, ask: &Keep) -> Result<Value, Refused> {
    own(caller)?;
    let (keys, workspace, name) = (server.folder.keys(), &caller.key.workspace, &caller.key.name);
    if !ask.keep {
        // A folder. If a page stands there too, both are at hand as one line.
        let was_folder = keys.let_go(workspace, name, &ask.key)?;
        let page = named(caller, None, Some(&ask.key))?;
        // A page that left this address is meant only if nothing else was.
        if page.key == ask.key || !was_folder {
            keys.let_go(workspace, name, &kept::name(page.id.as_ref(), &page.key))?;
        }
        return Ok(json!({}));
    }
    let page = if own_today(caller, &ask.key) {
        // By its address: it never moves, and it can be kept before its first version.
        ask.key.clone()
    } else {
        let at_hand = listing::lines(caller, std::slice::from_ref(&ask.key))?.pop();
        let help = || format!("there is no page or folder `{}` in this space", ask.key);
        at_hand.ok_or_else(|| Refused::new(StatusCode::NOT_FOUND, "not_found", help()))?.name()
    };
    let kept = keys.favourites(workspace, name)?;
    if kept.contains(&ask.key) {
        return Ok(json!({}));
    }
    if kept.len() >= MOST && !kept.contains(&page) {
        return Err(Refused::invalid(format!(
            "you have {MOST} favourites, and no more fit: take one away first"
        )));
    }
    keys.keep(workspace, name, &page)?;
    Ok(json!({}))
}
