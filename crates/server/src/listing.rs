//! What the lists of pages say, place by place, and what a search finds. The pages come from the index of the space.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ops::Bound;
use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;
use factkeep_app::{Facts, Search};
use factkeep_contract::{
    Artifact, At, Author, Body, Color, Cover, Face, FactId, Folder, Key, Part as FolderPart, Record,
    Store as _, Timestamp, Version, is_views,
};
use factkeep_review::{
    Leads, Names, face, field, fields, in_order, is_only_a_path, link_as_written, links, page_key,
};
use factkeep_team::shapes::OfWork;
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::api::lists::{Part, Question, cut, few};
use crate::caller::Caller;
use crate::collection::newest;
use crate::editor::page;
use crate::faces::Collections;
use crate::index::{Asked, Found, Index, Known, Line, Place, Rank, cut_words, found, line_with};
use crate::kept;
use crate::refused::Refused;
use crate::workspace::{Guarded, is_within};

/// How long a read waits for the index to have what was saved before it.
const PATIENCE: Duration = Duration::from_secs(2);
/// The same for a program that holds a place for searches. It waited already, in [`catch_up`], and others want the place.
const HASTE: Duration = Duration::from_millis(500);
/// The same where the facts themselves can answer too. Reading them all takes about as long as this in a large space.
const BRIEFLY: Duration = Duration::from_millis(100);
/// The same for a page that someone opens. What was just saved is known by then, unless something is wrong.
const AT_ONCE: Duration = Duration::from_millis(250);
/// How many names one answer has.
const MOST: usize = 200;
/// How many pages one search shows.
const MOST_FOUND: usize = 50;
/// A page as a list says it.
#[derive(JsonSchema, Serialize)]
pub(crate) struct PageLine {
    /// What the page is, wherever it stands.
    id: FactId,
    version: Version,
    /// Who wrote this version.
    by: Author,
    at: Timestamp,
    title: String,
    /// Whether it is a text.
    opens: bool,
    /// Whether it is a table.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    table: bool,
    /// The sign that somebody chose for it: a name from the list of the app, or an emoji.
    #[serde(skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
    /// The colour behind the sign.
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<Color>,
    /// The picture above the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    cover: Option<Cover>,
    /// What it shows, if it is the page of a part: `table`, `tasks` or `pages`. Then it is no row of a table.
    #[serde(skip_serializing_if = "Option::is_none")]
    whole: Option<String>,
    /// The approval that counts, if there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    checked: Option<CheckedBy>,
}

/// Who approved a page.
#[derive(JsonSchema, Serialize)]
pub(crate) struct CheckedBy {
    by: Option<String>,
    at: Timestamp,
    /// Whether something changed since, so that a person should look again.
    look: bool,
    /// Whether the newest version is not the approved one.
    no_yes: bool,
}

/// A page or a folder that someone keeps at hand.
#[derive(JsonSchema, Serialize)]
pub(crate) struct AtHand {
    key: Key,
    /// Nothing, if there are only pages below it.
    page: Option<PageLine>,
    /// What a person called the folder that it came from.
    written: Option<String>,
}

impl AtHand {
    /// The own Today of whoever asks. Without a `page`, nothing stands on it yet.
    pub(crate) fn today(caller: &Caller, key: &Key) -> Result<Self, Refused> {
        let Some(record) = newest(caller, key)? else {
            return Ok(Self { key: key.clone(), page: None, written: None });
        };
        let (artifact, text) = page(&record)?;
        let look = Collections::of(caller, key)?.apart(key, &fields(&text)).0;
        let page = record.id.map(|id| PageLine {
            id,
            version: record.version,
            by: record.by,
            at: record.recorded_at,
            title: artifact.title,
            opens: true,
            table: false,
            icon: look.icon,
            color: look.color,
            cover: look.cover,
            whole: None,
            checked: None,
        });
        Ok(Self { key: key.clone(), page, written: None })
    }

    /// By what a person keeps it: a page by what it is, and a folder by its address.
    pub(crate) fn name(&self) -> Key {
        kept::name(self.page.as_ref().map(|page| &page.id), &self.key)
    }
}

