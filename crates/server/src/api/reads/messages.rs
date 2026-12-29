//! The talk with an agent that a harness runs, and what it does right now.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, State};
use factkeep_contract::Key;
use factkeep_team::shapes::{BundlePages, HarnessAgents, HarnessAsk, Messages, MessagesAsk, Work};
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Server;
use crate::api::lists::Part;
use crate::api::reads::lists::{Lost, whole};
use crate::api::reads::on;
use crate::caller::Caller;
use crate::members;
use crate::refused::Refused;
use crate::routes::{Answered, Nothing};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// Refuses what stands at a closed place with the words for what is not there, so that nobody learns that it is.
pub(crate) fn is_open(caller: &Caller, key: &Key) -> Result<(), Refused> {
    open(key, |key| caller.may_see(key))
}

fn open(key: &Key, may_see: impl Fn(&Key) -> bool) -> Result<(), Refused> {
    if may_see(key) { Ok(()) } else { Err(factkeep_team::Error::NotFound(key.clone()).into()) }
}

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
        is_open(caller, &ask.agent)?;
        let talk = block_on(caller.workspace.team.messages(&caller.who, ask))?;
        members::heard(server, caller, talk)
    })
    .await
}

/// Whoever may not read the talk does not see the work either.
pub(crate) async fn work(State(server): Here, Extension(caller): Asker, query: RawQuery) -> Answered<Work> {
    on(server, &caller, query, |server, caller, WorkAsk { agent }: &WorkAsk| {
        is_open(caller, agent)?;
        block_on(caller.workspace.team.may_read_messages(&caller.who, agent))?;
        Ok(server.works.of(&caller.key.workspace, agent, server.clock()()))
    })
    .await
}

/// The pages that approved bundles bring into the app of this space.
pub(crate) async fn brought(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<BundlePages>> {
    whole(server, &caller, query, Lost::Others, |_, caller, Nothing {}| {
        let mut found = block_on(caller.workspace.team.bundle_pages(&caller.who))?;
        found.pages.retain(|line| caller.may_see(&line.bundle));
        Ok(found)
    })
    .await
}

/// The agents that the harness of a bundle runs, each with what its runner told.
pub(crate) async fn harnessed(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<HarnessAgents> {
    on(server, &caller, query, |server, caller, HarnessAsk { bundle }: &HarnessAsk| {
        let mut found = block_on(caller.workspace.team.harness_agents(&caller.who, bundle))?;
        found.agents.retain(|one| caller.may_see(bundle) && caller.may_see(&one.agent));
        members::heard_all(server, caller, found)
    })
    .await
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Message;

    use super::*;

    /// The places that are closed say the same as those that are not there.
    #[test]
    fn an_agent_at_a_closed_place_is_not_there() {
        let key = |text: &str| Key::parse(text).unwrap();
        let may_see = |one: &Key| !one.is_within(&key("agents/shut"));
        assert!(open(&key("agents/baker"), may_see).is_ok());
        assert!(open(&key("agents/shut"), may_see).unwrap_err().is("not_found"));
        let message = Message::to(&key("sys/messages/agents/shut/000000000000001")).unwrap();
        assert!(open(&message, may_see).unwrap_err().is("not_found"), "nor its messages");
    }
}
