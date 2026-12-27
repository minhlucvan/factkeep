//! The pages of one workspace, to list them place by place and to find words in them.
//!
//! It is kept in memory and follows the store, so that a list of thousands does not read each page again.
//!
//! Whoever reads takes the state of now and holds up nobody. The news go into a copy, which takes the place of that state
//! when it is whole. So nobody ever sees a half, and an error changes nothing for the readers.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Bound, Deref};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use factkeep_app::plain;
use factkeep_contract::{
    Address, Artifact, At, Author, Body, CommitId, Dependency, FactId, Folder, Key, Part as FolderPart,
    Record, Review, Status, Store, Timestamp, Unreadable, Version, is_views,
};
use factkeep_review::{Field, FieldValue, Leads, Link, Names, Newest, field, fields, links, page_key};
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::api::lists::{Moment, Part, Question, cut, few, read_news};
use crate::caller::Caller;
use crate::holds::{self, Yes};
use crate::kept;
use crate::refused::Refused;

/// Of how many pages all versions are in memory at once. Nobody knows before how large they are.
const HISTORIES: usize = 10;
/// How many names one answer has.
const MOST: usize = 200;
/// How many pages one search shows.
const MOST_FOUND: usize = 50;
/// How long the line of a page may be that shows where the words stand.
const MOST_LINE: usize = 200;

#[derive(Default)]
pub(crate) struct Listing {
    /// What readers take. It is locked only to take it or to put another in its place.
    now: Mutex<Arc<Known>>,
    /// Whoever holds this takes in the news for all who wait for them.
    follower: Mutex<Follower>,
}

/// What the lists say as of one commit. A copy of it costs no page: only the addresses are copied.
#[derive(Clone, Default)]
struct Known {
    at: Moment,
    pages: BTreeMap<Key, Line>,
    /// Which pages can be called so. Most changes leave it as it is.
    called: Arc<BTreeMap<String, BTreeSet<Key>>>,
}

/// Reads what changed, and has what only that needs.
#[derive(Default)]
struct Follower {
    /// It is behind while the news are taken in. Readers get it only when it is whole.
    next: Arc<Known>,
    /// The newest version of everything, also of what is no page, to know what changed under one.
    versions: Newest,
    /// What someone decided about.
    decided: BTreeSet<Key>,
    /// The ones of these that have to be read again.
    unread: BTreeSet<Key>,
    /// Whether something was heard since the approvals were looked at.
    is_unchecked: bool,
}

impl Follower {
    /// Takes in all that was written since. After an error it goes on from where it was.
    fn follow(&mut self, store: &impl Store) -> Result<(), Refused> {
        read_news(store, self.next.at.upto, |news| {
            self.is_unchecked |= !news.records.is_empty();
            let next = Arc::make_mut(&mut self.next);
            for bad in &news.unreadable {
                next.pages.remove(&bad.key);
            }
            next.at.hear(&news);
            news.records.into_iter().for_each(|record| self.hear(record));
        })?;
        // A page changes only with a commit, so without one nothing is to do.
        if self.is_unchecked {
            self.check(store)?;
            self.is_unchecked = false;
        }
        Ok(())
    }

    fn hear(&mut self, record: Record) {
        self.leave(&record);
        self.versions.take(&record);
        if let Some(of) = Review::decides(&record.key) {
            self.unread.insert(of.clone());
            self.decided.insert(of);
        } else if self.decided.contains(&record.key) {
            self.unread.insert(record.key.clone());
        }
        Arc::make_mut(&mut self.next).take(&record);
    }

    /// Takes away what is known of a fact at the addresses that it left. Another one may stand there by now, whichever of
    /// the two was heard of first.
    fn leave(&mut self, record: &Record) {
        let Some(id) = &record.id else { return };
        for Address { key, .. } in record.addresses.iter().filter(|left| left.key != record.key) {
            if self.next.pages.get(key).is_some_and(|line| line.id.as_ref() == Some(id)) {
                Arc::make_mut(&mut self.next).set(key, None);
            }
        }
    }

