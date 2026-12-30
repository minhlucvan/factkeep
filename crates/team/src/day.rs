//! What a person looks at first: what needs their yes, what agents ask, and what is new.
//!
//! All of it is worked out, and nobody stores a message. Most of it comes from the index. Only what happened in work is read
//! from the store, for the work that changed since this person looked.

use std::collections::{BTreeMap, BTreeSet};

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use factkeep_contract::{
    Artifact, At, Body, Bytes, CommitId, Dependency, FactId, Key, Store, StoreError, Tally, Timestamp,
    Version,
};
use factkeep_core::day_of;

use crate::Error;
use crate::asking::is_agent;
use crate::files::Hash;
use crate::index::Index;
use crate::mandates::name_in_words;
use crate::shapes::{
    Aside, Beginning, BriefIs, FolderSoFar, MandateDay, NeedsYes, News, PutAside, Role, Sampled, SeenBy,
    Today, WasPutAside, Who,
};
use crate::team::{Team, role};

/// How many things that need a yes, and how many questions, one answer shows.
const SHOWN: usize = 50;
/// How much of what a writer said of a value stands for its name, in characters.
const LONGEST: usize = 120;
/// How much news one answer shows.
const NEWS: usize = 100;
/// How long a person is led through the beginning of a space: 14 days. Whoever wants no folder is not reminded for ever.
const LED: i64 = 14 * DAY;
const DAY: i64 = 24 * 3_600_000;

/// The first agent of each space. A space without it was made in another way, and nobody is led there.
fn admin() -> Key {
    Key::parse("agents/admin").expect("this name is a key")
}

impl<S: Store> Team<S> {
    /// What this person has to look at, after what they have seen, the first of each. Needs `read`, and a person.
    pub async fn today(&self, who: &Who, seen: &SeenBy) -> Result<Today, Error> {
        let mut today = self.whole_day(who, seen).await?;
        today.own.truncate(SHOWN);
        today.yes.truncate(SHOWN);
        today.mine.truncate(SHOWN);
        today.stopped.truncate(SHOWN);
        today.sample.truncate(SHOWN);
        today.questions.truncate(SHOWN);
        today.mentions.truncate(SHOWN);
        today.aside.truncate(SHOWN);
        today.news.truncate(NEWS);
        let waiting = today.yes.iter_mut().chain(&mut today.stopped).chain(&mut today.own);
        let shown = waiting.map(|one| (&one.what.key, &mut one.title));
        let shown = shown.chain(today.sample.iter_mut().map(|one| (&one.what.key, &mut one.title)));
        self.name_values(shown.collect()).await?;
        Ok(today)
    }

    /// A value has no title, so each of these gets what its writer said of it. The index does not hold those words, and they
    /// are read for what is shown.
    pub async fn name_values(&self, mut shown: Vec<(&Key, &mut String)>) -> Result<(), Error> {
        {
            let index = self.index();
            shown.retain(|(key, _)| !key.as_str().starts_with("sys/") && index.title(key).is_none());
        }
        let keys = shown.iter().map(|(key, _)| (*key).clone()).collect();
        // One that nobody can read keeps the name of its place.
        let (found, _) = self.readable(keys).await?;
        for (key, title) in shown {
            let words = found.get(key).and_then(|record| record.fact.text.trim().lines().next());
            if let Some(words) = words.filter(|words| !words.is_empty()) {
                *title = words.chars().take(LONGEST).collect();
                if words.chars().nth(LONGEST).is_some() {
                    title.push('…');
                }
            }
        }
        Ok(())
    }

