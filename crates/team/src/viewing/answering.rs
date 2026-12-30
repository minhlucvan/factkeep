//! What a reader sees of a view. Every value is worked out for the one who asked, with their rights, and nothing is kept.

use std::collections::{BTreeMap, BTreeSet};
use std::pin::Pin;
use std::sync::Arc;
use std::time::{Duration, Instant};

use factkeep_app::{Facts, View, ViewAnswer, ViewGround, ViewOpened, ViewSight, from_toml};
use factkeep_contract::{
    Artifact, At, Dependency, Given, Key, Look, Record, Show, Store, Timestamp, Version, ViewFile, ViewNames,
    type_at, view_at, view_name,
};
use factkeep_core::{ViewReads, nesting_problem, setting_problem};

use super::drawing::{and, draw, has_html, in_words, settings, tables, value_of};
use super::{Kept, Loaded};
use crate::Error;
use crate::day::may_be_ahead;
use crate::shapes::{
    AskView, Role, ShownNote, ShownRow, ShownView, TriedView, TryView, ViewInNeed, ViewLine, ViewList,
    ViewReadShown, ViewWaits, Who,
};
use crate::team::Team;

/// Nobody waits longer for an answer. Whoever asks through the server hears the same words after the same time, however far
/// the reading is.
const PATIENCE: Duration = Duration::from_secs(2);

type Later<'a, T> = Pin<Box<dyn Future<Output = Result<T, Error>> + 'a>>;

/// One reader, one moment, and all that is asked of it.
struct Seeing<'a, S> {
    team: &'a Team<S>,
    who: &'a Who,
    facts: Facts<Arc<S>>,
    ground: ViewGround,
    /// The page on which the view stands.
    on: Option<&'a Key>,
    /// Whether each look has all its rows.
    whole: bool,
    began: Instant,
}

/// A view to show, and what stands above it.
struct Asked<'a> {
    name: &'a str,
    view: &'a ViewFile,
    names: &'a ViewNames,
    set: &'a BTreeMap<String, Given>,
    way: &'a [String],
}

