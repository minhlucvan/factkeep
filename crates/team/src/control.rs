//! How a person looks at the mandates of a space, stops them, takes back what they did, and tries one on the past.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use factkeep_app::{Search, View};
use factkeep_contract::{
    Act, Artifact, At, CommitId, Dependency, Expected, Fact, Key, Kind, Mandate, Page, Pause, Record, Review,
    Ruling, Says, Status, Store, StoreError, Tally, Timestamp, Version, Write,
};
use factkeep_core::{
    Offered, OnlyPeople, Past, accepted_by, checked, compares_with, covers, day_of, in_words, is_corrected,
    kept_by_a_person, mandate_problem, needs_a_person_always, ruling_on, verdicts, waits_for_a_yes, works_at,
};

use crate::Error;
use crate::index::by_a_person;
use crate::mandates::{Compared, Given, NoGiver, plugin_of, title_in};
use crate::querying::folder_of;
use crate::shapes::{
    AcceptedAsk, AcceptedList, KeptBack, LeftAsk, LeftList, MandateLine, MandateList, PauseMandate,
    ResumeMandate, Role, TakenBack, Tried, TryMandate, UndoMandate, Undone, Who, WouldAccept, WouldStop,
};
use crate::team::{ROUNDS, Team, author};

mod telling;

/// So many histories are read at once.
const PART: usize = 300;
/// So many are named in one answer.
const NAMED: usize = 50;
const LISTED: usize = 500;
const DAY: i64 = 24 * 3_600_000;

/// All that is known about one fact.
#[derive(Default)]
struct Story {
    versions: Vec<Record>,
    decisions: Vec<Record>,
    rulings: Vec<Record>,
}

/// What an undo writes about one fact.
struct Back {
    from: Record,
    again: Option<Record>,
    /// What stands beside the new version, so that it counts as the old one did.
    beside: Option<(Key, Fact)>,
    decision: Option<Version>,
    ruling: Option<Version>,
}

/// What an undo would do.
struct Taking {
    back: Vec<Back>,
    kept: Vec<KeptBack>,
    /// What was accepted after a person looked.
    later: Vec<Dependency>,
    /// Whether one that they saw going back changed since.
    is_moved: bool,
}

impl Story {
    /// All that was known at that commit.
    fn at(&self, commit: CommitId) -> Self {
        let until = |all: &[Record]| all.iter().filter(|one| one.commit <= commit).cloned().collect();
        Self {
            versions: until(&self.versions),
            decisions: until(&self.decisions),
            rulings: until(&self.rulings),
        }
    }

    fn was_there(&self, version: Version, commit: CommitId) -> bool {
        self.versions.iter().any(|one| one.version == version && one.commit <= commit)
    }

    /// Where it stands now.
    fn key(&self) -> Option<&Key> {
        self.versions.last().map(|newest| &newest.key)
    }

    fn past(&self) -> Past<'_> {
        Past { versions: &self.versions, decisions: &self.decisions, rulings: &self.rulings }
    }

    fn is_approved(&self, version: Version) -> bool {
        self.said(version) == Some(Act::Approve)
    }

    fn said(&self, version: Version) -> Option<Act> {
        verdicts(&self.versions, &self.decisions, by_a_person).get(&version).map(|(act, _)| *act)
    }

    /// Whether this mandate accepted that version from this moment on. One that an undo brought back was accepted when the
    /// first one was.
    /// `now` says where the page stands that a link names.
    fn is_by(
        &self,
        version: Version,
        mandate: &Key,
        since: Option<Timestamp>,
        now: impl Fn(&Dependency) -> Key,
    ) -> bool {
        let mut version = version;
        loop {
            let Some((record, ruling)) = ruling_on(version, &self.versions, &self.rulings) else {
                return false;
            };
            if !ruling.accepting().any(|one| now(one) == *mandate) {
                return false;
            }
            match ruling.again {
                Some(again) if again < version => version = again,
                _ => return since.is_none_or(|since| record.recorded_at >= since),
            }
        }
    }

    /// The newest version that counted before all that is taken back.
    fn before(&self, version: Version, is_taken: impl Fn(Version) -> bool) -> Option<&Record> {
        let mut place = version;
        loop {
            let found = self.past().before(place).counts()?;
            if self.is_approved(found.version) || !is_taken(found.version) {
                return Some(found);
            }
            place = found.version;
        }
    }

    /// What someone did after this version was accepted, so that it must stay.
    fn since(&self, accepted: Version) -> Option<String> {
        let newest = self.versions.last()?;
        if newest.version != accepted {
            let by = newest.by.person.as_deref().or(newest.by.agent.as_deref()).unwrap_or("someone");
            return Some(format!("{by} wrote version {} since", newest.version.0));
        }
        match self.said(accepted)? {
            Act::Approve => Some("a person approved it since".into()),
            Act::LetOn => Some("a person let work go on with it since".into()),
            Act::Refuse => Some("a person refused it since".into()),
            Act::Comment => None,
        }
    }
}

