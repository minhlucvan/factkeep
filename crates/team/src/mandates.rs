//! What counts at once, because a person approved that kind of change ahead of time.
//!
//! Whoever writes a change writes the answer of the mandate in the same commit, so nobody ever reads a change without it.
//! The tally of the mandate is written along. Two changes at one moment meet there, and the second is looked at again.

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{BuildHasher, RandomState};
use std::sync::Arc;

use factkeep_app::{Reason, Seen as SeenFact};
use factkeep_contract::{
    Act, AlsoLeft, Artifact, AskTool, Asks, At, Author, Check, CommitId, Dependency, Expected, Fact, FactId,
    Key, Mandate, Page, Pause, Record, Review, Ruling, Says, Status, Stopped, StoppedBy, Store, StoreError,
    Tally, Task, Timestamp, Version, Write,
};
use factkeep_core::{
    Against, Alone, Offered, Past, Unfit, by_a_person, checked, compares_with, covers, day_of, is_corrected,
    kept_by_a_person, mandate_that_counts, needs_a_person_always, stops, together, waits_for_a_yes,
};

use crate::Error;
use crate::index::Seen;
use crate::shapes::{Role, Who};
use crate::team::{ROUNDS, Team, author, role};

mod bringing;
mod changing;
mod files;

pub(crate) use bringing::{Brought, plugin_of};
pub use files::name_in_words;
pub use files::{MandateFiles, Unread, mandate_from, read_mandate};
pub(crate) use files::{first_title, title_in, title_of_words};

/// A mandate is given for at most so long.
const LONGEST: i64 = 366 * 24 * 3_600_000;
/// Below this are the sources, each with what it brought.
const SOURCES: &str = "sys/sources/";

/// A mandate that a person gave.
#[derive(Clone, Debug)]
pub(crate) struct Given {
    pub key: Key,
    /// Its page. The tally goes by it. Without one, nobody can read the mandate either.
    pub id: Option<FactId>,
    /// The version that they approved.
    pub version: Version,
    /// The title of that version.
    pub title: String,
    /// What its files say.
    pub says: Result<MandateFiles, Unread>,
    /// That version itself, unless nobody can read it.
    pub record: Option<Record>,
    /// Who approved it, and when.
    pub by: String,
    pub since: Timestamp,
}

/// Why the yes of a person does not count for a mandate now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NoGiver {
    /// They may no longer approve, or could not for a time since. Only a new yes helps.
    Gone(String),
    /// Nobody can tell now.
    Unknown(String),
}

impl NoGiver {
    pub fn why(&self) -> &str {
        match self {
            Self::Gone(why) | Self::Unknown(why) => why,
        }
    }

    pub fn is_gone(&self) -> bool {
        matches!(self, Self::Gone(_))
    }
}

impl Given {
    /// The last moment at which it accepts something. Whoever approved it looked at the last day, but a store that is
    /// written past us may hold one that is too far away.
    pub fn ends(&self) -> Option<Timestamp> {
        let latest = Timestamp::from_millis(self.since.as_millis().saturating_add(LONGEST)).ok();
        self.mandate()?.ends().zip(latest).map(|(ends, latest)| ends.min(latest))
    }

    /// What it allows. Without that nobody can read it, and it accepts nothing.
    pub fn mandate(&self) -> Option<&Mandate> {
        self.says.as_ref().ok().map(|files| &files.mandate)
    }

    pub fn link(&self) -> Dependency {
        Dependency::new(self.key.clone(), self.version)
    }

    /// One that nobody can read, so nobody can tell what it would hold.
    fn unread(key: &Key, id: Option<FactId>, version: Version, since: Timestamp, why: &str) -> Self {
        let says = Err(Unread { why: why.into(), checks: Vec::new(), words: String::new(), is_lost: true });
        let (title, by) = (name_in_words(key), String::new());
        Self { key: key.clone(), id, version, title, says, record: None, by, since }
    }

    fn tally(&self) -> Option<Key> {
        self.id.as_ref().map(Tally::key)
    }
}

/// How far a mandate is, while a commit is prepared.
pub(crate) struct Count {
    pub given: Arc<Given>,
    pub tally: Tally,
    /// Why the yes to it does not count now, if so.
    no_giver: Option<NoGiver>,
    /// The version of the tally that is stored.
    was: Option<Version>,
    changed: bool,
}

impl Count {
    fn turn_to(&mut self, day: &str) {
        if self.tally.day != day {
            day.clone_into(&mut self.tally.day);
            (self.tally.today, self.tally.over) = (0, 0);
            self.changed = true;
        }
    }

