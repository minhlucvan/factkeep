//! Pure rules over facts. Callers read and write; this crate only decides.

mod artifact;
mod past;
mod plain;
mod review;
mod scopes;
mod spread;
mod staleness;
mod surface;
mod tasks;
#[cfg(test)]
mod testing;

pub use artifact::{
    Approval, Block, Chart, Found, Grid, Mark, Problem, Shape, Spot, Stand, Standing, Style, approval,
    blocks, find, left_out, number, problems, standing, weight,
};
pub use past::{public_by, versions_public_by};
pub use plain::{cell, markdown, visible, visible_json};
pub use review::{Finding, Reason, review};
pub use scopes::{HOW_WE_WORK, applied, outside, pages};
pub use staleness::stale;
pub use surface::{Rendered, Surface, render};
pub use tasks::{
    Brake, LONGEST_CLAIM, MOST_ASKED, MOST_DEPTH, MOST_TRIES, Turn, brake, circle, holds, inputs, turn,
};
