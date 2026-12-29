//! What a person looks at first, what they have seen, and the journal.
//!
//! What someone has seen is kept beside the keys, for them alone. It is no fact, so no version and no backup of the facts
//! tells about it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Extension, Router};
use factkeep_app::Error;
use factkeep_contract::{CommitId, Key, Timestamp, Version};
use factkeep_team::day_of;
use factkeep_team::shapes::{
    Beginning, Journal, JournalAsk, News, PutAside, SeenAsk, SeenBy, TakeForDay, Today, WasPutAside,
    WasTakenForDay,
};
use pollster::block_on;
use rusqlite::params;
use serde_json::{Value, json};

use crate::api::reads::named::named;
use crate::caller::Caller;
use crate::kept;
use crate::keys::{Keys, failed};
use crate::listing::called;
use crate::refused::Refused;
use crate::routes::{Answered, Json, Nothing, is_here};
use crate::{Server, body};

/// Stands for all pages in the table. No page has this key.
const ALL: &str = "";
/// Stands before the name of a page, for its values that changed. To open a page takes no mark away from them. No page has
/// such a key.
pub(crate) const VALUES: &str = "values ";

pub(crate) fn router() -> Router<Arc<Server>> {
    Router::new()
        .route("/v1/team/today", post(today))
        .route("/v1/team/seen", post(seen))
        .route("/v1/team/journal", post(journal))
        .route("/v1/team/beginning", post(beginning))
}

