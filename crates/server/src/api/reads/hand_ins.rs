//! The reads of what somebody handed in as files. No other way to read facts gives any of it.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, State};
use factkeep_contract::Key;
use factkeep_team::shapes::{HandInShown, HandIns};
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Server;
use crate::api::reads::on;
use crate::caller::Caller;
use crate::routes::Answered;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// The list takes no words.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct HandInsAsk {}

pub(crate) async fn list(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<HandIns> {
    on(server, &caller, query, |_, caller, _: &HandInsAsk| {
        Ok(block_on(caller.workspace.team.hand_ins(&caller.who, |key| caller.may_see(key)))?)
    })
    .await
}

/// Which hand-in.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct HandInAsk {
    /// Its key, as the list says it.
    key: Key,
}

/// One hand-in, as far as this reader may read it.
#[derive(JsonSchema, Serialize)]
pub(crate) struct HandInRead {
    #[serde(flatten)]
    one: HandInShown,
    /// Names all that is shown here. Send it back with a yes, so that it holds only for what the person saw.
    shown: String,
}

pub(crate) async fn one(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<HandInRead> {
    on(server, &caller, query, |_, caller, HandInAsk { key }: &HandInAsk| {
        let team = &caller.workspace.team;
        let one = block_on(team.one_hand_in(&caller.who, key, |key| caller.may_see(key)))?;
        Ok(HandInRead { shown: one.shown(), one })
    })
    .await
}
