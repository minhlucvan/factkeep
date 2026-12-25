//! The names that belong to Factkeep, so that a later version can use one without taking it from anybody.
//!
//! A value that is an object with one single name starting with `_` is ours, and so are the key `sys` and every key below it.
//! A store refuses to write one that this version does not know. Reading never looks at this.

use serde_json::Value;

use crate::{Key, StoreError};

pub(crate) const ARTIFACT: &str = "_artifact";
pub(crate) const REVIEW: &str = "_review";
pub(crate) const TASK: &str = "_task";
pub(crate) const LOCK: &str = "_lock";
/// The place of every review.
pub(crate) const REVIEWS: &str = "sys/reviews";
/// The place of every task.
pub(crate) const TASKS: &str = "sys/tasks";
/// The place of every lock.
pub(crate) const LOCKS: &str = "sys/locks";

/// The names a value may have. A new one is one more line here.
const VALUES: &[&str] = &[ARTIFACT, REVIEW, TASK, LOCK];
/// The places below `sys/` that a fact may be in. A new one is one more line here.
const PLACES: &[&str] = &[REVIEWS, TASKS, LOCKS];

/// Refuses a name of ours that this version does not know.
pub(crate) fn check(key: &Key, value: &Value) -> Result<(), StoreError> {
    if is_ours(key) && !is_kept(key) {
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

/// Whether Factkeep itself keeps this fact: a review, a task or a lock. Whoever lists facts leaves these out. A
/// note that a person put elsewhere below `sys` is theirs, and is listed.
pub fn is_kept(key: &Key) -> bool {
    let below = |place: &&str| key.as_str().strip_prefix(*place).is_some_and(|rest| rest.starts_with('/'));
    PLACES.iter().any(|place| key.as_str() == *place || below(place))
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
