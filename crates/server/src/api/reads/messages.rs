//! The talk with an agent that a harness runs, and what it does right now.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, State};
use factkeep_contract::Key;
use factkeep_team::shapes::{Messages, MessagesAsk, Work};
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Server;
use crate::api::reads::on;
use crate::caller::Caller;
use crate::members;
use crate::routes::Answered;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// Whose work to look at.
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WorkAsk {
    /// The agent.
    agent: Key,
}

pub(crate) async fn list(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Messages> {
    on(server, &caller, query, |server, caller, ask: &MessagesAsk| {
        let talk = block_on(caller.workspace.team.messages(&caller.who, ask))?;
        members::heard(server, caller, talk)
    })
    .await
}

/// Whoever may not read the talk does not see the work either.
pub(crate) async fn work(State(server): Here, Extension(caller): Asker, query: RawQuery) -> Answered<Work> {
    on(server, &caller, query, |server, caller, WorkAsk { agent }: &WorkAsk| {
        block_on(caller.workspace.team.may_read_messages(&caller.who, agent))?;
        Ok(server.works.of(&caller.key.workspace, agent))
    })
    .await
}