impl<S: Store> Team<S> {
    /// What a view shows to this reader now, or in a past view. Needs `read`.
    ///
    /// A view that is not there, one that this reader may not read, and one that only waits get the same words.
    pub async fn view_answer(&self, who: &Who, ask: &AskView) -> Result<ShownView, Error> {
        let began = Instant::now();
        self.may(who, Role::Read, "reading a view")?;
        may_be_ahead(ask.offset)?;
        let past = match (ask.as_of, ask.public_by) {
            (Some(_), Some(_)) => {
                return Err(Error::Invalid(
                    "`as_of` and `public_by` are two different questions: ask one of them".into(),
                ));
            }
            (Some(day), None) => Some(View::AsOf(day)),
            (None, Some(day)) => Some(View::PublicBy(day)),
            (None, None) => None,
        };
        self.refresh().await?;
        let missing = || Error::NotFound(ask.view.clone());
        // What this reader keeps only for themselves stands wherever the view stands, unless they ask for the one for
        // all, a version that waits, or a day that is over. Those take the one for all.
        let mine = self.only_loaded(who, &ask.view).await?;
        let has_mine = mine.is_some();
        let only = if past.is_none() && !ask.draft && !ask.for_all { mine } else { None };
        let kept = self.view_kept(who, &ask.view).await?;
        if let Some(only) = only {
            let all = kept.as_ref().and_then(|kept| kept.approved.as_ref().map(|record| (kept, record)));
            // A change of the view for all is told, and never followed by itself.
            let all_changed = match (only.base, all.as_ref()) {
                (Some(base), Some((_, record))) if base != record.version => Some(record.recorded_at),
                _ => None,
            };
            let is_off = kept.as_ref().is_some_and(|kept| kept.is_off);
            let at = Dependency::new(ask.view.clone(), only.page.version);
            if is_off {
                let title = only.view.title.clone();
                return Ok(ShownView {
                    view: Some(at),
                    title,
                    is_off: true,
                    yours: true,
                    has_mine: true,
                    all_changed,
                    ..nothing(only.view.title.clone(), self.now())
                });
            }
            let seeing = self.seeing(who, None, ask.offset, ask.on.as_ref(), ask.whole, began).await?;
            let faults = wrongly_set(&only.view, &ask.set);
            if !faults.is_empty() {
                return Err(Error::Invalid(faults.join("; ")));
            }
            let asked = Asked {
                name: view_name(&ask.view).unwrap_or_default(),
                view: &only.view,
                names: &only.names,
                set: &ask.set,
                way: &[],
            };
            let (_, mut shown) = seeing.shown(asked).await?;
            shown.view = Some(at);
            shown.yours = true;
            shown.has_mine = true;
            shown.all_changed = all_changed;
            if ask.file {
                shown.file = Some(seeing.ground.text_of(&only.text, &only.view, &only.names));
            }
            seeing.in_time()?;
            return Ok(shown);
        }
        let kept = kept.ok_or_else(missing)?;
        let sees = self.sees_draft(who, &kept).await?;
        let waits = kept.waits.as_ref().filter(|_| sees);
        let record = if ask.draft { waits } else { kept.approved.as_ref() }.ok_or_else(missing)?;
        let loaded = self.loaded(&kept, record).await?;
        let at = Dependency::new(kept.key.clone(), record.version);
        if kept.is_off && !ask.draft {
            let title = loaded.view.title;
            return Ok(ShownView { view: Some(at), is_off: true, has_mine, ..nothing(title, self.now()) });
        }

        let is_past = past.is_some();
        let seeing = self.seeing(who, past, ask.offset, ask.on.as_ref(), ask.whole, began).await?;
        let faults = wrongly_set(&loaded.view, &ask.set);
        if !faults.is_empty() {
            return Err(Error::Invalid(faults.join("; ")));
        }
        let Loaded { text, view, names } = &loaded;
        let asked =
            Asked { name: view_name(&kept.key).unwrap_or_default(), view, names, set: &ask.set, way: &[] };
        let (_, mut shown) = seeing.shown(asked).await?;
        shown.view = Some(at);
        shown.has_mine = has_mine;
        if let Some(record) = waits.filter(|_| !is_past) {
            shown.waits = Some(self.what_waits(&kept, record, &seeing.ground).await?);
        }
        if ask.file {
            shown.file = Some(seeing.ground.text_of(text, view, names));
        }
        if let Some(first) = shown.show.first_mut().filter(|_| is_past) {
            let words = "The values are those of that day. The view itself is the one of today.".to_owned();
            first.notes.push(ShownNote { words, page: None });
        }
        seeing.in_time()?;
        Ok(shown)
    }

    /// Tries the text of a view and stores nothing. Needs `read`.
    pub async fn try_view(&self, who: &Who, ask: &TryView) -> Result<TriedView, Error> {
        let began = Instant::now();
        self.may(who, Role::Read, "trying a view")?;
        may_be_ahead(ask.offset)?;
        self.refresh().await?;
        let seeing = self.seeing(who, None, ask.offset, ask.on.as_ref(), false, began).await?;
        let name = ask.view.as_ref().and_then(view_name).unwrap_or_default();
        let others = match from_toml::<ViewFile>(&ask.file) {
            Ok(view) => self.others(who, &view, true).await?,
            Err(_) => BTreeMap::new(),
        };
        let view = match seeing.ground.view(name, &ask.file, &|name| others.get(name).cloned()) {
            Ok(view) => view,
            Err(faults) => return Ok(TriedView { faults, ..TriedView::default() }),
        };
        let faults = wrongly_set(&view, &ask.set);
        if !faults.is_empty() {
            return Ok(TriedView { faults, ..TriedView::default() });
        }
        let names = seeing.ground.names(&view);
        let asked = Asked { name, view: &view, names: &names, set: &ask.set, way: &[] };
        let (_, shown) = seeing.shown(asked).await?;
        seeing.in_time()?;
        if !shown.problems.is_empty() {
            return Ok(TriedView { faults: shown.problems, ..TriedView::default() });
        }
        Ok(TriedView { faults: Vec::new(), in_words: in_words(&shown.show), shown: Some(shown) })
    }

