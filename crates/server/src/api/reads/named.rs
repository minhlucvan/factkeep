//! Which page a question means: by its identity, by its address, or by both.

use std::sync::Arc;

use axum::http::StatusCode;
use factkeep_contract::{At, FactId, Key, Store, Version, is_desk, is_today};
use factkeep_team::shapes::PageAt;
use pollster::block_on;
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::json;

use crate::Server;
use crate::api::unknown::{no_address, unknown};
use crate::caller::Caller;
use crate::listing::if_known;
use crate::refused::Refused;
use crate::today::own_today;

/// Where a page stands.
#[derive(Clone, Debug, JsonSchema, Serialize)]
pub(crate) struct Stands {
    /// What the page is, wherever it stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) id: Option<FactId>,
    /// Where it stands now.
    pub(crate) key: Key,
    /// The older address that the question named.
    #[serde(skip_serializing_if = "Option::is_none")]
    moved_from: Option<Key>,
    #[serde(skip)]
    is_there: bool,
}

/// Finds the page. If nothing stands at `key`, it is given back as it is, so that each read refuses it in its own words.
///
/// The Today and the desk of a person are not there, for anybody. What opens or changes the own Today asks
/// `named_or_today`; the doors of views read a desk themselves.
pub(crate) fn named(caller: &Caller, id: Option<&FactId>, key: Option<&Key>) -> Result<Stands, Refused> {
    seen(caller, id, key, &|key| !is_today(key) && !is_desk(key))
}

/// The same, and the own Today of whoever asks is there too, also before its first version.
pub(crate) fn named_or_today(
    caller: &Caller,
    id: Option<&FactId>,
    key: Option<&Key>,
) -> Result<Stands, Refused> {
    let mut stands =
        seen(caller, id, key, &|key| (!is_today(key) && !is_desk(key)) || own_today(caller, key))?;
    stands.is_there |= own_today(caller, &stands.key);
    Ok(stands)
}

fn seen(
    caller: &Caller,
    id: Option<&FactId>,
    key: Option<&Key>,
    is_shown: &dyn Fn(&Key) -> bool,
) -> Result<Stands, Refused> {
    let asked: Vec<Key> = id.map(FactId::address).into_iter().chain(key.cloned()).collect();
    if asked.is_empty() {
        return Err(Refused::invalid("name the page: give its `id` or its `key`"));
    }
    let found = block_on(caller.workspace.store.get_many(&asked, At::Latest))?.into_iter();
    let mut found = found.map(|record| record.filter(|record| is_shown(&record.key)));
    let by_id = match id {
        Some(id) => {
            let help = || format!("there is no page with the id `{id}` in this space");
            let record = found.next().flatten();
            Some(record.ok_or_else(|| Refused::new(StatusCode::NOT_FOUND, "not_found", help()))?)
        }
        None => None,
    };
    let Some(key) = key else {
        // One of the two is there, so it is the id.
        let record = by_id.ok_or_else(|| Refused::invalid("name the page: give its `id` or its `key`"))?;
        return Ok(Stands { id: record.id, key: record.key, moved_from: None, is_there: true });
    };
    let by_key = found.next().flatten();
    if let Some(one) = &by_id
        && by_key.as_ref().is_none_or(|other| other.id != one.id)
    {
        let other = by_key.map_or_else(
            || format!("nothing stands at `{key}`"),
            |other| format!("`{key}` names the page at `{}`", other.key),
        );
        return Err(Refused::invalid(format!(
            "the `id` names the page at `{}`, and {other}: name only the one that you mean",
            one.key
        )));
    }
    let Some(record) = by_key else {
        return Ok(Stands { id: None, key: key.clone(), moved_from: None, is_there: false });
    };
    // The address of an identity is no place where a page ever stood.
    let is_older = record.key != *key && FactId::at(key).is_none();
    Ok(Stands { id: record.id, key: record.key, moved_from: is_older.then(|| key.clone()), is_there: true })
}

/// The same for a page that must be there.
pub(crate) fn there(caller: &Caller, id: Option<&FactId>, key: Option<&Key>) -> Result<Stands, Refused> {
    must_be(caller, named(caller, id, key)?)
}

/// The same, and the own Today too.
pub(crate) fn there_or_today(
    caller: &Caller,
    id: Option<&FactId>,
    key: Option<&Key>,
) -> Result<Stands, Refused> {
    must_be(caller, named_or_today(caller, id, key)?)
}

fn must_be(caller: &Caller, stands: Stands) -> Result<Stands, Refused> {
    if stands.is_there { Ok(stands) } else { Err(no_page(caller, &stands.key)) }
}

/// If the request named a page by an address that none can have, looks for the one that was meant.
pub(crate) async fn near<T>(
    server: &Arc<Server>,
    caller: &Caller,
    read: Result<T, Refused>,
) -> Result<T, Refused> {
    let refused = match read {
        Ok(ask) => return Ok(ask),
        Err(refused) => refused,
    };
    let Some(name) = refused.seeks().map(str::to_owned) else { return Err(refused) };
    let look = move |caller: &Caller| {
        Ok(if_known(caller).map(|known| no_address(&name, known.pages.keys().map(Key::as_str))))
    };
    // While nobody knows the pages, it only says what is wrong with the address.
    Err(caller.run(server, look).await?.unwrap_or(refused))
}

/// Nothing stands at this address.
pub(crate) fn no_page(caller: &Caller, key: &Key) -> Refused {
    let Some(known) = if_known(caller) else {
        let message = format!(
            "there is no page `{key}`. Whether one has a name like it cannot be said now, because the lists of this \
             space are being prepared: try again in a moment"
        );
        let more = json!({"kind": "page", "name": key, "nearest": []});
        return Refused::with(StatusCode::NOT_FOUND, "unknown_name", &message, more);
    };
    let help = "look for its name in the list of pages";
    unknown(StatusCode::NOT_FOUND, "page", key.as_str(), known.pages.keys().map(Key::as_str), help)
}

/// The page that a change means. An older address is refused, because what someone may do hangs on the address.
pub(crate) fn to_change(caller: &Caller, id: Option<&FactId>, key: Option<&Key>) -> Result<Key, Refused> {
    unmoved(there(caller, id, key)?)
}

/// The address to change, for a page that was looked up already and need not be there yet.
pub(crate) fn unmoved(stands: Stands) -> Result<Key, Refused> {
    let Some(older) = stands.moved_from else { return Ok(stands.key) };
    let message = format!(
        "the page moved from `{older}` to `{}`, and nothing was changed: look at it there, and name that address or \
         its `id`",
        stands.key
    );
    let more = json!({"id": stands.id, "key": stands.key});
    Err(Refused::with(StatusCode::CONFLICT, "moved", &message, more))
}

/// How an action names the page that it wrote or was about.
///
/// It is written by then. If the `id` cannot be read now, the answer has none, and does not look like a refusal.
pub(crate) fn told(caller: &Caller, key: Key, version: Version) -> PageAt {
    let found = block_on(caller.workspace.store.get_many(std::slice::from_ref(&key), At::Latest));
    let found = found.unwrap_or_else(|error| {
        eprintln!("factkeep: the id of a page could not be read after a change: {error}");
        Vec::new()
    });
    let id = found.into_iter().flatten().next().and_then(|record| record.id);
    PageAt { id, key, version }
}
