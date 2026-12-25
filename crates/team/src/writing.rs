//! The rules for every write that is no push: who may write what, and what is locked.

use std::collections::BTreeSet;

use factkeep_contract::{
    Artifact, Committed, Expected, Key, Lock, Review, Status, Store, StoreError, Write, belongs_to_tasks,
    mark,
};
use factkeep_core::holds;

use crate::Error;
use crate::claiming::Holding;
use crate::index::{is_below, lock_key};
use crate::shapes::{Role, Who};
use crate::team::{ROUNDS, Team, author, role};

impl<S: Store> Team<S> {
    /// Commits facts that someone else has prepared, such as a server for a caller that is no team member of its own.
    ///
    /// Needs `work`. With less than `approve`, each fact must be proposed. Nobody can write a task or a lock, or what a
    /// task locks. The author is who asks, whatever they say.
    pub async fn write(
        &self,
        who: &Who,
        writes: Vec<Write>,
        expected: Vec<Expected>,
    ) -> Result<Committed, Error> {
        self.may_work(who, "writing a fact")?;
        for write in &writes {
            self.may_write(who, write)?;
        }
        let keys: Vec<Key> = writes.iter().map(|write| write.key.clone()).collect();
        for _ in 0..ROUNDS {
            let mut all = expected.clone();
            let unlocked = self.unlocked(&keys, None).await?;
            all.extend(unlocked.into_iter().filter(|lock| !expected.iter().any(|one| one.key == lock.key)));
            match self.store().commit(writes.clone(), all, author(who)).await {
                // Someone locked or freed one of them at the same moment.
                Err(StoreError::Conflict { key, .. })
                    if is_below(&key, Lock::SCOPE) && !expected.iter().any(|one| one.key == key) => {}
                done => return Ok(done?),
            }
        }
        Err(Error::Busy)
    }

    fn may_write(&self, who: &Who, Write { key, fact }: &Write) -> Result<(), Error> {
        let invalid = |what: String| Err(Error::Invalid(what));
        if belongs_to_tasks(key) {
            return invalid(format!("`{key}` changes only when someone claims, pushes or answers"));
        }
        if role(who) < Role::Approve {
            if Review::is_review_key(key) {
                return self.may(who, Role::Approve, "writing a decision");
            }
            if fact.status != Status::Proposed {
                return self.may(who, Role::Approve, "writing anything that is not proposed");
            }
        }
        match Artifact::read(fact) {
            Some(Ok(_)) => self.files(key, &fact.value).map_err(|problem| {
                Error::Invalid(format!("`{key}`: {problem}: send the file first, then write again"))
            }),
            Some(Err(problem)) => invalid(format!("`{key}`: {problem}")),
            None => match mark(&fact.value).filter(|_| !Review::is_review_key(key)) {
                Some(name) => {
                    invalid(format!("`{key}` holds `{name}` beside something else: it must be alone"))
                }
                None => Ok(()),
            },
        }
    }

    /// Refuses if another task holds a lock on one of these keys. Else gives what the commit must expect, so that no
    /// lock can be taken in between.
    pub(crate) async fn unlocked(
        &self,
        keys: &[Key],
        mine: Option<&Holding>,
    ) -> Result<Vec<Expected>, Error> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let ours: BTreeSet<&Key> =
            mine.iter().flat_map(|holding| &holding.locks).map(|(key, _)| key).collect();
        let known = self.newest(keys.iter().map(lock_key).collect()).await?;
        let now = self.now();
        let mut expected = Vec::new();
        for key in keys {
            let lock = lock_key(key);
            if ours.contains(&lock) {
                continue;
            }
            let record = known.get(&lock);
            if let Some(Lock { task: Some(task), until }) = record.and_then(|record| Lock::read(&record.fact))
                && holds(until, now)
            {
                return Err(Error::Locked { key: key.clone(), task, until });
            }
            expected.push(Expected { key: lock, version: record.map(|record| record.version) });
        }
        Ok(expected)
    }
}
