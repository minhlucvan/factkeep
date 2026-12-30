//! What a view reads, with the rights of whoever looks.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::Arc;

use factkeep_contract::{
    Act, Artifact, Collection, Color, Face, FactId, Key, Property, Record, Store, Timestamp, ViewFile,
    ViewNames, is_beside, is_type, is_views, place_of_views, type_name,
};
use factkeep_core::{
    Field, FieldValue, KnownPage, KnownPages, ViewColumns, ViewFollow, ViewHistory, ViewLand, ViewPiece,
    ViewReader, ViewReads, ViewResult, ViewRows, ViewSource, ViewStep, ViewThen, ViewThing, ViewWent,
    ViewWorld, Worked, day_of, standard, too_many_followed, too_many_versions, view_columns, view_faults,
    view_follows, view_names, view_reads, view_results, view_rows, view_said, view_went, with_view_names,
};
use toml::de::{DeTable, DeValue};

use crate::{Error, Facts, Seen, View, from_toml};

/// All that one reader may read for views, at one moment.
///
/// **It belongs to this reader.** Never keep one for somebody else, or for the same person after their rights changed.
pub struct ViewGround {
    pages: Vec<ViewThing>,
    kinds: Vec<Known>,
    places: Vec<Known>,
    /// The facts that say what the pages of a kind or a place have, of those that this reader may read.
    beside: BTreeSet<Key>,
    /// Where each of the pages stands in `pages`.
    at: BTreeMap<Key, usize>,
    /// The addresses that these pages left.
    left: BTreeMap<Key, Key>,
    /// The pages in the trash that this reader may read. Only a read with `over` asks for them.
    gone: Vec<ViewThing>,
    /// The facts that this reader may not read, if this is a view of what was public. Nothing tells of them.
    closed: BTreeSet<FactId>,
    /// The moment of this reading, or that of the past view.
    now: Timestamp,
    minutes_ahead: i32,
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
    /// The view with the words of now.
    pub view: ViewFile,
    /// What the columns of each read are.
    pub columns: BTreeMap<String, ViewColumns>,
    /// Each text of the view with its values for this reader, by the text as it stands in `view`.
    pub said: BTreeMap<String, Vec<ViewPiece>>,
    /// The rows of each read.
    pub rows: BTreeMap<String, ViewRows>,
    /// What is worked out of them. It is worked out of the rows that this reader gets, and never taken from somebody else.
    pub results: BTreeMap<String, ViewResult>,
}

/// How a page looks in a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewFace<'a> {
    /// Where it stands.
    pub key: &'a Key,
    /// Its title.
    pub title: String,
    /// The sign that somebody chose for it.
    pub icon: Option<String>,
    /// Its colour.
    pub color: Option<String>,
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

