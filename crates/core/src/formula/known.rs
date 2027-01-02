//! All pages of a space at one moment, as far as values are worked out from them. Whoever looks at two moments, such as
//! a rule that waits for a value, changes one into the other.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use factkeep_contract::{
    Artifact, Body, Collection, FactId, FromFile, Key, Pointer, Property, Record, Status, TYPE_WORD, Version,
    is_type, place_of_views, views_of,
};

use super::{KindOf, KindPage, Worked, worked_values};
use crate::editing::{Leads, Link, Names, PagePart, links, parts};
use crate::fields::{Field, FieldValue, fields};
use crate::page_kinds::{Standard, is_standard, kind_by_place, standard, with_standard};
use crate::types::{Gives, Ground, Means, Type, type_of};

/// What one page says that others can be worked out from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownPage {
    /// Which page it is, wherever it stands.
    pub id: FactId,
    /// Where it stands.
    pub key: Key,
    /// Its version.
    pub version: Version,
    /// Its properties, as they are written.
    pub fields: Vec<Field>,
    /// Whether it is in the trash.
    pub trashed: bool,
    /// Whether it only shows other pages, so that it is no row itself.
    pub shows_a_whole: bool,
    title: String,
    file: Option<FromFile>,
    left: Vec<(Key, Version)>,
    names: Names,
    left_names: Vec<Names>,
}

impl KnownPage {
    /// What a version of a page said while it stood here, or nothing if this is no page that counts. `left` are the
    /// addresses that it had left by then, the first one first, each with its last version there.
    #[must_use]
    pub fn read(record: &Record, key: Key, left: Vec<(Key, Version)>) -> Option<Self> {
        if matches!(record.fact.status, Status::Wrong | Status::Superseded) {
            return None;
        }
        let id = record.id.clone()?;
        // One that cannot be read is still there, by its address.
        let (title, body, file, trashed) = match Artifact::read(&record.fact)? {
            Ok(Artifact { title, body, from_file, trashed, .. }) => (title, Some(body), from_file, trashed),
            Err(_) => (key.to_string(), None, None, false),
        };
        // A canvas page keeps its properties in the front matter of its body, as a page keeps them in its text.
        let text = match &body {
            Some(Body::Markdown(text)) => text.as_str(),
            Some(Body::Canvas(canvas)) => canvas.properties.as_str(),
            _ => "",
        };
        // Most pages show no whole, and reading the parts of one costs more than looking for the word.
        let parts = if text.contains("whole") { parts(text) } else { Vec::new() };
        let shows_a_whole = parts.iter().filter_map(|part| PagePart::of(&part.kind)).any(|part| part.whole);
        let names = |key: &Key| Names::new(key, &title, file.as_ref());
        let (now, before) = (names(&key), left.iter().map(|(key, _)| names(key)).collect());
        Some(Self {
            id,
            key,
            version: record.version,
            fields: fields(text),
            trashed,
            shows_a_whole,
            title,
            file,
            left,
            names: now,
            left_names: before,
        })
    }

    /// Whether everything that is worked out stays the same with the other one in its place.
    #[must_use]
    pub fn says_the_same(&self, other: &Self) -> bool {
        let where_it_was = |one: &Self| one.left.iter().map(|(key, _)| key.clone()).collect::<Vec<_>>();
        self.id == other.id
            && self.key == other.key
            && self.title == other.title
            && self.file == other.file
            && self.trashed == other.trashed
            && self.shows_a_whole == other.shows_a_whole
            && self.fields == other.fields
            && self.froms() == other.froms()
            && where_it_was(self) == where_it_was(other)
    }

    fn called(&self) -> BTreeSet<String> {
        std::iter::once(&self.names).chain(&self.left_names).flat_map(Names::index).collect()
    }

    /// From where the links on it are read: first from where these words were written, because someone can have written
    /// them before a move.
    fn froms(&self) -> Vec<Names> {
        let written_at = self.left.iter().position(|(_, last)| *last == self.version);
        let written = written_at.map(|at| &self.left_names[at]);
        written.into_iter().chain([&self.names]).chain(self.left_names.iter().rev()).cloned().collect()
    }
}

/// All pages and kinds of a space at one moment.
///
/// **Put in only what one reader may read, and tell what comes out to nobody else.** See [`worked_values`].
#[derive(Clone, Debug, Default)]
pub struct KnownPages {
    pages: BTreeMap<Key, Arc<KnownPage>>,
    trash: BTreeMap<Key, Arc<KnownPage>>,
    called: BTreeMap<String, BTreeSet<Key>>,
    /// What stands beside a place, by where it is kept.
    beside: BTreeMap<Key, Arc<Collection>>,
}

impl KnownPages {
    /// Puts a page where it stands.
    pub fn put(&mut self, page: Arc<KnownPage>) {
        if page.trashed {
            self.trash.insert(page.key.clone(), page);
            return;
        }
        for word in page.called() {
            self.called.entry(word).or_default().insert(page.key.clone());
        }
        self.pages.insert(page.key.clone(), page);
    }