    /// One named read of one exact version of a view, for its frame. Needs `read` and the rights of `who`.
    pub async fn view_read(
        &self,
        who: &Who,
        view: &Key,
        version: Version,
        name: &str,
        offset: Option<i32>,
    ) -> Result<ViewReadShown, Error> {
        let began = Instant::now();
        self.may(who, Role::Read, "reading a view")?;
        may_be_ahead(offset)?;
        if view_name(view).is_none() {
            return Err(Error::NotFound(view.clone()));
        }
        self.refresh().await?;
        let versions = self.history(std::slice::from_ref(view)).await?.pop().unwrap_or_default();
        let record = versions
            .iter()
            .find(|record| record.version == version)
            .ok_or_else(|| Error::NotFound(view.clone()))?;
        if Artifact::is_trashed(&record.fact) || !self.opens(who, view, record) {
            return Err(Error::NotFound(view.clone()));
        }
        let sha = super::file_of(&record.fact).ok_or_else(|| Error::NotFound(view.clone()))?;
        let text = self.text_in(&sha)?;
        let view_file: ViewFile = from_toml(&text).map_err(Error::Invalid)?;
        if !view_file.read.contains_key(name) {
            return Err(Error::NotFound(view.clone()));
        }
        let mut addresses: Vec<Key> = record.addresses.iter().map(|address| address.key.clone()).collect();
        addresses.push(view.clone());
        let names = self.kept_words(&addresses, &sha).await?.map(|kept| kept.names).unwrap_or_default();
        let seeing = self.seeing(who, None, offset, None, false, began).await?;
        let answer = match seeing.answer(&view_file, &names, &BTreeMap::new()).await? {
            Ok(answer) => answer,
            Err(problems) => return Err(Error::Invalid(problems.join("; "))),
        };
        let columns = answer.columns.get(name).ok_or_else(|| Error::NotFound(view.clone()))?;
        let rows = answer.rows.get(name).ok_or_else(|| Error::NotFound(view.clone()))?;
        let fields = columns.fields.iter().map(super::drawing::as_column).collect();
        let mut shown_rows = Vec::with_capacity(rows.rows.len());
        for row in &rows.rows {
            let face = seeing.ground.face(&row.from);
            let cells = row
                .cells
                .iter()
                .zip(&columns.fields)
                .map(|(held, property)| super::drawing::cell(held, property, &seeing.ground))
                .collect();
            shown_rows.push(ShownRow {
                page: Some(row.from.clone()),
                icon: face.as_ref().and_then(|face| face.icon.clone()),
                color: face.and_then(|face| face.color),
                cells,
                group: None,
            });
        }
        Ok(ViewReadShown { view: view.clone(), version, name: name.to_owned(), fields, rows: shown_rows })
    }

    /// The views that this reader may read, by title. Needs `read`.
    pub async fn views(&self, who: &Who) -> Result<ViewList, Error> {
        self.may(who, Role::Read, "looking at the views")?;
        self.refresh().await?;
        let mut views = Vec::new();
        let mut only = self.all_only(who).await?;
        let mut seen = BTreeSet::new();
        for kept in self.all_views(who).await? {
            seen.insert(kept.key.clone());
            let sees = self.sees_draft(who, &kept).await?;
            let waits = kept.waits.as_ref().filter(|_| sees);
            let approved = kept.approved.as_ref().map(|record| record.version);
            let waits = waits.map(|record| record.version);
            let mine = only.remove(&kept.key);
            if mine.is_none() && approved.is_none() && waits.is_none() {
                continue;
            }
            // One that nobody can read any more is still there, so its page can be opened and mended.
            let record =
                kept.approved.as_ref().or(kept.waits.as_ref().filter(|record| Some(record.version) == waits));
            let loaded = match record {
                Some(record) => self.loaded(&kept, record).await.ok(),
                None => None,
            };
            let title = loaded.as_ref().map(|loaded| loaded.view.title.clone());
            let named = || {
                record
                    .and_then(|record| Artifact::read(&record.fact))
                    .and_then(Result::ok)
                    .map(|one| one.title)
            };
            views.push(ViewLine {
                title: mine
                    .as_ref()
                    .map(|only| only.view.title.clone())
                    .or(title)
                    .or_else(named)
                    .unwrap_or_else(|| kept.key.to_string()),
                approved,
                waits,
                is_off: kept.is_off,
                top_of: loaded.and_then(|loaded| type_at(&loaded.view.top_of?)),
                view: kept.key,
                yours: mine.is_some(),
            });
        }
        // A view that only this reader ever kept stands in their list alone, and without a yes.
        for (view, mine) in only {
            if seen.contains(&view) {
                continue;
            }
            views.push(ViewLine {
                view,
                title: mine.view.title.clone(),
                approved: None,
                waits: None,
                is_off: false,
                top_of: None,
                yours: true,
            });
        }
        views.sort_by_cached_key(|line| (line.title.to_lowercase(), line.view.clone()));
        Ok(ViewList { views })
    }

