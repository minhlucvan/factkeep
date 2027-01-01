//! Giving back what was made, in one commit or not at all.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_app::{Change, Fields, Source, fits_their_kinds};
use factkeep_contract::{
    Artifact, Body, Bundle, CanvasProposal, Dependency, Drafted, Evidence, Expected, Fact, HandIn, Input,
    Key, Kind, Mandate, Recipe, Record, Stands, State, Status, Store, StoreError, Suggestion, Task, Tip,
    Version, Write, mark,
};
use factkeep_core::looks_like_a_key;
use serde_json::Value;

use crate::artifact::{Laid, lay};
use crate::asking::{count, is_agent, too_long};
use crate::claiming::{Holding, sources};
use crate::editing::Done;
use crate::files::Unnamed;
use crate::following::not_by_hand;
use crate::index::is_below;
use crate::leaving::Wanted;
use crate::names::{FOLDER, path_of};
use crate::placing::is_draft;
use crate::shapes::{Edited, Held, Made, Push, Pushed, Role, Who};
use crate::steps::refused;
use crate::suggesting::only_through;
use crate::team::{ROUNDS, Team, is_ours};
use crate::tips::no_tip_for_another;
use crate::{Error, Moved};

/// How many facts and artifacts one push holds.
const MOST_CHANGES: usize = 1_000;

impl<S: Store> Team<S> {
    /// Writes artifacts, facts, the end of a task and new tasks in one commit, or nothing. Needs `work`. What
    /// anyone with less than `approve` writes is proposed.
    pub async fn push(&self, who: &Who, push: &Push) -> Result<Pushed, Error> {
        self.push_from(who, push, None).await
    }

    /// The same, and says of each page how whoever writes it came to it. It is what they say, and proves nothing.
    pub async fn push_from(&self, who: &Who, push: &Push, from: Option<&Recipe>) -> Result<Pushed, Error> {
        self.push_over(who, push, from, None).await
    }

    /// The same, and this file counts as here although it has no name yet. Give one only to try a push.
    pub(crate) async fn push_over(
        &self,
        who: &Who,
        push: &Push,
        from: Option<&Recipe>,
        unnamed: Option<&Unnamed>,
    ) -> Result<Pushed, Error> {
        self.may_work(who, "pushing").await?;
        if is_agent(who) {
            for made in &push.artifacts {
                let fact = Fact::new(made.artifact.clone(), Kind::Derived, Status::Proposed);
                if matches!(Artifact::read(&fact), Some(Ok(Artifact { body: Body::Canvas(_), .. }))) {
                    return Err(Error::Invalid(format!(
                        "`{}` is a canvas: an agent does not push a canvas directly: propose the change with the canvas tool",
                        made.key
                    )));
                }
            }
        }
        let push = &self.led_on(push).await?;
        let edited;
        let (push, changes) = if push.edits.is_empty() {
            (push, Vec::new())
        } else {
            edited = self.edited(who, push).await?;
            (&edited.0, edited.1)
        };
        let facts = self.check(who, push, unnamed)?;
        for round in 0..ROUNDS {
            if round > 0 {
                // What moved may be how this agent stands.
                self.may_work(who, "pushing").await?;
            }
            if let Some(mut pushed) = self.try_push(who, push, &facts, from, &[]).await? {
                // The edited pages come after the whole ones.
                let pages = pushed.written.iter().skip(push.artifacts.len() - changes.len());
                pushed.edited = pages
                    .zip(changes)
                    .map(|(page, Done { changes, notes })| Edited {
                        key: page.key.clone(),
                        version: page.version,
                        changes,
                        notes,
                    })
                    .collect();
                return Ok(pushed);
            }
        }
        Err(Error::Busy)
    }

    /// The same, tried once, and only as long as these stand where they are too. `None` means that something moved, so
    /// whoever made the push out of them looks again.
    pub(crate) async fn push_beside(
        &self,
        who: &Who,
        push: &Push,
        unmoved: &[Expected],
    ) -> Result<Option<Pushed>, Error> {
        self.may_work(who, "pushing").await?;
        let push = &self.led_on(push).await?;
        self.try_push(who, push, &self.check(who, push, None)?, None, unmoved).await
    }

