//! The rules for every write that is no push: who may write what, and what is locked.

use factkeep_app::Grip;
use factkeep_contract::{
    Act, Artifact, Author, Committed, Edge, Expected, Key, Lock, Review, Status, Store, StoreError, Tip,
    Write, belongs_to_tasks, mark,
};

use crate::Error;
use crate::asking::is_agent;
use crate::claiming::Holding;
use crate::index::is_below;
use crate::shapes::{Role, Who};
use crate::team::{ROUNDS, Team, author, role};

impl<S: Store> Team<S> {
    /// Commits facts that someone else has prepared, such as a server for a caller that is no team member of its own.
    ///
    /// Needs `work`. With less than `approve`, each fact must be proposed. Nobody can write a task or a lock, or what a
    /// task locks. An agent that holds tasks with a scope writes only there. The author is who asks, whatever they say.
    pub async fn write(
        &self,
        who: &Who,
        writes: Vec<Write>,
        expected: Vec<Expected>,
    ) -> Result<Committed, Error> {
        self.write_in(who, &who.instance, writes, expected).await
    }

    /// The same for a program that calls its session something else. That name goes on the commit, and changes nothing
    /// about who asks: else a program could leave the scope of its task by giving itself another name.
    pub async fn write_in(
        &self,
        who: &Who,
        session: &str,
        writes: Vec<Write>,
        expected: Vec<Expected>,
    ) -> Result<Committed, Error> {
        let by = Author { session: Some(session.to_owned()), ..author(who) };
        self.may_work(who, "writing a fact")?;
        for write in &writes {
            self.may_write(who, write)?;
        }
        if let Some(lock) = expected.iter().find(|one| is_below(&one.key, Lock::SCOPE)) {
            return Err(Error::Invalid(format!(
                "the write expects something of `{}`: leave that out, because every write checks the locks itself",
                lock.key
            )));
        }
        let keys: Vec<Key> = writes.iter().map(|write| write.key.clone()).collect();
        for _ in 0..ROUNDS {
            let mut all = expected.clone();
            let grips = self.in_scope(who, &keys, None).await?;
            // Whoever wrote this may expect another version of the task, and must hear if it moved.
            let grips = grips.into_iter().filter(|grip| !expected.iter().any(|one| one.key == grip.key));
            all.extend(grips);
            all.extend(self.unlocked(&keys, None).await?);
            let (opened, unmoved) = self.noes(who, &writes).await?;
            all.extend(unmoved.into_iter().filter(|new| !expected.iter().any(|one| one.key == new.key)));
            let both = writes.iter().cloned().chain(opened).collect();
            match self.store().commit(both, all, by.clone()).await {
                // Someone locked or freed one of them at the same moment, or a claim changed.
                Err(StoreError::Conflict { key, .. })
                    if belongs_to_tasks(&key) && !expected.iter().any(|one| one.key == key) => {}
                done => {
                    let mut done = done?;
                    done.versions.truncate(writes.len());
                    return Ok(done);
                }
            }
        }
        Err(Error::Busy)
    }

    /// What the refusals among these writes do to the steps of runs.
    async fn noes(&self, who: &Who, writes: &[Write]) -> Result<(Vec<Write>, Vec<Expected>), Error> {
        let (mut opened, mut unmoved) = (Vec::new(), Vec::new());
        for Write { key, fact } in writes {
            let said = Review::read(fact).and_then(Result::ok);
            let Some(of) = Review::decides(key).filter(|_| said.is_some_and(|said| said.act == Act::Refuse))
            else {
                continue;
            };
            let Some(about) = fact.rests_on.iter().find(|one| one.key == of) else { continue };
            let no = self.no(who, about, &fact.text).await?;
            opened.extend(no.writes);
            unmoved.extend(no.expected.into_iter().map(|(key, version)| Expected { key, version }));
        }
        Ok((opened, unmoved))
    }

    fn may_write(&self, who: &Who, Write { key, fact }: &Write) -> Result<(), Error> {
        let invalid = |what: String| Err(Error::Invalid(what));
        if belongs_to_tasks(key) {
            return invalid(format!("`{key}` changes only when someone claims, pushes or answers"));
        }
        if *key == Edge::key() {
            return invalid(format!("`{key}` says what a copy holds, and a server holds the original"));
        }
        if role(who) < Role::Approve {
            if Review::is_review_key(key) {
                return self.may(who, Role::Approve, "writing a decision");
            }
            if fact.status != Status::Proposed {
                return self.may(who, Role::Approve, "writing anything that is not proposed");
            }
        }
        if Tip::read(fact).is_some() {
            // Every store refuses one that is not whole.
            return Ok(());
        }
        match Artifact::read(fact) {
            Some(Ok(_)) => {
                self.files(key, &fact.value).map_err(|problem| {
                    Error::Invalid(format!("`{key}`: {problem}: send the file first, then write again"))
                })?;
                self.is_bundle(key, &fact.value)?;
                self.is_playbook(key, &fact.value)
            }
            Some(Err(problem)) => invalid(format!("`{key}`: {problem}")),
            None => match mark(&fact.value).filter(|_| !Review::is_review_key(key)) {
                Some(name) => {
                    invalid(format!("`{key}` holds `{name}` beside something else: it must be alone"))
                }
                None => Ok(()),
            },
        }
    }

    /// Refuses if an agent holds tasks with a scope, and one of these keys is outside: outside the task that it names,
    /// or else outside all that it holds. Else gives what the commit must expect, so that a claim cannot end in
    /// between.
    pub(crate) async fn in_scope(
        &self,
        who: &Who,
        keys: &[Key],
        named: Option<&Holding>,
    ) -> Result<Vec<Expected>, Error> {
        if !is_agent(who) || keys.is_empty() {
            return Ok(Vec::new());
        }
        let grips = match named {
            // Whoever names a claim is held to it, also if its time is over.
            Some(Holding { key, version, task, .. }) => {
                vec![Grip { task: key.clone(), version: *version, scope: task.scope.clone() }]
            }
            None => {
                self.refresh().await?;
                self.index().grips(who, self.now())
            }
        };
        Ok(factkeep_app::in_scope(keys, &grips)?)
    }

    /// Refuses if another task holds a lock on one of these keys. Else gives what the commit must expect, so that no
    /// lock can be taken in between.
    pub(crate) async fn unlocked(
        &self,
        keys: &[Key],
        mine: Option<&Holding>,
    ) -> Result<Vec<Expected>, Error> {
        let mine = mine.iter().flat_map(|holding| &holding.locks).map(|(lock, _)| lock.clone()).collect();
        match factkeep_app::unlocked(self.store(), keys, &mine, self.now()).await {
            Err(factkeep_app::Error::Locked { key, task, until }) => Err(Error::Locked { key, task, until }),
            Err(factkeep_app::Error::Store(error)) => Err(error.into()),
            unlocked => Ok(unlocked?),
        }
    }
}
