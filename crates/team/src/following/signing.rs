//! The yes of a person to what the steps before it made, and where each result goes.
//!
//! A signature names every result with its version and its place. So what happens is what the person saw, also if someone
//! changed a result or chose another place in the same moment.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Act, Artifact, Chosen, Dependency, Drafted, Expected, Key, Record, State, Store, Task, Version, Write,
};
use factkeep_core::OnlyPeople;

use super::doing::Free;
use crate::asking::too_long;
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

            // What came before an earlier yes was signed with that one.
            let last = before.values().filter(|one| is_yes(one)).map(|one| one.number).max();
            let is_skipped =
                |one: &Task| one.step.as_ref().is_some_and(|step| run.skipped.contains_key(&step.name));
            let mut makers = before;
            makers.retain(|_, one| last.is_none_or(|last| one.number > last) && !is_skipped(one));
            let results = self.results_of(&makers).await?;
            is_all(&named, &results)?;

            let page = self.index().page_of_run(&ask.run);
            let (mut writes, mut places) = (Vec::new(), BTreeSet::new());
            let mut placed: BTreeSet<Key> = BTreeSet::new();
            for (at, record) in &results {
                let place = named.get(at).and_then(|one| one.place.as_ref());
                let maker = makers.iter_mut().find(|(_, one)| open_draft(one, at).is_some());
                let (write, unmoved) = self.yes_to(who, record).await?;
                writes.push(write);
                unmoved_too(unmoved);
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
                let (put, unmoved) = self.put_at(who, record, place, page.as_ref()).await?;
                writes.extend(put);
                unmoved_too(unmoved);
                stand(made, &Dependency::new(at.clone(), record.version), place);
                placed.insert(maker.clone());
            }
            writes.extend(
                makers
                    .iter()
                    .filter(|(key, _)| placed.contains(*key))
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
            let (_, run) = self.read_run(&ask.run).await?;
            let of = Drafted::task(&ask.result).filter(|of| run.tasks.values().any(|task| task == of));
            let Some(of) = of.filter(|_| run.page.is_some()) else {
                return Err(Error::Invalid(format!("`{}` is no draft of this work", ask.result)));
            };
            self.is_open(&ask.result).await?;
            let (version, mut task) = self.read_task(&of).await?;
            if self.index().is_signed_later(&of) != Some(true) {
                self.place_now(who, ask).await?;
                return self.story(&ask.run).await;
            }
            if task.state != State::Done {
                return Err(Error::Invalid(format!("the step that makes `{}` is not over yet", ask.result)));
            }
            let output = task.outputs.iter().find(|one| one.key == ask.result);
            if output.is_none_or(|one| one.version != ask.saw) {
                let now = output.map(|one| one.version);
                return Err(Error::Conflict(vec![Moved {
                    key: ask.result.clone(),
                    saw: Some(ask.saw),
                    now,
                }]));
            }
            if let Some(draft) = task.drafts.iter_mut().find(|draft| draft.key == ask.result) {
                draft.chosen = Some(Chosen { place: ask.place.clone(), by: who.name.to_string() });
            }
            let expected = vec![Expected { key: of.clone(), version: Some(version) }];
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

    /// The pages that these tasks gave, each at its newest version. A fact keeps its own yes, and what is in the trash is no
    /// result.
    async fn results_of(&self, makers: &BTreeMap<Key, Task>) -> Result<BTreeMap<Key, Record>, Error> {
        let keys = makers.values().flat_map(|task| &task.outputs).map(|output| output.key.clone());
        let mut found = self.newest(keys.collect()).await?;
        found.retain(|_, record| {
            Artifact::read(&record.fact).is_some() && !Artifact::is_trashed(&record.fact)
        });
        Ok(found)
    }
}

fn is_yes(task: &Task) -> bool {
    task.step.as_ref().is_some_and(|step| step.is_yes)
}

/// The draft at this key, if this task made it and it stands nowhere yet.
fn open_draft<'a>(task: &'a Task, key: &Key) -> Option<&'a Drafted> {
    task.drafts.iter().find(|draft| draft.key == *key && draft.stands.is_none())
}

/// Lets a task name the page instead of its draft.
pub(crate) fn stand(task: &mut Task, draft: &Dependency, place: &Key) {
    let stands = Dependency::new(place.clone(), Version(1));
    task.outputs
        .iter_mut()
        .filter(|output| output.key == draft.key)
        .for_each(|output| output.clone_from(&stands));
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
