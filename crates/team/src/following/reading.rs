//! Reading the steps of a page, deciding on them, and whether the words changed since.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Artifact, At, Body, Dependency, Expected, FactId, Key, PageRead, Record, Review, Stands, Steps, Store,
    Version, Write,
};
use factkeep_core::{
    Approval, LinkedPage, OnlyPeople, Someone, approval, counted_at, links, read_steps, same_words, verdicts,
};

use crate::index::{Index, by_a_person};
use crate::members::{ONLY_READS, is_an_agent};
use crate::shapes::{
    Around, DecideSteps, Judge, PageAt, PageSteps, ReadFrom, ReadSteps, Role, StepsAt, UnsureStep, Verdict,
    Who,
};
use crate::team::{ROUNDS, Team};
use crate::{Error, Moved};

/// The steps of a page with all that was decided about them.
pub(super) struct Known {
    pub page: Record,
    pub id: FactId,
    /// Every version that was read, the oldest first.
    pub versions: Vec<(Version, Steps)>,
    pub approved: Option<Version>,
    /// The newest one that a person said yes or no to.
    pub decided: Option<Version>,
    /// The newest version of the decision itself.
    decision: Option<Version>,
}

impl Known {
    fn at(&self, version: Option<Version>, index: &Index) -> Option<StepsAt> {
        let (version, steps) = self.versions.iter().find(|(at, _)| Some(*at) == version)?;
        let nobody_signs = index.nobody_signs(&steps.steps);
        Some(StepsAt { version: *version, steps: steps.clone(), nobody_signs })
    }

    /// What must stay as it is, so that the same steps count.
    pub fn unmoved(&self) -> Expected {
        Expected { key: Review::decision_key(&Steps::key(&self.id)), version: self.decision }
    }

    /// What people call the page.
    pub fn title(&self) -> String {
        let page = Artifact::read(&self.page.fact).and_then(Result::ok);
        page.map_or_else(|| self.page.key.to_string(), |page| page.title)
    }

    /// How much work stands at each approved step, and how much at none of them.
    fn counted(&self, standing: &[(Dependency, usize)]) -> (Vec<usize>, usize) {
        let of = |version: Option<Version>| self.versions.iter().find(|(at, _)| Some(*at) == version);
        let approved = of(self.approved).map(|(_, steps)| steps.steps.as_slice()).unwrap_or_default();
        let (mut at, mut beside) = (vec![0; approved.len()], 0);
        for (began, place) in standing {
            let step = of(Some(began.version)).and_then(|(_, steps)| steps.steps.get(*place));
            match step.and_then(|step| counted_at(*place, step, approved)) {
                Some(place) => at[place] += 1,
                None => beside += 1,
            }
        }
        (at, beside)
    }

    fn page_at(&self) -> PageAt {
        PageAt { id: Some(self.id.clone()), key: self.page.key.clone(), version: self.page.version }
    }
}

impl<S: Store> Team<S> {
    /// Reads the steps of a page from its words, and lets them wait for a yes. If they are there already, or if this is a
    /// try, nothing is written. Needs `work`.
    pub async fn read_steps(&self, who: &Who, ask: &ReadSteps, around: &Around) -> Result<ReadFrom, Error> {
        self.may_work(who, "reading the steps of a page").await?;
        for _ in 0..ROUNDS {
            let known = self.known_steps(&ask.key).await?;
            if let Some(saw) = ask.saw.filter(|saw| *saw != known.page.version) {
                let moved = Moved { key: ask.key.clone(), saw: Some(saw), now: Some(known.page.version) };
                return Err(Error::Conflict(vec![moved]));
            }
            let text = words(&known.page)?;
            let members = self.members_now(&around.people);
            let (linked, pages) = self.linked(&text, around, &members).await?;
            let read = read_steps(&text, &members, &linked)
                .map_err(|problem| Error::Invalid(format!("`{}`: {problem}", ask.key)))?;
            let from = read.from.iter().filter(|id| **id != known.id).filter_map(|id| pages.get(id));
            let from: Vec<&Record> = std::iter::once(&known.page).chain(from).collect();
            let read_from = from
                .iter()
                .filter_map(|record| Some(PageRead { page: record.id.clone()?, version: record.version }));
            let steps = Steps {
                read_from: read_from.collect(),
                lead: read.lead,
                steps: read.steps,
                read_by: who.name.to_string(),
                read_at: self.now(),
            };
            let unsure = read.unsure.into_iter().map(|one| UnsureStep { step: one.step + 1, why: one.why });
            let mut unsure: Vec<UnsureStep> = unsure.collect();
            unsure.extend(self.may_never_do(&steps).await?);
            unsure.sort_by_key(|one| one.step);
            let mut answer = ReadFrom {
                page: known.page_at(),
                nobody_signs: self.index().nobody_signs(&steps.steps),
                steps,
                version: None,
                is_new: true,
                unsure,
            };
            if let Some((version, last)) = known.versions.last()
                && self.says_the_same(last, &answer.steps).await?
            {
                answer = ReadFrom { steps: last.clone(), version: Some(*version), is_new: false, ..answer };
            }
            if ask.is_try || !answer.is_new {
                return Ok(answer);
            }
            let key = Steps::key(&known.id);
            let mut expected = self.in_scope(who, std::slice::from_ref(&ask.key), None).await?;
            expected.extend(
                from.iter().map(|record| Expected { key: record.key.clone(), version: Some(record.version) }),
            );
            let last = known.versions.last().map(|(version, _)| *version);
            expected.push(Expected { key: key.clone(), version: last });
            if let Some(done) = self.commit(who, vec![Write::new(key, answer.steps.fact())], expected).await?
            {
                return Ok(ReadFrom { version: done.versions.first().copied(), ..answer });
            }
        }
        Err(Error::Busy)
    }

