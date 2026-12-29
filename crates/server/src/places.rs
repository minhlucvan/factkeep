//! What a person does with a page or a folder and all that lies below it, in one commit.

use std::sync::Arc;

use axum::http::StatusCode;
use factkeep_app::Facts;
use factkeep_contract::{Artifact, At, Key, Store, Version};
use factkeep_team::Error;
use factkeep_team::shapes::{Made, MovePlace, MovedPlace, Push, RestorePlace, TrashPlace, TurnedPlace};
use pollster::block_on;

use crate::Server;
use crate::api::reads::named::{no_page, told};
use crate::caller::Caller;
use crate::editor::{gone, is_page};
use crate::listing::{is_listed, known};
use crate::refused::Refused;
use crate::routes::may_write;

/// How many pages go at once. All of them are one commit, and more would hold up everybody else who writes.
const MOST: usize = 500;

pub(crate) fn go(server: &Arc<Server>, caller: &Caller, ask: &MovePlace) -> Result<MovedPlace, Refused> {
    may_write(&caller.who)?;
    let MovePlace { key, to } = ask;
    is_page(key)?;
    is_page(to)?;
    if key == to || to.is_within(key) {
        return Err(Refused::invalid(format!("`{key}` cannot move into itself: choose another place")));
    }
    let known = known(caller)?;
    // Whatever stands there would go along on the way back.
    if let Some(there) = known.pages.keys().chain(known.trash.keys()).find(|page| page.is_within(to)) {
        let help = format!("something stands there already: `{there}`. Choose another address");
        return Err(Refused::new(StatusCode::CONFLICT, "exists", help));
    }
    let many = known.pages.keys().chain(known.trash.keys()).filter(|page| page.is_within(key)).count();
    if many == 0 {
        return Err(no_page(caller, key));
    }
    few(many)?;
    let facts = Facts::new(caller.store(), server.clock().clone());
    let moved = block_on(facts.rename(key, to, true, false))?;
    let pages = moved.written.facts.into_iter();
    Ok(MovedPlace {
        moved: pages.map(|page| told(caller, page.key, page.version)).collect(),
        needs_yes: moved.needs_yes,
    })
}

pub(crate) fn trash(caller: &Caller, TrashPlace { key }: &TrashPlace) -> Result<TurnedPlace, Refused> {
    may_write(&caller.who)?;
    is_page(key)?;
    let known = known(caller)?;
    let pages: Vec<(Key, Version)> = known
        .pages
        .iter()
        .filter(|(page, _)| page.is_within(key) && is_listed(page))
        .map(|(page, line)| (page.clone(), line.version))
        .collect();
    if pages.is_empty() {
        return Err(no_page(caller, key));
    }
    turned(caller, pages, true)
}

pub(crate) fn restore(caller: &Caller, RestorePlace { pages }: RestorePlace) -> Result<TurnedPlace, Refused> {
    may_write(&caller.who)?;
    if pages.is_empty() {
        return Err(Refused::invalid("name the pages to take out of the trash"));
    }
    for page in &pages {
        is_page(&page.key)?;
    }
    turned(caller, pages.into_iter().map(|page| (page.key, page.version)).collect(), false)
}

fn few(many: usize) -> Result<(), Refused> {
    if many <= MOST {
        return Ok(());
    }
    Err(Refused::invalid(format!(
        "{many} pages lie there, and at most {MOST} go at once: take the folders in it one after the other"
    )))
}

/// Puts all of them into the trash or takes them out, or changes nothing.
fn turned(caller: &Caller, pages: Vec<(Key, Version)>, trashed: bool) -> Result<TurnedPlace, Refused> {
    few(pages.len())?;
    let changed = |key: &Key| {
        let help = format!("`{key}` changed since you looked, so nothing was done: look again");
        Refused::new(StatusCode::CONFLICT, "conflict", help)
    };
    let keys: Vec<Key> = pages.iter().map(|(key, _)| key.clone()).collect();
    let found = block_on(caller.workspace.store.get_many(&keys, At::Latest))?;
    let mut artifacts = Vec::with_capacity(pages.len());
    for ((key, saw), record) in pages.into_iter().zip(found) {
        let record = record.ok_or_else(|| gone(&key))?;
        if record.key != key || record.version != saw {
            return Err(changed(&key));
        }
        let artifact = Artifact::read(&record.fact).ok_or_else(|| gone(&key))?;
        let artifact =
            artifact.map_err(|problem| Refused::invalid(format!("`{key}` cannot be read: {problem}")))?;
        if artifact.trashed == trashed {
            return Err(changed(&key));
        }
        let artifact = Artifact { trashed, ..artifact }.to_value();
        artifacts.push(Made { key, saw: Some(saw), artifact });
    }
    let push = Push { artifacts, ..Push::default() };
    let pushed = match block_on(caller.workspace.team.push(&caller.who, &push)) {
        Err(Error::Conflict(_)) => return Err(changed(&push.artifacts[0].key)),
        done => done?,
    };
    let pages = pushed.written.into_iter().map(|one| told(caller, one.key, one.version));
    Ok(TurnedPlace { pages: pages.collect() })
}
