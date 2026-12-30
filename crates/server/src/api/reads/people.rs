//! The reads of people, agents, their keys and the questions under a page.

use std::collections::BTreeSet;
use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, State};
use factkeep_contract::Key;
use factkeep_team::shapes::AgentLine;
use schemars::JsonSchema;
use serde::Serialize;

use crate::Server;
use crate::api::lists::Part;
use crate::api::reads::asked::asked;
use crate::api::reads::lists::{Lost, whole};
use crate::api::reads::on;
use crate::app::{self, KeyList, MemberList};
use crate::caller::Caller;
use crate::login::{self, Logins};
use crate::members;
use crate::offered::{self, AgentSetup, OfferList, SetupAsk};
use crate::returning::{self, CopiesAsk, CopyList};
use crate::routes::{Answered, Json, Nothing};
use crate::start::{self, Ways};
use crate::trust::{self, Trust};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// The agents of a space, by key. What each works on now is in `tasks` with the stage `claimed`.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Agents {
    agents: Vec<Agent>,
}

/// One agent.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Agent {
    #[serde(flatten)]
    line: AgentLine,
    /// The person who logged it in.
    #[serde(skip_serializing_if = "Option::is_none")]
    owner: Option<String>,
    /// Whether it has only a key that someone made by hand, so that nobody stands behind it.
    by_hand: bool,
}

pub(crate) async fn agents(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<Agents>> {
    whole(server, &caller, query, Lost::Others, |server, caller, Nothing {}| {
        let (keys, space) = (server.folder.keys(), &caller.key.workspace);
        let mut owners = keys.owners(space)?;
        let good = keys.good_ones(space)?;
        let by_hand: BTreeSet<Key> =
            good.into_iter().filter(|line| line.parent.is_none()).map(|line| line.name).collect();
        let agents = members::agents_of(server, caller)?.agents.into_iter().map(|line| {
            let owner = owners.remove(line.agent.as_str());
            Agent { by_hand: owner.is_none() && by_hand.contains(&line.agent), owner, line }
        });
        Ok(Agents { agents: agents.collect() })
    })
    .await
}

/// The agents that come with the program. They are the same in each space.
pub(crate) async fn offers(RawQuery(query): RawQuery) -> Answered<OfferList> {
    let Nothing {} = asked(query.as_deref().unwrap_or_default())?;
    Ok(Json(offered::look()))
}

pub(crate) async fn setup(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<AgentSetup> {
    on(server, &caller, query, |server, caller, ask: &SetupAsk| offered::setup(server, caller, ask)).await
}

/// The windows of an agent, for whoever brings it back.
pub(crate) async fn copies(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<CopyList> {
    on(server, &caller, query, |server, caller, ask: &CopiesAsk| returning::copies(server, caller, ask)).await
}

/// What of the policies cannot be read is named, because one of them could hold.
pub(crate) async fn trust(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<Trust>> {
    whole(server, &caller, query, Lost::Others, |server, caller, Nothing {}| {
        trust::trust(server, caller, (server.clock())())
    })
    .await
}

pub(crate) async fn members(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<MemberList>> {
    whole(server, &caller, query, Lost::Nothing, |server, caller, Nothing {}| {
        app::member_list(server, caller)
    })
    .await
}

pub(crate) async fn keys(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<KeyList>> {
    whole(server, &caller, query, Lost::Nothing, |server, caller, Nothing {}| app::key_list(server, caller))
        .await
}

pub(crate) async fn logins(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<Logins>> {
    whole(server, &caller, query, Lost::Nothing, |server, caller, Nothing {}| {
        login::login_list(server, caller)
    })
    .await
}

pub(crate) async fn ways(RawQuery(query): RawQuery) -> Answered<Ways> {
    let Nothing {} = asked(query.as_deref().unwrap_or_default())?;
    Ok(Json(start::ways()))
}