    /// Says yes or no to the steps of a page, at the version that was shown. New work follows only what has a yes. The page
    /// itself gets none by it. Needs `approve`, and an agent never has it.
    pub async fn decide_steps(&self, who: &Who, ask: &DecideSteps) -> Result<PageSteps, Error> {
        self.may(who, Role::Approve, OnlyPeople::Decide.words())?;
        let known = self.known_steps(&ask.key).await?;
        if !known.versions.iter().any(|(version, _)| *version == ask.saw) {
            return Err(Error::Invalid(format!(
                "the steps of `{}` have no version {}: name the version that you read",
                ask.key, ask.saw.0
            )));
        }
        let steps = known.versions.iter().find(|(version, _)| *version == ask.saw).map(|(_, steps)| steps);
        if let (Some(steps), Verdict::Approve) = (steps, ask.what)
            && let Some(UnsureStep { step, why }) = self.may_never_do(steps).await?.into_iter().next()
        {
            return Err(Error::Invalid(format!(
                "step {step} cannot begin: {why}. Then read the steps again"
            )));
        }
        let judge = Judge {
            key: Steps::key(&known.id),
            saw: ask.saw,
            act: ask.what.into(),
            text: ask.text.clone(),
            at: None,
            unmoved: Vec::new(),
            place: None,
            leave: false,
        };
        self.review(who, &judge).await?;
        self.steps(who, &ask.key).await
    }

    /// The steps whose agent may do none, each with what to do.
    async fn may_never_do(&self, steps: &Steps) -> Result<Vec<UnsureStep>, Error> {
        self.refresh().await?;
        let mut all = Vec::new();
        for (place, step) in steps.steps.iter().enumerate() {
            let Some(who) = step.who.as_ref().filter(|who| is_an_agent(who)) else { continue };
            // One whose place nobody can read gets no work either, and says so itself.
            if self.handbook(who).await.is_ok_and(|book| book.only_sees()) {
                let name = who.as_str().rsplit('/').next().unwrap_or_default();
                let why = format!(
                    "{name} {ONLY_READS}: write who else does it, or give {name} a place that writes"
                );
                all.push(UnsureStep { step: place + 1, why });
            }
        }
        Ok(all)
    }

    /// The steps of a page: those that count, those that wait, and whether the words are others by now. Needs `read`.
    pub async fn steps(&self, who: &Who, key: &Key) -> Result<PageSteps, Error> {
        self.may(who, Role::Read, "looking at the steps of a page")?;
        let known = self.known_steps(key).await?;
        let newest = known.versions.last().map(|(version, _)| *version);
        // A no is about what it saw, and so the words of that version are the ones to compare.
        let seen = known.decided.or(newest);
        let seen = known.versions.iter().find(|(version, _)| Some(*version) == seen);
        let is_older = match seen {
            Some((_, steps)) => !self.is_as_read(&steps.read_from).await?,
            None => false,
        };
        self.refresh().await?;
        let index = self.index();
        let (at, beside) = known.counted(&index.standing(&Steps::key(&known.id), self.now()));
        Ok(PageSteps {
            page: known.page_at(),
            approved: known.at(known.approved, &index),
            waits: known
                .at(newest.filter(|newest| known.decided.is_none_or(|decided| *newest > decided)), &index),
            is_older,
            at,
            beside,
            run: index.run_with_page(key).cloned(),
            is_list: index.is_list(key),
        })
    }

