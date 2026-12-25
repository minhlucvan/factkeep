//! Pure rules over facts. Callers read and write; this crate only decides.

mod past;
mod review;
mod spread;
mod staleness;
#[cfg(test)]
mod testing;
mod work;

pub use past::public_by;
pub use review::{Finding, Reason, review};
pub use staleness::stale;
pub use work::{
    Block, Chart, Found, Grid, Mark, Problem, Shape, Spot, Stand, Standing, Style, blocks, find, left_out,
    number, problems, standing, weight,
};