/// Where a link in a text leads.
#[derive(JsonSchema, Serialize)]
#[serde(untagged)]
pub(crate) enum LeadsTo {
    /// To one page.
    Page {
        to: Key,
        title: String,
        /// Whether it is a text.
        opens: bool,
        /// The heading in that page, if the link names one.
        heading: Option<String>,
    },
    /// Nowhere, or nobody can tell.
    Nowhere {
        to: (),
        /// How many pages it could be.
        many: usize,
        /// What the link says, if it could be several.
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// These pages, if one of them left the address that another one has now.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        one_of: Vec<CanMean>,
    },
}

/// A page that a link can mean.
#[derive(JsonSchema, Serialize)]
pub(crate) struct CanMean {
    key: Key,
    title: String,
    /// Whether it is a text.
    opens: bool,
}

/// What a build of the app keeps for itself while an assistant plans a space. Hidden from lists, though a page is still
/// saved there by key.
pub(crate) fn is_build(key: &Key) -> bool {
    key.as_str() == "space-builds" || key.as_str().starts_with("space-builds/")
}

/// What we keep for ourselves is no page, such as a draft that waits for a yes, or the views of a collection.
pub(crate) fn is_listed(key: &Key) -> bool {
    key.as_str() != "sys" && !key.as_str().starts_with("sys/") && !is_views(key) && !is_build(key)
}

impl Line {
    /// See [`Collections::line`] for its look.
    pub(crate) fn told(&self, look: Face) -> PageLine {
        // After a no nobody is asked for a yes, so a list says nothing of one.
        let checked = self.yes.as_ref().filter(|_| !self.is_refused).map(|yes| {
            let no_yes = yes.version != self.version;
            CheckedBy { by: yes.by.clone(), at: yes.at, look: no_yes || self.has_moved, no_yes }
        });
        PageLine {
            id: self.id.clone(),
            version: self.version,
            by: self.by.clone(),
            at: self.at,
            title: self.title.clone(),
            opens: self.opens,
            table: self.is_table,
            icon: look.icon,
            color: look.color,
            cover: look.cover,
            whole: self.whole.clone(),
            checked,
        }
    }
}

/// How long to wait for the index. Once someone waited in vain for the first building, the next ones do not: they would
/// only hold places that others need.
fn patience(caller: &Caller) -> Duration {
    match (caller.workspace.index.is_slow(), caller.is_searching) {
        (true, _) => Duration::ZERO,
        (false, true) => HASTE,
        (false, false) => PATIENCE,
    }
}

/// Waits for the index before a program takes any place. If it takes longer, the search says so itself.
pub(crate) async fn catch_up(caller: &Caller) {
    let space = &caller.workspace;
    let (goal, mut heard) = (space.store.last(), space.index.heard());
    let _ = tokio::time::timeout(patience(caller), heard.wait_for(|heard| *heard >= goal)).await;
}

/// The pages of this space, with everything that was saved before now.
pub(crate) fn known(caller: &Caller) -> Result<Arc<Known>, Refused> {
    let space = &caller.workspace;
    Ok(space.index.wait(space.store.last(), patience(caller))?)
}

/// The same for whoever can answer without it, only with less. Nothing while the pages are not all known.
pub(crate) fn if_known(caller: &Caller) -> Option<Arc<Known>> {
    let space = &caller.workspace;
    space.index.wait(space.store.last(), patience(caller)).ok()
}

/// The same for a page that someone opens. It must be there at once, also while the index is far behind.
pub(crate) fn soon_known(caller: &Caller) -> Option<Arc<Known>> {
    let space = &caller.workspace;
    space.index.soon(space.store.last(), patience(caller).min(AT_ONCE))
}

/// The same, with an answer from the file of the index of that moment. `ask` may be called again.
pub(crate) fn asked<T>(
    caller: &Caller,
    ask: impl Fn(&Index) -> rusqlite::Result<T>,
) -> Result<(Arc<Known>, T), Refused> {
    let space = &caller.workspace;
    Ok(space.index.ask(space.store.last(), patience(caller), ask)?)
}

/// Answers from the pages of this space.
pub(crate) fn look<T>(caller: &Caller, answer: impl FnOnce(&BTreeMap<Key, Line>) -> T) -> Result<T, Refused> {
    Ok(answer(&known(caller)?.pages))
}

/// What a search over the index says of itself.
#[derive(Default, JsonSchema, Serialize)]
pub(crate) struct Searched {
    /// The signs in the question that do not count, because a search knows only letters and digits.
    #[serde(skip_serializing_if = "String::is_empty")]
    left_out: String,
    /// Whether a word stands inside so many other words that not all of them were looked at. Then there may be more
    /// pages, and a longer word finds them.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) common: bool,
}