/// Gives each older version the address and the moves that it had when the next one came. A history has them only on the
/// newest version. Without them, a past that ends earlier would not know the links to a fact that moved.
fn know_their_address(versions: &mut [Record]) {
    let Some((newest, older)) = versions.split_last_mut() else { return };
    let mut next = newest.commit;
    for record in older.iter_mut().rev() {
        let count = newest.addresses.iter().take_while(|left| left.commit < next).count();
        record.addresses = newest.addresses[..count].to_vec();
        record.before.clone_from(&newest.before);
        let stood = record.addresses.last().map(|left| &left.to);
        record.key = stood.or(newest.addresses.first().map(|left| &left.key)).unwrap_or(&newest.key).clone();
        next = record.commit;
    }
}

/// Also one from before they were folders: it accepts nothing more, and what it accepted can still be seen and taken back.
fn a_mandate(key: &Key) -> Result<(), Error> {
    if Mandate::is_place(key) || Mandate::is_old(key) {
        return Ok(());
    }
    Err(Error::Invalid(format!("`{key}` is no mandate: name one, such as `{}/tea-prices`", Mandate::FOLDER)))
}

impl<S: Store> Team<S> {
    /// Every mandate of the space, and how far each is. Needs `read`.
    pub async fn mandates(&self, who: &Who) -> Result<MandateList, Error> {
        self.may(who, Role::Read, "looking at the mandates")?;
        self.refresh().await?;
        let keys: BTreeSet<Key> = self.index().mandates_suggested().cloned().collect();
        let (records, unreadable) = self.readable(keys.clone()).await?;
        let given = self.mandates_given().await?;
        let mut mandates = Vec::new();
        for key in keys {
            let newest = records.get(&key);
            let given = given.iter().find(|given| given.key == key);
            let is_one = |record: &Record| {
                folder_of(&record.fact.value).is_some() && !Artifact::is_trashed(&record.fact)
            };
            if given.is_none() && !newest.is_some_and(is_one) && !unreadable.iter().any(|one| one.key == key)
            {
                continue;
            }
            mandates.push(self.mandate_line(key, newest, given).await?);
        }
        telling::nest(&mut mandates);
        let old = Key::parse(Mandate::OLD).ok();
        let old = self.store().scan(old.as_ref(), Page::first(NAMED), At::Latest).await?;
        Ok(MandateList { mandates, old })
    }

    /// What people call each of these that is approved: the title that a person saw when they said yes.
    pub async fn mandate_titles(&self, keys: &BTreeSet<Key>) -> Result<BTreeMap<Key, String>, Error> {
        if !keys.iter().any(Mandate::is_place) {
            return Ok(BTreeMap::new());
        }
        self.refresh().await?;
        let given = self.mandates_given().await?;
        let named = given.iter().filter(|one| keys.contains(&one.key));
        Ok(named.map(|one| (one.key.clone(), one.title.clone())).collect())
    }

    /// The approved mandates that work for at least one of these pages, where it stands. Needs `read`.
    pub async fn mandates_over(&self, who: &Who, pages: &[Key]) -> Result<BTreeSet<Key>, Error> {
        self.may(who, Role::Read, "looking at the mandates")?;
        self.refresh().await?;
        let open: Vec<&Key> = pages.iter().filter(|page| !needs_a_person_always(page)).collect();
        let mut over = BTreeSet::new();
        for given in self.mandates_given().await? {
            // One that nobody can read lets nothing count.
            let Ok(files) = &given.says else { continue };
            let place = works_at(&given.key, files.mandate.clone()).covers.scope;
            if open.iter().any(|page| place.as_ref().is_none_or(|place| page.is_within(place))) {
                over.insert(given.key.clone());
            }
        }
        Ok(over)
    }

