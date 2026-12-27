//! How the pages look that a list or the editor shows: the sign, the colour and the cover that somebody chose.
//!
//! Whether `icon`, `color` and `cover` say that depends on the collections above a page, so these are read for all pages of
//! an answer at once.

use std::collections::{BTreeMap, BTreeSet};

use axum::http::StatusCode;
use factkeep_contract::{At, Body, Collection, Face, Key, Version, views_of};
use factkeep_review::{Field, face, face_words, fields, with_face};
use serde_json::json;

use crate::caller::Caller;
use crate::collection::newest;
use crate::editor::{TRIES, gone, is_page, page, stands, write};
use crate::index::Line;
use crate::listing::PageLine;
use crate::properties::kept_above;
use crate::refused::Refused;
use crate::routes::may_write;

/// The collections above some pages. One that cannot be read says nothing here.
pub(crate) struct Collections(BTreeMap<Key, (Version, Collection)>);

impl Collections {
    fn read(caller: &Caller, places: BTreeSet<Key>) -> Result<Self, Refused> {
        if places.is_empty() {
            return Ok(Self(BTreeMap::new()));
        }
        let places: Vec<Key> = places.into_iter().collect();
        let found = caller.store().read(&places, At::Latest)?;
        let read = places.into_iter().zip(found).filter_map(|(place, record)| {
            let record = record?;
            Some((place, (record.version, Collection::read(&record.fact)?.ok()?)))
        });
        Ok(Self(read.collect()))
    }

    /// Those above each page that could have a look. Most have none of its words, and need nothing.
    pub(crate) fn above<'a>(
        caller: &Caller,
        pages: impl IntoIterator<Item = (&'a Key, &'a Line)>,
    ) -> Result<Self, Refused> {
        let is_word = |field: &Field| [Face::ICON, Face::COLOR, Face::COVER].contains(&&*field.name);
        let mut places = BTreeSet::new();
        for (key, _) in pages.into_iter().filter(|(_, line)| line.fields.iter().any(is_word)) {
            places.extend(kept_above(key)?);
        }
        Self::read(caller, places)
    }

    /// Those above one page.
    pub(crate) fn of(caller: &Caller, page: &Key) -> Result<Self, Refused> {
        Self::read(caller, kept_above(page)?.into_iter().collect())
    }

    /// The one of this place, and those above it: all that count for the pages directly below it.
    pub(crate) fn from(caller: &Caller, place: Option<&Key>) -> Result<Self, Refused> {
        let above = place.map(kept_above).transpose()?.unwrap_or_default();
        Self::read(caller, above.into_iter().chain([views_of(place)]).collect())
    }

    /// Whether one of them takes this word as a property.
    pub(crate) fn takes(&self, word: &str) -> bool {
        self.0.values().any(|(_, one)| one.takes(word))
    }

    /// The look of a page, and which of its fields say only that.
    pub(crate) fn apart(&self, page: &Key, own: &[Field]) -> (Face, BTreeSet<&'static str>) {
        let above = kept_above(page).unwrap_or_default();
        let is_taken =
            |word: &str| above.iter().filter_map(|place| self.0.get(place)).any(|(_, one)| one.takes(word));
        (face(own, &is_taken), face_words(own, &is_taken))
    }

    pub(crate) fn look(&self, page: &Key, line: &Line) -> Face {
        self.apart(page, &line.fields).0
    }

    /// A page as a list says it.
    pub(crate) fn line(&self, page: &Key, line: &Line) -> PageLine {
        line.told(self.look(page, line))
    }

    /// The order that people gave the pages below this place.
    pub(crate) fn order(&self, place: Option<&Key>) -> &[String] {
        self.0.get(&views_of(place)).map_or(&[], |(_, one)| &one.pages)
    }

    /// The version that has this order, if there is one.
    pub(crate) fn order_version(&self, place: Option<&Key>) -> Option<Version> {
        self.0.get(&views_of(place)).filter(|(_, one)| !one.pages.is_empty()).map(|(version, _)| *version)
    }
}

/// Gives a page another look. Every other byte of it stays.
pub(crate) fn put(caller: &Caller, key: &Key, was: &Face, now: &Face) -> Result<Version, Refused> {
    may_write(&caller.who)?;
    is_page(key)?;
    for _ in 0..TRIES {
        let record = newest(caller, key)?.ok_or_else(|| gone(key))?;
        let (mut artifact, text) = page(&record)?;
        stands(key, &artifact)?;
        let above = Collections::of(caller, key)?;
        let held = above.apart(key, &fields(&text)).0;
        if held == *now {
            return Ok(record.version);
        }
        let new = with_face(&text, now, &|word| above.takes(word));
        let new = new.map_err(|problem| Refused::invalid(problem.to_string()))?;
        if held != *was {
            let message =
                "someone else gave this page another look while you did: look at theirs, and choose again";
            return Err(Refused::with(StatusCode::CONFLICT, "both", message, json!({"now": held})));
        }
        artifact.body = Body::Markdown(new);
        if let Some(version) = write(caller, key, Some(record.version), &artifact)? {
            return Ok(version);
        }
    }
    Err(Refused::busy("many people change this page at this moment: try it again"))
}
