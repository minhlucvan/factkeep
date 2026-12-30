//! A page that a task made and that needs a yes: a draft until then, and at its place after it.
//!
//! An agent hands a page in at the place where it should stand. If nothing stands there, the page is kept as a draft that
//! belongs to the task. So the rule for a yes stays as it is: it is about one exact version of what the task gave. The yes
//! writes the page, approves its first version, and lets the task name it instead of the draft, all in one commit.

use std::collections::BTreeSet;

use factkeep_app::fits_their_kinds;
use factkeep_contract::{
    Act, Artifact, At, Dependency, Drafted, Evidence, Expected, Fact, Key, Kind, Mandate, Record, Review,
    State, Status, Store, Task, Version, Write, mark,
};

use crate::Error;
use crate::claiming::Holding;
use crate::following::stand;
use crate::index::{Signer, is_below};
use crate::leaving::is_newest;
use crate::mandates::{Brought, name_in_words};
use crate::shapes::{Judge, Made, Push, Who};
use crate::steps::waits_for;
use crate::team::{Team, is_ours};

/// Where a yes puts a draft.
#[derive(Clone, Copy)]
pub(crate) enum To<'a> {
    /// Where its agent suggested.
    Suggested,
    At(&'a Key),
    /// It stays with its task.
    Nowhere,
}

impl To<'_> {
    fn is_a_place(self) -> bool {
        matches!(self, Self::At(_))
    }
}

/// What a yes to a draft writes beside the decision.
#[derive(Default)]
pub(crate) struct Placed {
    pub writes: Vec<Write>,
    pub expected: Vec<Expected>,
    /// The yes only lets the work go on, because a person has yet to sign it.
    pub is_let_on: bool,
    /// The page.
    pub stands: Option<Dependency>,
    /// The mandates that this hands in, if the page is a plugin.
    pub mandates: Vec<Dependency>,
}

/// Where this yes puts a draft. `None` means that it is no yes to one.
pub(crate) fn to(judge: &Judge) -> Result<Option<To<'_>>, Error> {
    let to = match (&judge.place, judge.leave) {
        (Some(_), true) => {
            return Err(Error::Invalid(
                "a draft cannot stay and go to a place: give `place` or `leave`".into(),
            ));
        }
        (Some(place), false) => To::At(place),
        (None, true) => To::Nowhere,
        (None, false) => To::Suggested,
    };
    if judge.act == Act::Approve && Drafted::task(&judge.key).is_some() {
        return Ok(Some(to));
    }
    match to {
        To::Suggested => Ok(None),
        _ => Err(Error::Invalid(format!(
            "only a yes to a draft says where it goes, and `{}` is none, or this is no yes: leave out `place` and `leave`",
            judge.key
        ))),
    }
}

