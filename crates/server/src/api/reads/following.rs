//! The reads of work that follows a page: its steps, and the pages that can be followed.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, State};
use factkeep_contract::{At, Key, Store};
use factkeep_team::Someone;
use factkeep_team::shapes::{Around, Followable, FollowableAsk, PageSteps};
use pollster::block_on;
use schemars::JsonSchema;
use serde::Serialize;

use crate::Server;
use crate::api::lists::Part;
use crate::api::reads::lists::{Lost, Named, whole, with_looks};
use crate::api::reads::named::there;
use crate::api::reads::on;
use crate::api::reads::pages::OfPage;
use crate::app::member_list;
use crate::caller::Caller;
use crate::editor;
use crate::listing::{LeadsTo, known, leads};
use crate::refused::Refused;
use crate::routes::Answered;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// The pages whose steps a person approved, with how they look.
#[derive(JsonSchema, Serialize)]
pub(crate) struct FollowableList {
    /// Each page once, by its address.
    pages: Vec<Named<Followable>>,
}

pub(crate) async fn steps(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<PageSteps> {
    on(server, &caller, query, |_, caller, ask: &OfPage| {
        let page = there(caller, ask.id.as_ref(), ask.key.as_ref())?;
        Ok(block_on(caller.workspace.team.steps(&caller.who, &page.key))?)
    })
    .await
}

pub(crate) async fn followable(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<FollowableList>> {
    whole(server, &caller, query, Lost::Others, |_, caller, ask: &FollowableAsk| {
        let pages = block_on(caller.workspace.team.followable(&caller.who, ask.scope.as_ref()))?;
        Ok(FollowableList { pages: with_looks(caller, pages, |one| &one.page.key)? })
    })
    .await
}

/// What the team does not know when it reads the steps of a page: the people here, and where the links of the page lead.
///
/// While nobody can say where they lead, it is refused. Else each of them would be told as one that leads nowhere, and a
/// person would approve steps without their pages.
pub(crate) fn around(server: &Server, caller: &Caller, key: &Key) -> Result<Around, Refused> {
    let people = member_list(server, caller)?.people();
    let people = people.map(|key| {
        let called = key.as_str().rsplit('/').next().unwrap_or_default().to_owned();
        Someone { key, called }
    });
    let people = people.collect();
    let found = block_on(caller.workspace.store.get_many(std::slice::from_ref(key), At::Latest))?;
    let record = found.into_iter().flatten().next();
    let Some((record, (page, text))) = record.and_then(|one| editor::page(&one).ok().map(|page| (one, page)))
    else {
        // The team says what is wrong with it.
        return Ok(Around { people, links: BTreeMap::new() });
    };
    known(caller)?;
    let busy =
        || Refused::busy("where the links of this page lead cannot be said now: try again in a moment");
    let links = leads(caller, &record, &page, &text).ok_or_else(busy)?.into_iter();
    let links = links.filter_map(|(written, leads)| match leads {
        LeadsTo::Page { to, .. } => Some((written, to)),
        LeadsTo::Nowhere { .. } => None,
    });
    Ok(Around { people, links: links.collect() })
}
