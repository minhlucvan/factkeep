//! Rules for artifacts: what they show, where a place is, and where they stand.

mod blocks;
mod changed;
mod chart;
mod places;
mod standing;
mod unshown;

pub(crate) use blocks::parser;
pub use blocks::{Block, Grid, Mark, Shape, Style, blocks, has_fields_above};
pub use changed::{PageChange, page_changes};
pub use chart::{Chart, number};
pub use places::{Found, Problem, Spot, find, problems};
pub use standing::{
    Approval, Stand, Standing, about, approval, artifacts, by_a_person, is_all_their_own, standing,
    that_stand, verdicts,
};
pub(crate) use standing::{counts, kept};
pub use unshown::{left_out, left_out_but, weight};
