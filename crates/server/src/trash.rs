//! What is in the trash of one workspace, to look through it and to bring something back.
//!
//! It comes from the index of the space, as the list of pages does, which leaves all of this out.

use std::cmp::Reverse;
use std::sync::Arc;

use axum::http::StatusCode;
use factkeep_contract::{Artifact, Author, Color, CommitId, Face, FactId, Key, Timestamp, Version};
use factkeep_review::field;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::api::lists::{Part, Question, cut, few};
use crate::caller::Caller;
use crate::editor::{Turned, gone, history, is_page, turn_to};
use crate::faces::Collections;
use crate::index::{Known, Line};
use crate::listing::{is_listed, known};
use crate::refused::Refused;
use crate::routes::may_write;

/// How many pages an answer has, if nobody says.
const SHOWN: usize = 50;
/// How many it can have.
const MOST: usize = 200;

/// A page in the trash.
#[derive(Clone, JsonSchema, Serialize)]
pub(crate) struct Thrown {
    /// What the page is, wherever it stands.
    id: FactId,
    key: Key,
    version: Version,
    /// Who moved it there.
    by: Author,
    at: Timestamp,
    title: String,
    /// Whether it is a text.
    opens: bool,
    /// The sign that somebody chose for it: a name from the list of the app, or an emoji.
    #[serde(skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
    /// The colour behind the sign.
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<Color>,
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

fn after(
    caller: &Caller,
    after: Option<&Place>,
    most: usize,
) -> Result<(ThrownPages, Option<Place>, Arc<Known>), Refused> {
    let known = known(caller)?;
    let mut pages: Vec<(Place, &Line)> =
        known.trash.iter().map(|(key, line)| ((Reverse(line.commit), key.clone()), line)).collect();
    pages.sort_by(|(one, _), (two, _)| one.cmp(two));
    let total = pages.len();
    let mut pages: Vec<_> =
        pages.into_iter().filter(|(place, _)| after < Some(place)).take(most.saturating_add(1)).collect();
    let more = cut(&mut pages, most);
    let next = pages.last().filter(|_| more).map(|(place, _)| place.clone());
    let above = Collections::above(caller, pages.iter().map(|((_, key), line)| (key, *line)))?;
    let pages = pages.into_iter().map(|((_, key), line)| {
        let Face { icon, color, .. } = above.look(&key, line);
        Thrown {
            id: line.id.clone(),
            key,
            version: line.version,
            by: line.by.clone(),
            at: line.at,
            title: line.title.clone(),
            opens: line.opens,
            icon,
            color,
            file: line.file.as_ref().map(|file| file.path.clone()),
        }
    });
    let pages = pages.collect();
    Ok((ThrownPages { pages, total }, next, known))
}

pub(crate) fn look(caller: &Caller, query: &str) -> Result<Value, Refused> {
    let most = field(query, "most").map_or(Ok(SHOWN), |most| most.parse());
    let most = most.map_err(|_| Refused::invalid("`most` is a number"))?;
    Ok(json!(after(caller, None, most)?.0))
}

pub(crate) fn part(caller: &Caller, ask: &TrashAsk) -> Result<Part<ThrownPages>, Refused> {
    let question = Question::new("trash", ask)?;
    let from = question.after(ask.cursor.as_deref())?;
    let (pages, last, known) = after(caller, from.as_ref(), few(ask.limit, SHOWN, MOST)?)?;
    let next = last.map(|last| question.next(&last)).transpose()?;
    Ok(Part::new(pages, next, known.upto, known.bad(is_listed)))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Back {
    key: Key,
    saw: Version,
}

/// Takes anything out of the trash as a new version, also what the editor cannot open.
pub(crate) fn back(caller: &Caller, Back { key, saw }: &Back) -> Result<Value, Refused> {
    let Turned { version, waits } = restored(caller, key, *saw)?;
    Ok(json!({"key": key, "version": version, "waits": waits}))
}

pub(crate) fn restored(caller: &Caller, key: &Key, saw: Version) -> Result<Turned, Refused> {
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
    turn_to(caller, key, saw, &Artifact { trashed: false, ..artifact })?.ok_or_else(faster)
}
