//! The actions of a page.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_team::shapes::SeenAsk;
use schemars::JsonSchema;
use serde::Serialize;

use crate::api::actions::{Did, act_as};
use crate::caller::Caller;
use crate::routes::Answered;
use crate::{Server, day};

/// Nothing more to say.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Seen {}

/// It is kept for this person alone and is no fact, so it makes no commit.
pub(crate) async fn seen(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Did<Seen>> {
    let own = Arc::clone(&server);
    let work = move |caller: &Caller, ask: SeenAsk| day::see(&own, caller, &ask).map(|()| Seen {});
    act_as(&server, &caller, request, work).await
}
