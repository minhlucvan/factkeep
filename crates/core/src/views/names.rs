//! The words of a view and the properties that they meant when it was stored.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Given, Show, ViewAsk, ViewFile, ViewNames};

use super::limits::limits;
use super::slots::{Piece, Slot, pieces};
use super::source::{Source, kind, place, source};
use super::{Place, Respelled, ViewFault, ViewStep, ViewWorld};
use crate::plain::short;

/// Which property each word of the view means now. Keep it beside the file. A view that has too much has none, because
/// nobody can store it.
#[must_use]
pub fn view_names(view: &ViewFile, world: &ViewWorld<'_>) -> ViewNames {
    let mut names = ViewNames::default();
    if !limits(view).is_empty() {
        return names;
    }
    let mut note = |source: &Source<'_>, word: &str, _: &Place, _: bool| {
        let named = source.find(word).ok()?.named?;
        let of = if source.is_place { &mut names.places } else { &mut names.kinds };
        of.entry(source.word()?.into()).or_default().insert(word.into(), named);
        None
    };
    Walk { world, on: &mut note, changed: Vec::new() }.view(&mut view.clone());
    names
}

/// The view with the words of now for the properties that it meant when it was stored.
#[must_use]
pub fn with_view_names(view: &ViewFile, names: &ViewNames, world: &ViewWorld<'_>) -> Respelled {
    let mut view = view.clone();
    let mut faults = limits(&view);
    if !faults.is_empty() {
        return Respelled { view, faults, ..Respelled::default() };
    }
    let mut misses = BTreeSet::new();
    let mut respell = |source: &Source<'_>, word: &str, at: &Place, in_braces: bool| {
        let of = if source.is_place { &names.places } else { &names.kinds };
        let named = of.get(source.word()?)?.get(word)?;
        match source.respell(word, named, in_braces) {
            Ok(word) => Some(word),
            Err(why) => {
                misses.insert(why.for_people());
                faults.push(ViewFault { at: at.0.clone(), says: why.for_the_file() });
                None
            }
        }
    };
    let mut walk = Walk { world, on: &mut respell, changed: Vec::new() };
    walk.view(&mut view);
    let changed = walk.changed;
    Respelled { view, changed, faults, misses }
}

/// What a view reads from one place, for whoever says yes to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewReads {
    /// Where from, such as `all Seed pages`.
    pub from: String,
    /// What people call the kind or the place, such as `Seed`.
    pub called: String,
    /// The properties by the words of now, also those that stand only in a condition or in the order. What every page has
    /// is not named.
    pub properties: BTreeSet<String>,
}

/// All that a view asks for. What another view reads that stands in it is not in here, because that one has a yes of its
/// own.
#[must_use]
pub fn view_reads(view: &ViewFile, world: &ViewWorld<'_>) -> Vec<ViewReads> {
    let mut all: BTreeMap<String, ViewReads> = BTreeMap::new();
    let mut add = |from: String, called: &str, properties: BTreeSet<String>| {
        let new = || ViewReads { from: from.clone(), called: called.to_owned(), properties: BTreeSet::new() };
        all.entry(from.clone()).or_insert_with(new).properties.extend(properties);
    };
    for (name, read) in &view.read {
        let (Some(from), Some(place)) = (source(view, name, world), read_from(view, name, world)) else {
            continue;
        };
        let asked = read.only.iter().flat_map(|ask| std::iter::once(ask).chain(&ask.any));
        let asked = asked.filter_map(|ask| ask.property.as_ref());
        let words = read.fields.iter().chain(asked).chain(read.sort.iter().map(|sort| &sort.property));
        let meant = words.filter_map(|word| from.find(word).ok()).filter(|meaning| !meaning.is_fixed());
        add(place, from.called(), meant.map(|meaning| meaning.property.called().to_owned()).collect());
    }
    let mut on_the_page = |source: &Source<'_>, word: &str, _: &Place, in_braces: bool| {
        if let Some(meaning) = source.find(word).ok().filter(|meaning| in_braces && !meaning.is_fixed()) {
            let called = BTreeSet::from([meaning.property.called().to_owned()]);
            add(format!("the {} page on which it stands", source.called()), source.called(), called);
        }
        None
    };
    Walk { world, on: &mut on_the_page, changed: Vec::new() }.view(&mut view.clone());
    all.into_values().collect()
}

/// Where the rows of a read come from in the end, in words for people.
fn read_from(view: &ViewFile, name: &str, world: &ViewWorld<'_>) -> Option<String> {
    let mut read = view.read.get(name)?;
    let mut is_over = read.over.is_some();
    // More steps than there are reads would be a circle.
    for _ in 0..view.read.len() {
        let Some(other) = &read.read else { break };
        read = view.read.get(other)?;
        is_over |= read.over.is_some();
    }
    let below = read.below.as_deref().map(place).filter(|place| !place.is_empty());
    let below = below.map(|place| format!(" below `{}`", short(place))).unwrap_or_default();
    let what = match (&read.kind, read.from) {
        (Some(word), _) => format!("all {} pages", short(kind(word, world)?.called)),
        (None, Some(from)) => format!("all {}", from.word()),
        (None, None) => "all pages".to_owned(),
    };
    let then = if is_over { ", also as they were before" } else { "" };
    Some(format!("{what}{below}{then}"))
}

