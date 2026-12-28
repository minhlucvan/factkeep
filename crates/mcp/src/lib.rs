//! The Factkeep tools for agents, over the Model Context Protocol.
//!
//! [`tools`] says what an agent can call, [`calls`] does it, [`shown`] keeps the answers short, and [`server`]
//! carries the messages. Nothing here prints to standard output: it belongs to the protocol.

mod calls;
mod manual;
mod server;
mod shown;
mod takes;
mod tools;

use factkeep_app::{Error, Facts, Found, Search, View};
use factkeep_contract::{Author, Store};
use pollster::block_on;
use rmcp::model::{JsonObject, Tool};

pub use calls::{Writes, nested, only_a_person};
pub use manual::help;
pub use takes::{given, takes};
pub use tools::instructions;

/// Serves the facts over standard input and output until the client closes the connection.
///
/// The view is fixed here, once. In a past view no tool writes, and nothing can reach a later fact. Days in a
/// call are `utc_offset` minutes ahead of UTC. If the author has no agent, each write takes the name
/// that its client gives itself. `proved` says that the store lets nobody decide under a name that is not theirs, as a
/// server does.
pub fn serve(facts: &Facts, view: View, utc_offset: i32, author: Author, proved: bool) -> Result<(), Error> {
    let (seen, notes) = (facts.at(view)?, facts.at(view)?);
    let problems =
        Box::new(move || Ok([notes.problems()?.unwrap_or_default(), block_on(notes.behind())?].concat()));
    server::run(calls::Calls::new(seen, view, Writes::All, utc_offset, author, proved, problems))
}

/// Whether a tool with this name can read every fact for its answer, so that a server can bound how many do so at once.
pub fn reads_all(tool: &str) -> bool {
    tools::Name::of(Writes::All).any(|name| name.as_str() == tool && name.reads_all())
}

/// The tools for the latest facts, for a server that carries the messages itself. It must prove who decides. Days are
/// in UTC.
pub struct Tools<S>(calls::Calls<S>);

impl<S: Store> Tools<S> {
    /// The tools for someone who may write this much. The facts already name their author.
    pub fn new(facts: Facts<S>, writes: Writes, author: Author) -> Self {
        // Only a vault has notes, and no server has a vault.
        let problems = Box::new(|| Ok(Vec::new()));
        Self(calls::Calls::new(facts, View::Latest, writes, 0, author, true, problems))
    }

    /// Asks this first when an agent finds. If it gives nothing, every fact is read as before. Whatever it gives must be
    /// what [`Facts::find`] would say.
    #[must_use]
    pub fn finding(mut self, find: impl Fn(&Search, usize) -> Option<Found> + Send + Sync + 'static) -> Self {
        self.0.finder = Some(Box::new(find));
        self
    }

    /// Says which other tools this caller has, so that the manual leaves out what they cannot use.
    #[must_use]
    pub fn beside(mut self, others: Vec<&'static str>) -> Self {
        self.0.beside = others;
        self
    }

    /// What this caller may use.
    pub fn list(&self) -> Vec<Tool> {
        tools::Name::of(self.0.writes).map(tools::Name::tool).collect()
    }

    /// Calls a tool, which may block. `None` means that this caller has no such tool. Both the answer and the
    /// refusal are JSON.
    pub fn call(&self, tool: &str, given: JsonObject) -> Option<Result<String, String>> {
        let tool = tools::Name::of(self.0.writes).find(|name| name.as_str() == tool)?;
        Some(self.0.call(tool, given, None))
    }
}
