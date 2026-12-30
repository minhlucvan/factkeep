//! Keeps a folder of a person and the pages of a space in step, in both directions.
//!
//! What may leave the folder and what may come back is decided in `factkeep-core`. This crate reads and writes the
//! files, and it trusts neither side: a page can come from anyone who may write in the space.

mod begin;
mod disk;
mod error;
mod ignored;
mod index;
mod judging;
mod looked;
mod moving;
mod page;
mod round;
mod rule;
mod send;

pub use begin::{Look, look, root_of, state_of, suggest};
pub use error::Error;
pub use page::Files;
pub use round::{How, Place, Round, Waits, round};
pub use rule::{Approved, approved, rule_key};
