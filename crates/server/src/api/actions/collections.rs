//! The actions of a collection.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_team::shapes::{ChangeCollection, ChangedCollection};

use crate::api::actions::{Did, act_as};
use crate::caller::Caller;
use crate::routes::Answered;
use crate::{Server, properties};

pub(crate) async fn change(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Did<ChangedCollection>> {
    act_as(&server, &caller, request, |caller, ask: ChangeCollection| properties::change(caller, &ask)).await
}