    async fn mandate_line(
        &self,
        key: Key,
        newest: Option<&Record>,
        given: Option<&Arc<Given>>,
    ) -> Result<MandateLine, Error> {
        let read = match (given, newest) {
            (Some(given), _) => Some(given.says.clone()),
            (None, Some(record)) => self.mandate_in(&key, &record.fact.value),
            (None, None) => None,
        };
        let (says, problem) = match read {
            Some(Ok(files)) => (Some(files.mandate), None),
            Some(Err(unread)) => (None, Some(unread.why)),
            None => (None, Some("it cannot be read".into())),
        };
        let approved = given.map(|given| given.version);
        let no_giver = given.and_then(|given| self.without_giver(given));
        // The newest version needs a yes also if it is the one whose yes ended.
        let counts = approved.filter(|_| !no_giver.as_ref().is_some_and(NoGiver::is_gone));
        let suggested = newest.filter(|record| self.index().mandate_waits(counts, record));
        // Where it came from is told of one version, also if a newer one waits or was refused.
        let stands = given.map_or(newest, |given| given.record.as_ref());
        let writer = |one: &Record| one.by.agent.clone().or_else(|| one.by.person.clone());
        let asked = match stands {
            Some(record) => self.words_for(record).await?,
            None => None,
        };
        let suggested_asked = match suggested {
            Some(record) if approved.is_some() => self.words_for(record).await?,
            Some(_) => asked.clone(),
            None => None,
        };
        let mut line = MandateLine {
            asked,
            plugin: stands.and_then(plugin_of).cloned(),
            given_at: given.filter(|given| !given.by.is_empty()).map(|given| given.since),
            written_by: stands.and_then(writer),
            suggested_by: suggested.and_then(writer),
            suggested_at: suggested.map(|one| one.recorded_at),
            suggested_asked,
            suggested_plugin: suggested.and_then(plugin_of).cloned(),
            title: given
                .map(|given| given.title.clone())
                .or_else(|| newest.map(|record| title_in(&key, &record.fact.value)))
                .unwrap_or_default(),
            mandate: key,
            approved,
            waits: suggested.map(|record| record.version),
            given_by: given.map(|given| given.by.clone()).filter(|by| !by.is_empty()),
            in_words: says.as_ref().map(in_words),
            says,
            problem,
            around: Vec::new(),
            held: Vec::new(),
            without: Vec::new(),
            over: given.is_some_and(|given| given.ends().is_some_and(|ends| self.now() > ends)),
            without_giver: no_giver.map(|gone| gone.why().to_owned()),
            paused: None,
            today: 0,
            accepted: 0,
            stopped: 0,
            corrected: 0,
            of_last: 0,
        };
        let Some(given) = given else { return Ok(line) };
        let Tally { day, today, accepted, stopped, last, paused, .. } = self.count(given).await?.tally;
        line.today = if day == day_of(self.now()) { today } else { 0 };
        (line.accepted, line.stopped, line.paused) = (accepted, stopped, paused);
        (line.corrected, line.of_last) = (self.corrected(&last).await?.len(), last.len());
        Ok(line)
    }

    /// Stops one mandate, or all. Nothing is accepted by them after that, also not what is being written just now, because
    /// each change is stored only if the tally of its mandate did not move. Needs `approve`.
    pub async fn pause_mandates(&self, who: &Who, ask: &PauseMandate) -> Result<MandateList, Error> {
        let why = match ask.why.trim() {
            "" => format!("{} stopped it", who.name),
            why => why.to_owned(),
        };
        let pause = Pause { by: Some(who.name.to_string()), at: self.now(), why, corrected: Vec::new() };
        self.change_tallies(who, ask.mandate.as_ref(), OnlyPeople::PauseMandate.words(), |tally| {
            if tally.paused.is_none() {
                tally.paused = Some(pause.clone());
            }
        })
        .await
    }