    /// Those of its last acceptances among which corrections are counted.
    fn looked_back(&self) -> &[Dependency] {
        let most = self.given.mandate().map_or(0, |mandate| mandate.corrections.of_last as usize);
        &self.tally.last[self.tally.last.len().saturating_sub(most)..]
    }

    /// Nothing for one that nobody can count.
    pub fn write(&self) -> Option<(Write, Expected)> {
        let key = self.given.tally()?;
        Some((Write::new(key.clone(), self.tally.fact()), Expected { key, version: self.was }))
    }
}

/// Where decisions are, each with the version that was read, if there was one.
type Decisions = Vec<(Key, Option<Version>)>;

/// What goes into the same commit as the changes.
#[derive(Default)]
pub(crate) struct Accepting {
    pub writes: Vec<Write>,
    pub expected: Vec<Expected>,
    /// Pages that only asked for the trash, as they are now that a mandate lets them go.
    gone: Vec<Write>,
}

impl Accepting {
    /// These writes, with the pages that go now. Each stays at its place in the list.
    pub fn put(&self, writes: &[Write]) -> Vec<Write> {
        let gone = |write: &Write| self.gone.iter().find(|gone| gone.key == write.key);
        writes.iter().map(|write| gone(write).unwrap_or(write).clone()).collect()
    }
}

/// A fact that a rule compares with, as [`Against`] shows it to the rule.
pub(crate) struct Compared {
    record: Record,
    sources: Vec<Key>,
    doubt: Option<String>,
    is_from_a_person: bool,
}

impl Compared {
    pub(crate) fn as_other(&self) -> Against<'_> {
        Against {
            record: &self.record,
            sources: &self.sources,
            doubt: self.doubt.as_deref(),
            is_from_a_person: self.is_from_a_person,
        }
    }
}

/// One change that somebody has to say yes to, with all that is known about its fact.
struct Candidate<'a> {
    write: &'a Write,
    version: Version,
    versions: Vec<Record>,
    decisions: Vec<Record>,
    rulings: Vec<Record>,
    sources: Vec<Key>,
}

impl Candidate<'_> {
    fn past(&self) -> Past<'_> {
        Past { versions: &self.versions, decisions: &self.decisions, rulings: &self.rulings }
    }
}

/// Refuses what only the ledger writes: what a mandate said, and how far one is. `is_same` says that the write only moves it.
pub(crate) fn no_ruling(write: &Write, is_same: bool) -> Result<(), Error> {
    if Ruling::about(&write.key).is_none() || is_same {
        return Ok(());
    }
    Err(Error::Invalid(format!(
        "`{}` says what a mandate said, and only the ledger writes that: write the fact itself, and a mandate that \
         covers it answers, or a person approves it",
        write.key
    )))
}

/// Why nobody can give such a mandate now, if so.
pub(crate) fn too_far(mandate: &Mandate, now: Timestamp) -> Result<(), Error> {
    let ends = mandate.ends().map_or(0, Timestamp::as_millis);
    let last = now.as_millis().saturating_add(LONGEST);
    if ends > last {
        return Err(Error::Invalid(format!(
            "`until` is {}, and a mandate lasts at most a year: give an earlier last day",
            mandate.until
        )));
    }
    if ends < now.as_millis() {
        return Err(Error::Invalid(format!(
            "`until` is {}, which is over: give a last day that is still to come",
            mandate.until
        )));
    }
    Ok(())
}

/// The page in the trash, if this write asks for that.
fn gone(write: &Write) -> Option<Write> {
    Artifact::asks(&write.fact).filter(|asks| *asks == Asks::Trash)?;
    let page = Artifact::read(&write.fact)?.ok()?;
    let mut gone = write.clone();
    gone.fact.value = Artifact { asks: None, trashed: true, ..page }.to_value();
    Some(gone)
}

/// Whether a person already said no when somebody wanted this page, with these words, in the trash.
fn said_it_stays(candidate: &Candidate<'_>) -> bool {
    let words = |fact: &Fact| Some(Artifact { asks: None, trashed: false, ..Artifact::read(fact)?.ok()? });
    let stays = words(&candidate.write.fact);
    candidate.versions.windows(2).any(|two| {
        Artifact::asks(&two[0].fact) == Some(Asks::Trash)
            && by_a_person(&two[1])
            && Artifact::asks(&two[1].fact).is_none()
            && !Artifact::is_trashed(&two[1].fact)
            && words(&two[1].fact) == stays
    })
}