    /// The same push with each page of its task at the address of now.
    ///
    /// Whoever took the task before a page moved knows only the address from then. All else is refused at an address that
    /// a page left, or the work would land in a place that nobody looked at.
    pub(crate) async fn led_on(&self, push: &Push) -> Result<Push, Error> {
        let mut push = push.clone();
        let held = match &push.held {
            Some(held) => self.newest([held.task.clone()].into()).await?.remove(&held.task),
            None => None,
        };
        let index = self.index();
        let task = held.and_then(|record| Some((Task::read(&record.fact)?, record.commit)));
        let task = task.map(|(task, commit)| (index.task_now(task.clone(), commit), task));
        // The task speaks of the page that left this address, so nobody can tell which of the two is meant.
        let is_clear = |key: &Key| match &task {
            Some((now, then)) if index.newest(key).is_some() && names(then, key) && !names(now, key) => {
                Err(Error::Invalid(format!(
                    "the page that this task is about left `{key}`, and another one stands there now: nothing was \
                     written. Read the task again, and name the page that you mean by its address of now"
                )))
            }
            _ => Ok(()),
        };
        let now = |key: &Key| -> Result<Key, Error> {
            if let Some((now, _)) = &task {
                let is_place = |draft: &Drafted| draft.stands.is_none() && draft.place == *key;
                if now.drafts.iter().any(is_place) {
                    return Ok(key.clone());
                }
            }
            is_clear(key)?;
            match index.went(key) {
                None => Ok(key.clone()),
                Some(to) if task.as_ref().is_some_and(|(now, _)| names(now, to)) => Ok(to.clone()),
                Some(to) => Err(StoreError::Moved { from: key.clone(), to: to.clone() }.into()),
            }
        };
        for made in &mut push.artifacts {
            made.key = now(&made.key)?;
        }
        for page in &mut push.edits {
            page.key = now(&page.key)?;
        }
        for fact in &mut push.facts {
            let key = fact.get("key").and_then(Value::as_str).and_then(|key| Key::parse(key).ok());
            if let Some(key) = key {
                fact["key"] = Value::from(now(&key)?.as_str());
            }
        }
        for used in &mut push.used {
            *used = index.names.link(used);
        }
        let named = std::mem::take(&mut push.rests_on).into_iter();
        // Each source at its address of now. Only a version tells which page is meant if another one stands there.
        let source = |input: Input| -> Result<Input, Error> {
            let key = if let Some(version) = input.version {
                index.names.link(&Dependency::new(input.key, version)).key
            } else {
                is_clear(&input.key)?;
                index.went(&input.key).cloned().unwrap_or(input.key)
            };
            Ok(Input { key, ..input })
        };
        push.rests_on = named
            .map(|(key, on)| Ok((now(&key)?, on.into_iter().map(source).collect::<Result<_, Error>>()?)))
            .collect::<Result<_, Error>>()?;
        let stays = std::mem::take(&mut push.stays).into_iter();
        push.stays = stays.map(|(key, why)| Ok((now(&key)?, why))).collect::<Result<_, Error>>()?;
        Ok(push)
    }

