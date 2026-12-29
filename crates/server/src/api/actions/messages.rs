//! The actions between people and agents with a harness. Nothing here starts an agent: its runner asks.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_contract::{Dependency, Message};
use factkeep_team::shapes::{HearMessage, TellWork, WriteMessage};
use pollster::block_on;

use crate::Server;
use crate::api::actions::{Did, It, act_as};
use crate::api::reads::messages::is_open;
use crate::caller::Caller;
use crate::refused::Refused;
use crate::routes::Answered;
use crate::work::AT_ONCE;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn write(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Dependency>> {
    act_as(&server, &caller, request, |caller, ask: WriteMessage| {
        is_open(caller, &ask.agent)?;
        Ok(block_on(caller.workspace.team.write_message(&caller.who, &ask))?)
    })
    .await
}

pub(crate) async fn hear(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Dependency>> {
    act_as(&server, &caller, request, |caller, ask: HearMessage| {
        if let Some(agent) = Message::to(&ask.message) {
            is_open(caller, &agent)?;
        }
        Ok(block_on(caller.workspace.team.hear_message(&caller.who, &ask))?)
    })
    .await
}

/// Each agent tells only of itself, so there is no name to give.
pub(crate) async fn tell_work(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<It>> {
    let own = Arc::clone(&server);
    let tell = move |caller: &Caller, ask: TellWork| {
        let who = &caller.who.name;
        if !who.as_str().starts_with("agents/") {
            return Err(Refused::invalid("only the runner of an agent tells of its work, with its login"));
        }
        block_on(caller.workspace.team.may_read_messages(&caller.who, who))?;
        if ask.steps.len() > AT_ONCE {
            return Err(Refused::invalid(format!("tell at most {AT_ONCE} steps at once")));
        }
        // An agent cannot say whose computer it is on: its login came from there.
        let parent =
            caller.key.parent.as_ref().map(|parent| own.folder.keys().still_good(parent)).transpose()?;
        let computer = parent.flatten().and_then(|line| line.computer);
        own.works.told(&caller.key.workspace, who, ask, computer, own.clock()());
        Ok(It {})
    };
    act_as(&server, &caller, request, tell).await
}
