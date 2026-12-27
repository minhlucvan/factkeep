//! What is in the trash of one workspace, to look through it and to bring something back.
//!
//! It is kept in memory and follows the store, as the list of pages does, which leaves all of this out.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use axum::http::StatusCode;
use factkeep_contract::{Artifact, Body, CommitId, Key, Record, Status, Store, Version};
use factkeep_review::field;
use pollster::block_on;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::caller::Caller;
use crate::editor::{gone, history, is_page, write};
use crate::listing::is_listed;
use crate::refused::Refused;
use crate::routes::may_write;

/// How many facts are read at once.
const PART: usize = 500;
/// How many pages an answer has, if nobody says.
const SHOWN: usize = 50;

#[derive(Default)]
pub(crate) struct Trash(Mutex<Known>);

struct Known {
    upto: CommitId,
    /// Each page with the commit that moved it there, and what a list says about it.
    pages: BTreeMap<Key, (CommitId, Value)>,
}

impl Default for Known {
    fn default() -> Self {
        Self { upto: CommitId(0), pages: BTreeMap::new() }
    }
}

impl Known {
    fn hear(&mut self, record: Record) {
        let artifact = Artifact::read(&record.fact).and_then(Result::ok).filter(|artifact| artifact.trashed);
        let is_ended = matches!(record.fact.status, Status::Wrong | Status::Superseded);
        let Some(artifact) = artifact.filter(|_| is_listed(&record.key) && !is_ended) else {
            self.pages.remove(&record.key);
            return;
        };
        let told = json!({
            "key": record.key, "version": record.version, "by": record.by, "at": record.recorded_at,
            "title": artifact.title, "opens": matches!(artifact.body, Body::Markdown(_)),
            "file": artifact.from_file.map(|file| file.path),
        });
        self.pages.insert(record.key, (record.commit, told));
    }
}

/// The pages in the trash, the newest first.
pub(crate) fn look(caller: &Caller, query: &str) -> Result<Value, Refused> {
    let most = field(query, "most").map_or(Ok(SHOWN), |most| most.parse());
    let most = most.map_err(|_| Refused::invalid("`most` is a number"))?;
    let mut known = caller.workspace.trash.0.lock().unwrap_or_else(PoisonError::into_inner);
    let mut goal = None;
    loop {
        let news = block_on(caller.workspace.store.changed(known.upto, PART))?;
        news.records.into_iter().for_each(|record| known.hear(record));
        // What others write meanwhile is for the next look, or this one may never end.
        let goal = *goal.get_or_insert(news.last);
        let stands = news.upto == known.upto;
        known.upto = news.upto;
        if stands || news.upto >= goal {
            break;
        }
    }
    let mut pages: Vec<&(CommitId, Value)> = known.pages.values().collect();
    pages.sort_by_key(|(commit, _)| std::cmp::Reverse(*commit));
    let shown: Vec<&Value> = pages.iter().take(most).map(|(_, told)| told).collect();
    Ok(json!({"pages": shown, "total": pages.len()}))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Back {
    key: Key,
    saw: Version,
}

/// Takes anything out of the trash as a new version, also what the editor cannot open.
pub(crate) fn back(caller: &Caller, Back { key, saw }: &Back) -> Result<Value, Refused> {
    may_write(&caller.who)?;
    is_page(key)?;
    let faster = || {
        let help = format!("`{key}` changed since you looked at the trash: look again");
        Refused::new(StatusCode::CONFLICT, "conflict", help)
    };
    let history = history(caller, key)?;
    let newest = history.last().ok_or_else(|| gone(key))?;
    if newest.version != *saw {
        return Err(faster());
    }
    let artifact = Artifact::read(&newest.fact).ok_or_else(|| gone(key))?;
    let artifact =
        artifact.map_err(|problem| Refused::invalid(format!("`{key}` cannot be read: {problem}")))?;
    if !artifact.trashed {
        return Err(Refused::invalid(format!("`{key}` is not in the trash")));
    }
    let version = write(caller, key, Some(*saw), &Artifact { trashed: false, ..artifact })?;
    Ok(json!({"key": key, "version": version.ok_or_else(faster)?}))
}