/// What a view over time asks of whoever knows it. Both are asked for this reader.
#[derive(Clone, Copy)]
pub struct ViewSight<'a> {
    /// Whether the reader can open this version now, in the history of the page at this address.
    ///
    /// **It must be the function that the history itself asks.** It is asked for the versions of a kind too, at the address
    /// where its views are kept.
    pub may_open: &'a dyn Fn(&Key, &Record) -> bool,
    /// Whether this page was in the trash at that moment with a page above it. The versions of a page say only whether it
    /// was there by itself.
    pub was_trashed: &'a dyn Fn(&Key, Timestamp) -> bool,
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
        let loaded = self.load_for(&may_read).await?;
        // Everything below sees only what is in here. A page, a kind and what stands beside a folder all come past this gate.
        let mut known = KnownPages::default();
        let mut pages: Vec<(&Seen, String, Arc<KnownPage>)> = Vec::new();
        let mut places = Vec::new();
        let mut beside = BTreeSet::new();
        for seen in loaded.facts.values().filter(|seen| may_read(&seen.record)) {
            let record = &seen.record;
            if let Some(place) = is_views(&record.key).then(|| place_of_views(&record.key)) {
                beside.insert(record.key.clone());
                if let Some(Ok(says)) = Collection::read(&record.fact) {
                    known.put_beside(record.key.clone(), Some(Arc::new(says)));
                    places.extend(place.filter(|_| !record.trashed));
                }
                continue;
            }
            let Some(page) = known_page(record).filter(|_| !is_beside(&record.key)) else { continue };
            let page = Arc::new(page);
            known.put(Arc::clone(&page));
            if let Some(Ok(says)) = Artifact::read(&record.fact) {
                pages.push((seen, says.title, page));
            }
        }

        let titles: BTreeMap<&Key, &str> = pages
            .iter()
            .filter(|(.., page)| !page.trashed)
            .map(|(seen, title, _)| (&seen.record.key, title.as_str()))
            .collect();
        let mut described: BTreeMap<Key, String> =
            standard().into_iter().map(|one| (one.key, one.name.to_owned())).collect();
        let kinds = titles.iter().filter(|(key, _)| is_type(key));
        described.extend(kinds.map(|(key, title)| ((*key).clone(), (*title).to_owned())));
        let (of, of_gone) = (known.kinds(), known.kinds_in_trash());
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
        for (seen, ..) in pages.iter().filter(|(.., page)| !page.trashed) {
            for address in &seen.record.addresses {
                let one = (address.commit, seen.record.key.clone());
                let known = left.entry(address.key.clone()).or_insert_with(|| one.clone());
                if known.0 < one.0 {
                    *known = one;
                }
            }
        }
        let (mut things, mut gone) = (Vec::new(), Vec::new());
        for (seen, title, page) in &pages {
            let key = &seen.record.key;
            let (of, all) = if page.trashed { (&of_gone, &mut gone) } else { (&of, &mut things) };
            all.push(ViewThing {
                key: key.clone(),
                kind: of.get(key).and_then(|kind| type_name(kind)).map(str::to_owned),
                fixed: fixed(seen, title, now, minutes_ahead)?,
                fields: page.fields.clone(),
                worked: worked.remove(key).unwrap_or_default(),
                then: ViewThen::default(),
            });
        }
        Ok(ViewGround {
            today: day(now, minutes_ahead)?,
            kinds,
            places,
            beside,
            left: left.into_iter().map(|(key, (_, now))| (key, now)).collect(),
            at: things.iter().enumerate().map(|(at, thing)| (thing.key.clone(), at)).collect(),
            pages: things,
            gone,
            closed: loaded.closed,
            now,
            minutes_ahead,
            known,
        })
    }

    /// What a view shows to the reader of this ground, also how values went over time. It is [`ViewGround::read`] with the
    /// versions that a read with `over` needs, and of those only what `sight` lets this reader see.
    ///
    /// The ground must come from the same facts, with the same past view.
    ///
    /// # Errors
    ///
    /// Outside, if the store cannot be read. Inside, what the view needs and is gone, or why it cannot be read here.
    pub async fn view_answer(
        &self,
        ground: &ViewGround,
        view: &ViewFile,
        names: &ViewNames,
        opened: &ViewOpened<'_>,
        sight: &ViewSight<'_>,
    ) -> Result<Result<ViewAnswer, Vec<String>>, Error> {
        let follows = match ground.follows(view, names, opened) {
            Ok(follows) => follows,
            Err(says) => return Ok(Err(says)),
        };
        let is_public = matches!(self.view, View::PublicBy(_));
        let most = if is_public { ViewFile::MOST_PUBLIC_VERSIONS } else { ViewFile::MOST_VERSIONS };
        // Here nobody knows yet what the reader may open, so this only ends a reading that would take too long.
        let mut left = most * ViewFile::READ_PER_VERSION;
        let mut histories = BTreeMap::new();
        for (name, follow) in &follows {
            if let Some(says) = too_many_followed(follow.pages.len()) {
                return Ok(Err(vec![says]));
            }
            // Two reads of one view share what they may read.
            let mut facts = follow.facts();
            // How often a kind changed that this reader may not read is not theirs to know, so it does not count.
            let hidden = follow.described().filter(|one| !ground.beside.contains(one));
            let hidden: BTreeSet<Key> = hidden.into_iter().filter(|one| facts.remove(one)).collect();
            let Some((mut records, own)) = self.histories(&facts, left, &ground.closed).await? else {
                return Ok(Err(vec![too_many_versions()]));
            };
            left = left.saturating_sub(own);
            let hidden = self.histories(&hidden, usize::MAX, &ground.closed).await?;
            records.extend(hidden.unwrap_or_default().0);
            histories.insert(name.clone(), records.into_values().flatten().collect::<Vec<_>>());
        }
        let went = |name: &String, land: &ViewLand<'_>| {
            let history = ViewHistory {
                records: &histories[name],
                closed: &ground.closed,
                is_public,
                until: ground.now,
                minutes_ahead: ground.minutes_ahead,
                may_open: sight.may_open,
                was_trashed: sight.was_trashed,
            };
            view_went(&follows[name], land, &history)
        };
        let over = ground.with_land(opened, &BTreeMap::new(), |land, _| {
            follows
                .keys()
                .map(|name| Ok((name.clone(), went(name, land)?)))
                .collect::<Result<BTreeMap<_, _>, String>>()
        });
        Ok(match over {
            Ok(over) if over.values().map(|went| went.open).sum::<usize>() > most => {
                Err(vec![too_many_versions()])
            }
            Ok(over) => ground.read_with(view, names, opened, &over),
            Err(says) => Err(vec![says]),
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
        ("page", Some(record.key.to_string())),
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

    /// The same for a view that is stored with these names, by the words of now.
    ///
    /// # Errors
    ///
    /// All that is wrong with it now, each with its place.
    pub fn view_again(
        &self,
        name: &str,
        view: &ViewFile,
        names: &ViewNames,
        others: &dyn Fn(&str) -> Option<ViewFile>,
    ) -> Result<ViewFile, Vec<String>> {
        self.with_world(others, |world| {
            let now = with_view_names(view, names, world);
            let mut faults = now.faults;
            if faults.is_empty() {
                faults = view_faults(name, &now.view, world);
            }
            if faults.is_empty() {
                Ok(now.view)
            } else {
                Err(faults.iter().map(|fault| fault.in_words(|_| None)).collect())
            }
        })
    }

    /// Which property each word of the view means now.
    #[must_use]
    pub fn names(&self, view: &ViewFile) -> ViewNames {
        self.with_world(&|_| None, |world| view_names(view, world))
    }

    /// What a stored view needs and is gone, in sentences for people.
    #[must_use]
    pub fn misses(&self, view: &ViewFile, names: &ViewNames) -> BTreeSet<String> {
        self.with_world(&|_| None, |world| with_view_names(view, names, world).misses)
    }

    /// The text of a stored view with the words that properties have now. All else stays as it was written, also the
    /// remarks. What was taken off keeps its old word.
    #[must_use]
    pub fn text_of(&self, text: &str, view: &ViewFile, names: &ViewNames) -> String {
        let now = self.with_world(&|_| None, |world| with_view_names(view, names, world));
        if now.changed.is_empty() {
            return text.to_owned();
        }
        let written = respelled(text, &now.changed);
        let is_right = |written: &String| from_toml::<ViewFile>(written).is_ok_and(|view| view == now.view);
        // Only without its remarks, if a word cannot be put in where it stands. That is still the same view.
        let anew = || toml::to_string(&now.view).unwrap_or_else(|_| text.to_owned());
        written.filter(is_right).unwrap_or_else(anew)
    }

    /// What a view asks for, for whoever says yes to it.
    #[must_use]
    pub fn reads(&self, view: &ViewFile, names: &ViewNames) -> Vec<ViewReads> {
        self.with_world(&|_| None, |world| view_reads(&with_view_names(view, names, world).view, world))
    }

    /// Each kind that this reader may read: its word in a file, what people call it, and what its pages have.
    pub fn kinds(&self) -> impl Iterator<Item = (&str, &str, &[Property])> {
        self.kinds.iter().map(|one| (one.word.as_str(), one.called.as_str(), one.properties.as_slice()))
    }

    /// How a page looks in a list. `None` if there is none that this reader may open, whatever the reason.
    #[must_use]
    pub fn face(&self, page: &Key) -> Option<ViewFace<'_>> {
        let page = &self.pages[*self.at.get(page)?];
        let one = |fields: &'_ [Field], name: &str| {
            fields.iter().find(|field| field.name == name).and_then(|field| match &field.held {
                FieldValue::One(held) => Some(held.clone()),
                _ => None,
            })
        };
        let icon = one(&page.fields, Face::ICON).filter(|icon| Face::is_sign(icon));
        let is_color = |word: &String| Color::ALL.iter().any(|color| color.word() == word);
        let color = one(&page.fields, Face::COLOR).filter(is_color);
        Some(ViewFace { key: &page.key, title: one(&page.fixed, "title").unwrap_or_default(), icon, color })
    }

    /// The word of the kind of a page that this reader may open.
    #[must_use]
    pub fn kind_of(&self, page: &Key) -> Option<&str> {
        self.pages[*self.at.get(page)?].kind.as_deref()
    }

    /// All pages that this reader may read, also those in the trash, by where they stand.
    pub fn pages(&self) -> impl Iterator<Item = &Key> {
        self.pages.iter().chain(&self.gone).map(|page| &page.key)
    }

    /// The moment of this reading, or that of the past view.
    #[must_use]
    pub fn moment(&self) -> Timestamp {
        self.now
    }

    /// What a view that is stored with these names reads and works out for this reader. One with `over` needs
    /// [`Facts::view_answer`].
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
        self.read_with(view, names, opened, &BTreeMap::new())
    }

    fn read_with(
        &self,
        view: &ViewFile,
        names: &ViewNames,
        opened: &ViewOpened<'_>,
        over: &BTreeMap<String, ViewWent>,
    ) -> Result<ViewAnswer, Vec<String>> {
        self.with_view(view, names, opened, over, |view, world, land, reader| {
            let rows = view_rows(view, world, land, reader)?;
            let results = view_results(view, world, &rows)?;
            let columns = view_columns(view, world)?;
            let said = view_said(view, world, land, reader, &results)?;
            Ok(ViewAnswer { view: view.clone(), columns, said, rows, results })
        })
    }

    /// What the reads with `over` in this view need.
    fn follows(
        &self,
        view: &ViewFile,
        names: &ViewNames,
        opened: &ViewOpened<'_>,
    ) -> Result<BTreeMap<String, ViewFollow>, Vec<String>> {
        self.with_view(view, names, opened, &BTreeMap::new(), view_follows)
    }

    /// Asks something of the view with its words of now.
    fn with_view<T>(
        &self,
        view: &ViewFile,
        names: &ViewNames,
        opened: &ViewOpened<'_>,
        over: &BTreeMap<String, ViewWent>,
        ask: impl FnOnce(&ViewFile, &ViewWorld<'_>, &ViewLand<'_>, &ViewReader<'_>) -> Result<T, String>,
    ) -> Result<T, Vec<String>> {
        if let Some((name, from)) = view.read.iter().find_map(|(name, read)| Some((name, read.from?))) {
            // An empty table would look as if there were nothing.
            return Err(vec![format!(
                "the read `{name}` asks for {}, and views cannot read those yet",
                from.word()
            )]);
        }
        self.with_world(&|_| None, |world| {
            let now = with_view_names(view, names, world);
            if !now.misses.is_empty() {
                return Err(now.misses.into_iter().collect());
            }
            if !now.faults.is_empty() {
                return Err(now.faults.iter().map(|fault| fault.in_words(|_| None)).collect());
            }
            self.with_land(opened, over, |land, reader| ask(&now.view, world, land, reader))
                .map_err(|says| vec![says])
        })
    }

    /// Asks something of all that this reader may read.
    fn with_land<T>(
        &self,
        opened: &ViewOpened<'_>,
        over: &BTreeMap<String, ViewWent>,
        ask: impl FnOnce(&ViewLand<'_>, &ViewReader<'_>) -> T,
    ) -> T {
        let now = |key: &Key| self.left.get(key).cloned();
        let leads = |page: &Key, word: &str| self.known.leads(page, word);
        let land = ViewLand {
            pages: &self.pages,
            tasks: &[],
            journal: &[],
            facts: &[],
            now: &now,
            leads: &leads,
            gone: &self.gone,
            over,
        };
        let reader = ViewReader { me: opened.me, today: &self.today, this: opened.this, set: opened.set };
        ask(&land, &reader)
    }
}

