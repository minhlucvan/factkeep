//! Rules for artifacts: what they show, where a place is, and where they stand.

mod blocks;
mod chart;
mod places;
mod standing;
mod unshown;

pub(crate) use blocks::parser;
pub use blocks::{Block, Grid, Mark, Shape, Style, blocks};
pub use chart::{Chart, number};
pub use places::{Found, Problem, Spot, find, problems};
pub use standing::{
    Approval, Stand, Standing, approval, artifacts, by_a_person, is_all_their_own, standing, verdicts,
};
pub(crate) use standing::{about, counts, kept};
pub use unshown::{left_out, weight};
