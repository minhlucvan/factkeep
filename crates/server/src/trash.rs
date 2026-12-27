//! What is in the trash of one workspace, to look through it and to bring something back.
//!
//! It is kept in memory and follows the store, as the list of pages does, which leaves all of this out.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use axum::http::StatusCode;
use factkeep_contract::{
    Artifact, Author, Body, CommitId, FactId, Key, Record, Status, Store, Timestamp, Unreadable, Version,
};
use factkeep_review::field;
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::api::lists::{Moment, Part, Question, cut, few};
use crate::caller::Caller;
use crate::editor::{gone, history, is_page, write};
use crate::listing::is_listed;
use crate::refused::Refused;
use crate::routes::may_write;

/// How many facts are read at once.
const PART: usize = 500;
/// How many pages an answer has, if nobody says.
const SHOWN: usize = 50;
/// How many it can have.
const MOST: usize = 200;

#[derive(Default)]
pub(crate) struct Trash(Mutex<Known>);

#[derive(Default)]
struct Known {
    at: Moment,
    /// Each page with the commit that moved it there, and what a list says about it.
    pages: BTreeMap<Key, (CommitId, Thrown)>,
}

/// A page in the trash.
#[derive(Clone, JsonSchema, Serialize)]
pub(crate) struct Thrown {
    /// What the page is, wherever it stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<FactId>,
    key: Key,
    version: Version,
    /// Who moved it there.
    by: Author,
    at: Timestamp,
    title: String,
    /// Whether it is a text.
    opens: bool,
    /// The file that it came from.
    file: Option<String>,
}

/// The pages in the trash, the newest first.
#[derive(JsonSchema, Serialize)]
pub(crate) struct ThrownPages {
    pages: Vec<Thrown>,
    /// How many there are.
    total: usize,
}

/// How much of the trash to look at.
#[derive(Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TrashAsk {
    /// The `next` of the part before.
    #[serde(default)]
    cursor: Option<String>,
    /// How many, 1 to 200. Without it, 50.
    #[serde(default)]
    limit: Option<usize>,
}

/// The place of a page in the list: its commit, and its key.
type Place = (Reverse<CommitId>, Key);

impl Known {
    fn hear(&mut self, record: Record) {
        let artifact = Artifact::read(&record.fact).and_then(Result::ok).filter(|artifact| artifact.trashed);
        let is_ended = matches!(record.fact.status, Status::Wrong | Status::Superseded);
        let Some(artifact) = artifact.filter(|_| is_listed(&record.key) && !is_ended) else {
            self.pages.remove(&record.key);
            return;
        };
        let told = Thrown {
            id: record.id,
            key: record.key.clone(),
            version: record.version,
            by: record.by,
            at: record.recorded_at,
            title: artifact.title,
            opens: matches!(artifact.body, Body::Markdown(_)),
            file: artifact.from_file.map(|file| file.path),
        };
        self.pages.insert(record.key, (record.commit, told));
    }
}

fn after(
    caller: &Caller,
    after: Option<&Place>,
    most: usize,
) -> Result<(ThrownPages, Option<Place>, CommitId, Vec<Unreadable>), Refused> {
    let mut known = caller.workspace.trash.0.lock().unwrap_or_else(PoisonError::into_inner);
    let mut goal = None;
    loop {
        let news = block_on(caller.workspace.store.changed(known.at.upto, PART))?;
        // What others write meanwhile is for the next look, or this one may never end.
        let goal = *goal.get_or_insert(news.last);
        let stands = news.upto == known.at.upto;
        for bad in &news.unreadable {
            known.pages.remove(&bad.key);
        }
        known.at.hear(&news);
        news.records.into_iter().for_each(|record| known.hear(record));
        if stands || known.at.upto >= goal {
            break;
        }
    }
    let mut pages: Vec<(Place, &Thrown)> =
        known.pages.iter().map(|(key, (commit, told))| ((Reverse(*commit), key.clone()), told)).collect();
    pages.sort_by(|(one, _), (two, _)| one.cmp(two));
    let total = pages.len();
    let mut pages: Vec<_> =
        pages.into_iter().filter(|(place, _)| after < Some(place)).take(most.saturating_add(1)).collect();
    let more = cut(&mut pages, most);
    let next = pages.last().filter(|_| more).map(|(place, _)| place.clone());
    let pages = pages.into_iter().map(|(_, told)| told.clone()).collect();
    Ok((ThrownPages { pages, total }, next, known.at.upto, known.at.bad(is_listed)))
}

pub(crate) fn look(caller: &Caller, query: &str) -> Result<Value, Refused> {
    let most = field(query, "most").map_or(Ok(SHOWN), |most| most.parse());
    let most = most.map_err(|_| Refused::invalid("`most` is a number"))?;
    Ok(json!(after(caller, None, most)?.0))
}

pub(crate) fn part(caller: &Caller, ask: &TrashAsk) -> Result<Part<ThrownPages>, Refused> {
    let question = Question::new("trash", ask)?;
    let from = question.after(ask.cursor.as_deref())?;
    let (pages, last, upto, bad) = after(caller, from.as_ref(), few(ask.limit, SHOWN, MOST)?)?;
    let next = last.map(|last| question.next(&last)).transpose()?;
    Ok(Part::new(pages, next, upto, bad))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Back {
    key: Key,
    saw: Version,
}

/// Takes anything out of the trash as a new version, also what the editor cannot open.
pub(crate) fn back(caller: &Caller, Back { key, saw }: &Back) -> Result<Value, Refused> {
    Ok(json!({"key": key, "version": restored(caller, key, *saw)?}))
}

pub(crate) fn restored(caller: &Caller, key: &Key, saw: Version) -> Result<Version, Refused> {
    may_write(&caller.who)?;
    is_page(key)?;
    let faster = || {
        let help = format!("`{key}` changed since you looked at the trash: look again");
        Refused::new(StatusCode::CONFLICT, "conflict", help)
    };
    let history = history(caller, key)?;
    let newest = history.last().ok_or_else(|| gone(key))?;
    if newest.version != saw {
        return Err(faster());
    }
    let artifact = Artifact::read(&newest.fact).ok_or_else(|| gone(key))?;
    let artifact =
        artifact.map_err(|problem| Refused::invalid(format!("`{key}` cannot be read: {problem}")))?;
    if !artifact.trashed {
        return Err(Refused::invalid(format!("`{key}` is not in the trash")));
    }
    write(caller, key, Some(saw), &Artifact { trashed: false, ..artifact })?.ok_or_else(faster)
}
