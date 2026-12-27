//! Which page a question means: by its identity, by its address, or by both.

use axum::http::StatusCode;
use factkeep_contract::{At, FactId, Key, Store, Version};
use factkeep_team::shapes::PageAt;
use pollster::block_on;
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::json;

use crate::caller::Caller;
use crate::refused::Refused;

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
}

/// Finds the page. If nothing stands at `key`, it is given back as it is, so that each read refuses it in its own words.
pub(crate) fn named(caller: &Caller, id: Option<&FactId>, key: Option<&Key>) -> Result<Stands, Refused> {
    let asked: Vec<Key> = id.map(FactId::address).into_iter().chain(key.cloned()).collect();
    if asked.is_empty() {
        return Err(Refused::invalid("name the page: give its `id` or its `key`"));
    }
    let mut found = block_on(caller.workspace.store.get_many(&asked, At::Latest))?.into_iter();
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
        return Ok(Stands { id: record.id, key: record.key, moved_from: None });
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
        return Ok(Stands { id: None, key: key.clone(), moved_from: None });
    };
    // The address of an identity is no place where a page ever stood.
    let is_older = record.key != *key && FactId::at(key).is_none();
    Ok(Stands { id: record.id, key: record.key, moved_from: is_older.then(|| key.clone()) })
}

/// The page that a change means. An older address is refused, because what someone may do hangs on the address.
pub(crate) fn to_change(caller: &Caller, id: Option<&FactId>, key: Option<&Key>) -> Result<Key, Refused> {
    let stands = named(caller, id, key)?;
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
pub(crate) fn told(caller: &Caller, key: Key, version: Version) -> Result<PageAt, Refused> {
    let record = block_on(caller.workspace.store.get_many(std::slice::from_ref(&key), At::Latest))?;
    let id = record.into_iter().flatten().next().and_then(|record| record.id);
    Ok(PageAt { id, key, version })
}