    /// Finds who approved the pages that changed, and whether each approved page still is as they approved it.
    fn check(&mut self, store: &impl Store) -> Result<(), Refused> {
        let next = Arc::make_mut(&mut self.next);
        let pages: Vec<Key> =
            self.unread.iter().filter(|key| next.pages.contains_key(*key)).cloned().collect();
        for part in pages.chunks(HISTORIES) {
            let decisions: Vec<Key> = part.iter().map(Review::decision_key).collect();
            let histories = block_on(store.history(part, At::Latest))?;
            let decisions = block_on(store.history(&decisions, At::Latest))?;
            for ((key, history), decisions) in part.iter().zip(&histories).zip(decisions) {
                let (yes, is_refused) = holds::yes(history, &decisions);
                if let Some(line) = next.pages.get_mut(key) {
                    line.yes = yes.filter(|_| !is_refused).map(Arc::new);
                }
            }
        }
        self.unread.clear();
        for line in next.pages.values_mut().filter(|line| line.yes.is_some()) {
            let approved = line.yes.as_ref().is_some_and(|yes| yes.version == line.version);
            line.no_yes = !approved;
            line.holds = approved && line.rests_on.iter().all(|link| self.versions.has(link));
        }
        Ok(())
    }
}

/// What a list knows of a page. A copy shares what the page itself says.
#[derive(Clone)]
pub(crate) struct Line {
    says: Arc<Says>,
    /// Who approved it, if that counts.
    yes: Option<Arc<Yes>>,
    /// Whether it is still as they approved it.
    holds: bool,
    /// Whether the newest version is not the approved one.
    no_yes: bool,
}

impl Deref for Line {
    type Target = Says;

    fn deref(&self) -> &Says {
        &self.says
    }
}

/// What a page says of itself.
pub(crate) struct Says {
    id: Option<FactId>,
    pub(crate) title: String,
    pub(crate) fields: Vec<Field>,
    /// Whether the editor can open it.
    opens: bool,
    version: Version,
    by: Author,
    at: Timestamp,
    is_table: bool,
    icon: Option<String>,
    rests_on: Vec<Dependency>,
    /// The path of its file, if it came from a folder outside.
    path: Option<String>,
    /// Its title and its text as [`plain`] words.
    words: [String; 2],
    names: Names,
    /// The names that it had at each address that it left, the first one first.
    left: Vec<Names>,
    /// Which of these addresses it had when someone wrote this version, if it moved since.
    written_at: Option<usize>,
}

