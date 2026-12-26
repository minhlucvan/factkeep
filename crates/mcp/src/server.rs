//! Carries messages between the client and the tools.

use std::sync::Arc;
use std::time::Duration;

use factkeep_app::Error;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ErrorData, Implementation,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::{RequestContext, RoleServer, ServerInitializeError};
use rmcp::{ServerHandler, ServiceExt};
use tokio::sync::Semaphore;

use crate::calls::Calls;
use crate::tools::{Name, instructions, named};

/// How many calls may use the store at once. More wait their turn.
const AT_ONCE: usize = 8;
/// How long calls that still run may take to finish after the client has gone.
const PATIENCE: Duration = Duration::from_secs(5);

struct Server {
    calls: Arc<Calls>,
    turns: Arc<Semaphore>,
}

impl Server {
    fn names(&self) -> String {
        Name::of(self.calls.writes).map(|name| format!("`{}`", name.as_str())).collect::<Vec<_>>().join(", ")
    }
}

impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("factkeep", env!("CARGO_PKG_VERSION")))
            .with_instructions(instructions(self.calls.view))
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        Name::of(self.calls.writes).find(|tool| tool.as_str() == name).map(Name::tool)
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(Name::of(self.calls.writes).map(Name::tool).collect()))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let Some(tool) = Name::of(self.calls.writes).find(|tool| tool.as_str() == request.name) else {
            let read_only =
                if self.calls.view == factkeep_app::View::Latest { "" } else { "This view is read-only. " };
            let help = format!("there is no tool `{}`. {read_only}Use one of {}", request.name, self.names());
            return Err(ErrorData::invalid_params(help, None));
        };
        let calls = Arc::clone(&self.calls);
        // Newer clients say who they are with each call, older ones once.
        let client = context.client_info().map(|client| client.name);
        // Waiting here takes no thread, so there is always one to read and one to answer.
        let turn = Arc::clone(&self.turns).acquire_owned().await;
        let done = tokio::task::spawn_blocking(move || {
            let _turn = turn;
            // A call that was cancelled while it waited must not start.
            (!context.ct.is_cancelled())
                .then(|| calls.call(tool, request.arguments.unwrap_or_default(), client))
        });
        let result = match done.await {
            Ok(Some(Ok(answer))) => CallToolResult::success(vec![ContentBlock::text(answer)]),
            Ok(Some(Err(refusal))) => CallToolResult::error(vec![ContentBlock::text(refusal)]),
            Ok(None) => return Err(ErrorData::internal_error("the call was cancelled", None)),
            Err(crash) => {
                eprintln!("factkeep: `{}` crashed: {crash}", tool.as_str());
                let help = "the tool crashed: use `find` to see what is stored before you try again";
                return Err(ErrorData::internal_error(help, None));
            }
        };
        Ok(result.into())
    }
}

pub(crate) fn run(calls: Calls) -> Result<(), Error> {
    let failed = |problem: String| Error::Invalid(format!("the server cannot run: {problem}"));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        // Reading and writing the two streams also takes a thread each.
        .max_blocking_threads(AT_ONCE + 2)
        .build()
        .map_err(|error| failed(error.to_string()))?;
    eprintln!("factkeep: serving the facts over MCP, view: {}", named(calls.view));
    let server = Server { calls: Arc::new(calls), turns: Arc::new(Semaphore::new(AT_ONCE)) };
    let done = runtime.block_on(async {
        match server.serve(rmcp::transport::stdio()).await {
            Ok(running) => running.waiting().await.map(|_| ()).map_err(|error| failed(error.to_string())),
            // The client left before it asked anything.
            Err(ServerInitializeError::ConnectionClosed(_)) => Ok(()),
            Err(error) => Err(failed(error.to_string())),
        }
    });
    runtime.shutdown_timeout(PATIENCE);
    done
}