impl<S: Store> Team<S> {
    /// What the mandates of this space say about these writes, to go into the same commit.
    pub(crate) async fn by_mandates(
        &self,
        who: &Who,
        writes: &[Write],
        by: &Author,
    ) -> Result<Accepting, Error> {
        let mut none = Accepting::default();
        let is_judged = |write: &Write| {
            let decision = Review::decision_key(&write.key);
            writes.iter().any(|one| one.key == decision)
        };
        let asked = writes.iter().filter(|write| {
            write.from.is_none()
                && waits_for_a_yes(&write.fact)
                // What a person threw away comes back only with the yes of a person.
                && Artifact::asks(&write.fact) != Some(Asks::Back)
                && !needs_a_person_always(&write.key)
                && !is_judged(write)
        });
        let asked: Vec<&Write> = asked.collect();
        if asked.is_empty() {
            return Ok(none);
        }
        // A page is saved however far the lists are, so only a space with a mandate has to know all news first.
        if !self.may_have_mandates(asked.iter().map(|write| &write.key)).await? {
            return Ok(none);
        }
        self.refresh().await?;
        let given = self.mandates_given().await?;
        if given.is_empty() {
            return Ok(none);
        }
        // A task that ends in this commit can ask for a yes only now, because its agent is on trial.
        let ends: Vec<Task> = writes.iter().filter_map(|write| Task::read(&write.fact)).collect();
        let is_asked = |key: &Key| {
            ends.iter().any(|task| task.needs_yes && task.outputs.iter().any(|gave| gave.key == *key))
                || self.index().is_before_a_yes(key, who.name.as_str())
        };
        // A yes to a plan starts work, so it is always one of a person who saw the plan.
        let is_plan = |key: &Key| {
            let mut plans = ends.iter().filter_map(|task| task.plan.as_ref()?.page.as_ref());
            plans.any(|page| page == key) || self.index().is_plan(key)
        };
        // The same holds for throwing away the page of open work: without it, nobody begins.
        let is_work = |write: &Write| {
            Artifact::asks(&write.fact) == Some(Asks::Trash) && self.index().is_open_work(&write.key)
        };
        let asked = asked
            .into_iter()
            .filter(|write| !is_asked(&write.key) && !is_plan(&write.key) && !is_work(write));
        let asked: Vec<&Write> = asked.collect();
        if asked.is_empty() {
            return Ok(none);
        }
        // Whoever asks for the trash is judged by what they want, and not by the question.
        let to_go: Vec<Write> = asked.iter().filter_map(|write| gone(write)).collect();
        let asked =
            asked.into_iter().map(|write| to_go.iter().find(|one| one.key == write.key).unwrap_or(write));
        let mut candidates = self.candidates(asked.collect()).await?;
        let is_to_go = |key: &Key| to_go.iter().any(|one| one.key == *key);
        candidates.retain(|one| !is_to_go(&one.write.key) || !said_it_stays(one));
        let (now, day) = (self.now(), day_of(self.now()));
        let offers = candidates.iter().map(|candidate| Offered {
            key: &candidate.write.key,
            fact: &candidate.write.fact,
            by,
            sources: &candidate.sources,
            past: candidate.past(),
        });
        let offers: Vec<Offered<'_>> = offers.collect();
        let is_about = |given: &&Arc<Given>| {
            given.mandate().is_some_and(|mandate| offers.iter().any(|offered| covers(mandate, offered)))
        };
        let covering: Vec<&Arc<Given>> = given.iter().filter(is_about).collect();
        // All are asked for at once, so a hundred mandates cost no more calls of the store than one.
        let mut counts: BTreeMap<Key, Count> = BTreeMap::new();
        let mut now_counted = self.counts(&covering).await?;
        self.corrected(&now_counted.iter().flat_map(Count::looked_back).cloned().collect::<Vec<_>>()).await?;
        for count in &mut now_counted {
            count.turn_to(&day);
            // Who may approve stands outside of the store, so no news tells of it, and each save asks.
            count.no_giver = self.without_giver(&count.given);
            self.stop_after_corrections(count).await?;
        }
        counts.extend(now_counted.into_iter().map(|count| (count.given.key.clone(), count)));
        for (candidate, offered) in candidates.iter().zip(&offers) {
            let (mut said, mut rulings) = (Vec::new(), BTreeMap::new());
            for (place, given) in given.iter().enumerate() {
                let alone = match given.mandate() {
                    None => Alone::Unread,
                    Some(mandate) if covers(mandate, offered) => {
                        let count = counts.get(&given.key).ok_or(Error::Busy)?;
                        let (one, looked_at) =
                            self.answer_of(who, count, mandate, offered, &candidates, now).await?;
                        none.expect(looked_at);
                        let by = one.stopped.as_ref().map(|stopped| stopped.by);
                        rulings.insert(place, one);
                        Alone::Covers(by)
                    }
                    Some(_) => Alone::Outside,
                };
                said.push((&given.key, alone));
            }
            let together = together(&said);
            for (place, why) in &together.unfit {
                if let Some(ruling) = rulings.get_mut(place) {
                    ruling.stopped = Some(in_the_way(&ruling.mandate.key, *why, |place| &given[place].key));
                }
            }
            let about = Dependency::new(candidate.write.key.clone(), candidate.version);
            // If some accept it together, nothing is left to anybody. Else each that left it counts that by its own reason.
            let is_accepted = !together.accept.is_empty();
            if is_to_go(&candidate.write.key) {
                if !is_accepted {
                    // The page stays, and the question goes to a person as without a mandate.
                    continue;
                }
                none.gone.push(candidate.write.clone());
            }
            let places = if is_accepted { together.accept } else { together.left };
            let mut all = places.into_iter().filter_map(|place| rulings.remove(&place));
            let Some(mut ruling) = all.next() else { continue };
            let others: Vec<Ruling> = all.collect();
            for said in std::iter::once(&ruling).chain(&others) {
                if let Some(count) = counts.get_mut(&said.mandate.key) {
                    counted(count, said, &about);
                }
            }
            let left = if is_accepted {
                for other in others {
                    ruling.around.push(other.mandate);
                    ruling.checks.extend(other.checks);
                    ruling.sample |= other.sample;
                }
                Vec::new()
            } else {
                // Here one that would accept it alone waits for another one, so it says nothing about samples.
                (ruling.accepted, ruling.sample) = (false, false);
                others
            };
            let also = left
                .into_iter()
                .filter_map(|Ruling { mandate, stopped, .. }| Some(AlsoLeft { mandate, stopped: stopped? }));
            ruling.also = also.collect();
            for checked in &ruling.checks {
                // A fact of the same commit needs no word, because nothing can come between.
                let with = checked.with.iter().filter(|with| !writes.iter().any(|one| one.key == with.key));
                none.expect(with.map(|with| (with.key.clone(), Some(with.version))));
            }
            let key = Ruling::key(&candidate.write.key);
            none.expect([(key.clone(), candidate.rulings.last().map(|last| last.version))]);
            // The version is counted from the one before, so that must still be the newest.
            none.expect([(candidate.write.key.clone(), candidate.stands())]);
            // What a person says about it at this moment goes before what a mandate says.
            let decision = candidate.decisions.last().map(|last| last.version);
            none.expect([(Review::decision_key(&candidate.write.key), decision)]);
            let write = Write::new(key, ruling.fact(about));
            none.writes.push(Write { anew: candidate.write.anew, ..write });
        }
        // Also those inside and around that nobody approved: a yes that comes at this moment must not be missed.
        let near: Vec<(Key, Seen)> = {
            let index = self.index();
            let is_near = |key: &Key| {
                counts.keys().any(|one| {
                    one == key
                        || Mandate::around(one).any(|above| above == *key)
                        || Mandate::around(key).any(|above| above == *one)
                })
            };
            let near = index.mandates_suggested().filter(|key| is_near(key));
            near.map(|key| (key.clone(), index.mandate_seen(key))).collect()
        };
        for (key, (newest, decision)) in near {
            let yes = Review::decision_key(&key);
            none.expect([(key, newest), (yes, decision)]);
        }
        for count in counts.values() {
            let Some((write, expected)) = count.write() else { continue };
            none.expect([(expected.key, expected.version)]);
            if count.changed {
                none.writes.push(write);
            }
        }
        Ok(none)
    }