/// A page as a list says it.
#[derive(JsonSchema, Serialize)]
pub(crate) struct PageLine {
    /// What the page is, wherever it stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<FactId>,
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
    /// The sign that its property `icon` names.
    #[serde(skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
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
    /// By what a person keeps it: a page by what it is, and a folder by its address.
    pub(crate) fn name(&self) -> Key {
        kept::name(self.page.as_ref().and_then(|page| page.id.as_ref()), &self.key)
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

/// What we keep for ourselves is no page, such as a draft that waits for a yes, or the views of a collection.
pub(crate) fn is_listed(key: &Key) -> bool {
    key.as_str() != "sys" && !key.as_str().starts_with("sys/") && !is_views(key)
}

impl Line {
    fn new(record: &Record) -> Option<Self> {
        if !is_listed(&record.key) || matches!(record.fact.status, Status::Wrong | Status::Superseded) {
            return None;
        }
        let mut is_table = false;
        let (title, text, file) = match Artifact::read(&record.fact)? {
            // It keeps its versions and its address, and stands in no list.
            Ok(Artifact { trashed: true, .. }) => return None,
            Ok(Artifact { title, body: Body::Markdown(text), from_file, .. }) => {
                (title, Some(text), from_file)
            }
            Ok(artifact) => {
                is_table = matches!(artifact.body, Body::Table(_));
                (artifact.title, None, artifact.from_file)
            }
            Err(_) => (record.key.to_string(), None, None),
        };
        let words = [plain(&title), plain(text.as_deref().unwrap_or_default())];
        let fields = text.as_deref().map(fields).unwrap_or_default();
        // The app says which signs it knows. Here it is only a word that someone wrote.
        let icon = match fields.iter().find(|one| one.name == "icon").map(|one| &one.held) {
            Some(FieldValue::One(icon)) => Some(icon.clone()),
            _ => None,
        };
        let rests_on = record.fact.rests_on.clone();
        let names = |key: &Key| Names::new(key, &title, file.as_ref());
        let left = record.addresses.iter().map(|left| names(&left.key)).collect();
        let written_at = record.addresses.iter().position(|left| left.version == record.version);
        let names = names(&record.key);
        let path = file.map(|file| file.path);
        let says = Says {
            id: record.id.clone(),
            title,
            fields,
            opens: text.is_some(),
            version: record.version,
            by: record.by.clone(),
            at: record.recorded_at,
            is_table,
            icon,
            rests_on,
            path,
            words,
            names,
            left,
            written_at,
        };
        Some(Self { says: Arc::new(says), yes: None, holds: false, no_yes: false })
    }

    /// Whether each of these [`plain`] words is in its name, its title or its text.
    pub(crate) fn has(&self, key: &Key, wanted: &BTreeSet<&str>) -> bool {
        let ([title, text], name) = (&self.words, plain(key.as_str()));
        wanted.iter().all(|word| title.contains(word) || name.contains(word) || text.contains(word))
    }

    /// Under which words it is looked for: by its names of now, and by those that it had where it stood before.
    fn called(&self) -> BTreeSet<String> {
        std::iter::once(&self.names).chain(&self.left).flat_map(Names::index).collect()
    }

    /// From where the links on it are read: from where these words were written. Someone can have written them after a
    /// move and left a link as it was, so then from where it stood before.
    fn froms(&self) -> Vec<Names> {
        let written = self.written_at.map(|at| &self.left[at]);
        written.into_iter().chain([&self.names]).chain(self.left.iter().rev()).cloned().collect()
    }

    pub(crate) fn told(&self) -> PageLine {
        let checked = self.yes.as_ref().map(|yes| CheckedBy {
            by: yes.by.clone(),
            at: yes.at,
            look: !self.holds,
            no_yes: self.no_yes,
        });
        PageLine {
            id: self.id.clone(),
            version: self.version,
            by: self.by.clone(),
            at: self.at,
            title: self.title.clone(),
            opens: self.opens,
            table: self.is_table,
            icon: self.icon.clone(),
            checked,
        }
    }
}

impl Known {
    /// Where a link leads that stands on the page with these names, the first of them that lead anywhere.
    fn leads(&self, link: &Link, froms: &[Names]) -> Leads<'_> {
        froms
            .iter()
            .map(|from| self.leads_from(link, from))
            .find(|to| *to != Leads::Nowhere)
            .unwrap_or(Leads::Nowhere)
    }

    fn leads_from(&self, link: &Link, from: &Names) -> Leads<'_> {
        let wanted = link.wanted(from);
        let keys: BTreeSet<&Key> = wanted.iter().filter_map(|name| self.called.get(name)).flatten().collect();
        // The names of a page that cannot be read any more stay in `called`, but it is no page.
        let pages = keys.into_iter().filter_map(|key| self.pages.get_key_value(key));
        let found: Vec<(&Key, &Names)> = pages
            .flat_map(|(key, line)| {
                [&line.names].into_iter().chain(&line.left).map(move |names| (key, names))
            })
            .collect();
        link.leads(from, &found)
    }

    fn take(&mut self, record: &Record) {
        self.set(&record.key, Line::new(record));
    }

