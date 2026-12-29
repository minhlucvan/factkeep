//! The yes of a person to what the steps before it made, and where each result goes.
//!
//! A signature names every result with its version and its place. So what happens is what the person saw, also if someone
//! changed a result or chose another place in the same moment.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Act, Artifact, Chosen, Dependency, Drafted, Expected, Fact, Key, Mandate, Record, Run, State, Store,
    Task, Version, Write,
};
use factkeep_core::{OnlyPeople, Signs, is_left_out, signed_at, step_is_over};

use super::doing::Free;
use crate::asking::too_long;
use crate::index::Signer;
use crate::placing::is_draft;
use crate::shapes::{Judge, PlaceResult, Role, RunStory, Sign, Signed, Who};
use crate::team::{ROUNDS, Team, is_ours};
use crate::{Error, Moved};

impl<S: Store> Team<S> {
    /// Signs the yes that a step is: approves each result, puts it at its place, and ends the step, all in one commit.
    /// Needs `approve`, and the person whose step it is.
    pub async fn sign(&self, who: &Who, ask: &Sign) -> Result<RunStory, Error> {
        self.may_work(who, OnlyPeople::Sign.words()).await?;
        too_long(&ask.note, "the note")?;
        let named = named(&ask.results)?;
        for _ in 0..ROUNDS {
            let free = self.free_step(&ask.run, &ask.step).await?;
            may_sign(who, &ask.step, &free)?;
            self.may_as_a_person(who, OnlyPeople::Sign)?;
            let (before, more) = self.its_turn(&free).await?;
            let Free { run, key, mut task, unmoved, .. } = free;
            let mut expected: BTreeMap<Key, Option<Version>> = BTreeMap::new();
            let mut unmoved_too = |all: Vec<Expected>| {
                expected.extend(all.into_iter().map(|one| (one.key, one.version)));
            };
            unmoved_too(unmoved);
            unmoved_too(more);

            let (mut makers, more) = self.makers(&run, &ask.run, before).await?;
            unmoved_too(more);
            let (results, more) = self.results_of(&run, &mut makers).await?;
            unmoved_too(more);
            is_all(&named, &results)?;

            let page = self.index().page_of_run(&ask.run);
            let (mut writes, mut places) = (Vec::new(), BTreeSet::new());
            let mut changed: BTreeSet<Key> = BTreeSet::new();
            for (at, record) in &results {
                let place = named.get(at).and_then(|one| one.place.as_ref());
                let mut maker = makers.iter_mut().find(|(_, one)| open_draft(one, at).is_some());
                let yes = self.yes_to(who, record).await?;
                writes.extend(yes.writes);
                unmoved_too(yes.expected);
                if let Some((key, made)) = &mut maker
                    && takes_in(made, &Dependency::new(at.clone(), record.version))
                {
                    changed.insert((*key).clone());
                }
                let Some(place) = place else { continue };
                let Some((maker, made)) = maker else {
                    return Err(Error::Invalid(format!(
                        "`{at}` is a page that is there already, so it goes to no other place: leave out `place`"
                    )));
                };
                if !places.insert(place) {
                    return Err(Error::Invalid(format!(
                        "two results cannot both go to `{place}`: choose another place for one of them"
                    )));
                }
                let put = self.put_at(who, record, place, page.as_ref()).await?;
                writes.extend(put.writes);
                unmoved_too(put.expected);
                if let Some(stands) = &put.stands {
                    stand(made, &Dependency::new(at.clone(), record.version), stands);
                }
                changed.insert(maker.clone());
            }
            writes.extend(
                makers
                    .iter()
                    .filter(|(key, _)| changed.contains(*key))
                    .map(|(key, one)| Write::new(key.clone(), one.fact())),
            );
            self.end_by_hand(who, &mut task, &ask.note);
            writes.push(Write::new(key, task.fact()));
            let expected = expected.into_iter().map(|(key, version)| Expected { key, version });
            if self.commit(who, writes, expected.collect()).await?.is_some() {
                return self.story(&ask.run).await;
            }
        }
        Err(Error::Busy)
    }