impl Searched {
    fn new(asked: &Asked, complete: bool) -> Self {
        Self { left_out: asked.left_out.iter().collect(), common: !complete }
    }
}

/// The pages, and which of them have some words, both of one moment.
pub(crate) struct Having {
    pub(crate) known: Arc<Known>,
    /// Nothing if nobody asked for words. Then every page counts.
    pub(crate) keys: Option<BTreeSet<Key>>,
    pub(crate) searched: Searched,
}

/// The pages that have all these words.
pub(crate) fn having(caller: &Caller, words: &str) -> Result<Having, Refused> {
    let asked = Asked::read(words);
    if asked.words.is_empty() && asked.left_out.is_empty() {
        return Ok(Having { known: known(caller)?, keys: None, searched: Searched::default() });
    }
    let space = &caller.workspace;
    let (known, (keys, complete)) =
        space.index.ask(space.store.last(), patience(caller), |index| index.having(&asked))?;
    Ok(Having { known, keys: Some(keys), searched: Searched::new(&asked, complete) })
}

/// Where the links in a text lead that stands on this page, each by how it is written there. Only what this space lists
/// is looked at, so a link to anything else is told like one to nothing. Nothing at all while the pages are not known.
pub(crate) fn leads(
    caller: &Caller,
    record: &Record,
    page: &Artifact,
    text: &str,
) -> Option<BTreeMap<String, LeadsTo>> {
    let links = links(text);
    if links.is_empty() {
        return Some(BTreeMap::new());
    }
    let known = if_known(caller)?;
    let from = links_start(&known, record, page, draft_place(caller, &record.key).as_ref());
    let mut places = BTreeMap::new();
    let told = links.iter().filter_map(|(written, link)| {
        let to = |key: &Key, title: &str, opens: bool| LeadsTo::Page {
            to: key.clone(),
            title: title.to_owned(),
            opens,
            heading: link.heading.as_ref().map(ToString::to_string),
        };
        let told = match places.entry(link.place()).or_insert_with(|| known.leads(link, &from)) {
            Leads::Here => to(&record.key, &page.title, true),
            Leads::To(key) => known.pages.get(key).map(|line| to(key, &line.title, line.opens))?,
            Leads::Unclear(many) => {
                let name = Some(link.name().to_owned());
                LeadsTo::Nowhere { to: (), many: *many, name, one_of: Vec::new() }
            }
            Leads::OneOf(keys) => {
                let can_mean = |key: &&Key| {
                    let line = known.pages.get(*key)?;
                    Some(CanMean { key: (*key).clone(), title: line.title.clone(), opens: line.opens })
                };
                let one_of = keys.iter().filter_map(can_mean).collect();
                LeadsTo::Nowhere { to: (), many: keys.len(), name: Some(link.name().to_owned()), one_of }
            }
            Leads::Nowhere if link.is_page => {
                LeadsTo::Nowhere { to: (), many: 0, name: None, one_of: Vec::new() }
            }
            Leads::Nowhere => return None,
        };
        Some((written.clone(), told))
    });
    Some(told.collect())
}

/// Where a yes puts this page, if it is a draft that waits for one. A draft is kept with its task, but its links are written
/// for the place where it will stand. Whoever cannot learn that place gets none.
pub(crate) fn draft_place(caller: &Caller, key: &Key) -> Option<Key> {
    block_on(caller.workspace.team.goes_to(&caller.who, key)).unwrap_or_default()
}

/// The names of the page from which its links start.
fn links_start(known: &Known, record: &Record, page: &Artifact, place: Option<&Key>) -> Vec<Names> {
    let line = known.pages.get(&record.key);
    let line = line.filter(|line| record.id.as_ref() == Some(&line.id) && line.version == record.version);
    line.map_or_else(
        || vec![Names::new(place.unwrap_or(&record.key), &page.title, page.from_file.as_ref())],
        |line| line.froms(),
    )
}

