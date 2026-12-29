//! The actions of a brief.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_team::Error;
use factkeep_team::shapes::{AskBrief, BriefShown, ChangeBrief, DropBrief, SuggestPages, WriteBrief};
use pollster::block_on;
use serde::de::DeserializeOwned;

use crate::Server;
use crate::api::actions::{Did, act_as};
use crate::caller::Caller;
use crate::members;
use crate::routes::Answered;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// Does it, and says when the agent was heard from.
async fn done<A: DeserializeOwned + Send + 'static>(
    server: Arc<Server>,
    caller: &Caller,
    request: Request,
    work: impl FnOnce(&Caller, &A) -> Result<BriefShown, Error> + Send + 'static,
) -> Answered<Did<BriefShown>> {
    let own = Arc::clone(&server);
    act_as(&server, caller, request, move |caller, ask: A| {
        members::heard_of(&own, caller, work(caller, &ask)?)
    })
    .await
}

pub(crate) async fn ask(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<BriefShown>> {
    done(server, &caller, request, |caller, ask: &AskBrief| {
        if let Some(place) = ask.place.as_ref().filter(|place| !caller.may_see(place)) {
            return Err(Error::NotFound(place.clone()));
        }
        block_on(caller.workspace.team.ask_brief(&caller.who, ask))
    })
    .await
}

pub(crate) async fn suggest(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<BriefShown>> {
    done(server, &caller, request, |caller, ask: &SuggestPages| {
        block_on(caller.workspace.team.suggest_pages(&caller.who, ask))
    })
    .await
}

pub(crate) async fn change(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<BriefShown>> {
    done(server, &caller, request, |caller, ask: &ChangeBrief| {
        block_on(caller.workspace.team.change_brief(&caller.who, ask))
    })
    .await
}

pub(crate) async fn write(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<BriefShown>> {
    done(server, &caller, request, |caller, ask: &WriteBrief| {
        block_on(caller.workspace.team.write_brief(&caller.who, ask))
    })
    .await
}

pub(crate) async fn drop(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<BriefShown>> {
    done(server, &caller, request, |caller, ask: &DropBrief| {
        block_on(caller.workspace.team.drop_brief(&caller.who, ask))
    })
    .await
}