impl Keys {
    pub(crate) fn seen_by(&self, workspace: &str, name: &Key) -> Result<SeenBy, Error> {
        let connection = self.lock();
        let mut query = connection
            .prepare_cached("SELECT page, upto FROM seen WHERE workspace = ?1 AND name = ?2")
            .map_err(failed)?;
        let rows = query.query_map([workspace, name.as_str()], |row| Ok((row.get(0)?, row.get(1)?)));
        let rows = rows.map_err(failed)?.collect::<Result<Vec<(String, i64)>, _>>().map_err(failed)?;
        let mut seen = SeenBy::default();
        for (page, upto) in rows {
            let upto = CommitId(upto.unsigned_abs());
            if page.starts_with(VALUES) {
                continue;
            }
            match Key::parse(&page) {
                Ok(page) => _ = seen.pages.insert(page, upto),
                Err(_) => seen.upto = upto,
            }
        }
        let mut query = connection
            .prepare_cached(
                "SELECT item, version, until, minutes_ahead FROM aside WHERE workspace = ?1 AND name = ?2",
            )
            .map_err(failed)?;
        let rows = query
            .query_map([workspace, name.as_str()], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })
            .map_err(failed)?;
        for row in rows.collect::<Result<Vec<(String, i64, String, Option<i32>)>, _>>().map_err(failed)? {
            let (item, version, until, offset) = row;
            if let Ok(key) = Key::parse(&item) {
                let version = Version(version.unsigned_abs());
                seen.aside.insert(key.clone(), PutAside { key, version, until: Some(until), offset });
            }
        }
        let mut query = connection
            .prepare_cached("SELECT task, day FROM task_days WHERE workspace = ?1 AND name = ?2")
            .map_err(failed)?;
        let rows = query.query_map([workspace, name.as_str()], |row| Ok((row.get(0)?, row.get(1)?)));
        let rows = rows.map_err(failed)?.collect::<Result<Vec<(String, String)>, _>>().map_err(failed)?;
        let days = rows.into_iter().filter_map(|(task, day)| Some((Key::parse(&task).ok()?, day)));
        seen.days = days.collect();
        Ok(seen)
    }

    /// Keeps the day for which someone took a task, or forgets it. Those before `over` go too.
    fn take_for_day(&self, workspace: &str, name: &Key, take: &TakeForDay, over: &str) -> Result<(), Error> {
        let mut connection = self.lock();
        let change = connection.transaction().map_err(failed)?;
        change
            .execute(
                "DELETE FROM task_days WHERE workspace = ?1 AND name = ?2 AND (task = ?3 OR day < ?4)",
                params![workspace, name.as_str(), take.task.as_str(), over],
            )
            .map_err(failed)?;
        if let Some(day) = &take.day {
            change
                .execute(
                    "INSERT INTO task_days (workspace, name, task, day) VALUES (?1, ?2, ?3, ?4)",
                    params![workspace, name.as_str(), take.task.as_str(), day],
                )
                .map_err(failed)?;
        }
        change.commit().map_err(failed)
    }

    /// Keeps what someone put aside, or forgets it. What came back by itself on `over` or before goes too.
    fn put_aside(
        &self,
        workspace: &str,
        name: &Key,
        item: &Key,
        put: &PutAside,
        over: &str,
    ) -> Result<(), Error> {
        let mut connection = self.lock();
        let change = connection.transaction().map_err(failed)?;
        change
            .execute(
                "DELETE FROM aside WHERE workspace = ?1 AND name = ?2 AND (item = ?3 OR until <= ?4)",
                params![workspace, name.as_str(), item.as_str(), over],
            )
            .map_err(failed)?;
        if let Some(until) = &put.until {
            let version = i64::try_from(put.version.0).unwrap_or(i64::MAX);
            change
                .execute(
                    "INSERT INTO aside (workspace, name, item, version, until, minutes_ahead)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![workspace, name.as_str(), item.as_str(), version, until, put.offset],
                )
                .map_err(failed)?;
        }
        change.commit().map_err(failed)
    }

    /// Up to where this person has seen the values of a page that changed.
    pub(crate) fn values_seen(&self, workspace: &str, name: &Key, page: &Key) -> Result<CommitId, Error> {
        let connection = self.lock();
        let upto = connection.query_row(
            "SELECT max(upto) FROM seen WHERE workspace = ?1 AND name = ?2 AND page IN (?3, ?4)",
            params![workspace, name.as_str(), ALL, format!("{VALUES}{page}")],
            |row| row.get::<_, Option<i64>>(0),
        );
        Ok(CommitId(upto.map_err(failed)?.unwrap_or_default().unsigned_abs()))
    }

    /// The same for each page whose values this person has seen by themselves, such as with a yes.
    pub(crate) fn all_values_seen(
        &self,
        workspace: &str,
        name: &Key,
    ) -> Result<BTreeMap<Key, CommitId>, Error> {
        let connection = self.lock();
        let mut query = connection
            .prepare_cached("SELECT page, upto FROM seen WHERE workspace = ?1 AND name = ?2")
            .map_err(failed)?;
        let rows = query.query_map([workspace, name.as_str()], |row| Ok((row.get(0)?, row.get(1)?)));
        let rows = rows.map_err(failed)?.collect::<Result<Vec<(String, i64)>, _>>().map_err(failed)?;
        let pages = rows.into_iter().filter_map(|(page, upto)| {
            Some((Key::parse(page.strip_prefix(VALUES)?).ok()?, CommitId(upto.unsigned_abs())))
        });
        Ok(pages.collect())
    }

    pub(crate) fn see_values(
        &self,
        workspace: &str,
        name: &Key,
        page: &Key,
        upto: CommitId,
    ) -> Result<(), Error> {
        let upto = i64::try_from(upto.0).unwrap_or(i64::MAX);
        let done = self.lock().execute(
            "INSERT INTO seen (workspace, name, page, upto) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (workspace, name, page) DO UPDATE SET upto = excluded.upto",
            params![workspace, name.as_str(), format!("{VALUES}{page}"), upto],
        );
        done.map(|_| ()).map_err(failed)
    }

    /// Remembers what someone has seen. Whoever has seen everything up to a commit needs no single pages before it.
    fn see(&self, workspace: &str, name: &Key, ask: &SeenAsk) -> Result<(), Error> {
        let upto = i64::try_from(ask.upto.0).unwrap_or(i64::MAX);
        let mut connection = self.lock();
        let change = connection.transaction().map_err(failed)?;
        change
            .execute(
                "INSERT INTO seen (workspace, name, page, upto) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (workspace, name, page) DO UPDATE SET upto = excluded.upto",
                params![workspace, name.as_str(), ask.page.as_ref().map_or(ALL, Key::as_str), upto],
            )
            .map_err(failed)?;
        if ask.page.is_none() {
            change
                .execute(
                    "DELETE FROM seen WHERE workspace = ?1 AND name = ?2 AND page <> ?3 AND upto <= ?4",
                    params![workspace, name.as_str(), ALL, upto],
                )
                .map_err(failed)?;
        }
        change.commit().map_err(failed)
    }
}

/// Puts what people call its pages beside each line. The ones that this space does not list have no title here.
fn with_titles(
    caller: &Caller,
    mut answer: Value,
    lines: &str,
    about: &[BTreeSet<Key>],
) -> Result<Value, Refused> {
    let titles = called(caller, &about.iter().flatten().cloned().collect());
    let lines = answer[lines].as_array_mut().into_iter().flatten();
    for (line, about) in lines.zip(about) {
        let own: BTreeMap<_, _> = about.iter().filter_map(|key| Some((key, titles.get(key)?))).collect();
        if !own.is_empty() {
            line["called"] = json!(own);
        }
    }
    Ok(answer)
}

