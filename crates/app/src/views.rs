//! What a view reads, with the rights of whoever looks.

use std::collections::BTreeMap;

use factkeep_contract::{
    Act, Artifact, Key, Property, Record, Store, Timestamp, ViewFile, ViewNames, is_beside, place_of_views,
    type_name, views_of,
};
use factkeep_core::{
    Field, FieldValue, ViewLand, ViewReader, ViewResult, ViewRows, ViewSource, ViewStep, ViewThing,
    ViewWorld, day_of, fields, is_standard, standard, view_faults, view_results, view_rows, with_view_names,
};
use toml::de::{DeTable, DeValue};

use crate::kinds::Kinds;
use crate::load::Wanted;
use crate::{Error, Facts, Seen, View, from_toml, text_of};

/// All that one reader may read for views, at one moment.
///
/// **It belongs to this reader.** Never keep one for somebody else, or for the same person after their rights changed.
pub struct ViewGround {
    pages: Vec<ViewThing>,
    kinds: Vec<Known>,
    places: Vec<Known>,
    /// The addresses that these pages left.
    left: BTreeMap<Key, Key>,
    today: String,
}

/// A kind or a place with what its pages have.
struct Known {
    word: String,
    called: String,
    properties: Vec<Property>,
}

impl Known {
    fn source(&self) -> ViewSource<'_> {
        ViewSource { word: &self.word, called: &self.called, properties: &self.properties }
    }
}

/// What a view has to show to one reader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewAnswer {
    /// The rows of each read.
    pub rows: BTreeMap<String, ViewRows>,
    /// What is worked out of them. It is worked out of the rows that this reader gets, and never taken from somebody else.
    pub results: BTreeMap<String, ViewResult>,
}

/// Who opens a view, and where.
#[derive(Clone, Copy, Debug)]
pub struct ViewOpened<'a> {
    /// Their page, such as `people/ana`.
    pub me: Option<&'a str>,
    /// The page on which the view stands.
    pub this: Option<&'a Key>,
    /// What they or the page set.
    pub set: &'a BTreeMap<String, String>,
}