    /// The view that stands on top of the pages of a kind, if a person said yes to one and it is on. Of several it is the
    /// first by its key.
    pub async fn view_on_top(&self, who: &Who, kind: &Key) -> Result<Option<Key>, Error> {
        self.may(who, Role::Read, "reading a view")?;
        self.refresh().await?;
        for kept in self.all_views(who).await? {
            let Some(record) = kept.approved.as_ref().filter(|_| !kept.is_off) else { continue };
            let Ok(loaded) = self.loaded(&kept, record).await else { continue };
            if loaded.view.top_of.as_deref().and_then(type_at).as_ref() == Some(kind) {
                return Ok(Some(kept.key));
            }
        }
        Ok(None)
    }

    /// The approved views that do not work any more, for whoever may say yes to others. Nothing is written, so nobody is
    /// told twice.
    pub async fn views_in_need(&self, who: &Who) -> Result<Vec<ViewInNeed>, Error> {
        self.may(who, Role::Read, "looking at the views")?;
        if self.may(who, Role::Approve, "mending a view").is_err() {
            return Ok(Vec::new());
        }
        self.refresh().await?;
        let all = self.all_views(who).await?;
        if all.is_empty() {
            return Ok(Vec::new());
        }
        let ground = self.facts().view_ground(|record| self.opens(who, &record.key, record), 0).await?;
        let mut found = Vec::new();
        for kept in all {
            let Some(record) = kept.approved.as_ref().filter(|_| !kept.is_off) else { continue };
            let Ok(Loaded { view, names, .. }) = self.loaded(&kept, record).await else { continue };
            if let Some(why) = ground.misses(&view, &names).into_iter().next() {
                found.push(ViewInNeed { view: kept.key, title: view.title, why });
            }
        }
        Ok(found)
    }

    /// Every view that this reader may read, by its key.
    async fn all_views(&self, who: &Who) -> Result<Vec<Kept>, Error> {
        let mut all = Vec::new();
        for key in self.all_below(factkeep_contract::VIEWS).await? {
            if view_name(&key).is_none() {
                continue;
            }
            all.extend(self.view_here(who, key).await?);
        }
        Ok(all)
    }

    async fn seeing<'a>(
        &'a self,
        who: &'a Who,
        past: Option<View>,
        offset: Option<i32>,
        on: Option<&'a Key>,
        whole: bool,
        began: Instant,
    ) -> Result<Seeing<'a, S>, Error> {
        let facts = match past {
            Some(past) => self.facts().at(past)?,
            None => self.facts(),
        };
        let may_read = |record: &Record| self.opens(who, &record.key, record);
        let ground = facts.view_ground(may_read, offset.unwrap_or(0)).await?;
        let seeing = Seeing { team: self, who, facts, ground, on, whole, began };
        seeing.in_time()?;
        Ok(seeing)
    }

    /// The version that waits, for whoever says yes to it.
    async fn what_waits(
        &self,
        kept: &Kept,
        record: &Record,
        ground: &ViewGround,
    ) -> Result<ViewWaits, Error> {
        let new = self.loaded(kept, record).await?;
        let reads = ground.reads(&new.view, &new.names);
        let mut reads_more = Vec::new();
        if let Some(approved) = &kept.approved {
            let old = self.loaded(kept, approved).await?;
            let known = asked_for(&ground.reads(&old.view, &old.names));
            reads_more = asked_for(&reads).difference(&known).cloned().collect();
        }
        let by = record.by.agent.clone().or_else(|| record.by.person.clone()).unwrap_or_default();
        Ok(ViewWaits { version: record.version, by, at: record.recorded_at, reads: says(&reads), reads_more })
    }

    /// When the pages above these went to the trash, and came back.
    async fn trash_above(&self, ground: &ViewGround) -> Result<BTreeMap<Key, Vec<(Timestamp, bool)>>, Error> {
        let above =
            ground.pages().flat_map(|page| std::iter::successors(parent(page), parent).collect::<Vec<_>>());
        let above: Vec<Key> = above.collect::<BTreeSet<_>>().into_iter().collect();
        let histories = self.store().history(&above, At::Latest).await?;
        let when = |versions: Vec<Record>| {
            versions.iter().map(|one| (one.recorded_at, Artifact::is_trashed(&one.fact))).collect::<Vec<_>>()
        };
        let all = above.into_iter().zip(histories.into_iter().map(when));
        Ok(all.filter(|(_, when)| when.iter().any(|(_, trashed)| *trashed)).collect())
    }
}

