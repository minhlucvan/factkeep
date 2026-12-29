//! What the change of one kind of file hands back, before it is packed and read again.

use std::collections::BTreeMap;

use crate::{ChangedPlace, Piece};

#[derive(Default)]
pub struct Done {
    /// The new texts of parts, by name.
    pub texts: BTreeMap<String, String>,
    pub places: Vec<ChangedPlace>,
    pub results_removed: usize,
    pub notes: Vec<String>,
    /// What the text must read now.
    pub expected: Vec<Piece>,
}
