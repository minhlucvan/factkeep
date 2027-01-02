//! The rules for every write that is no push: who may write what, and what is locked.

use std::collections::BTreeSet;

use factkeep_app::{Grip, fits_their_kinds};
use factkeep_contract::{
    Act, Artifact, Author, Body, Collection, Committed, Dependency, Edge, Expected, Fact, Folder, Frame, Key,
    Lock, Mandate, Record, Review, ScriptTrust, Status, Store, StoreError, Tip, Value, Write,
    belongs_to_tasks, is_desk, is_today, is_type, is_views, mark, place_of_views, views_of,
};
use factkeep_core::{
    OnlyPeople, beyond_an_agent, is_standard, no_key_in_a_recipe, standard, standard_page_problem,
    with_standard,
};

use crate::Error;
use crate::asking::is_agent;
use crate::claiming::Holding;
use crate::following::not_by_hand;
use crate::index::is_below;
use crate::mandates::no_ruling;
use crate::placing::is_draft;
use crate::shapes::{LockedPage, Role, Who};
use crate::suggesting::only_through;
use crate::team::{ROUNDS, Team, author, role};
use crate::tips::no_tip_for_another;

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
        self.write_for(who, session, writes, expected, &BTreeSet::new()).await
    }

    /// The same for views that these people asked for, so that they see them before the yes.
    pub(crate) async fn write_asked(
        &self,
        who: &Who,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        asked: &BTreeSet<Key>,
    ) -> Result<Committed, Error> {
        self.write_for(who, &who.instance, writes, expected, asked).await
    }

    async fn write_for(
        &self,
        who: &Who,
        session: &str,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        asked: &BTreeSet<Key>,
    ) -> Result<Committed, Error> {
        let by = Author { session: Some(session.to_owned()), ..author(who) };
        self.may_work(who, "writing a fact").await?;
        writes.iter().try_for_each(no_key_in_a_recipe)?;
        if let Some(lock) = expected.iter().find(|one| is_below(&one.key, Lock::SCOPE)) {
            return Err(Error::Invalid(format!(
                "the write expects something of `{}`: leave that out, because every write checks the locks itself",
                lock.key
            )));
        }
        for _ in 0..ROUNDS {
            let all = self.checked(who, &writes, &expected).await?;
            if let Some(done) = self.with_noes(who, &writes, &expected, all, (&by, asked)).await? {
                self.stop_corrected(who).await;
                return Ok(done);
            }
        }
        Err(Error::Busy)
    }

    /// The same for a commit that changes a task of `who` too, which nobody writes in any other way. `None` means that
    /// something moved, so all must be looked at again.
    pub(crate) async fn write_beside(
        &self,
        who: &Who,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        task: (Write, Expected),
    ) -> Result<Option<Committed>, Error> {
        self.write_with(who, writes, expected, vec![task]).await
    }

    /// The same with all that belongs to Factkeep and goes into this commit. Its caller has checked that part.
    pub(crate) async fn write_with(
        &self,
        who: &Who,
        mut writes: Vec<Write>,
        mut expected: Vec<Expected>,
        beside: Vec<(Write, Expected)>,
    ) -> Result<Option<Committed>, Error> {
        self.may_work(who, "writing a fact").await?;
        let all = self.checked(who, &writes, &expected).await?;
        // What the caller expects comes first, and then what the checks add.
        let more = all.into_iter().skip(expected.len());
        for (write, unmoved) in beside {
            writes.push(write);
            expected.push(unmoved);
        }
        let all: Vec<Expected> = expected.iter().cloned().chain(more).collect();
        match self.with_noes(who, &writes, &expected, all, (&author(who), &BTreeSet::new())).await {
            Err(Error::Store(StoreError::Conflict { .. })) => Ok(None),
            done => done,
        }
    }

    /// Checks all that `who` writes, and gives what the commit must expect, first what they expect themselves.
    async fn checked(
        &self,
        who: &Who,
        writes: &[Write],
        expected: &[Expected],
    ) -> Result<Vec<Expected>, Error> {
        let mut all = expected.to_vec();
        let moves = self.moves(who, writes).await?;
        for write in writes {
            self.may_write(who, write, moves.same.contains(&write.key))?;
        }
        fits_their_kinds(self.store(), writes, Key::clone).await?;
        let mut framed = self.only_people_frame(who, writes).await?;
        framed.extend(self.checks_stay(who, writes).await?);
        all.extend(self.free_names(writes, expected).await?);
        // What goes along with a page is in no scope of its own, and its page is.
        let is_along = |write: &&Write| write.from.is_some() && !moves.places.contains(&write.key);
        let keys = writes.iter().filter(|write| !is_along(write)).map(|write| write.key.clone());
        let keys: BTreeSet<Key> = keys.chain(moves.places.iter().cloned()).collect();
        let keys: Vec<Key> = keys.into_iter().collect();
        all.extend(
            moves
                .unmoved
                .into_iter()
                .chain(framed)
                .filter(|one| !expected.iter().any(|own| own.key == one.key)),
        );
        let grips = self.in_scope(who, &keys, None).await?;
        // Whoever wrote this may expect another version of the task, and must hear if it moved.
        let grips = grips.into_iter().filter(|grip| !expected.iter().any(|one| one.key == grip.key));
        all.extend(grips);
        all.extend(self.unlocked(&keys, None).await?);
        Ok(all)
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
        writes.iter().try_for_each(no_key_in_a_recipe)?;
        writes.iter().flat_map(|write| write.from.iter().chain([&write.key])).try_for_each(no_today)?;
        for _ in 0..ROUNDS {
            let mut all = expected.clone();
            let moves = self.moves(who, &writes).await?;
            for write in &writes {
                no_ruling(write, moves.same.contains(&write.key))?;
            }
            let more = self.unlocked(&moves.places, None).await?.into_iter().chain(moves.unmoved);
            all.extend(more.filter(|one| !expected.iter().any(|own| own.key == one.key)));
            if let Some(done) = self.with_noes(who, &writes, &expected, all, (&by, &BTreeSet::new())).await? {
                self.stop_corrected(who).await;
                return Ok(done);
            }
        }
        Err(Error::Busy)
    }

    /// Commits these writes together with what the refusals among them do. `None` means that something moved
    /// which the caller does not know of, so all must be looked at again. `asked` wanted the views among them.
    async fn with_noes(
        &self,
        who: &Who,
        writes: &[Write],
        expected: &[Expected],
        mut all: Vec<Expected>,
        (by, asked): (&Author, &BTreeSet<Key>),
    ) -> Result<Option<Committed>, Error> {
        let known = |key: &Key| expected.iter().any(|one| one.key == *key);
        let (views, unmoved) = self.along_with_views(who, writes, asked).await?;
        all.extend(unmoved.into_iter().filter(|new| !known(&new.key)));
        let first = self.ask_first_of(who, writes).await?;
        let writes = &first.put(writes);
        all.extend(first.expected.into_iter().filter(|new| !known(&new.key)));
        all.extend(self.origins(who, writes, expected).await?);
        let (opened, unmoved) = self.noes(who, writes).await?;
        all.extend(unmoved.into_iter().filter(|new| !known(&new.key)));
        let placed = self.placed_by(who, writes).await?;
        all.extend(placed.expected.into_iter().filter(|new| !known(&new.key)));
        let brought = self.handed_in_by(writes).await?;
        all.extend(brought.expected.into_iter().filter(|new| !known(&new.key)));
        let accepting = self.by_mandates(who, writes, by).await?;
        let writes = &accepting.put(writes);
        all.extend(accepting.expected.into_iter().filter(|new| !known(&new.key)));
        let (titles, unmoved) = self.same_titles(who, writes).await?;
        all.extend(unmoved.into_iter().filter(|new| !known(&new.key)));
        let (along, unmoved) = self.yes_along(writes).await?;
        all.extend(unmoved.into_iter().filter(|new| !known(&new.key)));
        let more = titles
            .into_iter()
            .chain(along)
            .chain(opened)
            .chain(views)
            .chain(placed.writes)
            .chain(brought.writes)
            .chain(accepting.writes);
        let both: Vec<Write> = writes.iter().cloned().chain(more).collect();
        // The caller speaks for itself. The rest is how the team sees it.
        let own = all.split_off(expected.len());
        all.extend(self.as_the_store_sees(&both, own));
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
        // A decision that goes along with its page is no new one.
        for Write { key, fact, .. } in writes.iter().filter(|write| write.from.is_none()) {
            let said = Review::read(fact).and_then(Result::ok);
            let Some(of) = Review::decides(key).filter(|_| said.is_some_and(|said| said.act == Act::Refuse))
            else {
                continue;
            };
            self.refresh().await?;
            let Some(about) = self.index().names.about(&of, &fact.rests_on) else { continue };
            if is_draft(&of) {
                self.before_the_signature(who, &about, false).await?;
            }
            // What the person said may be a comment beside the decision.
            let is_about = |one: &Write| self.index().names.about(&of, &one.fact.rests_on);
            let comment = writes.iter().find(|one| {
                let said = Review::read(&one.fact).and_then(Result::ok);
                said.is_some_and(|said| said.act == Act::Comment) && is_about(one).as_ref() == Some(&about)
            });
            let no = self.no(who, &about, &comment.map_or(fact, |one| &one.fact).text).await?;
            opened.extend(no.writes);
            unmoved.extend(no.expected.into_iter().map(|(key, version)| Expected { key, version }));
        }
        Ok((opened, unmoved))
    }

    /// Refuses a mandate whose name another one has, unless its author names the version that they saw. Gives what the
    /// commit must expect, so that nobody takes the name in between.
    async fn free_names(&self, writes: &[Write], expected: &[Expected]) -> Result<Vec<Expected>, Error> {
        let saw = |key: &Key| expected.iter().find(|one| one.key == *key).map(|one| one.version);
        let is_new = |write: &&Write| {
            write.from.is_none()
                && !write.anew
                && Mandate::is_place(&write.key)
                && saw(&write.key).flatten().is_none()
        };
        let names: BTreeSet<Key> = writes.iter().filter(is_new).map(|write| write.key.clone()).collect();
        if names.is_empty() {
            return Ok(Vec::new());
        }
        if let Some((key, there)) = self.newest(names.clone()).await?.pop_first() {
            return Err(Error::NameTaken(Dependency::new(key, there.version)));
        }
        let unnamed = names.into_iter().filter(|key| saw(key).is_none());
        Ok(unnamed.map(|key| Expected { key, version: None }).collect())
    }

    /// How a page is shown is for people. An agent that writes the views of one leaves that as it was. Gives what the commit
    /// must expect, so that nobody changes it in between.
    pub(crate) async fn only_people_frame(
        &self,
        who: &Who,
        writes: &[Write],
    ) -> Result<Vec<Expected>, Error> {
        // What moves says the same as before.
        let is_views = |write: &&Write| write.from.is_none() && is_views(&write.key);
        let views: Vec<&Write> = writes.iter().filter(is_views).filter(|_| is_agent(who)).collect();
        let kinds: Vec<&Write> = writes.iter().filter(|write| is_agent(who) && is_type(&write.key)).collect();
        if let Some(kind) = writes.iter().filter_map(|write| write.from.as_ref()).find(|from| is_type(from))
            && is_agent(who)
        {
            return Err(no_kind_goes(kind));
        }
        if views.is_empty() && kinds.is_empty() {
            return Ok(Vec::new());
        }
        let now = self.newest(views.iter().chain(&kinds).map(|write| write.key.clone()).collect()).await?;
        let mut expected = Vec::new();
        for write in kinds {
            let stands = now.get(&write.key);
            let is_page = matches!(Artifact::read(&write.fact), Some(Ok(page)) if !page.trashed);
            // Without its page there is no kind, and nothing holds its pages to what it says.
            if stands.is_some() && !is_page {
                return Err(no_kind_goes(&write.key));
            }
            expected.push(Expected { key: write.key.clone(), version: stands.map(|record| record.version) });
        }
        for write in views {
            let stands = now.get(&write.key);
            if Frame::of(&write.fact) != stands.map(|record| Frame::of(&record.fact)).unwrap_or_default() {
                return Err(StoreError::NotAllowed(format!(
                    "`{}` would change how the page is shown (`page`: font, width, small text, lock, look), and only a person \
                     does that: leave `page` as it is, or ask a person",
                    write.key
                ))
                .into());
            }
            as_an_agent_may(write, stands)?;
            expected.push(Expected { key: write.key.clone(), version: stands.map(|record| record.version) });
        }
        Ok(expected)
    }

    /// Which of these pages a person locked. An agent that writes one is told, and not refused.
    pub(crate) async fn locked_pages(&self, pages: &[Key]) -> Result<Vec<LockedPage>, Error> {
        let views: Vec<Key> = pages.iter().map(|page| views_of(Some(page))).collect();
        let now = self.newest(views.iter().cloned().collect()).await?;
        let is_locked = |views: &Key| now.get(views).is_some_and(|one| Frame::of(&one.fact).locked);
        let (pages, views): (Vec<&Key>, Vec<Key>) =
            pages.iter().zip(views).filter(|(_, views)| is_locked(views)).unzip();
        if views.is_empty() {
            return Ok(Vec::new());
        }
        let histories = self.history(&views).await?;
        Ok(pages.iter().zip(&histories).filter_map(|(page, views)| LockedPage::read(page, views)).collect())
    }

    /// `is_same` says that the write only moves this fact, so whoever makes it says nothing new.
    fn may_write(&self, who: &Who, write: &Write, is_same: bool) -> Result<(), Error> {
        let Write { key, fact, .. } = write;
        let invalid = |what: String| Err(Error::Invalid(what));
        if write.from.is_some()
            && let Some(problem) = standard_page_problem(key, write.from.as_ref(), None)
        {
            return invalid(problem);
        }
        if let Some(problem) = not_by_hand(key) {
            return invalid(problem);
        }
        no_today(key)?;
        no_ruling(write, is_same)?;
        if belongs_to_tasks(key) {
            return invalid(only_through(key));
        }
        if ScriptTrust::is_place(key) {
            return invalid(format!(
                "`{key}` says whether the scripts of a page are trusted, and only a person decides that in the page"
            ));
        }
        if *key == Edge::key() {
            return invalid(format!("`{key}` says what a copy holds, and a server holds the original"));
        }
        if is_agent(who) && matches!(Artifact::read(fact), Some(Ok(Artifact { body: Body::Canvas(_), .. }))) {
            return invalid(format!(
                "`{key}` is a canvas: an agent does not write a canvas directly: propose the change with the canvas tool"
            ));
        }
        if role(who) < Role::Approve && !is_same {
            if Review::is_review_key(key) {
                return self.may(who, Role::Approve, "writing a decision");
            }
            if fact.status != Status::Proposed {
                return self.may(who, Role::Approve, OnlyPeople::WriteDecided.words());
            }
        }
        if Tip::read(fact).is_some() || Folder::read(fact).is_some() {
            // Every store refuses one that is not whole.
            return if is_same { Ok(()) } else { no_tip_for_another(who, key) };
        }
        match Artifact::read(fact) {
            Some(Ok(_)) => {
                self.files(key, &fact.value).map_err(|problem| {
                    Error::Invalid(format!("`{key}`: {problem}: send the file first, then write again"))
                })?;
                self.fits_its_place(who, key, &fact.value)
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

    /// Refuses a folder that lies at a place with a meaning and does not hold what belongs there, before it is written.
    pub(crate) fn fits_its_place(&self, who: &Who, key: &Key, value: &Value) -> Result<(), Error> {
        self.is_bundle(key, value)?;
        self.is_playbook(key, value)?;
        self.is_handbook(key, value)?;
        self.may_trash(who, key, value)?;
        if is_standard(key) {
            let page = Artifact::read(&Fact::new(
                value.clone(),
                factkeep_contract::Kind::Asserted,
                Status::Proposed,
            ))
            .and_then(Result::ok);
            if let Some(problem) = standard_page_problem(key, None, page.as_ref()) {
                return Err(Error::Invalid(problem));
            }
        }
        self.is_mandate(key, value)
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
                let grip = |scope| Grip { task: key.clone(), version: *version, scope };
                match &task.planned {
                    // Its own address is no page, so a task that may write nowhere lets nothing through.
                    Some(planned) => {
                        planned.places.iter().chain([key]).map(|place| grip(Some(place.clone()))).collect()
                    }
                    None => vec![grip(task.scope.clone())],
                }
            }
            None => {
                self.refresh().await?;
                self.index().grips(who, self.now())
            }
        };
        let mut expected = factkeep_app::in_scope(keys, &grips)?;
        // A task from a plan can have several places, which stand side by side here.
        expected.dedup();
        Ok(expected)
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

/// Refuses what stands behind the Today or on the desk of a person, to everybody: they themselves change it in another way.
pub(crate) fn no_today(key: &Key) -> Result<(), Error> {
    if is_today(key) {
        return Err(Error::Invalid(format!(
            "`{key}` belongs to the Today of a person: only they change it, in the app"
        )));
    }
    if is_desk(key) {
        return Err(Error::Invalid(format!(
            "`{key}` lies on a desk, where only the doors of views keep what is only for one person"
        )));
    }
    Ok(())
}

fn no_kind_goes(kind: &Key) -> Error {
    StoreError::NotAllowed(format!(
        "only a person takes the kind `{kind}` away or moves it, because its pages are held to what it says: leave it, or \
         ask a person"
    ))
    .into()
}

/// Refuses if an agent changes more of what stands beside a place than it may. At a kind, what nobody can read could say
/// anything, so an agent neither writes that nor writes over it. At another place it says nothing, also not which kind the
/// pages there have.
fn as_an_agent_may(write: &Write, stands: Option<&Record>) -> Result<(), Error> {
    let key = &write.key;
    let not_allowed = |what: String| Err(StoreError::NotAllowed(what).into());
    let kind = place_of_views(key).filter(is_type);
    let standard = standard().into_iter().find(|one| Some(&one.key) == kind.as_ref());
    let read = |fact: &Fact| {
        let Some(mut all) = Collection::read(fact).and_then(Result::ok) else {
            return kind.is_none().then(Collection::default);
        };
        if let Some(standard) = &standard {
            all.properties = with_standard(standard, &all.properties);
        }
        Some(all)
    };
    let nothing = || Collection {
        properties: standard.as_ref().map(|one| one.has.clone()).unwrap_or_default(),
        ..Collection::default()
    };
    let before = stands.map_or_else(|| Some(nothing()), |record| read(&record.fact));
    let Some((before, after)) = before.zip(read(&write.fact)) else {
        return not_allowed(format!(
            "`{key}` says what the pages of a kind have, and either what stands there or what you bring cannot be read: change \
             it with `collection.change`, or ask a person"
        ));
    };
    if let Some(problem) = after.clash().filter(|_| before.clash().is_none()) {
        return Err(Error::Invalid(format!("`{key}`: {problem}")));
    }
    if let Some(kind) = kind {
        if let Some(what) = beyond_an_agent(&before, &after) {
            return not_allowed(format!(
                "this {what}, and that changes what the pages of `{kind}` say: only a person does that. You can add a \
                 thing, a choice, a limit where there is none, and a sentence. Ask a person for the rest"
            ));
        }
    } else if before.gives != after.gives {
        return not_allowed(format!(
            "`{key}` would give its pages another kind, or none, and only a person does that: leave `gives` as it is, or \
             ask a person"
        ));
    }
    Ok(())
}
