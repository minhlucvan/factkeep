//! How a team of agents works together over one store: they ask for tasks, claim them, and push what they made.
//!
//! [`shapes`] holds what every way in shares: the server, the MCP tools, the command line and the web app.
//! [`Team`] does the work, and checks what each [`shapes::Who`] may do.

mod asking;
mod claiming;
mod error;
mod index;
mod pushing;
mod reviewing;
pub mod shapes;
mod team;
mod writing;

pub use error::{Error, Moved, Report};
pub use team::Team;