    /// Puts this line at the address, or takes away what is there.
    fn set(&mut self, key: &Key, line: Option<Line>) {
        let names = line.as_ref().map(Line::called).unwrap_or_default();
        let before = match line {
            Some(line) => self.pages.insert(key.clone(), line),
            None => self.pages.remove(key),
        };
        let before = before.as_ref().map(Line::called).unwrap_or_default();
        if names == before {
            return;
        }
        let called = Arc::make_mut(&mut self.called);
        for name in before.difference(&names) {
            if let Some(keys) = called.get_mut(name) {
                keys.remove(key);
                if keys.is_empty() {
                    called.remove(name);
                }
            }
        }
        for name in names.difference(&before) {
            called.entry(name.clone()).or_default().insert(key.clone());
        }
    }
}

impl Listing {
    /// Takes in what was written before now, and answers from it.
    pub(crate) fn look<T>(
        &self,
        caller: &Caller,
        answer: impl FnOnce(&BTreeMap<Key, Line>) -> T,
    ) -> Result<T, Refused> {
        self.read(caller, |known| answer(&known.pages))
    }

    /// The same, with the moment that the pages are of.
    pub(crate) fn look_at<T>(
        &self,
        caller: &Caller,
        answer: impl FnOnce(&BTreeMap<Key, Line>, &Moment) -> T,
    ) -> Result<T, Refused> {
        self.read(caller, |known| answer(&known.pages, &known.at))
    }

    fn read<T>(&self, caller: &Caller, answer: impl FnOnce(&Known) -> T) -> Result<T, Refused> {
        let store = &*caller.workspace.store;
        // No lock is held while it answers, however long that takes.
        Ok(answer(&*self.upto(store, store.last())?))
    }

    /// A state that has everything up to this commit.
    fn upto(&self, store: &impl Store, goal: CommitId) -> Result<Arc<Known>, Refused> {
        let now = self.now();
        if now.at.upto >= goal {
            return Ok(now);
        }
        let mut follower = self.follower();
        // Whoever was here before may have taken in the news for us too.
        let now = self.now();
        if now.at.upto >= goal {
            return Ok(now);
        }
        follower.follow(store)?;
        let next = Arc::clone(&follower.next);
        let old = std::mem::replace(&mut *self.lock(), Arc::clone(&next));
        // If nobody reads it any more, it goes away here, and not while others wait to take the new one.
        drop(old);
        Ok(next)
    }

    fn now(&self) -> Arc<Known> {
        Arc::clone(&self.lock())
    }

    /// It is always whole, because it is only replaced.
    fn lock(&self) -> MutexGuard<'_, Arc<Known>> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// One that broke in the middle may have half of something, so it begins anew.
    fn follower(&self) -> MutexGuard<'_, Follower> {
        self.follower.lock().unwrap_or_else(|broken| {
            self.follower.clear_poison();
            let mut follower = broken.into_inner();
            *follower = Follower::default();
            follower
        })
    }
}