impl<S: Store> Seeing<'_, S> {
    /// Refuses if it took too long. It is asked between the parts of the work, so that a thread does not go on for nobody.
    fn in_time(&self) -> Result<(), Error> {
        if self.began.elapsed() > PATIENCE { Err(Error::Slow) } else { Ok(()) }
    }

    /// One view with all that stand in it, and how many reads they have.
    fn shown<'b>(&'b self, asked: Asked<'b>) -> Later<'b, (usize, ShownView)> {
        Box::pin(async move {
            let Asked { name, view, names, set, way } = asked;
            self.in_time()?;
            let mut reads = view.read.len();
            let mut shown = nothing(view.title.clone(), self.ground.moment());
            let answer = match self.answer(view, names, set).await? {
                Ok(answer) => answer,
                Err(problems) => return Ok((reads, ShownView { problems, ..shown })),
            };
            shown.can_set = settings(&answer, set);
            let way: Vec<String> = way.iter().cloned().chain([name.to_owned()]).collect();
            let mut inner = Vec::new();
            for show in within(&answer.view.show) {
                let (more, one) = self.inner(show, &answer, &way).await?;
                reads += more;
                inner.push(one);
            }
            // Each view is checked alone when it is stored, and another one in it can grow later.
            if reads > ViewFile::MOST_READS_IN_ALL {
                let says = format!(
                    "This view and those in it read {reads} times, and {} is the most.",
                    ViewFile::MOST_READS_IN_ALL
                );
                return Ok((reads, ShownView { problems: vec![says], ..shown }));
            }
            shown.show = draw(&answer, &self.ground, &mut inner.into_iter(), self.whole);
            if has_html(&answer.view.show) {
                shown.tables = tables(&answer, &self.ground, self.whole);
            }
            Ok((reads, shown))
        })
    }

    async fn answer(
        &self,
        view: &ViewFile,
        names: &ViewNames,
        set: &BTreeMap<String, Given>,
    ) -> Result<Result<ViewAnswer, Vec<String>>, Error> {
        let set = set.iter().map(|(name, given)| (name.clone(), given.to_string())).collect();
        let opened = ViewOpened { me: Some(self.who.name.as_str()), this: self.on, set: &set };
        let trash = if view.read.values().any(|read| read.over.is_some()) {
            self.team.trash_above(&self.ground).await?
        } else {
            BTreeMap::new()
        };
        let was_trashed = |page: &Key, moment: Timestamp| {
            std::iter::successors(parent(page), parent).any(|above| {
                let when = trash.get(&above).into_iter().flatten();
                when.take_while(|(at, _)| *at <= moment).last().is_some_and(|(_, trashed)| *trashed)
            })
        };
        let may_open = |key: &Key, record: &Record| self.team.opens(self.who, key, record);
        let sight = ViewSight { may_open: &may_open, was_trashed: &was_trashed };
        let answer = self.facts.view_answer(&self.ground, view, names, &opened, &sight).await?;
        self.in_time()?;
        Ok(answer)
    }

    /// Another view that stands in this one. It has a yes of its own, and is shown as it is for this reader.
    async fn inner(
        &self,
        show: &Show,
        around: &ViewAnswer,
        way: &[String],
    ) -> Result<(usize, ShownView), Error> {
        let name = show.view.as_deref().unwrap_or_default();
        let broken = |title: &str, says: String| {
            let none = nothing(title.to_owned(), self.ground.moment());
            Ok((0, ShownView { problems: vec![says], ..none }))
        };
        if let Some(says) = nesting_problem(way, name) {
            return broken(name, says);
        }
        let key = view_at(name);
        let kept = match &key {
            Some(key) => self.team.view_kept(self.who, key).await?,
            None => None,
        };
        let approved = kept.as_ref().and_then(|kept| Some((kept, kept.approved.as_ref()?)));
        let Some((kept, record)) = approved else {
            return broken(name, format!("There is no view `{name}` that you can open."));
        };
        let loaded = self.team.loaded(kept, record).await?;
        let at = Some(Dependency::new(kept.key.clone(), record.version));
        if kept.is_off {
            let none = nothing(loaded.view.title, self.ground.moment());
            return Ok((0, ShownView { view: at, is_off: true, ..none }));
        }
        let mut set = BTreeMap::new();
        for (setting, given) in &show.set {
            let value = value_of(&given.to_string(), around, &self.ground);
            let Some(words) = value.words.first() else {
                // It never goes on with the start instead, or the numbers would be those of something else.
                let title = loaded.view.title;
                return broken(
                    &title,
                    format!("`{setting}` gets its value from this page, and there is none."),
                );
            };
            // A page is set by where it stands and not by its title.
            let words =
                value.leads.first().and_then(|page| page.as_ref()).map_or(words.clone(), Key::to_string);
            set.insert(setting.clone(), Given::Words(words));
        }
        if let Some(says) = wrongly_set(&loaded.view, &set).into_iter().next() {
            return broken(&loaded.view.title, says);
        }
        let own = view_name(&kept.key).unwrap_or_default();
        let asked = Asked { name: own, view: &loaded.view, names: &loaded.names, set: &set, way };
        let (reads, shown) = self.shown(asked).await?;
        Ok((reads, ShownView { view: at, ..shown }))
    }
}

