//! MCP over HTTP: the tools for facts, and those with which an agent without a shell can do a whole task.
//!
//! There are no sessions. Each request has its key, so nothing is lost when the server starts again, and a key that
//! was ended stops at once.

use std::sync::{Arc, OnceLock};

use axum::Extension;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use factkeep_app::Facts;
use factkeep_contract::{Author, Clock, Key, Review, StoreError};
use factkeep_mcp::{Tools, Writes, instructions, only_a_person, reads_all};
use factkeep_team::shapes::Role;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ErrorData, Implementation,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::{ServerHandler, service};
use serde_json::Value;

use crate::caller::Caller;
use crate::refused::Refused;
use crate::routes::few;
use crate::workspace::{Guarded, is_within, not_yours};
use crate::{Server, body, listing, tools};

const TEAM: &str = " You also work in a team. `inbox` shows the tasks for you, `claim` takes one and gives you what it \
                    needs, and `push` gives back what you made. Do what your instructions and the goal of a claimed task say. What you \
                    write is a proposal until a person accepts it.";

/// Everything that `/mcp` needs. The SDK reads and writes the messages.
pub(crate) type Service = StreamableHttpService<Handler, NeverSessionManager>;

pub(crate) async fn handle(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Result<Response, Refused> {
    let (mut parts, body) = request.into_parts();
    // Read here, so that the limits for size and time are the same as everywhere.
    let body = body::whole(body, body::MOST_JSON).await?;
    parts.extensions.insert(caller);
    let service = server.mcp.get_or_init(|| service(&server)).clone();
    Ok(service.handle(Request::from_parts(parts, Body::from(body))).await.into_response())
}

fn service(server: &Arc<Server>) -> Service {
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_sse_keep_alive(None)
        .with_max_request_body_bytes(body::MOST_JSON)
        // These guard servers without a key. A page that a browser was tricked into has no key to send.
        .disable_allowed_hosts()
        .disable_allowed_origins();
    // The server holds the service, so this must not hold the server.
    let server = Arc::downgrade(server);
    let handler = move || match server.upgrade() {
        Some(server) => Ok(Handler { server }),
        None => Err(std::io::Error::other("the server is stopping")),
    };
    StreamableHttpService::new(handler, Arc::new(NeverSessionManager::default()), config)
}

pub(crate) type Slot = OnceLock<Service>;

pub(crate) struct Handler {
    server: Arc<Server>,
}

fn caller(context: &RequestContext<service::RoleServer>) -> Result<Caller, ErrorData> {
    let parts = context.extensions.get::<Parts>();
    let caller = parts.and_then(|parts| parts.extensions.get::<Caller>()).cloned();
    caller.ok_or_else(|| ErrorData::internal_error("nobody asked", None))
}

/// The tools for the facts, over the store that knows what this caller may write.
fn facts(clock: &Clock, caller: &Caller) -> Tools<Guarded> {
    let writes = match caller.who.role {
        Role::Read => Writes::Nothing,
        Role::Work => Writes::Proposals,
        Role::Approve | Role::Manage => Writes::All,
    };
    let facts = || Facts::new(caller.store(), clock.clone());
    let (asked, theirs) = (caller.clone(), facts());
    Tools::new(facts(), writes, Author::default())
        .beside(tools::names(caller.who.role))
        .finding(move |search, limit| listing::find_facts(&asked, &theirs, search, limit))
}

/// What is wrong with our storage goes into the log, not to the agent.
fn ours(refusal: String) -> String {
    let said: Value = serde_json::from_str(&refusal).unwrap_or_default();
    match said["code"].as_str() {
        Some("storage" | "address" | "project") => {
            Refused::broken(said["message"].as_str().unwrap_or_default()).json()
        }
        _ => refusal,
    }
}

impl ServerHandler for Handler {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("factkeep", env!("CARGO_PKG_VERSION")))
            .with_instructions(instructions(factkeep_app::View::Latest) + TEAM)
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let caller = caller(&context)?;
        let mut all = tools::list(caller.who.role);
        all.extend(facts(self.server.clock(), &caller).list().into_iter().map(|mut tool| {
            if tool.name == "write" && caller.who.role >= Role::Work {
                let own = tool.description.as_deref().unwrap_or_default();
                tool.description = Some(format!("{own} For a task you hold, use `push`.").into());
            }
            tool
        }));
        Ok(ListToolsResult::with_all_items(all))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let caller = caller(&context)?;
        let (name, given) = (request.name.to_string(), request.arguments.unwrap_or_default());
        let done = if tools::is_one(&name, caller.who.role) {
            tools::call(&self.server, &caller, &name, given)
                .await
                .map_err(|refused| refused.helped(&name).json())
        } else {
            let (tool, asked) = (name.clone(), caller.clone());
            let clock = self.server.clock().clone();
            let call = move |caller: &Caller| {
                if let Some(Value::Array(changes)) = given.get("changes") {
                    few(changes.len())?;
                    // The tool itself would call these keys wrong. Here they are somebody's, as on every other way in.
                    let mut keys = changes.iter().filter_map(|change| change["key"].as_str());
                    if let Some(key) = keys.find(|key| is_within(key, "sys")) {
                        let decides = Key::parse(key).ok().and_then(|key| Review::decides(&key));
                        let why = decides.map_or_else(|| not_yours(key), |about| only_a_person(&about));
                        return Err(StoreError::NotAllowed(why).into());
                    }
                }
                Ok(facts(&clock, caller).call(&tool, given))
            };
            let done = if name == "find" {
                asked.search(&self.server, call).await
            } else if reads_all(&name) {
                asked.read_all(&self.server, call).await
            } else {
                asked.run(&self.server, call).await
            };
            match done {
                Ok(Some(done)) => done.map_err(ours),
                Ok(None) => {
                    let help = format!("there is no tool `{name}` for your key: list the tools");
                    return Err(ErrorData::invalid_params(help, None));
                }
                Err(refused) => Err(refused.json()),
            }
        };
        Ok(match done {
            Ok(answer) => CallToolResult::success(vec![ContentBlock::text(answer)]),
            Err(refusal) => CallToolResult::error(vec![ContentBlock::text(refusal)]),
        }
        .into())
    }
}
