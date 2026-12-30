//! What a view reads, with the rights of whoever looks.

use std::collections::BTreeMap;
use std::sync::Arc;

use factkeep_contract::{
    Act, Artifact, Collection, FactId, Key, Property, Record, Store, Timestamp, ViewFile, ViewNames,
    is_beside, is_type, is_views, place_of_views, type_name,
};
use factkeep_core::{
    Field, FieldValue, KnownPage, KnownPages, ViewLand, ViewReader, ViewResult, ViewRows, ViewSource,
    ViewStep, ViewThing, ViewWorld, Worked, day_of, standard, view_faults, view_results, view_rows,
    with_view_names,
};
use toml::de::{DeTable, DeValue};

use crate::load::Wanted;
use crate::{Error, Facts, Seen, from_toml};

/// All that one reader may read for views, at one moment.
///
/// **It belongs to this reader.** Never keep one for somebody else, or for the same person after their rights changed.
pub struct ViewGround {
    pages: Vec<ViewThing>,
    kinds: Vec<Known>,
    places: Vec<Known>,
    /// The addresses that these pages left.
    left: BTreeMap<Key, Key>,
    /// The same pages, for where a link leads.
    known: KnownPages,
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
        // Everything below sees only what is in here. A page, a kind and what stands beside a folder all come past this gate.
        let mut known = KnownPages::default();
        let mut pages: Vec<(&Seen, String, Arc<KnownPage>)> = Vec::new();
        let mut places = Vec::new();
        for seen in loaded.facts.values().filter(|seen| may_read(&seen.record)) {
            let record = &seen.record;
            if let Some(place) = is_views(&record.key).then(|| place_of_views(&record.key)) {
                if let Some(Ok(says)) = Collection::read(&record.fact) {
                    known.put_beside(record.key.clone(), Some(Arc::new(says)));
                    places.extend(place.filter(|_| !record.trashed));
                }
                continue;
            }
            let Some(page) = known_page(record).filter(|_| !is_beside(&record.key)) else { continue };
            let page = Arc::new(page);
            known.put(Arc::clone(&page));
            if let (false, Some(Ok(says))) = (page.trashed, Artifact::read(&record.fact)) {
                pages.push((seen, says.title, page));
            }
        }

        let titles: BTreeMap<&Key, &str> =
            pages.iter().map(|(seen, title, _)| (&seen.record.key, title.as_str())).collect();
        let mut described: BTreeMap<Key, String> =
            standard().into_iter().map(|one| (one.key, one.name.to_owned())).collect();
        let kinds = titles.iter().filter(|(key, _)| is_type(key));
        described.extend(kinds.map(|(key, title)| ((*key).clone(), (*title).to_owned())));
        let of = known.kinds();
        let mut worked: BTreeMap<Key, BTreeMap<String, Worked>> = BTreeMap::new();
        let mut kinds = Vec::new();
        for (key, called) in described {
            let Some(word) = type_name(&key).map(str::to_owned) else { continue };
            let properties = known.has(&key);
            // A page has one kind, so nothing here is overwritten.
            if properties.iter().any(|one| !one.removed && one.is_worked_out()) {
                worked.extend(known.worked(&key));
            }
            kinds.push(Known { word, called, properties });
        }
        places.retain(|place| !is_type(place));
        let place = |place: Key| Known {
            word: place.to_string(),
            called: titles.get(&place).map_or_else(|| place.to_string(), |title| (*title).to_owned()),
            properties: known.has(&place),
        };
        let places = places.into_iter().map(place).filter(|place| !place.properties.is_empty()).collect();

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
        let mut things = Vec::new();
        for (seen, title, page) in &pages {
            let key = &seen.record.key;
            things.push(ViewThing {
                key: key.clone(),
                kind: of.get(key).and_then(|kind| type_name(kind)).map(str::to_owned),
                fixed: fixed(seen, title, now, minutes_ahead)?,
                fields: page.fields.clone(),
                worked: worked.remove(key).unwrap_or_default(),
            });
        }
        Ok(ViewGround {
            today: day(now, minutes_ahead)?,
            kinds,
            places,
            left: left.into_iter().map(|(key, (_, now))| (key, now)).collect(),
            pages: things,
            known,
        })
    }
}

/// What a page says that others can be worked out from, as this view shows it.
fn known_page(record: &Record) -> Option<KnownPage> {
    let left = record.addresses.iter().map(|left| (left.key.clone(), left.version)).collect();
    // A change in a vault that is not recorded yet has no id. It is a page all the same.
    let begun = || FactId::begun(record.commit, record.recorded_at, &record.key);
    let record = Record { id: Some(record.id.clone().unwrap_or_else(begun)), ..record.clone() };
    let mut page = KnownPage::read(&record, record.key.clone(), left)?;
    // It can be in the trash with a page above it.
    page.trashed |= record.trashed;
    Some(page)
}

/// The day of a moment, where the reader is.
fn day(moment: Timestamp, minutes_ahead: i32) -> Result<String, Error> {
    let there = moment.as_millis().saturating_add(i64::from(minutes_ahead) * 60_000);
    let there = Timestamp::from_millis(there).map_err(|wrong| Error::Invalid(wrong.to_string()))?;
    Ok(day_of(there))
}

/// What every page has.
fn fixed(seen: &Seen, title: &str, now: Timestamp, minutes_ahead: i32) -> Result<Vec<Field>, Error> {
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
    let changed = (record.recorded_at <= now).then(|| day(record.recorded_at, minutes_ahead)).transpose()?;
    // Without brackets, because it is an address and no title.
    let above = record.key.as_str().rsplit_once('/').map(|(above, _)| above.to_owned());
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
    Ok(all.into_iter().filter_map(field).collect())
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
        let leads = |page: &Key, word: &str| self.known.leads(page, word);
        let land =
            ViewLand { pages: &self.pages, tasks: &[], journal: &[], facts: &[], now: &now, leads: &leads };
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
