//! The shapes and the store trait that every Factkeep crate shares.
//!
//! This crate is the contract. Other crates and documents point here and never restate it.
//! It performs no input or output.

mod author;
mod fact;
mod key;
mod reserved;
mod store;
mod task;
mod time;
mod work;

pub use serde_json::Value;

pub use author::{Author, MAX_NAME};
pub use fact::{Dependency, Evidence, Fact, Kind, Period, Record, Status, Version};
pub use key::{InvalidKey, Key};
pub use reserved::check_move;
pub use store::{At, CommitId, Committed, Expected, MAX_NESTING, Page, Store, StoreError, Unreadable, Write};
pub use task::{Claim, Input, Lock, State, Task};
pub use time::{Clock, InvalidTime, Timestamp};
pub use work::{Act, Body, Bytes, Cite, File, InvalidShape, Place, Review, Table, Work};
