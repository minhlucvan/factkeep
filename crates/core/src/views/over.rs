//! How pages went: what each of them said on some days, worked out from its versions.
//!
//! **A day shows what the same read would have shown on that day.** Only the kind of a page and its place are those of the
//! last day. Whether a version counted asks the rules that say it everywhere else: what a person decided, what a mandate
//! accepted, and what was public. This file writes none of them again.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Act, Artifact, Body, Collection, Every, FactId, FieldKind, Key, Property, Record, Review, Ruling, Status,
    Timestamp, Version, ViewFile, views_of,
};

use super::rows::{ViewLack, ViewLand, ViewThing, days_after};
use super::source::{DAY, PAGE, PLACE, TITLE};
use super::with_groups;
use crate::artifact::{about, by_a_person, verdicts};
use crate::fields::{Field, FieldValue, fields};
use crate::formula::Moment;
use crate::mandates::{Past, accepted_by};
use crate::past::{left_by, versions_public_among};
use crate::plain::quoted;
use crate::triggers::day_of;
use crate::value_story::held_now;

/// What a read with `over` follows. Whoever has the versions gives them to [`view_went`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewFollow {
    /// The pages, by where they stand now, also those in the trash.
    pub pages: BTreeSet<Key>,
    /// The days, the first one first. The last one is that of whoever looks.
    pub days: Vec<String>,
    /// The kind or the place that describes the properties. Its versions say in which unit a value was.
    pub described_at: Option<Key>,
    /// The properties that something asks of these pages.
    pub properties: Vec<Property>,
}

impl ViewFollow {
    /// All facts whose versions are needed: the pages, what was decided about them, and what describes them.
    #[must_use]
    pub fn facts(&self) -> BTreeSet<Key> {
        let of_page = |page: &Key| [page.clone(), Review::decision_key(page), Ruling::key(page)];
        self.pages.iter().flat_map(of_page).chain(self.described()).collect()
    }

    /// The fact whose versions say in which unit a value was. A reader who sees the pages can still not see this one.
    #[must_use]
    pub fn described(&self) -> Option<Key> {
        self.described_at.as_ref().map(|place| views_of(Some(place)))
    }
}

/// The versions from which it is worked out how pages went, and what this reader may see of them.
#[derive(Clone, Copy)]
pub struct ViewHistory<'a> {
    /// Every version of the facts that [`ViewFollow::facts`] names, and in a view of what was public also of all that they
    /// rest on. Those of one fact stand in their order.
    pub records: &'a [Record],
    /// The facts that this reader may not read, with what was decided about them. One of them can have stood where a page
    /// stands that they may read.
    pub closed: &'a BTreeSet<FactId>,
    /// Whether each day shows what was public by then, and not what was recorded.
    pub is_public: bool,
    /// The moment of the last day: now, or that of the past view.
    pub until: Timestamp,
    /// How far the days of the reader are ahead of UTC.
    pub minutes_ahead: i32,
    /// Whether this reader can open this version now, in the history of the page that stands at this address. An old
    /// version can still name the address where it was written.
    ///
    /// **It must be the function that the history itself asks,** or a view would show what the history hides.
    pub may_open: &'a dyn Fn(&Key, &Record) -> bool,
    /// Whether this page was in the trash at that moment with a page above it.
    pub was_trashed: &'a dyn Fn(&Key, Timestamp) -> bool,
}

/// What a page of an earlier day knows beside its fields.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewThen {
    /// Why there is no value, whatever the page says, by the ids of the properties.
    pub lacks: BTreeMap<String, ViewLack>,
    /// The day since when each value stands, by the ids of the properties.
    pub since: BTreeMap<String, String>,
}

/// How the pages of one read went.
#[derive(Clone, Debug, Default)]
pub struct ViewWent {
    /// Each page on each day on which it was there, day by day.
    pub things: Vec<ViewThing>,
    /// What has to be said beside it.
    pub told: ViewTold,
    /// How many versions of these pages, and of what describes them, this reader may open. In a past view none that came
    /// after its day, and none that was not public by then. **Whoever has a limit asks this, and never how many were read.**
    pub open: usize,
}

/// What whoever draws pages over time says below, with the sentence that these are the values as they were recorded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewTold {
    /// Each day that was looked at, also one on which no page was there.
    pub days: Vec<String>,
    /// How many of these pages have a newer value that waits for a yes. **Nothing else of it is told.**
    pub waits: usize,
    /// The values that are not there because they were in another unit.
    pub other_units: Vec<ViewOtherUnit>,
}

