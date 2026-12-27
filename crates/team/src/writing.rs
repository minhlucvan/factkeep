//! The rules for every write that is no push: who may write what, and what is locked.

use factkeep_app::Grip;
use factkeep_contract::{
    Act, Artifact, Author, Committed, Edge, Expected, Fact, Folder, Key, Lock, Review, Status, Store,
    StoreError, Tip, Write, belongs_to_tasks, mark,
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
        self.may_work(who, "writing a fact").await?;
        for write in &writes {
            let (key, fact) = stays(write)?;
            self.may_write(who, key, fact)?;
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
            if let Some(done) = self.with_noes(who, &writes, &expected, all, &by).await? {
                return Ok(done);
            }
        }
        Err(Error::Busy)
    }

    /// Commits what the app on the computer of a person has prepared, under the name and with the seal that it gave.
    /// What a no does to the steps of runs comes into the same commit. Needs `approve`.
    pub async fn write_sealed(
        &self,
        who: &Who,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        by: Author,
    ) -> Result<Committed, Error> {
        self.may(who, Role::Approve, "writing a decision")?;
        writes.iter().try_for_each(|write| stays(write).map(|_| ()))?;
        for _ in 0..ROUNDS {
            if let Some(done) = self.with_noes(who, &writes, &expected, expected.clone(), &by).await? {
                return Ok(done);
            }
        }
        Err(Error::Busy)
    }

    /// Commits these writes together with what the refusals among them do. `None` means that something moved
    /// which the caller does not know of, so all must be looked at again.
    async fn with_noes(
        &self,
        who: &Who,
        writes: &[Write],
        expected: &[Expected],
        mut all: Vec<Expected>,
        by: &Author,
    ) -> Result<Option<Committed>, Error> {
        let known = |key: &Key| expected.iter().any(|one| one.key == *key);
        all.extend(self.origins(who, writes, expected).await?);
        let (opened, unmoved) = self.noes(who, writes).await?;
        all.extend(unmoved.into_iter().filter(|new| !known(&new.key)));
        let placed = self.placed_by(who, writes).await?;
        all.extend(placed.expected.into_iter().filter(|new| !known(&new.key)));
        let both = writes.iter().cloned().chain(opened).chain(placed.writes).collect();
        match self.store().commit(both, all, by.clone()).await {
            // Someone locked or freed one of them at the same moment, or a claim or a page changed.
            Err(StoreError::Conflict { key, .. }) if !known(&key) => Ok(None),
            done => {
                let mut done = done?;
                done.versions.truncate(writes.len());
                Ok(Some(done))
            }
        }
    }

    /// What the refusals among these writes do to the steps of runs.
    async fn noes(&self, who: &Who, writes: &[Write]) -> Result<(Vec<Write>, Vec<Expected>), Error> {
        let (mut opened, mut unmoved) = (Vec::new(), Vec::new());
        for write in writes {
            let (key, fact) = stays(write)?;
            let said = Review::read(fact).and_then(Result::ok);
            let Some(of) = Review::decides(key).filter(|_| said.is_some_and(|said| said.act == Act::Refuse))
            else {
                continue;
            };
            let Some(about) = fact.rests_on.iter().find(|one| one.key == of) else { continue };
            // What the person said may be a comment beside the decision.
            let comment = writes.iter().find(|one| {
                let said = Review::read(&one.fact).and_then(Result::ok);
                said.is_some_and(|said| said.act == Act::Comment) && one.fact.rests_on.contains(about)
            });
            let no = self.no(who, about, &comment.map_or(fact, |one| &one.fact).text).await?;
            opened.extend(no.writes);
            unmoved.extend(no.expected.into_iter().map(|(key, version)| Expected { key, version }));
        }
        Ok((opened, unmoved))
    }

    fn may_write(&self, who: &Who, key: &Key, fact: &Fact) -> Result<(), Error> {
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
        if Tip::read(fact).is_some() || Folder::read(fact).is_some() {
            // Every store refuses one that is not whole.
            return Ok(());
        }
        match Artifact::read(fact) {
            Some(Ok(_)) => {
                self.files(key, &fact.value).map_err(|problem| {
                    Error::Invalid(format!("`{key}`: {problem}: send the file first, then write again"))
                })?;
                self.is_bundle(key, &fact.value)?;
                self.is_playbook(key, &fact.value)?;
                self.is_handbook(key, &fact.value)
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

/// The key and the fact of a write that does nothing else.
///
/// Every rule here looks at one address. So a write that moves a fact, takes an address that another fact left, or
/// brings a recipe is refused until the rules look at all of it. The names stand here one by one, so that a new field
/// of [`Write`] does not compile before someone has decided about it.
pub(crate) fn stays(write: &Write) -> Result<(&Key, &Fact), Error> {
    let Write { key, fact, from, anew, made } = write;
    let more = match () {
        () if from.is_some() => "moves a fact",
        () if *anew => "takes an address that another fact left",
        () if made.is_some() => "brings a recipe",
        () => return Ok((key, fact)),
    };
    Err(Error::Invalid(format!(
        "the write of `{key}` {more}, and a team does not let that through yet: write the fact without it"
    )))
}
