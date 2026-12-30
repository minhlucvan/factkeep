//! What follows from the pages of a workspace, to find it faster than by reading them. The store stays the truth.

mod derive;
mod file;
mod files;
mod follow;
mod lines;
#[cfg(test)]
mod same;
mod says;
mod search;
mod take;
mod ties;
mod words;

pub(crate) use derive::Derived;
pub(crate) use file::Index;
pub(crate) use files::{FileWords, Place, ReadFiles};
pub(crate) use follow::{Behind, Bell, Follower};
pub(crate) use lines::{Known, Line};
pub(crate) use says::found;
pub(crate) use search::{Found, Rank, line_with};
pub(crate) use ties::{Ties, Value, writer};
pub(crate) use words::{Asked, cut as cut_words};
