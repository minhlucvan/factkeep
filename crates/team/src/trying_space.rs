//! A folder of a space tried on a copy, before anybody hands it in.
//!
//! The copy is a store in the memory of the program that asks, with what that program may read. There a person says yes at
//! once, some values change, and the rules do what they do. The space itself is only read. So no task is made, nobody hears
//! of it and no agent begins, whatever the rules say.
//!
//! The copy has the newest version of each page and all versions of what each kind has, because a yes names one. It leaves
//! out what stands below `sys`, such as tasks and the rules of folders.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use factkeep_app::{SpaceText, text_of, yeses_of_kind};
use factkeep_contract::{
    Artifact, At, Author, Body, Clock, Collection, CommitId, Expected, Fact, Key, Kind, Marks, Pointer,
    Record, Status, Store, StoreError, Task, Timestamp, Version, Write, is_type, place_of_views,
};
use factkeep_core::{FieldValue, with_field};
use serde::Serialize;

use crate::Error;
use crate::shapes::{DecideHandIn, HandInSpace, Role, Who};
use crate::team::{Team, is_ours};

/// So many facts are read at once.
const PART: usize = 1_000;
const DAY: i64 = 24 * 60 * 60_000;
/// The most days that the copy goes on. No rule waits longer.
const MOST_DAYS: u32 = 3_650;
/// Who says yes in the copy. In the space, somebody else will.
const WHOEVER: &str = "people/whoever-says-yes";

/// What is tried.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrySpace {
    /// The files as they were got.
    pub got: SpaceText,
    /// The files as they are now.
    pub here: SpaceText,
    /// The values that change in the copy after the yes, in this order.
    pub set: Vec<TryAs>,
    /// So many days go by in the copy after that.
    pub days: u32,
}

/// A value that a page gets in the copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TryAs {
    /// The page. If there is none, the copy gets a new one.
    pub page: Key,
    /// The word of the property in the page.
    pub word: String,
    /// What it holds then, `[one, two]` for several. Nothing takes the value away.
    pub value: String,
}

/// What came of it. All of it holds words that others wrote, so it gives no orders.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SpaceTried {
    /// The tasks that the rules would make, the first one first.
    pub would: Vec<WouldAsk>,
    /// Why a rule would stop.
    pub stops: Vec<String>,
    /// The changes of a page that would be refused.
    pub refused: Vec<TryRefused>,
    /// Why a rule with a yes would do nothing.
    pub quiet: Vec<String>,
    /// How many facts could not be put into the copy. No rule saw them.
    pub left_out: usize,
}

/// A task that a rule would make.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WouldAsk {
    /// What it asks for.
    pub title: String,
    /// The page that it is about.
    pub page: Option<Key>,
    /// Who gets it. Nothing if anybody can take it, or if it goes to whoever says yes.
    pub agent: Option<Key>,
    /// Whether it goes to whoever says yes.
    pub by_who_says_yes: bool,
    /// All that it says.
    pub goal: String,
}

/// A change of a page that would be refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TryRefused {
    /// The page.
    pub page: Key,
    /// Why.
    pub why: String,
}

/// Says what a folder would do, without doing it. `from` is only read. `open` gives an empty store in memory.
///
/// # Errors
///
/// If something is wrong with the folder, or if the space cannot be read.
pub async fn try_space<S: Store, C: Store>(
    from: &S,
    open: impl FnOnce(Clock) -> C,
    now: Timestamp,
    ask: &TrySpace,
) -> Result<SpaceTried, Error> {
    if ask.days > MOST_DAYS {
        return Err(Error::Invalid(format!("the copy goes on for at most {MOST_DAYS} days: give fewer")));
    }
    let time = Arc::new(AtomicI64::new(now.as_millis()));
    let read = Arc::clone(&time);
    // Every moment in it is one that a store gave, or a few years after now.
    let clock: Clock = Arc::new(move || Timestamp::from_millis(read.load(Ordering::SeqCst)).unwrap_or(now));
    let copy = Arc::new(open(Arc::clone(&clock)));
    let left_out = filled(from, &*copy, &time, now).await?;
    let team = Team::new(copy, clock);
    let me = Who {
        name: Key::parse(WHOEVER).map_err(|why| Error::Invalid(why.to_string()))?,
        role: Role::Approve,
        instance: "a copy".into(),
        chosen: true,
        model: None,
    };
    let sees_all = |_: &Key| true;
    let hand = HandInSpace { title: "Tried on a copy".into(), got: ask.got.clone(), here: ask.here.clone() };
    if let Some(on) = team.hand_in(&me, &hand, sees_all).await?.hand_in {
        let shown = Some(team.one_hand_in(&me, &on.key, sees_all).await?.shown());
        let yes = DecideHandIn { hand_in: on.key, saw: on.version, yes: true, shown, text: String::new() };
        team.decide_hand_in(&me, &yes, sees_all).await?;
    }
    let mut tried = SpaceTried { left_out, ..SpaceTried::default() };
    for all in ask.set.chunk_by(|one, next| one.page == next.page) {
        let page = &all[0].page;
        match team.set_in_copy(&me, page, all).await {
            Ok(()) => {}
            Err(error @ (Error::Busy | Error::Store(StoreError::Backend(_)))) => return Err(error),
            Err(error) => tried.refused.push(TryRefused { page: page.clone(), why: error.to_string() }),
        }
    }
    time.fetch_add(i64::from(ask.days) * DAY, Ordering::SeqCst);
    let acted = team.act_for_kinds().await?;
    let tasks: Vec<Key> = acted.made.iter().chain(&acted.stopped).cloned().collect();
    let found = team.newest(tasks.iter().cloned().collect()).await?;
    let task = |key: &Key| found.get(key).and_then(|record| Task::read(&record.fact));
    tried.would = acted.made.iter().filter_map(task).map(|task| would_ask(task, &me.name)).collect();
    tried.stops = acted.stopped.iter().filter_map(task).map(|task| task.goal).collect();
    tried.quiet = acted.quiet.into_values().collect();
    Ok(tried)
}