/// A property whose values were in another unit before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewOtherUnit {
    /// What people call the property.
    pub property: String,
    /// The unit of then, or none.
    pub unit: Option<String>,
    /// The first day with the unit of now.
    pub until: String,
}

/// The days on which a read with `over` looks, the first one first.
pub(super) fn over_days(every: Every, last: usize, today: &str) -> Vec<String> {
    let before = |day: &String| {
        let moment = Moment::read(day)?;
        let first = match every {
            Every::Day => moment.day(),
            Every::Week => moment.week(),
            Every::Month => format!("{}-01", moment.month()),
        };
        days_after(&first, -1).ok()
    };
    let mut days: Vec<String> = std::iter::successors(Some(today.to_owned()), before).take(last).collect();
    days.reverse();
    days
}

/// So many days, if a read can look at them.
pub(super) fn count_of_points(words: &str) -> Option<usize> {
    words.parse().ok().filter(|points| (1..=ViewFile::MOST_POINTS).contains(points))
}

pub(super) fn wrong_points(words: &str) -> String {
    let most = ViewFile::MOST_POINTS;
    format!("`last` is how many days a read looks at, from 1 to {most}, and not {}", quoted(words))
}

/// Why nobody follows so many pages. Then no part of them is shown either, because a line through a part looks like one
/// through all.
#[must_use]
pub fn too_many_followed(pages: usize) -> Option<String> {
    (pages > ViewFile::MOST_FOLLOWED)
        .then(|| format!("these are more than {} pages, {FEWER}", with_groups(ViewFile::MOST_FOLLOWED)))
}

/// What a view says if its pages have more versions than one can follow.
///
/// **It says the same whether the reader may open too many or too much was read,** and it has no number. Else it would tell
/// that there are versions which the reader may not open.
#[must_use]
pub fn too_many_versions() -> String {
    format!("these pages changed too often, {FEWER}")
}

const FEWER: &str = "and a view follows no more over time: choose fewer pages with `below`, or in a read of their own that \
                     this one takes with `read`";

/// Which fact a record belongs to. One that nobody recorded yet has no id, and never moved either.
type Name = (Option<FactId>, Option<Key>);

fn name(record: &Record) -> Name {
    (record.id.clone(), record.id.is_none().then(|| record.key.clone()))
}

/// The facts as they were at one moment after the other.
struct Stood<'a> {
    history: &'a ViewHistory<'a>,
    facts: &'a BTreeMap<Name, Vec<&'a Record>>,
    then: BTreeMap<Name, Vec<Record>>,
}

impl<'a> Stood<'a> {
    fn new(history: &'a ViewHistory<'a>, facts: &'a BTreeMap<Name, Vec<&'a Record>>) -> Self {
        Self { history, facts, then: BTreeMap::new() }
    }

    /// Goes to this moment. It never goes back.
    fn go(&mut self, moment: Timestamp) {
        if self.history.is_public {
            // To place a version at its own public date alone would show it too early, so the whole rule is asked again.
            self.then.clear();
            for record in versions_public_among(self.history.records, moment, self.history.closed) {
                self.then.entry(name(&record)).or_default().push(record);
            }
            return;
        }
        for (name, all) in self.facts {
            let then = self.then.entry(name.clone()).or_default();
            let there = all.iter().take_while(|one| one.recorded_at <= moment).count();
            for one in all.iter().take(there).skip(then.len()) {
                if let Some(last) = then.last_mut() {
                    last.addresses.clear();
                    last.before.clear();
                }
                then.push((*one).clone());
            }
            // Only the newest version names the addresses, and none that the fact got later.
            if let (Some(last), Some(newest)) = (then.last_mut(), all.last()) {
                last.addresses = left_by(newest, moment).to_vec();
                last.before.clone_from(&newest.before);
            }
        }
    }

    fn versions(&self, name: Option<&Name>) -> &[Record] {
        name.and_then(|name| self.then.get(name)).map(Vec::as_slice).unwrap_or_default()
    }
}

/// The version of a page that counted, and since when each of its values stood.
#[derive(Clone)]
struct Counted {
    title: String,
    /// Nothing, if the reader cannot open it.
    fields: Option<Vec<Field>>,
    since: BTreeMap<String, String>,
    waits: bool,
    /// Whether any version counted. If not, there is no row, but something can wait.
    is_there: bool,
}