/// Another word for one of a source, at a place, and whether it stands in braces.
type On<'a> = dyn FnMut(&Source<'_>, &str, &Place, bool) -> Option<String> + 'a;

/// Goes to each word of a view that names a property which somebody described. `on` may give another word for it.
struct Walk<'a, 'w> {
    world: &'a ViewWorld<'w>,
    on: &'a mut On<'a>,
    changed: Vec<(Vec<ViewStep>, String)>,
}

impl<'w> Walk<'_, 'w> {
    fn view(&mut self, view: &mut ViewFile) {
        let before = view.clone();
        let sources: BTreeMap<&str, Source<'w>> = before
            .read
            .keys()
            .filter_map(|name| Some((name.as_str(), source(&before, name, self.world)?)))
            .collect();
        let own = |name: &str| sources.get(name);
        let this = before.stands_on().and_then(|word| kind(word, self.world));
        let this = this.map(|this| Source::of_kind(this, self.world));
        let this = this.as_ref();
        let top = Place::default();
        for (name, setting) in &mut view.can_set {
            self.given(this, setting.start.as_mut(), &top.word("can_set").word(name).word("start"));
        }
        for (name, read) in &mut view.read {
            let (from, at) = (own(name), top.word("read").word(name));
            self.asks(from, this, &mut read.only, &at.word("only"));
            if let Some(sort) = &mut read.sort {
                self.word(from, &mut sort.property, &at.word("sort").word("property"));
            }
            self.words(from, &mut read.fields, &at.word("fields"));
        }
        for (name, work) in &mut view.work {
            let (from, at) = (own(&work.of), top.word("work").word(name));
            for (word, place) in [(&mut work.field, "field"), (&mut work.by, "by")] {
                if let Some(word) = word {
                    self.word(from, word, &at.word(place));
                }
            }
        }
        for (number, show) in view.show.iter_mut().enumerate() {
            self.show(&sources, this, show, &top.word("show").at(number));
        }
    }

    fn show(
        &mut self,
        sources: &BTreeMap<&str, Source<'w>>,
        this: Option<&Source<'w>>,
        show: &mut Show,
        at: &Place,
    ) {
        for (text, place) in
            [(&mut show.label, "label"), (&mut show.value, "value"), (&mut show.text, "text")]
        {
            if let Some(text) = text {
                self.text(this, text, &at.word(place));
            }
        }
        self.given(this, show.of.as_mut(), &at.word("of"));
        self.given(this, show.mark.as_mut(), &at.word("mark"));
        for (name, given) in &mut show.set {
            self.given(this, Some(given), &at.word("set").word(name));
        }
        let from = show.rows.as_deref().and_then(|name| sources.get(name));
        self.words(from, &mut show.fields, &at.word("fields"));
        if let Some(by) = &mut show.by {
            self.word(from, by, &at.word("by"));
        }
        for (number, show) in show.inner.iter_mut().enumerate() {
            self.show(sources, this, show, &at.word("in").at(number));
        }
    }

    fn asks(
        &mut self,
        from: Option<&Source<'w>>,
        this: Option<&Source<'w>>,
        asks: &mut [ViewAsk],
        at: &Place,
    ) {
        for (number, ask) in asks.iter_mut().enumerate() {
            let at = at.at(number);
            if let Some(property) = &mut ask.property {
                self.word(from, property, &at.word("property"));
            }
            self.given(this, ask.value.as_mut(), &at.word("value"));
            self.asks(from, this, &mut ask.any, &at.word("any"));
        }
    }

    fn words(&mut self, from: Option<&Source<'w>>, words: &mut [String], at: &Place) {
        for (number, word) in words.iter_mut().enumerate() {
            self.word(from, word, &at.at(number));
        }
    }

    fn word(&mut self, from: Option<&Source<'w>>, word: &mut String, at: &Place) {
        let Some(from) = from else { return };
        if let Some(new) = (self.on)(from, word, at, false).filter(|new| new != word) {
            self.changed.push((at.0.clone(), new.clone()));
            *word = new;
        }
    }

    fn given(&mut self, this: Option<&Source<'w>>, given: Option<&mut Given>, at: &Place) {
        if let Some(Given::Words(text)) = given {
            self.text(this, text, at);
        }
    }

    /// Changes the words of the open page in a text, and nothing else in it.
    fn text(&mut self, this: Option<&Source<'w>>, text: &mut String, at: &Place) {
        let Some(this) = this else { return };
        let mut written = String::new();
        for piece in pieces(text).unwrap_or_default() {
            let new = match &piece {
                Piece::Slot(Slot::OfThis(word), _) => (self.on)(this, word, at, true),
                _ => None,
            };
            match (piece, new) {
                (Piece::Slot(Slot::OfThis(word), _), Some(new)) if new != word => {
                    written.push_str(&format!("{{this.{new}}}"));
                }
                (Piece::Words(as_is) | Piece::Slot(_, as_is), _) => written.push_str(as_is),
            }
        }
        if written.is_empty() || written == *text {
            return;
        }
        self.changed.push((at.0.clone(), written.clone()));
        *text = written;
    }
}