impl<S: Store> Team<S> {
    /// The same push with each new page of a task that needs a yes, or of an agent on trial, as a draft of that task. The
    /// task learns of them, and needs a yes from then on, whoever ends it. A new page of a step of work that follows a page is
    /// a draft too, until a person signs that work.
    ///
    /// A page that is there already gets a new version as always, because a yes to that changes no other page. So does
    /// all of a run, whose playbook says where each result stands, and the answer of a tool, whose place its question says.
    pub(crate) async fn as_drafts(
        &self,
        push: &Push,
        holding: Option<&mut Holding>,
        is_on_trial: bool,
    ) -> Result<Push, Error> {
        let mut push = push.clone();
        let mut known = Vec::new();
        // In work that follows a page, what an agent calls a new page is no place. A person approved the words that say it.
        let signed = holding.as_ref().and_then(|holding| self.index().signer(&holding.key));
        let waits = |holding: &&mut Holding| {
            signed.is_some() || (holding.task.step.is_none() && (holding.task.needs_yes || is_on_trial))
        };
        if let Some(Holding {
            key: task,
            task: Task { needs_yes, question, drafts, step, outputs, .. },
            ..
        }) = holding.filter(waits)
        {
            let answer = question.as_ref().map(|question| question.answer(task));
            let pages = || push.artifacts.iter().filter(|made| is_drafted(made));
            let there = self.newest(pages().map(|made| made.key.clone()).collect()).await?;
            for made in push.artifacts.iter_mut().filter(|made| is_drafted(made)) {
                let open = |draft: &&Drafted| draft.stands.is_none();
                // What a person put somewhere is a page now, and the same name means that page.
                let is_same = |draft: &&Drafted| draft.stays && draft.place == made.key;
                if let Some(stands) = drafts.iter().find(is_same).and_then(|draft| draft.stands.as_ref()) {
                    made.key.clone_from(&stands.key);
                    continue;
                }
                // Its agent may not know of one that went along with sending the work back. So the same name means that
                // one only if the agent says which version it saw.
                let is_old = |draft: &&Drafted| {
                    draft.key == made.key
                        || (draft.place == made.key && (!draft.went_back || made.saw.is_some()))
                };
                let open: Vec<&Drafted> = drafts.iter().filter(open).filter(is_old).collect();
                let old = open.iter().find(|draft| !draft.went_back).or(open.first());
                let key = match old {
                    Some(draft) => draft.key.clone(),
                    None if made.saw.is_some() || there.contains_key(&made.key) || is_ours(&made.key) => {
                        continue;
                    }
                    None if answer.as_ref() == Some(&made.key) => continue,
                    None => {
                        let key = Drafted::key(task, drafts.len() + 1);
                        let draft = Drafted {
                            key: key.clone(),
                            place: made.key.clone(),
                            stands: None,
                            stays: signed.is_some(),
                            chosen: None,
                            went_back: false,
                        };
                        let nobody = signed.as_ref().filter(|signer| **signer == Signer::Nobody);
                        let goes_to = step.as_ref().zip(nobody);
                        let goes_to =
                            goes_to.and_then(|(step, nobody)| self.index().goes_to(step, &draft, nobody).0);
                        match goes_to {
                            // Nobody signs, so it goes there at once, as a proposal like each page of an agent.
                            Some(place) if outputs.iter().any(|one| one.key == place) => place,
                            Some(place) => self.free_like(&place)?,
                            None => {
                                drafts.push(draft);
                                key
                            }
                        }
                    }
                };
                made.key = key;
            }
            *needs_yes |= signed.is_none() && !drafts.is_empty();
            known = drafts.iter().map(|draft| draft.key.clone()).collect();
        }
        let mut keys = BTreeSet::new();
        for Made { key, .. } in &push.artifacts {
            if Drafted::task(key).is_some() && !known.contains(key) {
                return Err(Error::Invalid(format!(
                    "`{key}` is a draft that only its own task changes: claim that task, or use another key"
                )));
            }
            if !keys.insert(key) {
                return Err(Error::Invalid(format!(
                    "`{key}` is in the push twice, once by the place where it should stand: keep one"
                )));
            }
        }
        Ok(push)
    }

    /// Refuses if this draft stands at a place already, because what a person thinks of it belongs there.
    pub(crate) async fn is_open(&self, draft: &Key) -> Result<(), Error> {
        let missing = || Error::NotFound(draft.clone());
        let (_, task) = self.read_task(&Drafted::task(draft).ok_or_else(missing)?).await?;
        match task.drafts.iter().find(|one| one.key == *draft).ok_or_else(missing)?.stands.as_ref() {
            None => Ok(()),
            Some(stands) => Err(Error::Invalid(format!(
                "a person said yes to `{draft}`, and it stands at `{}` as version {}: say there what you think of it",
                stands.key, stands.version.0
            ))),
        }
    }

    /// Refuses a decision about a draft whose work a person has yet to sign: they see all results at once, and what is
    /// approved before counts for whoever goes by that. Only a step that waits for a yes itself, as that of an agent on trial
    /// does, gets it, and that puts the draft nowhere and approves nothing. Gives what must not have moved so that this holds,
    /// or `None` if the decision only lets the work go on.
    pub(crate) async fn before_the_signature(
        &self,
        who: &Who,
        draft: &Dependency,
        puts_it_somewhere: bool,
    ) -> Result<Option<Vec<Expected>>, Error> {
        let missing = || Error::NotFound(draft.key.clone());
        let of = Drafted::task(&draft.key).ok_or_else(missing)?;
        let (_, task) = self.read_task(&of).await?;
        let Some(step) = &task.step else { return Ok(Some(Vec::new())) };
        // Sending work back opens a signature again, and that writes the run.
        let (version, _) = self.read_run(&step.run).await?;
        self.refresh().await?;
        let signer = self.index().signer(&of);
        let Some(Signer::Later(yes)) = signer else {
            return Ok(Some(vec![Expected { key: step.run.clone(), version: Some(version) }]));
        };
        if !puts_it_somewhere && waits_for(&task).contains(draft) {
            return Ok(None);
        }
        let signer = self.read_task(&yes).await?.1.agent.as_ref().map(name_in_words);
        let index = self.index();
        let page = index.page_of_run(&step.run);
        let page = page.filter(|page| index.id(page).is_some_and(|id| self.reads_page(who, id)));
        let work = match page.and_then(|page| index.title(&page)) {
            Some(title) => format!("the work {title}"),
            None => "the work that it belongs to".to_owned(),
        };
        Err(Error::Invalid(format!(
            "{} signs this with {work}: open it, or send it back there",
            signer.as_deref().unwrap_or("A person")
        )))
    }