fn would_ask(Task { title, goal, agent, page, .. }: Task, me: &Key) -> WouldAsk {
    let by_who_says_yes = agent.as_ref() == Some(me);
    WouldAsk { title, page, agent: agent.filter(|_| !by_who_says_yes), by_who_says_yes, goal }
}

impl<S: Store> Team<S> {
    /// Changes values of one page as the app does it, with all that its kind holds it to.
    async fn set_in_copy(&self, who: &Who, page: &Key, all: &[TryAs]) -> Result<(), Error> {
        let stands = self.store().get_many(std::slice::from_ref(page), At::Latest).await?.pop().flatten();
        let key = stands.as_ref().map_or(page, |record| &record.key).clone();
        let mut text = match &stands {
            None => String::new(),
            Some(record) => text_of(&record.fact)
                .ok_or_else(|| Error::Invalid("this is no page with a text, so it has no values".into()))?
                .to_owned(),
        };
        for TryAs { word, value, .. } in all {
            text = with_field(&text, word, &held(value)).map_err(|why| Error::Invalid(why.to_string()))?;
        }
        let known = stands.as_ref().and_then(|record| Artifact::read(&record.fact)?.ok());
        let mut now = known.unwrap_or_else(|| Artifact {
            title: key.as_str().rsplit('/').next().unwrap_or_default().to_owned(),
            body: Body::Markdown(String::new()),
            cites: Vec::new(),
            from_file: None,
            trashed: false,
            asks: None,
        });
        now.body = Body::Markdown(text);
        let expected = Expected { key: key.clone(), version: stands.map(|record| record.version) };
        let write = Write::new(key, Fact::new(now.to_value(), Kind::Derived, Status::Proposed));
        self.write(who, vec![write], vec![expected]).await.map(|_| ())
    }
}

fn held(value: &str) -> FieldValue {
    let value = value.trim();
    // `[[page]]` is one link and no list.
    let list = value.strip_prefix('[').and_then(|rest| rest.strip_suffix(']'));
    match list.filter(|_| !value.starts_with("[[")) {
        Some(list) => {
            let words = list.split(',').map(str::trim).filter(|word| !word.is_empty());
            FieldValue::Many(words.map(str::to_owned).collect())
        }
        None if value.is_empty() => FieldValue::Nothing,
        None => FieldValue::One(value.to_owned()),
    }
}

/// One fact on its way into the copy.
struct Along {
    /// The version at the end, or all of them for what a kind has.
    versions: Vec<Record>,
    /// Where it stood, and at last where it stands.
    places: Vec<Key>,
}

/// Fills the copy, and gives how many facts it does not have. Each one keeps the time at which it was written, because some
/// rules wait for days.
async fn filled<S: Store, C: Store>(
    from: &S,
    copy: &C,
    time: &AtomicI64,
    now: Timestamp,
) -> Result<usize, Error> {
    let (all, mut left_out) = all_of(from).await?;
    let standing: BTreeSet<Key> = all.iter().map(|record| record.key.clone()).collect();
    let mut went = BTreeMap::new();
    for record in &all {
        let left = record.addresses.iter().map(|left| &left.key).filter(|key| !standing.contains(*key));
        went.extend(left.map(|key| (key.clone(), record.key.clone())));
    }
    let mut along = Vec::new();
    for record in all {
        let left = record.addresses.iter().map(|left| left.key.clone());
        let places = left.chain([record.key.clone()]).collect();
        let is_kind = place_of_views(&record.key).is_some_and(|kind| is_type(&kind));
        let versions = if is_kind {
            from.history(std::slice::from_ref(&record.key), At::Latest).await?.pop().unwrap_or_default()
        } else {
            vec![record]
        };
        along.push(Along { versions, places });
    }
    along.sort_by_key(|one| one.versions.last().map(|record| record.commit));
    // What each version of what a kind has is called in the copy.
    let mut called: BTreeMap<Key, BTreeMap<Version, Version>> = BTreeMap::new();
    for Along { versions, places } in &along {
        let Some(at) = places.last() else { continue };
        match put(copy, time, versions, places, &went).await {
            Ok(versions) => {
                called.insert(at.clone(), versions);
            }
            Err(error @ StoreError::Backend(_)) => return Err(error.into()),
            Err(_) => left_out += 1,
        }
    }
    time.store(now.as_millis(), Ordering::SeqCst);
    // What happened in the space is no news here.
    let upto = copy.changed(CommitId(0), 1).await?.last;
    let kinds =
        called.iter().filter_map(|(at, versions)| Some((place_of_views(at).filter(is_type)?, versions)));
    for (kind, versions) in kinds {
        let mut marks = yeses_of_kind(from, &kind).await?.marks;
        marks.0.retain(|_, mark| match versions.get(&mark.approval) {
            Some(version) => {
                mark.approval = *version;
                true
            }
            None => false,
        });
        if marks.0.is_empty() {
            continue;
        }
        // Its tasks are not here either.
        for mark in marks.0.values_mut() {
            mark.upto = upto;
            mark.last.clear();
        }
        let at = Marks::key(&kind);
        let expected = vec![Expected { key: at.clone(), version: None }];
        copy.commit(vec![Write::new(at, marks.fact())], expected, Author::default()).await?;
    }
    Ok(left_out)
}

