//! Renaming the space and the person at the keyboard.
//!
//! A rename changes only what people call them: a key keeps its id, so a signed-in browser and a program go on, and a
//! fact that was written keeps the author name that stood on it.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::Server;
use crate::api::actions::{Did, It, act_as};
use crate::caller::Caller;
use crate::keys::{Change, Renamed};
use crate::refused::Refused;
use crate::routes::Answered;
use crate::space::{person as person_key, title as space_title};

/// A new name for the space, or for the person who asks.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewName {
    /// What people call it, such as Larkmoor Seeds.
    name: String,
}

/// Changes what people call the space. Only a key that may manage does, and the title obeys the rule of the first one.
pub(crate) async fn space(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Did<It>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: NewName| {
        let title = space_title(&ask.name).map_err(Refused::invalid)?;
        match own.folder.keys().rename_space(&caller.key, &title)? {
            Change::Done => Ok(It {}),
            _ => Err(Refused::new(
                StatusCode::FORBIDDEN,
                "forbidden",
                "you do not look after this space any more: ask a person who does",
            )),
        }
    })
    .await
}

/// Changes what others see as the name of whoever asks. Only their own key does: an agent or the login of a computer
/// has their name, and is not them.
pub(crate) async fn person(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Did<It>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: NewName| {
        if !caller.key.is_own() {
            return Err(Refused::new(
                StatusCode::FORBIDDEN,
                "forbidden",
                "only the person whose name it is changes it: do it in the app, or with your own key in `FACTKEEP_KEY`",
            ));
        }
        let name = person_key(&ask.name).map_err(Refused::invalid)?;
        match own.folder.keys().rename_person(&caller.key, &name)? {
            Renamed::Done => Ok(It {}),
            Renamed::Lost => Err(Refused::no_key()),
            Renamed::Taken => Err(Refused::new(
                StatusCode::CONFLICT,
                "taken",
                format!("`{name}` is already the name of somebody else here: choose another name"),
            )),
        }
    })
    .await
}