/// Whether the words of a Markdown link name the page that its address leads to, as `[[words]]` would find it from there.
/// If two pages can be meant, or nobody knows the pages yet, they do not: the reader is told the address then. `place` is
/// that of [`draft_place`].
pub(crate) fn names_its_page(
    caller: &Caller,
    record: &Record,
    page: &Artifact,
    place: Option<&Key>,
    to: &str,
    words: &str,
) -> bool {
    if words.is_empty() || !is_only_a_path(to) {
        return false;
    }
    let Some(known) = if_known(caller) else { return false };
    let [Some(by_path), Some(by_name)] = [to, &format!("[[{words}]]")].map(link_as_written) else {
        return false;
    };
    let from = links_start(&known, record, page, place);
    match (known.leads(&by_path, &from), known.leads(&by_name, &from)) {
        (Leads::To(path), Leads::To(name)) => path == name,
        _ => false,
    }
}

/// What people call each of these, if it is a page that this space lists. Nobody waits long for a name: whoever shows
/// something without it has its address.
pub(crate) fn called(caller: &Caller, keys: &BTreeSet<Key>) -> BTreeMap<Key, String> {
    let title = |known: &Known, key: &Key| Some((key.clone(), known.pages.get(key)?.title.clone()));
    let known = if_known(caller).filter(|_| !keys.is_empty());
    let mut called: BTreeMap<_, _> =
        known.map(|known| keys.iter().filter_map(|key| title(&known, key)).collect()).unwrap_or_default();
    // An approved mandate keeps its name until a person says yes to another one.
    called.extend(block_on(caller.workspace.team.mandate_titles(keys)).unwrap_or_default());
    called
}

/// The sign that stands before the name of a page.
#[derive(Clone, JsonSchema, Serialize)]
pub(crate) struct PageLook {
    /// The sign that somebody chose for it: a name from the list of the app, or an emoji.
    #[serde(skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
    /// The colour behind the sign.
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<Color>,
    /// Whether it is a table.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    table: bool,
}

/// How each of these looks, if this space lists it and it does not look like any other page. The same holds as for names.
pub(crate) fn looks(caller: &Caller, keys: &BTreeSet<Key>) -> Result<BTreeMap<Key, PageLook>, Refused> {
    // Whoever asks for none must not wait for the index.
    if keys.is_empty() {
        return Ok(BTreeMap::new());
    }
    let Some(known) = if_known(caller) else { return Ok(BTreeMap::new()) };
    let lines = || keys.iter().filter_map(|key| Some((key, known.pages.get(key)?)));
    let above = Collections::above(caller, lines())?;
    let look = |(key, line): (&Key, &Line)| {
        let Face { icon, color, .. } = above.look(key, line);
        let is_plain = icon.is_none() && !line.is_table;
        (!is_plain).then(|| (key.clone(), PageLook { icon, color, table: line.is_table }))
    };
    Ok(lines().filter_map(look).collect())
}

/// What a person called this place, if it is a folder outside and this is a page in it. A rule can give a place another
/// name than its folder has, and then nobody wrote it.
fn written<'a>(place: &str, page: &Key, path: &'a str) -> Option<&'a str> {
    let below = page.as_str().strip_prefix(place)?.matches('/').count();
    let name = path.rsplit('/').nth(below)?;
    let whole = FolderPart { path: Folder::WHOLE.into(), to: Key::parse("x").ok()?, files: 0 };
    let last = place.rsplit('/').next()?;
    (page_key(&whole, name, false).as_str() == format!("x/{last}")).then_some(name)
}

/// These pages and folders as a list says them, in the same order. What is not there is left out. A page can be named by
/// what it is: see [`crate::kept`].
pub(crate) fn lines(caller: &Caller, keys: &[Key]) -> Result<Vec<AtHand>, Refused> {
    let pages = &known(caller)?.pages;
    let ids: BTreeMap<FactId, &Key> = keys.iter().filter_map(|key| Some((FactId::at(key)?, key))).collect();
    let named = pages.iter().filter(|_| !ids.is_empty());
    let named: BTreeMap<&Key, &Key> =
        named.filter_map(|(key, line)| Some((*ids.get(&line.id)?, key))).collect();
    let keys: Vec<&Key> = keys.iter().map(|key| named.get(key).copied().unwrap_or(key)).collect();
    let above = Collections::above(caller, keys.iter().filter_map(|key| Some((*key, pages.get(*key)?))))?;
    let line = |key: &Key| {
        let start = format!("{key}/");
        // Names that only begin alike, such as `teas-old`, can stand before what is below a place.
        let begins = |below: &Key| below.as_str().starts_with(key.as_str());
        let below = pages.range::<Key, _>((Bound::Excluded(key), Bound::Unbounded));
        let mut below = below.take_while(|(below, _)| begins(below));
        let inside = below.find(|(below, _)| below.as_str().starts_with(&start));
        let page = pages.get(key);
        let name = inside.and_then(|(below, line)| written(key.as_str(), below, &line.file.as_ref()?.path));
        let is_there = page.is_some() || inside.is_some();
        is_there.then(|| AtHand {
            key: key.clone(),
            page: page.map(|line| above.line(key, line)),
            written: name.map(str::to_owned),
        })
    };
    Ok(keys.into_iter().filter_map(line).collect())
}

