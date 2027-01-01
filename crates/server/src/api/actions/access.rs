//! The changes of Access and the two doors that give a run or a launch its environment.
//!
//! The actions that take a secret read their body by hand: no message of this file ever repeats a value.

use std::sync::Arc;

use axum::Extension;
use axum::body::Body;
use axum::extract::{Request, State};
use serde_json::{Map, Value};

use crate::Server;
use crate::access::{
    self, AgentProfileAsk, AgentProfileSet, KeyOnly, LaunchPostAsk, ProfileAddAsk, ProfileChangeAsk,
    ProfileRemoveAsk, ResolvedLaunch, ResolvedRun, RouteAddAsk, RouteChangeAsk, RouteRemoveAsk, RunnerAsk,
    VaultAddAsk, VaultRemoveAsk, VaultReplaceAsk,
};
use crate::api::actions::{Did, act_as};
use crate::body;
use crate::caller::Caller;
use crate::refused::Refused;
use crate::routes::Answered;
use crate::routes::Json;

fn commit_of(caller: &Caller) -> factkeep_contract::CommitId {
    caller.workspace.store.last()
}

fn invalid(what: &str) -> Refused {
    Refused::invalid(format!("the request is not right: {what}"))
}

async fn object(body: Body) -> Result<Map<String, Value>, Refused> {
    let value: Value = body::json(body).await.map_err(|_| invalid("send one JSON object"))?;
    value.as_object().cloned().ok_or_else(|| invalid("send one JSON object"))
}

fn only(map: &Map<String, Value>, allowed: &[&str]) -> Result<(), Refused> {
    for name in map.keys() {
        if !allowed.contains(&name.as_str()) {
            return Err(invalid(&format!("this action does not take `{name}`")));
        }
    }
    Ok(())
}

fn text(map: &Map<String, Value>, name: &str, needed: bool) -> Result<Option<String>, Refused> {
    match map.get(name) {
        None | Some(Value::Null) if !needed => Ok(None),
        None | Some(Value::Null) => Err(invalid(&format!("`{name}` is needed"))),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(invalid(&format!("`{name}` must be text"))),
    }
}

fn names(map: &Map<String, Value>, name: &str) -> Result<Option<Vec<String>>, Refused> {
    match map.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(all)) => {
            let mut out = Vec::new();
            for one in all {
                let Some(one) = one.as_str() else {
                    return Err(invalid(&format!("`{name}` must be a list of names")));
                };
                out.push(one.to_owned());
            }
            Ok(Some(out))
        }
        Some(_) => Err(invalid(&format!("`{name}` must be a list of names"))),
    }
}

fn vault_add_ask(map: &Map<String, Value>) -> Result<VaultAddAsk, Refused> {
    only(map, &["kind", "recipe", "name", "value", "hosts", "protocol", "base_url"])?;
    let kind = text(map, "kind", true)?.unwrap_or_default();
    Ok(VaultAddAsk {
        kind,
        recipe: text(map, "recipe", false)?,
        name: text(map, "name", false)?,
        value: text(map, "value", false)?,
        hosts: names(map, "hosts")?,
        protocol: text(map, "protocol", false)?,
        base_url: text(map, "base_url", false)?,
    })
}

fn vault_replace_ask(map: &Map<String, Value>) -> Result<VaultReplaceAsk, Refused> {
    only(map, &["key", "value"])?;
    let key = text(map, "key", true)?.unwrap_or_default();
    let value = text(map, "value", true)?.unwrap_or_default();
    Ok(VaultReplaceAsk { key, value })
}

/// POST /v1/do/vault.add.
pub(crate) async fn vault_add(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Did<KeyOnly>> {
    let ask = vault_add_ask(&object(request.into_body()).await?)?;
    let own = Arc::clone(&server);
    let did = caller.run(&server, move |caller| access::vault_add(&own, caller, &ask)).await?;
    Ok(Json(Did { commit: commit_of(&caller), did }))
}

/// POST /v1/do/vault.replace.
pub(crate) async fn vault_replace(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Did<KeyOnly>> {
    let ask = vault_replace_ask(&object(request.into_body()).await?)?;
    let own = Arc::clone(&server);
    let did = caller.run(&server, move |caller| access::vault_replace(&own, caller, &ask)).await?;
    Ok(Json(Did { commit: commit_of(&caller), did }))
}

/// POST /v1/do/vault.remove.
pub(crate) async fn vault_remove(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Did<KeyOnly>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: VaultRemoveAsk| {
        access::vault_remove(&own, caller, &ask)
    })
    .await
}

/// POST /v1/do/route.add.
pub(crate) async fn route_add(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Did<KeyOnly>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: RouteAddAsk| access::route_add(&own, caller, &ask))
        .await
}

/// POST /v1/do/route.change.
pub(crate) async fn route_change(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Did<KeyOnly>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: RouteChangeAsk| {
        access::route_change(&own, caller, &ask)
    })
    .await
}

/// POST /v1/do/route.remove.
pub(crate) async fn route_remove(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Did<KeyOnly>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: RouteRemoveAsk| {
        access::route_remove(&own, caller, &ask)
    })
    .await
}

/// POST /v1/do/profile.add.
pub(crate) async fn profile_add(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Did<KeyOnly>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: ProfileAddAsk| {
        access::profile_add(&own, caller, &ask)
    })
    .await
}

/// POST /v1/do/profile.change.
pub(crate) async fn profile_change(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Did<KeyOnly>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: ProfileChangeAsk| {
        access::profile_change(&own, caller, &ask)
    })
    .await
}

/// POST /v1/do/profile.remove.
pub(crate) async fn profile_remove(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Did<KeyOnly>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: ProfileRemoveAsk| {
        access::profile_remove(&own, caller, &ask)
    })
    .await
}

/// POST /v1/do/agent.profile.set.
pub(crate) async fn agent_profile_set(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Did<AgentProfileSet>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ask: AgentProfileAsk| {
        access::set_agent_profile(&own, caller, &ask)
    })
    .await
}

/// POST /v1/ask/runner: the run of an agent, with a profile token and never a provider key.
pub(crate) async fn runner(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<ResolvedRun> {
    let origin = access::origin(&server, request.headers());
    let ask: RunnerAsk = body::json(request.into_body()).await?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| access::resolve_runner(&own, caller, &ask, &origin)).await?))
}

/// POST /v1/ask/launch: the environment for a window agent.
pub(crate) async fn launch(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<ResolvedLaunch> {
    let origin = access::origin(&server, request.headers());
    let ask: LaunchPostAsk = body::json(request.into_body()).await?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| access::resolve_launch(&own, caller, &ask, &origin)).await?))
}
