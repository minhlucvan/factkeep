//! How a computer and an agent log in. A person's own key makes both, and what is made here never decides anything.

use std::sync::Arc;

use axum::Extension;
use axum::Router;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::routing::post;
use factkeep_contract::{Artifact, At, Author, Key};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::caller::Caller;
use crate::keys::{MOST_NAMES, Naming};
use crate::refused::Refused;
use crate::routes::{Json, may_write};
use crate::{Server, body};

type Made = Result<Json<Value>, Refused>;

/// These need a key like every other route.
pub(crate) fn router() -> Router<Arc<Server>> {
    Router::new().route("/v1/login/computer", post(computer)).route("/v1/login/agent", post(agent))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NothingToChoose {}

/// Swaps the own key of a person for the login of one computer.
async fn computer(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Made {
    let NothingToChoose {} = body::json(request.into_body()).await?;
    if !caller.key.is_own() {
        let help = "only a person's own key gives the login of a computer: log in again with that key";
        return Err(forbidden(help));
    }
    let keys = Arc::clone(&server);
    let made = caller.run(&server, move |caller| Ok(keys.folder.keys().add_computer(&caller.key)?)).await?;
    let (line, secret) = made.ok_or_else(Refused::no_key)?;
    Ok(Json(json!({"key": line, "secret": secret})))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AgentAsk {
    #[serde(rename = "as")]
    name: Key,
}

/// Gives an agent a key of its own, because a person who may work vouches for it.
async fn agent(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Made {
    let AgentAsk { name } = body::json(request.into_body()).await?;
    if caller.key.is_agent() {
        let help =
            "an agent cannot log in as another agent: that needs the login of a person on this computer";
        return Err(forbidden(help));
    }
    may_write(&caller.who)?;
    if !name.as_str().starts_with("agents/") {
        let help = format!("`{name}` is not the name of an agent: use one such as agents/researcher");
        return Err(Refused::invalid(help));
    }
    let keys = Arc::clone(&server);
    let look = move |caller: &Caller| give(&keys, caller, &name);
    Ok(Json(caller.run(&server, look).await?))
}

fn give(server: &Server, caller: &Caller, name: &Key) -> Result<Value, Refused> {
    let (keys, workspace) = (server.folder.keys(), &caller.key.workspace);
    // Once a name had a key, only the keys say whose it is.
    let others = keys.owner(workspace, name)?.is_none() && is_instructed_by_others(server, caller, name)?;
    match keys.add_agent(&caller.key, name, others)? {
        Naming::Given(line, secret) => Ok(json!({"key": line, "secret": secret})),
        Naming::Taken => Err(Refused::new(
            StatusCode::CONFLICT,
            "taken",
            format!(
                "`{name}` is not yours: choose another name. A person who may manage can take it with their own key"
            ),
        )),
        Naming::TooMany => Err(Refused::invalid(format!(
            "you own {MOST_NAMES} names of agents, and that is the most: log in as one of them. Many programs can \
             share a name"
        ))),
        Naming::Ended => Err(Refused::no_key()),
    }
}

/// Whether anyone but this person and their own agents wrote a version of the instructions under this name.
fn is_instructed_by_others(server: &Server, caller: &Caller, name: &Key) -> Result<bool, Refused> {
    let person = &caller.key.name;
    let is_theirs = |by: &Author| match (&by.agent, &by.person) {
        (None, Some(name)) => Ok(name == person.as_str()),
        (Some(agent), None) => {
            let Ok(agent) = Key::parse(agent) else { return Ok(false) };
            Ok(server.folder.keys().owner(&caller.key.workspace, &agent)?.flatten().as_ref() == Some(person))
        }
        _ => Ok::<_, Refused>(false),
    };
    for version in caller.store().read_history(std::slice::from_ref(name), At::Latest)?.iter().flatten() {
        if Artifact::read(&version.fact).is_some() && !is_theirs(&version.by)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn forbidden(help: &str) -> Refused {
    Refused::new(StatusCode::FORBIDDEN, "forbidden", help)
}