/// Which place to look into.
#[derive(Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlacesAsk {
    /// Only what stands directly below this place. Without it, what stands at the top.
    #[serde(default, rename = "in")]
    place: Option<Key>,
    /// The `next` of the part before.
    #[serde(default)]
    cursor: Option<String>,
    /// How many, 1 to 200. Without it, 200.
    #[serde(default)]
    limit: Option<usize>,
}

/// What stands directly below a place: pages, and places with pages in them. First the pages that people put in order, and
/// then all others by key.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Places {
    places: Vec<PlaceLine>,
    /// How many there are.
    total: usize,
}

/// A page, a place with pages in it, or both.
#[derive(JsonSchema, Serialize)]
pub(crate) struct PlaceLine {
    key: Key,
    /// Nothing, if there are only pages below it.
    page: Option<PageLine>,
    /// The task that it is the own page of. People find such a page with the tasks, so the app does not list one that stands
    /// at the top.
    #[serde(skip_serializing_if = "Option::is_none")]
    task: Option<Key>,
    /// How many pages are below it.
    below: usize,
    /// What a person called the folder that it came from.
    written: Option<String>,
}

/// The last one of a part of the places.
#[derive(Clone, Deserialize, Serialize)]
struct LastPlace {
    key: Key,
    /// What it was, if it was a page.
    id: Option<FactId>,
    /// The version of the collection with the order of the pages, if they have one.
    order: Option<Version>,
}

/// The tasks that some of these are the own page of. See [`factkeep_team::Team::tasks_of`].
fn tasks_of(caller: &Caller, pages: &[Key]) -> Result<BTreeMap<Key, Key>, Refused> {
    Ok(block_on(caller.workspace.team.tasks_of(&caller.who, pages))?)
}

/// Every page that is the own page of a task. See [`factkeep_team::Team::pages_of_work`].
fn pages_of_work(caller: &Caller) -> Result<HashSet<String>, Refused> {
    Ok(block_on(caller.workspace.team.pages_of_work(&caller.who))?)
}

