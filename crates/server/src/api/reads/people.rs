//! The reads of people, agents, their keys and the questions under a page.

use std::collections::BTreeSet;
use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, State};
use factkeep_contract::Key;
use factkeep_team::shapes::{AgentLine, Under, UnderAsk};
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::Server;
use crate::api::reads::asked::asked;
use crate::app::{self, KeyList, MemberList};
use crate::caller::Caller;
use crate::login::{self, Logins};
use crate::members;
use crate::refused::Refused;
use crate::routes::{Answered, Json, Nothing};
use crate::start::{self, Ways};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// Does a read that needs the server and not only the space.
async fn on<A: DeserializeOwned + Send + 'static, T: Send + 'static>(
    server: Arc<Server>,
    caller: &Caller,
    RawQuery(query): RawQuery,
    work: impl FnOnce(&Server, &Caller, &A) -> Result<T, Refused> + Send + 'static,
) -> Answered<T> {
    let ask = asked(query.as_deref().unwrap_or_default())?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| work(&own, caller, &ask)).await?))
}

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
) -> Answered<Agents> {
    on(server, &caller, query, |server, caller, Nothing {}| {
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

pub(crate) async fn members(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<MemberList> {
    on(server, &caller, query, |server, caller, Nothing {}| app::member_list(server, caller)).await
}

pub(crate) async fn keys(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<KeyList> {
    on(server, &caller, query, |server, caller, Nothing {}| app::key_list(server, caller)).await
}

pub(crate) async fn logins(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Logins> {
    on(server, &caller, query, |server, caller, Nothing {}| login::login_list(server, caller)).await
}

pub(crate) async fn ways(RawQuery(query): RawQuery) -> Answered<Ways> {
    let Nothing {} = asked(query.as_deref().unwrap_or_default())?;
    Ok(Json(start::ways()))
}

pub(crate) async fn questions(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Under> {
    on(server, &caller, query, |server, caller, ask: &UnderAsk| members::questions(server, caller, ask)).await
}