    /// Checks what can be checked without the store, and reads the facts.
    fn check(&self, who: &Who, push: &Push, unnamed: Option<&Unnamed>) -> Result<Vec<Change>, Error> {
        let wrong = |what: String| Err(Error::Invalid(what));
        if !push.stays.is_empty() && !push.done {
            return wrong(
                "only the end of a step says what stays: say that the task is done too, or leave out `stays`"
                    .into(),
            );
        }
        let empty = push.artifacts.is_empty()
            && push.facts.is_empty()
            && push.next.is_empty()
            && push.used.is_empty()
            && push.seen.is_empty();
        if empty && !push.done {
            return wrong(
                "the push is empty: give artifacts, facts or tasks, or say that the task is done".into(),
            );
        }
        let changes = push.artifacts.len() + push.facts.len();
        if changes > MOST_CHANGES {
            return wrong(format!(
                "a push has at most {MOST_CHANGES} facts and artifacts, and this one has {changes}: make several"
            ));
        }
        let made: BTreeSet<&Key> = push.artifacts.iter().map(|made| &made.key).collect();
        if let Some(key) = push.rests_on.keys().find(|key| !made.contains(key)) {
            return wrong(format!("`rests_on` names `{key}`, and no artifact of this push has that key"));
        }
        if push.done && push.held.is_none() {
            return wrong("nothing can be done without a task: name the claim, or leave out `done`".into());
        }
        if (!push.seen.is_empty() || push.order.is_some()) && push.held.is_none() {
            return wrong("`seen` and `order` are about a task: name the claim, or leave them out".into());
        }
        if !push.used.is_empty() && push.held.is_none() {
            return wrong("a tip is used for a task: name the claim, or leave out `used`".into());
        }
        let facts = if push.facts.is_empty() {
            Vec::new()
        } else {
            Change::batch(&Value::from(push.facts.clone()).to_string(), 0)?
        };
        too_long(&push.note, "the note")?;
        let mut keys = BTreeSet::new();
        for key in push.artifacts.iter().map(|made| &made.key).chain(facts.iter().map(|change| &change.key)) {
            if let Some(problem) = not_by_hand(key) {
                return wrong(problem);
            }
            if is_ours(key) && !(is_draft(key) && push.artifacts.iter().any(|made| made.key == *key)) {
                if is_below(key, Suggestion::SCOPE)
                    || is_below(key, HandIn::SCOPE)
                    || is_below(key, CanvasProposal::SCOPE)
                {
                    return wrong(only_through(key));
                }
                return wrong(format!(
                    "`{key}` is below `sys/`, which changes only through tasks: use another key"
                ));
            }
            if !keys.insert(key) {
                return wrong(format!("`{key}` is in the push twice: keep one"));
            }
        }
        for Made { key, artifact, .. } in &push.artifacts {
            let fact = Fact::new(artifact.clone(), Kind::Derived, Status::Proposed);
            if Tip::read(&fact).is_some() {
                // This is what every store refuses. Here it is refused before anything else is looked at.
                Write::new(key.clone(), fact).check()?;
                no_tip_for_another(who, key)?;
                continue;
            }
            let is_waiting = |document: &Artifact| {
                let sha256 = unnamed.map(|file| file.kept().sha256.to_string());
                sha256.is_some_and(|sha256| document.files().iter().all(|(named, _)| *named == sha256))
            };
            let is_here = match Artifact::read(&fact) {
                Some(Ok(document)) => is_waiting(&document),
                Some(Err(problem)) => return wrong(format!("`{key}`: {problem}")),
                None => {
                    return wrong(format!(
                        "`{key}` is not an artifact: its value must be {{\"_artifact\": {{…}}}}, or \
                         {{\"_tip\": {{…}}}} for what was learned"
                    ));
                }
            };
            if !is_here {
                self.files(key, artifact).map_err(|problem| {
                    Error::Invalid(format!("`{key}`: {problem}: send the file first, then push again"))
                })?;
            }
            self.fits_its_place(who, key, artifact)?;
        }
        for change in &facts {
            if let Some(name) = change.set.value.as_ref().and_then(marked) {
                return wrong(format!(
                    "`{}` holds `{name}`, which is not a plain fact: push it as what it is",
                    change.key
                ));
            }
        }
        Ok(facts)
    }

    /// Says of each result of a step or a question how it is made, if whoever made it does not say so. What was learned is
    /// no result. A question that a recipe cannot hold, because it is too long or has a login in it, stays only in its
    /// task: whoever answers did not write it, and the answer must not be lost for it.
    async fn say_how(&self, holding: &Holding, changes: &mut [Change]) -> Result<(), Error> {
        let Holding { key, task, .. } = holding;
        let made = match (&task.step, &task.question) {
            (Some(step), _) => self.made_by_step(step).await?,
            (None, Some(question)) => self.made_by_query(key, task, question).await?,
            (None, None) => None,
        };
        let can_stand = |made: &Recipe| {
            made.problem().is_none() && !made.texts().iter().any(|(_, text)| looks_like_a_key(text))
        };
        let Some(made) = made.filter(can_stand) else { return Ok(()) };
        for change in changes {
            if change.made.is_none() && !change.set.value.as_ref().is_some_and(is_tip) {
                change.made = Some(made.clone());
            }
        }
        Ok(())
    }