async fn today(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Value> {
    let Nothing {} = body::json(request.into_body()).await?;
    let own = Arc::clone(&server);
    let work = move |caller: &Caller| {
        let seen = own.folder.keys().seen_by(&caller.key.workspace, &caller.key.name)?;
        let today: Today = block_on(caller.workspace.team.today(&caller.who, &seen))?;
        let about = today.news.iter().map(|one| match one {
            News::Answer { page, .. } => BTreeSet::from([page.key.clone()]),
            _ => BTreeSet::new(),
        });
        let about: Vec<BTreeSet<Key>> = about.collect();
        with_titles(caller, json!(today), "news", &about)
    };
    Ok(Json(caller.run(&server, work).await?))
}

async fn seen(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Value> {
    let ask: SeenAsk = body::json(request.into_body()).await?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| see(&own, caller, &ask).map(|()| json!({}))).await?))
}

/// Remembers what this person has seen, for them alone.
pub(crate) fn see(server: &Server, caller: &Caller, ask: &SeenAsk) -> Result<(), Refused> {
    if caller.key.is_agent() {
        return Err(Refused::invalid(
            "only for a person is it kept what they have seen: an agent looks at its inbox",
        ));
    }
    is_here(caller, ask.upto)?;
    let mut ask = ask.clone();
    if ask.id.is_some() || ask.page.is_some() {
        let page = named(caller, ask.id.as_ref(), ask.page.as_ref())?;
        ask.page = Some(kept::name(page.id.as_ref(), &page.key));
    }
    Ok(server.folder.keys().see(&caller.key.workspace, &caller.key.name, &ask)?)
}

/// Yesterday in UTC. No clock is still at the day before that.
fn yesterday(server: &Server) -> String {
    let now = server.clock()();
    day_of(Timestamp::from_millis(now.as_millis() - 86_400_000).unwrap_or(now))
}

/// Takes a task of this person for a day, for them alone.
pub(crate) fn take_for_day(
    server: &Server,
    caller: &Caller,
    ask: &TakeForDay,
) -> Result<WasTakenForDay, Refused> {
    if !caller.key.is_own() {
        let help = "only a person takes a task for a day, with their own key or in the app";
        return Err(Refused::new(StatusCode::FORBIDDEN, "forbidden", help));
    }
    caller.must_see(&ask.task)?;
    let (keys, space, name) = (server.folder.keys(), &caller.key.workspace, &caller.key.name);
    let seen = keys.seen_by(space, name)?;
    let was = block_on(caller.workspace.team.take_for_day(&caller.who, &seen, ask))?;
    keys.take_for_day(space, name, &was.now, &yesterday(server))?;
    Ok(was)
}

/// Puts something aside that waits for this person, for them alone.
pub(crate) fn put_aside(server: &Server, caller: &Caller, ask: &PutAside) -> Result<WasPutAside, Refused> {
    // The login of a computer has the name of a person, and any agent there could hide something from them with it.
    if !caller.key.is_own() {
        let help = "only a person puts something aside, with their own key or in the app";
        return Err(Refused::new(StatusCode::FORBIDDEN, "forbidden", help));
    }
    caller.must_see(&ask.key)?;
    let (keys, space, name) = (server.folder.keys(), &caller.key.workspace, &caller.key.name);
    let seen = keys.seen_by(space, name)?;
    let (item, was) = block_on(caller.workspace.team.put_aside(&caller.who, &seen, ask))?;
    keys.put_aside(space, name, &item, &was.now, &yesterday(server))?;
    Ok(was)
}

async fn journal(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Value> {
    let ask: JournalAsk = body::json(request.into_body()).await?;
    let work = move |caller: &Caller| {
        let journal: Journal = block_on(caller.workspace.team.journal(&caller.who, &ask))?;
        let about = journal.entries.iter().map(|one| {
            let pages = one.pages.iter().map(|page| page.key.clone());
            pages.chain(one.under.clone()).collect()
        });
        let about: Vec<BTreeSet<Key>> = about.collect();
        with_titles(caller, json!(journal), "entries", &about)
    };
    Ok(Json(caller.run(&server, work).await?))
}

async fn beginning(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Beginning> {
    let Nothing {} = body::json(request.into_body()).await?;
    let work = |caller: &Caller| Ok(block_on(caller.workspace.team.beginning(&caller.who))?);
    Ok(Json(caller.run(&server, work).await?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_page_can_stand_for_all() {
        assert!(Key::parse(ALL).is_err());
        assert!(Key::parse(&format!("{VALUES}teas/green")).is_err());
    }
}