    /// Takes a page away.
    pub fn take(&mut self, page: &KnownPage) {
        if page.trashed {
            self.trash.remove(&page.key);
            return;
        }
        for word in page.called() {
            if let Some(keys) = self.called.get_mut(&word) {
                keys.remove(&page.key);
            }
        }
        self.pages.remove(&page.key);
    }

    /// Puts what is kept at this key beside a place, or takes it away.
    pub fn put_beside(&mut self, at: Key, views: Option<Arc<Collection>>) {
        match views {
            Some(views) => drop(self.beside.insert(at, views)),
            None => drop(self.beside.remove(&at)),
        }
    }

    /// Where each page stands that has a kind, with where that kind stands. One that only shows others has none here.
    #[must_use]
    pub fn kinds(&self) -> BTreeMap<Key, Key> {
        self.each(&self.pages).into_iter().map(|(page, kind)| (page.key.clone(), kind)).collect()
    }

    /// The same for the pages in the trash, which had a kind before they went there.
    #[must_use]
    pub fn kinds_in_trash(&self) -> BTreeMap<Key, Key> {
        self.each(&self.trash).into_iter().map(|(page, kind)| (page.key.clone(), kind)).collect()
    }

    /// What the pages of this kind have, or those of a folder that describes its own.
    #[must_use]
    pub fn has(&self, kind: &Key) -> Vec<Property> {
        self.properties(kind, &standard())
    }

    /// Where a link on this page leads, if it leads to one page.
    #[must_use]
    pub fn leads(&self, page: &Key, word: &str) -> Option<Key> {
        self.led(self.pages.get(page)?, &first_link(word)?).cloned()
    }

    /// The worked-out values of each page of this kind, by the ids of its properties. See [`worked_values`].
    #[must_use]
    pub fn worked(&self, kind: &Key) -> BTreeMap<Key, BTreeMap<String, Worked>> {
        let standard = standard();
        let kinds: BTreeSet<&Key> = types(&self.pages).chain(standard.iter().map(|one| &one.key)).collect();
        let has: Vec<(&Key, Vec<Property>)> =
            kinds.into_iter().map(|key| (key, self.properties(key, &standard))).collect();
        let kinds: Vec<KindOf<'_>> =
            has.iter().map(|(key, has)| KindOf { key, called: "", properties: has, checks: &[] }).collect();
        let pages = self.each(&self.pages);
        let pages: Vec<KindPage<'_>> = pages
            .iter()
            .map(|(page, kind)| KindPage { key: &page.key, kind, fields: &page.fields })
            .collect();
        // To read a link costs more than to follow it, and many pages have the same.
        let read: RefCell<BTreeMap<String, Option<Link>>> = RefCell::default();
        let leads = |page: &Key, word: &str| {
            if !read.borrow().contains_key(word) {
                read.borrow_mut().insert(word.to_owned(), first_link(word));
            }
            self.led(self.pages.get(page)?, read.borrow().get(word)?.as_ref()?).cloned()
        };
        worked_values(kind, &kinds, &pages, &leads)
    }

    /// Each page of this kind with its fields. What is worked out stands in them as if somebody had written it, and
    /// what somebody wrote in its place does not count. See [`as_if_written`].
    #[must_use]
    pub fn of_kind(&self, kind: &Key) -> BTreeMap<FactId, (Arc<KnownPage>, Vec<Field>)> {
        let has = self.has(kind);
        let has: Vec<&Property> = has.iter().filter(|one| !one.removed && one.is_worked_out()).collect();
        let with = |(key, values): (Key, BTreeMap<String, Worked>)| {
            let page = self.pages.get(&key)?;
            let own = page.fields.iter().filter(|field| !has.iter().any(|one| one.has(&field.name)));
            let worked = has.iter().filter_map(|one| {
                Some(Field { name: one.field.clone(), held: values.get(&one.id)?.as_written()? })
            });
            Some((page.id.clone(), (Arc::clone(page), own.cloned().chain(worked).collect())))
        };
        self.worked(kind).into_iter().filter_map(with).collect()
    }

    /// This page and all that its properties lead to, also over others. A value of any of them can come from it.
    #[must_use]
    pub fn reached_from(&self, page: &Key) -> BTreeSet<FactId> {
        let (mut found, mut open) = (BTreeSet::new(), vec![page]);
        while let Some(page) = open.pop().and_then(|key| self.pages.get(key)) {
            if !found.insert(page.id.clone()) {
                continue;
            }
            let words = page.fields.iter().flat_map(|field| match &field.held {
                FieldValue::One(word) => std::slice::from_ref(word),
                FieldValue::Many(words) => words,
                FieldValue::Nothing | FieldValue::AsIs(_) => &[],
            });
            open.extend(words.filter_map(|word| self.led(page, &first_link(word)?)));
        }
        found
    }

