//! How the pages look that a list or the editor shows: the sign, the colour and the cover that somebody chose.
//!
//! Whether `icon`, `color` and `cover` say that depends on the collections above a page, so these are read for all pages of
//! an answer at once.

use std::collections::{BTreeMap, BTreeSet};

use axum::http::StatusCode;
use factkeep_contract::{Artifact, At, Body, Collection, Face, Frame, Key, Version, views_of};
use factkeep_review::{
    Field, FieldValue, Leads, face, face_words, fields, is_picture, links, with_face, with_field,
};
use serde_json::json;

use crate::caller::Caller;
use crate::collection::newest;
use crate::editor::{TRIES, stands, write};
use crate::index::Line;
use crate::listing::{PageLine, if_known};
use crate::properties::{Kept, kept, kept_above, only_a_person, store};
use crate::refused::Refused;
use crate::routes::may_write;
use crate::today::{may_change, not_begun, stands_now};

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

/// The look of one page as a person sees it who opens it, and which of its fields say only that. An image of the space
/// can stand above it.
pub(crate) fn look_of(
    caller: &Caller,
    above: &Collections,
    key: &Key,
    own: &[Field],
) -> Result<(Face, BTreeSet<&'static str>), Refused> {
    let (mut look, mut words) = above.apart(key, own);
    if look.cover.is_none() && !above.takes(Face::COVER) {
        look.picture = picture(caller, key, own)?;
        if look.picture.is_some() {
            words.insert(Face::COVER);
        }
    }
    Ok((look, words))
}

/// The image that the field `cover` leads to. What this person may not see, what is in the trash and what is no image
/// says nothing, and the field stays a property like all others.
fn picture(caller: &Caller, key: &Key, own: &[Field]) -> Result<Option<Key>, Refused> {
    let mut all = own.iter().filter(|field| field.name == Face::COVER);
    let (Some(Field { held: FieldValue::One(word), .. }), None) = (all.next(), all.next()) else {
        return Ok(None);
    };
    let word = word.trim();
    let mut found = links(word);
    if !(word.starts_with("[[") && word.ends_with("]]") && found.len() == 1) {
        return Ok(None);
    }
    let (Some((_, link)), Some(known)) = (found.pop_first(), if_known(caller)) else { return Ok(None) };
    let froms = known.pages.get(key).map(|line| line.froms()).unwrap_or_default();
    let Leads::To(to) = known.leads(&link, &froms) else { return Ok(None) };
    Ok(is_image(caller, to)?.then(|| to.clone()))
}

/// Whether an image stands there that this person may see. A drawing of SVG is a program, and is none.
fn is_image(caller: &Caller, key: &Key) -> Result<bool, Refused> {
    if !caller.may_see(key) {
        return Ok(false);
    }
    let found = caller.store().read(std::slice::from_ref(key), At::Latest)?.pop().flatten();
    let Some(Ok(image)) = found.as_ref().and_then(|record| Artifact::read(&record.fact)) else {
        return Ok(false);
    };
    Ok(!image.trashed && matches!(&image.body, Body::File(file) if is_picture(file)))
}

/// Whether this is the key of an agent, and not of something below it.
pub(crate) fn is_an_agent(key: &Key) -> bool {
    key.as_str().strip_prefix("agents/").is_some_and(|name| !name.contains('/'))
}

/// Gives a page another look. Every other byte of it stays.
pub(crate) fn put(caller: &Caller, key: &Key, was: &Face, now: &Face) -> Result<Version, Refused> {
    may_write(&caller.who)?;
    if is_an_agent(key) {
        return put_beside(caller, key, was, now);
    }
    may_change(caller, key)?;
    for _ in 0..TRIES {
        let (saw, mut artifact, text) = stands_now(caller, key)?;
        stands(key, &artifact)?;
        let above = Collections::of(caller, key)?;
        let held = look_of(caller, &above, key, &fields(&text))?.0;
        if held == *now {
            return saw.ok_or_else(not_begun);
        }
        is_seen(caller, &held, now)?;
        // An image that stands there now is no property, so its word is free.
        let free = match &held.picture {
            Some(_) => with_field(&text, Face::COVER, &FieldValue::Nothing)
                .map_err(|problem| Refused::invalid(problem.to_string()))?,
            None => text,
        };
        let new = with_face(&free, now, &|word| above.takes(word));
        let new = new.map_err(|problem| Refused::invalid(problem.to_string()))?;
        if held != *was {
            return Err(both(&held));
        }
        artifact.body = Body::Markdown(new);
        if let Some(version) = write(caller, key, saw, &artifact)? {
            return Ok(version);
        }
    }
    Err(Refused::busy("many people change this page at this moment: try it again"))
}

fn both(held: &Face) -> Refused {
    let message = "someone else gave this page another look while you did: look at theirs, and choose again";
    Refused::with(StatusCode::CONFLICT, "both", message, json!({"now": held}))
}

/// Refuses an image that this person cannot see, if it is not the one that stands there.
fn is_seen(caller: &Caller, held: &Face, now: &Face) -> Result<(), Refused> {
    match now.picture.as_ref().filter(|image| held.picture.as_ref() != Some(image)) {
        // Whoever may not see it must not learn that it is there.
        Some(image) if !is_image(caller, image)? => Err(Refused::invalid(format!(
            "`{image}` is no image that you can see: send a PNG, JPEG, GIF or WebP to this space first"
        ))),
        _ => Ok(()),
    }
}

/// Gives an agent another look. It stands beside its folder, because each change of the folder waits for a yes.
fn put_beside(caller: &Caller, agent: &Key, was: &Face, now: &Face) -> Result<Version, Refused> {
    only_a_person(caller)?;
    let record =
        newest(caller, agent)?.ok_or_else(|| Refused::not_found("there is no agent with this name"))?;
    if let Some(Ok(artifact)) = Artifact::read(&record.fact) {
        stands(agent, &artifact)?;
    }
    // A word that no list can draw would stand there for ever.
    with_face("", now, &|_| false).map_err(|problem| Refused::invalid(problem.to_string()))?;
    for _ in 0..TRIES {
        let Kept { saw, now: mut all, problem, .. } = kept(caller, Some(agent))?;
        if let Some(problem) = problem {
            return Err(Refused::new(StatusCode::CONFLICT, "unreadable", problem));
        }
        if all.page.look == *now {
            return Ok(record.version);
        }
        if all.page.look != *was {
            return Err(both(&all.page.look));
        }
        is_seen(caller, &all.page.look, now)?;
        all.page.look = now.clone();
        if store(caller, Some(agent), saw, all)?.is_some() {
            return Ok(record.version);
        }
    }
    Err(Refused::busy("many people change this agent at this moment: try it again"))
}

/// The looks of some agents and the programs in whose windows they work, in their order.
pub(crate) fn of_agents(caller: &Caller, agents: &[Key]) -> Result<Vec<Frame>, Refused> {
    let places: Vec<Key> = agents.iter().map(|agent| views_of(Some(agent))).collect();
    let found = caller.store().read(&places, At::Latest)?;
    found
        .into_iter()
        .map(|record| {
            let mut frame = record.map(|record| Frame::of(&record.fact)).unwrap_or_default();
            // One that is gone, or that this reader may not see, says nothing.
            if let Some(image) = &frame.look.picture
                && !is_image(caller, image)?
            {
                frame.look.picture = None;
            }
            Ok(frame)
        })
        .collect()
}