    /// `None` means that something moved while this was planned.
    async fn try_push(
        &self,
        who: &Who,
        push: &Push,
        facts: &[Change],
        from: Option<&Recipe>,
        unmoved: &[Expected],
    ) -> Result<Option<Pushed>, Error> {
        let corrects;
        let (mut holding, push) = match &push.held {
            None => (None, push),
            Some(held) => match self.held(who, held).await {
                Err(lost @ Error::Lost { .. }) => {
                    let (holding, push) = self.corrects(who, held, push).await?.ok_or(lost)?;
                    corrects = push;
                    (Some(holding), &corrects)
                }
                holding => (Some(holding?), push),
            },
        };
        let mut new_words = None;
        if let Some(holding) = &mut holding {
            self.follow_words(holding, push.words).await?;
            self.follow_order(holding, push.order).await?;
            self.note_seen(who, holding, &push.seen).await?;
        }
        if let Some(holding) = holding.as_ref().filter(|holding| holding.task.under.is_some()) {
            return Err(Error::Invalid(format!(
                "`{}` is a question under a page, and its answer is words: give it with `reply`, and change no page",
                holding.key
            )));
        }
        let asked_for = push;
        let (stands, still) = self.stands(who);
        if stands == Stands::Out {
            return Err(Error::Out(who.name.clone()));
        }
        let is_on_trial = matches!(stands, Stands::Trial { .. });
        let push = &self.as_drafts(asked_for, holding.as_mut(), is_on_trial).await?;
        if let Some(holding) = &holding {
            Self::keeps_to_brief(holding, asked_for, push)?;
            Self::keeps_to_plan(holding, asked_for, push)?;
            self.leaves_its_order(&holding.task, asked_for)?;
        }
        let used = self.used(&push.used).await?;
        let seen = push.artifacts.iter().map(|made| (&made.key, made.saw));
        let seen: BTreeMap<&Key, Option<Version>> =
            seen.chain(facts.iter().map(|change| (&change.key, change.saw))).collect();
        // A draft is held to the place where it should stand.
        let by_words = holding.as_ref().and_then(|holding| self.index().signer(&holding.key)).is_some();
        let named: Vec<Key> = asked_for
            .artifacts
            .iter()
            .zip(&push.artifacts)
            // Unless its agent has no say in the place, and only gave it a name.
            .filter(|(asked, made)| !by_words || asked.key == made.key)
            .map(|(asked, _)| &asked.key)
            .filter(|key| !is_draft(key))
            .chain(facts.iter().map(|change| &change.key))
            .cloned()
            .collect();
        let in_scope = self.in_scope(who, &named, holding.as_ref()).await?;
        let known = self.newest(seen.keys().map(|&key| key.clone()).collect()).await?;
        let mut moved = Vec::new();
        for (key, saw) in &seen {
            let now = known.get(key).map(|record| record.version);
            if let (Some(there), None) = (now, saw)
                && Mandate::is_place(key)
            {
                return Err(Error::NameTaken(Dependency::new((*key).clone(), there)));
            }
            if now != *saw {
                moved.push(Moved { key: (*key).clone(), saw: *saw, now });
            }
        }
        if !moved.is_empty() {
            return Err(Error::Conflict(moved));
        }

        let wanted = push.artifacts.iter().map(|made| Wanted {
            key: &made.key,
            stood: Some(&made.key),
            value: &made.artifact,
        });
        let first = self.ask_first(who, wanted.collect(), Some(&known)).await?;

        let own = |key: &Key| seen.contains_key(key);
        let mut same = Vec::new();
        let mut changes = Vec::new();
        let named_for = &asked_for.rests_on;
        for (asked, made) in asked_for.artifacts.iter().zip(&push.artifacts) {
            let named = named_for.get(&asked.key).map(Vec::as_slice);
            let instead = first.instead.get(&made.key);
            let sent;
            let made = if let Some(instead) = instead {
                sent = Made { artifact: instead.value.clone(), ..made.clone() };
                &sent
            } else {
                made
            };
            let mut change = change(who, made, holding.as_ref(), known.get(&made.key), named, own);
            change.made = from.cloned();
            // Whoever asks for the same once more says nothing new, whatever it rests on.
            let asks_again = |record: &Record| {
                instead.is_some_and(|one| one.before.is_some()) && record.fact.value == made.artifact
            };
            let is_same = |record: &&Record| repeats(&change, record) || asks_again(record);
            match known.get(&made.key).filter(is_same) {
                Some(record) => same.push(Dependency::new(record.key.clone(), record.version)),
                None => changes.push(change),
            }
        }
        changes.extend(facts.iter().cloned());
        if let Some(holding) = &holding {
            self.say_how(holding, &mut changes).await?;
        }
        let (mut writes, mut expected, mut written) = (Vec::new(), Vec::new(), Vec::new());
        if !changes.is_empty() {
            let as_proposals = who.role < Role::Approve || is_agent(who);
            let prepared = match self.facts().prepare(&changes, as_proposals).await {
                Err(factkeep_app::Error::Conflict { .. } | factkeep_app::Error::Exists(_)) => {
                    return Ok(None);
                }
                prepared => prepared?,
            };
            writes = prepared.writes;
            // A draft is held to the kind of the place where it should stand.
            let drafts = || push.artifacts.iter().zip(&asked_for.artifacts);
            let place = |key: &Key| {
                // Its agent may name it by the key of the draft, and then the task knows the place.
                let known = holding.iter().flat_map(|holding| &holding.task.drafts);
                let known = known.filter(|draft| draft.stands.is_none());
                if let Some(draft) = known.into_iter().find(|draft| draft.key == *key) {
                    return draft.place.clone();
                }
                let asked = drafts().find(|(made, _)| made.key == *key).map(|(_, asked)| &asked.key);
                asked.unwrap_or(key).clone()
            };
            fits_their_kinds(self.store(), &writes, place).await?;
            expected = prepared.expected;
            expected.extend(self.origins(who, &writes, &expected).await?);
            written =
                prepared.facts.into_iter().map(|fact| Dependency::new(fact.key, fact.version)).collect();
        }
        // A push that names its claim expects it below, so it is not named twice.
        expected.extend(in_scope.into_iter().filter(|_| holding.is_none()));
        let known_already: BTreeSet<Dependency> = same.iter().cloned().collect();
        expected.extend(same.iter().map(|one| Expected { key: one.key.clone(), version: Some(one.version) }));
        written.extend(same);
        let asked = push.artifacts.iter().map(|made| &made.key).chain(facts.iter().map(|change| &change.key));
        let place: BTreeMap<&Key, usize> = asked.zip(0..).collect();
        written.sort_by_key(|one| place.get(&one.key));

        let parent = holding.as_ref().map(|holding| (&holding.key, &holding.task));
        let written_keys: Vec<Key> = writes.iter().map(|write| write.key.clone()).collect();
        expected.extend(self.unlocked(&written_keys, holding.as_ref()).await?);
        self.can_do_tasks(push.next.iter().filter_map(|task| task.agent.as_ref())).await?;
        let making = self.make(who, &push.next, parent).await?;
        let new_tasks = making.writes.len();
        writes.extend(making.writes);
        expected.extend(making.expected);
        if let Some(holding) = &mut holding {
            let task = &mut holding.task;
            task.asked += count(new_tasks);
            let books = push.artifacts.iter().filter(|made| is_tip(&made.artifact)).map(|made| &made.key);
            let books: BTreeSet<&Key> = books.collect();
            let (learned, results): (Vec<_>, Vec<_>) =
                written.iter().cloned().partition(|new| books.contains(&new.key));
            let results = results.into_iter().filter(|one| {
                let promised = task.step.as_ref().is_some_and(|step| step.gives.contains(&one.key));
                // The same words again are no contribution of this step, unless they were its own.
                !promised || !known_already.contains(one) || task.outputs.contains(one)
            });
            let results: Vec<Dependency> = results.collect();
            for old in [&mut task.outputs, &mut task.tips.learned] {
                old.retain(|old| !written.iter().any(|new| new.key == old.key));
            }
            task.outputs.extend(results);
            for draft in &mut task.drafts {
                draft.went_back &= task.outputs.iter().all(|output| output.key != draft.key);
            }
            let tips = &mut task.tips;
            tips.learned.extend(learned);
            tips.used.extend(used);
            tips.used.sort();
            tips.used.dedup();
            if push.done && tips.needed && tips.used.is_empty() && tips.learned.is_empty() {
                return Err(Error::Invalid(
                    "this task needs a tip before it ends: name one that you used, with its version, or write \
                     one with what you learned"
                        .into(),
                ));
            }
            if !push.note.trim().is_empty() {
                push.note.trim().clone_into(&mut task.note);
            }
            if push.done
                && task.outputs.is_empty()
                && task.tips.learned.is_empty()
                && task.asked == 0
                && push.note.trim().is_empty()
            {
                return Err(Error::Invalid(
                    "the task would end with nothing: give a result, or say in the note why there is none"
                        .into(),
                ));
            }
            // A draft counts for the place where it should stand.
            for one in &written {
                let place = task.drafts.iter().find(|draft| draft.key == one.key).map(|draft| &draft.place);
                let name = place.unwrap_or(&one.key);
                if task.gives.iter().any(|wanted| wanted.key == *name) && !task.given.contains(name) {
                    task.given.push(name.clone());
                }
            }
            if push.done {
                nothing_forgotten(task, asked_for)?;
            }
            if let Some(question) = task.question.as_ref().filter(|_| push.done) {
                let place = question.answer(&holding.key);
                let is_text = push
                    .artifacts
                    .iter()
                    .filter(|made| made.key == place)
                    .all(|made| is_text(&made.artifact));
                if !is_text || !task.outputs.iter().any(|output| output.key == place) {
                    return Err(Error::Invalid(format!(
                        "this task is a question, and its answer belongs at `{place}`, as a document in Markdown: write \
                         it there, in a folder at `outputs/{}.md`, or give the task up and say why there is none",
                        path_of(&place)
                    )));
                }
            }
            if push.done {
                // Of an agent on trial, a person reads each result. One that gives none has nothing to read.
                task.needs_yes |= is_on_trial && !task.outputs.is_empty();
                expected.extend(self.ends(task, &push.stays).await?);
                if let State::Claimed(claim) = &task.state {
                    task.by_words = claim.words;
                }
                task.state = State::Done;
                writes.extend(holding.locks(None, self.now()));
            }
            new_words = self.words_since(&holding.key, &holding.task, holding.version).await?;
            // An artifact that a task locks can also be one of its outputs, but the facts of the locks never are.
            expected.extend(holding.expected());
            writes.push(Write::new(holding.key.clone(), holding.task.fact()));
        }
        let more = first.expected.iter().filter(|new| !expected.iter().any(|one| one.key == new.key));
        expected.extend(more.cloned().collect::<Vec<_>>());
        // Whether it may write, and whether its new pages are drafts, depends on this.
        expected.extend(still);
        expected.extend_from_slice(unmoved);
        let mut framed = self.only_people_frame(who, &writes).await?;
        framed.extend(self.checks_stay(who, &writes).await?);
        expected.extend(
            framed
                .into_iter()
                .filter(|new| !expected.iter().any(|one| one.key == new.key))
                .collect::<Vec<_>>(),
        );
        let drafts = holding.iter().flat_map(|holding| &holding.task.drafts);
        let drafts: Vec<Drafted> =
            drafts.filter(|draft| written.iter().any(|one| one.key == draft.key)).cloned().collect();
        let pages: Vec<Key> =
            push.artifacts.iter().filter(|_| is_agent(who)).map(|made| made.key.clone()).collect();
        let locked = self.locked_pages(&pages).await?;
        let waits = first.waits();
        let waits: Vec<Key> = waits.into_iter().cloned().collect();
        if push.dry_run {
            let (edited, tasks, existed) = (Vec::new(), Vec::new(), Vec::new());
            let held = push.held.clone();
            return Ok(Some(Pushed {
                written,
                drafts,
                edited,
                tasks,
                existed,
                locked,
                waits,
                unseen: Vec::new(),
                new_words,
                held,
            }));
        }
        let Some(done) = self.commit(who, writes, expected).await? else { return Ok(None) };
        let held = holding.filter(|_| !push.done).map(|holding| Held {
            task: holding.key,
            claim: done.versions.last().copied().unwrap_or(holding.version),
        });
        let existed = self.existing(&making.known).await?;
        // A mandate can have let some of them go.
        let now = if waits.is_empty() {
            BTreeMap::new()
        } else {
            self.newest(waits.iter().cloned().collect()).await?
        };
        let still = |key: &Key| now.get(key).is_none_or(|page| Artifact::asks(&page.fact).is_some());
        let waits = waits.into_iter().filter(still).collect();
        Ok(Some(Pushed {
            unseen: Vec::new(),
            written,
            drafts,
            edited: Vec::new(),
            tasks: making.keys,
            existed,
            locked,
            waits,
            new_words,
            held,
        }))
    }
}