    /// Goes on with a mandate, whoever or whatever stopped it. Needs `approve`.
    pub async fn resume_mandate(&self, who: &Who, ask: &ResumeMandate) -> Result<MandateList, Error> {
        self.change_tallies(who, Some(&ask.mandate), OnlyPeople::ResumeMandate.words(), |tally| {
            if tally.paused.take().is_some() {
                // Else the same corrections would stop it again at once.
                tally.last.clear();
            }
        })
        .await
    }

    async fn change_tallies(
        &self,
        who: &Who,
        only: Option<&Key>,
        what: &'static str,
        change: impl Fn(&mut Tally) + Send + Sync,
    ) -> Result<MandateList, Error> {
        self.may(who, Role::Approve, what)?;
        only.map_or(Ok(()), a_mandate)?;
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let mut given = self.mandates_given().await?;
            if let Some(only) = only {
                given.retain(|given| given.key == *only);
                if given.is_empty() {
                    return Err(Error::Invalid(format!(
                        "no person approved a mandate at `{only}`, so it accepts nothing: `factkeep mandate list` \
                         shows all"
                    )));
                }
            }
            let (mut writes, mut expected) = (Vec::new(), Vec::new());
            for given in &given {
                let mut count = self.count(given).await?;
                let before = count.tally.clone();
                change(&mut count.tally);
                if count.tally != before {
                    let Some((write, still)) = count.write() else { continue };
                    writes.push(write);
                    expected.push(still);
                }
            }
            if !writes.is_empty() {
                match self.store().commit(writes, expected, author(who)).await {
                    Err(StoreError::Conflict { .. }) => continue,
                    done => drop(done?),
                }
            }
            return self.mandates(who).await;
        }
        Err(Error::Busy)
    }

    /// The facts that a mandate accepted and that still stand as it accepted them. Needs `read`.
    pub async fn accepted(&self, who: &Who, ask: &AcceptedAsk) -> Result<AcceptedList, Error> {
        self.may(who, Role::Read, "looking at what a mandate accepted")?;
        a_mandate(&ask.mandate)?;
        self.refresh().await?;
        let mut accepted = self.index().accepted_under(&ask.mandate, ask.since);
        accepted.sort_by(|one, other| (other.at, &one.what.key).cmp(&(one.at, &other.what.key)));
        let total = accepted.len();
        accepted.truncate(LISTED);
        self.name_values(accepted.iter_mut().map(|one| (&one.what.key, &mut one.title)).collect()).await?;
        let first: Vec<_> = accepted.iter().take(NAMED).map(|one| one.what.clone()).collect();
        for (one, moved) in accepted.iter_mut().zip(self.moved(&first).await?) {
            one.moved = moved;
        }
        Ok(AcceptedList { accepted, total })
    }

    /// What one mandate left to a person, with its own reason for each. Needs `read`.
    pub async fn left(&self, who: &Who, ask: &LeftAsk) -> Result<LeftList, Error> {
        self.may(who, Role::Read, "looking at what a mandate left")?;
        a_mandate(&ask.mandate)?;
        self.refresh().await?;
        let mut left = self.index().left_by(&ask.mandate);
        left.sort_by(|one, other| (other.at, &one.what.key).cmp(&(one.at, &other.what.key)));
        let total = left.len();
        left.truncate(LISTED);
        self.name_values(left.iter_mut().map(|one| (&one.what.key, &mut one.title)).collect()).await?;
        let first: Vec<_> = left.iter().take(NAMED).map(|one| one.what.clone()).collect();
        for (one, moved) in left.iter_mut().zip(self.moved(&first).await?) {
            one.moved = moved;
        }
        Ok(LeftList { left, total })
    }

    /// Takes back what a mandate accepted, all of it in one commit or nothing. Without `yes` it only says what it would do.
    /// Needs `approve`.
    pub async fn undo(&self, who: &Who, ask: &UndoMandate) -> Result<Undone, Error> {
        self.may(who, Role::Approve, OnlyPeople::UndoMandate.words())?;
        a_mandate(&ask.mandate)?;
        if ask.since.is_some() == ask.only.is_some() {
            return Err(Error::Invalid(
                "say either since when, or which one version is taken back, and not both".into(),
            ));
        }
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let upto = self.index().upto;
            let Taking { back, kept, later, is_moved } = self.to_take_back(who, ask, upto).await?;
            if is_moved {
                // They would take back something else than they saw, so they look again.
                let again = UndoMandate { yes: false, saw: None, ..ask.clone() };
                return Box::pin(self.undo(who, &again)).await;
            }
            let mut undone = Undone {
                done: false,
                upto: ask.saw.map_or(upto, |saw| saw.min(upto)),
                later,
                rests: self.resting_on(&back).await?,
                back: back
                    .iter()
                    .map(|one| TakenBack {
                        from: Dependency::new(one.from.key.clone(), one.from.version),
                        again: one.again.as_ref().map(|again| again.version),
                        now: None,
                    })
                    .collect(),
                kept,
            };
            if !ask.yes || back.is_empty() {
                return Ok(undone);
            }
            let (mut writes, mut expected, mut beside) = (Vec::new(), Vec::new(), Vec::new());
            for one in back {
                let key = one.from.key.clone();
                let expect = |key, version| Expected { key, version };
                expected.push(expect(key.clone(), Some(one.from.version)));
                expected.push(expect(Review::decision_key(&key), one.decision));
                expected.push(expect(Ruling::key(&key), one.ruling));
                let words = taken_back(who, &one, ask.why.trim());
                let made = one.again.as_ref().and_then(|again| again.made.clone());
                let mut fact = match one.again {
                    Some(again) => again.fact,
                    None => Fact { status: Status::Wrong, ..one.from.fact },
                };
                fact.text = if fact.text.is_empty() { words } else { format!("{words}\n\n{}", fact.text) };
                writes.push(Write { made, ..Write::new(key, fact) });
                beside.extend(one.beside.map(|(key, fact)| Write::new(key, fact)));
            }
            writes.extend(beside);
            let expected = self.as_the_store_sees(&writes, expected);
            match self.store().commit(writes, expected, author(who)).await {
                Err(StoreError::Conflict { .. }) => {}
                done => {
                    let versions = done?.versions;
                    for (one, version) in undone.back.iter_mut().zip(versions) {
                        one.now = Some(version);
                    }
                    undone.done = true;
                    self.stop_corrected(who).await;
                    return Ok(undone);
                }
            }
        }
        Err(Error::Busy)
    }

    async fn stories(&self, keys: &[Key]) -> Result<Vec<Story>, Error> {
        let mut found = Vec::new();
        for part in keys.chunks(PART) {
            let all = part.iter().flat_map(|key| [key.clone(), Review::decision_key(key), Ruling::key(key)]);
            let mut all = self.history(&all.collect::<Vec<_>>()).await?.into_iter();
            while let (Some(mut versions), Some(decisions), Some(rulings)) =
                (all.next(), all.next(), all.next())
            {
                know_their_address(&mut versions);
                found.push(Story { versions, decisions, rulings });
            }
        }
        Ok(found)
    }

    async fn to_take_back(&self, who: &Who, ask: &UndoMandate, upto: CommitId) -> Result<Taking, Error> {
        let saw = ask.saw.map_or(upto, |saw| saw.min(upto));
        let keys = match &ask.only {
            Some(only) => vec![self.index().names.link(only).key],
            None => self.index().ever_ruled(&ask.mandate),
        };
        let only = ask.only.as_ref().map(|only| only.version);
        let (mut back, mut kept, mut later, mut is_moved) = (Vec::new(), Vec::new(), Vec::new(), false);
        for story in self.stories(&keys).await? {
            let is_asked = |version: Version| {
                only.is_none_or(|only| only == version)
                    && story.is_by(version, &ask.mandate, ask.since, |link| self.index().names.link(link).key)
            };
            // What was accepted later is not among what they saw.
            let is_taken = |version: Version| is_asked(version) && story.was_there(version, saw);
            let Some(newest) = story.versions.last() else { continue };
            let Some(accepted) = story.versions.iter().rfind(|one| is_taken(one.version)) else {
                if is_asked(newest.version) {
                    later.push(Dependency::new(newest.key.clone(), newest.version));
                }
                continue;
            };
            if let Some(why) = story.since(accepted.version) {
                // It would have gone back when they looked.
                is_moved |= ask.saw.is_some() && story.at(saw).since(accepted.version).is_none();
                kept.push(KeptBack {
                    now: Dependency::new(newest.key.clone(), newest.version),
                    accepted: accepted.version,
                    why,
                });
                continue;
            }
            let again = story.before(accepted.version, is_taken);
            // They saw which value comes back.
            let then = story.at(saw);
            is_moved |= again.map(|one| one.version)
                != then.before(accepted.version, is_taken).map(|one| one.version);
            let next = Dependency::new(newest.key.clone(), Version(newest.version.0 + 1));
            back.push(Back {
                from: newest.clone(),
                beside: again.and_then(|again| story.beside(who, again, next)),
                again: again.cloned(),
                decision: story.decisions.last().map(|last| last.version),
                ruling: story.rulings.last().map(|last| last.version),
            });
        }
        if back.is_empty()
            && kept.is_empty()
            && later.is_empty()
            && let Some(only) = &ask.only
        {
            return Err(Error::Invalid(format!(
                "`{}` did not accept version {} of `{}`: `factkeep explain {}` says how it came",
                ask.mandate, only.version.0, only.key, only.key
            )));
        }
        Ok(Taking { back, kept, later, is_moved })
    }

    /// What rests on these versions now.
    async fn resting_on(&self, back: &[Back]) -> Result<Vec<Dependency>, Error> {
        if back.is_empty() {
            return Ok(Vec::new());
        }
        let taken: BTreeSet<(&Key, Version)> =
            back.iter().map(|one| (&one.from.key, one.from.version)).collect();
        let found = self.facts().find(&Search::default(), usize::MAX).await?;
        let rests = found.facts.into_iter().map(|seen| seen.record).filter(|record| {
            !taken.contains(&(&record.key, record.version))
                && record.fact.rests_on.iter().any(|link| taken.contains(&(&link.key, link.version)))
        });
        Ok(rests.map(|record| Dependency::new(record.key, record.version)).collect())
    }

    /// What a mandate would have done with the changes of the last days. It writes nothing. Needs `read`.
    pub async fn try_mandate(&self, who: &Who, ask: &TryMandate) -> Result<Tried, Error> {
        self.may(who, Role::Read, "trying a mandate")?;
        if !(1..=366).contains(&ask.days) {
            return Err(Error::Invalid(format!("{} days cannot be tried: give 1 to 366", ask.days)));
        }
        let at = match &ask.at {
            Some(at) => at.clone(),
            None => Mandate::key("new").ok_or(Error::Busy)?,
        };
        if let Some(problem) = mandate_problem(&at, &ask.says) {
            return Err(Error::Invalid(format!("`{at}`: {problem}")));
        }
        self.refresh().await?;
        let since = self.now().as_millis() - i64::from(ask.days) * DAY;
        let mandate = &works_at(&at, ask.says.clone());
        // Those around it are asked too, the nearest first.
        let given = self.mandates_given().await?;
        let around: Vec<&Given> = Mandate::around(&at)
            .filter_map(|above| given.iter().find(|given| given.key == above).map(|given| &**given))
            .collect();
        let keys: Vec<Key> = {
            let index = self.index();
            let scope = mandate.covers.scope.as_ref();
            let keys = index.keys().filter(|key| scope.is_none_or(|scope| key.is_within(scope)));
            keys.filter(|key| !needs_a_person_always(key)).cloned().collect()
        };
        let stories = self.stories(&keys).await?;
        let mut changes = Vec::new();
        for story in &stories {
            let Some(key) = story.key() else { continue };
            for record in story.versions.iter().filter(|record| record.recorded_at.as_millis() >= since) {
                let sources = self.sources_of(&record.fact);
                let past = story.past().before(record.version);
                let offered = Offered { key, fact: &record.fact, by: &record.by, sources: &sources, past };
                if waits_for_a_yes(&record.fact) && covers(mandate, &offered) {
                    changes.push((key, record, sources, story));
                }
            }
        }
        changes.sort_by_key(|(key, record, ..)| (record.commit, *key));
        let mut tried = Tried {
            in_words: in_words(mandate),
            around: around.iter().map(|given| given.key.clone()).collect(),
            changes: changes.len(),
            ..Tried::default()
        };
        let mut days: BTreeMap<String, u32> = BTreeMap::new();
        for (key, record, sources, story) in changes {
            let past = story.past().before(record.version);
            let offered = Offered { key, fact: &record.fact, by: &record.by, sources: &sources, past };
            let what = Dependency::new(key.clone(), record.version);
            let said = story.said(record.version);
            let is_corrected = is_corrected(record.version, &story.versions, &story.decisions);
            tried.decided += usize::from(is_corrected || said.is_some());
            let today = days.entry(day_of(record.recorded_at)).or_default();
            let full = |mandate: &Mandate, today: u32| {
                (today >= mandate.per_day)
                    .then(|| format!("{} were accepted on that day, which is the limit", mandate.per_day))
            };
            let mut why = self.would_stop(mandate, &offered, record.recorded_at).await?;
            why = why.or_else(|| full(mandate, *today));
            for given in &around {
                if why.is_some() {
                    break;
                }
                let why_not = match given.mandate() {
                    None => Some("it cannot be read".into()),
                    Some(outer) if !covers(outer, &offered) => Some("it does not cover this".into()),
                    // At least what this one accepted counts for the day of the one around it.
                    Some(outer) => self
                        .would_stop(outer, &offered, record.recorded_at)
                        .await?
                        .or_else(|| full(outer, *today)),
                };
                why = why_not
                    .map(|why| format!("`{}`, which stands around it: {why}", Mandate::name(&given.key)));
            }
            if let Some(why) = why {
                tried.stopped.push(WouldStop { what, why });
                continue;
            }
            *today += 1;
            tried.accepted += 1;
            if is_corrected {
                tried.mistakes.push(WouldAccept { what, refused: said == Some(Act::Refuse) });
            }
        }
        tried.mistakes_total = tried.mistakes.len();
        tried.mistakes.truncate(NAMED);
        tried.stopped.reverse();
        tried.stopped.truncate(NAMED);
        Ok(tried)
    }

    /// Why a mandate would have left this change to a person at that time.
    async fn would_stop(
        &self,
        mandate: &Mandate,
        offered: &Offered<'_>,
        at: Timestamp,
    ) -> Result<Option<String>, Error> {
        if let Some(stopped) = kept_by_a_person(mandate, offered) {
            return Ok(Some(stopped.why));
        }
        let mut checks: Vec<_> = mandate.checks.iter().collect();
        checks.sort_by_key(|check| check.turn());
        for check in checks {
            let other = match compares_with(mandate, check, offered.key) {
                Some(key) => {
                    let then = self.facts().at(View::AsOf(at))?;
                    let seen = then.get(std::slice::from_ref(&key)).await?.pop().flatten();
                    seen.map(|seen| self.compared(seen))
                }
                None => None,
            };
            let said = checked(check, offered, other.as_ref().map(Compared::as_other).as_ref());
            if said.says != Says::Yes {
                return Ok(Some(said.why));
            }
        }
        Ok(None)
    }
}