impl<S: Store> Facts<S> {
    /// Reads what views need, all from one moment, and keeps only what `may_read` allows. In a past view it is what that
    /// view shows. `minutes_ahead` says how far the days of the reader are ahead of UTC.
    ///
    /// Everything else here takes what this gives, so nothing past this line can show more than the reader may read.
    pub async fn view_ground(
        &self,
        may_read: impl Fn(&Record) -> bool,
        minutes_ahead: i32,
    ) -> Result<ViewGround, Error> {
        let loaded = self.load(Wanted::Theirs, false, 0).await?;
        let allowed: Vec<&Seen> = loaded
            .facts
            .values()
            .filter(|seen| {
                may_read(&seen.record) && !seen.record.trashed && !Artifact::is_trashed(&seen.record.fact)
            })
            .collect();
        let pages: Vec<(&Seen, String, Vec<Field>)> = allowed
            .iter()
            .filter(|seen| !is_beside(&seen.record.key))
            .filter_map(|seen| {
                let title = Artifact::read(&seen.record.fact)?.ok()?.title;
                Some((*seen, title, text_of(&seen.record.fact).map(fields).unwrap_or_default()))
            })
            .collect();

        // The kind of a page is what this view shows too: a folder that got its kind later had none on that day.
        let mut kinds = Kinds::of_loaded(&*self.store, &loaded);
        let said =
            pages.iter().map(|(seen, _, fields)| (seen.record.key.clone(), crate::kinds::word(fields)));
        let of = kinds.of(said.collect()).await?;
        let titles: BTreeMap<&Key, &str> =
            pages.iter().map(|(seen, title, _)| (&seen.record.key, title.as_str())).collect();
        let mut described = Vec::new();
        for (key, title) in &titles {
            if let Some(word) = type_name(key) {
                described.push(((*key).clone(), word.to_owned(), (*title).to_owned()));
            }
        }
        for one in standard() {
            if let Some(word) = type_name(&one.key).filter(|_| !titles.contains_key(&one.key)) {
                // One that comes with Factkeep and that somebody changed or hid is told by its own page alone.
                if !loaded.facts.contains_key(&one.key) {
                    described.push((one.key.clone(), word.to_owned(), one.name.to_owned()));
                }
            }
        }
        kinds.read(described.iter().map(|(key, ..)| views_of(Some(key))).collect()).await?;
        let known = |(key, word, called): (Key, String, String)| Known {
            word,
            called,
            properties: kinds.properties(&key),
        };
        let kinds_known: Vec<Known> = described.into_iter().map(known).collect();
        let beside = allowed.iter().filter_map(|seen| place_of_views(&seen.record.key));
        let beside: Vec<Key> =
            beside.filter(|place| type_name(place).is_none() && !is_standard(place)).collect();
        kinds.read(beside.iter().map(|place| views_of(Some(place))).collect()).await?;
        let place = |place: Key| Known {
            word: place.to_string(),
            called: titles.get(&place).map_or_else(|| place.to_string(), |title| (*title).to_owned()),
            properties: kinds.properties(&place),
        };
        let places = beside.into_iter().map(place).filter(|place| !place.properties.is_empty()).collect();

        let now = self.now();
        let mut left: BTreeMap<Key, (factkeep_contract::CommitId, Key)> = BTreeMap::new();
        for (seen, ..) in &pages {
            for address in &seen.record.addresses {
                let one = (address.commit, seen.record.key.clone());
                let known = left.entry(address.key.clone()).or_insert_with(|| one.clone());
                if known.0 < one.0 {
                    *known = one;
                }
            }
        }
        let thing =
            |((seen, title, fields), kind): ((&Seen, String, Vec<Field>), Option<factkeep_core::Type>)| {
                ViewThing {
                    key: seen.record.key.clone(),
                    kind: kind.and_then(|kind| type_name(&kind.at).map(str::to_owned)),
                    fixed: fixed(seen, &title, now),
                    fields,
                    // Nothing gives the worked-out values of a kind yet, so a view calls them unclear and not empty.
                    worked: BTreeMap::new(),
                }
            };
        Ok(ViewGround {
            today: today(now, minutes_ahead)?,
            kinds: kinds_known,
            places,
            left: left.into_iter().map(|(key, (_, now))| (key, now)).collect(),
            pages: pages.into_iter().zip(of).map(thing).collect(),
        })
    }
}

fn today(now: Timestamp, minutes_ahead: i32) -> Result<String, Error> {
    let there = now.as_millis().saturating_add(i64::from(minutes_ahead) * 60_000);
    let there = Timestamp::from_millis(there).map_err(|wrong| Error::Invalid(wrong.to_string()))?;
    Ok(day_of(there))
}

/// What every page has.
fn fixed(seen: &Seen, title: &str, now: Timestamp) -> Vec<Field> {
    let record = &seen.record;
    let state = match seen.decision.as_ref().map(|decision| decision.act) {
        Some(Act::Approve) => Some("approved"),
        Some(Act::LetOn) => Some("let_on"),
        Some(Act::Refuse) => Some("refused"),
        // What a mandate accepted is approved by nobody and waits for nobody, so it has no word yet.
        _ if seen.accepted.is_some() => None,
        _ if seen.reasons.contains(&crate::Reason::Proposed) => Some("waits"),
        _ => None,
    };
    // A fact can be public before we recorded it. Then this day is still to come in that view.
    let changed = (record.recorded_at <= now).then(|| day_of(record.recorded_at));
    let above = record.key.as_str().rsplit_once('/').map(|(above, _)| format!("[[{above}]]"));
    let all = [
        ("title", Some(title.to_owned())),
        ("page.state", state.map(str::to_owned)),
        ("page.changed", changed),
        ("page.changed_by", record.by.agent.clone().or_else(|| record.by.person.clone())),
        ("page.place", above),
    ];
    let field = |(name, held): (&str, Option<String>)| {
        Some(Field { name: name.into(), held: FieldValue::One(held?) })
    };
    all.into_iter().filter_map(field).collect()
}

