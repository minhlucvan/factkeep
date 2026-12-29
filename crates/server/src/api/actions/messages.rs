//! The actions between people and agents with a harness. Nothing here starts an agent: its runner asks.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_contract::Dependency;
use factkeep_team::shapes::{HearMessage, TellWork, WriteMessage};
use pollster::block_on;

use crate::Server;
use crate::api::actions::{Did, It, act, act_as};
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
    act(&server, &caller, request, |space, who, ask: WriteMessage| {
        block_on(space.team.write_message(who, &ask))
    })
    .await
}

pub(crate) async fn hear(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Dependency>> {
    act(&server, &caller, request, |space, who, ask: HearMessage| {
        block_on(space.team.hear_message(who, &ask))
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