impl Story {
    /// What makes the version that comes back count as it did: the yes of whoever brings it back, if a person had approved
    /// it, or the word of the mandate that had accepted it.
    fn beside(&self, who: &Who, again: &Record, next: Dependency) -> Option<(Key, Fact)> {
        if self.is_approved(again.version) {
            let review = Review { act: Act::Approve, at: None, by: who.name.to_string(), seal: None };
            let mut fact = Fact::new(review.to_value(), Kind::Asserted, Status::Supported);
            fact.text = format!("Version {} of it was approved, and it stands here again.", again.version.0);
            let key = Review::decision_key(&next.key);
            fact.rests_on = vec![next];
            return Some((key, fact));
        }
        let (_, ruling) = accepted_by(again.version, self.past()).filter(|_| waits_for_a_yes(&again.fact))?;
        let ruling = Ruling { sample: false, again: Some(again.version), ..ruling };
        Some((Ruling::key(&next.key), ruling.fact(next)))
    }
}

/// The words that stand with the new version.
fn taken_back(who: &Who, one: &Back, why: &str) -> String {
    let why = if why.is_empty() { String::new() } else { format!(": {why}") };
    let version = one.from.version.0;
    match &one.again {
        Some(again) => format!(
            "{} took back version {version}{why}\nThis is the value of version {} again.",
            who.name, again.version.0
        ),
        None => format!("{} took back version {version}{why}\nThere was no value before it.", who.name),
    }
}
