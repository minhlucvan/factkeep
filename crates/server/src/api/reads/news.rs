//! The news by asking, for whoever cannot keep a line open.

use std::sync::Arc;

use axum::extract::{Request, State};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::api::unknown;
use crate::news::{Event, line};
use crate::routes::{Answered, Json};
use crate::{Server, caller};

/// After which mark to tell what changed.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewsAsk {
    /// The `mark` of the answer before, or the last `id` of the line. Without it, the news begin now.
    from: Option<String>,
    /// Wait so many seconds for news, at most 60. Without it, answer at once.
    #[serde(default)]
    wait: u64,
}

/// What a listener is told.
#[derive(JsonSchema, Serialize)]
pub(crate) struct NewsTold {
    /// The same as on the line, and none if nothing happened.
    events: Vec<Event>,
    /// Ask on from here.
    mark: String,
}

pub(crate) async fn news(State(server): State<Arc<Server>>, request: Request) -> Answered<NewsTold> {
    let (parts, body) = request.into_parts();
    // Whoever has no login is refused before anything of the question is read.
    let who = caller::listening(&server, &parts).await?;
    let NewsAsk { from, wait } = unknown::content(body).await?;
    let (events, mark) = line::wait(&server, who, from.as_deref(), wait).await?;
    Ok(Json(NewsTold { events, mark }))
}