    /// Says where a result goes. While a person still has to sign, this is a choice, and any person who may write can make
    /// it. After that the result goes there at once, with the yes that this needs.
    pub async fn place_result(&self, who: &Who, ask: &PlaceResult) -> Result<RunStory, Error> {
        self.may_as_a_person(who, OnlyPeople::PlaceResult)?;
        if let Some(place) = ask.place.as_ref().filter(|place| is_ours(place)) {
            return Err(Error::Invalid(format!("`{place}` belongs to Factkeep: choose another place")));
        }
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let (_, run) = self.read_run(&ask.run).await?;
            let is_its = |of: &Key| run.page.is_some() && self.index().tasks_of(&ask.run, None).contains(of);
            let Some(of) = Drafted::task(&ask.result).filter(is_its) else {
                return Err(Error::Invalid(format!("`{}` is no draft of this work", ask.result)));
            };
            self.is_open(&ask.result).await?;
            let (version, mut task) = self.read_task(&of).await?;
            let went_back = open_draft(&task, &ask.result).is_some_and(|draft| draft.went_back);
            if went_back && !self.index().is_brought(&ask.run, &ask.result) {
                return Err(no_result(&ask.result));
            }
            let signer = self.index().signer(&of);
            let Some(Signer::Later(yes)) = signer else {
                self.place_now(who, ask).await?;
                return self.story(&ask.run).await;
            };
            let (yes_at, signing) = self.read_task(&yes).await?;
            if step_is_over(&signing.state, false) {
                // Someone signed or dropped it since the index looked.
                continue;
            }
            if task.state != State::Done {
                return Err(Error::Invalid(format!("the step that makes `{}` is not over yet", ask.result)));
            }
            let output = task.outputs.iter().find(|one| one.key == ask.result).map(|one| one.version);
            let now = if went_back { self.index().newest(&ask.result) } else { output };
            if now != Some(ask.saw) {
                return Err(Error::Conflict(vec![Moved {
                    key: ask.result.clone(),
                    saw: Some(ask.saw),
                    now,
                }]));
            }
            if let Some(draft) = task.drafts.iter_mut().find(|draft| draft.key == ask.result) {
                draft.chosen = Some(Chosen { place: ask.place.clone(), by: who.name.to_string() });
            }
            // After the signature nobody would follow this choice. A skip and a stop end the task of the yes too.
            let expected = [(of.clone(), version), (yes, yes_at)];
            let expected = expected.map(|(key, version)| Expected { key, version: Some(version) }).into();
            if self.commit(who, vec![Write::new(of, task.fact())], expected).await?.is_some() {
                return self.story(&ask.run).await;
            }
        }
        Err(Error::Busy)
    }

    /// Puts a result somewhere that nobody will sign any more. That is a yes to it.
    async fn place_now(&self, who: &Who, ask: &PlaceResult) -> Result<(), Error> {
        self.may(who, Role::Approve, "putting a result at its place")?;
        if ask.place.is_none() {
            return Err(Error::Invalid(format!(
                "`{}` stays with the work already: name a place",
                ask.result
            )));
        }
        let judge = Judge {
            key: ask.result.clone(),
            saw: ask.saw,
            act: Act::Approve,
            text: String::new(),
            at: None,
            unmoved: Vec::new(),
            place: ask.place.clone(),
            leave: false,
        };
        self.review(who, &judge).await.map(|_| ())
    }

    /// The tasks whose results the next yes of this work is about, if these are the steps before it, and what must not have
    /// moved so that this holds. What a step split off is among them once it is done.
    async fn makers(
        &self,
        run: &Run,
        key: &Key,
        before: BTreeMap<Key, Task>,
    ) -> Result<(BTreeMap<Key, Task>, Vec<Expected>), Error> {
        let mut steps: Vec<(&Key, &Task)> = before.iter().collect();
        steps.sort_by_key(|(_, task)| task.number);
        let stand = steps.iter().filter_map(|(_, task)| {
            let step = task.step.as_ref()?;
            let is_left_out = is_left_out(&task.state, run.skipped.contains_key(&step.name));
            Some(Signs { is_yes: step.is_yes, is_left_out })
        });
        let stand: Vec<Signs> = stand.chain([Signs { is_yes: true, is_left_out: false }]).collect();
        let its = steps.iter().enumerate().filter(|(at, _)| signed_at(&stand, *at) == Some(steps.len()));
        let its = its.filter_map(|(_, (key, task))| Some(((*key).clone(), task.step.as_ref()?.name.clone())));
        let (its, names): (BTreeSet<Key>, Vec<String>) = its.unzip();
        let mut makers = before;
        makers.retain(|key, _| its.contains(key));

        self.refresh().await?;
        let mut parts: BTreeSet<Key> = self.index().tasks_of(key, Some(&names)).into_iter().collect();
        parts.retain(|key| !its.contains(key));
        let mut unmoved = Vec::new();
        for (key, record) in self.newest(parts).await? {
            let Some(part) = self.task_in(&record).filter(|part| part.state == State::Done) else { continue };
            unmoved.push(Expected { key: key.clone(), version: Some(record.version) });
            makers.insert(key, part);
        }
        Ok((makers, unmoved))
    }

    /// The pages that these tasks gave, each at its newest version. A fact keeps its own yes, and what is in the trash is no
    /// result. A mandate needs a yes of its own, after somebody saw what it means where it stands.
    ///
    /// What went along with sending the work back is a result only if one of these rests on it. Then its task is a maker too.
    async fn results_of(
        &self,
        run: &Run,
        makers: &mut BTreeMap<Key, Task>,
    ) -> Result<(BTreeMap<Key, Record>, Vec<Expected>), Error> {
        let keys = makers.values().flat_map(|task| &task.outputs).map(|output| output.key.clone());
        let mut found = self.newest(keys.collect()).await?;
        let mut unmoved = Vec::new();
        let mut left: BTreeSet<Key> = found.values().flat_map(|record| drafts_under(&record.fact)).collect();
        while let Some(draft) = left.pop_first() {
            let Some(of) = Drafted::task(&draft).filter(|of| run.tasks.values().any(|task| task == of))
            else {
                continue;
            };
            let went_back = |task: &Task| open_draft(task, &draft).is_some_and(|draft| draft.went_back);
            if found.contains_key(&draft) || makers.get(&of).is_some_and(|task| !went_back(task)) {
                continue;
            }
            if let Entry::Vacant(new) = makers.entry(of) {
                let of = new.key().clone();
                let (version, task) = self.read_task(&of).await?;
                if !went_back(&task) {
                    continue;
                }
                unmoved.push(Expected { key: of, version: Some(version) });
                new.insert(task);
            }
            let brought = self.newest([draft].into()).await?;
            left.extend(brought.values().flat_map(|record| drafts_under(&record.fact)));
            found.extend(brought);
        }
        found.retain(|key, record| {
            !Mandate::is_place(key)
                && Artifact::read(&record.fact).is_some()
                && !Artifact::is_trashed(&record.fact)
        });
        Ok((found, unmoved))
    }
}

