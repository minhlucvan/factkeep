//! What a task of a team keeps others away from.

use std::collections::BTreeSet;

use factkeep_contract::{At, Expected, Key, Lock, Store, Timestamp};
use factkeep_core::holds;

use crate::Error;

/// Refuses if a task holds a lock on one of these keys. Else gives what the commit must expect, so that nobody can
/// take a lock in between. `mine` are the facts of the locks that the writer holds itself.
///
/// Everything that writes asks this, with a team or without.
pub async fn unlocked<S: Store>(
    store: &S,
    keys: &[Key],
    mine: &BTreeSet<Key>,
    now: Timestamp,
) -> Result<Vec<Expected>, Error> {
    let others: Vec<(&Key, Key)> =
        keys.iter().map(|key| (key, Lock::key(key))).filter(|(_, lock)| !mine.contains(lock)).collect();
    if others.is_empty() {
        return Ok(Vec::new());
    }
    let locks: Vec<Key> = others.iter().map(|(_, lock)| lock.clone()).collect();
    let found = store.get_many(&locks, At::Latest).await?;
    let mut expected = Vec::with_capacity(locks.len());
    for ((key, lock), record) in others.into_iter().zip(found) {
        if let Some(Lock { task: Some(task), until }) =
            record.as_ref().and_then(|record| Lock::read(&record.fact))
            && holds(until, now)
        {
            return Err(Error::Locked { key: key.clone(), task, until });
        }
        expected.push(Expected { key: lock, version: record.map(|record| record.version) });
    }
    Ok(expected)
}