    /// The same with all that there is, for someone who gives it out in parts.
    pub async fn whole_day(&self, who: &Who, seen: &SeenBy) -> Result<Today, Error> {
        self.may(who, Role::Read, "looking at the day")?;
        if is_agent(who) {
            return Err(Error::Invalid(format!(
                "`{}` is no person, and the day is one of a person: an agent looks at its inbox",
                who.name
            )));
        }
        self.refresh().await?;
        self.look_up_decisions().await?;
        self.look_up_folders().await?;
        self.look_up_own(who.name.as_str()).await?;
        self.look_up_new(seen).await?;
        let (now, decides) = (self.now(), role(who) >= Role::Approve);
        let (mandates, sample) = self.what_mandates_did(now).await?;
        let sample = if decides { sample } else { Vec::new() };
        // Whatever is written after this is told the next time.
        let upto = self.index().upto;
        let mut work = self.news_of_work(who, seen, NEWS).await?;
        // Before the index is held below.
        let mut asked = self.tries_that_ask(who);
        if decides {
            asked.extend(self.checks_that_ask().await?);
        }
        let mentions = self.mentions(who).await?;
        let mut briefs = self.briefs(who).await?.briefs;
        briefs.retain(|one| one.is == BriefIs::Suggested);
        let index = self.index();
        let (mine, said_there) = index.waits_for(&who.name, now);
        // Today says already that it waits for them.
        work.retain(|one| !mine.iter().any(|mine| mine.run == *one.about()));
        let mut yes = if decides { index.needs_a_person() } else { BTreeMap::new() };
        let mut stopped = if decides { index.stopped() } else { Vec::new() };
        // Each is there once, and the reason of the mandate says more.
        stopped.iter().for_each(|one| drop(yes.remove(&one.what.key)));
        let told = yes.keys().chain(stopped.iter().map(|one| &one.what.key));
        let mut apart: BTreeSet<Key> = told.chain(index.accepted_keys()).cloned().collect();
        // A page that only shows how other words work is no news of its own.
        apart.extend(index.only_tried());
        // The start of a work made its page, and is one line.
        apart.extend(work.iter().filter_map(|one| match one {
            News::Work { page, .. } if page.version == Version(1) => Some(page.key.clone()),
            _ => None,
        }));
        // What a mandate left is decided first, and stands there once.
        asked.retain(|key, _| !stopped.iter().any(|one| one.what.key == *key));
        yes.extend(asked);
        // Whoever may not read a page hears nothing of what waits there, and it is not counted.
        let may = |one: &NeedsYes| self.sees_place(who, &index, one.place.as_ref().unwrap_or(&one.what.key));
        yes.retain(|_, one| may(one));
        stopped.retain(may);
        let (mut own, mut yes): (Vec<_>, Vec<_>) =
            yes.into_values().partition(|one| index.is_all_their_own(one, who.name.as_str()));
        let mut news = index.news(who.name.as_str(), seen, &apart);
        // Whoever may not read a page hears nothing of it, and it is not counted.
        news.retain(|one| match one {
            News::Page { page, .. } => index.id(&page.key).is_none_or(|id| self.reads_page(who, id)),
            _ => true,
        });
        news.extend(work);
        news.sort_by_cached_key(|one| (std::cmp::Reverse(one.at()), one.about().clone()));
        for all in [&mut own, &mut yes, &mut stopped] {
            all.sort_by(|one, other| (one.at, &one.what).cmp(&(other.at, &other.what)));
        }
        let questions = index.questions(now).filter(|key| !said_there.contains(*key));
        let may_ask = |key: &&Key| index.entry(key).is_none_or(|entry| self.sees(who, &index, entry));
        let questions = questions.filter(may_ask).filter_map(|key| index.asks_people(key, now));
        let mut questions: Vec<_> = questions.collect();
        questions.extend(index.nobody_took(now).into_iter().filter(|line| may_ask(&&line.key)));
        let mut aside = Vec::new();
        let mut put = |key: &Key, version: Version, title: &str| {
            let kept = seen.aside.get(&kept_as(&index, key));
            let kept = kept.filter(|kept| kept.version == version);
            let until = kept.and_then(|kept| {
                let today = day_there(now, kept.offset);
                kept.until.clone().filter(|until| *until > today)
            });
            let is_aside = until.is_some();
            aside.extend(until.map(|until| {
                let what = Dependency::new(key.clone(), version);
                Aside { what, title: title.to_owned(), until }
            }));
            is_aside
        };
        for all in [&mut own, &mut yes, &mut stopped] {
            all.retain(|one| !put(&one.what.key, one.what.version, &one.title));
        }
        questions.retain(|one| !put(&one.key, one.version, &one.title));
        aside.sort_by(|one, other| (&one.until, &one.what).cmp(&(&other.until, &other.what)));
        let (yes_total, own_total, news_total) = (yes.len(), own.len(), news.len());
        let questions_total = questions.len();
        Ok(Today {
            yes,
            yes_total,
            stopped_total: stopped.len(),
            stopped,
            mandates,
            sample_total: sample.len(),
            sample,
            own,
            own_total,
            mine_total: mine.len(),
            mine,
            questions,
            questions_total,
            mentions_total: mentions.len(),
            mentions,
            aside_total: aside.len(),
            aside,
            briefs,
            news,
            news_total,
            upto: upto.min(index.upto),
        })
    }

