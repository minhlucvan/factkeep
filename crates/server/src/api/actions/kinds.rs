//! The actions of kinds of pages.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_team::shapes::{
    ApproveRule, BeginPage, ChangeKind, ChangedKind, MakeKind, PageAt, PutBackSet, PutSetBack, TakeSet,
    TookSet,
};

use crate::Server;
use crate::api::actions::{Did, act_as};
use crate::caller::Caller;
use crate::kinds::changing;
use crate::routes::Answered;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn make(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<ChangedKind>> {
    act_as(&server, &caller, request, |caller, ask: MakeKind| changing::make(caller, &ask)).await
}

pub(crate) async fn change(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<ChangedKind>> {
    act_as(&server, &caller, request, |caller, ask: ChangeKind| changing::change(caller, &ask)).await
}

pub(crate) async fn approve_rule(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<ChangedKind>> {
    act_as(&server, &caller, request, |caller, ask: ApproveRule| changing::approve_rule(caller, &ask)).await
}

pub(crate) async fn approve_check(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<ChangedKind>> {
    act_as(&server, &caller, request, |caller, ask: ApproveRule| changing::approve_check(caller, &ask)).await
}

pub(crate) async fn take_set(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<TookSet>> {
    act_as(&server, &caller, request, |caller, ask: TakeSet| changing::take_set(caller, &ask)).await
}

pub(crate) async fn put_back(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<PutSetBack>> {
    act_as(&server, &caller, request, |caller, ask: PutBackSet| changing::put_back(caller, &ask)).await
}

pub(crate) async fn begin(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<PageAt>> {
    act_as(&server, &caller, request, |caller, ask: BeginPage| changing::begin(caller, &ask)).await
}
