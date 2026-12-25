//! Pure rules over facts. Callers read and write; this crate only decides.

mod staleness;

pub use staleness::stale;
