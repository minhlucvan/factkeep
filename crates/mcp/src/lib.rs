//! The Factkeep tools for agents, over the Model Context Protocol.
//!
//! [`tools`] says what an agent can call, [`calls`] does it, [`shown`] keeps the answers short, and [`server`]
//! carries the messages. Nothing here prints to standard output: it belongs to the protocol.

mod calls;
mod server;
mod shown;
mod tools;

use factkeep_app::{Error, Facts, View};
use factkeep_contract::Author;

/// Serves the facts over standard input and output until the client closes the connection.
///
/// The view is fixed here, once. In a past view no tool writes, and nothing can reach a later fact. Days in a
/// call are `utc_offset` minutes ahead of UTC. If the author has no agent, each write takes the name
/// that its client gives itself.
pub fn serve(facts: &Facts, view: View, utc_offset: i32, author: Author) -> Result<(), Error> {
    server::run(calls::Calls::new(facts.at(view)?, view, utc_offset, author))
}