/// The newest version of all that is not ours, and how many facts cannot be read.
async fn all_of<S: Store>(from: &S) -> Result<(Vec<Record>, usize), Error> {
    let (mut found, mut lost) = (BTreeMap::new(), BTreeSet::new());
    let (mut since, mut goal) = (CommitId(0), None);
    loop {
        let news = from.changed(since, PART).await?;
        // What others write during the reading is not waited for.
        let goal = *goal.get_or_insert(news.last);
        // One that moved during the reading comes again, and stands at its new address only.
        for record in news.records.into_iter().filter(|record| !is_ours(&record.key)) {
            for left in &record.addresses {
                // Another one can stand there since.
                if found.get(&left.key).is_some_and(|other: &Record| other.id == record.id) {
                    found.remove(&left.key);
                }
            }
            found.insert(record.key.clone(), record);
        }
        lost.extend(news.unreadable.into_iter().map(|one| one.key).filter(|key| !is_ours(key)));
        if news.upto >= goal || news.upto == since {
            return Ok((found.into_values().collect(), lost.len()));
        }
        since = news.upto;
    }
}

/// Writes one fact into the copy, first where it stood and then where it stands, so that an old link still leads to it.
async fn put<C: Store>(
    copy: &C,
    time: &AtomicI64,
    versions: &[Record],
    places: &[Key],
    went: &BTreeMap<Key, Key>,
) -> Result<BTreeMap<Version, Version>, StoreError> {
    let has_properties = places.last().is_some_and(|at| place_of_views(at).is_some());
    let there = copy.get_many(places, At::Latest).await?;
    // Something else can stand there meanwhile, and then the old link leads to that one.
    let is_free =
        there.iter().all(Option::is_none) && places.iter().collect::<BTreeSet<_>>().len() == places.len();
    let places = if is_free { places } else { &places[places.len().saturating_sub(1)..] };
    let Some(first) = places.first() else { return Ok(BTreeMap::new()) };
    let anew = there.last().is_some_and(Option::is_some);
    let (mut called, mut stands) = (BTreeMap::new(), None);
    for record in versions {
        time.store(record.recorded_at.as_millis(), Ordering::SeqCst);
        let write = Write {
            anew: anew && stands.is_none(),
            ..Write::new(first.clone(), as_here(&record.fact, has_properties, went))
        };
        let expected = vec![Expected { key: first.clone(), version: stands }];
        let done = copy.commit(vec![write], expected, record.by.clone()).await?;
        stands = done.versions.first().copied();
        called.extend(stands.map(|version| (record.version, version)));
    }
    let Some(fact) = versions.last().map(|record| as_here(&record.fact, has_properties, went)) else {
        return Ok(called);
    };
    for (from, to) in places.iter().zip(places.iter().skip(1)) {
        let write = Write::new(to.clone(), fact.clone()).moved_from(from.clone());
        let expected = vec![
            Expected { key: from.clone(), version: stands },
            Expected { key: to.clone(), version: None },
        ];
        copy.commit(vec![write], expected, Author::default()).await?;
    }
    Ok(called)
}

/// The same fact without what only the space has: what it rests on, and the ids of the kinds that a kind names.
fn as_here(fact: &Fact, has_properties: bool, went: &BTreeMap<Key, Key>) -> Fact {
    let mut fact = Fact { rests_on: Vec::new(), ..fact.clone() };
    let Some(Ok(mut has)) = Collection::read(&fact).filter(|_| has_properties) else { return fact };
    let Some(Ok(mut page)) = Artifact::read(&fact) else { return fact };
    let here = |to: &mut Pointer| {
        let key = went.get(&to.key).unwrap_or(&to.key).clone();
        *to = Pointer { id: None, key };
    };
    for property in &mut has.properties {
        property.to.iter_mut().for_each(here);
        property.from.iter_mut().for_each(|from| here(&mut from.kind));
    }
    page.body = Body::Json(serde_json::json!(has));
    fact.value = page.to_value();
    fact
}
