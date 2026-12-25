//! Pure rules over facts. Callers read and write; this crate only decides.

mod past;
mod review;
mod spread;
mod staleness;
#[cfg(test)]
mod testing;

pub use past::public_by;
pub use review::{Finding, Reason, review};
pub use staleness::stale;
