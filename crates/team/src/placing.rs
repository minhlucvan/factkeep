//! A page that a task made and that needs a yes: a draft until then, and at its place after it.
//!
//! An agent hands a page in at the place where it should stand. If nothing stands there, the page is kept as a draft that
//! belongs to the task. So the rule for a yes stays as it is: it is about one exact version of what the task gave. The yes
//! writes the page, approves its first version, and lets the task name it instead of the draft, all in one commit.

use std::collections::BTreeSet;

use factkeep_contract::{
    Act, At, Dependency, Drafted, Evidence, Expected, Fact, Key, Kind, Mandate, Review, State, Status, Store,
    Task, Write, mark,
};

use crate::Error;
use crate::claiming::Holding;
use crate::index::is_below;
use crate::shapes::{Judge, Made, Push, Who};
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

/// What a yes to a draft writes beside the decision.
#[derive(Default)]
pub(crate) struct Placed {
    pub writes: Vec<Write>,
    pub expected: Vec<Expected>,
    /// The page.
    pub stands: Option<Dependency>,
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
    /// task learns of them, and needs a yes from then on, whoever ends it.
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
        let waits =
            |holding: &&mut Holding| holding.task.step.is_none() && (holding.task.needs_yes || is_on_trial);
        if let Some(Holding { key: task, task: Task { needs_yes, question, drafts, .. }, .. }) =
            holding.filter(waits)
        {
            let answer = question.as_ref().map(|question| question.answer(task));
            let pages = || push.artifacts.iter().filter(|made| is_drafted(made));
            let there = self.newest(pages().map(|made| made.key.clone()).collect()).await?;
            for made in push.artifacts.iter_mut().filter(|made| is_drafted(made)) {
                let open = |draft: &&Drafted| draft.stands.is_none();
                let old =
                    drafts.iter().filter(open).find(|draft| draft.key == made.key || draft.place == made.key);
                let key = match old {
                    Some(draft) => draft.key.clone(),
                    None if made.saw.is_some() || there.contains_key(&made.key) || is_ours(&made.key) => {
                        continue;
                    }
                    None if answer.as_ref() == Some(&made.key) => continue,
                    None => {
                        let key = Drafted::key(task, drafts.len() + 1);
                        drafts.push(Drafted { key: key.clone(), place: made.key.clone(), stands: None });
                        key
                    }
                };
                made.key = key;
            }
            *needs_yes |= !drafts.is_empty();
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

    /// What a yes to this version of a draft writes beside the decision.
    pub(crate) async fn placed(&self, who: &Who, draft: &Dependency, to: To<'_>) -> Result<Placed, Error> {
        let missing = || Error::NotFound(draft.key.clone());
        let of = Drafted::task(&draft.key).ok_or_else(missing)?;
        self.is_open(&draft.key).await?;
        let (version, mut task) = self.read_task(&of).await?;
        let known = task.drafts.iter_mut().find(|one| one.key == draft.key).ok_or_else(missing)?;
        let output = task.outputs.iter_mut().find(|output| *output == draft);
        let Some(output) = output.filter(|_| task.state == State::Done) else {
            return Err(Error::Invalid(format!(
                "`{of}` is not finished, or gave another version than {} of `{}`: look at the task again",
                draft.version.0, draft.key
            )));
        };
        let unmoved = Expected { key: of.clone(), version: Some(version) };
        let place = match to {
            To::Nowhere => return Ok(Placed { expected: vec![unmoved], ..Placed::default() }),
            To::At(place) => place.clone(),
            To::Suggested => known.place.clone(),
        };
        if is_ours(&place) {
            return Err(Error::Invalid(format!("`{place}` belongs to Factkeep: choose another place")));
        }
        let decision = Review::decision_key(&place);
        let both = [draft.key.clone(), place.clone(), decision.clone()];
        let histories = self.store().history(&both, At::Latest).await?;
        let [drafts, there, decisions] = histories.as_slice() else { return Err(missing()) };
        // Also if that page moved away since. Nobody who made this draft knew of it, so the person chooses.
        if let Some(newest) = there.last() {
            return Err(Error::PlaceTaken(newest.now().clone()));
        }
        let record = drafts.iter().find(|record| record.version == draft.version).ok_or_else(missing)?;
        let mut fact = record.fact.clone();
        self.files(&place, &fact.value).map_err(|problem| Error::Invalid(format!("`{place}`: {problem}")))?;
        self.fits_its_place(who, &place, &fact.value)?;
        let maker = record.by.agent.clone().or_else(|| record.by.person.clone());
        let sources = maker.into_iter().chain([format!("{}@{}", draft.key, draft.version.0)]);
        fact.evidence.extend(sources.map(|source| Evidence { source, quote: None }));
        fact.status = Status::Supported;

        let stands = Dependency::new(place.clone(), factkeep_contract::Version(1));
        output.clone_from(&stands);
        known.stands = Some(stands.clone());
        let said = Review { act: Act::Approve, at: None, by: who.name.to_string(), seal: None };
        let mut yes = Fact::new(said.to_value(), Kind::Asserted, Status::Supported);
        yes.rests_on = vec![stands.clone()];
        let last = decisions.last().map(|record| record.version);
        let mut expected = self.unlocked(std::slice::from_ref(&place), None).await?;
        expected.extend([
            unmoved,
            Expected { key: place.clone(), version: None },
            Expected { key: decision.clone(), version: last },
        ]);
        let mut writes = vec![Write::new(place.clone(), fact), Write::new(of, task.fact())];
        // A mandate waits there for a yes of its own, after somebody saw what it means at that place.
        if !Mandate::is_place(&place) {
            writes.insert(1, Write::new(decision, yes));
        }
        Ok(Placed { writes, expected, stands: Some(stands) })
    }

    /// What the approvals of drafts among these writes do. Each draft goes where its agent suggested.
    pub(crate) async fn placed_by(&self, who: &Who, writes: &[Write]) -> Result<Placed, Error> {
        let mut all = Placed::default();
        for Write { key, fact, .. } in writes.iter().filter(|write| write.from.is_none()) {
            let said = Review::read(fact).and_then(Result::ok);
            let draft = Review::decides(key).filter(|of| Drafted::task(of).is_some());
            let Some(of) = draft.filter(|_| said.is_some_and(|said| said.act == Act::Approve)) else {
                continue;
            };
            let Some(about) = self.index().names.about(&of, &fact.rests_on) else { continue };
            let placed = self.placed(who, &about, To::Suggested).await?;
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

/// Whether this is a draft of a task.
pub(crate) fn is_draft(key: &Key) -> bool {
    is_below(key, Drafted::SCOPE)
}

/// Whether this is a page, and not a tip. A mandate waits for a yes where it stands, so it is never a draft before.
fn is_drafted(Made { key, artifact, .. }: &Made) -> bool {
    mark(artifact) == Some("_artifact") && !Mandate::is_place(key)
}