impl ViewGround {
    /// Asks something with the kinds and places that this reader may read.
    fn with_world<T>(
        &self,
        view: &dyn Fn(&str) -> Option<ViewFile>,
        ask: impl FnOnce(&ViewWorld<'_>) -> T,
    ) -> T {
        let kinds: Vec<_> = self.kinds.iter().map(Known::source).collect();
        let places: Vec<_> = self.places.iter().map(Known::source).collect();
        ask(&ViewWorld { kinds: &kinds, places: &places, view })
    }

    /// Reads the file of a view. `others` knows the other views that this reader may open.
    ///
    /// # Errors
    ///
    /// All that is wrong with it, each with its line.
    pub fn view(
        &self,
        name: &str,
        text: &str,
        others: &dyn Fn(&str) -> Option<ViewFile>,
    ) -> Result<ViewFile, Vec<String>> {
        let view: ViewFile = from_toml(text).map_err(|wrong| vec![wrong])?;
        let faults = self.with_world(others, |world| view_faults(name, &view, world));
        if faults.is_empty() {
            return Ok(view);
        }
        let table = DeTable::parse(text).ok();
        let line = |at: &[ViewStep]| table.as_ref().and_then(|table| line(text, table.get_ref(), at));
        Err(faults.iter().map(|fault| fault.in_words(line)).collect())
    }

    /// What a view that is stored with these names reads and works out for this reader.
    ///
    /// # Errors
    ///
    /// What the view needs and is gone, or why it cannot be read here.
    pub fn read(
        &self,
        view: &ViewFile,
        names: &ViewNames,
        opened: &ViewOpened<'_>,
    ) -> Result<ViewAnswer, Vec<String>> {
        if let Some((name, from)) = view.read.iter().find_map(|(name, read)| Some((name, read.from?))) {
            // An empty table would look as if there were nothing.
            return Err(vec![format!(
                "the read `{name}` asks for {}, and views cannot read those yet",
                from.word()
            )]);
        }
        let now = |key: &Key| self.left.get(key).cloned();
        let land = ViewLand { pages: &self.pages, tasks: &[], journal: &[], facts: &[], now: &now };
        let reader = ViewReader { me: opened.me, today: &self.today, this: opened.this, set: opened.set };
        self.with_world(&|_| None, |world| {
            let now = with_view_names(view, names, world);
            if !now.faults.is_empty() {
                return Err(now.faults.iter().map(|fault| fault.in_words(|_| None)).collect());
            }
            let rows = view_rows(&now.view, world, &land, &reader).map_err(|says| vec![says])?;
            let results = view_results(&now.view, world, &rows).map_err(|says| vec![says])?;
            Ok(ViewAnswer { rows, results })
        })
    }
}

/// The line of a place in the file, from 1. A word has the line where it is written.
fn line(text: &str, table: &DeTable<'_>, at: &[ViewStep]) -> Option<usize> {
    let mut start = None;
    let mut here: Option<&DeValue<'_>> = None;
    for step in at {
        let (place, value) = match step {
            ViewStep::Word(word) => {
                let table = here.map_or(Some(table), DeValue::as_table)?;
                let (key, value) = table.get_key_value(word.as_str())?;
                (key.span().start, value)
            }
            ViewStep::At(number) => {
                let value = here?.as_array()?.get(*number)?;
                (value.span().start, value)
            }
        };
        (start, here) = (Some(place), Some(value.get_ref()));
    }
    Some(1 + text.get(..start?)?.matches('\n').count())
}