/// How the pages of a read went, for this reader.
///
/// # Errors
///
/// In a sentence for people, if a day is none, or if the versions of a page are not there.
pub fn view_went(
    follow: &ViewFollow,
    land: &ViewLand<'_>,
    history: &ViewHistory<'_>,
) -> Result<ViewWent, String> {
    let mut facts: BTreeMap<Name, Vec<&Record>> = BTreeMap::new();
    for record in history.records {
        facts.entry(name(record)).or_default().push(record);
    }
    // What stood where on the last day, because by that the pages are named.
    let mut last = Stood::new(history, &facts);
    last.go(history.until);
    let standing = last.then.iter().filter_map(|(name, all)| Some((all.last()?.now().clone(), name.clone())));
    let names: BTreeMap<Key, Name> = standing.collect();
    let units = follow.described();
    // It is asked with the records as they are stored.
    let open_of = |key: &Key| -> BTreeSet<Version> {
        let stored = names.get(key).and_then(|name| facts.get(name)).into_iter().flatten();
        stored.filter(|one| (history.may_open)(key, one)).map(|one| one.version).collect()
    };
    let open: BTreeMap<Key, BTreeSet<Version>> =
        follow.pages.iter().chain(&units).map(|key| (key.clone(), open_of(key))).collect();
    let went = Went { follow, history, open: &open };
    let count_of = |key: &Key| {
        last.versions(names.get(key)).iter().filter(|one| went.may_open(key, one.version)).count()
    };

    let now: BTreeMap<&Key, &ViewThing> =
        land.pages.iter().chain(land.gone).map(|page| (&page.key, page)).collect();
    if let Some(missing) =
        follow.pages.iter().find(|page| now.contains_key(page) && !names.contains_key(*page))
    {
        // A sum without it would look like the whole.
        return Err(format!(
            "the versions of {} cannot be read, so nobody knows how it went",
            quoted(missing.as_str())
        ));
    }
    let gone: BTreeSet<&Key> = land.gone.iter().map(|page| &page.key).collect();
    let mut stood = Stood::new(history, &facts);
    let mut before: BTreeMap<&Key, ([usize; 4], Option<Counted>)> = BTreeMap::new();
    // A page of which nothing can be opened leaves no trace, and not even a gap.
    let pages: Vec<&Key> = follow.pages.iter().filter(|page| count_of(page) > 0).collect();
    let mut all = ViewWent {
        open: follow.pages.iter().chain(&units).map(count_of).sum(),
        told: ViewTold { days: follow.days.clone(), ..ViewTold::default() },
        ..ViewWent::default()
    };
    let mut in_another: BTreeSet<String> = BTreeSet::new();
    for (place, day) in follow.days.iter().enumerate() {
        let is_last = place + 1 == follow.days.len();
        let moment = if is_last {
            history.until
        } else {
            Timestamp::end_of_day(day, history.minutes_ahead).map_err(|wrong| wrong.to_string())?
        };
        stood.go(moment);
        let described = units.as_ref().map(|at| (at, stood.versions(names.get(at))));
        let lacks = described.map(|(at, described)| went.by_unit(at, described)).unwrap_or_default();
        let mut here = Vec::new();
        for key in pages.iter().copied() {
            let Some(page) = now.get(key) else { continue };
            if (is_last && gone.contains(key)) || (history.was_trashed)(key, moment) {
                continue;
            }
            let of = |key: &Key| stood.versions(names.get(key));
            let (decision, ruling) = (Review::decision_key(key), Ruling::key(key));
            let past = Past { versions: of(key), decisions: of(&decision), rulings: of(&ruling) };
            let left = past.versions.last().map_or(0, |newest| newest.addresses.len());
            let so_far = [past.versions.len(), past.decisions.len(), past.rulings.len(), left];
            // Between most days nothing happened to most pages.
            let known = before.get(key).filter(|(then, _)| *then == so_far && !history.is_public);
            let known = known.map(|(_, counted)| counted.clone());
            let counted = known.unwrap_or_else(|| went.counted(key, past));
            before.insert(key, (so_far, counted.clone()));
            let Some(counted) = counted else { continue };
            all.told.waits += usize::from(is_last && counted.waits);
            if !counted.is_there {
                continue;
            }
            let is_hidden = counted.fields.is_none();
            let mut then = ViewThen { lacks: lacks.clone(), since: counted.since };
            if is_hidden {
                // Neither the value nor its day. The one before does not go on either, because it did not stand then.
                let ids = follow.properties.iter().map(|one| (one.id.clone(), ViewLack::OutOfSight));
                then = ViewThen { lacks: ids.collect(), since: BTreeMap::new() };
            } else {
                let units = lacks.iter().filter(|(_, lack)| **lack == ViewLack::OtherUnit);
                in_another.extend(units.map(|(id, _)| id.clone()));
                then.since.retain(|id, _| !lacks.contains_key(id));
            }
            let title = if is_hidden { said(page, TITLE).unwrap_or_default() } else { counted.title };
            let fixed = [
                (TITLE, Some(title)),
                (PAGE, Some(key.to_string())),
                (PLACE, said(page, PLACE)),
                (DAY, Some(day.clone())),
            ];
            let field = |(name, held): (&str, Option<String>)| {
                Some(Field { name: name.into(), held: FieldValue::One(held?) })
            };
            here.push(ViewThing {
                key: key.clone(),
                kind: page.kind.clone(),
                fixed: fixed.into_iter().filter_map(field).collect(),
                fields: counted.fields.unwrap_or_default(),
                worked: BTreeMap::new(),
                then,
            });
        }
        here.sort_by_cached_key(|thing| {
            (said(thing, TITLE).map(|title| title.to_lowercase()), thing.key.clone())
        });
        all.things.extend(here);
    }
    if let Some(at) = &units {
        all.told.other_units = went.other_units(at, last.versions(names.get(at)), &in_another);
    }
    Ok(all)
}