    /// Whether a mandate could cover one of these. One covers only what is below the place that holds its `mandates`, so it
    /// is enough to look there. It takes in no news.
    async fn may_have_mandates(&self, keys: impl Iterator<Item = &Key>) -> Result<bool, Error> {
        if self.index().mandates_suggested().next().is_some() {
            return Ok(true);
        }
        let mut places: BTreeSet<String> = [Mandate::FOLDER.to_owned()].into();
        for key in keys {
            let above = key.as_str().match_indices('/').map(|(at, _)| &key.as_str()[..at]);
            places.extend(above.map(|above| format!("{above}/{}", Mandate::FOLDER)));
        }
        for place in places {
            let place = Key::parse(&place).ok();
            if place.is_some()
                && !self.store().scan(place.as_ref(), Page::first(1), At::Latest).await?.is_empty()
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// What one mandate says about one change, and the decisions that it rests on.
    async fn answer_of(
        &self,
        who: &Who,
        count: &Count,
        mandate: &Mandate,
        offered: &Offered<'_>,
        batch: &[Candidate<'_>],
        now: Timestamp,
    ) -> Result<(Ruling, Decisions), Error> {
        let mut looked_at = Decisions::new();
        let Count { given, tally, no_giver, .. } = count;
        let mut ruling = Ruling {
            mandate: given.link(),
            given_by: given.by.clone(),
            accepted: false,
            stopped: None,
            checks: Vec::new(),
            sample: false,
            again: None,
            around: Vec::new(),
            also: Vec::new(),
        };
        let name = Mandate::name(&given.key);
        let stopped = |by, why| Some(Stopped { by, why });
        if given.ends().is_none_or(|ends| now > ends) {
            ruling.stopped =
                stopped(StoppedBy::End, format!("the last day of `{name}` was {}", mandate.until));
        } else if let Some(gone) = no_giver {
            ruling.stopped = stopped(StoppedBy::Giver, format!("`{name}` stopped: {}", gone.why()));
        } else if let Some(pause) = &tally.paused {
            ruling.stopped = stopped(StoppedBy::Pause, format!("`{name}` is paused: {}", pause.why));
        } else {
            ruling.stopped = kept_by_a_person(mandate, offered);
        }
        if ruling.stopped.is_some() {
            return Ok((ruling, looked_at));
        }
        let mut checks: Vec<_> = mandate.checks.iter().collect();
        checks.sort_by_key(|check| check.turn());
        for check in checks {
            let other = match compares_with(mandate, check, offered.key) {
                Some(key) => {
                    // It is read before the fact, so a decision that comes between the two is not missed.
                    if !batch.iter().any(|one| one.write.key == key) {
                        let decision = Review::decision_key(&key);
                        let there = self.newest([decision.clone()].into()).await?.remove(&decision);
                        looked_at.push((decision, there.map(|there| there.version)));
                    }
                    self.other(who, &key, batch).await?
                }
                None => None,
            };
            let mut said = checked(check, offered, other.as_ref().map(Compared::as_other).as_ref());
            if let Check::Tool(AskTool { tool }) = check
                && !self.has_tool(tool).await?
            {
                said.why = format!("the tool `{tool}` is not there: no approved version of a plugin has it");
            }
            let is_yes = said.says == Says::Yes;
            if !is_yes {
                ruling.stopped = stopped(StoppedBy::Check, said.why.clone());
            }
            ruling.checks.push(said);
            if !is_yes {
                return Ok((ruling, looked_at));
            }
        }
        if tally.today >= mandate.per_day {
            let why = format!("`{name}` accepted {} on {}, which is its limit", tally.today, tally.day);
            ruling.stopped = stopped(StoppedBy::Day, why);
            return Ok((ruling, looked_at));
        }
        // Nobody who writes a change can know which ones a person looks at.
        ruling.sample = RandomState::new().hash_one(0) % 100 < u64::from(mandate.sample);
        ruling.accepted = true;
        Ok((ruling, looked_at))
    }

    /// Whether an approved version of a plugin has this tool.
    async fn has_tool(&self, tool: &Key) -> Result<bool, Error> {
        let Some((plugin, name)) = tool.as_str().rsplit_once('/') else { return Ok(false) };
        let Ok(plugin) = Key::parse(plugin) else { return Ok(false) };
        match self.approved(&plugin, None).await {
            Ok(approved) => Ok(approved.bundle.tools.contains_key(name)),
            Err(error @ Error::Store(_)) => Err(error),
            Err(_) => Ok(false),
        }
    }

    /// The fact that a rule compares with.
    async fn other(&self, who: &Who, key: &Key, batch: &[Candidate<'_>]) -> Result<Option<Compared>, Error> {
        if let Some(one) = batch.iter().find(|one| one.write.key == *key) {
            let record = Record {
                id: None,
                key: key.clone(),
                version: one.version,
                commit: CommitId::default(),
                recorded_at: self.now(),
                by: author(who),
                made: None,
                trashed: false,
                since: Vec::new(),
                addresses: Vec::new(),
                before: Vec::new(),
                fact: one.write.fact.clone(),
            };
            let is_from_a_person = by_a_person(&record);
            return Ok(Some(Compared {
                record,
                sources: one.sources.clone(),
                doubt: None,
                is_from_a_person,
            }));
        }
        let seen = match self.facts().get(std::slice::from_ref(key)).await {
            Err(factkeep_app::Error::Store(StoreError::Unreadable(_))) => None,
            seen => seen?.pop().flatten(),
        };
        let Some(seen) = seen.filter(|seen| seen.record.key == *key) else { return Ok(None) };
        Ok(Some(self.compared(seen)))
    }

    /// What a check needs to know about a fact that it compares with.
    pub(crate) fn compared(&self, seen: SeenFact) -> Compared {
        let is_approved = seen.decision.as_ref().is_some_and(|decision| decision.act == Act::Approve);
        Compared {
            sources: self.sources_of(&seen.record.fact),
            doubt: doubt(&seen),
            is_from_a_person: is_approved || by_a_person(&seen.record),
            record: seen.record,
        }
    }

    /// The sources that this fact comes from. Only what a source really brought is there, so nobody can name one that
    /// gave them nothing.
    pub(crate) fn sources_of(&self, fact: &Fact) -> Vec<Key> {
        let index = self.index();
        let items = fact.rests_on.iter().filter(|link| index.newest(&link.key).is_some());
        let sources = items.filter_map(|link| {
            let (name, _) = link.key.as_str().strip_prefix(SOURCES)?.split_once('/')?;
            Key::parse(&format!("{SOURCES}{name}")).ok()
        });
        sources.collect::<BTreeSet<_>>().into_iter().collect()
    }

    /// Everything that is known about these facts. What repeats the version that stands there is no change.
    async fn candidates<'a>(&self, asked: Vec<&'a Write>) -> Result<Vec<Candidate<'a>>, Error> {
        let keys = asked
            .iter()
            .flat_map(|write| [write.key.clone(), Review::decision_key(&write.key), Ruling::key(&write.key)]);
        let mut all = self.store().history(&keys.collect::<Vec<_>>(), At::Latest).await?.into_iter();
        let mut found = Vec::new();
        for write in asked {
            let mut next = || all.next().unwrap_or_default();
            let (mut versions, mut decisions, mut rulings) = (next(), next(), next());
            let left = versions.last().filter(|last| *last.now() != write.key);
            let last = match left {
                // Another page stood here, and its versions go on at another address.
                Some(gone) => {
                    gone.addresses.iter().rfind(|left| left.key == write.key).map(|left| left.version)
                }
                None => versions.last().map(|last| last.version),
            };
            if left.is_some() {
                (versions, decisions, rulings) = Default::default();
            }
            if versions.last().is_some_and(|last| last.fact == write.fact) {
                continue;
            }
            let version = Version(last.map_or(0, |last| last.0) + 1);
            let sources = self.sources_of(&write.fact);
            found.push(Candidate { write, version, versions, decisions, rulings, sources });
        }
        Ok(found)
    }

    /// The mandates that a person gave and did not take back, by name. Also those that are over or paused.
    pub(crate) async fn mandates_given(&self) -> Result<Vec<Arc<Given>>, Error> {
        let unread = self.index().mandates_to_read();
        for (key, seen) in unread {
            let given = self.read_mandate(&key).await?;
            self.index().learn_mandate(key, seen, given.map(Arc::new));
        }
        Ok(self.index().mandates_given())
    }

    /// Why the yes to this mandate does not count now, if so.
    pub(crate) fn without_giver(&self, given: &Given) -> Option<NoGiver> {
        // One that nobody can read has no giver, and it accepts nothing anyway.
        given.says.is_ok().then(|| self.no_giver(&given.by, given.since)).flatten()
    }

    /// Whether this person gave their yes at that moment and could approve ever since.
    pub(crate) fn no_giver(&self, by: &str, since: Timestamp) -> Option<NoGiver> {
        let Ok(person) = Key::parse(by) else {
            return Some(NoGiver::Gone("nobody can tell who gave this mandate".into()));
        };
        let name = name_in_words(&person);
        let is_able = |since| self.still_approves(&person, since);
        match is_able(since) {
            Ok(true) => None,
            // They can have the right again. It still ended the yes that they gave before.
            Ok(false) => Some(NoGiver::Gone(if is_able(self.now()) == Ok(true) {
                format!("{name}, who gave this mandate, could not approve here for a time since")
            } else {
                format!("{name}, who gave this mandate, may no longer approve here")
            })),
            Err(why) => Some(NoGiver::Unknown(format!(
                "nobody can tell whether {name}, who gave this mandate, may still approve here: {why}"
            ))),
        }
    }

    async fn read_mandate(&self, key: &Key) -> Result<Option<Given>, Error> {
        let histories = match self.history(&[key.clone(), Review::decision_key(key)]).await {
            // Nobody can tell what a person approved. If they decided anything, it can hold what others would accept.
            Err(StoreError::Unreadable(_)) => {
                let (newest, decision) = self.index().mandate_seen(key);
                let version = newest.unwrap_or(Version(1));
                return Ok(decision.map(|_| {
                    Given::unread(key, None, version, self.now(), "a version of it cannot be read")
                }));
            }
            histories => histories?,
        };
        let [versions, decisions] = histories.as_slice() else { return Ok(None) };
        let Some((record, decision)) = mandate_that_counts(versions, decisions) else { return Ok(None) };
        // A page without files only groups others.
        let Some(says) = self.mandate_in(key, &record.fact.value) else { return Ok(None) };
        // Without an id nobody could count what it accepts. Only a change in a vault that is not recorded yet has none.
        let Some(id) = versions.last().and_then(|newest| newest.id.clone()) else {
            let why = "its page is not recorded yet, so nobody can count what it accepts";
            return Ok(Some(Given::unread(key, None, record.version, self.now(), why)));
        };
        Ok(Some(Given {
            key: key.clone(),
            id: Some(id),
            version: record.version,
            title: title_in(key, &record.fact.value),
            says,
            record: Some(record.clone()),
            by: decision.by.person.clone().unwrap_or_default(),
            since: decision.recorded_at,
        }))
    }

    /// How far this mandate is.
    pub(crate) async fn count(&self, given: &Arc<Given>) -> Result<Count, Error> {
        self.counts(&[given]).await?.pop().ok_or(Error::Busy)
    }

    /// The same for several, with one call of the store.
    pub(crate) async fn counts(&self, all: &[&Arc<Given>]) -> Result<Vec<Count>, Error> {
        let mut there = self.newest(all.iter().filter_map(|given| given.tally()).collect()).await?;
        all.iter()
            .map(|given| Self::count_in(given, given.tally().and_then(|key| there.remove(&key))))
            .collect()
    }

    fn count_in(given: &Arc<Given>, there: Option<Record>) -> Result<Count, Error> {
        let tally = match &there {
            None => Tally::default(),
            Some(record) => Tally::read(&record.fact).ok_or_else(|| {
                Error::Invalid(format!(
                    "`{}` is no tally, so nobody can tell how far the mandate is",
                    record.key
                ))
            })?,
        };
        let was = there.map(|record| record.version);
        Ok(Count { given: Arc::clone(given), tally, no_giver: None, was, changed: false })
    }

    /// Those of its last acceptances that people corrected or took back.
    pub(crate) async fn corrected(&self, last: &[Dependency]) -> Result<Vec<Dependency>, Error> {
        let links: Vec<(&Dependency, Dependency)> = {
            let index = self.index();
            last.iter().map(|one| (one, index.names.link(one))).collect()
        };
        let unsure: Vec<(Dependency, Seen)> = {
            let index = self.index();
            links.iter().filter_map(|(_, now)| Some((now.clone(), index.correction_to_read(now)?))).collect()
        };
        for part in unsure.chunks(100) {
            let keys = part.iter().flat_map(|(one, _)| [one.key.clone(), Review::decision_key(&one.key)]);
            let histories = self.store().history(&keys.collect::<Vec<_>>(), At::Latest).await?;
            for ((one, seen), both) in part.iter().zip(histories.chunks(2)) {
                let [versions, decisions] = both else { continue };
                let is_one = is_corrected(one.version, versions, decisions);
                self.index().learn_correction(one.clone(), *seen, is_one);
            }
        }
        let index = self.index();
        Ok(links.into_iter().filter(|(_, now)| index.is_corrected(now)).map(|(_, now)| now).collect())
    }

    /// Pauses it if people corrected too much. That stays so until a person goes on with it.
    async fn stop_after_corrections(&self, count: &mut Count) -> Result<(), Error> {
        if count.tally.paused.is_some() {
            return Ok(());
        }
        let Some(corrections) = count.given.mandate().map(|mandate| mandate.corrections) else {
            return Ok(());
        };
        let corrected = self.corrected(count.looked_back()).await?;
        if stops(corrected.len(), corrections) {
            let why = format!(
                "people corrected {} of the last {} changes that it accepted, and {} is the limit",
                corrected.len(),
                count.looked_back().len(),
                corrections.allowed
            );
            count.tally.paused = Some(Pause { by: None, at: self.now(), why, corrected });
            count.changed = true;
        }
        Ok(())
    }

    /// After a person wrote or decided something: pauses each mandate that they corrected too often. It is found out again
    /// before the next change counts, so nobody has to wait for it, and a failure here does no harm.
    pub(crate) async fn stop_corrected(&self, who: &Who) {
        // Whoever just wrote looked at the news before, so a space without mandates needs no second look.
        if role(who) < Role::Approve || self.index().mandates_suggested().next().is_none() {
            return;
        }
        for _ in 0..ROUNDS {
            match self.try_stop_corrected(who).await {
                Ok(true) => {}
                Ok(false) | Err(_) => return,
            }
        }
    }

    /// Whether something moved meanwhile, so it must be looked at again.
    async fn try_stop_corrected(&self, who: &Who) -> Result<bool, Error> {
        self.refresh().await?;
        let (mut writes, mut expected) = (Vec::new(), Vec::new());
        for given in self.mandates_given().await? {
            let mut count = self.count(&given).await?;
            self.stop_after_corrections(&mut count).await?;
            if let Some((write, still)) = count.write().filter(|_| count.changed) {
                writes.push(write);
                expected.push(still);
            }
        }
        if writes.is_empty() {
            return Ok(false);
        }
        match self.store().commit(writes, expected, author(who)).await {
            Err(StoreError::Conflict { .. }) => Ok(true),
            done => done.map(|_| false).map_err(Error::from),
        }
    }
}

impl Accepting {
    /// What the commit must expect, each key once.
    fn expect(&mut self, all: impl IntoIterator<Item = (Key, Option<Version>)>) {
        for (key, version) in all {
            if !self.expected.iter().any(|one| one.key == key) {
                self.expected.push(Expected { key, version });
            }
        }
    }
}

impl Candidate<'_> {
    /// The version that stands there before this one.
    fn stands(&self) -> Option<Version> {
        self.versions.last().map(|last| last.version)
    }
}

/// Why a mandate leaves a change, although nothing of its own stops it.
fn in_the_way<'a>(key: &Key, why: Unfit, at: impl Fn(usize) -> &'a Key) -> Stopped {
    let name = Mandate::name(key);
    let why = match why {
        Unfit::OutsideOf(other) => {
            format!("`{name}` stands inside `{}`, which does not cover this", Mandate::name(at(other)))
        }
        Unfit::Unread(other) => format!(
            "`{}` cannot be read, so nobody can tell what it would hold: a person mends it or takes it away",
            Mandate::name(at(other))
        ),
    };
    Stopped { by: StoppedBy::Nested, why }
}

