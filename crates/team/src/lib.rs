//! How a team of agents works together over one store: they ask for tasks, claim them, and push what they made.
//!
//! [`shapes`] holds what every way in shares: the server, the MCP tools, the command line and the web app.
//! [`Team`] does the work, and checks what each [`shapes::Who`] may do.

mod arriving;
mod artifact;
mod asking;
mod briefing;
mod by_hand;
mod canvas;
mod claiming;
mod control;
mod correcting;
mod day;
mod differing;
mod editing;
mod error;
pub mod files;
mod folders;
mod following;
mod hand_ins;
mod handing;
mod harness;
mod index;
mod journal;
mod leaving;
mod mandates;
mod members;
mod messaging;
mod moving;
mod names;
mod opening;
mod placing;
mod planning;
mod playbooks;
mod plugins;
mod pushing;
mod querying;
mod returning;
mod reviewing;
mod ruling;
pub mod shapes;
mod standing;
mod steps;
mod suggesting;
mod taking_back;
mod talking;
mod team;
mod tips;
mod today;
mod triggering;
mod trying_space;
mod under;
mod viewing;
pub mod workspace;
mod writing;

pub use arriving::{NotTaken, announced};
pub use error::{Error, Moved, Report};
pub use factkeep_core::{
    MOST_PER_DAY, Power, Someone, Used, answer_problem, day_of, host_problem, is_asked_for, may_reach,
    most_tokens, needs_yes, power_of,
};
pub use folders::is_looked_at;
pub use handing::results_below;
pub use mandates::{MandateFiles, Unread, mandate_from, name_in_words, read_mandate};
pub use members::is_quiet;
pub use planning::JobWants;
pub use querying::{bundle_from, bundle_name, fingerprint, folder_of, read_bundle};
pub use reviewing::{approved_version, is_approved};
pub use suggesting::WaitingValue;
pub use team::Team;
pub use today::own_today;
pub use trying_space::{SpaceTried, TryAs, TryRefused, TrySpace, WouldAsk, try_space};
pub use under::answer_in_words;