/// Whether a task takes in this page, locks it, or has given or promised it.
fn names(task: &Task, page: &Key) -> bool {
    let step = task.step.iter().flat_map(|step| step.reads.iter().chain(&step.gives));
    let keys = task.inputs.iter().map(|input| &input.key).chain(&task.locks).chain(step);
    let keys = keys.chain(task.gives.iter().map(|wanted| &wanted.key));
    let keys = keys.chain(task.planned.iter().flat_map(|planned| &planned.places));
    let links = task.outputs.iter().chain(&task.earlier).chain(&task.tips.learned);
    keys.chain(links.map(|link| &link.key)).any(|key| key == page)
}

/// Refuses the end of a task while a result is missing that whoever asked had named, unless the note speaks of it. A note
/// that does not name it cannot say why it is missing.
fn nothing_forgotten(task: &Task, push: &Push) -> Result<(), Error> {
    let missing: Vec<&Key> = task.missing().filter(|key| !push.note.contains(key.as_str())).collect();
    if missing.is_empty() {
        return Ok(());
    }
    let last = |key: &Key| key.as_str().rsplit('/').next().unwrap_or_default().to_owned();
    let one = |key: &&Key| {
        let alike = push.artifacts.iter().filter(|made| {
            made.key != **key
                && last(&made.key) == last(key)
                && !task.gives.iter().any(|wanted| wanted.key == made.key)
        });
        let alike: Vec<_> = alike
            .map(|made| format!("`outputs/{}{}`", path_of(&made.key), ending_of(&made.artifact)))
            .collect();
        let instead = match alike.as_slice() {
            [] => String::new(),
            alike => format!(", and you wrote {}", alike.join(" and ")),
        };
        format!("`{key}`, in a folder at `outputs/{}.md`{instead}", path_of(key))
    };
    Err(Error::Invalid(format!(
        "this task must give what you did not write under this claim: {}. Nothing was written. Write it there, or say in \
         the note why there is no `{}`, with this name",
        missing.iter().map(one).collect::<Vec<_>>().join("; "),
        missing.iter().map(|key| key.as_str()).collect::<Vec<_>>().join("` and no `")
    )))
}