    /// Puts aside something that waits for this person, or lets it wait again. Nothing is written: whoever keeps what a
    /// person has seen keeps this too, by the name that comes with it. Needs `read`, and a person.
    pub async fn put_aside(
        &self,
        who: &Who,
        seen: &SeenBy,
        ask: &PutAside,
    ) -> Result<(Key, WasPutAside), Error> {
        let day = self.whole_day(who, seen).await?;
        may_be_ahead(ask.offset)?;
        let today = day_there(self.now(), ask.offset);
        let PutAside { key, version, until, .. } = ask;
        let earlier = day.aside.iter().find(|one| one.what.key == *key && one.what.version == *version);
        if let Some(until) = until {
            let is_a_day = Timestamp::end_of_day(until, 0).is_ok_and(|end| day_of(end) == *until);
            if !is_a_day || *until <= today {
                return Err(Error::Invalid(format!(
                    "`{until}` is no day to come: give one after {today}, such as 2027-01-04"
                )));
            }
            let mut waits = day.own.iter().chain(&day.yes).chain(&day.stopped).map(|one| &one.what);
            let is_it = |one: &Dependency| one.key == *key && one.version == *version;
            let asks = day.questions.iter().any(|one| one.key == *key && one.version == *version);
            if earlier.is_none() && !asks && !waits.any(is_it) {
                return Err(Error::Invalid(format!(
                    "version {} of `{key}` does not wait for you: look at Today again",
                    version.0
                )));
            }
        }
        let name = kept_as(&self.index(), key);
        // The earlier day is one of the clock that it was said by.
        let kept = earlier.and_then(|_| seen.aside.get(&name));
        let undo = match kept {
            Some(kept) => PutAside { until: kept.until.clone(), offset: kept.offset, ..ask.clone() },
            None => PutAside { until: None, ..ask.clone() },
        };
        Ok((name, WasPutAside { now: ask.clone(), undo }))
    }

    /// One line for each mandate that did something since yesterday, is stopped or ends soon, and the sample of the last 30
    /// days at which nobody looked yet, the newest first.
    async fn what_mandates_did(&self, now: Timestamp) -> Result<(Vec<MandateDay>, Vec<Sampled>), Error> {
        let given = self.mandates_given().await?;
        if given.is_empty() {
            return Ok(Default::default());
        }
        let earlier = |by: i64| Timestamp::from_millis(now.as_millis() - by).unwrap_or(now);
        let yesterday = day_of(earlier(DAY));
        let (all, held) = {
            let index = self.index();
            (index.sample(earlier(30 * DAY)), index.held_back())
        };
        let mut lines = Vec::new();
        let titles: BTreeMap<Key, String> =
            given.iter().map(|one| (one.key.clone(), one.title.clone())).collect();
        for one in given {
            let Tally { day, today, paused, .. } = self.count(&one).await?.tally;
            let accepted = if day >= yesterday { today } else { 0 };
            let ends_soon = one.ends().is_none_or(|ends| ends.as_millis() - now.as_millis() < 14 * DAY);
            let waits = held.get(&one.key).copied().unwrap_or_default();
            let is_over = one.ends().is_none_or(|ends| now > ends);
            // One that is over needs more than a yes.
            let no_giver = self.without_giver(&one).filter(|_| !is_over);
            let without_giver = no_giver.map(|gone| gone.why().to_owned());
            let is_stopped = paused.is_some() || without_giver.is_some();
            if accepted == 0 && waits == 0 && !is_stopped && (is_over || !ends_soon) {
                continue;
            }
            let own = all
                .iter()
                .filter(|(sampled, _, around)| sampled.mandate == one.key || around.contains(&one.key));
            lines.push(MandateDay {
                mandate: one.key.clone(),
                title: one.title.clone(),
                day,
                accepted,
                waits,
                paused,
                without_giver,
                until: one.mandate().filter(|_| ends_soon).map(|mandate| mandate.until.clone()),
                sample: own.clone().count(),
                looked: own.filter(|(_, looked, _)| *looked).count(),
            });
        }
        let mut sample: Vec<Sampled> =
            all.into_iter().filter(|(_, looked, _)| !looked).map(|(sampled, ..)| sampled).collect();
        for one in &mut sample {
            one.under = titles.get(&one.mandate).cloned().unwrap_or_else(|| name_in_words(&one.mandate));
        }
        sample.sort_by(|one, other| (other.at, &one.what.key).cmp(&(one.at, &other.what.key)));
        Ok((lines, sample))
    }

    /// Finds out which pages of folders came after this person looked. Each is looked up once.
    async fn look_up_new(&self, seen: &SeenBy) -> Result<(), Error> {
        let (upto, unsure) = self.index().maybe_new(seen);
        for keys in unsure.chunks(SHOWN * 10) {
            let then: Vec<Key> = {
                let index = self.index();
                keys.iter().map(|key| index.at_any_time(key)).collect()
            };
            let found = match self.store().get_many(&then, At::Commit(upto)).await {
                // It counts as one that was here, and is told as a change.
                Err(StoreError::Unreadable(_)) => continue,
                found => found?,
            };
            for (key, record) in keys.iter().zip(found) {
                self.index().looked_up_new(key.clone(), upto, record.is_some());
            }
        }
        Ok(())
    }