/// The text with these values at their places. `None` if one of the places is not in it.
fn respelled(text: &str, changed: &[(Vec<ViewStep>, String)]) -> Option<String> {
    let table = DeTable::parse(text).ok()?;
    let places = changed.iter().map(|(at, new)| Some((found(table.get_ref(), at)?.1, new)));
    let mut all = places.collect::<Option<Vec<_>>>()?;
    // From the end, so that the places before stay right.
    all.sort_by_key(|(span, _)| std::cmp::Reverse(span.start));
    let mut now = text.to_owned();
    for (span, new) in all {
        now.get(span.clone())?;
        now.replace_range(span, &toml::Value::String(new.clone()).to_string());
    }
    Some(now)
}

/// The line of a place in the file, from 1. A word has the line where it is written.
fn line(text: &str, table: &DeTable<'_>, at: &[ViewStep]) -> Option<usize> {
    let (start, _) = found(table, at)?;
    Some(1 + text.get(..start)?.matches('\n').count())
}

/// Where a place begins in the file, and where its value stands.
fn found(table: &DeTable<'_>, at: &[ViewStep]) -> Option<(usize, Range<usize>)> {
    let mut place = None;
    let mut here: Option<&DeValue<'_>> = None;
    for step in at {
        let (start, value) = match step {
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
        (place, here) = (Some((start, value.span())), Some(value.get_ref()));
    }
    place
}