    /// What a yes to this version of a draft writes beside the decision.
    pub(crate) async fn placed(&self, who: &Who, draft: &Dependency, to: To<'_>) -> Result<Placed, Error> {
        let missing = || Error::NotFound(draft.key.clone());
        let of = Drafted::task(&draft.key).ok_or_else(missing)?;
        self.is_open(&draft.key).await?;
        let signed = self.before_the_signature(who, draft, to.is_a_place()).await?;
        let is_let_on = signed.is_none();
        let mut signed = signed.unwrap_or_default();
        let (version, mut task) = self.read_task(&of).await?;
        let known = task.drafts.iter().find(|one| one.key == draft.key).ok_or_else(missing)?;
        if task.state != State::Done || !task.outputs.contains(draft) {
            return Err(Error::Invalid(format!(
                "`{of}` is not finished, or gave another version than {} of `{}`: look at the task again",
                draft.version.0, draft.key
            )));
        };
        signed.push(Expected { key: of.clone(), version: Some(version) });
        if is_let_on {
            return Ok(Placed { expected: signed, is_let_on, ..Placed::default() });
        }
        let place = match to {
            To::Nowhere => return Ok(Placed { expected: signed, ..Placed::default() }),
            To::At(place) => place.clone(),
            // The words or a person say where it goes, and that counts with the signature.
            To::Suggested if known.stays => return Ok(Placed { expected: signed, ..Placed::default() }),
            To::Suggested => known.place.clone(),
        };
        let work = task.step.as_ref().and_then(|step| self.index().page_of_run(&step.run));
        let drafts = self.store().history(std::slice::from_ref(&draft.key), At::Latest).await?.pop();
        let mut drafts = drafts.unwrap_or_default().into_iter();
        let record = drafts.find(|record| record.version == draft.version).ok_or_else(missing)?;
        let mut placed = self.put_at(who, &record, &place, work.as_ref()).await?;
        if let Some(stands) = &placed.stands {
            stand(&mut task, draft, stands);
        }
        placed.writes.push(Write::new(of, task.fact()));
        placed.expected.extend(signed);
        Ok(placed)
    }

    /// Writes this version of a draft as a new page, with the yes of this person to it. `work` is the page of the work that
    /// made it.
    pub(crate) async fn put_at(
        &self,
        who: &Who,
        record: &Record,
        place: &Key,
        work: Option<&Key>,
    ) -> Result<Placed, Error> {
        if is_ours(place) {
            return Err(Error::Invalid(format!("`{place}` belongs to Factkeep: choose another place")));
        }
        let decision = Review::decision_key(place);
        let both = [place.clone(), decision.clone()];
        let histories = self.store().history(&both, At::Latest).await?;
        let [there, decisions] = histories.as_slice() else { return Err(Error::NotFound(place.clone())) };
        // Also if that page moved away since. Nobody who made this draft knew of it, so the person chooses. Only what the
        // same draft left in the trash, when a person took their yes back, comes out of it again.
        let from = |one: &Record| {
            let mut sources = one.fact.evidence.iter().filter_map(|from| from.source.split_once('@'));
            sources.any(|(of, _)| of == record.key.as_str())
        };
        let left =
            there.last().filter(|one| one.now() == place && Artifact::is_trashed(&one.fact) && from(one));
        if let Some(newest) = there.last().filter(|_| left.is_none()) {
            return Err(Error::PlaceTaken(newest.now().clone()));
        }
        let mut fact = record.fact.clone();
        self.describe(&mut fact, place, work).await?;
        self.files(place, &fact.value).map_err(|problem| Error::Invalid(format!("`{place}`: {problem}")))?;
        self.fits_its_place(who, place, &fact.value)?;
        let maker = record.by.agent.clone().or_else(|| record.by.person.clone());
        let sources = maker.into_iter().chain([format!("{}@{}", record.key, record.version.0)]);
        fact.evidence.extend(sources.map(|source| Evidence { source, quote: None }));
        fact.status = Status::Supported;
        let last = decisions.last().map(|record| record.version);
        let mut expected = self.unlocked(std::slice::from_ref(place), None).await?;
        expected.extend([
            Expected { key: place.clone(), version: left.map(|left| left.version) },
            Expected { key: decision.clone(), version: last },
        ]);
        let stands = Dependency::new(place.clone(), Version(left.map_or(1, |left| left.version.0 + 1)));
        let brought = self.brought_by(&stands, &fact.value).await?;
        let mut writes = vec![Write::new(place.clone(), fact)];
        // The place can be another one than its agent named, and its kind can say more than when the draft was written.
        fits_their_kinds(self.store(), &writes, Key::clone).await?;
        // A mandate waits there for a yes of its own, after somebody saw what it means at that place.
        if !Mandate::is_place(place) {
            writes.push(Write::new(decision, approved(who, stands.clone())));
        }
        writes.extend(brought.writes);
        expected.extend(brought.expected);
        Ok(Placed { writes, expected, is_let_on: false, stands: Some(stands), mandates: brought.mandates })
    }