/// What the file of an artifact ends in when it lies in a folder.
fn ending_of(artifact: &Value) -> String {
    let fact = Fact::new(artifact.clone(), Kind::Derived, Status::Proposed);
    let body = Artifact::read(&fact).and_then(Result::ok).map(|artifact| lay(artifact.body));
    match body {
        Some(Ok(Laid::One(ending, _))) => ending,
        Some(Ok(Laid::Folder(_))) => FOLDER.into(),
        _ => ".md".into(),
    }
}

/// The change that an artifact makes. It rests on the inputs of its task, and names the task.
fn change(
    who: &Who,
    made: &Made,
    holding: Option<&Holding>,
    before: Option<&Record>,
    named: Option<&[Input]>,
    pushed: impl Fn(&Key) -> bool,
) -> Change {
    // A canvas rests on the facts its cards pin, which the shared change path adds to the version. So a plain save
    // leaves out the sources of the version before, and the cards of this one say what it rests on.
    let is_canvas = Artifact::read(&Fact::new(made.artifact.clone(), Kind::Derived, Status::Proposed))
        .and_then(Result::ok)
        .is_some_and(|artifact| matches!(artifact.body, Body::Canvas(_)));
    let rests_on = match holding {
        // What was learned is not worked out from the inputs, so a newer one does not make it stale.
        _ if is_tip(&made.artifact) => Vec::new(),
        Some(holding) => {
            let task = &holding.task;
            // It has what a person refused only to change it.
            let own = |key: &Key| {
                pushed(key) || task.outputs.iter().chain(refused(task)).any(|one| one.key == *key)
            };
            sources(&holding.task.inputs, own)
        }
        None if named.is_some() => Vec::new(),
        None if is_canvas => Vec::new(),
        None => {
            let mut links = before.map(|record| record.fact.rests_on.clone()).unwrap_or_default();
            // The plugin brought the version before, and not this one.
            links.retain(|link| !(Mandate::is_place(&made.key) && Bundle::is_place(&link.key)));
            links
        }
    };
    // Each source once. Both are at their addresses of now, because `led_on` and `Names` led them there. What the task
    // gave stays in the version that it gave.
    let of_task: BTreeSet<Key> = rests_on.iter().map(|link| link.key.clone()).collect();
    let more = named.into_iter().flatten().filter(|one| !of_task.contains(&one.key));
    let more: Vec<Source> = more.map(|one| Source { key: one.key.clone(), version: one.version }).collect();
    let task = holding.map(|holding| Evidence { source: holding.key.to_string(), quote: None });
    let kind = if is_agent(who) || !rests_on.is_empty() || !more.is_empty() {
        Kind::Derived
    } else {
        Kind::Asserted
    };
    let source = |link: Dependency| Source { key: link.key, version: Some(link.version) };
    let keep_sources = !(is_canvas && holding.is_none() && named.is_none());
    let set = Fields {
        value: Some(from_file(&made.artifact, before)),
        kind: Some(kind),
        status: Some(Status::Supported),
        rests_on: keep_sources.then(|| rests_on.into_iter().map(source).chain(more).collect()),
        evidence: Some(task.into_iter().collect()),
        ..Fields::default()
    };
    Change { key: made.key.clone(), saw: made.saw, anew: false, set, made: None }
}

