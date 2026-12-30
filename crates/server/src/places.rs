//! What a person does with a page or a folder and all that lies below it, in one commit.

use std::collections::BTreeSet;
use std::sync::Arc;

use axum::http::StatusCode;
use factkeep_app::Facts;
use factkeep_contract::{Artifact, At, Dependency, Key, Page, Store, Version};
use factkeep_team::Error;
use factkeep_team::shapes::{
    BoardAsk, Made, MovePlace, MovedPlace, Push, RestorePlace, Stage, TrashPlace, TurnedPlace,
};
use pollster::block_on;

use crate::Server;
use crate::api::reads::named::{no_page, told};
use crate::caller::Caller;
use crate::editor::{gone, is_page};
use crate::kept;
use crate::listing::{is_listed, known};
use crate::refused::Refused;
use crate::routes::may_write;

/// How many pages go at once. All of them are one commit, and more would hold up everybody else who writes.
const MOST: usize = 500;

/// The places at the top that Factkeep itself works by. Pages in them move and go like others, by the rights of each.
const ROOTS: [&str; 5] = ["handbook", "policies", "mandates", "types", "agents"];

/// How many keys or tasks are read at once.
const PART: usize = 200;

pub(crate) fn go(server: &Arc<Server>, caller: &Caller, ask: &MovePlace) -> Result<MovedPlace, Refused> {
    may_write(&caller.who)?;
    let MovePlace { key, to } = ask;
    is_page(key)?;
    is_page(to)?;
    is_no_root(key)?;
    is_no_root(to)?;
    if key == to || to.is_within(key) {
        return Err(Refused::invalid(format!("`{key}` cannot move into itself: choose another place")));
    }
    let known = known(caller)?;
    // Whatever stands there would go along on the way back.
    if let Some(there) = known.pages.keys().chain(known.trash.keys()).find(|page| page.is_within(to)) {
        let help = format!("something stands there already: `{there}`. Choose another address");
        return Err(Refused::new(StatusCode::CONFLICT, "exists", help));
    }
    let pages = known.pages.keys().chain(known.trash.keys()).filter(|page| page.is_within(key));
    let pages: Vec<Key> = pages.cloned().collect();
    if pages.is_empty() {
        return Err(no_page(caller, key));
    }
    few(pages.len())?;
    let covers = |pages: &[Key]| block_on(caller.workspace.team.mandates_over(&caller.who, pages));
    let then = covers(&pages)?;
    if caller.key.is_agent() {
        same_mandates(key, &then, &covers(&there(&pages, key, to)?)?)?;
    }
    let facts = Facts::new(caller.store(), server.clock().clone());
    let moved = block_on(facts.rename(key, to, true, false))?;
    // It is written by then, so what goes wrong from here must not look like a refusal of it.
    let went: Vec<(Key, Key)> = moved.went.into_iter().map(|one| (one.from, one.to)).collect();
    let missed =
        |what: &str, refused: Refused| eprintln!("factkeep: after a move, {what}: {}", refused.json());
    if let Err(refused) = kept::follow_folders(server.folder.keys(), caller, &went) {
        missed("a folder is missing from the favourites", refused);
    }
    let there: Vec<Key> = went.iter().map(|(_, to)| to.clone()).collect();
    let now = covers(&there).unwrap_or_else(|error| {
        missed("the mandates could not be compared", error.into());
        then.clone()
    });
    // One that moved itself is told of as a page that needs a yes.
    let is_along = |mandate: &Key| went.iter().any(|(from, to)| mandate == from || mandate == to);
    let only = |these: &BTreeSet<Key>, those: &BTreeSet<Key>| {
        these.difference(those).filter(|mandate| !is_along(mandate)).cloned().collect()
    };
    Ok(MovedPlace {
        moved: moved.written.facts.into_iter().map(|page| told(caller, page.key, page.version)).collect(),
        needs_yes: moved.needs_yes,
        tasks: open_tasks(caller, key).unwrap_or_else(|refused| {
            missed("the open tasks could not be read", refused);
            Vec::new()
        }),
        mandates_new: only(&now, &then),
        mandates_gone: only(&then, &now),
        files: moved.files,
        stayed: left(caller, key).unwrap_or_else(|refused| {
            missed("nobody could look at the old address", refused);
            Vec::new()
        }),
    })
}

/// Where these pages would stand after the move.
fn there(pages: &[Key], from: &Key, to: &Key) -> Result<Vec<Key>, Refused> {
    let at = |page: &Key| {
        let rest = page.as_str().strip_prefix(from.as_str()).unwrap_or_default();
        Key::parse(&format!("{to}{rest}")).map_err(|error| Refused::invalid(error.to_string()))
    };
    pages.iter().map(at).collect()
}

/// What agents may do with a page without a yes changes with the mandates over it. So an agent moves nothing under another
/// one or out from under one: a person does, and is told of it.
fn same_mandates(key: &Key, then: &BTreeSet<Key>, now: &BTreeSet<Key>) -> Result<(), Refused> {
    let other: Vec<String> = then.symmetric_difference(now).map(|mandate| format!("`{mandate}`")).collect();
    if other.is_empty() {
        return Ok(());
    }
    let help = format!(
        "other mandates would work for `{key}` there, so only a person can move it: {}",
        other.join(", ")
    );
    Err(Refused::new(StatusCode::FORBIDDEN, "forbidden", help))
}

/// The tasks that are not over and belong at this address or below it.
fn open_tasks(caller: &Caller, place: &Key) -> Result<Vec<Key>, Refused> {
    let mut ask = BoardAsk { scope: Some(place.clone()), limit: Some(PART), ..BoardAsk::default() };
    let mut open = Vec::new();
    loop {
        let board = block_on(caller.workspace.team.board(&caller.who, &ask))?;
        let lines =
            board.lines.into_iter().filter(|line| !matches!(line.stage, Stage::Done | Stage::Dropped));
        open.extend(lines.map(|line| line.line.key));
        if board.next.is_none() {
            return Ok(open);
        }
        ask.after = board.next;
    }
}

/// The pages that stand at this address or below it. The store says it, because the lists may not know of them yet.
fn left(caller: &Caller, place: &Key) -> Result<Vec<Key>, Refused> {
    let found = block_on(caller.store().scan(Some(place), Page::first(PART), At::Latest))?;
    Ok(found.into_iter().filter(is_listed).collect())
}

fn is_no_root(key: &Key) -> Result<(), Refused> {
    if ROOTS.contains(&key.as_str()) {
        return Err(Refused::invalid(format!(
            "`{key}` is a place that Factkeep works by, so it stays as a whole: name a page or a folder in it"
        )));
    }
    Ok(())
}

pub(crate) fn trash(caller: &Caller, TrashPlace { key }: &TrashPlace) -> Result<TurnedPlace, Refused> {
    may_write(&caller.who)?;
    is_page(key)?;
    is_no_root(key)?;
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

/// Puts all of them into the trash or takes them out, or changes nothing. Those that only a person decides about wait, and
/// the answer has them apart.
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
    let (waits, pages): (Vec<_>, Vec<_>) =
        pushed.written.into_iter().partition(|one| pushed.waits.contains(&one.key));
    let told = |all: Vec<Dependency>| {
        all.into_iter().map(|one| told(caller, one.key, one.version)).collect::<Vec<_>>()
    };
    Ok(TurnedPlace { pages: told(pages), waits: told(waits) })
}