    /// The yes of this person to exactly this version, which must still be the newest, with what it hands in.
    pub(crate) async fn yes_to(&self, who: &Who, record: &Record) -> Result<Brought, Error> {
        let about = Dependency::new(record.key.clone(), record.version);
        let decision = Review::decision_key(&record.key);
        if Artifact::asks(&record.fact).is_some() {
            let both = [record.key.clone(), decision];
            let histories = self.store().history(&both, At::Latest).await?;
            let [versions, decisions] = histories.as_slice() else {
                return Err(Error::NotFound(record.key.clone()));
            };
            is_newest(&record.key, record.version, versions)?;
            let done = self.page_answered(who, &record.key, (versions, decisions), Act::Approve).await?;
            return Ok(Brought { writes: done.writes, expected: done.expected, ..Brought::default() });
        }
        let decisions = self.history(std::slice::from_ref(&decision)).await?.pop().unwrap_or_default();
        let mut yes = self.brought_by(&about, &record.fact.value).await?;
        yes.expected.extend([
            Expected { key: record.key.clone(), version: Some(record.version) },
            Expected { key: decision.clone(), version: decisions.last().map(|record| record.version) },
        ]);
        // Another page stood here, and what people said about it went along.
        let anew = !record.before.is_empty();
        yes.writes.push(Write { anew, ..Write::new(decision, approved(who, about)) });
        Ok(yes)
    }

    /// What the approvals of drafts among these writes do. Each draft goes where its agent suggested.
    pub(crate) async fn placed_by(&self, who: &Who, writes: &[Write]) -> Result<Placed, Error> {
        let mut all = Placed::default();
        for Write { key, fact, .. } in writes.iter().filter(|write| write.from.is_none()) {
            let said = Review::read(fact).and_then(Result::ok);
            if said.as_ref().is_some_and(|said| said.act == Act::LetOn) {
                return Err(Error::Invalid(LET_ON_BY_HAND.into()));
            }
            let draft = Review::decides(key).filter(|of| Drafted::task(of).is_some());
            let Some(of) = draft.filter(|_| said.is_some_and(|said| said.act == Act::Approve)) else {
                continue;
            };
            let Some(about) = self.index().names.about(&of, &fact.rests_on) else { continue };
            let placed = self.placed(who, &about, To::Suggested).await?;
            if placed.is_let_on {
                return Err(Error::Invalid(LET_ON_BY_HAND.into()));
            }
            if placed.writes.iter().any(|new| all.writes.iter().chain(writes).any(|one| one.key == new.key)) {
                return Err(Error::Invalid(
                    "two drafts of one task, or two for one place, cannot get a yes in one commit: approve them one by \
                     one"
                    .into(),
                ));
            }
            all.writes.extend(placed.writes);
            all.expected.extend(placed.expected);
        }
        Ok(all)
    }
}

/// Why nobody writes such a decision as a fact: it would say that a result is approved, or that a page is no result.
const LET_ON_BY_HAND: &str = "a yes to a result whose work is not signed yet only lets that work go on, and Factkeep writes \
                              that itself: say yes with `factkeep team approve`, or on its page";

pub(crate) fn approved(who: &Who, about: Dependency) -> Fact {
    let said = Review::new(Act::Approve, who.name.to_string());
    let mut yes = Fact::new(said.to_value(), Kind::Asserted, Status::Supported);
    yes.rests_on = vec![about];
    yes
}

/// Whether this is a draft of a task.
pub(crate) fn is_draft(key: &Key) -> bool {
    is_below(key, Drafted::SCOPE)
}

/// Whether this is a page, and not a tip. A mandate waits for a yes where it stands, so it is never a draft before.
fn is_drafted(Made { key, artifact, .. }: &Made) -> bool {
    mark(artifact) == Some("_artifact") && !Mandate::is_place(key)
}