    pub(super) async fn known_steps(&self, key: &Key) -> Result<Known, Error> {
        let page = self.newest([key.clone()].into()).await?.remove(key);
        let page = page.ok_or_else(|| Error::NotFound(key.clone()))?;
        let id = page.id.clone().ok_or_else(|| {
            Error::Invalid(format!("the last change of `{key}` is not recorded yet: try again in a moment"))
        })?;
        let at = Steps::key(&id);
        let histories = self.history(&[at.clone(), Review::decision_key(&at)]).await?;
        let [records, decisions] = histories.as_slice() else { return Err(Error::NotFound(key.clone())) };
        let said = verdicts(records, decisions, by_a_person);
        let approved = match approval(records, decisions, by_a_person) {
            Approval::Version(version) => Some(version),
            Approval::Never | Approval::TakenBack => None,
        };
        let versions = records.iter().filter_map(|record| Some((record.version, Steps::read(&record.fact)?)));
        Ok(Known {
            page,
            id,
            versions: versions.collect(),
            approved,
            decided: said.keys().last().copied(),
            decision: decisions.last().map(|record| record.version),
        })
    }

    /// Whoever can do a step now. One that a person took out of the team is not among them.
    fn members_now(&self, people: &[Someone]) -> Vec<Someone> {
        let index = self.index();
        let is_here =
            |agent: &Key| index.member(agent).is_none_or(|(_, member)| member.stands != Stands::Out);
        let agents = index.agents().into_iter().filter(is_here);
        let agents = agents.map(|key| {
            let called = key.as_str().rsplit('/').next().unwrap_or_default().to_owned();
            Someone { key, called }
        });
        people.iter().cloned().chain(agents).collect()
    }

    /// The pages to which this text links, by how the link is written, and the same by what they are.
    async fn linked(
        &self,
        text: &str,
        around: &Around,
        members: &[Someone],
    ) -> Result<(BTreeMap<String, LinkedPage>, BTreeMap<FactId, Record>), Error> {
        let written = links(text);
        let named: Vec<_> = around.links.iter().filter(|(to, _)| written.contains_key(*to)).collect();
        // One that nobody can read is as good as none, and the reading says that its link leads nowhere.
        let (records, _) = self.readable(named.iter().map(|(_, key)| (*key).clone()).collect()).await?;
        let (mut linked, mut pages) = (BTreeMap::new(), BTreeMap::new());
        for (to, key) in named {
            let Some(record) = records.get(key).filter(|record| !Artifact::is_trashed(&record.fact)) else {
                continue;
            };
            let Some(page) = record.id.clone() else { continue };
            let is_someone = is_an_agent(key) || members.iter().any(|one| one.key == *key);
            let text = words(record).unwrap_or_default();
            let of = is_someone.then(|| key.clone());
            linked.insert(to.clone(), LinkedPage { page: page.clone(), text, of });
            pages.insert(page, record.clone());
        }
        Ok((linked, pages))
    }

    /// Whether two readings found the same in the same words.
    async fn says_the_same(&self, last: &Steps, now: &Steps) -> Result<bool, Error> {
        let pages = |steps: &Steps| -> BTreeSet<FactId> {
            steps.read_from.iter().map(|one| one.page.clone()).collect()
        };
        let is_same = last.lead == now.lead && last.steps == now.steps && pages(last) == pages(now);
        Ok(is_same && self.is_as_read(&last.read_from).await?)
    }

    /// Whether each of these pages still has the words that were read. One that is in the trash has none.
    async fn is_as_read(&self, read_from: &[PageRead]) -> Result<bool, Error> {
        let keys: Vec<Key> = read_from.iter().map(|one| one.page.address()).collect();
        let histories = self.store().history(&keys, At::Latest).await?;
        Ok(read_from.iter().zip(&histories).all(|(read, versions)| {
            let then = versions.iter().find(|record| record.version == read.version);
            then.zip(versions.last()).is_some_and(|(then, now)| {
                then.version == now.version
                    || (!Artifact::is_trashed(&now.fact)
                        && match (body(then), body(now)) {
                            (Some(Body::Markdown(then)), Some(Body::Markdown(now))) => {
                                same_words(&then, &now)
                            }
                            (then, now) => then == now,
                        })
            })
        }))
    }
}

fn body(record: &Record) -> Option<Body> {
    Some(Artifact::read(&record.fact)?.ok()?.body)
}

/// The words of a page, or why it has none.
pub(crate) fn words(page: &Record) -> Result<String, Error> {
    let wrong = |what: &str| Err(Error::Invalid(format!("`{}` {what}", page.key)));
    if Artifact::is_trashed(&page.fact) {
        return wrong("is in the trash: bring it back first");
    }
    match body(page) {
        Some(Body::Markdown(text)) => Ok(text),
        _ => wrong("is no page in Markdown, and steps are read only from words: write them on a page"),
    }
}