/// Where the links in a text lead that stands on this page, each by how it is written there. Only what this space lists
/// is looked at, so a link to anything else is told like one to nothing.
pub(crate) fn leads(
    caller: &Caller,
    record: &Record,
    page: &Artifact,
    text: &str,
) -> Result<BTreeMap<String, LeadsTo>, Refused> {
    let links = links(text);
    if links.is_empty() {
        return Ok(BTreeMap::new());
    }
    let key = &record.key;
    caller.workspace.listing.read(caller, |known| {
        let line = known.pages.get(key).filter(|line| line.id == record.id && line.version == record.version);
        let from =
            line.map_or_else(|| vec![Names::new(key, &page.title, page.from_file.as_ref())], Line::froms);
        let mut places = BTreeMap::new();
        let told = links.iter().filter_map(|(written, link)| {
            let to = |key: &Key, title: &str, opens: bool| LeadsTo::Page {
                to: key.clone(),
                title: title.to_owned(),
                opens,
                heading: link.heading.as_ref().map(ToString::to_string),
            };
            let told = match places.entry(link.place()).or_insert_with(|| known.leads(link, &from)) {
                Leads::Here => to(key, &page.title, true),
                Leads::To(key) => known.pages.get(key).map(|line| to(key, &line.title, line.opens))?,
                Leads::Unclear(many) => {
                    let name = Some(link.name().to_owned());
                    LeadsTo::Nowhere { to: (), many: *many, name, one_of: Vec::new() }
                }
                Leads::OneOf(keys) => {
                    let line = |key: &&Key| {
                        let Says { title, opens, .. } = &*known.pages.get(*key)?.says;
                        Some(CanMean { key: (*key).clone(), title: title.clone(), opens: *opens })
                    };
                    let one_of = keys.iter().filter_map(line).collect();
                    LeadsTo::Nowhere { to: (), many: keys.len(), name: Some(link.name().to_owned()), one_of }
                }
                Leads::Nowhere if link.is_page => {
                    LeadsTo::Nowhere { to: (), many: 0, name: None, one_of: Vec::new() }
                }
                Leads::Nowhere => return None,
            };
            Some((written.clone(), told))
        });
        told.collect()
    })
}

/// What people call each of these, if it is a page that this space lists.
pub(crate) fn called(caller: &Caller, keys: &BTreeSet<Key>) -> Result<BTreeMap<Key, String>, Refused> {
    caller.workspace.listing.look(caller, |pages| {
        let titles = keys.iter().filter_map(|key| Some((key.clone(), pages.get(key)?.title.clone())));
        titles.collect()
    })
}

/// The sign that stands before the name of a page.
#[derive(Clone, JsonSchema, Serialize)]
pub(crate) struct PageLook {
    /// The sign that its property `icon` names.
    #[serde(skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
    /// Whether it is a table.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    table: bool,
}

/// How each of these looks, if this space lists it and it does not look like any other page.
pub(crate) fn looks(caller: &Caller, keys: &BTreeSet<Key>) -> Result<BTreeMap<Key, PageLook>, Refused> {
    caller.workspace.listing.look(caller, |pages| {
        let look = |key: &Key| {
            let line = pages.get(key).filter(|line| line.is_table || line.icon.is_some())?;
            Some((key.clone(), PageLook { icon: line.icon.clone(), table: line.is_table }))
        };
        keys.iter().filter_map(look).collect()
    })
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
    let ids: BTreeMap<FactId, &Key> = keys.iter().filter_map(|key| Some((FactId::at(key)?, key))).collect();
    caller.workspace.listing.look(caller, |pages| {
        let named = pages.iter().filter(|_| !ids.is_empty());
        let named: BTreeMap<&Key, &Key> =
            named.filter_map(|(key, line)| Some((*ids.get(line.id.as_ref()?)?, key))).collect();
        let keys = keys.iter().map(|key| named.get(key).copied().unwrap_or(key));
        let line = |key: &Key| {
            let start = format!("{key}/");
            // Names that only begin alike, such as `teas-old`, can stand before what is below a place.
            let begins = |below: &Key| below.as_str().starts_with(key.as_str());
            let below = pages.range::<Key, _>((Bound::Excluded(key), Bound::Unbounded));
            let mut below = below.take_while(|(below, _)| begins(below));
            let inside = below.find(|(below, _)| below.as_str().starts_with(&start));
            let page = pages.get(key);
            let name = inside.and_then(|(below, line)| written(key.as_str(), below, line.path.as_deref()?));
            let is_there = page.is_some() || inside.is_some();
            is_there.then(|| AtHand {
                key: key.clone(),
                page: page.map(Line::told),
                written: name.map(str::to_owned),
            })
        };
        keys.filter_map(line).collect()
    })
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

/// What stands directly below a place, by key: pages, and places with pages in them.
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
    /// How many pages are below it.
    below: usize,
    /// What a person called the folder that it came from.
    written: Option<String>,
}

