//! The actions about people, agents and their keys, about who comes in, and about what a person keeps at hand.
//!
//! What gives a new key says its secret in the answer, and nowhere else.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_team::shapes::{
    AgentLine, FolderRound, KeepAtHand, PutAside, SetMember, TakeForDay, WasPutAside, WasTakenForDay,
};

use crate::Server;
use crate::api::actions::{Did, It, act_as};
use crate::api::reads::named::{named_or_today, no_page, unmoved};
use crate::app::{self, EndKey, EndedKey, MadeKey, NewKey, NewRole};
use crate::caller::Caller;
use crate::day;
use crate::favourites::{self, Keep};
use crate::in_step;
use crate::join::{self, AtTheDoor, Typed};
use crate::login::{self, AgentAsk, ComputerAsk, EndLogin, EndedLogins, NewLogin};
use crate::members;
use crate::routes::Answered;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn add_key(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<MadeKey>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: NewKey| app::add_key(&own, caller, &ask)).await
}

pub(crate) async fn end_key(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<EndedKey>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: EndKey| app::end_key(&own, caller, &ask)).await
}

pub(crate) async fn set_role(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<NewRole>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: NewRole| app::set_role(&own, caller, &ask)).await
}

pub(crate) async fn place(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<AgentLine>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: SetMember| members::placed(&own, caller, &ask)).await
}

pub(crate) async fn round_ended(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<It>> {
    let own = Arc::clone(&server);
    let tell = move |caller: &Caller, ask: FolderRound| in_step::tell(&own, caller, &ask).map(|()| It {});
    act_as(&server, &caller, request, tell).await
}

pub(crate) async fn end_login(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<EndedLogins>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: EndLogin| login::end(&own, caller, &ask)).await
}

pub(crate) async fn log_computer_in(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<NewLogin>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: ComputerAsk| login::for_computer(&own, caller, &ask))
        .await
}

pub(crate) async fn log_agent_in(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<NewLogin>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: AgentAsk| login::for_agent(&own, caller, &ask)).await
}

pub(crate) async fn look(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<AtTheDoor>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: Typed| join::look(&own, caller, &ask)).await
}

pub(crate) async fn allow(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<It>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: Typed| join::allow(&own, caller, ask).map(|_| It {}))
        .await
}

pub(crate) async fn refuse(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<It>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: Typed| {
        join::refuse(&own, caller, &ask).map(|_| It {})
    })
    .await
}

pub(crate) async fn keep_at_hand(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<It>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: KeepAtHand| {
        let KeepAtHand { id, key, keep } = ask;
        let key = match key {
            // What moved away or is gone can still be let go, by the address that was kept.
            Some(key) if !keep && id.is_none() => key,
            key => unmoved(named_or_today(caller, id.as_ref(), key.as_ref())?)?,
        };
        let kept = favourites::keep(&own, caller, &Keep { key: key.clone(), keep });
        kept.map(|_| It {}).map_err(|no| if no.is("not_found") { no_page(caller, &key) } else { no })
    })
    .await
}

/// Takes a task of this person for a day.
pub(crate) async fn take_for_day(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<WasTakenForDay>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: TakeForDay| day::take_for_day(&own, caller, &ask))
        .await
}

/// Puts something that waits aside.
pub(crate) async fn later(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<WasPutAside>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: PutAside| day::put_aside(&own, caller, &ask)).await
}
