//! Pure rules over facts. Callers read and write; this crate only decides.

mod artifact;
mod past;
mod review;
mod spread;
mod staleness;
mod tasks;
#[cfg(test)]
mod testing;

pub use artifact::{
    Block, Chart, Found, Grid, Mark, Problem, Shape, Spot, Stand, Standing, Style, blocks, find, left_out,
    number, problems, standing, weight,
};
pub use past::public_by;
pub use review::{Finding, Reason, review};
pub use staleness::stale;
pub use tasks::{Brake, MOST_ASKED, MOST_DEPTH, MOST_TRIES, Turn, brake, circle, inputs, turn};