fn places_after(
    pages: &BTreeMap<Key, Line>,
    place: Option<&Key>,
    after: Option<&Key>,
    most: usize,
) -> (Places, bool) {
    let start = place.map_or(0, |place| place.as_str().len() + 1);
    let mut found: BTreeMap<&str, (Option<&Line>, usize, Option<&str>)> = BTreeMap::new();
    let from = place.map_or(Bound::Unbounded, Bound::Excluded);
    // Names that only begin alike, such as `teas-old`, may stand between a place and what is below it.
    let begins = |key: &Key| place.is_none_or(|place| key.as_str().starts_with(place.as_str()));
    let all = pages.range::<Key, _>((from, Bound::Unbounded)).take_while(|(key, _)| begins(key));
    for (key, line) in all {
        let name = key.as_str();
        if start > 0 && name.as_bytes()[start - 1] != b'/' {
            continue;
        }
        let end = name[start..].find('/').map_or(name.len(), |end| start + end);
        let entry = found.entry(&name[..end]).or_default();
        if end == name.len() {
            entry.0 = Some(line);
        } else {
            entry.1 += 1;
            entry.2 = entry.2.or_else(|| written(&name[..end], key, line.path.as_deref()?));
        }
    }
    let total = found.len();
    let later = found.into_iter().filter(|(name, _)| after.is_none_or(|after| *name > after.as_str()));
    let mut places: Vec<PlaceLine> = later
        .take(most + 1)
        .map(|(name, (line, below, written))| PlaceLine {
            key: Key::parse(name).expect("the beginning of a key is a key"),
            page: line.map(Line::told),
            below,
            written: written.map(str::to_owned),
        })
        .collect();
    let more = cut(&mut places, most);
    (Places { places, total }, more)
}

pub(crate) fn places(caller: &Caller, query: &str) -> Result<Value, Refused> {
    let key = |name: &str| {
        let given = field(query, name).filter(|given| !given.is_empty());
        given.map(|given| Key::parse(&given)).transpose().map_err(|error| Refused::invalid(error.to_string()))
    };
    let (place, after) = (key("in")?, key("after")?);
    let look = |pages: &_| places_after(pages, place.as_ref(), after.as_ref(), MOST).0;
    Ok(json!(caller.workspace.listing.look(caller, look)?))
}

pub(crate) fn places_part(caller: &Caller, ask: &PlacesAsk) -> Result<Part<Places>, Refused> {
    let question = Question::new("pages", ask)?;
    let after: Option<Key> = question.after(ask.cursor.as_deref())?;
    let most = few(ask.limit, MOST, MOST)?;
    let place = ask.place.as_ref();
    let is_here = |key: &Key| is_listed(key) && place.is_none_or(|place| key.is_within(place));
    let (places, more, upto, bad) = caller.workspace.listing.look_at(caller, |pages, at| {
        let (places, more) = places_after(pages, place, after.as_ref(), most);
        (places, more, at.upto, at.bad(is_here))
    })?;
    let last = places.places.last().filter(|_| more);
    let next = last.map(|last| question.next(&last.key)).transpose()?;
    Ok(Part::new(places, next, upto, bad))
}

/// Which words to find.
#[derive(Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FindAsk {
    /// A page has all of them, in its title, its name or its text.
    words: String,
    /// The `next` of the part before.
    #[serde(default)]
    cursor: Option<String>,
    /// How many, 1 to 50. Without it, 50.
    #[serde(default)]
    limit: Option<usize>,
}

/// The pages that have all these words. First those with all of them in the title, then in the name, then anywhere.
#[derive(JsonSchema, Serialize)]
pub(crate) struct FoundPages {
    found: Vec<FoundPage>,
    /// How many there are.
    total: usize,
}

/// A page that has the words.
#[derive(JsonSchema, Serialize)]
pub(crate) struct FoundPage {
    key: Key,
    #[serde(flatten)]
    page: PageLine,
    /// The line of its text that has the most of the words, cut if it is long.
    line: Option<String>,
}