    fn led(&self, page: &KnownPage, link: &Link) -> Option<&Key> {
        page.froms().iter().find_map(|from| {
            let keys: BTreeSet<&Key> =
                link.wanted(from).iter().filter_map(|name| self.called.get(name)).flatten().collect();
            let mut found: Vec<(&Key, &Names)> = Vec::new();
            for page in keys.into_iter().filter_map(|key| self.pages.get(key)) {
                let names = std::iter::once(&page.names).chain(&page.left_names);
                found.extend(names.map(|names| (&page.key, names)));
            }
            match link.leads(from, &found) {
                Leads::Nowhere => None,
                Leads::To(key) => Some(Some(key)),
                _ => Some(None),
            }
        })?
    }

    /// Each of these pages that has a kind, with the address of that kind.
    fn each<'a>(&self, pages: &'a BTreeMap<Key, Arc<KnownPage>>) -> Vec<(&'a KnownPage, Key)> {
        let known: RefCell<BTreeMap<Key, Means>> = RefCell::default();
        let means = |key: &Key| {
            if let Some(means) = known.borrow().get(key) {
                return means.clone();
            }
            let means = self.means(key);
            known.borrow_mut().insert(key.clone(), means.clone());
            means
        };
        let gives = |(at, one): (&Key, &Arc<Collection>)| {
            Some((place_of_views(at), Gives::read(one.gives.as_ref()?, |to| self.meant(to))))
        };
        let folders: BTreeMap<Option<Key>, Gives> = self.beside.iter().filter_map(gives).collect();
        let ground = Ground { folders: Cow::Owned(folders), gates: BTreeSet::new(), means: &means };
        let of = pages.values().filter(|page| !page.shows_a_whole).filter_map(|page| {
            if let Some(kind) = kind_by_place(&page.key) {
                return Some((&**page, kind));
            }
            let word = page.fields.iter().find(|field| field.name == TYPE_WORD).map(|field| &field.held);
            Some((&**page, type_of(&page.key, word, &ground).is()?.at.clone()))
        });
        of.collect()
    }

    /// What a kind has, with the addresses of now for the kinds that it names.
    fn properties(&self, kind: &Key, standard: &[Standard]) -> Vec<Property> {
        let stored =
            self.beside.get(&views_of(Some(kind))).map(|one| &one.properties[..]).unwrap_or_default();
        let comes_along = standard.iter().find(|one| one.key == *kind);
        let mut all = comes_along.map_or_else(|| stored.to_vec(), |one| with_standard(one, stored));
        for property in &mut all {
            let from = property.from.as_mut().map(|from| &mut from.kind);
            for to in property.to.iter_mut().chain(from) {
                if let Means::Type(of) = self.meant(to) {
                    to.key = of.at;
                }
            }
        }
        all
    }

    fn meant(&self, to: &Pointer) -> Means {
        let by_id = |id: &FactId| self.kind_that(|page| page.id == *id);
        Means::of(to, &by_id, &|key| self.means(key))
    }

    /// What the address of a kind means: the one there, or the one that left it.
    fn means(&self, key: &Key) -> Means {
        if is_standard(key) {
            let id = self.pages.get(key).map(|page| page.id.clone());
            return Means::Type(Type { at: key.clone(), id });
        }
        match self.kind_that(|page| page.key == *key) {
            Means::Nobody => self.kind_that(|page| page.left.iter().any(|(left, _)| left == key)),
            here => here,
        }
    }

    fn kind_that(&self, is_it: impl Fn(&KnownPage) -> bool) -> Means {
        let find = |pages: &BTreeMap<Key, Arc<KnownPage>>| {
            let page = types(pages).map(|key| &pages[key]).find(|page| is_it(page))?;
            Some(Type { at: page.key.clone(), id: Some(page.id.clone()) })
        };
        let here = find(&self.pages).map(Means::Type);
        here.or_else(|| find(&self.trash).map(Means::Trashed)).unwrap_or(Means::Nobody)
    }
}

/// The properties of a kind for the fields that [`KnownPages::of_kind`] gives: none is worked out any more.
#[must_use]
pub fn as_if_written(properties: &[Property]) -> Vec<Property> {
    properties.iter().map(|one| Property { formula: None, from: None, ..one.clone() }).collect()
}

fn first_link(word: &str) -> Option<Link> {
    links(word).pop_first().map(|(_, link)| link)
}

/// The kinds among these pages.
fn types(pages: &BTreeMap<Key, Arc<KnownPage>>) -> impl Iterator<Item = &Key> {
    const TYPES: &str = "types/";
    let from = pages.keys().skip_while(|key| key.as_str() < TYPES);
    from.take_while(|key| key.as_str().starts_with(TYPES)).filter(|key| is_type(key))
}