/// All that is wrong with what somebody set.
fn wrongly_set(view: &ViewFile, set: &BTreeMap<String, Given>) -> Vec<String> {
    set.iter().filter_map(|(name, given)| setting_problem(view, name, &given.to_string())).collect()
}

fn nothing(title: String, at: Timestamp) -> ShownView {
    ShownView {
        view: None,
        title,
        at,
        is_off: false,
        waits: None,
        can_set: Vec::new(),
        show: Vec::new(),
        tables: Vec::new(),
        problems: Vec::new(),
        file: None,
        yours: false,
        has_mine: false,
        all_changed: None,
    }
}

/// The looks that are another view, in the order in which they are drawn.
fn within(show: &[Show]) -> Vec<&Show> {
    show.iter().flat_map(|one| if one.look == Look::View { vec![one] } else { within(&one.inner) }).collect()
}

fn parent(page: &Key) -> Option<Key> {
    Key::parse(page.as_str().rsplit_once('/')?.0).ok()
}

/// Each property with its kind, such as `Zone of Seed`.
fn asked_for(reads: &[ViewReads]) -> BTreeSet<String> {
    let one = |read: &ViewReads| {
        let called = read.called.clone();
        read.properties.iter().map(move |property| format!("{property} of {called}")).collect::<Vec<_>>()
    };
    reads.iter().flat_map(one).collect()
}

/// What a view reads, in one sentence and a second one that people look for.
fn says(reads: &[ViewReads]) -> String {
    let one = |read: &ViewReads| {
        let properties: Vec<String> = read.properties.iter().cloned().collect();
        if properties.is_empty() {
            read.from.clone()
        } else {
            format!("{} of {}", and(&properties), read.from)
        }
    };
    let all: Vec<String> = reads.iter().map(one).collect();
    if all.is_empty() {
        return "It reads nothing. It changes nothing.".into();
    }
    format!("It reads {}. It changes nothing.", all.join("; "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(from: &str, called: &str, properties: &[&str]) -> ViewReads {
        let properties = properties.iter().map(|&one| one.to_owned()).collect();
        ViewReads { from: from.into(), called: called.into(), properties }
    }

    #[test]
    fn the_yes_says_what_it_reads_in_one_sentence() {
        let seeds = read("all Seed pages", "Seed", &["Stock", "Zone"]);
        let one = std::slice::from_ref(&seeds);
        assert_eq!(says(one), "It reads Stock and Zone of all Seed pages. It changes nothing.");
        assert_eq!(asked_for(one), ["Stock of Seed".to_owned(), "Zone of Seed".to_owned()].into());
        let both = [seeds, read("all pages below `notes`", "Page", &[])];
        assert!(says(&both).ends_with("of all Seed pages; all pages below `notes`. It changes nothing."));
        assert_eq!(says(&[]), "It reads nothing. It changes nothing.");
    }
}