/// What every page has under this word.
pub(super) fn said(thing: &ViewThing, word: &str) -> Option<String> {
    thing.fixed.iter().find(|field| field.name == word).and_then(|field| match &field.held {
        FieldValue::One(held) => Some(held.clone()),
        _ => None,
    })
}

struct Went<'a> {
    follow: &'a ViewFollow,
    history: &'a ViewHistory<'a>,
    /// The versions of each fact that the reader can open.
    open: &'a BTreeMap<Key, BTreeSet<Version>>,
}

impl Went<'_> {
    fn may_open(&self, key: &Key, version: Version) -> bool {
        self.open.get(key).is_some_and(|open| open.contains(&version))
    }

    fn day(&self, moment: Timestamp) -> Option<String> {
        let ahead = i64::from(self.history.minutes_ahead) * 60_000;
        Timestamp::from_millis(moment.as_millis() + ahead).ok().map(day_of)
    }

    /// The version of a page that counted, given all that was known then.
    ///
    /// It is the newest one with a yes, from a person or a mandate. If no version has one, it is the newest one that nobody
    /// has to say yes to and that nobody refused.
    ///
    /// **Nothing here goes by what a version says that the reader cannot open,** nor by what was decided about it. If one is
    /// newer than the one that counts, there is a gap, also if it was only proposed or in the trash. Else a gap that comes or
    /// goes would tell which of these it was.
    fn counted(&self, key: &Key, past: Past<'_>) -> Option<Counted> {
        let gap = || Counted {
            title: String::new(),
            fields: None,
            since: BTreeMap::new(),
            waits: false,
            is_there: true,
        };
        let closed = past.versions.iter().rev().map(|one| one.version).find(|one| !self.may_open(key, *one));
        if closed.is_some() && closed == past.versions.last().map(|newest| newest.version) {
            return Some(gap());
        }
        let is_after_closed = |version: Version| closed.is_none_or(|closed| version > closed);
        let open: Vec<Record>;
        let past = if closed.is_none() {
            past
        } else {
            open = past.versions.iter().filter(|one| self.may_open(key, one.version)).cloned().collect();
            Past { versions: &open, ..past }
        };
        let newest = past.versions.last().filter(|newest| !is_gone(newest))?;
        let said = verdicts(past.versions, past.decisions, by_a_person);
        let mut yes: BTreeMap<Version, Timestamp> = BTreeMap::new();
        for (version, (act, commit)) in &said {
            let decision = past.decisions.iter().find(|one| one.commit == *commit);
            if let (Act::Approve, Some(decision)) = (act, decision) {
                yes.insert(*version, decision.recorded_at);
            }
        }
        let ruled: BTreeSet<Version> = past.rulings.iter().filter_map(|one| about(one, newest)).collect();
        for version in ruled {
            if let Some((ruling, _)) = accepted_by(version, past) {
                yes.entry(version).or_insert(ruling.recorded_at);
            }
        }
        let has_yes = |one: &&Record| yes.contains_key(&one.version) && !is_gone(one);
        let needs_none = |one: &&Record| {
            let is_refused = said.get(&one.version).is_some_and(|(act, _)| *act == Act::Refuse);
            one.fact.status != Status::Proposed && !is_refused && !is_gone(one)
        };
        let is_by_yes = past.versions.iter().any(|one| has_yes(&one));
        let counting: Vec<&Record> = past
            .versions
            .iter()
            .filter(|one| if is_by_yes { has_yes(one) } else { needs_none(one) })
            .collect();
        let is_refused = said.get(&newest.version).is_some_and(|(act, _)| *act == Act::Refuse);
        let Some(record) = counting.last().filter(|one| is_after_closed(one.version)) else {
            if closed.is_some() {
                return Some(gap());
            }
            let own = says(newest).1;
            let says_one =
                self.follow.properties.iter().any(|one| held_now(one, &own) != FieldValue::Nothing);
            return (!is_refused && says_one).then(|| Counted {
                title: String::new(),
                fields: None,
                since: BTreeMap::new(),
                waits: true,
                is_there: false,
            });
        };
        let version = record.version;
        let (title, own) = says(record);
        let mut since = BTreeMap::new();
        if !self.history.is_public {
            for property in &self.follow.properties {
                let held = held_now(property, &own);
                if held == FieldValue::Nothing {
                    continue;
                }
                let same = counting.iter().rev().take_while(|one| {
                    one.version == version
                        || (is_after_closed(one.version) && held_now(property, &says(one).1) == held)
                });
                let began = same.last().and_then(|one| {
                    let counts =
                        yes.get(&one.version).map_or(one.recorded_at, |yes| one.recorded_at.max(*yes));
                    self.day(counts)
                });
                since.extend(began.map(|day| (property.id.clone(), day)));
            }
        }
        let waits = newest.version > version && !is_refused && {
            let (_, newer) = says(newest);
            self.follow.properties.iter().any(|one| held_now(one, &own) != held_now(one, &newer))
        };
        Some(Counted { title, fields: Some(own), since, waits, is_there: true })
    }

    /// The properties whose values nobody can draw beside those of now, because the kind said another unit then.
    fn by_unit(&self, at: &Key, described: &[Record]) -> BTreeMap<String, ViewLack> {
        let Some(then) = described.last() else { return BTreeMap::new() };
        let units = units(then);
        let may_open = self.may_open(at, then.version);
        let lack = |property: &Property| {
            // Which properties a closed one has, and in which unit, is not told. So it hides the values of all.
            let lack = if may_open {
                units.get(&property.id).filter(|was| **was != property.unit).map(|_| ViewLack::OtherUnit)
            } else {
                Some(ViewLack::OutOfSight)
            };
            Some((property.id.clone(), lack?))
        };
        self.follow
            .properties
            .iter()
            .filter(|one| one.kind == Some(FieldKind::Number))
            .filter_map(lack)
            .collect()
    }

    /// Up to which day these properties were in another unit.
    fn other_units(&self, at: &Key, described: &[Record], ids: &BTreeSet<String>) -> Vec<ViewOtherUnit> {
        let one = |property: &Property| {
            let differs =
                |record: &Record| units(record).get(&property.id).is_some_and(|unit| *unit != property.unit);
            // What the reader cannot open is not told, and neither is its day. It is not even looked at.
            let is_open = |record: &Record| self.may_open(at, record.version);
            let last = described.iter().rposition(|one| is_open(one) && differs(one))?;
            let (then, next) = (&described[last], described.get(last + 1).filter(|next| is_open(next))?);
            Some(ViewOtherUnit {
                property: property.called().to_owned(),
                unit: units(then).remove(&property.id)?,
                until: self.day(next.recorded_at)?,
            })
        };
        self.follow.properties.iter().filter(|property| ids.contains(&property.id)).filter_map(one).collect()
    }
}

/// Whether the page ended with this version, or went to the trash.
fn is_gone(record: &Record) -> bool {
    matches!(record.fact.status, Status::Wrong | Status::Superseded) || Artifact::is_trashed(&record.fact)
}

/// The title and the fields of a version.
fn says(record: &Record) -> (String, Vec<Field>) {
    match Artifact::read(&record.fact) {
        Some(Ok(Artifact { title, body: Body::Markdown(text), .. })) => (title, fields(&text)),
        Some(Ok(Artifact { title, body: Body::Canvas(canvas), .. })) => (title, fields(&canvas.properties)),
        Some(Ok(Artifact { title, .. })) => (title, Vec::new()),
        _ => (record.now().to_string(), Vec::new()),
    }
}

/// The unit of each property that this version of a kind describes.
fn units(described: &Record) -> BTreeMap<String, Option<String>> {
    let says = Collection::read(&described.fact).and_then(Result::ok);
    let all = says.into_iter().flat_map(|says| says.properties);
    all.map(|property| (property.id, property.unit)).collect()
}

#[cfg(test)]
#[path = "over_tests.rs"]
mod tests;