    /// Whether anything goes on only after a person approved this, as Today counts it. Needs `read`.
    pub async fn needs_a_yes(&self, who: &Who, key: &Key) -> Result<bool, Error> {
        self.may(who, Role::Read, "looking at a page")?;
        self.refresh().await?;
        self.look_up_decisions().await?;
        Ok(self.index().needs_a_yes(key))
    }
}

impl<S: Store> Team<S> {
    /// How far a new space is. Needs `read`.
    pub async fn beginning(&self, who: &Who) -> Result<Beginning, Error> {
        self.may(who, Role::Read, "looking at how a space begins")?;
        let versions = self.store().history(&[admin()], At::Latest).await?.pop().unwrap_or_default();
        let is_new = versions.first().is_some_and(|first| {
            self.now().as_millis() - first.recorded_at.as_millis() < LED
                && Artifact::read(&first.fact).is_some()
        });
        if !is_new {
            return Ok(Beginning::default());
        }
        self.refresh().await?;
        self.look_up_folders().await?;
        let mut folders = Vec::new();
        let all = self.index().folders();
        for (key, pages) in all {
            let approved = !self.ever_kept(&key).await?.is_empty();
            folders.push(FolderSoFar { key, approved, pages });
        }
        Ok(Beginning { is_new, folders })
    }
}

impl News {
    /// When it was.
    #[must_use]
    pub fn at(&self) -> Timestamp {
        match self {
            Self::Page { at, .. } | Self::Folder { at, .. } | Self::Answer { at, .. } => *at,
            Self::Work { happened, .. } => happened.at,
        }
    }

    /// The page, the rule of the folder, the question or the run that it is about. No other news has the same.
    #[must_use]
    pub fn about(&self) -> &Key {
        match self {
            Self::Page { page, .. } => &page.key,
            Self::Folder { folder, .. } => folder,
            Self::Answer { question, .. } => question,
            Self::Work { run, .. } => run,
        }
    }
}

impl SeenBy {
    /// Up to where this person has seen a page. After a backup the store can be behind what they saw, and then nothing
    /// counts as seen, or they would miss what comes next.
    #[must_use]
    pub fn of(&self, page: &Key, id: Option<&FactId>, newest: CommitId) -> CommitId {
        let page = id.map_or_else(|| self.pages.get(page), |id| self.pages.get(&id.address()));
        let all = [Some(self.upto), page.copied()].into_iter().flatten();
        all.filter(|upto| *upto <= newest).max().unwrap_or_default()
    }
}

/// The day of a moment by a clock that is this many minutes ahead of UTC.
pub(crate) fn day_there(moment: Timestamp, offset: Option<i32>) -> String {
    let there = moment.as_millis() + i64::from(offset.unwrap_or(0)) * 60_000;
    day_of(Timestamp::from_millis(there).unwrap_or(moment))
}

/// Refuses what no clock on earth is ahead or behind.
pub(crate) fn may_be_ahead(offset: Option<i32>) -> Result<(), Error> {
    match offset {
        Some(offset) if !(-840..=840).contains(&offset) => Err(Error::Invalid(format!(
            "no clock is {offset} minutes ahead of UTC: give -840 to 840, such as 60 for one hour ahead"
        ))),
        _ => Ok(()),
    }
}

/// What something is called where it stands what a person put aside: a page by what it is, so that it can move.
fn kept_as(index: &Index, key: &Key) -> Key {
    index.id(key).map_or_else(|| key.clone(), FactId::address)
}

/// The folder outside whose file this version holds, byte for byte. Anyone can write the same bytes again, so it came
/// from there only if who keeps the folder wrote it.
pub(crate) fn came_from(artifact: &Artifact) -> Option<Key> {
    let file = artifact.from_file.as_ref()?;
    let is_same = match &artifact.body {
        Body::Markdown(text) | Body::Html(text) => Hash::of(text.as_bytes()).to_string() == file.sha256,
        Body::File(held) => match &held.bytes {
            Bytes::Outside { sha256, .. } => *sha256 == file.sha256,
            Bytes::Base64(text) => {
                BASE64_STANDARD.decode(text).is_ok_and(|bytes| Hash::of(&bytes).to_string() == file.sha256)
            }
        },
        _ => false,
    };
    is_same.then(|| file.folder.clone())
}