/// An artifact that says which file of a folder outside it is, if the version before did. Whoever changes a page need not
/// know of the folder, and without this it would lose its file.
fn from_file(artifact: &Value, before: Option<&Record>) -> Value {
    let read = |value: &Value| {
        Artifact::read(&Fact::new(value.clone(), Kind::Derived, Status::Proposed)).and_then(Result::ok)
    };
    let file = before.and_then(|before| read(&before.fact.value)?.from_file);
    match (file, read(artifact)) {
        (Some(file), Some(new)) if new.from_file.is_none() => {
            Artifact { from_file: Some(file), ..new }.to_value()
        }
        _ => artifact.clone(),
    }
}

fn is_text(value: &Value) -> bool {
    let fact = Fact::new(value.clone(), Kind::Derived, Status::Proposed);
    matches!(Artifact::read(&fact), Some(Ok(Artifact { body: Body::Markdown(_), .. })))
}

fn is_tip(value: &Value) -> bool {
    mark(value) == Some("_tip")
}

/// Whether the store already holds this, so that an accepted artifact stays accepted.
fn repeats(change: &Change, record: &Record) -> bool {
    let sources = change.set.rests_on.iter().flatten();
    change.set.value.as_ref() == Some(&record.fact.value)
        && sources.map(|source| (&source.key, source.version)).eq(record
            .fact
            .rests_on
            .iter()
            .map(|link| (&link.key, Some(link.version))))
}

/// The name of ours that a value holds, such as `_artifact`, also if it stands beside others.
fn marked(value: &Value) -> Option<&str> {
    if let Some(name) = mark(value) {
        return Some(name);
    }
    let fields = value.as_object().filter(|fields| fields.len() == 1)?;
    fields.keys().next().map(String::as_str).filter(|name| name.starts_with('_'))
}
