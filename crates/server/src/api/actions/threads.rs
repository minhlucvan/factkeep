//! The actions of a thread on a page.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_contract::Act;
use factkeep_team::shapes::{BeginThread, Judge, ReplyInThread, SaidInThread, Thread, TurnThread};
use pollster::block_on;

use crate::api::actions::{Did, act_as};
use crate::api::reads::named::to_change;
use crate::caller::Caller;
use crate::routes::Answered;
use crate::{Server, app};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn begin(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<SaidInThread>> {
    act_as(&server, &caller, request, |caller, ask: BeginThread| {
        let key = to_change(caller, ask.id.as_ref(), ask.key.as_ref())?;
        let judge = Judge {
            key: key.clone(),
            saw: ask.saw,
            act: Act::Comment,
            text: ask.text.clone(),
            at: ask.at.clone(),
            unmoved: Vec::new(),
            place: None,
            leave: false,
        };
        app::as_it_was_shown(caller, ask.shown.as_deref(), judge)?;
        let ask = BeginThread { id: None, key: Some(key), ..ask };
        Ok(block_on(caller.workspace.team.begin_thread(&caller.who, &ask))?)
    })
    .await
}

pub(crate) async fn reply(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<SaidInThread>> {
    act_as(&server, &caller, request, |caller, ask: ReplyInThread| {
        Ok(block_on(caller.workspace.team.reply_in_thread(&caller.who, &ask))?)
    })
    .await
}

pub(crate) async fn resolve(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Thread>> {
    act_as(&server, &caller, request, |caller, ask: TurnThread| {
        Ok(block_on(caller.workspace.team.resolve_thread(&caller.who, &ask))?)
    })
    .await
}

pub(crate) async fn open_again(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Thread>> {
    act_as(&server, &caller, request, |caller, ask: TurnThread| {
        Ok(block_on(caller.workspace.team.open_thread_again(&caller.who, &ask))?)
    })
    .await
}