fn counted(count: &mut Count, ruling: &Ruling, about: &Dependency) {
    let Tally { today, over, accepted, stopped, last, .. } = &mut count.tally;
    match ruling.stopped.as_ref().map(|stopped| stopped.by) {
        None => {
            (*today, *accepted) = (*today + 1, *accepted + 1);
            last.push(about.clone());
            let most = count.given.mandate().map_or(0, |mandate| mandate.corrections.of_last as usize);
            last.drain(..last.len().saturating_sub(most));
        }
        Some(StoppedBy::Day) => *over += 1,
        Some(StoppedBy::Check) => *stopped += 1,
        Some(
            StoppedBy::Person | StoppedBy::Pause | StoppedBy::End | StoppedBy::Giver | StoppedBy::Nested,
        ) => return,
    }
    count.changed = true;
}

/// Why nobody should rely on this fact, if so.
fn doubt(seen: &SeenFact) -> Option<String> {
    match seen.record.fact.status {
        Status::Wrong => return Some("is marked wrong".into()),
        Status::Superseded => return Some("is superseded".into()),
        _ => {}
    }
    seen.reasons.iter().find_map(|reason| {
        let why = match reason {
            Reason::Stale { .. } => "is stale",
            Reason::WeakSource { .. } => "rests on something that is wrong or disputed",
            Reason::Due { .. } => "should have been looked at again",
            Reason::Refused { .. } => "was refused by a person",
            Reason::Disputed => "is disputed",
            Reason::Unreadable { .. } => "cannot be read",
            Reason::Unsupported | Reason::Proposed => return None,
        };
        Some(why.into())
    })
}