/// How well a page fits, its title without capitals and accents, and its key: the order of what was found.
type Rank = (u8, String, Key);

fn find_after(
    caller: &Caller,
    words: &str,
    after: Option<&Rank>,
    most: usize,
) -> Result<(FoundPages, Option<Rank>, CommitId, Vec<Unreadable>), Refused> {
    let wanted = plain(words);
    let wanted: BTreeSet<&str> = wanted.split_whitespace().collect();
    let (total, mut best, upto, bad) = caller.workspace.listing.look_at(caller, |pages, at| {
        let mut found = Vec::new();
        for (key, line) in pages.iter().filter(|_| !wanted.is_empty()) {
            let name = plain(key.as_str());
            let [title, _] = &line.words;
            let all = |fits: &dyn Fn(&str) -> bool| wanted.iter().all(|word| fits(word));
            let rank = if all(&|word| title.contains(word)) {
                0
            } else if all(&|word| title.contains(word) || name.contains(word)) {
                1
            } else if line.has(key, &wanted) {
                2
            } else {
                continue;
            };
            found.push((rank, title, key, line));
        }
        found.sort_by_key(|(rank, title, key, _)| (*rank, *title, *key));
        let after = after.map(|(rank, title, key)| (*rank, title, key));
        let later = found.iter().filter(|(rank, title, key, _)| after < Some((*rank, title, key)));
        let best = later
            .take(most + 1)
            .map(|(rank, title, key, line)| ((*rank, (*title).clone(), (*key).clone()), line.told()));
        (found.len(), best.collect::<Vec<_>>(), at.upto, at.bad(is_listed))
    })?;
    let more = cut(&mut best, most);
    let next = best.last().filter(|_| more).map(|(rank, _)| rank.clone());
    let keys: Vec<Key> = best.iter().map(|((.., key), _)| key.clone()).collect();
    let records = block_on(caller.workspace.store.get_many(&keys, At::Latest))?;
    let found = best.into_iter().zip(records).map(|(((.., key), page), record)| {
        let line = record.and_then(|record| line_with(&record, &wanted));
        FoundPage { key, page, line }
    });
    Ok((FoundPages { found: found.collect(), total }, next, upto, bad))
}

pub(crate) fn find(caller: &Caller, query: &str) -> Result<Value, Refused> {
    let words = field(query, "words").unwrap_or_default();
    Ok(json!(find_after(caller, &words, None, MOST_FOUND)?.0))
}

pub(crate) fn find_part(caller: &Caller, ask: &FindAsk) -> Result<Part<FoundPages>, Refused> {
    let question = Question::new("find", ask)?;
    let after = question.after(ask.cursor.as_deref())?;
    let most = few(ask.limit, MOST_FOUND, MOST_FOUND)?;
    let (found, last, upto, bad) = find_after(caller, &ask.words, after.as_ref(), most)?;
    let next = last.map(|last| question.next(&last)).transpose()?;
    Ok(Part::new(found, next, upto, bad))
}

/// The line of the text that has the most of the words.
fn line_with(record: &Record, wanted: &BTreeSet<&str>) -> Option<String> {
    let Body::Markdown(text) = Artifact::read(&record.fact)?.ok()?.body else { return None };
    let count = |line: &str| {
        let line = plain(line);
        wanted.iter().filter(|word| line.contains(**word)).count()
    };
    let mut best = (0, "");
    for line in text.lines() {
        let count = count(line);
        if count > best.0 {
            best = (count, line);
        }
    }
    let (count, line) = best;
    // The signs of a heading, a quote or a list say nothing here.
    let line = line.trim_start_matches(|sign: char| "#>-*+ \t".contains(sign)).trim_end();
    let short: String = line.chars().take(MOST_LINE).collect();
    (count > 0).then(|| if short.len() < line.len() { format!("{short}…") } else { short })
}

#[cfg(test)]
mod tests;