/// `is_side` is for the lists of the app, such as the one at the side. They have no page of work and nothing that lies in
/// one, and count neither. Whoever asks what lies in such a page gets that.
fn places_after(
    caller: &Caller,
    pages: &BTreeMap<Key, Line>,
    (place, is_side): (Option<&Key>, bool),
    above: &Collections,
    after: Option<&LastPlace>,
    most: usize,
) -> Result<(Places, bool), Refused> {
    let start = place.map_or(0, |place| place.as_str().len() + 1);
    let mut found: BTreeMap<&str, (Option<&Line>, usize, Option<&str>)> = BTreeMap::new();
    let from = place.map_or(Bound::Unbounded, Bound::Excluded);
    // Names that only begin alike, such as `teas-old`, may stand between a place and what is below it.
    let begins = |key: &Key| place.is_none_or(|place| key.as_str().starts_with(place.as_str()));
    let all = pages.range::<Key, _>((from, Bound::Unbounded)).take_while(|(key, _)| begins(key));
    let of_work = if is_side { pages_of_work(caller)? } else { HashSet::new() };
    let is_work = |name: &str| {
        let ends = name[start..].match_indices('/').map(|(at, _)| start + at).chain([name.len()]);
        !of_work.is_empty() && ends.into_iter().any(|end| of_work.contains(&name[..end]))
    };
    for (key, line) in all {
        let name = key.as_str();
        if start > 0 && name.as_bytes()[start - 1] != b'/' {
            continue;
        }
        if is_work(name) {
            continue;
        }
        let end = name[start..].find('/').map_or(name.len(), |end| start + end);
        let entry = found.entry(&name[..end]).or_default();
        if end == name.len() {
            entry.0 = Some(line);
        } else {
            entry.1 += 1;
            entry.2 = entry.2.or_else(|| written(&name[..end], key, &line.file.as_ref()?.path));
        }
    }
    let total = found.len();
    // The last one holds its place also if it is gone, or if another page has its address now.
    if let Some(after) = after {
        found.entry(after.key.as_str()).or_default();
    }
    let mut with_ids = Vec::with_capacity(found.len());
    for (name, (line, below, written)) in found {
        let last = after.filter(|after| after.key.as_str() == name);
        let id = last.map_or_else(|| line.map(|line| &line.id), |last| last.id.as_ref());
        with_ids.push((name, (line, below, written), id.map(ToString::to_string)));
    }
    let found = in_order(with_ids, |(_, _, id)| id.as_deref(), above.order(place));
    let last = after.and_then(|after| found.iter().position(|(name, ..)| *name == after.key.as_str()));
    let mut places: Vec<PlaceLine> = found
        .into_iter()
        .skip(last.map_or(0, |last| last + 1))
        .take(most + 1)
        .map(|(name, (line, below, written), _)| {
            let key = Key::parse(name).expect("the beginning of a key is a key");
            let page = line.map(|line| above.line(&key, line));
            PlaceLine { key, page, task: None, below, written: written.map(str::to_owned) }
        })
        .collect();
    let more = cut(&mut places, most);
    let shown = places.iter().filter(|line| line.page.is_some());
    let shown: Vec<Key> = shown.map(|line| line.key.clone()).collect();
    let mut tasks = tasks_of(caller, &shown)?;
    for line in &mut places {
        line.task = tasks.remove(&line.key);
    }
    Ok((Places { places, total }, more))
}

pub(crate) fn places(caller: &Caller, query: &str) -> Result<Value, Refused> {
    let key = |name: &str| {
        let given = field(query, name).filter(|given| !given.is_empty());
        given.map(|given| Key::parse(&given)).transpose().map_err(|error| Refused::invalid(error.to_string()))
    };
    let (place, after) = (key("in")?, key("after")?);
    let known = known(caller)?;
    let above = Collections::from(caller, place.as_ref())?;
    let after = after.map(|key| LastPlace {
        id: known.pages.get(&key).map(|line| line.id.clone()),
        key,
        order: None,
    });
    Ok(json!(places_after(caller, &known.pages, (place.as_ref(), true), &above, after.as_ref(), MOST)?.0))
}

pub(crate) fn places_part(caller: &Caller, ask: &PlacesAsk) -> Result<Part<Places>, Refused> {
    let question = Question::new("pages", ask)?;
    let after: Option<LastPlace> = question.after(ask.cursor.as_deref())?;
    let most = few(ask.limit, MOST, MOST)?;
    let place = ask.place.as_ref();
    let is_here = |key: &Key| is_listed(key) && place.is_none_or(|place| key.is_within(place));
    let known = known(caller)?;
    let above = Collections::from(caller, place)?;
    let order = above.order_version(place);
    if after.as_ref().is_some_and(|after| after.order != order) {
        // Whoever went on would miss a page that somebody put further up, and never know.
        let help = "somebody put these pages in another order: read the list again from its start";
        return Err(Refused::new(StatusCode::BAD_REQUEST, "wrong_cursor", help));
    }
    let (places, more) = places_after(caller, &known.pages, (place, false), &above, after.as_ref(), most)?;
    let last = places.places.last().filter(|_| more).map(|last| LastPlace {
        key: last.key.clone(),
        id: last.page.as_ref().map(|page| page.id.clone()),
        order,
    });
    let next = last.map(|last| question.next(&last)).transpose()?;
    Ok(Part::new(places, next, known.upto, known.bad(is_here)))
}

/// Which words to find.
#[derive(Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FindAsk {
    /// A page has all of them, in its title, its name or its text. From three letters on, a word also counts inside
    /// another one, and else at its start.
    words: String,
    /// The `next` of the part before.
    #[serde(default)]
    cursor: Option<String>,
    /// How many, 1 to 50. Without it, 50.
    #[serde(default)]
    limit: Option<usize>,
}

