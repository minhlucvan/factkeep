//! The reads of Access: the vault, the models, one agent's access and the launch preview.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, State};

use super::asked::asked;
use crate::Server;
use crate::access::{
    self, AgentAccessQuery, AgentAccessView, LaunchAsk, LaunchPreview, ModelsView, VaultView,
};
use crate::caller::Caller;
use crate::routes::{Answered, Json, Nothing};

/// GET /v1/vault.
pub(crate) async fn vault(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    RawQuery(query): RawQuery,
) -> Answered<VaultView> {
    let Nothing {} = asked(query.as_deref().unwrap_or_default())?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| access::vault_view(&own, caller)).await?))
}

/// GET /v1/models.
pub(crate) async fn models(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    RawQuery(query): RawQuery,
) -> Answered<ModelsView> {
    let Nothing {} = asked(query.as_deref().unwrap_or_default())?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| access::models_view(&own, caller)).await?))
}

/// GET /v1/agent/access: one agent's model, grants and hosts, with no value.
pub(crate) async fn agent_access(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    RawQuery(query): RawQuery,
) -> Answered<AgentAccessView> {
    let ask: AgentAccessQuery = asked(query.as_deref().unwrap_or_default())?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| access::agent_access_view(&own, caller, &ask.agent)).await?))
}

/// GET /v1/launch: the names of the environment and the command, never a value.
pub(crate) async fn launch(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    RawQuery(query): RawQuery,
) -> Answered<LaunchPreview> {
    let ask: LaunchAsk = asked(query.as_deref().unwrap_or_default())?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| access::launch_preview(&own, caller, &ask)).await?))
}
