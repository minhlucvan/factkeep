//! The names that belong to Factkeep, so that a later version can use one without taking it from anybody.
//!
//! A value that is an object with one single name starting with `_` is ours, and so are the key `sys` and every key below it.
//! A store refuses to write one that this version does not know. Reading never looks at this.

use serde_json::Value;

use crate::{Key, StoreError};

pub(crate) const ARTIFACT: &str = "_artifact";
pub(crate) const REVIEW: &str = "_review";
/// The place of every review.
pub(crate) const REVIEWS: &str = "sys/reviews";

/// The names a value may have. A new one is one more line here.
const VALUES: &[&str] = &[ARTIFACT, REVIEW, "_task", "_lock"];
/// The places below `sys/` that a fact may be in. A new one is one more line here.
const PLACES: &[&str] = &[REVIEWS, "sys/tasks", "sys/locks"];

/// Refuses a name of ours that this version does not know.
pub(crate) fn check(key: &Key, value: &Value) -> Result<(), StoreError> {
    if is_ours(key) && !is_used(key) {
        return Err(StoreError::ReservedKey(key.clone()));
    }
    let fields = value.as_object().filter(|fields| fields.len() == 1);
    match fields.and_then(|fields| fields.keys().next()) {
        Some(name) if name.starts_with('_') && !VALUES.contains(&name.as_str()) => {
            Err(StoreError::ReservedValue { key: key.clone(), name: name.clone() })
        }
        _ => Ok(()),
    }
}

/// Whether a key is in a place that Factkeep fills by itself, such as with tasks and reviews. A vault may have had
/// other facts below `sys` before the name was ours, and those are someone's own.
pub fn is_used(key: &Key) -> bool {
    PLACES.iter().any(|place| key.is_within(&Key::known((*place).into())))
}

fn is_ours(key: &Key) -> bool {
    key.is_within(&Key::known("sys".into()))
}

/// Refuses to move a fact into or out of `sys`. A store sees only the writes of a move, so whoever moves a fact
/// asks this first.
pub fn check_move(from: &Key, to: &Key) -> Result<(), StoreError> {
    if is_ours(from) == is_ours(to) {
        return Ok(());
    }
    Err(StoreError::ReservedMove { from: from.clone(), to: to.clone() })
}