/// The pages that have all these words. First those with all of them in the title, then in the title and the name, then
/// anywhere. In each of these, a page that someone approved comes first, while that holds.
#[derive(JsonSchema, Serialize)]
pub(crate) struct FoundPages {
    found: Vec<FoundPage>,
    /// How many there are.
    total: usize,
    /// How many pages have files whose words nobody has read yet. While it is not 0, ask again in a second or two: more
    /// pages can be found then.
    files_wait: usize,
    /// Results that have the words and stand only with their work, because nobody has put them anywhere. They are no
    /// pages, so `total` does not count them. First those with all words in the title, then those of the newest work, and
    /// at most 20. Of the text, only that of the newest 100 is looked at. Only the first part has them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    drafts: Vec<FoundDraft>,
    /// Tasks with all the words in their title. They are no pages, so `total` does not count them. First those that are
    /// not over, of each the newest first, and at most 5. Only the first part has them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tasks: Vec<FoundTask>,
    #[serde(flatten)]
    searched: Searched,
}

/// A page that has the words.
#[derive(JsonSchema, Serialize)]
pub(crate) struct FoundPage {
    key: Key,
    #[serde(flatten)]
    page: PageLine,
    /// The line of its text that has the most of the words, cut if it is long. In a workbook it is a row.
    line: Option<String>,
    /// Where the line stands, if it is in a file of the page. The files of drafts are not looked into.
    #[serde(skip_serializing_if = "Option::is_none")]
    place: Option<Place>,
}

/// A result of work that has the words.
#[derive(JsonSchema, Serialize)]
pub(crate) struct FoundDraft {
    #[serde(flatten)]
    found: FoundPage,
    /// The work that it stands with.
    work: OfWork,
}

/// A task that has the words.
#[derive(JsonSchema, Serialize)]
pub(crate) struct FoundTask {
    key: Key,
    title: String,
    /// The page that it was opened as.
    #[serde(skip_serializing_if = "Option::is_none")]
    page: Option<Key>,
}

/// How many tasks a search shows. Whoever wants all of them looks at the list of tasks.
const MOST_TASKS: usize = 5;

/// The tasks with all these words in their title, for whoever may read them.
fn tasks_named(caller: &Caller, asked: &Asked) -> Result<Vec<FoundTask>, Refused> {
    if asked.words.is_empty() {
        return Ok(Vec::new());
    }
    let fits = |title: &str| {
        let title = cut_words(title);
        asked.words.iter().all(|word| word.is_in(&title))
    };
    let found = block_on(caller.workspace.team.tasks_named(&caller.who, fits, MOST_TASKS))?;
    Ok(found
        .into_iter()
        .map(|one| FoundTask { key: one.key, title: one.title, page: one.own_page })
        .collect())
}

/// How many results of work a search shows, and of how many it reads the text. The index has none of them, and whoever
/// types asks with each letter.
const MOST_DRAFTS: usize = 20;
const DRAFTS_READ: usize = 100;

/// The results of work with all these words that nobody has put anywhere, for whoever may read that work.
fn drafts(caller: &Caller, asked: &Asked) -> Result<Vec<FoundDraft>, Refused> {
    if asked.words.is_empty() {
        return Ok(Vec::new());
    }
    let workspace = &caller.workspace;
    let has_all = |text: &str| {
        let text = cut_words(text);
        asked.words.iter().all(|word| word.is_in(&text))
    };
    let all = block_on(workspace.team.results_of_work(&caller.who))?;
    let (mut by_title, mut others): (Vec<_>, Vec<_>) = all.into_iter().partition(|one| has_all(&one.title));
    by_title.truncate(MOST_DRAFTS);
    others.truncate(DRAFTS_READ);
    let either: Vec<_> = by_title.into_iter().chain(others).collect();
    let keys: Vec<Key> = either.iter().map(|one| one.key.clone()).collect();
    let records = block_on(workspace.store.get_many(&keys, At::Latest))?;
    let found = either.into_iter().zip(records).filter_map(|(one, record)| {
        let Record { id, key, version, by, recorded_at: at, fact, .. } = record?;
        let Artifact { title, body, .. } = Artifact::read(&fact)?.ok()?;
        let text = if let Body::Markdown(text) = &body { text.as_str() } else { "" };
        if !has_all(&format!("{title} {text}")) {
            return None;
        }
        let Face { icon, color, cover, picture: _ } = face(&fields(text), &|_| false);
        let line = line_with(text, asked);
        let opens = matches!(body, Body::Markdown(_));
        let table = matches!(body, Body::Table(_));
        let page = PageLine {
            id: id?,
            version,
            by,
            at,
            title,
            opens,
            table,
            icon,
            color,
            cover,
            whole: None,
            checked: None,
        };
        Some(FoundDraft { found: FoundPage { key, page, line, place: None }, work: one.work })
    });
    Ok(found.take(MOST_DRAFTS).collect())
}