/// The drafts that this rests on or cites.
pub(crate) fn drafts_under(fact: &Fact) -> BTreeSet<Key> {
    let cites = Artifact::read(fact).and_then(Result::ok).map(|page| page.cites).unwrap_or_default();
    let keys = fact.rests_on.iter().map(|link| &link.key).chain(cites.iter().map(|cite| &cite.key));
    keys.filter(|key| is_draft(key)).cloned().collect()
}

/// Why nobody says yes to a draft that went along with sending the work back.
fn no_result(draft: &Key) -> Error {
    Error::Invalid(format!(
        "`{draft}` came with sending the work back, so it is no result, and no yes is about it: whoever has its step can \
         hand it in again"
    ))
}

/// Makes a draft that went along with sending the work back a result of its task. Gives whether it was one.
fn takes_in(task: &mut Task, draft: &Dependency) -> bool {
    let Some(one) = task.drafts.iter_mut().find(|one| one.key == draft.key && one.went_back) else {
        return false;
    };
    one.went_back = false;
    task.outputs.push(draft.clone());
    true
}

/// The draft at this key, if this task made it and it stands nowhere yet.
fn open_draft<'a>(task: &'a Task, key: &Key) -> Option<&'a Drafted> {
    task.drafts.iter().find(|draft| draft.key == *key && draft.stands.is_none())
}

/// Lets a task name the page instead of its draft.
pub(crate) fn stand(task: &mut Task, draft: &Dependency, stands: &Dependency) {
    task.outputs
        .iter_mut()
        .filter(|output| output.key == draft.key)
        .for_each(|output| output.clone_from(stands));
    task.drafts
        .iter_mut()
        .filter(|one| one.key == draft.key)
        .for_each(|one| one.stands = Some(stands.clone()));
}

/// What a signature names, by its key.
fn named(results: &[Signed]) -> Result<BTreeMap<&Key, &Signed>, Error> {
    let mut named = BTreeMap::new();
    for one in results {
        if named.insert(&one.key, one).is_some() {
            return Err(Error::Invalid(format!("the signature names `{}` twice: keep one", one.key)));
        }
    }
    Ok(named)
}

/// Refuses a signature that names an older version, forgets a result, or names something else.
fn is_all(named: &BTreeMap<&Key, &Signed>, results: &BTreeMap<Key, Record>) -> Result<(), Error> {
    if let Some(other) = named.keys().find(|key| !results.contains_key(**key)) {
        return Err(Error::Invalid(format!(
            "`{other}` is no result that waits for this yes: read the work again, and leave it out"
        )));
    }
    let moved = results.iter().filter_map(|(key, record)| {
        let saw = named.get(key).map(|one| one.saw);
        (saw != Some(record.version)).then(|| Moved { key: key.clone(), saw, now: Some(record.version) })
    });
    let moved: Vec<Moved> = moved.collect();
    if moved.is_empty() { Ok(()) } else { Err(Error::Conflict(moved)) }
}

/// Whether this step is the yes of this person. Whoever is refused hears whose it is, an agent too.
fn may_sign(who: &Who, step: &str, free: &Free) -> Result<(), Error> {
    if !free.is_yes {
        return Err(Error::Invalid(format!("the step `{step}` is no yes, so nobody signs it")));
    }
    match &free.task.agent {
        None => Err(Error::Invalid(format!("the step `{step}` names nobody: say first who signs"))),
        Some(other) if *other != who.name => Err(Error::Invalid(format!(
            "{} is for `{other}` here: ask them, or let a person give the step to someone else",
            OnlyPeople::Sign.words()
        ))),
        Some(_) => Ok(()),
    }
}
