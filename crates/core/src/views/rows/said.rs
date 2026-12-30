//! What stands in the words of a view for one reader, and what the columns of its reads are.

use std::collections::BTreeMap;

use factkeep_contract::{FieldKind, Given, Property, Show, ViewFile, WorkHow};

use super::{Reading, ViewCell, ViewLack, ViewLand, ViewReader, Wanted};
use crate::views::ViewWorld;
use crate::views::check::as_property;
use crate::views::results::{ViewGives, ViewResult};
use crate::views::slots::{Piece, Slot, pieces, plain};
use crate::views::source::{Source, TITLE, kind, source};

/// A part of the words of a view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewPiece {
    /// Words of whoever wrote the view.
    Words(String),
    /// What stood in braces. It can come from a page, so whoever shows it shows it as words and nothing else.
    Value(Box<ViewValue>),
}

/// One value that a view knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewValue {
    /// The value, or why there is none.
    pub cell: ViewCell,
    /// What it is a value of, with its unit.
    pub property: Property,
    /// What the view worked out, by its name, if it is that.
    pub work: Option<String>,
    /// Why nobody works it out of these rows, in a sentence.
    pub why: Option<String>,
}

/// The columns of a read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewColumns {
    /// What people call one of its rows, such as `Seed`.
    pub called: String,
    /// What each cell of a row is, in the order of `fields`, by the words that people read.
    pub fields: Vec<Property>,
}

/// The columns of each read, by its name.
///
/// # Errors
///
/// In a sentence for people, if the view names something that is not there.
pub fn view_columns(view: &ViewFile, world: &ViewWorld<'_>) -> Result<BTreeMap<String, ViewColumns>, String> {
    let mut all = BTreeMap::new();
    for (name, read) in &view.read {
        let of = source(view, name, world)
            .ok_or_else(|| format!("nobody knows where the rows of {name} come from"))?;
        // A place without a name of its own gives pages of any sort.
        let called = if of.word().is_some() && !of.is_place { of.called().to_owned() } else { "Name".into() };
        let property = |word: &String| {
            let meaning = of.find(word)?;
            let own = if meaning.property.field == TITLE { called.clone() } else { in_words(word) };
            let name = if meaning.is_fixed() && meaning.through.is_none() {
                own
            } else {
                word_of(&meaning.property)
            };
            Ok(Property { name: Some(name), ..meaning.property })
        };
        let fields = read.fields.iter().map(property).collect::<Result<_, String>>()?;
        all.insert(name.clone(), ViewColumns { called, fields });
    }
    Ok(all)
}

fn word_of(property: &Property) -> String {
    property.called().to_owned()
}

/// What every page has, as people say it: `page.changed_by` is "Changed by".
fn in_words(word: &str) -> String {
    let word = word.strip_prefix("page.").unwrap_or(word).replace('_', " ");
    let mut signs = word.chars();
    signs.next().map(|first| first.to_uppercase().chain(signs).collect()).unwrap_or_default()
}

/// Each text of a view with its values for this reader, by the text as it stands in the file.
///
/// # Errors
///
/// In a sentence for people, if a text cannot be filled in here.
pub fn view_said(
    view: &ViewFile,
    world: &ViewWorld<'_>,
    land: &ViewLand<'_>,
    reader: &ViewReader<'_>,
    results: &BTreeMap<String, ViewResult>,
) -> Result<BTreeMap<String, Vec<ViewPiece>>, String> {
    let reading = Reading::new(view, world, land, reader)?;
    let mut texts = Vec::new();
    texts_of(&view.show, &mut texts);
    texts.extend(view.can_set.values().filter_map(|setting| setting.start.as_ref()).map(Given::to_string));
    let mut all = BTreeMap::new();
    for text in texts {
        if let std::collections::btree_map::Entry::Vacant(entry) = all.entry(text) {
            let said = reading.said(entry.key(), results)?;
            entry.insert(said);
        }
    }
    Ok(all)
}

fn texts_of(shows: &[Show], found: &mut Vec<String>) {
    for show in shows {
        found.extend([&show.label, &show.value, &show.text].into_iter().flatten().cloned());
        let given = [&show.of, &show.mark].into_iter().flatten().chain(show.set.values());
        found.extend(given.map(Given::to_string));
        texts_of(&show.inner, found);
    }
}

impl Reading<'_> {
    fn said(&self, text: &str, results: &BTreeMap<String, ViewResult>) -> Result<Vec<ViewPiece>, String> {
        let piece = |piece: Piece<'_>| {
            Ok(match piece {
                Piece::Words(words) => ViewPiece::Words(plain(words)),
                Piece::Slot(slot, written) => {
                    ViewPiece::Value(Box::new(self.known(&slot, written, results)?))
                }
            })
        };
        pieces(text)?.into_iter().map(piece).collect()
    }

    /// What this is for this reader, with what it is a value of.
    fn known(
        &self,
        slot: &Slot,
        written: &str,
        results: &BTreeMap<String, ViewResult>,
    ) -> Result<ViewValue, String> {
        let of = |cell, property| ViewValue { cell, property, work: None, why: None };
        let is = |kind| Property { kind: Some(kind), ..Property::default() };
        if let Slot::Name(name) = slot
            && let Some(result) = results.get(name)
        {
            return self.worked(name, result);
        }
        if let Slot::OfThis(word) = slot {
            let on = self.view.stands_on().and_then(|word| kind(word, self.world));
            let on = on.ok_or("nobody knows on which kind of page the view stands")?;
            let meaning = Source::of_kind(on, self.world).find(word)?;
            let cell = self.cell(self.this()?, &meaning);
            return Ok(of(cell, meaning.property));
        }
        let property = match slot {
            Slot::This => is(FieldKind::Page),
            Slot::Me => is(FieldKind::Who),
            Slot::Name(name) => {
                self.view.can_set.get(name).map_or_else(Property::default, |one| as_property(name, one))
            }
            _ => is(FieldKind::Date),
        };
        let cell = match self.value(&Given::Words(written.to_owned()), 0, self.reader.today)? {
            Some(Wanted::Words(Some(words)) | Wanted::Partly(words, _)) => ViewCell::Held(vec![words]),
            Some(Wanted::Lacks(_, lack)) => ViewCell::Lacks(lack),
            Some(Wanted::Words(None)) | None => ViewCell::Lacks(ViewLack::Empty),
        };
        Ok(of(cell, property))
    }

    /// One value that the view worked out.
    fn worked(&self, name: &str, result: &ViewResult) -> Result<ViewValue, String> {
        let work = self.view.work.get(name).ok_or("the view does not work this out")?;
        let field = work.field.as_ref().map(|field| self.source(&work.of)?.find(field)).transpose()?;
        let called = field.as_ref().map(|field| field.property.called().to_owned());
        // The least of days is a day. Everything else is a number.
        let kind = match work.how {
            WorkHow::Smallest | WorkHow::Largest => field.and_then(|field| field.property.kind),
            _ => Some(FieldKind::Number),
        };
        let unit = result.unit.clone();
        let property =
            Property { id: name.into(), field: name.into(), name: called, kind, unit, ..Property::default() };
        let (cell, why) = match &result.gives {
            Ok(ViewGives::One(added)) => (ViewCell::WorkedOut(added.worked.clone()), None),
            Ok(ViewGives::Groups { .. }) => (
                ViewCell::Lacks(ViewLack::Unclear),
                Some("this is one value for each group, and not one".into()),
            ),
            Err(says) => (ViewCell::Lacks(ViewLack::Unclear), Some(says.clone())),
        };
        Ok(ViewValue { cell, property, work: Some(name.to_owned()), why })
    }
}
