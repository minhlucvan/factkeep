//! The words of a view and the properties that they meant when it was stored.

use factkeep_contract::{Given, Show, ViewAsk, ViewFile, ViewNames};

use super::slots::{Piece, Slot, pieces};
use super::source::{find, kind, source, taken_off, word_of};
use super::{Place, Respelled, ViewFault, ViewSource, ViewWorld};

/// Which property each word of the view means now. Keep it beside the file.
#[must_use]
pub fn view_names(view: &ViewFile, world: &ViewWorld<'_>) -> ViewNames {
    let mut names = ViewNames::default();
    let mut note = |source: &ViewSource<'_>, word: &str, _: &Place| {
        if let Some(Ok(property)) = find(source, word) {
            names.0.entry(source.word.into()).or_default().insert(word.into(), property.id.clone());
        }
        None
    };
    Walk { world, on: &mut note, changed: Vec::new() }.view(&mut view.clone());
    names
}

/// The view with the words of now for the properties that it meant when it was stored.
#[must_use]
pub fn with_view_names(view: &ViewFile, names: &ViewNames, world: &ViewWorld<'_>) -> Respelled {
    let mut view = view.clone();
    let mut faults = Vec::new();
    let mut respell = |source: &ViewSource<'_>, word: &str, at: &Place| {
        let id = names.0.get(source.word)?.get(word)?;
        let property = source.properties.iter().find(|one| one.id == *id);
        match property.filter(|one| !one.removed) {
            Some(property) => Some(word_of(property, source).to_owned()),
            None => {
                let called = property.map_or(word, |one| one.called());
                faults.push(ViewFault { at: at.0.clone(), says: taken_off(called, source) });
                None
            }
        }
    };
    let mut walk = Walk { world, on: &mut respell, changed: Vec::new() };
    walk.view(&mut view);
    let changed = walk.changed;
    Respelled { view, changed, faults }
}

/// Goes to each word of a view that names a property which somebody described. `on` may give another word for it.
struct Walk<'a, 'w> {
    world: &'a ViewWorld<'w>,
    on: &'a mut dyn FnMut(&ViewSource<'_>, &str, &Place) -> Option<String>,
    changed: Vec<(Vec<super::ViewStep>, String)>,
}

impl<'w> Walk<'_, 'w> {
    fn view(&mut self, view: &mut ViewFile) {
        let before = view.clone();
        let of_read = |name: &str| source(&before, name, self.world).and_then(|source| source.own);
        let reads: Vec<(String, Option<ViewSource<'w>>)> =
            before.read.keys().map(|name| (name.clone(), of_read(name))).collect();
        let own = |name: &str| reads.iter().find(|(read, _)| read == name).and_then(|(_, own)| *own);
        let this = before.top_of.as_deref().and_then(|word| kind(word, self.world));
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
            self.show(&own, this, show, &top.word("show").at(number));
        }
    }

    fn show(
        &mut self,
        own: &dyn Fn(&str) -> Option<ViewSource<'w>>,
        this: Option<ViewSource<'w>>,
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
        let from = show.rows.as_deref().and_then(own);
        self.words(from, &mut show.fields, &at.word("fields"));
        if let Some(by) = &mut show.by {
            self.word(from, by, &at.word("by"));
        }
        for (number, show) in show.inner.iter_mut().enumerate() {
            self.show(own, this, show, &at.word("in").at(number));
        }
    }

    fn asks(
        &mut self,
        from: Option<ViewSource<'w>>,
        this: Option<ViewSource<'w>>,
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

    fn words(&mut self, from: Option<ViewSource<'w>>, words: &mut [String], at: &Place) {
        for (number, word) in words.iter_mut().enumerate() {
            self.word(from, word, &at.at(number));
        }
    }

    fn word(&mut self, from: Option<ViewSource<'w>>, word: &mut String, at: &Place) {
        let Some(from) = from.filter(|_| !is_fixed(word)) else { return };
        if let Some(new) = (self.on)(&from, word, at).filter(|new| new != word) {
            self.changed.push((at.0.clone(), new.clone()));
            *word = new;
        }
    }

    fn given(&mut self, this: Option<ViewSource<'w>>, given: Option<&mut Given>, at: &Place) {
        if let Some(Given::Words(text)) = given {
            self.text(this, text, at);
        }
    }

    /// Changes the words of the open page in a text, and nothing else in it.
    fn text(&mut self, this: Option<ViewSource<'w>>, text: &mut String, at: &Place) {
        let Some(this) = this else { return };
        let mut written = String::new();
        for piece in pieces(text).unwrap_or_default() {
            let new = match &piece {
                Piece::Slot(Slot::OfThis(word), _) if !is_fixed(word) => (self.on)(&this, word, at),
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

/// Whether every row has this, so that nobody can call it something else.
fn is_fixed(word: &str) -> bool {
    word == super::source::TITLE || word.starts_with("page.")
}