fn find_after(
    caller: &Caller,
    words: &str,
    after: Option<&Rank>,
    most: usize,
) -> Result<(FoundPages, Option<Rank>, Arc<Known>), Refused> {
    let (space, asked) = (&caller.workspace, Asked::read(words));
    // All of one moment, or a line could be one of another file.
    let ask = |index: &Index| {
        let found = index.search(&asked, after, most + 1)?;
        let lines = index.lines_in_files(found.hits.iter().take(most).map(|hit| &hit.key), &asked)?;
        Ok((found, lines, index.files_wait()?))
    };
    let (known, (Found { mut hits, total, complete }, lines, files_wait)) =
        space.index.ask(space.store.last(), patience(caller), ask)?;
    let more = cut(&mut hits, most);
    let next = hits.last().filter(|_| more).cloned();
    let keys: Vec<Key> = hits.into_iter().map(|hit| hit.key).collect();
    // The text of the same moment, or the line could be one that nobody looked for.
    let records = block_on(space.store.get_many(&keys, At::Commit(known.upto)))?;
    let above = Collections::above(caller, keys.iter().filter_map(|key| Some((key, known.pages.get(key)?))))?;
    let found = keys.into_iter().zip(records).zip(lines).filter_map(|((key, record), in_files)| {
        let page = above.line(&key, known.pages.get(&key)?);
        let text = match Artifact::read(&record?.fact) {
            Some(Ok(Artifact { body: Body::Markdown(text), .. })) => text,
            _ => String::new(),
        };
        let (place, text) = in_files.map_or((None, text), |(place, says)| (Some(place), says));
        Some(FoundPage { key, page, line: line_with(&text, &asked), place })
    });
    let found = found.collect();
    let (drafts, tasks) = if after.is_none() {
        (drafts(caller, &asked)?, tasks_named(caller, &asked)?)
    } else {
        Default::default()
    };
    Ok((
        FoundPages { found, total, files_wait, drafts, tasks, searched: Searched::new(&asked, complete) },
        next,
        known,
    ))
}

/// What an agent finds over MCP. Nothing if the index cannot say it now, or if someone looks into what Factkeep keeps for
/// itself: then the facts themselves say it, as they always can.
pub(crate) fn find_facts(
    caller: &Caller,
    facts: &Facts<Guarded>,
    search: &Search,
    limit: usize,
) -> Option<factkeep_app::Found> {
    if limit == 0 || search.scope.as_ref().is_some_and(|scope| is_within(scope.as_str(), "sys")) {
        return None;
    }
    let space = &caller.workspace;
    let ask = |index: &Index| index.fitting(search, limit, |key| caller.may_see(key));
    // The facts themselves can always answer, so nobody waits long for the index here, also no person.
    let (known, fitting) = space.index.ask(space.store.last(), patience(caller).min(BRIEFLY), ask).ok()?;
    found(facts, fitting, known.upto)
}

pub(crate) fn find(caller: &Caller, query: &str) -> Result<Value, Refused> {
    let words = field(query, "words").unwrap_or_default();
    Ok(json!(find_after(caller, &words, None, MOST_FOUND)?.0))
}

pub(crate) fn find_part(caller: &Caller, ask: &FindAsk) -> Result<Part<FoundPages>, Refused> {
    let question = Question::new("find", ask)?;
    let after = question.after(ask.cursor.as_deref())?;
    let most = few(ask.limit, MOST_FOUND, MOST_FOUND)?;
    let (found, last, known) = find_after(caller, &ask.words, after.as_ref(), most)?;
    let next = last.map(|last| question.next(&last)).transpose()?;
    let is_cut = found.searched.common;
    let part = Part::new(found, next, known.upto, known.bad(is_listed));
    Ok(if is_cut { part.cut_inside() } else { part })
}

#[cfg(test)]
mod tests;
